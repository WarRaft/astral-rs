//! Duels going on, and their JSON API without the HTTP: a server hands
//! `Rooms::handle` a request's parts and sends back what it answers. Kept
//! in memory: a restart ends them.
//!
//! - `GET  /api/duel/cards`: the cards.
//! - `POST /api/duel` `{"bot": bool}`: a new duel, `{id, token}`.
//! - `POST /api/duel/<id>/join`: the second seat, `{id, token}`.
//! - `GET  /api/duel/<id>?after=<n>`: the duel as its seat sees it, and
//!   the events after the n-th.
//! - `POST /api/duel/<id>/move?after=<n>` an `Action`: the same, after it.
//!
//! The last two need the seat's token, `X-Duel`.

use crate::bot;
use crate::cards::CARDS;
use crate::game::{Action, Event, FLAME, LATE, State};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const IDLE: Duration = Duration::from_secs(2 * 60 * 60);
const MOST: usize = 1000;

struct Room {
    state: State,
    events: Vec<Event>,
    /// None: nobody yet.
    tokens: [Option<String>; 2],
    /// The second seat is the machine's.
    bot: bool,
    touched: Instant,
}

#[derive(Default)]
pub struct Rooms(Mutex<HashMap<String, Room>>);

pub struct Request<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: &'a str,
    pub token: Option<&'a str>,
    pub body: &'a [u8],
}

type Answer = (u16, Value);

fn error(status: u16, text: &str) -> Answer {
    (status, json!({ "error": text }))
}

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0; N];
    getrandom::fill(&mut b).expect("the system's randomness");
    b
}

fn hex<const N: usize>() -> String {
    random::<N>().iter().map(|b| format!("{b:02x}")).collect()
}

impl Rooms {
    /// None: not a path of this API.
    pub fn handle(&self, r: &Request) -> Option<Answer> {
        let rest = r.path.strip_prefix("/api/duel")?;
        let parts: Vec<&str> = match rest {
            "" => vec![],
            _ => rest.strip_prefix('/')?.split('/').collect(),
        };
        let after = r.query.split('&').find_map(|p| p.strip_prefix("after=")?.parse().ok()).unwrap_or(0);
        Some(match (r.method, parts.as_slice()) {
            ("GET", ["cards"]) => (200, json!({ "cards": &CARDS[..], "flame": FLAME, "late": LATE })),
            ("POST", []) => self.open(r.body),
            ("POST", [id, "join"]) => self.join(id),
            ("GET", [id]) => self.seated(id, r.token, |room, seat| (200, room.view(seat, after))),
            ("POST", [id, "move"]) => self.seated(id, r.token, |room, seat| room.act(seat, r.body, after)),
            _ => error(404, "Нет такого адреса"),
        })
    }

    fn open(&self, body: &[u8]) -> Answer {
        let bot = serde_json::from_slice::<Value>(body).is_ok_and(|v| v["bot"] == true);
        let (id, token) = (hex::<8>(), hex::<16>());
        let mut room = Room {
            state: State::new(u64::from_le_bytes(random())),
            events: vec![],
            tokens: [Some(token.clone()), None],
            bot,
            touched: Instant::now(),
        };
        room.reply();
        let mut rooms = self.0.lock().unwrap();
        rooms.retain(|_, r| r.touched.elapsed() < IDLE);
        if rooms.len() >= MOST {
            return error(503, "Слишком много партий, попробуйте позже");
        }
        rooms.insert(id.clone(), room);
        (200, json!({ "id": id, "token": token }))
    }

    fn join(&self, id: &str) -> Answer {
        let mut rooms = self.0.lock().unwrap();
        let Some(room) = rooms.get_mut(id) else { return error(404, "Партии нет или она закончилась") };
        if room.bot || room.tokens[1].is_some() {
            return error(409, "Оба места заняты");
        }
        let token = hex::<16>();
        room.tokens[1] = Some(token.clone());
        room.touched = Instant::now();
        (200, json!({ "id": id, "token": token }))
    }

    fn seated(&self, id: &str, token: Option<&str>, then: impl FnOnce(&mut Room, usize) -> Answer) -> Answer {
        let mut rooms = self.0.lock().unwrap();
        let Some(room) = rooms.get_mut(id) else { return error(404, "Партии нет или она закончилась") };
        let seat = token.and_then(|t| room.tokens.iter().position(|s| s.as_deref() == Some(t)));
        let Some(seat) = seat else { return error(403, "Это не ваша партия") };
        room.touched = Instant::now();
        then(room, seat)
    }
}

impl Room {
    fn waiting(&self) -> bool {
        !self.bot && self.tokens[1].is_none()
    }

    /// The machine moves, if it's its turn.
    fn reply(&mut self) {
        while self.bot && self.state.side == 1 && self.state.winner.is_none() {
            let action = bot::choose(&self.state);
            self.events.extend(self.state.act(action).expect("one of the moves"));
        }
    }

    fn act(&mut self, seat: usize, body: &[u8], after: usize) -> Answer {
        let Ok(action) = serde_json::from_slice::<Action>(body) else { return error(400, "Непонятный ход") };
        if self.waiting() {
            return error(409, "Соперник ещё не пришёл");
        }
        if self.state.side != seat {
            return error(409, "Сейчас не ваш ход");
        }
        let Some(events) = self.state.act(action) else { return error(409, "Так пойти нельзя") };
        self.events.extend(events);
        self.reply();
        (200, self.view(seat, after))
    }

    /// What a seat may know: the other's hand only counted, decks not told.
    fn view(&self, seat: usize, after: usize) -> Value {
        let s = &self.state;
        let side = |i: usize| {
            let p = &s.sides[i];
            json!({ "flame": p.flame, "supply": p.supply, "lanes": p.lanes, "cards": p.hand.len() })
        };
        let mine = s.side == seat && !self.waiting();
        json!({
            "seat": seat,
            "waiting": self.waiting(),
            "bot": self.bot,
            "side": s.side,
            "turn": s.turn,
            "beam": s.beam,
            "winner": s.winner,
            "sides": [side(0), side(1)],
            "hand": s.sides[seat].hand,
            "moves": if mine { s.moves() } else { vec![] },
            "seen": self.events.len(),
            "events": self.events.get(after..).unwrap_or(&[]),
        })
    }
}

#[cfg(test)]
#[path = "rooms.test.rs"]
mod tests;
