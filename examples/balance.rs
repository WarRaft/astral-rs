//! The bot against itself: `cargo run --release --example balance`.
//! How often the first to move wins, how long a duel is, and how often
//! whoever played a card won.

use two_lighthouses::cards::STOCK;
use two_lighthouses::game::{Event, State};

fn main() {
    const N: u64 = 20_000;
    let (mut first, mut turns) = (0, 0);
    let mut played = vec![(0u32, 0u32); STOCK.len()];
    for seed in 0..N {
        let mut s = State::stock(seed);
        let opener = s.side;
        let mut by = vec![vec![false; STOCK.len()]; 2];
        while s.winner.is_none() {
            let action = two_lighthouses::bot::choose(&s);
            for e in s.act(action).unwrap() {
                if let Event::Play { side, card, .. } = e {
                    by[side][card] = true;
                }
            }
        }
        let winner = s.winner.unwrap();
        first += (winner == opener) as u32;
        turns += s.turn;
        for side in 0..2 {
            for (card, _) in by[side].iter().enumerate().filter(|(_, p)| **p) {
                played[card].0 += 1;
                played[card].1 += (side == winner) as u32;
            }
        }
    }
    println!("first wins {:.1}%, {:.1} turns", 100.0 * first as f64 / N as f64, turns as f64 / N as f64);
    for (card, (n, won)) in STOCK.iter().zip(played) {
        println!("{:5.1}% of {n:5}  {} {:?}", 100.0 * won as f64 / n.max(1) as f64, card.name, card.suit);
    }
}
