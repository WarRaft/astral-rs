use super::*;
use crate::bot;

fn id(name: &str) -> usize {
    CARDS.iter().position(|c| c.name == name).unwrap()
}

/// Side 0 to move, the beam out of the way in lane 3, plenty of supplies.
fn still(hand: &[&str]) -> State {
    let mut s = State::new(1);
    s.side = 0;
    s.turn = 1;
    s.beam = 3;
    s.sides[0].supply = [9; 4];
    s.sides[0].hand = hand.iter().map(|n| id(n)).collect();
    s
}

fn float(name: &str) -> Option<Afloat> {
    let card = id(name);
    Some(Afloat { card, health: CARDS[card].beast.unwrap().health, fresh: false })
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
    s.sides[1].lanes[0] = float("Кованый ёж");
    // 4 + 2 by the beam − 1 armour = 5: sunk exactly, nothing over.
    s.act(PASS).unwrap();
    assert!(s.sides[1].lanes[0].is_none());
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
        let mut s = State::new(seed);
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
