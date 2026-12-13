use super::*;

#[test]
fn the_stock_is_sound() {
    let mut slots = std::collections::HashSet::new();
    for own in STOCK.iter() {
        assert_eq!(own.plan.check(), Ok(()), "{}", own.plan.name);
        assert!((1..=SLOTS).contains(&own.slot) && slots.insert((own.plan.suit as u8, own.slot)), "{}", own.plan.name);
    }
}

#[test]
fn opposites_are_pairs() {
    for s in SUITS {
        assert!(s.opposite() != s && s.opposite().opposite() == s);
    }
}

#[test]
fn a_slot_is_the_price_and_the_strength() {
    let num = |n, cost| Num { n, cost };
    let by = |n, cost| Amount { n, cost, of: None, per: 1 };
    let plan = Plan {
        name: "x".into(),
        suit: Suit::Fire,
        beast: Some(Body { attack: by(1, 1), health: num(-9, 4), armor: num(-1, 1), swift: false, pierce: false, splash: false }),
        rules: vec![
            Rule { on: Trigger::Play, act: Act::Hit { to: Target::Foes, by: by(2, 2) }, when: None },
            Rule { on: Trigger::Turn, act: Act::Supply { foe: true, suit: None, by: by(0, -1) }, when: None },
        ],
    };
    let seen = |slot| {
        let c = plan.at(slot);
        let b = c.beast.unwrap();
        let n = c.rules.iter().map(|r| { let mut a = r.act; a.by().unwrap().n }).collect::<Vec<_>>();
        (c.cost, b.attack, b.health, b.armor, n)
    };
    assert_eq!(seen(1), (1, 1, 1, 0, vec![3, 0]));
    assert_eq!(seen(5), (5, 3, 1, 1, vec![7, -2]));
    assert_eq!(seen(12), (12, 7, 15, 5, vec![14, -6]));
}

#[test]
fn nonsense_is_refused_strength_is_not() {
    let by = Amount { n: 1, cost: 0, of: None, per: 1 };
    let strong = Num { n: 99, cost: GROWTH };
    let mut plan = Plan {
        name: "x".into(),
        suit: Suit::Air,
        beast: Some(Body { attack: Amount { n: 99, cost: GROWTH, ..by }, health: strong, armor: strong, swift: true, pierce: true, splash: true }),
        rules: vec![],
    };
    assert!(plan.check().is_ok());
    assert_eq!(plan.at(12).beast.unwrap().attack, MOST);
    plan.beast = None;
    for bad in [
        Rule { on: Trigger::Death, act: Act::Beam, when: None },
        Rule { on: Trigger::Play, act: Act::Might { to: Target::FoeLamp, by }, when: None },
        Rule { on: Trigger::Play, act: Act::Draw { by: Amount { of: Some(Suit::Fire), per: 0, ..by } }, when: None },
        Rule { on: Trigger::Play, act: Act::Draw { by: Amount { cost: GROWTH + 1, ..by } }, when: None },
    ] {
        plan.rules = vec![bad];
        assert!(plan.check().is_err(), "{bad:?}");
    }
}
