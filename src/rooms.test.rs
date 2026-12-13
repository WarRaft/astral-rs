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
    let go = r#"{"do":"stock","color":"red"}"#;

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
fn strangers_meet_with_the_games_cards_only() {
    let rooms = Rooms::default();
    let open = |body: &str| ask(&rooms, "POST", "/api/duel", None, body);
    let (_, friend) = open("{}");
    let (_, a) = open(r#"{"any":true}"#);
    let path = format!("/api/duel/{}", a["id"].as_str().unwrap());
    assert_eq!(ask(&rooms, "POST", &format!("{path}/join"), None, "").0, 409); // not by link
    let (_, b) = open(r#"{"any":true}"#);
    assert_eq!(a["id"], b["id"]);
    assert!(a["token"] != b["token"] && a["id"] != friend["id"]);
    assert_eq!(ask(&rooms, "GET", &path, a["token"].as_str(), "").1["waiting"], false);
    let (_, c) = open(r#"{"any":true}"#); // the next waits anew
    assert!(c["id"] != a["id"]);

    // Own cards: with a friend, not with a stranger.
    let mut deck: Vec<Value> = cards::deck().map(|(n, p, _)| json!({"color": p.color, "slot": p.slot, "card": n})).collect();
    deck[0]["card"] = json!({"name": "x", "gender": "m", "rules": [{"on": "play", "do": "moon"}]});
    let (status, refused) = open(&json!({"any": true, "deck": deck}).to_string());
    assert!(status == 400 && refused["error"].as_str().unwrap().contains("картами игры"));
    assert_eq!(open(&json!({"deck": deck}).to_string()).0, 200);
}

#[test]
fn a_strangers_time_runs_out() {
    let rooms = Rooms::default();
    let late = |id: &str, n: u32| rooms.0.lock().unwrap().get_mut(id).unwrap().since -= TURN * n;
    let two = |body: &str| {
        let (_, a) = ask(&rooms, "POST", "/api/duel", None, body);
        let path = format!("/api/duel/{}", a["id"].as_str().unwrap());
        let b = if body == "{}" { ask(&rooms, "POST", &format!("{path}/join"), None, "").1 } else { ask(&rooms, "POST", "/api/duel", None, body).1 };
        (a["id"].as_str().unwrap().to_string(), path, [a, b].map(|s| s["token"].as_str().unwrap().to_string()))
    };
    let (id, path, tokens) = two(r#"{"any":true}"#);
    let see = || ask(&rooms, "GET", &path, Some(&tokens[0]), "").1;
    let v = see();
    let first = v["side"].as_u64().unwrap() as usize;
    assert!(v["left"].as_f64().unwrap() > 50.0);

    // One missed: moved for, and not two at once.
    late(&id, 1);
    let v = see();
    assert_eq!((v["turn"].as_u64(), v["missed"][first].as_u64(), v["winner"].is_null()), (Some(2), Some(1), true));
    // One's own move: from the start.
    late(&id, 1);
    let go = r#"{"do":"stock","color":"red"}"#;
    see();
    assert_eq!(ask(&rooms, "POST", &format!("{path}/move"), Some(&tokens[first]), go).0, 200);
    assert_eq!((see()["missed"][first].as_u64(), see()["missed"][1 - first].as_u64()), (Some(0), Some(1)));
    // Both gone for long: the first to miss three in a row has lost.
    late(&id, 50);
    let v = see();
    assert_eq!((v["winner"].as_u64(), v["left"].is_null()), (Some(first as u64), true));
    assert_eq!(v["sides"][1 - first]["sleep"], 0);

    // A friend is waited for.
    let (id, path, tokens) = two("{}");
    late(&id, 50);
    let v = ask(&rooms, "GET", &path, Some(&tokens[0]), "").1;
    assert!(v["turn"] == 1 && v["left"].is_null());
}

#[test]
fn leaving_a_stranger_is_losing() {
    let rooms = Rooms::default();
    let post = |path: &str, token: Option<&str>, body: &str| ask(&rooms, "POST", path, token, body);
    let any = || post("/api/duel", None, r#"{"any":true}"#).1;
    let path = |v: &Value| format!("/api/duel/{}", v["id"].as_str().unwrap());

    // While none has come: the next one doesn't meet who's gone.
    let gone = any();
    assert_eq!(post(&format!("{}/leave", path(&gone)), Some("x"), "").0, 403);
    assert_eq!(post(&format!("{}/leave", path(&gone)), gone["token"].as_str(), "").0, 200);
    let a = any();
    assert!(a["id"] != gone["id"]);

    // Whoever's turn it is, who leaves has lost.
    let b = any();
    assert_eq!(a["id"], b["id"]);
    assert_eq!(post(&format!("{}/leave", path(&b)), b["token"].as_str(), "").0, 200);
    let v = ask(&rooms, "GET", &path(&a), a["token"].as_str(), "").1;
    assert_eq!((v["winner"].as_u64(), v["sides"][1]["sleep"].as_i64()), (Some(0), Some(0)));
    // The winner out after it: still theirs.
    post(&format!("{}/leave", path(&a)), a["token"].as_str(), "");
    assert_eq!(ask(&rooms, "GET", &path(&a), a["token"].as_str(), "").1["winner"], 0);

    // A friend's duel waits for one's return.
    let f = post("/api/duel", None, "{}").1;
    post(&format!("{}/join", path(&f)), None, "");
    post(&format!("{}/leave", path(&f)), f["token"].as_str(), "");
    assert!(ask(&rooms, "GET", &path(&f), f["token"].as_str(), "").1["winner"].is_null());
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
        let (_, v) = ask(&rooms, "POST", &format!("{path}/move"), token, r#"{"do":"stock","color":"violet"}"#);
        assert_eq!(v["side"], 0);
    }
}

#[test]
fn decks_are_checked_and_cards_take_their_place() {
    let rooms = Rooms::default();
    let plan = |name: &str| json!({"name": name, "gender": "f", "beast": {"attack": {"n": 1, "cost": 2}, "health": {"n": 5}}, "rules": []});
    let entry = |color: &str, slot: usize, card: Value| json!({"color": color, "slot": slot, "card": card});
    let good: Vec<Value> = (0..24)
        .map(|i| entry(["red", "green"][i / 12], i % 12 + 1, plan(&i.to_string())))
        .collect();
    let open = |deck: &[Value]| ask(&rooms, "POST", "/api/duel", None, &json!({"bot": true, "deck": deck}).to_string());
    let with = |i: usize, e: Value| {
        let mut deck = good.clone();
        deck[i] = e;
        open(&deck).0
    };
    assert_eq!(open(&good[1..]).0, 400);
    assert_eq!(with(0, entry("red", 2, plan("a"))), 400); // taken
    assert_eq!(with(0, entry("red", 13, plan("a"))), 400);
    assert_eq!(with(0, entry("own", 1, plan("a"))), 400); // no color of a place
    assert_eq!(with(0, entry("red", 1, json!(999))), 400);
    assert_eq!(with(0, entry("red", 1, plan(""))), 400);
    assert_eq!(with(0, entry("red", 1, plan("7"))), 400); // twice in a color
    assert_eq!(with(0, entry("red", 1, plan("17"))), 400); // with the opposite too
    let mut thrice = good.clone();
    thrice[0] = entry("blue", 1, plan("7"));
    thrice[1] = entry("orange", 1, plan("7"));
    assert_eq!(open(&thrice).0, 200); // a color of each pair
    thrice[2] = entry("violet", 1, plan("7"));
    assert_eq!(open(&thrice).0, 400);
    assert_eq!(with(0, entry("blue", 2, json!(0))), 200); // any card, any color

    let (status, made) = open(&good);
    assert_eq!(status, 200);
    let (_, v) = ask(&rooms, "GET", &format!("/api/duel/{}", made["id"].as_str().unwrap()), made["token"].as_str(), "");
    // Both play the same deck: each card once.
    assert_eq!(v["cards"].as_array().unwrap().len(), 24);
    let eighth = &v["cards"][19];
    assert_eq!((eighth["color"].as_str(), eighth["cost"].as_i64(), eighth["beast"]["attack"].as_i64()), (Some("green"), Some(8), Some(9)));
}

#[test]
fn traits_are_checked() {
    let rooms = Rooms::default();
    // The game's deck with its traits given anew: to so many of its first beasts.
    let open = |natures: &[usize], signal: bool| {
        let mut left = natures.iter();
        let deck: Vec<Value> = cards::deck()
            .map(|(n, p, _)| {
                let b = STOCK[n].plan.beast;
                let to = if signal { b.is_none() } else { b.is_some_and(|b| !b.swift && !b.pierce && !b.splash) };
                json!({"color": p.color, "slot": p.slot, "card": n, "trait": to.then(|| left.next()).flatten()})
            })
            .collect();
        assert!(left.next().is_none());
        ask(&rooms, "POST", "/api/duel", None, &json!({"any": true, "deck": deck}).to_string()).0
    };
    assert_eq!(open(&[0, 1, 2, 3, 4, 7], false), 200);
    assert_eq!(open(&[], false), 200);
    assert_eq!(open(&[0, 1, 2, 3, 4, 5, 6], false), 400); // too many
    assert_eq!(open(&[3, 3], false), 400); // twice
    assert_eq!(open(&[99], false), 400);
    assert_eq!(open(&[0], true), 400);
}
