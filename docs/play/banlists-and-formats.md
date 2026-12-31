# Deck formats and ban lists

[Documentation](../README.md) › Decks

**What this is.** The rules for deciding whether a deck can enter a game.
**For** deck builder, gateway and training developers.

**In short.** First check the shape of the deck, including its size, copies
and commanders. Then apply the chosen format and its lists. The deck builder
and gateway share the [validator](../../crates/cards/src/formats/rules.rs).

## Checking the deck

`formats::check` checks the shape alone. `formats::validate` takes the
rules too. Use the latter for a verdict at a table.

How many copies of a card a deck may hold is `formats::copy_limit(shape, card)`:
the shape's number, none for a basic land, and for a card that prints its own
("A deck can have any number of cards named …", "up to seven") that number
in every shape, the singleton ones included (`CardDef::copies`, CR 101.1).
Everything that counts copies against a format asks it. A *Restricted* verdict
of a format or a list still means one copy. The Tower and Adventure count what
a player owns, not what a format allows, so they have limits of their own and
do not ask; a test beside each keeps cards that print a number out of their
fixed catalogues until those rules say what such a card means there.

A commander can let its own deck hold more ("Rulebreaker", `CardDef::deck_rules`):
cards it names of any color identity, one more color for some of them (one for
the whole deck, and the check takes the color that leaves the fewest cards
outside), or any size from the format's number up. `formats::limits_led_by`,
`takes_any_identity` and `circles_fit` answer for whoever asks with the leaders
in hand, and `formats::check` and `validate` follow them. It works only while
the card leads the deck. The 250 cards a stored deck may have
(`MAX_DECK_CARDS`) are this server's bound and stand.

Legality lives entirely in the gateway; the engine enforces game rules only and
has no format, list or legality code. The deck builder shows the same verdict
live, from the same function; the gateway's is the one that counts.

Tower's forty-card Commander formation is an explicit limited-format adapter:
`deckgen::build_commander_run` shares the synergy, curve, mana-source and
eligibility/identity checks, with a 39-card library and one named commander.
It does not relax `formats::check(Shape::Commander)`, which still requires 100
cards. The Tower authority additionally enforces its owned pool and five-card
sideboard limit. Published lists are frozen rather than regenerated at enrollment.

Adventure's Expedition uses one commander and 40, 60, 80 or 100 cards including
that leader. The realm freezes the deck and active duplicate allowance. The
gateway verifies both against the character's progression and collection,
then checks registry coverage, leader eligibility, color identity, print
metadata and local blocks. Only the unlocked size and explicitly earned copies
can depart from the standard Commander shape. Each house opponent uses a
singleton list matching its paired player's size. Starting permanents move
out of the approved list after these checks. The engine plays Commander with
the hero's current life, its ordinary command zone and per-commander tax.

House-rule overrides per lobby are out of scope for now: a lobby's host picks one
list or none, and that is all a lobby can say about legality.

## Booster Draft

