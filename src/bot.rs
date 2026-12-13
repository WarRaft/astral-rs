//! The machine keeper: tries each move it may make and takes the one that
//! leaves it best off. It looks only at what a player would see: not the
//! other's hand, nor what either draws.

use crate::cards::{CARDS, Op};
use crate::game::{Action, BEAM, LANES, State};

pub fn choose(state: &State) -> Action {
    let side = state.side;
    let mut best = None;
    for action in state.moves() {
        let mut next = state.clone();
        next.act(action);
        let score = worth(&next, side);
        if best.is_none_or(|(_, b)| score > b) {
            best = Some((action, score));
        }
    }
    best.expect("a duel going on always has a move: stocking").0
}

fn worth(s: &State, side: usize) -> f64 {
    match s.winner {
        Some(w) if w == side => 1e6,
        Some(_) => -1e6,
        None => half(s, side) - 1.05 * half(s, 1 - side),
    }
}

fn half(s: &State, side: usize) -> f64 {
    let me = &s.sides[side];
    // The lower the lamp, the dearer each point of it.
    let mut v = 12.0 * (me.flame as f64).sqrt();
    v += me.hand.len() as f64 * 1.2;
    v += me.supply.iter().map(|&n| (n as f64).min(8.0) * 0.7).sum::<f64>();
    for lane in 0..LANES {
        let Some(beast) = &me.lanes[lane] else { continue };
        let Some(built) = CARDS[beast.card].beast else { continue };
        let attack = (built.attack + if s.beam == lane { BEAM } else { 0 }) as f64;
        // A beast is worth the blows it'll live to strike.
        v += attack * 1.1 + beast.health as f64 * 0.45 + built.armor as f64 * 1.5;
        v += CARDS[beast.card].each.iter().map(|op| match op {
            Op::HitLamp(n) | Op::HealLamp(n) | Op::HealFleet(n) => *n as f64 * 1.5,
            _ => 0.0,
        }).sum::<f64>();
        if s.sides[1 - side].lanes[lane].is_none() {
            v += attack * 0.8;
        }
    }
    v
}
