use super::*;

fn ask(rooms: &Rooms, method: &str, path: &str, token: Option<&str>, body: &str) -> Answer {
    rooms.handle(&Request { method, path, query: "", token, body: body.as_bytes() }).unwrap()
}

#[test]
fn two_take_turns_and_a_third_is_kept_out() {
    let rooms = Rooms::default();
    let (_, made) = ask(&rooms, "POST", "/api/duel", None, "{}");
    let path = format!("/api/duel/{}", made["id"].as_str().unwrap());
    let a = made["token"].as_str().unwrap();
    let go = r#"{"do":"stock","suit":"earth"}"#;

    let (_, v) = ask(&rooms, "GET", &path, Some(a), "");
    assert_eq!((v["waiting"].as_bool(), v["moves"].as_array().unwrap().len()), (Some(true), 0));
    assert_eq!(ask(&rooms, "POST", &format!("{path}/move"), Some(a), go).0, 409);

    let (_, joined) = ask(&rooms, "POST", &format!("{path}/join"), None, "");
    let b = joined["token"].as_str().unwrap();
    assert_eq!(ask(&rooms, "POST", &format!("{path}/join"), None, "").0, 409);
    assert_eq!(ask(&rooms, "GET", &path, None, "").0, 403);
    assert_eq!(ask(&rooms, "GET", &path, Some("x"), "").0, 403);

    let (_, v) = ask(&rooms, "GET", &path, Some(a), "");
    let (now, then) = if v["side"] == 0 { (a, b) } else { (b, a) };
    assert_eq!(ask(&rooms, "POST", &format!("{path}/move"), Some(then), go).0, 409);
    assert_eq!(ask(&rooms, "POST", &format!("{path}/move"), Some(now), "{}").0, 400);
    let (status, v) = ask(&rooms, "POST", &format!("{path}/move"), Some(now), go);
    assert_eq!((status, v["turn"].as_u64()), (200, Some(2)));
    // The other's hand is a count, never the cards.
    assert!(v["sides"][0].get("hand").is_none() && v["sides"][1].get("hand").is_none());
}

#[test]
fn the_machine_answers_at_once() {
    let rooms = Rooms::default();
    for _ in 0..20 {
        let (_, made) = ask(&rooms, "POST", "/api/duel", None, r#"{"bot":true}"#);
        let path = format!("/api/duel/{}", made["id"].as_str().unwrap());
        let token = made["token"].as_str();
        assert_eq!(ask(&rooms, "GET", &path, token, "").1["side"], 0);
        assert_eq!(ask(&rooms, "POST", &format!("{path}/join"), None, "").0, 409);
        let (_, v) = ask(&rooms, "POST", &format!("{path}/move"), token, r#"{"do":"stock","suit":"air"}"#);
        assert_eq!(v["side"], 0);
    }
}

#[test]
fn decks_are_checked_and_cards_grow_with_their_slots() {
    let rooms = Rooms::default();
    let plan = |name: &str| json!({"name": name, "suit": "earth", "beast": {"attack": {"n": 1, "cost": 2}, "health": {"n": 5}},
        "rules": [{"on": "death", "do": "hit", "to": "foe_lamp", "by": {"n": 0, "cost": 1}}]});
    let good: Vec<Value> = (0..10).map(|i| json!({"slot": i + 1, "card": plan(&format!("{}", i / 3))})).collect();
    let open = |deck: &[Value]| ask(&rooms, "POST", "/api/duel", None, &json!({"bot": true, "deck": deck}).to_string());
    let with = |i: usize, entry: Value| {
        let mut deck = good.clone();
        deck[i] = entry;
        open(&deck).0
    };
    assert_eq!(open(&good[1..]).0, 400);
    assert_eq!(with(0, json!({"slot": 2, "card": plan("a")})), 400);
    assert_eq!(with(0, json!({"slot": 13, "card": plan("a")})), 400);
    assert_eq!(with(0, json!({"slot": 1, "card": 999})), 400);
    assert_eq!(with(0, json!({"slot": 1, "card": plan("")})), 400);
    assert_eq!(with(9, json!({"slot": 10, "card": plan("0")})), 400); // a fourth
    // The same slot of another element is another slot.
    assert_eq!(with(0, json!({"slot": 2, "card": 0})), 200);

    let (status, made) = open(&good);
    assert_eq!(status, 200);
    let (_, v) = ask(&rooms, "GET", &format!("/api/duel/{}", made["id"].as_str().unwrap()), made["token"].as_str(), "");
    // Both play the same deck: each card once.
    assert_eq!(v["cards"].as_array().unwrap().len(), 10);
    let eighth = &v["cards"][7];
    assert_eq!((eighth["cost"].as_i64(), eighth["beast"]["attack"].as_i64(), eighth["rules"][0]["by"]["n"].as_i64()), (Some(8), Some(9), Some(4)));
}
