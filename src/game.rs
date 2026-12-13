//! The rules. A `State` and an `Action` give the next state and the
//! `Event`s between (what the page plays back). No clock, no outside
//! randomness: the same seed and actions, the same duel.
//!
//! A turn: each supply +1, a card drawn, own beasts' `each`; then one
//! action (a card, or 2 of a supply stocked); then own beasts fight what's
//! across in their lane, or the lamp. The beast in the beam's lane hits
//! harder, whoever's it is; the beam moves a lane once both have gone.

use crate::cards::{CARDS, Card, Op, SUITS, Suit};
use serde::{Deserialize, Serialize};

pub const LANES: usize = 4;
pub const FLAME: i32 = 30;
pub const HAND: usize = 7;
pub const BEAM: i32 = 2;
pub const STOCK: i32 = 2;
/// From this turn the oil runs out: a lamp dims by itself, so a duel ends.
pub const LATE: u32 = 40;

#[derive(Clone, Debug, Serialize)]
pub struct Afloat {
    pub card: usize,
    pub health: i32,
    /// Launched this turn: doesn't fight yet.
    pub fresh: bool,
}

#[derive(Clone, Debug)]
pub struct Side {
    pub flame: i32,
    pub supply: [i32; 4],
    pub hand: Vec<usize>,
    pub deck: Vec<usize>,
    pub spent: Vec<usize>,
    pub lanes: [Option<Afloat>; LANES],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Action {
    /// `hand`: the card's place in the hand.
    Play { hand: usize, lane: Option<usize> },
    Stock { suit: Suit },
}

#[derive(Clone, PartialEq, Debug, Serialize)]
#[serde(tag = "ev", rename_all = "lowercase")]
pub enum Event {
    Turn { side: usize, turn: u32 },
    Play { side: usize, card: usize, lane: Option<usize> },
    Stock { side: usize, suit: Suit },
    Fight { side: usize, lane: usize },
    /// A beast's health now; 0 or less: sunk.
    Health { side: usize, lane: usize, health: i32 },
    Flame { side: usize, flame: i32 },
    Beam { lane: usize },
    Over { winner: usize },
}

#[derive(Clone, Debug)]
pub struct State {
    pub sides: [Side; 2],
    /// Whose move.
    pub side: usize,
    pub turn: u32,
    pub beam: usize,
    right: bool,
    pub winner: Option<usize>,
    rng: u64,
}

impl State {
    pub fn new(seed: u64) -> State {
        let side = || Side {
            flame: FLAME,
            supply: [2; 4],
            hand: vec![],
            deck: vec![],
            spent: (0..CARDS.len()).collect(),
            lanes: [const { None }; LANES],
        };
        let mut s = State { sides: [side(), side()], side: 0, turn: 1, beam: 0, right: true, winner: None, rng: seed };
        s.side = s.random(2);
        s.beam = s.random(LANES);
        for side in 0..2 {
            for _ in 0..4 {
                s.draw(side);
            }
        }
        // Going second is paid for (examples/balance.rs).
        let (second, suit) = (1 - s.side, s.random(4));
        s.sides[second].supply[suit] += 1;
        s.begin(&mut vec![]);
        s
    }

