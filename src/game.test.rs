use super::*;
use crate::bot;
use crate::cards::{Beast, Gender, Hue, Num, When};

/// The deck's cards as they were made here: numbers of the test's own.
fn card(name: &str, beast: Option<Beast>, rules: Vec<Rule>) -> Card {
    Card { name: name.into(), color: Color::Red, cost: 4, beast, rules, gender: Gender::M, art: None, nature: None }
}

fn id(s: &State, name: &str) -> usize {
    s.cards.iter().position(|c| c.name == name).unwrap()
}

/// Side 0 to move, the moon out of the way in lane 3, plenty of supplies.
fn still(hand: &[&str]) -> State {
    let mut s = State::stock(1);
    s.cards = Arc::new(vec![
        card("walrus", Some(body(3, 12)), vec![]),
        card("fox", Some(Beast { swift: true, ..body(3, 3) }), vec![]),
        card("ram", Some(Beast { pierce: true, ..body(4, 4) }), vec![]),
        card("bug", Some(Beast { armor: 1, ..body(3, 9) }), vec![]),
        card("spark", None, vec![rule(Trigger::Play, Act::Hit { to: Target::Across, by: n(4) })]),
        card("dew", None, vec![rule(Trigger::Play, Act::Heal { to: Target::MySleep, by: n(4) })]),
        card("lie", None, vec![rule(Trigger::Play, Act::Hit { to: Target::FoeSleep, by: n(3) })]),
    ]);
    for side in &mut s.sides {
        (side.deck, side.spent, side.hand) = (vec![], vec![], vec![]);
    }
    s.side = 0;
    s.turn = 1;
    s.moon = 3;
    s.sides[0].supply = [9; 6];
    s.sides[0].hand = hand.iter().map(|n| id(&s, n)).collect();
    s
}

const PASS: Action = Action::Stock { color: Color::Orange };

fn play(lane: usize) -> Action {
    Action::Play { hand: 0, lane: Some(lane) }
}

#[test]
fn a_new_beast_waits_a_swift_one_fights() {
    let mut s = still(&["walrus"]);
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[1].sleep, SLEEP);
    assert_eq!(s.sides[0].supply[Color::Red as usize], 5);
    s.act(PASS).unwrap();
    s.moon = 3;
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].sleep, SLEEP - 3);

    let mut s = still(&["fox"]);
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[1].sleep, SLEEP - 3);
}

#[test]
fn the_moon_armor_and_pierce() {
    let mut s = still(&[]);
    s.moon = 0;
    let (ram, bug, fox) = (id(&s, "ram"), id(&s, "bug"), id(&s, "fox"));
    put(&mut s, 0, 0, ram);
    put(&mut s, 1, 0, bug);
    // 4 + 2 by the moon − 1 armour = 5 of 9.
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].lanes[0].as_ref().unwrap().health, 4);
    assert_eq!(s.sides[1].sleep, SLEEP);

    let mut s = still(&[]);
    put(&mut s, 0, 1, ram);
    put(&mut s, 1, 1, fox);
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].sleep, SLEEP - 1);
}

#[test]
fn the_opposite_element_is_hit_harder() {
    for (color, left) in [(Color::Red, 9), (Color::Orange, 9), (Color::Green, 7)] {
        let mut s = still(&["spark"]);
        let mut cards = (*s.cards).clone();
        cards[0].color = color;
        s.cards = Arc::new(cards);
        put(&mut s, 0, 0, 2);
        put(&mut s, 1, 0, 0);
        s.sides[0].lanes[0].as_mut().unwrap().attack = 3;
        s.act(PASS).unwrap();
        assert_eq!(s.sides[1].lanes[0].as_ref().unwrap().health, left, "a blow on {color:?}");
        s.act(PASS).unwrap();
        s.sides[0].lanes[0] = None;
        s.act(play(0)).unwrap();
        let spark = if color == Color::Green { 6 } else { 4 };
        assert_eq!(s.sides[1].lanes[0].as_ref().unwrap().health, left - spark, "a signal on {color:?}");
    }
}

