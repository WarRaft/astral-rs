//! Duels going on, and their JSON API without the HTTP: a server hands
//! `Rooms::handle` a request's parts and sends back what it answers. Kept
//! in memory: a restart ends them.
//!
//! - `GET  /api/duel/cards`: the cards.
//! - `POST /api/duel` `{"bot": bool, "deck": [...]}`: a new duel,
//!   `{id, token}`. A deck is 24 `{color, slot, card}`s: a card the game's by its
//!   number or one's own plan whole, a place for one card only, a card
//!   once in a pair of opposite colors; `trait`, if it's a beast's, the number
//!   of one, six different in a deck at most; none: the game's deck. The machine plays the same deck.
//!   `"any": true` in place of `bot`: against whoever else asks so, in the
//!   duel of one who waits or a new one; with the game's own cards only.
//!   A duel by link takes any cards. A stranger has a minute for a move
//!   (the view's `left`, in seconds): past it the machine makes the move,
//!   and the third missed in a row loses the duel.
//! - `POST /api/duel/<id>/join` `{"deck": [...]}`: the second seat, `{id, token}`.
//! - `GET  /api/duel/<id>?after=<n>`: the duel as its seat sees it, and
//!   the events after the n-th; from 0 also `cards`, all of the duel's
//!   (both decks are open, hands are not).
//! - `POST /api/duel/<id>/move?after=<n>` an `Action`: the same, after it.
//! - `POST /api/duel/<id>/leave`: out of a duel with a stranger: it's lost,
//!   or, if none has come yet, isn't there any more. Any other is left as it is.
//!
//! The last three need the seat's token, `X-Duel`.

use crate::bot;
use crate::cards::{self, MOODS, NATURES, Place, Plan, SLOTS, STOCK, STRENGTHS, TRAITS, stock};
use crate::game::{Action, Event, SLEEP, LATE, OPPOSED, State};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const IDLE: Duration = Duration::from_secs(2 * 60 * 60);
const MOST: usize = 1000;
/// One who waits asks each second; silent for longer, they've left.
const GONE: Duration = Duration::from_secs(10);
/// For a move in a duel of strangers.
const TURN: Duration = Duration::from_secs(60);
/// Moves missed in a row that lose it.
const MISSES: u32 = 3;
/// Cards in a deck.
pub const DECK: std::ops::RangeInclusive<usize> = 24..=24;

#[derive(Clone, Deserialize)]
struct Entry {
    #[serde(flatten)]
    place: Place,
    card: Which,
    #[serde(default, rename = "trait")]
    nature: Option<usize>,
}

