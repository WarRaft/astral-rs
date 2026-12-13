//! A card is data: its numbers, and rules "on a trigger, do this to that,
//! so much". It's made as a `Plan`, without a price: the slot of the deck
//! it's put in (1 to 12, of its own element) is its price, and its numbers
//! grow with it (`Plan::at`); the rules of the game know only the `Card`
//! that comes out. The game's own plans are `cards.json`, the same form
//! the editor makes; the page makes a card's words of it.

use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Suit {
    Fire,
    Water,
    Air,
    Earth,
    Sun,
    Moon,
}

pub const SUITS: [Suit; 6] = [Suit::Fire, Suit::Water, Suit::Air, Suit::Earth, Suit::Sun, Suit::Moon];

impl Suit {
    /// The element with neither of its qualities (Aristotle's: fire is hot
    /// and dry, water cold and wet, air hot and wet, earth cold and dry);
    /// and the alchemists' gold and silver, the sun and the moon.
    pub fn opposite(self) -> Suit {
        match self {
            Suit::Fire => Suit::Water,
            Suit::Water => Suit::Fire,
            Suit::Air => Suit::Earth,
            Suit::Earth => Suit::Air,
            Suit::Sun => Suit::Moon,
            Suit::Moon => Suit::Sun,
        }
    }
}

/// When a rule goes off. A signal has only `Play`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Trigger {
    Play,
    /// Its owner's turn begins.
    Turn,
    /// It has struck, in the fight.
    Strike,
    /// Its strike killed.
    Kill,
    /// It lost health and lives.
    Hurt,
    Death,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// The beast itself; of a signal, one's own in the chosen lane.
    Own,
    /// The enemy in the same (the chosen) lane.
    Across,
    Allies,
    Foes,
    Everyone,
    /// The enemy of most health; of equal ones the leftmost.
    Strongest,
    Weakest,
    MyLamp,
    FoeLamp,
}

impl Target {
    fn lamp(self) -> bool {
        matches!(self, Target::MyLamp | Target::FoeLamp)
    }
}

/// A plan's number: `n`, and `cost` halves of the price.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub struct Num {
    pub n: i32,
    #[serde(default, skip_serializing_if = "none")]
    pub cost: i32,
}

impl Num {
    fn at(self, slot: i32) -> i32 {
        self.n + self.cost * slot / 2
    }

    fn check(self) -> bool {
        (-MOST..=MOST).contains(&self.n) && (-GROWTH..=GROWTH).contains(&self.cost)
    }
}

fn none(n: &i32) -> bool {
    *n == 0
}

/// So much: a `Num` (in a `Card` the price is in `n` already), and one
/// more for each `per` of its owner's `of`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Amount {
    pub n: i32,
    #[serde(default, skip_serializing_if = "none")]
    pub cost: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Suit>,
    #[serde(default = "one")]
    pub per: i32,
}

fn one() -> i32 {
    1
}

impl Amount {
    fn num(self) -> Num {
        Num { n: self.n, cost: self.cost }
    }