    /// splitmix64.
    fn random(&mut self, n: usize) -> usize {
        self.rng = self.rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    /// The deck out: what's spent is shuffled into a new one.
    fn draw(&mut self, side: usize) {
        if self.sides[side].hand.len() >= HAND {
            return;
        }
        if self.sides[side].deck.is_empty() {
            let mut deck = std::mem::take(&mut self.sides[side].spent);
            for i in (1..deck.len()).rev() {
                let j = self.random(i + 1);
                deck.swap(i, j);
            }
            self.sides[side].deck = deck;
        }
        if let Some(card) = self.sides[side].deck.pop() {
            self.sides[side].hand.push(card);
        }
    }

    fn fits(&self, card: &Card, lane: Option<usize>) -> bool {
        let Some(lane) = lane else { return !aimed(card) };
        if !aimed(card) || lane >= LANES {
            return false;
        }
        if card.beast.is_some() {
            return self.sides[self.side].lanes[lane].is_none();
        }
        // A blow needs a beast to land on.
        let blow = card.play.iter().any(|op| matches!(op, Op::HitLane(_)));
        !blow || self.sides[1 - self.side].lanes[lane].is_some()
    }

    fn may(&self, action: Action) -> bool {
        match action {
            _ if self.winner.is_some() => false,
            Action::Stock { .. } => true,
            Action::Play { hand, lane } => {
                let me = &self.sides[self.side];
                me.hand.get(hand).is_some_and(|&c| {
                    let card = &CARDS[c];
                    me.supply[card.suit as usize] >= card.cost && self.fits(card, lane)
                })
            }
        }
    }

    /// Everything the one to move may do.
    pub fn moves(&self) -> Vec<Action> {
        let mut all: Vec<Action> = SUITS.iter().map(|&suit| Action::Stock { suit }).collect();
        for hand in 0..self.sides[self.side].hand.len() {
            for lane in std::iter::once(None).chain((0..LANES).map(Some)) {
                all.push(Action::Play { hand, lane });
            }
        }
        all.retain(|&a| self.may(a));
        all
    }

    /// The one to move does it, and the turn passes. None: not allowed,
    /// nothing changed.
    pub fn act(&mut self, action: Action) -> Option<Vec<Event>> {
        if !self.may(action) {
            return None;
        }
        let side = self.side;
        let mut ev = vec![];
        match action {
            Action::Stock { suit } => {
                self.sides[side].supply[suit as usize] += STOCK;
                ev.push(Event::Stock { side, suit });
            }
            Action::Play { hand, lane } => {
                let me = &mut self.sides[side];
                let id = me.hand.remove(hand);
                let card = &CARDS[id];
                me.supply[card.suit as usize] -= card.cost;
                ev.push(Event::Play { side, card: id, lane });
                match (card.beast, lane) {
                    (Some(beast), Some(lane)) => {
                        me.lanes[lane] = Some(Afloat { card: id, health: beast.health, fresh: !beast.swift });
                    }
                    _ => me.spent.push(id),
                }
                for &op in card.play {
                    self.run(side, op, lane, &mut ev);
                }
            }
        }
        self.fight(&mut ev);
        if self.winner.is_none() {
            self.side = 1 - side;
            self.turn += 1;
            if self.turn % 2 == 1 {
                self.sweep(&mut ev);
            }
            self.begin(&mut ev);
        }
        Some(ev)
    }

    fn begin(&mut self, ev: &mut Vec<Event>) {
        let side = self.side;
        ev.push(Event::Turn { side, turn: self.turn });
        for n in &mut self.sides[side].supply {
            *n += 1;
        }
        self.draw(side);
        for lane in 0..LANES {
            let Some(beast) = &self.sides[side].lanes[lane] else { continue };
            for &op in CARDS[beast.card].each {
                self.run(side, op, Some(lane), ev);
            }
        }
        if self.turn >= LATE {
            self.burn(side, 1 + (self.turn - LATE) as i32 / 4, ev);
        }
    }

    fn fight(&mut self, ev: &mut Vec<Event>) {
        let side = self.side;
        for lane in 0..LANES {
            if self.winner.is_some() {
                return;
            }
            let Some(me) = &mut self.sides[side].lanes[lane] else { continue };
            if std::mem::take(&mut me.fresh) {
                continue;
            }
            let Some(beast) = CARDS[me.card].beast else { continue };
            let blow = beast.attack + if self.beam == lane { BEAM } else { 0 };
            ev.push(Event::Fight { side, lane });
            if self.sides[1 - side].lanes[lane].is_none() {
                self.burn(1 - side, blow, ev);
            } else {
                let over = self.hit(1 - side, lane, blow, ev);
                if beast.pierce && over > 0 {
                    self.burn(1 - side, over, ev);
                }
            }
        }
    }

    /// The beam a lane on, back from the ends.
    fn sweep(&mut self, ev: &mut Vec<Event>) {
        if self.beam == 0 {
            self.right = true;
        } else if self.beam == LANES - 1 {
            self.right = false;
        }
        self.beam = if self.right { self.beam + 1 } else { self.beam - 1 };
        ev.push(Event::Beam { lane: self.beam });
    }

    /// A beast hit; how much of the blow was more than it took to sink it.
    fn hit(&mut self, side: usize, lane: usize, n: i32, ev: &mut Vec<Event>) -> i32 {
        let s = &mut self.sides[side];
        let Some(beast) = &mut s.lanes[lane] else { return 0 };
        beast.health -= (n - CARDS[beast.card].beast.map_or(0, |s| s.armor)).max(0);
        let (health, card) = (beast.health, beast.card);
        ev.push(Event::Health { side, lane, health });
        if health <= 0 {
            s.lanes[lane] = None;
            s.spent.push(card);
        }
        -health
    }

    /// A lamp weaker by `n` (less than 0: stronger, up to `FLAME`).
    fn burn(&mut self, side: usize, n: i32, ev: &mut Vec<Event>) {
        if self.winner.is_some() {
            return;
        }
        let flame = (self.sides[side].flame - n).clamp(0, FLAME);
        if flame == self.sides[side].flame {
            return;
        }
        self.sides[side].flame = flame;
        ev.push(Event::Flame { side, flame });
        if flame == 0 {
            self.winner = Some(1 - side);
            ev.push(Event::Over { winner: 1 - side });
        }
    }

    fn run(&mut self, side: usize, op: Op, lane: Option<usize>, ev: &mut Vec<Event>) {
        let foe = 1 - side;
        match op {
            Op::HitLane(n) => {
                if let Some(lane) = lane {
                    self.hit(foe, lane, n, ev);
                }
            }
            Op::HitFleet(n) => {
                for lane in 0..LANES {
                    self.hit(foe, lane, n, ev);
                }
            }
            Op::HitLamp(n) => self.burn(foe, n, ev),
            Op::HealLamp(n) => self.burn(side, -n, ev),
            Op::HealFleet(n) => {
                for lane in 0..LANES {
                    let Some(beast) = &mut self.sides[side].lanes[lane] else { continue };
                    let health = (beast.health + n).min(CARDS[beast.card].beast.map_or(0, |s| s.health));
                    if health != beast.health {
                        beast.health = health;
                        ev.push(Event::Health { side, lane, health });
                    }
                }
            }
            Op::Drain(n) => {
                for s in &mut self.sides[foe].supply {
                    *s = (*s - n).max(0);
                }
            }
            Op::Draw(n) => (0..n).for_each(|_| self.draw(side)),
            Op::Beam => {
                if let Some(lane) = lane {
                    self.beam = lane;
                    ev.push(Event::Beam { lane });
                }
            }
        }
    }
}

/// Played into a lane: a beast, or a signal with a lane to name.
fn aimed(card: &Card) -> bool {
    card.beast.is_some() || card.play.iter().any(|op| matches!(op, Op::HitLane(_) | Op::Beam))
}

#[cfg(test)]
#[path = "game.test.rs"]
mod tests;
