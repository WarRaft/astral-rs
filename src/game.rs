//! The rules. A `State` and an `Action` give the next state and the
//! `Event`s between (what the page plays back). No clock, no outside
//! randomness: the same seed and actions, the same duel.
//!
//! What cards do is their rules (`cards`): a trigger puts the card in a
//! line, and the line is gone through first come, first served, so the
//! order is always one; a chain longer than `CHAIN` is cut there.
//!
//! A turn: each supply +1, a card drawn, own beasts' `turn`; then one
//! action (a card, or 2 of a supply stocked); then own beasts fight what's
//! across in their lane, or the lamp. The beast in the beam's lane hits
//! harder, whoever's it is; so does one whose element is the opposite of
//! the beast's it hits; the beam moves a lane once both have gone.

use crate::cards::{Act, Amount, Card, MOST, Rule, STOCK, SUITS, Suit, Target, Trigger, stock};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;

pub const LANES: usize = 4;
pub const FLAME: i32 = 30;
pub const HAND: usize = 7;
pub const BEAM: i32 = 2;
/// A supply stocked in place of a card.
pub const FILL: i32 = 2;
/// A blow or a signal of the opposite element is so much stronger.
pub const OPPOSED: i32 = 2;
/// From this turn the oil runs out: a lamp dims by itself, so a duel ends.
pub const LATE: u32 = 40;
/// Triggers that may go off in one action.
pub const CHAIN: u32 = 60;

#[derive(Clone, Debug, Serialize)]
pub struct Afloat {
    pub card: usize,
    pub attack: i32,
    pub health: i32,
    /// Launched this turn: doesn't fight yet.
    pub fresh: bool,
}

#[derive(Clone, Debug)]
pub struct Side {
    pub flame: i32,
    pub supply: [i32; SUITS.len()],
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
    /// A card's trigger went off (not `play`: that's `Play`).
    Fire { side: usize, card: usize, lane: usize, on: Trigger },
    Supply { side: usize, supply: [i32; SUITS.len()] },
    Attack { side: usize, lane: usize, attack: i32 },
    /// A beast's health now; 0 or less: dead.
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
    /// Every card of this duel; elsewhere a card is its place here.
    pub cards: Arc<Vec<Card>>,
    rng: u64,
    line: VecDeque<Fired>,
    fired: u32,
}

/// A card whose trigger went off, waiting for its turn to act.
#[derive(Clone, Debug)]
struct Fired {
    side: usize,
    card: usize,
    lane: Option<usize>,
    on: Trigger,
}

impl State {
    /// Both with the game's own deck.
    pub fn stock(seed: u64) -> State {
        let cards: Vec<Card> = STOCK.iter().enumerate().map(|(n, own)| stock(n, own.slot)).collect();
        let deck: Vec<usize> = (0..cards.len()).collect();
        State::new(seed, Arc::new(cards), [deck.clone(), deck])
    }

    pub fn new(seed: u64, cards: Arc<Vec<Card>>, decks: [Vec<usize>; 2]) -> State {
        let side = |spent| Side {
            flame: FLAME,
            supply: [2; SUITS.len()],
            hand: vec![],
            deck: vec![],
            spent,
            lanes: [const { None }; LANES],
        };
        let mut s = State {
            sides: decks.map(side),
            side: 0,
            turn: 1,
            beam: 0,
            right: true,
            winner: None,
            cards,
            rng: seed,
            line: VecDeque::new(),
            fired: 0,
        };
        s.side = s.random(2);
        s.beam = s.random(LANES);
        for side in 0..2 {
            for _ in 0..4 {
                s.draw(side);
            }
        }
        // Going second is paid for (examples/balance.rs).
        let (second, suit) = (1 - s.side, s.random(SUITS.len()));
        let other = (suit + 1 + s.random(SUITS.len() - 1)) % SUITS.len();
        s.sides[second].supply[suit] += 1;
        s.sides[second].supply[other] += 1;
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
        let [across, own, beam] = card.aims();
        let aimed = card.beast.is_some() || across || own || beam;
        let Some(lane) = lane else { return !aimed };
        if !aimed || lane >= LANES {
            return false;
        }
        let there = |side: usize| self.sides[side].lanes[lane].is_some();
        if card.beast.is_some() {
            return !there(self.side);
        }
        // Something of it has to land.
        beam || across && there(1 - self.side) || own && there(self.side)
    }

