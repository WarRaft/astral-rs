//! The rules. A `State` and an `Action` give the next state and the
//! `Event`s between (what the page plays back). No clock, no outside
//! randomness: the same seed and actions, the same duel.
//!
//! What cards do is their rules (`cards`): a trigger puts the card in a
//! line, and the line is gone through first come, first served, so the
//! order is always one; a chain longer than `CHAIN` is cut there.
//!
//! A beast that dies stays in its lane a ghost, with the health the blow
//! left it, 0 or less: that's its death. It neither fights nor bars the
//! way, and nothing of it holds. Healed above 0 it's alive again, new to
//! the lane; a blow through its place, or another beast put there, and
//! it's gone to oblivion (`Fade`), its card spent only then.
//!
//! A beast's `while` rules are no moment: what they give is `Auras`, summed
//! (two alike give twice) and reckoned anew after each blow and each rule
//! done, so a blow on many meets them all as they stood before it.
//!
//! A turn: each supply +1, a card drawn, own beasts' `turn`; then one
//! action (a card, or 2 of a supply stocked); then own beasts fight what's
//! across in their lane, or the sleep. The beast in the moon's lane hits
//! harder, whoever's it is; so does one whose element is the opposite of
//! the beast's it hits; the moon moves a lane once both have gone.

use crate::cards::{Act, Amount, Card, MOST, Rule, COLORS, Color, Target, Trigger, deck, stock};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;

pub const LANES: usize = 6;
/// Supplies the second to move has one more of.
const SECOND: usize = 4;
pub const SLEEP: i32 = 45;
pub const HAND: usize = 7;
pub const MOON: i32 = 2;
/// A supply stocked in place of a card.
pub const FILL: i32 = 2;
/// A blow or a signal of the opposite element is so much stronger.
pub const OPPOSED: i32 = 2;
/// From this turn the oil runs out: a sleep dims by itself, so a duel ends.
pub const LATE: u32 = 40;
/// Triggers that may go off in one action.
pub const CHAIN: u32 = 60;

#[derive(Clone, Debug, Serialize)]
pub struct Afloat {
    pub card: usize,
    pub attack: i32,
    /// 0 or less: a ghost.
    pub health: i32,
    /// Launched this turn: doesn't fight yet.
    pub fresh: bool,
    /// A restless ghost has borne its one hit.
    pub shaken: bool,
}

/// What a side has of the `while` rules in play, its own and the enemy's.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize)]
pub struct Auras {
    /// To the beasts in its lanes.
    pub attack: [i32; LANES],
    pub armor: [i32; LANES],
    pub guard: i32,
    pub signal: i32,
}

impl Afloat {
    pub fn alive(&self) -> bool {
        self.health > 0
    }
}

#[derive(Clone, Debug)]
pub struct Side {
    pub sleep: i32,
    pub supply: [i32; COLORS.len()],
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
    Stock { color: Color },
}

#[derive(Clone, PartialEq, Debug, Serialize)]
#[serde(tag = "ev", rename_all = "lowercase")]
pub enum Event {
    /// What a duel begins with, the first turn's supplies got already; `side` goes first.
    Start { side: usize, moon: usize, sleep: i32, supply: [[i32; COLORS.len()]; 2] },
    Turn { side: usize, turn: u32 },
    /// Cards drawn: how many, not which.
    Draw { side: usize, n: usize },
    Play { side: usize, card: usize, lane: Option<usize> },
    Stock { side: usize, color: Color },
    /// `blow`: how hard, before the colors and the armor.
    Fight { side: usize, lane: usize, blow: i32 },
    /// A card's trigger went off (not `play`: that's `Play`).
    Fire { side: usize, card: usize, lane: usize, on: Trigger },
    Supply { side: usize, supply: [i32; COLORS.len()] },
    Attack { side: usize, lane: usize, attack: i32 },
    /// A beast's health now; 0 or less: a ghost, above it again: alive.
    Health { side: usize, lane: usize, health: i32 },
    /// A restless ghost hit, and still there.
    Hold { side: usize, lane: usize },
    /// A ghost gone.
    Fade { side: usize, lane: usize },
    Sleep { side: usize, sleep: i32 },
    /// `sweep`: by itself, not by a card.
    Moon { lane: usize, sweep: bool },
    Auras { auras: [Auras; 2] },
    /// The night runs out: the sleep melts by itself.
    Late { side: usize },
    /// Given up.
    Leave { side: usize },
    Over { winner: usize },
}

