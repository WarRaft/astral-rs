//! The bot against itself: `cargo run --release --example balance`: how
//! often the first to move wins, how long a duel is, how often whoever
//! played a card won. With the game's deck, then (`slots`) with each
//! card in a slot by chance: whether cards are fair wherever they're put.
//! A card played when losing (a heal) looks worse there than it is, so
//! last what it's worth: how often a side with five more of it wins.

use std::sync::Arc;
use two_lighthouses::cards::{Card, SLOTS, STOCK, SUITS, stock};
use two_lighthouses::game::{Event, State};

const N: u64 = 20_000;

/// Each element's cards in slots by chance.
fn shuffled(seed: u64) -> Vec<Card> {
    let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut random = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 16) as usize % n
    };
    let mut cards = vec![];
    for suit in SUITS {
        let mut slots: Vec<i32> = (1..=SLOTS).collect();
        for (n, _) in STOCK.iter().enumerate().filter(|(_, own)| own.plan.suit == suit) {
            cards.push(stock(n, slots.swap_remove(random(slots.len()))));
        }
    }
    cards
}

fn run(make: impl Fn(u64) -> State) {
    let (mut first, mut turns) = (0, 0);
    let mut by_card = vec![(0u32, 0u32); STOCK.len()];
    let mut by_slot = vec![(0u32, 0u32); SLOTS as usize + 1];
    for seed in 0..N {
        let mut s = make(seed);
        let opener = s.side;
        let mut played = vec![];
        while s.winner.is_none() {
            for e in s.act(two_lighthouses::bot::choose(&s)).unwrap() {
                if let Event::Play { side, card, .. } = e {
                    played.push((side, card));
                }
            }
        }
        let winner = s.winner.unwrap();
        first += (winner == opener) as u32;
        turns += s.turn;
        played.sort();
        played.dedup();
        for (side, card) in played {
            let card = &s.cards[card];
            for (n, won) in [&mut by_card[card.art.unwrap()], &mut by_slot[card.cost as usize]] {
                *n += 1;
                *won += (side == winner) as u32;
            }
        }
    }
    println!("first wins {:.1}%, {:.1} turns", 100.0 * first as f64 / N as f64, turns as f64 / N as f64);
    let line = |(n, won): (u32, u32)| format!("{:5.1}% of {n:5}", 100.0 * won as f64 / n.max(1) as f64);
    for (own, t) in STOCK.iter().zip(by_card) {
        println!("{}  {} {:?}", line(t), own.plan.name, own.plan.suit);
    }
    for (slot, t) in by_slot.into_iter().enumerate().skip(1) {
        println!("{}  slot {slot}", line(t));
    }
}

/// Side 0's wins with `extra` more of a card in the game's deck.
fn worth(n: usize, extra: usize) -> f64 {
    const N: u64 = 6_000;
    let cards: Arc<Vec<Card>> = Arc::new(STOCK.iter().enumerate().map(|(n, own)| stock(n, own.slot)).collect());
    let deck: Vec<usize> = (0..cards.len()).collect();
    let more = [deck.clone(), vec![n; extra]].concat();
    let won = (0..N).filter(|&seed| {
        let mut s = State::new(seed, cards.clone(), [more.clone(), deck.clone()]);
        while s.winner.is_none() {
            s.act(two_lighthouses::bot::choose(&s)).unwrap();
        }
        s.winner == Some(0)
    });
    100.0 * won.count() as f64 / N as f64
}

fn main() {
    run(State::stock);
    println!("\nslots by chance");
    run(|seed| {
        let (a, b) = (shuffled(seed * 2 + 1), shuffled(seed * 2 + 2));
        let decks = [(0..a.len()).collect(), (a.len()..a.len() + b.len()).collect()];
        State::new(seed, Arc::new([a, b].concat()), decks)
    });

    println!("\nfive more of a card");
    let mut all: Vec<(f64, usize)> = (0..STOCK.len()).map(|n| (worth(n, 5), n)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (won, n) in all {
        println!("{won:5.1}%  {} {:?} {}", STOCK[n].plan.name, STOCK[n].plan.suit, STOCK[n].slot);
    }
}
