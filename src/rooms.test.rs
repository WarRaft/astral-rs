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
    let go = r#"{"do":"stock","suit":"iron"}"#;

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
        let (_, v) = ask(&rooms, "POST", &format!("{path}/move"), token, r#"{"do":"stock","suit":"fog"}"#);
        assert_eq!(v["side"], 0);
    }
}