#[test]
fn what_is_not_allowed_changes_nothing() {
    let mut s = still(&["spark", "walrus", "dew"]);
    put(&mut s, 0, 2, 0);
    for bad in [
        play(0),                                     // no beast to hit
        Action::Play { hand: 1, lane: Some(2) },     // taken
        Action::Play { hand: 1, lane: None },        // a beast needs a lane
        Action::Play { hand: 1, lane: Some(LANES) }, // no such lane
        Action::Play { hand: 2, lane: Some(0) },     // needs none
        Action::Play { hand: 9, lane: None },
    ] {
        assert!(s.act(bad).is_none(), "{bad:?}");
    }
    s.sides[0].supply = [0; 6];
    assert!(s.act(Action::Play { hand: 2, lane: None }).is_none());
    assert_eq!((s.side, s.turn, s.sides[0].hand.len()), (0, 1, 3));
}

#[test]
fn a_sleep_out_ends_it() {
    let mut s = still(&["lie"]);
    s.sides[1].sleep = 3;
    let ev = s.act(Action::Play { hand: 0, lane: None }).unwrap();
    assert_eq!(ev.last(), Some(&Event::Over { winner: 0 }));
    assert!(s.moves().is_empty());
    assert!(s.act(PASS).is_none());
}

/// Whole duels by the bot: each ends, and no card is lost or doubled.
#[test]
fn duels_end_and_cards_are_kept() {
    for seed in 0..200 {
        let mut s = State::stock(seed);
        while s.winner.is_none() {
            s.act(bot::choose(&s)).unwrap();
            assert!(s.turn < 150, "seed {seed} goes on");
            for side in &s.sides {
                let mut all = [side.hand.clone(), side.deck.clone(), side.spent.clone()].concat();
                all.extend(side.lanes.iter().flatten().map(|a| a.card));
                all.sort();
                assert_eq!(all, (0..s.cards.len()).collect::<Vec<_>>(), "seed {seed}");
            }
        }
    }
}

fn rule(on: Trigger, act: Act) -> Rule {
    Rule { on, act, when: None, many: 1 }
}

fn n(n: i32) -> Amount {
    Amount { n, cost: 0, of: None, per: 1, slain: 0 }
}

/// `still`, with these cards (and no others) and the first in hand.
fn own(cards: Vec<(Beast, Vec<Rule>)>) -> State {
    let cards: Vec<Card> = cards
        .into_iter()
        .map(|(beast, rules)| Card { cost: 0, ..card("x", Some(beast), rules) })
        .collect();
    let mut s = still(&[]);
    s.cards = Arc::new(cards);
    s
}

fn put(s: &mut State, side: usize, lane: usize, card: usize) {
    let b = s.cards[card].beast.unwrap();
    s.sides[side].lanes[lane] = Some(Afloat { card, attack: b.attack, health: b.health, fresh: false, shaken: false, slain: 0 });
}

const fn body(attack: i32, health: i32) -> Beast {
    Beast { attack, of: None, per: 1, slain: 0, health, armor: 0, swift: false, pierce: false, splash: false, restless: false, leech: false }
}

#[test]
fn triggers_go_off() {
    let mut s = own(vec![
        (body(3, 9), vec![rule(Trigger::Kill, Act::Might { to: Target::Own, by: n(2) }), rule(Trigger::Strike, Act::Heal { to: Target::MySleep, by: n(1) })]),
        (body(1, 3), vec![rule(Trigger::Death, Act::Hit { to: Target::Foes, by: n(4) })]),
        (body(1, 9), vec![rule(Trigger::Hurt, Act::Supply { foe: false, color: Some(Hue::Is(Color::Green)), by: n(3) })]),
    ]);
    s.sides[0].sleep = 10;
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 1);
    put(&mut s, 0, 1, 0);
    put(&mut s, 1, 1, 2);
    let fog = s.sides[1].supply[Color::Green as usize];
    s.act(PASS).unwrap();
    let first = s.sides[0].lanes[0].as_ref().unwrap();
    assert_eq!((first.attack, first.health), (5, 5)); // killed: +2; the death's 4
    assert_eq!(s.sides[0].sleep, 12); // two struck
    assert_eq!(s.sides[1].supply[Color::Green as usize], fog + 3 + 1); // hurt once, and the turn's 1
}

