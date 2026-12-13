//! A card is data: its numbers, and rules "on a trigger, do this to that,
//! so much". It's made as a `Plan`, with neither price nor color: the
//! place of the deck it's put in gives both. A place is a color and a slot,
//! 1 to 12: the slot is the price, and the card's numbers grow with it;
//! the color, weak, middling or strong by the slot, is an emotion
//! (`Mood`), that adds its own to whatever card is there. `Plan::at` makes
//! of these the `Card` the rules of the game know. The game's own plans
//! are `cards.json`, the emotions `moods.json`. A beast may have a `Trait`
//! too (`traits.json`), the player's choice: `Card::with`. The page makes a card's
//! words of it.

use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Red,
    Green,
    Yellow,
    Blue,
    Orange,
    Violet,
}

pub const COLORS: [Color; 6] =
    [Color::Red, Color::Green, Color::Yellow, Color::Blue, Color::Orange, Color::Violet];

impl Color {
    /// Anger and fear, joy and sorrow, trust and disgust.
    pub fn opposite(self) -> Color {
        match self {
            Color::Red => Color::Green,
            Color::Green => Color::Red,
            Color::Yellow => Color::Blue,
            Color::Blue => Color::Yellow,
            Color::Orange => Color::Violet,
            Color::Violet => Color::Orange,
        }
    }
}

/// A color a rule speaks of: a plan has none of its own, so it may say
/// "that of the place I'm in".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hue {
    Own,
    Opposite,
    #[serde(untagged)]
    Is(Color),
}

