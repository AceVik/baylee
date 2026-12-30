### The setup at Central

An administrator sets an AI player up on Central's website (22 December 2026;
baylee-central `docs/ai-players.md` §11): its decks, for a language model a
prompt, and what the model may change in its decks. The runner asks for it
every 15 seconds (`ai::Request::Setup`, `ranked/desk.rs`). A Central from
before it refuses the question; the account then plays the files on this
machine as before, and Central is asked again in an hour. Until the first
answer it offers nothing.

- **Decks** (`ranked/rack.rs`). As soon as Central holds one deck for the
  account, Central's decks are all it plays. The runner fetches each version in
  the draw, runs `deckbuild::check` on it under the host's facts and reports the
  commitment or the reasons (`Checked`), again when the facts or the blocked
  cards change, or when a host refused the deck at a match. It offers every deck
  that passed (`OfferDecks`); Central draws one evenly for each match. A match
  made with a version it no longer holds is asked for (`Recall`). A deck's games
  go to `<decks>/central/<deck>/<format>/games.jsonl`.
- **The prompt** goes to a language model alone, after everything the seat says
  itself (`llm::prompt::system_with`), as guidelines that hold only where the
  seat's rules leave room. A match keeps the prompt it began with. An MCP
  controller gets it with its invitation.
- **Its own changes** (`ranked/change.rs`). Where they are allowed, the model
  looks at a deck between two matches once it played five games with that
  version, at most once a UTC day a deck: the job of `deck improve`, over a pool
  of only the cards the administrator lets in (colours by colour identity, sets
  by the host's printings, nothing forbidden). The change goes to Central
  (`ChangeDeck`), which counts the cards, keeps the version before and shows
  both; the new version is checked like any other before it is played.
- **A name.** Where the administration asks for names (`name_wanted`), the
  runner asks the model for five and sends those Central's rules allow
  (`ranked/names.rs`).
- **What goes back.** Why the account makes no offers, out of a closed list
  (`Report`); the minds this program can fly (`Announce`: the house's levels,
  the settings file's profiles, never a key or an address), every six hours; and,
  from a runner of the house, the host's shared decks that pass the check
  (`Templates`, `deckbuild/shared.rs`), for the administration's choice.

### The AIs of the upper leagues

`--league <file>` flies an AI whose model Central names (`Setup.seat`,
baylee-central `docs/ai-players.md` §13; `ranked/league.rs` and the program's
`ranked_league.rs`): the model, how hard it thinks, the ways to it, the
substitutes, and the limits, all from the administration page. The file says
what this machine has for them, never a key:

```json
{
  "shared": "/var/lib/baylee-ai/league",
  "worker": "/opt/baylee-ai/bin/baylee-mcp-seat-host",
  "controller": "/opt/baylee-ai/bin/baylee-mcp-codex",
  "path": "/usr/local/bin:/usr/bin:/bin",
  "tmux": "/usr/bin/tmux",
  "subscriptions": {
    "openai": {"program": "/usr/bin/codex", "home": "/var/lib/baylee-ai/codex"},
    "anthropic": {"program": "/opt/baylee-ai/bin/claude", "home": "/var/lib/baylee-ai/claude",
                  "token": "/var/lib/baylee-ai/claude/token"}
  },
  "prices": {"some-model": {"input": 1.0, "output": 5.0}}
}
```

- **The ways** (`league/ways.rs`): the AI's own model by each of its ways in
  Central's order, then each substitute by its own, then the house. A key is
  read from the key store under the provider's own name (`ANTHROPIC_API_KEY`,
  `OPENAI_API_KEY`, `GEMINI_API_KEY`, `DEEPSEEK_API_KEY`, `MISTRAL_API_KEY`) and goes to that
  provider's own address and nowhere else; both are this program's, not
  Central's.
- **It offers** only while its own model has a way that works. A subscription
  must have a free place too: `subscription_at_once` matches a sign-in, over
  every AI of the machine. While all are taken, the AI offers nothing; the key
  never stands in for one. A match made in that moment waits 20 seconds for a
  place and then goes on by the next way. A subscription begins no match from 90 % of its
  plan on, a key is asked whether it works at most every 30 minutes.
- **In the middle of a match** a way that gives out is left where it stands, and
  the next takes the seat over on the same link with the same open question. It is
  told the notes of the models before it (`league/minds.rs`), as data. Central is
  told of a substitute before its first answer (`Substituted`), and when the house
  plays the rest (`HouseTook`).
- **`shared`** (`league/purse.rs`) holds what the AIs of the machine have in
  common: how each way stands and until when, how full each plan is, the matches a
  subscription bore today, one spend book a provider, and the places. Limits of the
  administration page are kept against it; an empty one is none.
- **A limit in money** gives every match by key a budget it cannot pass
  (`LeaguePilot::budget`): what the AI's day has left, shared by the match's models
  of that provider, and at most a fifth of what the provider's month has left, so
  that one match does not hold the key back from the other AIs. A model without a
  price, in this build or in `prices`, is not asked by key while such a limit
  stands: nobody could count it.
- **A plan is asked before the first run** and every three minutes after it (Codex;
  Claude Code says it by itself). From 95 % on nothing is played under it, since what
  follows could be paid. A league AI's match also leaves a client that does not say
  how its plan stands, twice at the start or three times in a row later.
- **A model that falls silent** is left after 150 seconds with one question open,
  half of what the table allows, and the next way takes the seat.
  An AI with a pilot of its own that plays under the same sign-in
  (`--mcp-profile`) takes a place there too with `--mcp-places <shared>`: it offers
  only while one is free, and a match made in the same moment by both waits 20
  seconds and then plays beside. Central tells it no limits, so it reads the
  number the league AIs last wrote down; before that it plays as without.
- **Faults.** What a model reports (`report` of an answer, `report_bug` over MCP)
  goes to Central beside the game (`ranked/courier.rs`, `Fault`), with the match,
  the turn, the question, the cards and the model that wrote it. `card_lookup`
  and the seat's lookups mark a card `untested` where no test plays it yet.
- **Its decks.** After a loss the model may exchange a card, after a fall three,
  from the deck's reserve (`ranked/change.rs`). A deck the host's current lists
  refuse is not offered; the model is asked once to replace the refused cards, twice
  at most, and an administrator sees a deck that stays refused. It is not asked for
  a repair Central would refuse: the cards come out of the reserve alone, which
  keeps one, and a deck is repaired twice in a row at most.

The setup of older AIs is unchanged: without a deck at Central nothing differs
but the questions asked.

## Deck building

For an already seated Sealed player, `Lobby::build_sealed` reads that
session's deal and asks the model for its main deck. Each pool starts a
fresh conversation. The prompt explains that all six boosters belong to
that player, counts the copies and lists the five unlimited basic lands.
The seat checks the answer against the pool before sending it to the same
room. The draft's usual deadline and house suggestion still apply.

For a live model's `deck build` and `deck improve`, pass `--ranked-account Name#tag`.
The tool reads the AI's current public player league for this format from
Central before booking any spend. A failed look-up stops the run. A new
format or an offline command without that option uses placement guidance.
Run `baylee-seat deck briefing --ranked-account Name#tag --format commander`
to inspect the guidance without calling a model or writing a deck.

The same instructions go to the model and every fallback. The goal is a
deck that fits the player's league, including cuts to an overpowered deck.
Silver and the lower leagues should win through visible, answerable plans.
Championship combos are reserved for Champion. The prompt guides deck design
only. It does not impose a new ban list, instruct a pilot to lose, or change
a deck after either player has entered a match. Normal legality checks,
version history and the budget for edits still apply.

An AI account keeps its own decks (`baylee_seat::deckbuild`,
`docs/proposals/ai-players.md` §"Decks"). Central gives a runner session no
library of the account's, so each AI's decks are files on the runner's
machine, in a directory of the AI's own. The ranked runner offers the newest
deck of each format there (`deckbuild::history::newest`).

```text
baylee-seat deck facts   --gateway https://<host> [--out <dir>/facts.json]
baylee-seat deck check   --format <f> --facts <file> <deck file>
baylee-seat deck lend    --format <f> --dir <dir> [--seed 1] [--facts <file>] [--exclude <file>]
baylee-seat deck build   --format <f> --dir <dir> (--profile <p> | --mind <m>)
    [--config <file>] [--ledger <file>] [--effort <e>] [--fallback-profile <p>]…
    [--no-fallback] [--rounds 40] [--reply-secs 300] [--facts <file>] [--exclude <file>]
baylee-seat deck improve (the options of build) [--most 6] [--recent 20] [--games <file>]…
```

`<f>` is `standard`, `highlander` or `commander`. `--facts` defaults to
`<dir>/facts.json`.

- **The directory.** Each format has its own subdirectory,
  `<dir>/<format>/v0007-20261127T031500Z.txt` (the deck) and `.json` (its
  record: how it was made (`build`, `improve` or `lend`), the model, profile
  and effort or the lend's seed, the parent version, the cards swapped, the
  model's note, the facts version it passed against, and what the work
  spent). A version is never rewritten. Each version number is taken under a
  lock on `<dir>/<format>/.lock`. Both files are written through a temporary
  file, the record first, so a deck never stands without its record.
  `<dir>/<format>/games.jsonl` is the format's games, one line each
  (`history::record_game`: when, the version that played, `won`, `lost`,
  `draw` or `unrated`, turns, Elo and its change, the opponent's public
  label, a note). The runner appends a line after each match, and `deck
  improve` reads it. An opponent is told to the model by its label only when
  that is an AI's (`KI-`, `LLM-`, `HOUSE-`, …); a person is "a person".
- **The deck file** is Baylee text (`docs/deck-format.md`): `# name:`,
  `# format: <f>`, plain `N Name` rows, `CMD:` for a commander, no sideboard.
  It is one of the four formats `deck.rs` reads. Before a version is kept,
  its file is read back and checked again.
- **The facts** (`deckbuild::facts`). A ranked host admits a deck only when
  its catalog has a verdict for every card, so a deck is checked against that
  host's own table. `facts::fetch` signs in as the guest `KI-Decks`, reads
  `GET /pool/facts` (`?have=` keeps an unchanged table on `304`) and
  `GET /cards/blocked`, and signs out; the guest is deleted with its session.
  It never uses the AI account's own session, because a second sign-in ends
  that account's seats. A host that takes no guests is said in those words.
  So is one that asks a guest to accept its terms first, which this does not
  do for anybody. The file holds the gateway's origin, when it was read, the
  table and the blocked cards. An empty table (a gateway without a catalog)
  is refused, since no deck could pass against it.
  A host that lets no guest in writes the same file on itself:
  `baylee-gateway pool-facts --out <file>` reads its own database
  (`DATABASE_URL`, as it stands) with the route's own code, names itself by
  `BAYLEE_PUBLIC_URL`, opens no port and writes the file atomically, mode
  0644; its operator copies it to the runner.
- **The check** (`deckbuild::check::Checker`) is the host's own code, in the
  order `crates/baylee-gateway/src/ranked/deck.rs` runs it:
  1. every row names a card this build plays;
  2. `baylee_cards::ranked::registration` (counts, sizes, commanders);
  3. the facts' blocked cards in force now;
  4. `baylee_cards::ranked::admit` against the table (the format's shape,
     every card's verdict under its key `standard`, `highlander` (European
     Highlander: `docs/banlists-and-formats.md`) or `commander`,
     rules-complete coverage, circled colours inside the commanders'
     identity);
  5. `ranked::Frozen::from_rows`, which is how the runner freezes what it
     offers.

  `admit` answers one sentence for the first few faults. The model is told each fault
  on its own instead, by card (`«Counterspell» is banned in Standard`,
  `«Made Up Card» is no card this build knows`,
  `«X» is a real card, but not one this build plays`), worded from the same
  checks. A deck passes only when every step does, and the tests hold the
  two to the same answer over a table of accepted and refused decks. What
  this check cannot see is a block or a catalog change after the facts were
  read. The host checks again at seating, so read the facts again before
  relying on an old deck.
