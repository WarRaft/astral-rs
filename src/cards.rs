//! The cards: data only. What they do is `game::State::run`; their words
//! are made by the page from the same data, so the two never disagree.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Suit {
    Light,
    Tide,
    Iron,
    Fog,
}

pub const SUITS: [Suit; 4] = [Suit::Light, Suit::Tide, Suit::Iron, Suit::Fog];

/// One thing a card does, for its owner.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "op", content = "n", rename_all = "snake_case")]
pub enum Op {
    /// The enemy beast in the chosen lane is hit.
    HitLane(i32),
    /// Every enemy beast is hit.
    HitFleet(i32),
    HitLamp(i32),
    HealLamp(i32),
    /// Own beasts mended, up to what they were built with.
    HealFleet(i32),
    /// The enemy loses so much of each supply.
    Drain(i32),
    Draw(i32),
    /// The beam turns to the chosen lane.
    Beam,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Beast {
    pub attack: i32,
    pub health: i32,
    /// Every hit on it is so much weaker.
    pub armor: i32,
    /// Fights the turn it's launched.
    pub swift: bool,
    /// What's left of a blow that sinks a beast goes on to the lamp.
    pub pierce: bool,
}

#[derive(Debug, Serialize)]
pub struct Card {
    pub name: &'static str,
    pub suit: Suit,
    pub cost: i32,
    /// None: a signal, done once and gone.
    pub beast: Option<Beast>,
    /// When played.
    pub play: &'static [Op],
    /// At the start of each of its owner's turns, while it floats.
    pub each: &'static [Op],
}

const fn health(attack: i32, health: i32) -> Beast {
    Beast { attack, health, armor: 0, swift: false, pierce: false }
}

impl Beast {
    const fn armor(self, armor: i32) -> Beast {
        Beast { armor, ..self }
    }
    const fn swift(self) -> Beast {
        Beast { swift: true, ..self }
    }
    const fn pierce(self) -> Beast {
        Beast { pierce: true, ..self }
    }
}

const fn beast(name: &'static str, suit: Suit, cost: i32, beast: Beast, play: &'static [Op], each: &'static [Op]) -> Card {
    Card { name, suit, cost, beast: Some(beast), play, each }
}

const fn signal(name: &'static str, suit: Suit, cost: i32, play: &'static [Op]) -> Card {
    Card { name, suit, cost, beast: None, play, each: &[] }
}

use Op::*;
use Suit::*;

/// A card's number is its place here; each keeper's deck is one of each.
pub static CARDS: [Card; 24] = [
    signal("Искра", Light, 1, &[HitLane(4)]),
    beast("Мотылёк-фонарщик", Light, 2, health(3, 5), &[Beam], &[]),
    signal("Поворот линзы", Light, 3, &[Beam, HitLamp(4)]),
    beast("Зеркальный олень", Light, 4, health(3, 8), &[], &[HitLamp(1)]),
    signal("Белая вспышка", Light, 5, &[HitFleet(4)]),
    beast("Солнечный кит", Light, 7, health(6, 16), &[HitFleet(2)], &[]),
    signal("Утренняя роса", Tide, 1, &[HealLamp(6)]),
    beast("Краб-знахарь", Tide, 2, health(1, 8), &[], &[HealLamp(1)]),
    signal("Попутный прибой", Tide, 3, &[HealFleet(5), HealLamp(3)]),
    beast("Старый морж", Tide, 4, health(3, 12), &[], &[]),
    signal("Большой отлив", Tide, 5, &[Drain(1), HealLamp(8)]),
    beast("Медуза-матерь", Tide, 7, health(5, 20), &[], &[HealFleet(2)]),
    beast("Кованый ёж", Iron, 1, health(1, 5).armor(1), &[], &[]),
    beast("Медный баран", Iron, 2, health(4, 4).pierce(), &[], &[]),
    signal("Брошенный якорь", Iron, 3, &[HitLane(8)]),
    beast("Клёпаный жук", Iron, 4, health(3, 9).armor(1), &[], &[]),
    beast("Журавль-гарпун", Iron, 5, health(5, 9).pierce(), &[], &[]),
    beast("Черепаха-крепость", Iron, 7, health(6, 14).armor(2), &[], &[]),
    signal("Ложный огонь", Fog, 1, &[HitLamp(3)]),
    beast("Туманный лис", Fog, 2, health(3, 3).swift(), &[], &[]),
    signal("Контрабанда", Fog, 3, &[Draw(2), Drain(1)]),
    beast("Сова без тени", Fog, 4, health(4, 7).swift(), &[], &[]),
    beast("Хор угрей", Fog, 5, health(3, 10), &[], &[HitLamp(2)]),
    beast("Спящий остров", Fog, 7, health(7, 12).swift(), &[], &[]),
];