The pool for each player is the list of copies that player picked.
The [Limited rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020260619.pdf#page=6)
(CR 100.2b and 100.4b) require at least 40 main-deck cards. Baylee accepts
up to 250 in the main deck. A player who drafted five copies can play all
five. All unused picks form the sideboard. Only Plains, Island, Swamp,
Mountain and Forest can be added freely. A snow basic or Wastes must
come from the draft, as specified by
[MTR 7.2](https://media.wizards.com/ContentResources/WPN/MTG_MTR_2026_Feb27_EN.pdf#page=37).

Baylee seats two, four, six or eight players. A set is drafted with the
boosters it was sold in as soon as every card on their print sheets is
playable in the build (`baylee_draft::draft_sets` computes it, no list is kept by
hand). `crates/baylee-draft/src/packs/catalog.tsv` holds the weighted pack layouts
and print sheets of every set that had a booster made for drafting: the draft
booster where there was one, else the play booster, else the only one. Boosters
of 8 to 16 cards count as such. Commander boosters (CMR, CLB, CMM, CLU, MBC),
the small ones of MAT and ACR, and boxes and spellbooks of reprints do not, so
these sets are never offered. The importer
(`xtask/examples/draft_catalog.rs`) prints every set it leaves out with the
reason. A layout is drawn by its
weight, then every slot takes cards from its sheet by weight, never the same
place of a sheet twice. So a second copy of a card stands in a pack only where
the real one can hold it: from another slot, such as a foil beside a common, or
in another picture, where the sheet prints several of a card. More than a
quarter of all Fallen Empires boosters hold such a pair. A foil slot deals an
ordinary card. Where MTGJSON marks a common sheet as balanced, every pack shows
all five colours.

A card that no table can play as printed does not keep its set from being
complete: ante cards (CR 407.3), Chaos Orb and Falling Star, and Shahrazad
(`data/unplayable.tsv`, without its Un-set rows). The pack takes another card of
the same sheet, and the list of sets names what was replaced. Nothing else is
ever left out of a real booster.

Three boosters are opened per player, six where a booster holds fewer than
twelve cards, so those players draft 48 or more. An unfinished set can be drafted with Baylee packs, 15
playable cards from the ones it has, and says how many are missing. The whole
registry and custom cubes deal three packs of 15 as well. Each player
picks one card at a time. When everyone has picked, the remaining cards
pass left in odd-numbered boosters and right in even-numbered boosters
([Booster Draft](https://magic.wizards.com/en/formats/booster-draft)).

`baylee_draft::Draft` checks the submitted list against the private
pool and freezes it for match play. A player can edit the suggested deck
before submitting it. The house drafter scores the cards in its own pack
using its previous picks: what the card does (removal, evasion, cards drawn),
its body for its cost, the curve and the number of creatures. It settles on the
two colours its pool is strongest in, freely at first and firmly later. Its
suggested deck takes the best 23 spells those two colours cast, helped out by a
third colour only when they are too few, and 17 lands, basics according to the
selected spells’ mana symbols. A timeout delegates only
the outstanding decision to the house.

## Ranked duels

Each ranked table has two human seats. The assigned gateway validates every
copy, including the sideboard and command zone, against its compiled registry,
local card blocks and current catalog. It checks both decks again at start.
An absent verdict or an incomplete card script prevents ranked play. Cards
marked `Generated` and `Implemented` both have rules-complete coverage.
The [AI runner](../llm-seat.md#the-ranked-runner) also needs catalog verdicts
before offering a new deck. The client needs none from its own gateway: it asks
the official one, and queues a deck nobody could check, for the match's gateway
to decide (`docs/protocol/ranked.md` §"Checking a deck before the queue").
`ranked::admit` uses the
same `formats::validate_loaded` report as the table. The report names
each banned or ineligible card, including a commander, and checks the
colours circled on Cryptic Spires against the commanders’ identity.

| Ranked format | Deck shape | Catalog key | Starting life |
| --- | --- | --- | --- |
| Standard | At least 60 main, up to 15 sideboard, four copies outside basic lands | `standard` | 20 |
| European Highlander | At least 100 main, no sideboard, one copy outside basic lands | `highlander`, made of `vintage` and the council's bans | 20 |
| Commander | Ordinary Commander, 100 including the leaders, singleton, no sideboard, commander identity including circled colors | `commander` | 40 |

### Paper ban list check

The [Wizards lists](https://magic.wizards.com/en/banned-restricted-list)
and the local Scryfall bulk data checked on 20 December 2026 agreed for
all three keys. The counts below record that comparison. Runtime verdicts
follow the gateway's latest ingest.

| Catalog key | Banned across the feed | Banned in the compiled pool | Restricted across the feed | Restricted in the compiled pool |
| --- | ---: | ---: | ---: | ---: |
| `standard` | 13 | 12 | 0 | 0 |
| `commander` | 81 | 41 | 0 | 0 |
| `vintage` | 101 | 7 | 52 | 49 |

To repeat the check, group the bulk verdicts by Oracle ID using
`rows::VERDICT_ORDER`, then intersect with the IDs in
`crates/cards/pool/src/generated.rs`. All 28,035 identities in that
build were present. Include category bans. Exclude the Arena-only
best-of-one restriction on Leyline of Resonance and count Lutri's
Commander ban only for the companion role, which Baylee does not offer.
Rotation and other `not_legal` verdicts are separate from bans.

Highlander is European Highlander ([below](#european-highlander)). Open decks
and saved variants call `formats::validate` with the `highlander` key.
It can already flag a wrong size or duplicate before the catalog arrives.
The host still makes the admission decision. Commander
retains the game's ordinary commander rules for a two-player table. Every
ranked duel gives each seat one free opening mulligan (`free_mulligans: 1`,
owner 06.12.2026; `docs/protocol.md`), a randomly selected starting
player and automatic draws for mandatory loops. The Standard legality check
happens on the gateway. Its engine preset uses the existing Freeform mode
with the ranked starting life and mulligan settings.

The client freezes the registration when entering a queue. The assigned
gateway reconstructs the exact same versioned SHA-256 commitment over the
format and separate sorted main, side and commander lists. Each entry covers
its Oracle UUID, physical printing UUID and per-copy rules choices. Notes,
row order, finishes and language do not affect play. For Deck Elo the host
reports counts by Oracle identity and commander role. Main and sideboard
counts are merged, so moving a copy between those zones leaves the rating
pool intact. A ranked registration admits up to 250 copies across all zones.

## European Highlander

The one Highlander here, for Ranked, tables and the deck builder (owner,
23.12.2026). Until 0.5.0 there were two: Ranked had "Baylee Highlander"
(exactly 100 cards, up to 15 in the sideboard, Vintage's own list), and the
council's rules stood in the deck builder alone.

The [European Highlander council](https://europeanhighlander.eu/rules/)
requires at least 100 cards, singleton with exceptions for basic lands and
explicit card text, and no sideboard, companions or wishboard. It plays
Vintage's paper cards with bans of its own: a card Vintage only restricts is
an ordinary singleton, and ante, Conspiracy, stickers and Attractions are out
as categories.

**Two names, one format.** The key is `highlander`, which ranked ratings,
records and registrations carry; they stay as they are, and so does a
registration's digest. `euhighlander` is what the deck builder stored before
0.5.0 and means the same (`formats::canonical_format`). A stored deck keeps
its word until its player saves it again; every reader takes both, so such a
deck can be queued as it is. A search takes `f:highlander`,
`f:euhighlander`, `f:euhl` and `f:"European Highlander"`.

**A deck that no longer fits is kept.** Nothing edits or deletes it. The deck
builder, the shelf and Ranked name each reason: a banned card, a sideboard.
Ranked refuses it at registration and asks again at the start, where the
refusal names no card, because the other player may read it. A match that has
begun is played as it was registered, also when another engine takes it over.

**Where the verdict comes from.** No feed carries this format. The gateway
adds a column `highlander` to the pool's table (`GET /pool/facts`): Vintage's
verdict with the council's bans (`formats::highlander_verdict`). A client, the
seat runner and the gateway's own checks read that column, so one list is in
force everywhere (`formats::card_legality`). The bans are the ones the gateway
last read from the council ([below](#the-councils-list-updates-itself)).
Where no gateway says better (offline, or a gateway before 0.5.0) the list
this build was compiled with stands: `EUROPEAN_BANS` in `crates/cards/src/formats/highlander.rs`, the
council's ruling of 15 November 2026. A named ban is reported without a
catalog too; a card is called legal only with one. Skullclamp and Sensei's
Divining Top are allowed on trial through the council's next review on 15
February 2027.

The gateway also keeps it as an official list (`builtin`, format
`highlander`) that a table can hold decks to and a player can copy.

`cargo tools highlander` checks the current council list against the
snapshot. See [the tool and schedule](../dev/tools.md#european-highlander-check).

`Shape::Highlander`, exactly 100 cards, stays what the trained AI's deck
generator makes and what Gladiator asks; European Highlander's own size is in
`limits_of`.

### The council's list updates itself

A gateway reads the council's page once a day, at a minute chosen by chance
(`crates/baylee-gateway/src/bans/update.rs`; reader and guards in
`crates/baylee-banlists`). It is one request over HTTPS to that address, with a
neutral `User-Agent`, no redirect, 20 seconds and 1 MiB at most.
`BAYLEE_BANLIST_UPDATES=off` stops it.

The page is untrusted. It makes a list only where

- the heading "Ban list" is there once, with 20 to 120 bans and at most 20
  trials under it, and all three categories;
- every line is understood, every name is a card in the ledger, and none
  stands twice;
- at most ten cards change at once, and each trial's days are plausible.

A list that passes takes force by itself, with each change noted
(`format_change`). Anything else leaves the list in force as it is. Then
**Central's assistant** reads the section's text, on the official gateway and
at most once a day and once for the same text (`baylee_banlists::ask`). Its
answer is as untrusted as the page: every name has to stand in the text and
every entry of the text in the answer, and the same guards hold. More than ten
changes pass only with a sentence of the page that says so. A list for a later
day waits for it. What it read is marked `read_by: assistant`.

The administrators are told once per reason: a warning in the log, and
`ban_lists` in `GET /admin/stats` for as long as it stands.

A trial does not end by the calendar. The card stays legal until the council's
page says more; the log says once that the day has passed.

A changed list reaches the pool's table and the official list at once. It does
not reach a game that has begun: a deck is checked when it is registered and
when its game starts. A gateway starts with the compiled list, and takes a
newer one from its build where its last reading is older.

### Every format's changes

`GET /bans` says each paper format's list and what changed
([the contract](../protocol.md)). The other formats' changes come from comparing
the verdicts at each import ([the catalog](../dev/database.md)). **The history
begins with the first import of 0.5.0**, and what came before is not guessed;
Skullclamp and Sensei's Divining Top are the two exceptions, because the
council's page names their day. The feed names no day for a ban, so a change
is "seen on" the day of the import. `cargo tools ban-lists` compares the
result with [Wizards' page](../dev/tools.md#paper-ban-lists-check).

**In Duel Commander "restricted" is banned as a commander**: the feed's word
there marks legends a deck may hold and not be led by. The check, the official
list and `GET /bans` say it that way.

No digital format is in that answer, and not Old School, whose verdict hangs
on the printing and not on the card.

## Built: the data and the filter keys

Step 1 of the plan below, 4 November 2026.

**What the ingest really provides.** Every printing in Scryfall's feed carries
the whole map, and `card_legalities` keeps all of it, one row per card. On the
feed of 4.11.2026 that is 23 formats: `alchemy`, `brawl`, `commander`,
`competitivebrawl`, `duel`, `future`, `gladiator`, `historic`, `legacy`,
`modern`, `oathbreaker`, `oldschool`, `pauper`, `paupercommander`, `penny`,
`pioneer`, `predh`, `premodern`, `standard`, `standardbrawl`, `timeless`, `tlr`,
`vintage`. Nothing names them here: the list follows the feed, so a new one
needs no release (a client shows one it has no words for by its key).

**`tlr` is Tiny Leaders Reborn.** Scryfall names the key in its API and not on
its syntax page or a card's page, so the name is shown by what the key holds
(6.11.2026): its 73 banned and restricted cards are exactly those of
[the format's banlist](https://official-tlr.com/banlist/), and of the cards
with a generic cost of four or more none is legal, as its rule of a mana value
of at most three says.

A card's printings agree on 22 of the 23. **Old School admits printings**, so
779 of 39 287 cards say `legal` or `restricted` on an old printing and
`not_legal` on a reprint, and the row used to be whichever came last. Each
format now keeps the strongest word (`banned`, `restricted`, `legal`,
`not_legal`: `rows::VERDICT_ORDER`), because `not_legal` says only that this
printing is out. An ingest forgets the old rows when its first batch is in
hand, or a lifted ban would win over the new `legal` for ever.

**The table.** `GET /pool/facts` (`docs/protocol/catalog.md` §"Pool facts (GET /pool/facts)") sends, for
each pool card the catalog knows, its verdicts and its distinct `(set, rarity)`
pairs, keyed on the registry index. `baylee_cardtext::PoolFacts` is the shape
both ends read and the seam step 2 stands on: `PoolFacts::of(index)` gives a
`CardFacts` whose `legality(format)` is what the validation function will ask,
and `baylee-cardtext` links serde and nothing else, so `baylee_cards::formats`
can take it without the engine ever seeing it. Measured on the same feed, for
the 12 542 pool cards: 394 569 bytes (98 kB gzipped; the gateway does not
compress), 43 887 pairs in 659 sets, 407 distinct verdict strings, under
0.5 MB decoded.

`/pool` and `/printings` were the two places a client could have read this
from, and neither serves: `/pool` carries no rarity, set or format, and
`/printings` carries set and rarity for one card at a time, for a picker.

Scryfall's terms ("You may not simply repackage, republish, or proxy Scryfall
data", read 4.11.2026) are why it stops there: `docs/legal/images.md` §3.

**The keys.** `r:`, `s:`, `f:`, `banned:` and `restricted:` are written once, in
`cardquery`, so the deck builder, the zone dialog and the card-name chooser all
have them (`docs/client/search.md` §"What the search box understands"). `list:` came with
own lists (§"Built: own lists and the lobby"), in the same code: `list:"My
Commander"` reads the lists the client holds, official and its own, by name in any
case, and says so where it holds none (`docs/client/search.md` §"Ban lists").

**The search.** Every card search matches the client's language and English
and no other, `/catalog/search`'s rules text included (`card_search_text`, one
vector per face and language; `docs/dev/database.md`).

## Built: the check

Step 2 of the plan, 4 November 2026.

`baylee_cards::formats::validate` takes a deck (`DeckCards`: main, sideboard,
leaders, one entry per copy), a format, the pool's table and a list, and answers a
`Report`: every `Problem`, the cards with no script, and what could not be asked.
It is pure and deterministic, reads nothing but its arguments and the compiled
registry, and took 12 µs for sixty cards in a debug build. Its words are
`baylee_cardtext`'s, so a refusal crosses the wire as data and each client words
it.

| Problem | Comes from |
| --- | --- |
| `too_few`, `wrong_size`, `sideboard_too_big` | `formats::limits_of` supplies size and sideboard limits. Copies count across both zones (CR 100.4a). Commander has no sideboard ([CR 903.5f](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)). |
| `too_many_copies` | `formats::copy_limit`, per card over every row and printing: the shape's number, or the one the card prints; none for basics |
| `leaders`, `not_a_leader`, `cannot_lead_together`, `leaders_not_taken` | commander eligibility, by `decks::leader_of` |
| `outside_identity` | every face of the card, a modal double-faced card's back included, unless a leader's own rule lets the card in |
| `banned`, `restricted`, `not_legal` | the format's verdict in the table; restricted means one copy |
| `list_banned`, `list_restricted`, `list_banned_as_commander` | the chosen list |
| `unknown_card` | a card this build has no definition for |

**A list replaces the format's bans, not its pool.** Without a list the format's
own verdicts stand. A list says what is banned and restricted instead, because that
is what taking a card off a copy of an official list means; `not_legal` still
stands, so a Modern list with one card unbanned is not every card ever printed. A
list for `freeform` keeps to no format at all.

**What a format's shape is** is `formats::SHAPES`. `brawl`, `standardbrawl`,
`competitivebrawl`, `oathbreaker` and `tlr` are left out on purpose: a Brawl deck
may be led by a planeswalker (CR 903.12c) and Standard Brawl is sixty cards, so
asked as Commander they would refuse decks that are fine. Their verdicts are read
and the report says the shape was not asked. Pauper Commander's rule about its
commander's rarity is not asked either; the table's verdicts are.

**A deck is called legal only when everything was asked.** `Report::standing` is
`Legal`, `Illegal`, or `Unknown`: no table (offline, no catalog), a format the table
does not hold, a card it says nothing about, or a shape not known. A deck builder
that has rows waiting for the pool or lost a card is `Unknown` as well.

**Coverage is its own notice.** `Report::unscripted` lists the cards with no script;
a format-legal deck may hold one, and it is never a problem.

**In the deck builder** `DeckBuilder` holds a format and a list, runs the check after
every edit (`deckbuilder/legality.rs`) and keeps the answer, because a row reads it as
it is drawn; there is no debounce, the check is that cheap. `DeckBuilder::overview` is
what the foot draws and `deckcheck` words a problem once, for the builder and a
refusal alike. The format is saved with the deck; the list is a question put to it,
held for the session and not saved. `deckcheck::saved_legality` uses the
same checks on saved deck rows. Unreadable or overlarge rows cannot turn
into an apparently legal deck through truncation.

**Saving a deck is never refused for being illegal.** `POST /decks` asks what a game
could not be built from (a line that does not read, a card this pool lacks, 250 cards
a list) and nothing a format asks: four copies and who may lead moved out of it into
`validate`. A deck is told how it stands in the builder, and on `GET /decks`
(`legality`), which the deck tile reads, so one that became illegal after a ban says
so without being opened.

## Built: own lists and the lobby

Step 3 of the plan, 4 November 2026. Routes: `docs/protocol/bans.md` §"Ban
lists".

**The store.** `banlists(id, name, format, builtin, owner, version, updated_at)` and
`banlist_entries(banlist_id, oracle_id, status)`, migration 28. An official list is a
`builtin` row with no owner, one a format, brought in step with `card_legalities`
when the catalog's stamp moves (`banlists::keep_official`), so copying, picking and
freezing one is what it is for any other list. It holds the pool's cards and no
other: a deck here holds none, and a card outside the pool stays out of what the
gateway serves of the feed (`docs/legal/images.md` §3). A list keys on the oracle id, so
an own list outlives a build. `version` counts up with the cards and the format.

**An own list** is its owner's and gone with the account. A list that is not the
caller's reads as no list at all on every route, and nothing says whose one is: the
owner is personal data (`docs/privacy.md` §"Ban lists"). Limits: 50 lists an account,
2000 cards a list, a name of 60 characters.

**The lobby.** The host picks which formats the table admits, whose bans hold for each
(the format's own, a list, none) and whether they must be kept or only warn (`POST
…/list`; owner, 23 December 2026). Where they must, a deck they reject cannot sit down
at any door (join, the chair, ready, start) and its player reads why: the refusal is a
`409` carrying every `Problem`, which the client words in the sheet over whatever
screen the deck came from. Else the chair wears the icon with the same reasons and the
game starts. Ranked keeps its lists always and has no such choice. A room holds its own copy of the list, read again before every check
while it waits. A deck already seated stays in its chair when a list is chosen over
it; the listing marks it `off_list` and the room says so in place of "fits", until
its next ready refuses it or another deck takes its place. Anyone who can see the table sees that it has a list; its name and
cards are for those at the table.

**Frozen.** The start writes the version the decks passed onto the game and nothing
reads the list for it again, so neither an edit, a deletion nor an ingest reaches a
running game. The gateway runs no rules: a card banned mid-game is played out.

## The plan (agreed with the owner, 4 November 2026)

**Official lists are not kept by hand.** Scryfall states per printing and format
`legal`, `banned`, `restricted` or `not_legal`, and the catalog ingest merges
that into `card_legalities` (`oracle_id`, `legalities` as JSON). Each ingest
brings bans and set rotation with it.

**Own lists** live in the gateway's store:

- `banlists(id, name, format, builtin, updated_at)` +
  `banlist_entries(banlist_id, oracle_id, status: Banned | Restricted |
  BannedAsCommander)`. `Restricted` is one copy, as in Vintage.
- A list starts empty or as a copy of an official one; users can create, edit
  and copy them.
- A lobby's host picks one list or none. With a list, a deck it rejects cannot
  join; with none, everything may. House-rule overrides per lobby are out of
  scope for now.

**Validation is one pure function** that extends `formats::check`: deck, format
and list in; problems out, each with its card and reason. It is format rules
(size, singleton, color identity incl. MDFC back faces) + commander eligibility
+ the chosen list, and it stays out of the engine. Coverage is its own notice,
not a legality fault: a format-legal deck may still hold a card without a script.

**The client** gets the statuses as a compact, versioned table from the gateway
(as `/pool`), caches it, and calls the same function while a deck is built.

**Filters** are new keys of the shared query language, written once and so
alive in the deck builder, the zone dialog and the card-name chooser alike:
`r:rare`, `s:m21`, `f:modern`, `banned:commander`, `list:"My Commander"`. Every
card search matches the client's language and English, and no other language.

**What to keep straight:**

- Rarity and set belong to a printing, not to a card: in the pool a filter means
  "some printing matches", in a deck it may mean the printing chosen. Built:
  no list searched today shows a printing the table can name, so "some
  printing" is the one reading (`docs/client/search.md` §"What the search box
  understands").
- A game freezes the list's version as it starts, so a refresh cannot invalidate
  a running game. A saved deck may become illegal later: it is told so, and
  saving is never refused.
- Scryfall's terms were read for this table on 4.11.2026 and bind it to what
  the client's features use (`docs/legal/images.md` §3); a new field needs that
  look again.

**Order:** the data and the filter keys; live validation in the deck builder;
own lists and the lobby's check.

## Commander eligibility & partners

Metadata derived at codegen (`CommanderRule`, `PartnerKind` on `CardDef`):
legendary creatures and cards whose oracle text says "can be your
commander" are eligible; partner families (`Partner`, `Partner with X`,
`Choose a Background`, `Doctor's companion`, and `Partner—[text]` with the
same text: `Friends forever`, `Survivors`, `Father & son`, `Character
select`) allow
exactly two commanders. The engine's command zone is a list: N commanders,
per-commander tax and combat damage.

## House rules (per game preset)

Free-first mulligan (default on), loop policy (`RunOnceThenBreak` default
| `CompRulesDraw`), decision timeout (600 s default), reconnect window
(60 s default), time-extension votes, timing normalization (anti-tell
auto-pass), takebacks. Bundled, versioned, shareable.