impl Hue {
    pub fn of(self, own: Color) -> Color {
        match self {
            Hue::Own => own,
            Hue::Opposite => own.opposite(),
            Hue::Is(color) => color,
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
    /// It's a ghost now.
    Death,
    /// Its ghost is gone.
    Fade,
    /// Another beast, of either side, has died.
    Loss,
    /// Not a moment: holds all the while the beast is in play (`Act::lasts`).
    While,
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
    /// One's own in the lanes beside.
    Near,
    /// The enemies in the lanes beside.
    Aside,
    MySleep,
    FoeSleep,
}

impl Target {
    fn sleep(self) -> bool {
        matches!(self, Target::MySleep | Target::FoeSleep)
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
/// more for each `per` of its owner's `of`, and `slain` more for each beast
/// the card has killed, of either side (a signal: by its rules before).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Amount {
    pub n: i32,
    #[serde(default, skip_serializing_if = "none")]
    pub cost: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Hue>,
    #[serde(default = "one")]
    pub per: i32,
    #[serde(default, skip_serializing_if = "none")]
    pub slain: i32,
}

fn one() -> i32 {
    1
}

fn single(n: &i32) -> bool {
    *n == 1
}

impl Amount {
    /// More than its number: a minus there still counts.
    fn grows(self) -> bool {
        self.of.is_some() || self.slain > 0
    }

    fn num(self) -> Num {
        Num { n: self.n, cost: self.cost }
    }

    fn check(self) -> bool {
        self.num().check() && (1..=9).contains(&self.per) && (0..=9).contains(&self.slain)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Act {
    /// A ghost hit is gone.
    Hit { to: Target, by: Amount },
    /// A ghost healed above 0 is alive again.
    Heal { to: Target, by: Amount },
    /// Attack up (or down); `While`: only as long as the rule's beast is there.
    Might { to: Target, by: Amount },
    /// A supply (none named: each) up or down, one's own or the enemy's.
    Supply { foe: bool, color: Option<Hue>, by: Amount },
    Draw { by: Amount },
    /// The moon turns to this (the chosen) lane.
    Moon,
    /// The living of no more health than this die, unhurt: ghosts at 0.
    Kill { to: Target, by: Amount },
    /// Ghosts are gone; the living aren't touched.
    Fade { to: Target },
    /// The living strike their own keeper's sleep, as hard as they strike (the moon aside).
    Betray { to: Target },
    /// The next three are only `While`. Armor up (or down).
    Armor { to: Target, by: Amount },
    /// Every blow on its owner's sleep is so much weaker.
    Guard { by: Amount },
    /// Every hit of its owner's signals is so much stronger.
    Signal { by: Amount },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub on: Trigger,
    #[serde(flatten)]
    pub act: Act,
    /// How many of the strongest (the weakest) it is done to.
    #[serde(default = "one", skip_serializing_if = "single")]
    pub many: i32,
    /// Only if so, when its turn to act comes (a card's price is paid by then).
    #[serde(default, rename = "if", skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
}

/// The owner's supply of `color` more (or less) than a number, or than the
/// enemy's of `foe`; equal is neither.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct When {
    pub color: Hue,
    pub more: bool,
    #[serde(default)]
    pub than: Num,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foe: Option<Hue>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Beast {
    pub attack: i32,
    /// And one more for each `per` of its owner's `of`, as that is now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Hue>,
    #[serde(default = "one")]
    pub per: i32,
    /// And so many for each it has killed.
    #[serde(default)]
    pub slain: i32,
    pub health: i32,
    /// Every hit on it is so much weaker.
    #[serde(default)]
    pub armor: i32,
    /// Fights the turn it's played.
    #[serde(default)]
    pub swift: bool,
    /// What's left of a blow that kills goes on to the sleep.
    #[serde(default)]
    pub pierce: bool,
    /// Strikes every enemy beast, not only the one across.
    #[serde(default)]
    pub splash: bool,
    /// Heals by the harm its blow has done, to beasts and the sleep.
    #[serde(default)]
    pub leech: bool,
    /// Its ghost bears the first hit.
    #[serde(default)]
    pub restless: bool,
}

/// A card in play: a plan at its slot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct Card {
    pub name: String,
    pub color: Color,
    pub cost: i32,
    /// None: a signal, done once and gone.
    pub beast: Option<Beast>,
    pub rules: Vec<Rule>,
    pub gender: Gender,
    /// Its picture, if it has one.
    pub art: Option<usize>,
    /// One of `TRAITS`.
    #[serde(rename = "trait")]
    pub nature: Option<usize>,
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
    #[serde(default)]
    pub leech: bool,
}

/// Of the name, for the emotion's word before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    M,
    F,
    N,
    /// Many.
    P,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub name: String,
    pub gender: Gender,
    #[serde(default)]
    pub beast: Option<Body>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

/// What an emotion of one strength adds to a card.
#[derive(Debug, Serialize, Deserialize)]
pub struct Mood {
    /// The card's word: of he, she, it, they.
    pub names: [String; 4],
    /// To a beast's numbers.
    #[serde(default)]
    pub attack: i32,
    #[serde(default)]
    pub health: i32,
    #[serde(default)]
    pub armor: i32,
    pub beast: Vec<Rule>,
    pub signal: Vec<Rule>,
}

/// What a beast is like whatever it feels: the deck's player gives it, and
/// it takes as it gives. Numbers and simple properties only.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
#[derive(Default)]
pub struct Trait {
    pub names: [String; 4],
    /// In hundredths of what the beast has; a change of 1 at least.
    pub attack: i32,
    pub health: i32,
    pub armor: i32,
    pub swift: bool,
    pub pierce: bool,
    pub splash: bool,
    pub restless: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Place {
    pub color: Color,
    pub slot: i32,
}

/// The game's own plan; the place it has in the game's deck, if it's there.
#[derive(Debug, Serialize, Deserialize)]
pub struct Own {
    #[serde(default)]
    pub place: Option<Place>,
    #[serde(default)]
    pub art: Option<usize>,
    /// Its trait in the game's deck.
    #[serde(default, rename = "trait")]
    pub nature: Option<usize>,
    #[serde(flatten)]
    pub plan: Plan,
}

/// Beasts of a deck that may have a trait, each another one.
pub const NATURES: usize = 6;
pub const RULES: usize = 6;
pub const MOST: i32 = 99;
pub const SLOTS: i32 = 12;
/// A number grows by no more halves of the price than this.
pub const GROWTH: i32 = 6;
/// The last slot of each strength: six weak, four middling, two strong.
pub const STRENGTHS: [i32; 3] = [6, 10, SLOTS];

impl Place {
    pub fn check(self) -> bool {
        (1..=SLOTS).contains(&self.slot)
    }

    pub fn mood(self) -> &'static Mood {
        let strength = STRENGTHS.iter().position(|&last| self.slot <= last).unwrap_or(2);
        &MOODS[self.color as usize][strength]
    }
}

impl Act {
    /// May it be done at a moment; may it last.
    fn lasts(self) -> [bool; 2] {
        match self {
            Act::Might { .. } => [true, true],
            Act::Armor { .. } | Act::Guard { .. } | Act::Signal { .. } => [false, true],
            _ => [true, false],
        }
    }

    fn by(&mut self) -> Option<&mut Amount> {
        match self {
            Act::Hit { by, .. } | Act::Heal { by, .. } | Act::Might { by, .. } | Act::Supply { by, .. } | Act::Draw { by }
            | Act::Kill { by, .. } | Act::Armor { by, .. } | Act::Guard { by } | Act::Signal { by } => Some(by),
            Act::Moon | Act::Fade { .. } | Act::Betray { .. } => None,
        }
    }
}

impl Plan {
    pub fn at(&self, place: Place) -> Card {
        let (slot, mood) = (place.slot, place.mood());
        let added = if self.beast.is_some() { &mood.beast } else { &mood.signal };
        let rules = self.rules.iter().chain(added).map(|&rule| {
            let mut rule = rule;
            let least = if matches!(rule.act, Act::Might { .. } | Act::Supply { .. } | Act::Armor { .. }) { -MOST } else { 0 };
            if let Some(by) = rule.act.by() {
                let least = if by.grows() { -MOST } else { least };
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
            gender: self.gender,
            color: place.color,
            cost: slot,
            beast: self.beast.map(|b| Beast {
                attack: (b.attack.num().at(slot) + mood.attack).clamp(if b.attack.grows() { -MOST } else { 0 }, MOST),
                of: b.attack.of,
                per: b.attack.per,
                slain: b.attack.slain,
                health: (b.health.at(slot) + mood.health).clamp(1, MOST),
                armor: (b.armor.at(slot) + mood.armor).clamp(0, MOST),
                swift: b.swift,
                pierce: b.pierce,
                splash: b.splash,
                leech: b.leech,
                restless: false,
            }),
            rules: rules.collect(),
            art: None,
            nature: None,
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
            if matches!(act, Act::Might { to, .. } | Act::Armor { to, .. } if to.sleep()) {
                return Err("У сна нет ни урона, ни брони");
            }
            if matches!(act, Act::Kill { to, .. } | Act::Fade { to } | Act::Betray { to } if to.sleep()) {
                return Err("Умерщвление, забвение и предательство — только для существ");
            }
            if matches!(act, Act::Fade { to: Target::Strongest | Target::Weakest }) {
                return Err("Самый здоровый и самый слабый — всегда живые, забвение им не грозит");
            }
            if !(1..=6).contains(&rule.many) {
                return Err("Целей бывает от одной до шести");
            }
            if !act.lasts()[(rule.on == Trigger::While) as usize] {
                return Err("«Пока на поле» бывают только сила, броня, защита сна и урон заклинаний");
            }
            if act.by().is_some_and(|by| !by.check()) || rule.when.is_some_and(|w| !w.than.check()) {
                return Err("Величина навыка вне пределов");
            }
        }
        Ok(())
    }
}

impl Beast {
    /// The least its attack may be: what's added to it later may make up for a minus.
    pub fn least(&self) -> i32 {
        if self.of.is_some() || self.slain > 0 { -MOST } else { 0 }
    }
}

impl Trait {
    /// A beast that is so already gets nothing for what it would lose.
    pub fn fits(&self, plan: &Plan) -> bool {
        plan.beast.is_some_and(|b| !(self.swift && b.swift || self.pierce && b.pierce || self.splash && b.splash))
    }
}

/// `n` and so many hundredths of it.
fn share(n: i32, part: i32) -> i32 {
    n + part.signum() * (n * part / 100).abs().max(1)
}

impl Card {
    /// Whether it matters how many it has killed.
    pub fn counts(&self) -> bool {
        self.beast.is_some_and(|b| b.slain > 0) || self.rules.iter().any(|r| { r.act }.by().is_some_and(|by| by.slain > 0))
    }

    /// With this trait, if it has any.
    pub fn with(mut self, nature: Option<usize>) -> Card {
        if let (Some(t), Some(b)) = (nature.map(|n| &TRAITS[n]), &mut self.beast) {
            b.attack = share(b.attack, t.attack).clamp(b.least(), MOST);
            b.health = share(b.health, t.health).clamp(1, MOST);
            b.armor = (b.armor + t.armor).clamp(0, MOST);
            b.swift |= t.swift;
            b.pierce |= t.pierce;
            b.splash |= t.splash;
            b.restless |= t.restless;
            self.nature = nature;
        }
        self
    }

    /// What a signal needs a lane for: an enemy there, one's own, the moon.
    pub fn aims(&self) -> [bool; 3] {
        let has = |f: &dyn Fn(Act) -> bool| self.rules.iter().any(|r| f(r.act));
        let to = |t: Target| {
            has(&|a| matches!(a, Act::Hit { to, .. } | Act::Heal { to, .. } | Act::Might { to, .. } | Act::Kill { to, .. } | Act::Fade { to } | Act::Betray { to } if to == t))
        };
        [to(Target::Across), to(Target::Own), has(&|a| a == Act::Moon)]
    }
}

/// The game's own plans, by their place.
pub static STOCK: LazyLock<Vec<Own>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../cards.json")).expect("cards.json"));

/// The emotions, by color (as in `COLORS`) and strength.
pub static MOODS: LazyLock<[[Mood; 3]; COLORS.len()]> =
    LazyLock::new(|| serde_json::from_str(include_str!("../moods.json")).expect("moods.json"));

pub static TRAITS: LazyLock<Vec<Trait>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../traits.json")).expect("traits.json"));

/// The game's plan `n` in a place.
pub fn stock(n: usize, place: Place) -> Card {
    Card { art: STOCK[n].art, ..STOCK[n].plan.at(place) }
}

/// The game's own deck: its plans that have a place, and their traits.
pub fn deck() -> impl Iterator<Item = (usize, Place, Option<usize>)> {
    STOCK.iter().enumerate().filter_map(|(n, own)| Some((n, own.place?, own.nature)))
}

#[cfg(test)]
#[path = "cards.test.rs"]
mod tests;