#[test]
fn an_amount_grows_with_a_supply() {
    let mut s = own(vec![(body(0, 5), vec![rule(Trigger::Play, Act::Hit { to: Target::FoeSleep, by: Amount { n: 2, cost: 0, of: Some(Hue::Is(Color::Yellow)), per: 2, slain: 0 } })])]);
    s.sides[0].hand = vec![0];
    s.sides[0].supply[Color::Yellow as usize] = 7;
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[1].sleep, SLEEP - 5);
}

/// Two that heal themselves and hurt all whenever hurt: without the
/// chain's end this would never stop.
#[test]
fn an_endless_chain_is_cut() {
    let mad = vec![
        rule(Trigger::Hurt, Act::Heal { to: Target::Own, by: n(99) }),
        rule(Trigger::Hurt, Act::Hit { to: Target::Everyone, by: n(1) }),
    ];
    let mut s = own(vec![(body(1, 50), mad)]);
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 0);
    let mut again = s.clone();
    let ev = s.act(PASS).unwrap();
    let fires = ev.iter().filter(|e| matches!(e, Event::Fire { .. })).count();
    assert_eq!(fires, CHAIN as usize);
    assert!(s.line.is_empty());
    assert_eq!(again.act(PASS).unwrap(), ev);
}

#[test]
fn splash_strikes_all_beasts_the_sleep_only_through_an_empty_lane() {
    let mut s = own(vec![
        (Beast { splash: true, ..body(3, 9) }, vec![rule(Trigger::Kill, Act::Heal { to: Target::MySleep, by: n(1) })]),
        (body(1, 5), vec![]),
        (body(1, 2), vec![]),
    ]);
    s.sides[0].sleep = 10;
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 1);
    put(&mut s, 1, 1, 2);
    put(&mut s, 1, 2, 2);
    let mut open = s.clone();
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].lanes[0].as_ref().unwrap().health, 2);
    assert!(s.living(1, 1).is_none() && s.living(1, 2).is_none());
    assert_eq!(s.sides[1].sleep, SLEEP);
    assert_eq!(s.sides[0].sleep, 11); // one strike, however many it killed

    open.sides[1].lanes[0] = None;
    open.act(PASS).unwrap();
    assert_eq!(open.sides[1].sleep, SLEEP - 3);
    assert!(open.living(1, 1).is_none());
}

#[test]
fn an_attack_follows_a_supply() {
    let mut s = own(vec![(Beast { of: Some(Hue::Is(Color::Yellow)), per: 2, ..body(1, 9) }, vec![])]);
    put(&mut s, 0, 0, 0);
    assert_eq!(s.attack(0, 0), 5); // 1 + 9 / 2
    s.sides[0].supply[Color::Yellow as usize] = 3;
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].sleep, SLEEP - 2);
}

#[test]
fn a_condition_is_looked_at_once_the_price_is_paid() {
    let lit = |when| {
        let hit = Act::Hit { to: Target::FoeSleep, by: n(5) };
        let mut s = own(vec![(body(0, 5), vec![Rule { when: Some(when), ..rule(Trigger::Play, hit) }])]);
        let mut card = s.cards[0].clone();
        card.cost = 4;
        s.cards = Arc::new(vec![card]);
        s.sides[0].hand = vec![0];
        s.sides[1].supply[Color::Green as usize] = 4;
        s.act(play(0)).unwrap(); // Earth: 9 − 4 = 5 left
        s.sides[1].sleep < SLEEP
    };
    let when = |more, n| When { color: Hue::Own, more, than: Num { n, cost: 0 }, foe: None };
    assert!(lit(when(true, 4)));
    assert!(!lit(when(true, 5)) && !lit(when(false, 5)));
    assert!(lit(when(false, 6)));
    assert!(lit(When { foe: Some(Hue::Opposite), ..when(true, 99) }));
    assert!(!lit(When { foe: Some(Hue::Opposite), ..when(false, 0) }));
}