#[derive(Clone, PartialEq, Deserialize)]
#[serde(untagged)]
enum Which {
    Stock(usize),
    Own(Plan),
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Ask {
    bot: bool,
    any: bool,
    deck: Option<Vec<Entry>>,
}

/// Whom a duel is against.
#[derive(Clone, Copy, PartialEq)]
enum Against {
    Friend,
    Any,
    Bot,
}

/// A request's body read, its deck sound.
fn read(body: &[u8]) -> Result<(Against, Vec<Entry>), Answer> {
    let ask: Ask = match body {
        [] => Ask::default(),
        _ => serde_json::from_slice(body).map_err(|_| error(400, "Непонятная колода"))?,
    };
    let ours = || cards::deck().map(|(n, place, nature)| Entry { place, card: Which::Stock(n), nature }).collect();
    let deck = ask.deck.unwrap_or_else(ours);
    if !DECK.contains(&deck.len()) {
        return Err(error(400, "В колоде должно быть 24 карты"));
    }
    for (i, entry) in deck.iter().enumerate() {
        if let Which::Own(plan) = &entry.card {
            plan.check().map_err(|e| error(400, e))?;
        }
        if matches!(entry.card, Which::Stock(n) if n >= STOCK.len()) || !entry.place.check() {
            return Err(error(400, "Нет такой карты или места"));
        }
        if deck[..i].iter().any(|e| e.place == entry.place) {
            return Err(error(400, "На одном месте только одна карта"));
        }
        // Once in a color, and not with its opposite: thrice at most.
        let pair = [entry.place.color, entry.place.color.opposite()];
        if deck[..i].iter().any(|e| e.card == entry.card && pair.contains(&e.place.color)) {
            return Err(error(400, "Одна карта — один раз на пару цветов-антагонистов"));
        }
    }
    let natures: Vec<_> = deck.iter().filter_map(|e| Some((e.nature?, &e.card))).collect();
    if natures.len() > NATURES {
        return Err(error(400, "Черт в колоде не больше шести"));
    }
    for (i, (n, card)) in natures.iter().enumerate() {
        let plan = match card {
            Which::Stock(n) => &STOCK[*n].plan,
            Which::Own(plan) => plan,
        };
        if !TRAITS.get(*n).is_some_and(|t| t.fits(plan)) {
            return Err(error(400, "Эта черта карте не подходит"));
        }
        if natures[..i].iter().any(|(other, _)| other == n) {
            return Err(error(400, "Каждая черта в колоде одна"));
        }
    }
    let against = match ask {
        Ask { bot: true, .. } => Against::Bot,
        Ask { any: true, .. } => Against::Any,
        _ => Against::Friend,
    };
    if against == Against::Any && deck.iter().any(|e| matches!(e.card, Which::Own(_))) {
        return Err(error(400, "Со случайным соперником играют только картами игры. Уберите свои карты из колоды"));
    }
    Ok((against, deck))
}

/// A duel of two decks, each card at its slot.
fn deal(decks: [&[Entry]; 2]) -> State {
    let mut cards = vec![];
    let decks = decks.map(|deck| {
        deck.iter()
            .map(|entry| {
                let card = match &entry.card {
                    Which::Stock(n) => stock(*n, entry.place),
                    Which::Own(plan) => plan.at(entry.place),
                }
                .with(entry.nature);
                cards.iter().position(|c| *c == card).unwrap_or_else(|| {
                    cards.push(card);
                    cards.len() - 1
                })
            })
            .collect()
    });
    State::new(u64::from_le_bytes(random()), Arc::new(cards), decks)
}

struct Room {
    state: State,
    /// The first seat's, till the second comes with its own.
    deck: Vec<Entry>,
    events: Vec<Event>,
    /// None: nobody yet.
    tokens: [Option<String>; 2],
    against: Against,
    touched: Instant,
    /// When the move now awaited began to be.
    since: Instant,
    /// Moves missed in a row.
    missed: [u32; 2],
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
            ("GET", ["cards"]) => (200, json!({ "cards": *STOCK, "moods": *MOODS, "strengths": STRENGTHS, "traits": *TRAITS, "natures": NATURES, "slots": SLOTS, "opposed": OPPOSED, "sleep": SLEEP, "late": LATE, "deck": [DECK.start(), DECK.end()] })),
            ("POST", []) => self.open(r.body),
            ("POST", [id, "join"]) => self.join(id, r.body),
            ("GET", [id]) => self.seated(id, r.token, |room, seat| (200, room.view(seat, after))),
            ("POST", [id, "move"]) => self.seated(id, r.token, |room, seat| room.act(seat, r.body, after)),
            ("POST", [id, "leave"]) => self.leave(id, r.token),
            _ => error(404, "Нет такого адреса"),
        })
    }

    fn open(&self, body: &[u8]) -> Answer {
        let (against, deck) = match read(body) {
            Ok(ask) => ask,
            Err(e) => return e,
        };
        let mut rooms = self.0.lock().unwrap();
        if against == Against::Any {
            let waits = |r: &Room| r.against == Against::Any && r.waiting() && r.touched.elapsed() < GONE;
            if let Some((id, room)) = rooms.iter_mut().find(|(_, r)| waits(r)) {
                return room.seat(id, &deck);
            }
        }
        let (id, token) = (hex::<8>(), hex::<16>());
        let mut room = Room {
            state: deal([&deck, &deck]),
            deck,
            events: vec![],
            tokens: [Some(token.clone()), None],
            against,
            touched: Instant::now(),
            since: Instant::now(),
            missed: [0; 2],
        };
        if !room.waiting() {
            room.events.push(room.state.start());
        }
        room.reply();
        rooms.retain(|_, r| r.touched.elapsed() < IDLE);
        if rooms.len() >= MOST {
            return error(503, "Слишком много партий, попробуйте позже");
        }
        rooms.insert(id.clone(), room);
        (200, json!({ "id": id, "token": token }))
    }

    fn join(&self, id: &str, body: &[u8]) -> Answer {
        let deck = match read(body) {
            Ok((_, deck)) => deck,
            Err(e) => return e,
        };
        let mut rooms = self.0.lock().unwrap();
        let Some(room) = rooms.get_mut(id) else { return error(404, "Партии нет или она закончилась") };
        if room.against != Against::Friend || !room.waiting() {
            return error(409, "Оба места заняты");
        }
        room.seat(id, &deck)
    }

    fn leave(&self, id: &str, token: Option<&str>) -> Answer {
        let mut unmet = false;
        let answer = self.seated(id, token, |room, seat| {
            unmet = room.against == Against::Any && room.waiting();
            if room.timed() {
                let events = room.state.wake(seat);
                room.events.extend(events);
            }
            (200, json!({}))
        });
        if unmet {
            let mut rooms = self.0.lock().unwrap();
            // Unless someone has come this very moment: they'd be left without a duel.
            match rooms.get_mut(id) {
                Some(room) if room.waiting() => drop(rooms.remove(id)),
                Some(room) => room.events.extend(room.state.wake(0)),
                None => {}
            }
        }
        answer
    }

    fn seated(&self, id: &str, token: Option<&str>, then: impl FnOnce(&mut Room, usize) -> Answer) -> Answer {
        let mut rooms = self.0.lock().unwrap();
        let Some(room) = rooms.get_mut(id) else { return error(404, "Партии нет или она закончилась") };
        let seat = token.and_then(|t| room.tokens.iter().position(|s| s.as_deref() == Some(t)));
        let Some(seat) = seat else { return error(403, "Это не ваша партия") };
        room.touched = Instant::now();
        room.hurry();
        then(room, seat)
    }
}

