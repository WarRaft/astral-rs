# Два маяка

A browser duel of elements, lanes, creatures and signals: two lighthouse
keepers over one strait. An original game (its rules, cards and pictures
its own), made to be a page of the site (`../website-rs`); tried here
first.

- **Run:** `cargo run --release` → http://127.0.0.1:3010 (`PORT` for
  another). Against the machine, or two by a link (a second tab is a
  second player).
- **Test:** `cargo test`. **Balance:** `cargo run --release --example balance`
  (the bot against itself: the first's wins, each card's).

## Code

- `src/cards.rs`: the cards, data only; the page makes their words of it.
- `src/game.rs`: the rules: state + action → events. Deterministic by seed.
- `src/bot.rs`: the machine: one move ahead, sees what a player sees.
- `src/rooms.rs`: duels going on and the JSON API, without the HTTP.
- `src/main.rs`: the local server only (the feature `server`).
- `public/js/pages/duel.mjs`, `duel-art.mjs`, `public/css/duel.css`: the
  page and the pictures (SVG, by the card's number).
- `public/js/dom.mjs`, `i18n.mjs`: stand-ins for the site's own.
- `log/`, `img/card/`: the 2016 prototype's card list and pictures, for
  reference; the game doesn't use them.

## Into the site

1. `two-lighthouses = { path = "../astral-rs", default-features = false }`.
2. One `Rooms` in the server; `/api/duel…` handed to `Rooms::handle`
   (the seat's token is the header `X-Duel`).
3. The two `pages/` modules and `duel.css` copied as they are, a route
   calling `duel(main)`; the texts' translations to `STRINGS`.

Duels are in memory: a restart ends them. Seats are by token, not by the
site's users yet.