#[test]
fn near_and_aside_are_the_lanes_beside() {
    let mut s = own(vec![
        (body(0, 9), vec![
            rule(Trigger::Turn, Act::Might { to: Target::Near, by: n(1) }),
            rule(Trigger::Turn, Act::Hit { to: Target::Aside, by: n(2) }),
        ]),
        (body(0, 9), vec![]),
    ]);
    s.side = 1;
    put(&mut s, 0, 2, 0);
    for lane in [0, 1, 3, 5] {
        put(&mut s, 0, lane, 1);
    }
    for lane in 0..LANES {
        put(&mut s, 1, lane, 1);
    }
    s.act(PASS).unwrap();
    let attack = |lane: usize| s.sides[0].lanes[lane].as_ref().unwrap().attack;
    assert_eq!([0, 1, 2, 3, 5].map(attack), [0, 1, 0, 1, 0]);
    let health: Vec<i32> = s.sides[1].lanes.iter().flatten().map(|b| b.health).collect();
    assert_eq!(health, [9, 7, 9, 7, 9, 9]);
}

#[test]
fn auras_last_while_the_beast_does_and_add_up() {
    let mut s = own(vec![
        (body(0, 4), vec![rule(Trigger::While, Act::Might { to: Target::Near, by: n(2) }), rule(Trigger::While, Act::Armor { to: Target::Near, by: n(1) })]),
        (body(1, 9), vec![]),
        (body(5, 9), vec![]),
    ]);
    // Between two of them, then beside one.
    put(&mut s, 0, 0, 0);
    put(&mut s, 0, 1, 1);
    s.sides[0].hand = vec![0];
    s.moon = 5;
    put(&mut s, 1, 1, 2);
    put(&mut s, 1, 2, 2);
    let ev = s.act(play(2)).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::Auras { .. })));
    assert_eq!(s.attack(0, 1), 1 + 2 + 2);
    assert_eq!(s.sides[1].lanes[1].as_ref().unwrap().health, 9 - 5);
    // Lane 1 is struck behind both: 5 − 2; then the one in lane 2 dies.
    s.moon = 5;
    s.act(PASS).unwrap();
    assert_eq!(s.sides[0].lanes[1].as_ref().unwrap().health, 9 - 3);
    assert!(s.living(0, 2).is_none());
    assert_eq!((s.attack(0, 1), s.auras[0].armor[1]), (3, 1));
}

/// A blow on many meets the armor as it was before it, whoever falls first.
#[test]
fn a_blow_on_many_is_one_blow() {
    for shield in [0, 1] {
        let mut s = own(vec![
            (body(0, 1), vec![rule(Trigger::While, Act::Armor { to: Target::Near, by: n(2) })]),
            (body(0, 9), vec![]),
            (body(0, 9), vec![rule(Trigger::Play, Act::Hit { to: Target::Foes, by: n(3) })]),
        ]);
        s.sides[0].hand = vec![2];
        put(&mut s, 1, shield, 0);
        put(&mut s, 1, 1 - shield, 1);
        s.glow(&mut vec![]);
        s.act(play(4)).unwrap();
        assert!(s.living(1, shield).is_none());
        assert_eq!(s.sides[1].lanes[1 - shield].as_ref().unwrap().health, 8);
        assert_eq!(s.auras, [Auras::default(); 2]);
    }
}

#[test]
fn a_guard_for_the_sleep_and_louder_signals() {
    let mut s = still(&["lie"]);
    let mut cards = (*s.cards).clone();
    cards.push(card("golem", Some(body(0, 9)), vec![rule(Trigger::While, Act::Guard { by: n(2) })]));
    cards.push(card("candle", Some(body(0, 9)), vec![rule(Trigger::While, Act::Signal { by: n(4) })]));
    s.cards = Arc::new(cards);
    let (golem, candle, walrus) = (id(&s, "golem"), id(&s, "candle"), id(&s, "walrus"));
    put(&mut s, 0, 0, candle);
    put(&mut s, 0, 1, walrus);
    put(&mut s, 1, 5, golem);
    s.glow(&mut vec![]);
    s.act(Action::Play { hand: 0, lane: None }).unwrap();
    // The signal 3 + 4 − 2, the walrus (no signal) 3 − 2, the candle 0.
    assert_eq!(s.sides[1].sleep, SLEEP - 5 - 1);
    // The late melting isn't a blow.
    s.turn = LATE - 1;
    s.sides[0].lanes = [const { None }; LANES];
    s.side = 0;
    let before = s.sides[1].sleep;
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].sleep, before - 1);
}