impl Room {
    fn waiting(&self) -> bool {
        self.against != Against::Bot && self.tokens[1].is_none()
    }

    /// The second player comes.
    fn seat(&mut self, id: &str, deck: &[Entry]) -> Answer {
        let token = hex::<16>();
        self.state = deal([&self.deck, deck]);
        self.events.push(self.state.start());
        self.tokens[1] = Some(token.clone());
        self.touched = Instant::now();
        self.since = Instant::now();
        (200, json!({ "id": id, "token": token }))
    }

    fn timed(&self) -> bool {
        self.against == Against::Any && !self.waiting() && self.state.winner.is_none()
    }

    /// Moves whose time is up are made. Nothing ticks here: it's looked at
    /// when either asks, and as many are made as have passed by then.
    fn hurry(&mut self) {
        while self.timed() && self.since.elapsed() >= TURN {
            self.since += TURN;
            let side = self.state.side;
            self.missed[side] += 1;
            if self.missed[side] >= MISSES {
                self.events.extend(self.state.wake(side));
            } else {
                let action = bot::choose(&self.state);
                self.events.extend(self.state.act(action).expect("one of the moves"));
            }
        }
    }

    /// The machine moves, if it's its turn.
    fn reply(&mut self) {
        while self.against == Against::Bot && self.state.side == 1 && self.state.winner.is_none() {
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
        self.since = Instant::now();
        self.missed[seat] = 0;
        self.reply();
        (200, self.view(seat, after))
    }

    /// What a seat may know: the other's hand only counted, decks not told.
    fn view(&self, seat: usize, after: usize) -> Value {
        let s = &self.state;
        let side = |i: usize| {
            let p = &s.sides[i];
            json!({ "sleep": p.sleep, "supply": p.supply, "lanes": p.lanes, "cards": p.hand.len() })
        };
        let mine = s.side == seat && !self.waiting();
        json!({
            "cards": (after == 0).then_some(&*s.cards),
            "seat": seat,
            "waiting": self.waiting(),
            "bot": self.against == Against::Bot,
            "any": self.against == Against::Any,
            "left": self.timed().then(|| TURN.saturating_sub(self.since.elapsed()).as_secs_f32()),
            "missed": self.missed,
            "misses": MISSES,
            "side": s.side,
            "turn": s.turn,
            "moon": s.moon,
            "auras": s.auras,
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
