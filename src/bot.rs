//! The machine keeper: tries each move it may make and takes the one that
//! leaves it best off. It looks only at what a player would see: not the
//! other's hand, nor what either draws. Cards it's never seen are judged by
//! their rules.

use crate::cards::{Act, Amount, Color, Rule, Target, Trigger};
use crate::game::{Action, MOON, LANES, State};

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
    // The lower the sleep, the dearer each point of it.
    let mut v = 12.0 * (me.sleep as f64).sqrt();
    v += me.hand.len() as f64 * 1.2;
    v += me.supply.iter().map(|&n| (n as f64).min(8.0) * 0.7).sum::<f64>();
    // A blow a turn kept off; a signal every few.
    v += s.auras[side].guard.min(20) as f64 * 2.0 + s.auras[side].signal.min(20) as f64 * 0.8;
    for lane in 0..LANES {
        let Some(beast) = &me.lanes[lane] else { continue };
        if !beast.alive() {
            // It may yet come back; and something may be left for its end.
            v += (2.0 + beast.health as f64 * 0.2).max(0.0);
            let last = s.cards[beast.card].rules.iter().filter(|r| r.on == Trigger::Fade);
            v += last.map(|r| promise(s, side, r, s.cards[beast.card].color, beast.slain)).sum::<f64>();
            continue;
        }
        let Some(built) = s.cards[beast.card].beast else { continue };
        let attack = (s.attack(side, lane) + if s.moon == lane { MOON } else { 0 }) as f64;
        // A beast is worth the blows it'll live to strike.
        v += attack * 1.1 + beast.health as f64 * 0.45 + (built.armor + s.auras[side].armor[lane]).max(0) as f64 * 1.5;
        v += s.cards[beast.card].rules.iter().map(|r| promise(s, side, r, s.cards[beast.card].color, beast.slain)).sum::<f64>();
        if s.living(1 - side, lane).is_none() {
            v += attack * 0.8;
        }
        if built.leech {
            v += attack * 0.4;
        }
        if built.splash {
            let more = (0..LANES).filter(|&l| l != lane && s.living(1 - side, l).is_some()).count();
            v += attack * (0.3 + 0.5 * more as f64);
        }
    }
    v
}

/// What a rule of a beast in play may yet do for its owner, roughly.
fn promise(s: &State, side: usize, rule: &Rule, own: Color, slain: i32) -> f64 {
    let often = match rule.on {
        Trigger::Play => return 0.0,
        // Counted already where it shines; a little for those to come.
        Trigger::While => 0.3,
        Trigger::Turn => 1.5,
        Trigger::Strike => 1.2,
        Trigger::Hurt | Trigger::Loss => 0.8,
        Trigger::Kill | Trigger::Death | Trigger::Fade => 0.6,
    };
    let much = |by: Amount| {
        s.amount(side, by, own, slain).clamp(-20, 20) as f64
    };
    // How many it reaches, and whose: a harm to a foe is a good.
    let reach = |to: Target| match to {
        Target::Own => -0.5,
        Target::MySleep => -1.0,
        Target::Allies | Target::Near => -1.0,
        Target::Everyone => 0.0,
        Target::Across | Target::Aside | Target::Strongest | Target::Weakest => 0.5,
        Target::Foes | Target::FoeSleep => 1.0,
    };
    // What doesn't hold now may later.
    let likely = if s.holds(side, rule, own) { 1.0 } else { 0.4 };
    often * likely * match rule.act {
        Act::Hit { to, by } => much(by) * reach(to),
        Act::Heal { to, by } | Act::Might { to, by } | Act::Armor { to, by } => -much(by) * reach(to),
        Act::Supply { foe, color, by } => much(by) * if foe { -0.6 } else { 0.6 } * if color.is_none() { 3.0 } else { 1.0 },
        Act::Draw { by } => much(by),
        Act::Kill { to, by } => much(by) * reach(to) * 0.7,
        Act::Fade { to } => reach(to),
        Act::Betray { to } => 4.0 * reach(to),
        Act::Moon => 0.5,
        Act::Guard { .. } | Act::Signal { .. } => 0.0,
    }
}