/// Side 0's beast of 5 in lane 0 against one of 3, with rules for its end.
fn slain(rules: Vec<Rule>) -> State {
    let mut s = own(vec![(body(5, 9), vec![]), (body(1, 3), rules)]);
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 1);
    s.act(PASS).unwrap();
    s
}

fn health(s: &State, side: usize, lane: usize) -> Option<i32> {
    s.sides[side].lanes[lane].as_ref().map(|b| b.health)
}

#[test]
fn the_dead_stay_ghosts_till_a_blow_goes_through() {
    let fading = rule(Trigger::Fade, Act::Hit { to: Target::FoeSleep, by: n(2) });
    let mut s = slain(vec![fading]);
    assert_eq!((health(&s, 1, 0), s.sides[1].sleep), (Some(-2), SLEEP));
    assert!(s.sides[1].spent.is_empty());
    // It doesn't fight.
    s.moon = 3;
    s.act(PASS).unwrap();
    assert_eq!(health(&s, 0, 0), Some(9));
    s.moon = 3;
    s.act(PASS).unwrap();
    // The blow went on to the sleep.
    assert_eq!((health(&s, 1, 0), s.sides[1].sleep, s.sides[0].sleep), (None, SLEEP - 5, SLEEP - 2));
}

#[test]
fn a_beast_put_on_a_ghost_ends_it() {
    let mut s = slain(vec![rule(Trigger::Fade, Act::Might { to: Target::Own, by: n(4) })]);
    s.sides[1].hand = vec![0];
    let ev = s.act(play(0)).unwrap();
    assert!(matches!(ev[..2], [Event::Fade { side: 1, lane: 0 }, Event::Play { side: 1, .. }]));
    // What the ghost left goes to the one in its place; the card is spent (and drawn since).
    assert_eq!((health(&s, 1, 0), s.attack(1, 0)), (Some(9), 9));
}

#[test]
fn healed_above_nothing_a_ghost_is_alive() {
    for (heal, left) in [(1, -1), (2, 0), (3, 1), (9, 3)] {
        let mut s = slain(vec![rule(Trigger::Death, Act::Heal { to: Target::Own, by: n(heal) })]);
        assert_eq!(health(&s, 1, 0), Some(left));
        assert_eq!(s.living(1, 0).is_some(), left > 0);
        // As one just played: waits a turn.
        s.moon = 3;
        s.act(PASS).unwrap();
        assert_eq!(health(&s, 0, 0), Some(9));
    }
}

#[test]
fn killed_unhurt_and_faded_at_once() {
    let mut s = still(&[]);
    let mut cards = (*s.cards).clone();
    cards.push(card("kill", None, vec![rule(Trigger::Play, Act::Kill { to: Target::Across, by: n(9) })]));
    cards.push(card("fade", None, vec![rule(Trigger::Play, Act::Fade { to: Target::Foes })]));
    s.cards = Arc::new(cards);
    let (bug, walrus) = (id(&s, "bug"), id(&s, "walrus"));
    put(&mut s, 1, 0, bug); // 9, armor 1
    put(&mut s, 1, 1, walrus); // 12
    s.sides[0].hand = vec![id(&s, "kill"), id(&s, "fade")];
    assert!(s.act(play(1)).is_none());
    s.act(play(0)).unwrap();
    assert_eq!((health(&s, 1, 0), health(&s, 1, 1)), (Some(0), Some(12)));
    s.act(PASS).unwrap();
    s.act(Action::Play { hand: 0, lane: None }).unwrap();
    assert_eq!((health(&s, 1, 0), health(&s, 1, 1)), (None, Some(12)));
}

