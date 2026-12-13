# Чужой сон

A browser duel: two dreamers in one dream, its creatures made of emotions,
six colors, six lanes. An original game, made to be a page of the site
(`../website-rs`); tried here first. How it's played, what's decided and
what's to come: [GAMEPLAY.md](GAMEPLAY.md), in Russian. Here is how it's
built.

- **Run:** `cargo run --release` → http://127.0.0.1:3010 (`PORT` for
  another). A second tab is a second player.
- **Test:** `cargo test`. **Balance:** `cargo run --release --example balance`
  (the bot against itself: with the game's deck, then with decks by chance:
  how often a side wins with a card, an emotion, a slot, a trait in its deck).

## Code

- `cards.json`: the game's own cards and their `place` in its deck. A new one goes
  at the end (decks name them by place): make it in the editor, take its
  JSON.
- `moods.json`: what each color adds at each of its three strengths.
- `traits.json`: the traits; a deck names them by place, a new one goes at the
  end. `attack` and `health` are percents of the beast's own at its slot,
  its emotion's included (a change of 1 at least).
- `src/cards.rs`: what a card is: numbers and rules (below); `Plan::at` a place,
  `Plan::check`.
- `src/game.rs`: the rules: state + action → events. Deterministic by seed.
- `src/bot.rs`: the machine: one move ahead, sees what a player sees.
- `src/rooms.rs`: duels going on and the JSON API, without the HTTP.
- `src/main.rs`: the local server only (the feature `server`).
- `public/js/pages/duel.mjs` the page, `duel-cards.mjs` the deck and the
  card editor, `duel-card.mjs` a card's face and words (made of its
  rules), `duel-art.mjs` the pictures (SVG, by the card's `art`; a card
  without one, as one's own are, gets a sign made of its name),
  `duel-log.mjs` the log, made of the events alone, from `start` on (a new
  `Event` needs its words there too), `public/css/duel.css`.
- `public/js/dom.mjs`, `i18n.mjs`: stand-ins for the site's own.

## Rules of a card

A card is made with neither price nor color (a plan). A place of the deck
gives both: one of six colors and a slot, 1 to 12, one card in each; 24
cards in a deck, the same card once in a color and not in the opposite one too, so three
times at most.

The slot is the price, and the card's numbers are `{"n": 2, "cost": 1}`:
2 and half the price (`cost` counts halves).

The color is an emotion, by the slot weak (1-6), middling (7-10) or strong
(11-12). It adds its word to the name and its own numbers and rules to
whatever card is there (`moods.json`), so the same owl is a bored one or a
terrible one. A strong one feeds the enemy its opposite: 2 to that supply.
The opposites: red anger and green fear, yellow joy and blue sorrow,
orange trust and violet disgust. A blow or a signal is 2 stronger against
the opposite color's beast.

`{"on": trigger, "do": act, "to": target, "by": {"n": 2, "cost": 2, "of": "own", "per": 3}}`:
2 and the price, and 1 more for each 3 the owner has of the supply `of`.
A color in a rule is `own` (that of the card's place), `opposite`, or one
by name.

A rule may have an `"if"`: `{"color": "own", "more": true, "foe": "opposite"}`
(more of the owner's color than the enemy has of its opposite) or
`"than": {"n": 3}` in place of `foe`; looked at once the card's price is
paid. A beast's attack may grow with a supply too (`of`, `per`), as that is
at the moment; with `splash` it strikes every enemy beast, the sleep only
through an empty lane. `near` and `aside` are one's own and the enemies in
the lanes beside.

- Triggers: `play`, `turn`, `strike`, `kill`, `hurt`, `death`, `fade`, `loss` (another's death,
  of either side); a signal
  has only `play`.
- Acts: `hit`, `heal`, `might` (attack), `supply`, `draw`, `moon`,
  `kill` (the living of no more health than `by`, with no damage), `fade`
  (ghosts only), `betray` (they strike their own keeper's sleep; no `by`).
- `"many": 2` in a rule: two of the `strongest` or the `weakest`.
- `"slain": 3` in a `by` or a beast's `attack`: 3 more for each it has
  killed (`Afloat.slain`). `leech` in a beast: heals by its blow's harm.
- The dead stay in their lane with a `health` of 0 or less: `death`; the
  card is spent only on `fade`.
- A deck's entry is `{color, slot, card, trait}`: `trait` for beasts only, six
  in a deck at most, each another one (`Card::with`). The page reckons the
  same in `duel-card.mjs` (`at`): change both.
- `"on": "while"` is no moment: the rule holds as long as the beast is in
  play. Its acts: `might` and `armor` (to beasts), `guard` (blows on one's
  sleep are weaker), `signal` (one's signals hit harder). Equal ones add
  up. Reckoned after each blow and each rule (`Auras`).
- Triggers wait in one line, first come, first served: always the same
  outcome. A chain is cut at 60, so a card that sets itself off can't
  hang the server.
- Any strength goes: only what means nothing is refused.

One's own cards and deck are kept in the browser and sent with the duel;
the server checks them. The machine plays the player's deck.

## Into the site

1. `anothers-dream = { path = "../astral-rs", default-features = false }`.
2. One `Rooms` in the server; `/api/duel…` handed to `Rooms::handle`
   (the seat's token is the header `X-Duel`).
3. The five `pages/duel*.mjs` modules and `duel.css` copied as they are, a route
   calling `duel(main)`; the texts' translations to `STRINGS`.

Duels are in memory: a restart ends them. Seats are by token, not by the
site's users yet.
