use super::*;
use crate::bot;
use crate::cards::{Beast, Rule};

fn id(name: &str) -> usize {
    CARDS.iter().position(|c| c.name == name).unwrap()
}

/// Side 0 to move, the beam out of the way in lane 3, plenty of supplies.
fn still(hand: &[&str]) -> State {
    let mut s = State::stock(1);
    s.side = 0;
    s.turn = 1;
    s.beam = 3;
    s.sides[0].supply = [9; 4];
    s.sides[0].hand = hand.iter().map(|n| id(n)).collect();
    s
}

fn float(name: &str) -> Option<Afloat> {
    let card = id(name);
    let beast = CARDS[card].beast.unwrap();
    Some(Afloat { card, attack: beast.attack, health: beast.health, fresh: false })
}

const PASS: Action = Action::Stock { suit: Suit::Light };

fn play(lane: usize) -> Action {
    Action::Play { hand: 0, lane: Some(lane) }
}

#[test]
fn a_new_beast_waits_a_swift_one_fights() {
    let mut s = still(&["Старый морж"]);
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[1].flame, FLAME);
    assert_eq!(s.sides[0].supply[Suit::Tide as usize], 5);
    s.act(PASS).unwrap();
    s.beam = 3;
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].flame, FLAME - 3);

    let mut s = still(&["Туманный лис"]);
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[1].flame, FLAME - 3);
}

#[test]
fn the_beam_armor_and_pierce() {
    let mut s = still(&[]);
    s.beam = 0;
    s.sides[0].lanes[0] = float("Медный баран");
    s.sides[1].lanes[0] = float("Клёпаный жук");
    // 4 + 2 by the beam − 1 armour = 5 of 9.
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].lanes[0].as_ref().unwrap().health, 4);
    assert_eq!(s.sides[1].flame, FLAME);

    let mut s = still(&[]);
    s.sides[0].lanes[1] = float("Медный баран");
    s.sides[1].lanes[1] = float("Туманный лис");
    s.act(PASS).unwrap();
    assert_eq!(s.sides[1].flame, FLAME - 1);
}

#[test]
fn what_is_not_allowed_changes_nothing() {
    let mut s = still(&["Искра", "Старый морж", "Утренняя роса"]);
    s.sides[0].lanes[2] = float("Краб-знахарь");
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
    s.sides[0].supply = [0; 4];
    assert!(s.act(Action::Play { hand: 2, lane: None }).is_none());
    assert_eq!((s.side, s.turn, s.sides[0].hand.len()), (0, 1, 3));
}

#[test]
fn a_lamp_out_ends_it() {
    let mut s = still(&["Ложный огонь"]);
    s.sides[1].flame = 3;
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
                assert_eq!(all, (0..CARDS.len()).collect::<Vec<_>>(), "seed {seed}");
            }
        }
    }
}

fn rule(on: Trigger, act: Act) -> Rule {
    Rule { on, act }
}

fn n(n: i32) -> Amount {
    Amount { n, of: None, per: 1 }
}

/// `still`, with these cards (and no others) and the first in hand.
fn own(cards: Vec<(Beast, Vec<Rule>)>) -> State {
    let cards: Vec<Card> = cards
        .into_iter()
        .map(|(beast, rules)| Card { name: "x".into(), suit: Suit::Iron, cost: 0, beast: Some(beast), rules })
        .collect();
    let mut s = still(&[]);
    for side in &mut s.sides {
        (side.deck, side.spent, side.hand) = (vec![], vec![], vec![]);
    }
    s.cards = Arc::new(cards);
    s
}

fn put(s: &mut State, side: usize, lane: usize, card: usize) {
    let b = s.cards[card].beast.unwrap();
    s.sides[side].lanes[lane] = Some(Afloat { card, attack: b.attack, health: b.health, fresh: false });
}

const fn body(attack: i32, health: i32) -> Beast {
    Beast { attack, health, armor: 0, swift: false, pierce: false }
}

#[test]
fn triggers_go_off() {
    let mut s = own(vec![
        (body(3, 9), vec![rule(Trigger::Kill, Act::Might { to: Target::Own, by: n(2) }), rule(Trigger::Strike, Act::Heal { to: Target::MyLamp, by: n(1) })]),
        (body(1, 3), vec![rule(Trigger::Death, Act::Hit { to: Target::Foes, by: n(4) })]),
        (body(1, 9), vec![rule(Trigger::Hurt, Act::Supply { foe: false, suit: Some(Suit::Fog), by: n(3) })]),
    ]);
    s.sides[0].flame = 10;
    put(&mut s, 0, 0, 0);
    put(&mut s, 1, 0, 1);
    put(&mut s, 0, 1, 0);
    put(&mut s, 1, 1, 2);
    let fog = s.sides[1].supply[Suit::Fog as usize];
    s.act(PASS).unwrap();
    let first = s.sides[0].lanes[0].as_ref().unwrap();
    assert_eq!((first.attack, first.health), (5, 5)); // killed: +2; the death's 4
    assert_eq!(s.sides[0].flame, 12); // two struck
    assert_eq!(s.sides[1].supply[Suit::Fog as usize], fog + 3 + 1); // hurt once, and the turn's 1
}

#[test]
fn an_amount_grows_with_a_supply() {
    let mut s = own(vec![(body(0, 5), vec![rule(Trigger::Play, Act::Hit { to: Target::FoeLamp, by: Amount { n: 2, of: Some(Suit::Tide), per: 2 } })])]);
    s.sides[0].hand = vec![0];
    s.sides[0].supply[Suit::Tide as usize] = 7;
    s.act(play(0)).unwrap();
    assert_eq!(s.sides[1].flame, FLAME - 5);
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