    fn check(self) -> bool {
        self.num().check() && (1..=9).contains(&self.per)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Act {
    Hit { to: Target, by: Amount },
    Heal { to: Target, by: Amount },
    /// Attack up (or down).
    Might { to: Target, by: Amount },
    /// A supply (none named: each) up or down, one's own or the enemy's.
    Supply { foe: bool, suit: Option<Suit>, by: Amount },
    Draw { by: Amount },
    /// The beam turns to this (the chosen) lane.
    Beam,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub on: Trigger,
    #[serde(flatten)]
    pub act: Act,
    /// Only if so, when its turn to act comes (a card's price is paid by then).
    #[serde(default, rename = "if", skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
}

/// The owner's supply of `suit` more (or less) than a number, or than the
/// enemy's of `foe`; equal is neither.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct When {
    pub suit: Suit,
    pub more: bool,
    #[serde(default)]
    pub than: Num,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foe: Option<Suit>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Beast {
    pub attack: i32,
    /// And one more for each `per` of its owner's `of`, as that is now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Suit>,
    #[serde(default = "one")]
    pub per: i32,
    pub health: i32,
    /// Every hit on it is so much weaker.
    #[serde(default)]
    pub armor: i32,
    /// Fights the turn it's played.
    #[serde(default)]
    pub swift: bool,
    /// What's left of a blow that kills goes on to the lamp.
    #[serde(default)]
    pub pierce: bool,
    /// Strikes every enemy beast, not only the one across.
    #[serde(default)]
    pub splash: bool,
}

/// A card in play: a plan at its slot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct Card {
    pub name: String,
    pub suit: Suit,
    pub cost: i32,
    /// None: a signal, done once and gone.
    pub beast: Option<Beast>,
    pub rules: Vec<Rule>,
    /// Its picture: the game's own plan it is.
    pub art: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Body {
    pub attack: Amount,
    pub health: Num,
    #[serde(default)]
    pub armor: Num,
    #[serde(default)]
    pub swift: bool,
    #[serde(default)]
    pub pierce: bool,
    /// Strikes every enemy beast, not only the one across.
    #[serde(default)]
    pub splash: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub name: String,
    pub suit: Suit,
    #[serde(default)]
    pub beast: Option<Body>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

/// The game's own plan, and the slot it's in unless one moves it.
#[derive(Debug, Serialize, Deserialize)]
pub struct Own {
    pub slot: i32,
    #[serde(flatten)]
    pub plan: Plan,
}

pub const RULES: usize = 6;
pub const MOST: i32 = 99;
pub const SLOTS: i32 = 12;
/// A number grows by no more halves of the price than this.
pub const GROWTH: i32 = 6;

impl Act {
    fn by(&mut self) -> Option<&mut Amount> {
        match self {
            Act::Hit { by, .. } | Act::Heal { by, .. } | Act::Might { by, .. } | Act::Supply { by, .. } | Act::Draw { by } => Some(by),
            Act::Beam => None,
        }
    }
}

impl Plan {
    pub fn at(&self, slot: i32) -> Card {
        let rules = self.rules.iter().map(|&rule| {
            let mut rule = rule;
            let least = if matches!(rule.act, Act::Might { .. } | Act::Supply { .. }) { -MOST } else { 0 };
            if let Some(by) = rule.act.by() {
                // With a supply added a minus still counts.
                let least = if by.of.is_some() { -MOST } else { least };
                by.n = by.num().at(slot).clamp(least, MOST);
                by.cost = 0;
            }
            if let Some(when) = &mut rule.when {
                when.than = Num { n: when.than.at(slot).clamp(0, MOST), cost: 0 };
            }
            rule
        });
        Card {
            name: self.name.clone(),
            suit: self.suit,
            cost: slot,
            beast: self.beast.map(|b| Beast {
                attack: b.attack.num().at(slot).clamp(if b.attack.of.is_some() { -MOST } else { 0 }, MOST),
                of: b.attack.of,
                per: b.attack.per,
                health: b.health.at(slot).clamp(1, MOST),
                armor: b.armor.at(slot).clamp(0, MOST),
                swift: b.swift,
                pierce: b.pierce,
                splash: b.splash,
            }),
            rules: rules.collect(),
            art: None,
        }
    }

    /// Whether it can be played at all. As strong as one likes: only what
    /// means nothing, or would break the sums, is refused.
    pub fn check(&self) -> Result<(), &'static str> {
        if self.name.trim().is_empty() || self.name.chars().count() > 40 {
            return Err("Имя карты: от 1 до 40 знаков");
        }
        if self.beast.is_some_and(|b| !b.attack.check() || !b.health.check() || !b.armor.check()) {
            return Err("Урон, здоровье или броня вне пределов");
        }
        if self.beast.is_none() {
            if self.rules.is_empty() {
                return Err("Заклинанию нужен хотя бы один навык");
            }
            if self.rules.iter().any(|r| r.on != Trigger::Play) {
                return Err("У заклинания бывает только розыгрыш");
            }
        }
        if self.rules.len() > RULES {
            return Err("Навыков не больше шести");
        }
        for rule in &self.rules {
            let mut act = rule.act;
            if matches!(act, Act::Might { to, .. } if to.lamp()) {
                return Err("У маяка нет урона");
            }
            if act.by().is_some_and(|by| !by.check()) || rule.when.is_some_and(|w| !w.than.check()) {
                return Err("Величина навыка вне пределов");
            }
        }
        Ok(())
    }
}

impl Card {
    /// What a signal needs a lane for: an enemy there, one's own, the beam.
    pub fn aims(&self) -> [bool; 3] {
        let has = |f: &dyn Fn(Act) -> bool| self.rules.iter().any(|r| f(r.act));
        let to = |t: Target| {
            has(&|a| matches!(a, Act::Hit { to, .. } | Act::Heal { to, .. } | Act::Might { to, .. } if to == t))
        };
        [to(Target::Across), to(Target::Own), has(&|a| a == Act::Beam)]
    }
}

/// The game's own plans, by their place.
pub static STOCK: LazyLock<Vec<Own>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../cards.json")).expect("cards.json"));

/// A deck's card: the game's plan `n` in a slot.
pub fn stock(n: usize, slot: i32) -> Card {
    Card { art: Some(n), ..STOCK[n].plan.at(slot) }
}

#[cfg(test)]
#[path = "cards.test.rs"]
mod tests;
