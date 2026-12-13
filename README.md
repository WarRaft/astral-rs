# Два маяка

A browser duel of six elements, lanes, creatures and signals: two lighthouse
keepers over one strait. An original game (its rules, cards and pictures
its own), made to be a page of the site (`../website-rs`); tried here
first.

- **Run:** `cargo run --release` → http://127.0.0.1:3010 (`PORT` for
  another). Against the machine, or two by a link (a second tab is a
  second player).
- **Test:** `cargo test`. **Balance:** `cargo run --release --example balance`
  (the bot against itself: the first's wins, each card's and each slot's;
  then with cards in slots by chance).

## Code

- `cards.json`: the game's own cards and their usual slots. A new one goes
  at the end (decks name them by place): make it in the editor, take its
  JSON, add `slot`.
- `src/cards.rs`: what a card is: numbers and rules (below); `Plan::at` a slot,
  `Plan::check`.
- `src/game.rs`: the rules: state + action → events. Deterministic by seed.
- `src/bot.rs`: the machine: one move ahead, sees what a player sees.
- `src/rooms.rs`: duels going on and the JSON API, without the HTTP.
- `src/main.rs`: the local server only (the feature `server`).
- `public/js/pages/duel.mjs` the page, `duel-cards.mjs` the deck and the
  card editor, `duel-card.mjs` a card's face and words (made of its
  rules), `duel-art.mjs` the pictures (SVG, by the card's number; a card
  without one gets a sign made of its name), `public/css/duel.css`.
- `public/js/dom.mjs`, `i18n.mjs`: stand-ins for the site's own.
- `CARD.md`: the 2016 prototype's card notes, for reference; the game
  doesn't use them.

## Rules of a card

A card is made without a price (a plan). Its element has 12 slots in the
deck, one card in each; the slot is the price, and the card's numbers are
`{"n": 2, "cost": 1}`: 2 and half the price (`cost` counts halves), so the
same card is cheap and weak in one slot, dear and strong in another.

The elements are three pairs of opposites. Aristotle's: fire (hot, dry)
and water (cold, wet); air (hot, wet) and earth (cold, dry). The
alchemists': the sun and the moon. A blow or a
signal is 2 stronger against the opposite element's beast.

`{"on": trigger, "do": act, "to": target, "by": {"n": 2, "cost": 2, "of": "water", "per": 3}}`:
2 and the price, and 1 more for each 3 of the owner's Water.

A rule may have an `"if"`: `{"suit": "sun", "more": true, "foe": "moon"}`
(the owner's Sun more than the enemy's Moon) or `"than": {"n": 3}` in
place of `foe`; looked at once the card's price is paid. A beast's attack
may grow with a supply too (`of`, `per`), as that is at the moment; with
`splash` it strikes every enemy beast, the lamp only through an empty lane.

- Triggers: `play`, `turn`, `strike`, `kill`, `hurt`, `death`; a signal
  has only `play`.
- Acts: `hit`, `heal`, `might` (attack), `supply`, `draw`, `beam`.
- Triggers wait in one line, first come, first served: always the same
  outcome. A chain is cut at 60, so a card that sets itself off can't
  hang the server.
- Any strength goes: only what means nothing is refused.

One's own cards and deck are kept in the browser and sent with the duel;
the server checks them. The machine plays the player's deck.

## Into the site

1. `two-lighthouses = { path = "../astral-rs", default-features = false }`.
2. One `Rooms` in the server; `/api/duel…` handed to `Rooms::handle`
   (the seat's token is the header `X-Duel`).
3. The four `pages/duel*.mjs` modules and `duel.css` copied as they are, a route
   calling `duel(main)`; the texts' translations to `STRINGS`.

Duels are in memory: a restart ends them. Seats are by token, not by the
site's users yet.