#[test]
fn events_tell_all_that_a_log_needs() {
    // The supplies, the sleeps and the hands counted by events alone, as the page's log does.
    for seed in 0..20 {
        let mut s = State::stock(seed);
        let Event::Start { side, supply: mut had, sleep, .. } = s.start() else { panic!() };
        assert_eq!(side, s.side);
        let (mut sleeps, mut hands) = ([sleep; 2], [s.sides[0].hand.len(), s.sides[1].hand.len()]);
        while s.winner.is_none() {
            let action = crate::bot::choose(&s);
            for e in s.act(action).unwrap() {
                match e {
                    Event::Turn { side, .. } => had[side].iter_mut().for_each(|n| *n = (*n + 1).min(MOST)),
                    Event::Draw { side, n } => hands[side] += n,
                    Event::Play { side, card, .. } => {
                        hands[side] -= 1;
                        had[side][s.cards[card].color as usize] -= s.cards[card].cost;
                    }
                    Event::Stock { side, color } => had[side][color as usize] = (had[side][color as usize] + FILL).min(MOST),
                    Event::Supply { side, supply } => had[side] = supply,
                    Event::Sleep { side, sleep } => sleeps[side] = sleep,
                    _ => {}
                }
            }
            for side in 0..2 {
                assert_eq!((had[side], sleeps[side], hands[side]), (s.sides[side].supply, s.sides[side].sleep, s.sides[side].hand.len()));
            }
        }
    }
}

#[test]
fn a_restless_ghost_bears_one_hit() {
    let mut s = own(vec![(body(4, 9), vec![]), (Beast { restless: true, ..body(1, 2) }, vec![])]);
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 1);
    let blow = |s: &mut State| {
        s.moon = 3;
        let ev = s.act(PASS).unwrap();
        s.act(PASS).unwrap();
        (ev.contains(&Event::Hold { side: 1, lane: 0 }), health(s, 1, 0), s.sides[1].sleep)
    };
    assert_eq!(blow(&mut s), (false, Some(-2), SLEEP)); // dead
    assert_eq!(blow(&mut s), (true, Some(-2), SLEEP - 4)); // stays, but bars no way
    assert_eq!(blow(&mut s), (false, None, SLEEP - 8));
}

#[test]
fn another_dead_is_seen_by_all_the_living() {
    let sees = || vec![rule(Trigger::Loss, Act::Might { to: Target::Own, by: n(1) })];
    let mut s = own(vec![(body(3, 9), sees()), (body(0, 2), sees())]);
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 1); // dies: its own death isn't another's
    put(&mut s, 0, 1, 0);
    put(&mut s, 1, 4, 0);
    s.moon = 3;
    s.act(PASS).unwrap();
    let attack = |side: usize, lane: usize| s.sides[side].lanes[lane].as_ref().unwrap().attack;
    assert_eq!((attack(0, 0), attack(0, 1), attack(1, 4), attack(1, 0)), (4, 4, 4, 0));
}