    fn may(&self, action: Action) -> bool {
        match action {
            _ if self.winner.is_some() => false,
            Action::Stock { .. } => true,
            Action::Play { hand, lane } => {
                let me = &self.sides[self.side];
                me.hand.get(hand).is_some_and(|&c| {
                    let card = &self.cards[c];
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
        self.fired = 0;
        match action {
            Action::Stock { suit } => {
                let n = &mut self.sides[side].supply[suit as usize];
                *n = (*n + FILL).min(MOST);
                ev.push(Event::Stock { side, suit });
            }
            Action::Play { hand, lane } => {
                let me = &mut self.sides[side];
                let id = me.hand.remove(hand);
                let card = &self.cards[id];
                me.supply[card.suit as usize] -= card.cost;
                ev.push(Event::Play { side, card: id, lane });
                match (card.beast, lane) {
                    (Some(beast), Some(lane)) => {
                        me.lanes[lane] = Some(Afloat { card: id, attack: beast.attack, health: beast.health, fresh: !beast.swift });
                    }
                    _ => me.spent.push(id),
                }
                self.fire(side, id, lane, Trigger::Play);
                self.settle(&mut ev);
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
            *n = (*n + 1).min(MOST);
        }
        self.draw(side);
        for lane in 0..LANES {
            if let Some(beast) = &self.sides[side].lanes[lane] {
                self.fire(side, beast.card, Some(lane), Trigger::Turn);
            }
        }
        self.settle(ev);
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
            let card = me.card;
            let Some(beast) = self.cards[card].beast else { continue };
            let blow = self.attack(side, lane) + if self.beam == lane { BEAM } else { 0 };
            ev.push(Event::Fight { side, lane });
            let foe = 1 - side;
            // The one across first, or the lamp if there's none.
            let mut struck = vec![lane];
            if beast.splash {
                struck.extend((0..LANES).filter(|&l| l != lane));
            }
            let mut killed = false;
            for l in struck {
                if self.sides[foe].lanes[l].is_some() {
                    let over = self.hit(foe, l, blow, self.cards[card].suit, ev);
                    if beast.pierce && l == lane && over > 0 {
                        self.burn(foe, over, ev);
                    }
                    killed |= self.sides[foe].lanes[l].is_none();
                } else if l == lane {
                    self.burn(foe, blow, ev);
                }
            }
            if killed {
                self.fire(side, card, Some(lane), Trigger::Kill);
            }
            self.fire(side, card, Some(lane), Trigger::Strike);
            self.settle(ev);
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

    /// A beast hit; how much of the blow was more than it took to kill it.
    fn hit(&mut self, side: usize, lane: usize, n: i32, from: Suit, ev: &mut Vec<Event>) -> i32 {
        let s = &mut self.sides[side];
        let Some(beast) = &mut s.lanes[lane] else { return 0 };
        let card = &self.cards[beast.card];
        let opposed = if n > 0 && from.opposite() == card.suit { OPPOSED } else { 0 };
        let n = n + opposed - card.beast.map_or(0, |b| b.armor);
        if n <= 0 {
            return 0;
        }
        beast.health -= n;
        let (health, card) = (beast.health, beast.card);
        ev.push(Event::Health { side, lane, health });
        if health <= 0 {
            s.lanes[lane] = None;
            s.spent.push(card);
        }
        self.fire(side, card, Some(lane), if health > 0 { Trigger::Hurt } else { Trigger::Death });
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

    /// Put in the line, if the card has rules for it.
    fn fire(&mut self, side: usize, card: usize, lane: Option<usize>, on: Trigger) {
        if self.cards[card].rules.iter().any(|r| r.on == on) {
            self.line.push_back(Fired { side, card, lane, on });
        }
    }

    /// The line gone through, with all that joins it on the way.
    fn settle(&mut self, ev: &mut Vec<Event>) {
        let cards = self.cards.clone();
        while let Some(Fired { side, card, lane, on }) = self.line.pop_front() {
            if self.winner.is_some() || self.fired >= CHAIN {
                self.line.clear();
                return;
            }
            if !matches!(on, Trigger::Play | Trigger::Death) {
                // Dead since: says no more.
                let alive = lane.and_then(|l| self.sides[side].lanes[l].as_ref()).is_some_and(|b| b.card == card);
                if !alive {
                    continue;
                }
            }
            let rules = || cards[card].rules.iter().filter(|r| r.on == on);
            // Nothing of it holds: as if it hadn't gone off.
            if !rules().any(|r| self.holds(side, r)) {
                continue;
            }
            self.fired += 1;
            if let (Some(lane), true) = (lane, on != Trigger::Play) {
                ev.push(Event::Fire { side, card, lane, on });
            }
            for rule in rules() {
                if self.holds(side, rule) {
                    self.run(side, rule.act, cards[card].suit, lane, ev);
                }
            }
        }
    }

    /// How hard a beast strikes now: its own attack, and what it has of a
    /// supply; the beam not counted.
    pub fn attack(&self, side: usize, lane: usize) -> i32 {
        let Some(beast) = &self.sides[side].lanes[lane] else { return 0 };
        let more = self.cards[beast.card].beast.map_or(0, |b| {
            b.of.map_or(0, |suit| self.sides[side].supply[suit as usize] / b.per)
        });
        (beast.attack + more).clamp(0, MOST)
    }

    pub fn holds(&self, side: usize, rule: &Rule) -> bool {
        rule.when.is_none_or(|w| {
            let mine = self.sides[side].supply[w.suit as usize];
            let than = w.foe.map_or(w.than.n, |suit| self.sides[1 - side].supply[suit as usize]);
            if w.more { mine > than } else { mine < than }
        })
    }

    fn amount(&self, side: usize, by: Amount) -> i32 {
        by.n + by.of.map_or(0, |suit| self.sides[side].supply[suit as usize] / by.per)
    }

    /// The beasts a target names now: side, lane.
    fn beasts(&self, side: usize, to: Target, lane: Option<usize>) -> Vec<(usize, usize)> {
        let foe = 1 - side;
        let health = |l: usize| self.sides[foe].lanes[l].as_ref().map(|b| b.health);
        let all = |s: usize| (0..LANES).map(move |l| (s, l));
        let places: Vec<(usize, usize)> = match to {
            Target::Own => lane.map(|l| (side, l)).into_iter().collect(),
            Target::Across => lane.map(|l| (foe, l)).into_iter().collect(),
            Target::Allies => all(side).collect(),
            Target::Foes => all(foe).collect(),
            Target::Everyone => all(side).chain(all(foe)).collect(),
            // The first of equals: max_by_key gives the last, so from the right.
            Target::Strongest => (0..LANES).rev().filter(|&l| health(l).is_some()).max_by_key(|&l| health(l)).map(|l| (foe, l)).into_iter().collect(),
            Target::Weakest => (0..LANES).filter(|&l| health(l).is_some()).min_by_key(|&l| health(l)).map(|l| (foe, l)).into_iter().collect(),
            Target::MyLamp | Target::FoeLamp => vec![],
        };
        places.into_iter().filter(|&(s, l)| self.sides[s].lanes[l].is_some()).collect()
    }

    fn run(&mut self, side: usize, act: Act, suit: Suit, lane: Option<usize>, ev: &mut Vec<Event>) {
        let foe = 1 - side;
        match act {
            Act::Hit { to, by } => {
                let n = self.amount(side, by).max(0);
                match to {
                    Target::MyLamp => self.burn(side, n, ev),
                    Target::FoeLamp => self.burn(foe, n, ev),
                    _ => {
                        for (s, l) in self.beasts(side, to, lane) {
                            self.hit(s, l, n, suit, ev);
                        }
                    }
                }
            }
            Act::Heal { to, by } => {
                let n = self.amount(side, by).max(0);
                match to {
                    Target::MyLamp => self.burn(side, -n, ev),
                    Target::FoeLamp => self.burn(foe, -n, ev),
                    _ => {
                        for (s, lane) in self.beasts(side, to, lane) {
                            let Some(beast) = &mut self.sides[s].lanes[lane] else { continue };
                            let health = (beast.health + n).min(self.cards[beast.card].beast.map_or(0, |b| b.health));
                            if health != beast.health {
                                beast.health = health;
                                ev.push(Event::Health { side: s, lane, health });
                            }
                        }
                    }
                }
            }
            Act::Might { to, by } => {
                let n = self.amount(side, by);
                for (s, lane) in self.beasts(side, to, lane) {
                    let Some(beast) = &mut self.sides[s].lanes[lane] else { continue };
                    let least = if self.cards[beast.card].beast.is_some_and(|b| b.of.is_some()) { -MOST } else { 0 };
                    let attack = (beast.attack + n).clamp(least, MOST);
                    if attack != beast.attack {
                        beast.attack = attack;
                        ev.push(Event::Attack { side: s, lane, attack });
                    }
                }
            }
            Act::Supply { foe: theirs, suit, by } => {
                let n = self.amount(side, by);
                let whose = if theirs { foe } else { side };
                for s in SUITS.into_iter().filter(|&s| suit.is_none_or(|one| one == s)) {
                    let have = &mut self.sides[whose].supply[s as usize];
                    *have = (*have + n).clamp(0, MOST);
                }
                ev.push(Event::Supply { side: whose, supply: self.sides[whose].supply });
            }
            Act::Draw { by } => (0..self.amount(side, by).min(HAND as i32)).for_each(|_| self.draw(side)),
            Act::Beam => {
                if let Some(lane) = lane {
                    self.beam = lane;
                    ev.push(Event::Beam { lane });
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "game.test.rs"]
mod tests;
