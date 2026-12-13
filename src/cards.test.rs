use super::*;

fn num(n: i32, cost: i32) -> Num {
    Num { n, cost }
}

fn by(n: i32, cost: i32) -> Amount {
    Amount { n, cost, of: None, per: 1 }
}

fn plan(beast: Option<Body>, rules: Vec<Rule>) -> Plan {
    Plan { name: "x".into(), gender: Gender::M, beast, rules }
}

fn place(color: Color, slot: i32) -> Place {
    Place { color, slot }
}

#[test]
fn the_stock_and_the_moods_are_sound() {
    for own in STOCK.iter() {
        assert_eq!(own.plan.check(), Ok(()), "{}", own.plan.name);
    }
    let places: Vec<Place> = deck().map(|(_, p)| p).collect();
    assert_eq!(places.len(), 24);
    for (i, p) in places.iter().enumerate() {
        assert!(p.check() && !places[..i].contains(p), "{p:?}");
    }
    for mood in MOODS.iter().flatten() {
        assert!(mood.names.iter().all(|n| !n.is_empty()));
        assert_eq!(plan(None, mood.signal.clone()).check(), Ok(()), "{}", mood.names[0]);
        // A signal's emotion asks for no lane: the card's own rules do that.
        assert_eq!(plan(None, mood.signal.clone()).at(place(Color::Red, 1)).aims(), [false; 3], "{}", mood.names[0]);
    }
}

#[test]
fn opposites_are_pairs() {
    for c in COLORS {
        assert!(c.opposite() != c && c.opposite().opposite() == c);
    }
}

#[test]
fn a_place_is_the_price_the_strength_and_the_emotion() {
    let body = Body { attack: by(1, 1), health: num(-9, 4), armor: num(-1, 1), swift: false, pierce: false, splash: false };
    let plan = plan(Some(body), vec![Rule { on: Trigger::Play, act: Act::Hit { to: Target::Foes, by: by(2, 2) }, when: None }]);
    let seen = |slot| {
        let (c, mood) = (plan.at(place(Color::Red, slot)), place(Color::Red, slot).mood());
        let b = c.beast.unwrap();
        let mut act = c.rules[0].act;
        assert_eq!(c.rules.len(), 1 + mood.beast.len());
        (c.cost, b.attack - mood.attack, b.health - mood.health, b.armor - mood.armor, act.by().unwrap().n)
    };
    assert_eq!(seen(1), (1, 1, 1, 0, 3));
    assert_eq!(seen(5), (5, 3, 1, 1, 7));
    assert_eq!(seen(12), (12, 7, 15, 5, 14));
    let word = |slot| &place(Color::Green, slot).mood().names[1];
    assert!(word(1) == word(6) && word(7) == word(10) && word(11) == word(12));
    assert!(word(6) != word(7) && word(10) != word(11));
}

#[test]
fn nonsense_is_refused_strength_is_not() {
    let strong = num(99, GROWTH);
    let body = Body { attack: by(99, GROWTH), health: strong, armor: strong, swift: true, pierce: true, splash: true };
    let top = plan(Some(body), vec![]);
    assert!(top.check().is_ok());
    assert_eq!(top.at(place(Color::Red, 12)).beast.unwrap().attack, MOST);
    for (on, act) in [
        (Trigger::Death, Act::Moon),
        (Trigger::Play, Act::Might { to: Target::FoeSleep, by: by(1, 0) }),
        (Trigger::Play, Act::Draw { by: Amount { of: Some(Hue::Own), per: 0, ..by(1, 0) } }),
        (Trigger::Play, Act::Draw { by: by(1, GROWTH + 1) }),
    ] {
        assert!(plan(None, vec![Rule { on, act, when: None }]).check().is_err(), "{act:?}");
    }
    let might = Act::Might { to: Target::Near, by: by(1, 0) };
    let guard = Act::Guard { by: by(1, 0) };
    for (on, act, fine) in [(Trigger::While, might, true), (Trigger::While, guard, true), (Trigger::Turn, guard, false), (Trigger::While, Act::Draw { by: by(1, 0) }, false)] {
        assert_eq!(plan(Some(body), vec![Rule { on, act, when: None }]).check().is_ok(), fine, "{on:?} {act:?}");
    }
    assert!(plan(None, vec![Rule { on: Trigger::While, act: might, when: None }]).check().is_err());
}
