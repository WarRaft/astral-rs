use super::*;

fn num(n: i32, cost: i32) -> Num {
    Num { n, cost }
}

fn by(n: i32, cost: i32) -> Amount {
    Amount { n, cost, of: None, per: 1, slain: 0 }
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
    let places: Vec<Place> = deck().map(|(_, p, _)| p).collect();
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
    let body = Body { attack: by(1, 1), health: num(-9, 4), armor: num(-1, 1), swift: false, pierce: false, splash: false, leech: false };
    let plan = plan(Some(body), vec![Rule { on: Trigger::Play, act: Act::Hit { to: Target::Foes, by: by(2, 2) }, when: None, many: 1 }]);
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
    let body = Body { attack: by(99, GROWTH), health: strong, armor: strong, swift: true, pierce: true, splash: true, leech: false };
    let top = plan(Some(body), vec![]);
    assert!(top.check().is_ok());
    assert_eq!(top.at(place(Color::Red, 12)).beast.unwrap().attack, MOST);
    for (on, act) in [
        (Trigger::Death, Act::Moon),
        (Trigger::Play, Act::Might { to: Target::FoeSleep, by: by(1, 0) }),
        (Trigger::Play, Act::Draw { by: Amount { of: Some(Hue::Own), per: 0, ..by(1, 0) } }),
        (Trigger::Play, Act::Draw { by: by(1, GROWTH + 1) }),
    ] {
        assert!(plan(None, vec![Rule { on, act, when: None, many: 1 }]).check().is_err(), "{act:?}");
    }
    let might = Act::Might { to: Target::Near, by: by(1, 0) };
    let guard = Act::Guard { by: by(1, 0) };
    for (on, act, fine) in [(Trigger::While, might, true), (Trigger::While, guard, true), (Trigger::Turn, guard, false), (Trigger::While, Act::Draw { by: by(1, 0) }, false)] {
        assert_eq!(plan(Some(body), vec![Rule { on, act, when: None, many: 1 }]).check().is_ok(), fine, "{on:?} {act:?}");
    }
    assert!(plan(None, vec![Rule { on: Trigger::While, act: might, when: None, many: 1 }]).check().is_err());
}

#[test]
fn a_trait_gives_and_takes() {
    let body = Body { attack: by(4, 0), health: num(10, 0), armor: num(0, 0), swift: true, pierce: false, splash: false, leech: false };
    let bare = plan(Some(body), vec![]).at(place(Color::Green, 1));
    let seen = |n| bare.clone().with(Some(n)).beast.unwrap();
    assert_eq!((seen(0).attack, seen(0).health), (3, 15));
    assert_eq!((seen(1).attack, seen(1).health), (6, 8));
    assert!(seen(5).restless && seen(7).splash);
    // A change is of 1 at least; a signal has no trait.
    assert_eq!([share(1, 50), share(1, -25), share(0, -25), share(3, 0)], [2, 0, -1, 3]);
    assert_eq!(plan(None, vec![]).at(place(Color::Red, 1)).with(Some(0)).nature, None);
    // Nothing for nothing: the swift already are refused swiftness.
    let fits = |beast, n: usize| TRAITS[n].fits(&plan(beast, vec![]));
    assert!(!fits(Some(body), 2) && fits(Some(body), 0) && !fits(None, 0));
    for t in TRAITS.iter() {
        assert!(t.names.iter().all(|n| !n.is_empty()) && (t.attack < 0 || t.health < 0), "{}", t.names[0]);
    }
    let natures: Vec<_> = deck().filter_map(|(n, _, t)| Some((n, t?))).collect();
    assert_eq!(natures.len(), NATURES);
    for (i, (n, t)) in natures.iter().enumerate() {
        assert!(TRAITS[*t].fits(&STOCK[*n].plan) && natures[..i].iter().all(|(_, o)| o != t));
    }
}