- **An exclusion file** (`--exclude`, `deckbuild::exclude`) names cards a
  pilot's decks never hold, whatever the format allows: one exact name a
  line, as the registry spells it; `#` starts a comment. A name that is no
  card of this build refuses the file, naming its line. The trained net plays
  an export made on an older card catalog and reads some cards only by
  summary, and its agent hands that list over. Excluded cards are out of the
  pool, never lent, and a proposal holding one is refused by name. The
  version's record keeps the file's SHA-256 and how many cards it named
  (`excluded`).
- **The pool** (`deckbuild::pool`) is the cards a deck of the format may
  hold: rules-complete here, playable in the format by the table, not
  blocked. Cryptic Spires is left out, because it needs two circled colours
  chosen. The model never gets the pool pasted. It searches it (words of the
  name, type line or rules text, type words, a colour identity, mana values,
  commanders only, pages of 25) and reads cards whole (this build's card
  text, `lookup::compiled`). A name outside the pool is refused by the check
  with its reason.
- **The conversation** (`deckbuild::work`). Every reply is one JSON object
  with one action: `search`, `read` (at most 10), `propose` (the whole deck:
  `name`, `commanders`, `cards` as `{count, name}`, and `note`, its plan in
  two to six sentences) or, for `improve`, `change` (`out`, `in`, `note`),
  plus an optional `say`. A proposal is checked at once. A refusal lists its
  faults, at most 40, and the model answers again, until a deck passes or
  `--rounds` replies are spent. A conversation that begins again (a fallback
  taking over) is first told the task and the last
  proposal with its faults.