#[derive(Clone, Debug)]
pub struct State {
    pub sides: [Side; 2],
    /// Whose move.
    pub side: usize,
    pub turn: u32,
    pub moon: usize,
    pub auras: [Auras; 2],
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
        let cards: Vec<Card> = deck().map(|(n, place, nature)| stock(n, place).with(nature)).collect();
        let deck: Vec<usize> = (0..cards.len()).collect();
        State::new(seed, Arc::new(cards), [deck.clone(), deck])
    }

    pub fn new(seed: u64, cards: Arc<Vec<Card>>, decks: [Vec<usize>; 2]) -> State {
        let side = |spent| Side {
            sleep: SLEEP,
            supply: [2; COLORS.len()],
            hand: vec![],
            deck: vec![],
            spent,
            lanes: [const { None }; LANES],
        };
        let mut s = State {
            sides: decks.map(side),
            side: 0,
            turn: 1,
            moon: 0,
            auras: Default::default(),
            right: true,
            winner: None,
            cards,
            rng: seed,
            line: VecDeque::new(),
            fired: 0,
        };
        s.side = s.random(2);
        s.moon = s.random(LANES);
        for side in 0..2 {
            for _ in 0..4 {
                s.draw(side);
            }
        }
        // Going second is paid for (examples/balance.rs).
        let (second, mut colors) = (1 - s.side, COLORS.to_vec());
        for _ in 0..SECOND {
            let color = colors.swap_remove(s.random(colors.len()));
            s.sides[second].supply[color as usize] += 1;
        }
        s.begin(&mut vec![]);
        s
    }

    /// The event a new duel begins with.
    pub fn start(&self) -> Event {
        Event::Start { side: self.side, moon: self.moon, sleep: SLEEP, supply: [self.sides[0].supply, self.sides[1].supply] }
    }

    /// A side gives the duel up.
    pub fn wake(&mut self, side: usize) -> [Event; 3] {
        self.sides[side].sleep = 0;
        self.winner = Some(1 - side);
        [Event::Leave { side }, Event::Sleep { side, sleep: 0 }, Event::Over { winner: 1 - side }]
    }

    /// splitmix64.
    fn random(&mut self, n: usize) -> usize {
        self.rng = self.rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    /// So many cards, as far as the hand and the deck let.
    fn take(&mut self, side: usize, n: i32, ev: &mut Vec<Event>) {
        let had = self.sides[side].hand.len();
        (0..n.min(HAND as i32)).for_each(|_| self.draw(side));
        let n = self.sides[side].hand.len() - had;
        if n > 0 {
            ev.push(Event::Draw { side, n });
        }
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

    /// The beast there, if it's no ghost.
    pub fn living(&self, side: usize, lane: usize) -> Option<&Afloat> {
        self.sides[side].lanes[lane].as_ref().filter(|b| b.alive())
    }

    fn fits(&self, card: &Card, lane: Option<usize>) -> bool {
        let [across, own, moon] = card.aims();
        let aimed = card.beast.is_some() || across || own || moon;
        let Some(lane) = lane else { return !aimed };
        if !aimed || lane >= LANES {
            return false;
        }
        if card.beast.is_some() {
            return self.living(self.side, lane).is_none();
        }
        // Something of it has to land.
        let at = |to: Target| match to {
            Target::Across => self.sides[1 - self.side].lanes[lane].as_ref(),
            Target::Own => self.sides[self.side].lanes[lane].as_ref(),
            _ => None,
        };
        card.rules.iter().any(|r| match r.act {
            Act::Moon => true,
            Act::Hit { to, .. } | Act::Heal { to, .. } => at(to).is_some(),
            Act::Might { to, .. } => at(to).is_some_and(Afloat::alive),
            // Of a supply's part it isn't known till the price is paid.
            Act::Kill { to, by } => at(to).is_some_and(|b| b.alive() && (by.of.is_some() || b.health <= by.n)),
            Act::Fade { to } => at(to).is_some_and(|b| !b.alive()),
            _ => false,
        })
    }

    fn may(&self, action: Action) -> bool {
        match action {
            _ if self.winner.is_some() => false,
            Action::Stock { .. } => true,
            Action::Play { hand, lane } => {
                let me = &self.sides[self.side];
                me.hand.get(hand).is_some_and(|&c| {
                    let card = &self.cards[c];
                    me.supply[card.color as usize] >= card.cost && self.fits(card, lane)
                })
            }
        }
    }

    /// Everything the one to move may do.
    pub fn moves(&self) -> Vec<Action> {
        let mut all: Vec<Action> = COLORS.iter().map(|&color| Action::Stock { color }).collect();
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
            Action::Stock { color } => {
                let n = &mut self.sides[side].supply[color as usize];
                *n = (*n + FILL).min(MOST);
                ev.push(Event::Stock { side, color });
                self.glow(&mut ev);
            }
            Action::Play { hand, lane } => {
                let me = &mut self.sides[side];
                let id = me.hand.remove(hand);
                let card = &self.cards[id];
                me.supply[card.color as usize] -= card.cost;
                let beast = card.beast;
                if let (Some(_), Some(lane)) = (beast, lane) {
                    self.fade(side, lane, &mut ev);
                }
                ev.push(Event::Play { side, card: id, lane });
                let me = &mut self.sides[side];
                match (beast, lane) {
                    (Some(beast), Some(lane)) => {
                        me.lanes[lane] = Some(Afloat { card: id, attack: beast.attack, health: beast.health, fresh: !beast.swift, shaken: false });
                    }
                    _ => me.spent.push(id),
                }
                self.glow(&mut ev);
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
        self.take(side, 1, ev);
        self.glow(ev);
        for lane in 0..LANES {
            if let Some(beast) = self.living(side, lane) {
                self.fire(side, beast.card, Some(lane), Trigger::Turn);
            }
        }
        self.settle(ev);
        if self.turn >= LATE && self.winner.is_none() {
            ev.push(Event::Late { side });
            self.stir(side, 1 + (self.turn - LATE) as i32 / 4, ev);
        }
    }

    fn fight(&mut self, ev: &mut Vec<Event>) {
        let side = self.side;
        for lane in 0..LANES {
            if self.winner.is_some() {
                return;
            }
            let Some(me) = self.sides[side].lanes[lane].as_mut().filter(|b| b.alive()) else { continue };
            if std::mem::take(&mut me.fresh) {
                continue;
            }
            let card = me.card;
            let Some(beast) = self.cards[card].beast else { continue };
            let blow = self.attack(side, lane) + if self.moon == lane { MOON } else { 0 };
            ev.push(Event::Fight { side, lane, blow });
            let foe = 1 - side;
            // The one across first, or the sleep if there's none.
            let mut struck = vec![lane];
            if beast.splash {
                struck.extend((0..LANES).filter(|&l| l != lane));
            }
            let mut killed = false;
            for l in struck {
                if self.living(foe, l).is_some() {
                    let over = self.hit(foe, l, blow, self.cards[card].color, ev);
                    if beast.pierce && l == lane && over > 0 {
                        self.wound(foe, over, ev);
                    }
                    killed |= self.living(foe, l).is_none();
                    continue;
                }
                if blow > 0 {
                    self.shake(foe, l, ev);
                }
                if l == lane {
                    self.wound(foe, blow, ev);
                }
            }
            self.glow(ev);
            if killed {
                self.fire(side, card, Some(lane), Trigger::Kill);
            }
            self.fire(side, card, Some(lane), Trigger::Strike);
            self.settle(ev);
        }
    }

    /// The moon a lane on, back from the ends.
    fn sweep(&mut self, ev: &mut Vec<Event>) {
        if self.moon == 0 {
            self.right = true;
        } else if self.moon == LANES - 1 {
            self.right = false;
        }
        self.moon = if self.right { self.moon + 1 } else { self.moon - 1 };
        ev.push(Event::Moon { lane: self.moon, sweep: true });
    }

    /// The ghost there, if there's one, is hit: gone, unless it's restless
    /// and hasn't been hit yet.
    fn shake(&mut self, side: usize, lane: usize, ev: &mut Vec<Event>) {
        let Some(ghost) = self.sides[side].lanes[lane].as_mut().filter(|b| !b.alive()) else { return };
        if self.cards[ghost.card].beast.is_some_and(|b| b.restless) && !std::mem::replace(&mut ghost.shaken, true) {
            ev.push(Event::Hold { side, lane });
        } else {
            self.fade(side, lane, ev);
        }
    }

    /// The ghost there, if there's one, is gone.
    fn fade(&mut self, side: usize, lane: usize, ev: &mut Vec<Event>) {
        let place = &mut self.sides[side].lanes[lane];
        if place.as_ref().is_some_and(|b| !b.alive()) {
            let card = place.take().unwrap().card;
            self.sides[side].spent.push(card);
            ev.push(Event::Fade { side, lane });
            self.fire(side, card, Some(lane), Trigger::Fade);
        }
    }

    /// A beast hit; how much of the blow was more than it took to kill it.
    fn hit(&mut self, side: usize, lane: usize, n: i32, from: Color, ev: &mut Vec<Event>) -> i32 {
        if n > 0 && self.living(side, lane).is_none() {
            self.shake(side, lane, ev);
        }
        let Some(beast) = self.sides[side].lanes[lane].as_mut().filter(|b| b.alive()) else { return 0 };
        let card = &self.cards[beast.card];
        let opposed = if n > 0 && from.opposite() == card.color { OPPOSED } else { 0 };
        let armor = card.beast.map_or(0, |b| b.armor) + self.auras[side].armor[lane];
        let n = n + opposed - armor.max(0);
        if n <= 0 {
            return 0;
        }
        beast.health -= n;
        beast.shaken = false;
        let (health, card) = (beast.health, beast.card);
        ev.push(Event::Health { side, lane, health });
        self.fire(side, card, Some(lane), if health > 0 { Trigger::Hurt } else { Trigger::Death });
        -health
    }

    /// A blow on a sleep: what guards it takes its part.
    fn wound(&mut self, side: usize, n: i32, ev: &mut Vec<Event>) {
        self.stir(side, (n - self.auras[side].guard).max(0), ev);
    }

    /// The auras as they are now.
    fn glow(&mut self, ev: &mut Vec<Event>) {
        if self.winner.is_some() {
            return;
        }
        let mut now = [Auras::default(); 2];
        for side in 0..2 {
            for lane in 0..LANES {
                let Some(beast) = self.living(side, lane) else { continue };
                let card = &self.cards[beast.card];
                for rule in card.rules.iter().filter(|r| r.on == Trigger::While && self.holds(side, r, card.color)) {
                    let n = |by| self.amount(side, by, card.color);
                    match rule.act {
                        Act::Might { to, by } => self.beasts(side, to, Some(lane)).into_iter().for_each(|(s, l)| now[s].attack[l] += n(by)),
                        Act::Armor { to, by } => self.beasts(side, to, Some(lane)).into_iter().for_each(|(s, l)| now[s].armor[l] += n(by)),
                        Act::Guard { by } => now[side].guard += n(by).max(0),
                        Act::Signal { by } => now[side].signal += n(by).max(0),
                        _ => {}
                    }
                }
            }
        }
        if now != self.auras {
            self.auras = now;
            ev.push(Event::Auras { auras: now });
        }
    }

    /// A sleep weaker by `n` (less than 0: stronger, up to `SLEEP`).
    fn stir(&mut self, side: usize, n: i32, ev: &mut Vec<Event>) {
        if self.winner.is_some() {
            return;
        }
        let sleep = (self.sides[side].sleep - n).clamp(0, SLEEP);
        if sleep == self.sides[side].sleep {
            return;
        }
        self.sides[side].sleep = sleep;
        ev.push(Event::Sleep { side, sleep });
        if sleep == 0 {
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
            if !matches!(on, Trigger::Play | Trigger::Death | Trigger::Fade) {
                // Dead since: says no more.
                let alive = lane.and_then(|l| self.living(side, l)).is_some_and(|b| b.card == card);
                if !alive {
                    continue;
                }
            }
            let rules = || cards[card].rules.iter().filter(|r| r.on == on);
            // Nothing of it holds: as if it hadn't gone off.
            if !rules().any(|r| self.holds(side, r, cards[card].color)) {
                continue;
            }
            self.fired += 1;
            if let (Some(lane), true) = (lane, on != Trigger::Play) {
                ev.push(Event::Fire { side, card, lane, on });
            }
            for rule in rules() {
                if self.holds(side, rule, cards[card].color) {
                    self.run(side, rule.act, &cards[card], lane, ev);
                    self.glow(ev);
                }
            }
        }
    }

    /// How hard a beast strikes now: its own attack, and what it has of a
    /// supply and of auras; the moon not counted.
    pub fn attack(&self, side: usize, lane: usize) -> i32 {
        let Some(beast) = &self.sides[side].lanes[lane] else { return 0 };
        let more = self.cards[beast.card].beast.map_or(0, |b| {
            b.of.map_or(0, |hue| self.sides[side].supply[hue.of(self.cards[beast.card].color) as usize] / b.per)
        });
        (beast.attack + more + self.auras[side].attack[lane]).clamp(0, MOST)
    }

    /// `own`: the color of the rule's card.
    pub fn holds(&self, side: usize, rule: &Rule, own: Color) -> bool {
        rule.when.is_none_or(|w| {
            let mine = self.sides[side].supply[w.color.of(own) as usize];
            let than = w.foe.map_or(w.than.n, |hue| self.sides[1 - side].supply[hue.of(own) as usize]);
            if w.more { mine > than } else { mine < than }
        })
    }

    pub fn amount(&self, side: usize, by: Amount, own: Color) -> i32 {
        by.n + by.of.map_or(0, |hue| self.sides[side].supply[hue.of(own) as usize] / by.per)
    }

    /// The beasts a target names now, ghosts too: side, lane.
    fn beasts(&self, side: usize, to: Target, lane: Option<usize>) -> Vec<(usize, usize)> {
        let foe = 1 - side;
        let health = |l: usize| self.living(foe, l).map(|b| b.health);
        let all = |s: usize| (0..LANES).map(move |l| (s, l));
        let beside = |s: usize| {
            all(s).filter(|&(_, l)| lane.is_some_and(|at| l.abs_diff(at) == 1)).collect()
        };
        let places: Vec<(usize, usize)> = match to {
            Target::Own => lane.map(|l| (side, l)).into_iter().collect(),
            Target::Across => lane.map(|l| (foe, l)).into_iter().collect(),
            Target::Allies => all(side).collect(),
            Target::Foes => all(foe).collect(),
            Target::Everyone => all(side).chain(all(foe)).collect(),
            // The first of equals: max_by_key gives the last, so from the right.
            Target::Strongest => (0..LANES).rev().filter(|&l| health(l).is_some()).max_by_key(|&l| health(l)).map(|l| (foe, l)).into_iter().collect(),
            Target::Weakest => (0..LANES).filter(|&l| health(l).is_some()).min_by_key(|&l| health(l)).map(|l| (foe, l)).into_iter().collect(),
            Target::Near => beside(side),
            Target::Aside => beside(foe),
            Target::MySleep | Target::FoeSleep => vec![],
        };
        places.into_iter().filter(|&(s, l)| self.sides[s].lanes[l].is_some()).collect()
    }

    fn run(&mut self, side: usize, act: Act, card: &Card, lane: Option<usize>, ev: &mut Vec<Event>) {
        let (foe, own) = (1 - side, card.color);
        match act {
            Act::Hit { to, by } => {
                let more = if card.beast.is_none() { self.auras[side].signal } else { 0 };
                let n = self.amount(side, by, own).max(0) + more;
                match to {
                    Target::MySleep => self.wound(side, n, ev),
                    Target::FoeSleep => self.wound(foe, n, ev),
                    _ => {
                        for (s, l) in self.beasts(side, to, lane) {
                            self.hit(s, l, n, own, ev);
                        }
                    }
                }
            }
            Act::Heal { to, by } => {
                let n = self.amount(side, by, own).max(0);
                match to {
                    Target::MySleep => self.stir(side, -n, ev),
                    Target::FoeSleep => self.stir(foe, -n, ev),
                    _ => {
                        for (s, lane) in self.beasts(side, to, lane) {
                            let Some(beast) = &mut self.sides[s].lanes[lane] else { continue };
                            let health = (beast.health + n).min(self.cards[beast.card].beast.map_or(0, |b| b.health));
                            if health != beast.health {
                                if !beast.alive() && health > 0 {
                                    // Back as it was, but as one just played.
                                    beast.fresh = self.cards[beast.card].beast.is_some_and(|b| !b.swift);
                                }
                                beast.health = health;
                                ev.push(Event::Health { side: s, lane, health });
                            }
                        }
                    }
                }
            }
            Act::Might { to, by } => {
                let n = self.amount(side, by, own);
                for (s, lane) in self.beasts(side, to, lane) {
                    let Some(beast) = self.sides[s].lanes[lane].as_mut().filter(|b| b.alive()) else { continue };
                    let least = if self.cards[beast.card].beast.is_some_and(|b| b.of.is_some()) { -MOST } else { 0 };
                    let attack = (beast.attack + n).clamp(least, MOST);
                    if attack != beast.attack {
                        beast.attack = attack;
                        ev.push(Event::Attack { side: s, lane, attack });
                    }
                }
            }
            Act::Kill { to, by } => {
                let n = self.amount(side, by, own);
                for (s, lane) in self.beasts(side, to, lane) {
                    let Some(beast) = self.sides[s].lanes[lane].as_mut().filter(|b| b.alive() && b.health <= n) else { continue };
                    beast.health = 0;
                    beast.shaken = false;
                    let card = beast.card;
                    ev.push(Event::Health { side: s, lane, health: 0 });
                    self.fire(s, card, Some(lane), Trigger::Death);
                }
            }
            Act::Fade { to } => self.beasts(side, to, lane).into_iter().for_each(|(s, l)| self.fade(s, l, ev)),
            Act::Supply { foe: theirs, color, by } => {
                let n = self.amount(side, by, own);
                let whose = if theirs { foe } else { side };
                for s in COLORS.into_iter().filter(|&s| color.is_none_or(|one| one.of(own) == s)) {
                    let have = &mut self.sides[whose].supply[s as usize];
                    *have = (*have + n).clamp(0, MOST);
                }
                ev.push(Event::Supply { side: whose, supply: self.sides[whose].supply });
            }
            Act::Draw { by } => self.take(side, self.amount(side, by, own), ev),
            Act::Moon => {
                if let Some(lane) = lane {
                    self.moon = lane;
                    ev.push(Event::Moon { lane, sweep: false });
                }
            }
            // Only `While`: `glow`.
            Act::Armor { .. } | Act::Guard { .. } | Act::Signal { .. } => {}
        }
    }
}

#[cfg(test)]
#[path = "game.test.rs"]
mod tests;
