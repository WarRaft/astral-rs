//! A card is data: its numbers, and rules "on a trigger, do this to that,
//! so much". The ones that come with the game are `cards.json`, the same
//! form the editor makes (`Card`); the page makes a card's words of it.

use serde::{Deserialize, Serialize};
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Suit {
    Light,
    Tide,
    Iron,
    Fog,
}

pub const SUITS: [Suit; 4] = [Suit::Light, Suit::Tide, Suit::Iron, Suit::Fog];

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

/// So much: `n`, and one more for each `per` of its owner's `of`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Amount {
    pub n: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Suit>,
    #[serde(default = "one")]
    pub per: i32,
}

fn one() -> i32 {
    1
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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Beast {
    pub attack: i32,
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
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Card {
    pub name: String,
    pub suit: Suit,
    pub cost: i32,
    /// None: a signal, done once and gone.
    #[serde(default)]
    pub beast: Option<Beast>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

pub const RULES: usize = 6;
pub const MOST: i32 = 99;

impl Card {
    /// What a signal needs a lane for: an enemy there, one's own, the beam.
    pub fn aims(&self) -> [bool; 3] {
        let has = |f: &dyn Fn(Act) -> bool| self.rules.iter().any(|r| f(r.act));
        let to = |t: Target| {
            has(&|a| matches!(a, Act::Hit { to, .. } | Act::Heal { to, .. } | Act::Might { to, .. } if to == t))
        };
        [to(Target::Across), to(Target::Own), has(&|a| a == Act::Beam)]
    }

    /// Whether it can be played at all. As strong as one likes: only what
    /// means nothing, or would break the sums, is refused.
    pub fn check(&self) -> Result<(), &'static str> {
        let within = |n: i32, least: i32| (least..=MOST).contains(&n);
        if self.name.trim().is_empty() || self.name.chars().count() > 40 {
            return Err("Имя карты: от 1 до 40 знаков");
        }
        if !within(self.cost, 0) {
            return Err("Цена: от 0 до 99");
        }
        match &self.beast {
            Some(b) if !within(b.attack, 0) || !within(b.health, 1) || !within(b.armor, 0) => {
                return Err("Урон и броня: от 0 до 99, здоровье: от 1 до 99");
            }
            None if self.rules.is_empty() => return Err("Заклинанию нужен хотя бы один навык"),
            None if self.rules.iter().any(|r| r.on != Trigger::Play) => {
                return Err("У заклинания бывает только розыгрыш");
            }
            _ => {}
        }
        if self.rules.len() > RULES {
            return Err("Навыков не больше шести");
        }
        for rule in &self.rules {
            let (by, least) = match rule.act {
                Act::Might { to, .. } if to.lamp() => return Err("У маяка нет урона"),
                Act::Hit { by, .. } | Act::Heal { by, .. } | Act::Draw { by } => (by, 0),
                Act::Might { by, .. } | Act::Supply { by, .. } => (by, -MOST),
                Act::Beam => continue,
            };
            if !within(by.n, least) || !(1..=9).contains(&by.per) {
                return Err("Величина навыка вне пределов");
            }
        }
        Ok(())
    }
}

/// The game's own cards, by their place.
pub static STOCK: LazyLock<Arc<Vec<Card>>> =
    LazyLock::new(|| Arc::new(serde_json::from_str(include_str!("../cards.json")).expect("cards.json")));

#[cfg(test)]
#[path = "cards.test.rs"]
mod tests;
