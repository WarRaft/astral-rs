use super::*;

#[test]
fn the_stock_is_sound() {
    for card in STOCK.iter() {
        assert_eq!(card.check(), Ok(()), "{}", card.name);
    }
}

#[test]
fn nonsense_is_refused_strength_is_not() {
    let mut card = STOCK[1].clone();
    card.beast = Some(Beast { attack: 99, health: 99, armor: 99, swift: true, pierce: true });
    card.cost = 0;
    assert!(card.check().is_ok());
    card.beast = None;
    card.rules = vec![Rule { on: Trigger::Death, act: Act::Beam }];
    assert!(card.check().is_err());
    card.rules = vec![Rule { on: Trigger::Play, act: Act::Might { to: Target::FoeLamp, by: Amount { n: 1, of: None, per: 1 } } }];
    assert!(card.check().is_err());
    card.rules = vec![Rule { on: Trigger::Play, act: Act::Draw { by: Amount { n: 1, of: Some(Suit::Fog), per: 0 } } }];
    assert!(card.check().is_err());
}
