//! The bot against itself: `cargo run --release --example balance`. How
//! often the first to move wins and how long a duel is, with the game's
//! deck and with decks by chance (any card in any place); of these, how
//! often a side wins that has a card, a color of a strength, a slot, a
//! trait in its deck: what's in the deck, not what was played (a heal is played
//! when losing).

use std::sync::Arc;
use anothers_dream::cards::{COLORS, Card, Place, SLOTS, NATURES, STOCK, STRENGTHS, TRAITS, stock};
use anothers_dream::game::State;

const N: u64 = 60_000;
const DECK: usize = 24;

struct Random(u64);

impl Random {
    fn to(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % n
    }

    /// `n` of these, by chance.
    fn some<T>(&mut self, mut all: Vec<T>, n: usize) -> Vec<T> {
        (0..n).map(|_| all.swap_remove(self.to(all.len()))).collect()
    }

    fn deck(&mut self) -> Vec<(usize, Place, Option<usize>)> {
        // As many of each strength as a player would: the dear are few.
        let of = |from: i32, to: i32| COLORS.iter().flat_map(move |&color| (from..=to).map(move |slot| Place { color, slot })).collect::<Vec<_>>();
        let [weak, middling, strong] = STRENGTHS;
        let mut places = self.some(of(1, weak), 15);
        places.extend(self.some(of(weak + 1, middling), 7));
        places.extend(self.some(of(middling + 1, strong), 2));
        let mut deck: Vec<_> = self.some((0..STOCK.len()).collect(), DECK).into_iter().zip(places).map(|(n, place)| (n, place, None)).collect();
        // Any number of traits, none too: a deck without one is what it's weighed against.
        let many = self.to(NATURES + 1);
        for nature in self.some((0..TRAITS.len()).collect(), many) {
            let fit: Vec<usize> = (0..DECK).filter(|&i| deck[i].2.is_none() && TRAITS[nature].fits(&STOCK[deck[i].0].plan)).collect();
            if !fit.is_empty() {
                deck[fit[self.to(fit.len())]].2 = Some(nature);
            }
        }
        deck
    }
}

fn play(mut s: State) -> (State, bool) {
    let opener = s.side;
    while s.winner.is_none() {
        s.act(anothers_dream::bot::choose(&s)).unwrap();
    }
    let first = s.winner == Some(opener);
    (s, first)
}

fn main() {
    let (mut first, mut turns) = (0, 0);
    for seed in 0..N / 6 {
        let (s, f) = play(State::stock(seed));
        first += f as u64;
        turns += s.turn as u64;
    }
    let all = (N / 6) as f64;
    println!("the game's deck: first wins {:.1}%, {:.1} turns", 100.0 * first as f64 / all, turns as f64 / all);

    let mut cards = vec![[0u32; 2]; STOCK.len()];
    let mut moods = vec![[0u32; 2]; COLORS.len() * 3];
    let mut natures = vec![[0u32; 2]; TRAITS.len() + 1];
    let mut slots = vec![[0u32; 2]; SLOTS as usize + 1];
    (first, turns) = (0, 0);
    for seed in 0..N {
        let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let decks = [random.deck(), random.deck()];
        let made: Vec<Card> = decks.iter().flatten().map(|&(n, place, nature)| stock(n, place).with(nature)).collect();
        let (s, f) = play(State::new(seed, Arc::new(made), [(0..DECK).collect(), (DECK..2 * DECK).collect()]));
        first += f as u64;
        turns += s.turn as u64;
        for (side, deck) in decks.iter().enumerate() {
            let won = (s.winner == Some(side)) as u32;
            let bare = deck.iter().all(|d| d.2.is_none()).then_some(TRAITS.len());
            for n in deck.iter().filter_map(|d| d.2).chain(bare) {
                natures[n][0] += 1;
                natures[n][1] += won;
            }
            for &(n, place, _) in deck {
                let strength = STRENGTHS.iter().position(|&l| place.slot <= l).unwrap();
                for [of, wins] in [&mut cards[n], &mut moods[place.color as usize * 3 + strength], &mut slots[place.slot as usize]] {
                    *of += 1;
                    *wins += won;
                }
            }
        }
    }
    println!("by chance: first wins {:.1}%, {:.1} turns", 100.0 * first as f64 / N as f64, turns as f64 / N as f64);
    let show = |title: &str, mut rows: Vec<(String, [u32; 2])>, sort: bool| {
        println!("\n{title}");
        let share = |t: [u32; 2]| 100.0 * t[1] as f64 / t[0].max(1) as f64;
        if sort {
            rows.sort_by(|a, b| share(a.1).total_cmp(&share(b.1)));
        }
        for (name, t) in rows {
            println!("{:5.1}%  {name}", share(t));
        }
    };
    show("cards", STOCK.iter().zip(cards).map(|(own, t)| (own.plan.name.clone(), t)).collect(), true);
    let word = |i: usize| {
        let place = Place { color: COLORS[i / 3], slot: STRENGTHS[i % 3] };
        format!("{} {:?}", place.mood().names[0], place.color)
    };
    show("emotions", moods.into_iter().enumerate().map(|(i, t)| (word(i), t)).collect(), false);
    show("traits", natures.into_iter().enumerate().map(|(i, t)| (TRAITS.get(i).map_or("(none)".into(), |t| t.names[0].clone()), t)).collect(), true);
    show("slots", slots.into_iter().enumerate().skip(1).map(|(i, t)| (i.to_string(), t)).collect(), false);
}