- **The model** is chosen as a seat's mind is (§"Which model plays, with
  what"): the profile or `--mind`, its key from the environment or this
  machine's credential store, never an argument. The model plays
  through `llm::deckchat`: one tool, `act`, whose input is the answer object,
  or that object as JSON where the profile answers `json` or `json_schema`.
  The profile's fallbacks, or `--fallback-profile`, take over in order when
  a model is limited, failing or out of budget.
- **Spend.** Under a settings file each model of the chain reserves its
  profile's game budget in the spend book before the work begins, as a game
  does, but under no day or month cap (owner, 27.11.2026: no caps for the
  AIs' deck work; the book still records it).
  It settles with what it spent when the work ends however it ends (Ctrl-C
  and errors included); a fallback that never answered settles at nothing.
  The record keeps the replies, calls, tokens and, where the price is known,
  the dollars.
- **Lent decks** (`deckbuild::lend`), for the pilots that cannot build (the
  fair house levels, the trained net). The deck generator
  (`baylee_cards::deckgen::build_synergistic`) builds from the format's pool
  in its shape, and the deck is held to the same check. A refused seed is
  passed over for the next, up to 64, and so is a Standard deck longer than
  sixty (the generator makes one in four of 61 to 75 cards, for its training
  variety). The archetype goes round with the seed. The same seed and the same facts lend the same deck. The precons are
  not drawn on: of the 89 this build plays, none is a hundred-card singleton
  or Commander deck, and the sixty-card ones are lists of the 1990s.
- **Improving** reads the newest version, its note, the format's last
  `--recent` games and any `--games` files (each held to 6,000 characters,
  24,000 in all). It lets the model move at most `--most` cards, each copy
  in or out counting once. A swap takes out and adds equal copy counts.
  Two empty arrays with a reason keep the current deck without writing a
  version. The spend ledger still settles. The operator can offer one swap
  after a loss with `--most 2` or up to three on demotion with `--most 6`.
  The result is held to the check, and the change
  is kept as a new version with `parent`, `removed` and `added`.
- **Tests** reach no model. A scripted chat answers fixed objects
  (`deckbuild/tests.rs`), and a stand-in Messages API answers
  `llm::deckchat`. `deck build` is played end to end against it. The facts
  are read from a stand-in gateway. Measured against a real catalog
  (27.11.2026: a local gateway in `guests` mode on a copy of the full
  catalog, its default terms of 2026-10-21 in force): a fresh guest read
  both routes without accepting them; of the 25,824 cards this build plays
  completely, 3,846 are in the Standard pool, 25,185 in Highlander's and
  25,153 in Commander's; four seeds a format each lent a deck the host's
  check passed, none passed over but one Standard seed of more than sixty
  cards.