#[test]
fn the_killed_are_counted_own_and_enemy() {
    let per = |slain| Amount { slain, ..n(0) };
    let all = rule(Trigger::Strike, Act::Hit { to: Target::Everyone, by: n(2) });
    let mut s = own(vec![
        (Beast { slain: 3, ..body(2, 9) }, vec![all, rule(Trigger::Strike, Act::Heal { to: Target::MySleep, by: per(5) })]),
        (body(0, 2), vec![]),
    ]);
    s.sides[0].sleep = 10;
    put(&mut s, 0, 0, 0);
    for (side, lane) in [(1, 0), (0, 1), (1, 2)] {
        put(&mut s, side, lane, 1);
    }
    s.moon = 3;
    let ev = s.act(PASS).unwrap();
    // One by the blow, two by the rule, one of them its own side's; the next rule knows.
    assert_eq!((s.sides[0].lanes[0].as_ref().unwrap().slain, s.attack(0, 0), s.sides[0].sleep), (3, 2 + 9, 25));
    assert!(ev.contains(&Event::Slain { side: 0, lane: 0, slain: 1 }) && ev.contains(&Event::Slain { side: 0, lane: 0, slain: 3 }));

    // A signal counts those of its rules before; a ghost gone keeps its count for its last word.
    let mut s = own(vec![(body(0, 2), vec![])]);
    let spell = card("x", None, vec![rule(Trigger::Play, Act::Hit { to: Target::Everyone, by: n(5) }), rule(Trigger::Play, Act::Heal { to: Target::MySleep, by: per(4) })]);
    s.cards = Arc::new([(*s.cards).clone(), vec![Card { cost: 0, ..spell }]].concat());
    s.sides[0].sleep = 10;
    (0..2).for_each(|side| put(&mut s, side, 5, 0));
    s.sides[0].hand = vec![1];
    s.act(Action::Play { hand: 0, lane: None }).unwrap();
    assert_eq!(s.sides[0].sleep, 18);
}

#[test]
fn a_ghost_gone_knows_whom_it_killed() {
    let mut s = own(vec![(body(0, 2), vec![rule(Trigger::Fade, Act::Heal { to: Target::MySleep, by: Amount { slain: 4, ..n(0) } })])]);
    put(&mut s, 0, 0, 0);
    s.sides[0].sleep = 10;
    let ghost = s.sides[0].lanes[0].as_mut().unwrap();
    (ghost.health, ghost.slain) = (-1, 2);
    s.sides[0].hand = vec![0];
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[0].sleep, 18);
}

#[test]
fn several_of_the_strongest_and_the_weakest() {
    for (to, hurt) in [(Target::Strongest, [0, 3]), (Target::Weakest, [1, 2])] {
        let mut s = own(vec![(body(0, 9), vec![Rule { many: 2, ..rule(Trigger::Play, Act::Hit { to, by: n(1) }) }]), (body(0, 8), vec![]), (body(0, 5), vec![])]);
        for (lane, card) in [(0, 1), (1, 2), (2, 2), (3, 1), (4, 1)] {
            put(&mut s, 1, lane, card);
        }
        s.sides[0].hand = vec![0];
        let ev = s.act(play(5)).unwrap();
        let lanes: Vec<usize> = ev.iter().filter_map(|e| if let Event::Health { side: 1, lane, .. } = e { Some(*lane) } else { None }).collect();
        assert_eq!(lanes, hurt, "{to:?}");
    }
}

#[test]
fn the_betrayed_are_struck_by_their_own() {
    let mut s = own(vec![(body(0, 9), vec![rule(Trigger::Play, Act::Betray { to: Target::Foes })]), (body(4, 9), vec![]), (body(1, 9), vec![rule(Trigger::While, Act::Guard { by: n(1) })])]);
    put(&mut s, 1, 1, 1);
    put(&mut s, 1, 2, 2);
    put(&mut s, 1, 3, 1);
    s.sides[1].lanes[3].as_mut().unwrap().health = -1; // ghosts don't
    s.sides[0].hand = vec![0];
    s.act(play(0)).unwrap();
    assert_eq!((s.sides[1].sleep, s.sides[0].sleep), (SLEEP - 3, SLEEP));
}

#[test]
fn a_leech_heals_by_the_harm_done() {
    // Of a blow of 6: what the beast had and, through it, what the sleep lost; up to its own health.
    for (pierce, foe, healed) in [(false, 2, 2), (true, 2, 6), (false, 9, 6), (false, 0, 6)] {
        let mut s = own(vec![(Beast { leech: true, pierce, ..body(6, 9) }, vec![]), (body(0, foe), vec![])]);
        put(&mut s, 0, 0, 0);
        if foe > 0 {
            put(&mut s, 1, 0, 1);
        }
        s.moon = 3;
        s.sides[0].lanes[0].as_mut().unwrap().health = 1;
        s.act(PASS).unwrap();
        assert_eq!(health(&s, 0, 0), Some(1 + healed), "{pierce} {foe}");
    }
}
