# Messages for a language-model seat

[Documentation](../README.md) › Computer players

**What this is.** The **normative** format for decisions and replies. **For**
authors of seat bridges and model integrations.

**In short.** The bridge describes the position and the answers the engine
offers. It checks the reply before sending it to the table. For settings
and cost controls, see [language-model seats](../llm-seat.md).

Five rules carry most of it:

1. The state is told as prose, one object a line; the answer is JSON
   held by a schema or a tool (§"The format").
2. The deck is told as the provider reads it: in full where a prompt cache
   serves it back, by name where every token is read again (§"The deck"),
   and the constant head of a conversation is cached for an hour on
   Anthropic's API (§"The cache").
3. A message says nothing a schema or the system prompt already says
   (§"Boilerplate").
4. A later message of a turn tells the board as what changed since the
   turn's last whole board (§"Delta wakes").
5. An answer may carry a plan for the questions after it, a pass `until` a
   point of the game, and how to `react` to an opponent's spell meanwhile;
   the seat runs them without a call and asks the model at anything they
   do not answer exactly (§"Plans").

## Measuring

The numbers on this page come from the seat transcripts of 17 recorded
Commander games (861 model calls; `baylee-play/target/seat-transcripts`,
read-only) and were measured on 2026-10-06 by the scripts kept beside the
design (`measure.py`, `calibrate.py`, `formats.py`, `delta.py`,
`requests.py`, `sim.py`, `sim_impl.py`). The minds in the corpus are
DeepSeek through the OpenAI-compatible path (tools, provider cache),
OpenAI-compatible endpoints without a cache (LM Studio), and `agy`
(Gemini; an agent CLI no Baylee program starts any more, 08.12.2026). No Anthropic game is in it: what is said of the Anthropic path
is a projection from the same message sizes at that API's prices.

Tokens are counted with tiktoken `o200k_base`, offline. DeepSeek's own
count is 1.14× o200k on these messages (median of 106 calls, p10–p90
1.09–1.25); the crate's `narrator::estimate_tokens` (characters / 3) is
1.09× o200k. The token budgets the tests hold are in `estimate_tokens`.

Before this design a running wake cost 801 tokens (median; p90 1,219) and
the first of a turn 6,726, because the deck's full text (5.0–6.3k) went
with it: the deck was 34 % of every token sent. Between two decisions of
one turn 91 % of the state lines were unchanged (median). And 60 % of the
750 calls of the ten games with at least 20 calls answered something a
plan or a standing pass could have: the calls were the cost.

## The format

Two-Headed Giant wakes name both active players. The captain makes one
declaration for both heads and orders the team's simultaneous triggers.
The attack, block and trigger menus say when they cover both heads and
use the usual IDs. Each head takes its own priority decisions. Passing
lets the partner act before the team yields priority if the partner has
yet to pass. Hands, mana and land plays stay with their owners.

Foretell's special action is an explicit priority option when the engine
offers it: pay {2} and exile the named hand card face down. Standing orders
must not classify a window containing `LegalActions::foretellable` as
"nothing to do". Taking the action also ends the preceding mana-tapping
sequence. The later cast uses its separate foretell casting mode.

Suspend is offered the same way (CR 116.2f, 702.62a): `Suspend X for {U}
(exile it with 4 time counters on it; paid from your pool)` when the cost
floats, and with its taps first when the engine names it in
`LegalActions::unpaid_suspend` (`wake::reachable_suspend`): Ancestral Vision
beside untapped Islands was never offered (Carbon block 3). A window whose only
play is such a suspend is not one with nothing but mana in it.

A question the engine asks while the view stands in another step says the
step it belongs to: a division of combat damage is headed `damage` and says
"As the first-strike combat damage step begins, before any damage is dealt"
(CR 510.1), though declare blockers has not yet handed over. A colour chosen
as an ability resolves (Wild Mongrel) is "Choose a colour for ..." with the
colours' letters for ids, and a plan's `color B` answers it. A price that
nothing untapped reaches ("Pay {21}?" beside seven Swamps) offers only the
no, and says why (CR 118.3, 608.2d).

A cost that names several permanents of one kind is asked one question a
permanent, every one before anything is paid (CR 601.2h), and each says
which it is: Gush's alternative cost asks "the first of the 2 Islands Gush
#12's cost returns, asked one at a time (the next is asked after this
one)", then "the second of ...". The cost is read off the note's route and
the card (`baylee_ai::spend::cost_place`), and the place off the board: an
Island named for the first is not offered for the second. Where the board
cannot say, the line names how many and not which. Each question said only
"exactly 1", and the model read Gush as returning one Island (report
01a23835). A cast's cost only: an activated ability's cost questions carry
no note naming the ability, so Clock of Omens' "Tap two untapped
artifacts" still asks "exactly 1" twice.

The list since the last decision marks the phase each run of lines happened
in (`-- combat --`) and, in combat, each damage step
(`-- first-strike combat damage step --`, `-- combat damage step --`), from
the step the host writes on each log line (`LogEntry::step`, protocol 44): a
double striker's two hits read as one step's otherwise (CR 510.4). A spell on
the stack that divides its damage says each target's share
(`targets Grizzly Bears #64 (1 damage), Hill Giant #65 (2 damage)`, CR
601.2d).

A triggered ability a permanent was granted names its grantor and reads the
grantor's sentence, and a ward trigger is about the spell it may counter,
not aimed at it (CR 702.21a; owner's QA 06.12.2026, #17):
`#112 your ability of Optimistic Scavenger #23, granted by Sheltered by
Ghosts: "Enchanted creature gets +1/+0 and has lifelink and ward {2}." ·
about Lightning Strike #77 (not a target)`. A permanent that prints ward
reads its own `"Ward {2}"`. Before, the granted ward read no sentence and
said it targeted the spell (`narrator::board::grantor_name`, `names_ward`).
Below rules revision 1 the host still sends the old shape
(`docs/protocol/views.md` §"What an ability on the stack says it does (view
version 17)"), and the line reads as before.

The designation of a face-up Class or any permanent with a higher level is
written as `Class level N`. Level counters have their own count.

The state stays prose. On 602 captured boards, re-encoding the same state
(header, log and question unchanged) costs, per whole wake:

| encoding of the state | whole wake, median | against prose |
|---|---|---|
| prose, `·`-separated, one object a line (what is sent) | 851 | — |
| abbreviated prose (`[Leg PW-Elspeth] L3`, `#208T`) | 786 | −8 % |
| a line table (`#id \| name \| type \| P/T`) | 815 | −4 % |
| JSON, short keys, no defaults | 1,121 | +32 % |
| YAML, flow style | 1,182 | +39 % |
| YAML, block style | 1,263 | +48 % |

JSON and YAML pay for keys, quotes and braces on every object, and invite
an answer in the same shape with invented keys. The answer stays JSON: it
is held by a schema (`--json-schema`, `StructuredOutput`, the `decide`
tool), it is 35–60 output tokens against thousands of thinking, and its
`ask` refuses a stale answer (`Menu::resolve`). Ids are the handle: 765 of
814 recorded answers used `pick`, and none of the six games that wrote a
summary had an answer refused; a name alone is ambiguous (two Treasures).

JSON API answers share one decision reader (agent-CLI answers did too, until 08.12.2026). A missing,
null or blank `concede` field is no concession; an explicit reason carries
the concession and its explanation. The tool-call form still uses the
separate `concede` tool with its `reason` argument. Regression tests cover
both JSON modes: the API path previously treated mere field presence as
concession and lost a real concession's reason (24.10.2026).

On its own decision a model may concede once it sees no realistic way
for its side to win or draw. It checks possible responses, blocks and
draws it can reach in time. When in doubt it plays on. The prompt asks
for a short reason based on public information. The model makes the
choice, with no automatic life or board threshold. A draw offer still
takes its own yes/no answer, and a decision for a controlled player
never permits a concession on that player's behalf.

For tool conversations, a provider's `reasoning_content` is kept verbatim
on its assistant messages, including an empty string. Current DeepSeek
thinking models require this field on subsequent requests carrying tools;
dropping it causes HTTP 400 errors
([provider contract](https://api-docs.deepseek.com/guides/thinking_mode/)).
The trimmed text shown to a player is separate from those protocol bytes.
JSON modes do not replay this extension. A new conversation carries a full
board and saved notes; the shared prompt no longer promises a reset on
every own turn, because managed API conversations span turns.

## The deck

On a Same deck table the prefix says everyone knows the list and each
player shuffles a separate copy. It prints the list once, using the
registered cards from the table even when the bridge brought another deck.

The deck is told once, in the conversation's constant prefix, in one of
two ways, chosen once a game from how the mind is reached
(`narrator::DeckText`) so the prefix never changes bytes within a game:

- **Full**, where a prompt cache serves the prefix back at a tenth of the
  price: Anthropic, a remote OpenAI-compatible endpoint.
  Every card's text, once.
- **Names**, where every token of every call is read again: an
  OpenAI-compatible server on loopback (LM Studio, llama.cpp). The prefix
  lists the cards by name (620–664 tokens for a 100-card deck against
  5–6k in full) and a card's text is told under "New cards" the first time
  the card is seen; 21–55 of a deck's cards appear in a recorded game.

Reminder text a model knows by heart is stripped from the prefix and from
"New cards" (`narrator::strip_reminder`): a whole-line parenthesis (a basic
land's mana), one after a bare keyword the narrator names, or after a
sentence ending in one. A keyword's reminder after a cost or a number
(`Suspend 4—{U} (…)`) stays. Measured on the 100-card fixture of three
precons' cards (estimated tokens, 2026-10-06): full prefix 4,685 → 4,508
(−3.8 %; the corpus decks' parentheses were 9–12 % of their prefix, most
of them after a cost or a number, which stay); the names prefix 677.
Those numbers predate 13.10.2026, when the seats' display names and the
deck's own name left the prefix (a few tokens fewer; not re-measured).

## The cache

On Anthropic's API the system block and the prefix block (the game, the
seats, the deck) carry `cache_control: {"type": "ephemeral", "ttl":
"1h"}`, and the top-level automatic breakpoint on the growing tail stays
at the default five minutes, after them, as the API requires
(`llm::anthropic::long_cache`). Between two of a seat's turns the other
players act, often past five minutes in a four-player game (recorded games of the old agent-CLI seat showed the same miss: 30.8k and
32.7k uncached after a quiet stretch), and an expired entry is written again whole.

An hour's write costs 2× the input price, a five minutes' 1.25×. The usage
tells them apart (`cache_creation.ephemeral_1h_input_tokens`, read by
`Usage::of_anthropic` for the API), `Price` carries
`cache_write_hour`, and a call's worst case counts the dearer write as its
input rate, so a reservation stays at or above the bill.

Everything before the last breakpoint is byte-stable within a game, in
render order: the tools (`decide`, `concede`) or `--json-schema`,
`SYSTEM`, the prefix. The
per-message header (the clock, the stops) comes after it. A `SYSTEM`
edit is a cache miss for every seat: they ship together, in one release.
The hour's TTL is set by the bridge.

For an OpenAI-compatible profile with `session_api: true`, the conversation
continues across turns up to the configured size bound. The complete transcript
is still sent with its session header, so an endpoint can safely recognize the
unchanged prefix and append only new messages. This is context reuse, not a
claim about provider token accounting; only usage reported by the endpoint is
booked. Lifecycle and inactivity heartbeats are specified in `docs/llm-seat.md`
§"Managed API sessions (optional)".

## Boilerplate

- The header is the question, the turn and whose, the step by the name
  stops use, and the seconds left: `DECISION q12 · turn 7, yours · main1 ·
  25 s`. The stops the model set follow it: they are state it chose.
- A question that picks one option does not end with how to answer it
  under a schema or a tool (the schema says it); under plain JSON it does.
  The shapes a question itself carries (piles, blocks, attacks, how many
  ids) are said to every model.
- A library or graveyard a question puts cards into, or a search goes
  through, is named by the cards' owner (CR 400.3; `Table::whose_cards`):
  "your" only for the seat's own. Architects of Will aimed at P2 reads
  `pile 1: the top of P2's library`, a Bribery `QUESTION: Search P2's
  library`, and Jace's +2 is `This is the top card of P2's library`, never a
  scry. A seat was told "your library" there before 11 Nov 2026.
- A card the seat is shown out of a hidden zone says where it is, as far as
  the question knows: a search's candidates `(in your library)` or `(in P2's
  library)`, a hand looked at `(in P2's hand)`, a wish's `(outside the
  game)`, any other `(shown to you)`; a library's public top card `(on top of
  P2's library)`. Before 11 Nov 2026 every one read `(somewhere you cannot
  see)`.
- An empty mana pool is not said.
- Log lines that read the same once written are folded into one with a
  count (`(4 times)`).

The crowded fixture's wake (twelve creatures a side) is 1,043 estimated
tokens, held at 1,150 by `a_wake_holds_its_token_budget`.

## Delta wakes

The first wake of a turn tells the whole board. A later wake of the same
turn and conversation tells it as what changed since the turn's last whole
board (`narrator::delta`):

```text
Board as at q12, except:
You (P1): 17 life · library 45 · hand 3 · graveyard 2
Your battlefield, changed lines (the rest as before):
  lands: Forest #21 (tapped), Forest #22, Mountain #23
  no longer here: Llanowar Elves #30
Stack (top first; the top resolves next):
  #50 Lightning Bolt · your instant spell
Your hand, changed lines (the rest as before):
  no longer here: Lightning Bolt #50
Your graveyard (2): Shock #60, Llanowar Elves #30
```

- The difference is always from one whole board, never from another
  difference: a model that reconciles a chain of differences attacks with
  creatures that died.
- The board is told whole: at the first wake of a turn; in a new
  conversation (a fresh API conversation);
  when the model asked for it with `board: "full"` (for the next message);
  when something of the other side's is on the stack (a decision to read in
  full, not to reconcile); and when more than four lines in ten changed
  (the larger of the lines new and the lines lost, against the board's
  lines now).
- A part of the board (a seat's line, a battlefield, the stack, a hand, a
  zone line, the combat) is told by its heading. Unchanged, it is left out.
  Changed, it is told as its new lines and `no longer here:` with the
  objects it lost, when every line it lost names an object; otherwise, and
  whenever its heading changed (`Stack: empty` to a stack), it is told
  whole. A part that is gone is `<part>: none now.`
- The question's own lines name every object an answer may use, so no id
  has to be recovered from an older board.

Simulated on the recorded games (`sim_impl.py`, 2026-10-06): 450 of 796
later wakes become differences; the median wake is 478 tokens against 762
before (−37 %), and on a no-cache provider the context read per call is
4,603 against 9,617 (−52 %, the names deck included). The design's looser
rule (a difference from the previous message, `sim.py`) predicted 412 and
4,512; the gap is the price of never chaining differences. On the narrator
fixture an unchanged board's second wake costs under 400 estimated tokens,
and a turn with a land tapped, a creature dead and a spell cast 260
against 351 told whole. On a cached API path a wake is in the uncached
tail: about 300 tokens saved at Sonnet 5.5's $2/M is $0.0006 a call. The
win there is §"Plans".

## Stops

A priority round with nothing of the other side's on the stack reaches the
model only in a step it stops at, and there only when it could do
something (`wake::offering`: a land, a spell or an activation its untapped
sources reach, not mana alone). Every other question, a declaration with
something to declare, a payment owed, a cleanup window and an opposing
spell or ability reach it wherever it stops (`wake::WakeFilter`, whose
module docs are the rules in full). An ability of the seat's own that someone
else aimed at it is an opposing one here: Confusion in the Ranks is controlled
by its enchantment's player and aimed by the player whose permanent entered
(`PlayerView::foreign_targets`, `decision::opposes`).

The default rail (`wake::MIND_STOPS`) is the seat's `main1`, `blockers` and
`main2`, and the other side's `attackers`, `blockers` and `end_step`. An
answer's `stops` replace it, side by side, until another answer sets them:

```json
{"ask": "q12", "pick": ["p"],
 "stops": {"mine": ["main1", "blockers", "main2"],
           "theirs": ["attackers", "blockers", "end_step"],
           "hard": {"theirs": ["end_step"]}}}
```

They are the table's three-way phase toggles (`automation::RailStop`), as
a mind sets them (9 Dec 2026). A step on neither of a side's lists is
passed (dim). A step on `mine` or `theirs` is a stop (lit). A step under
`hard` is a hard stop (red) and is a stop too, whether or not it is also
listed. An `until` passes a stop and not a hard stop: there the mind is
woken, and the `until` ends as at every wake. A hard stop holds against
`until` and nothing else: a window with nothing to do in it is passed,
and `blockers` still waits for a combat the seat fights in. `stops`
replace every row, hard ones too, and the header's `stops:` line names
the hard ones after the rest. The mind's rail does not follow a player's
preset rail: a model that wants a player's red stops writes them. An
agent over MCP sets the same rail with `seat_stops`
(`docs/client/client-mcp.md` §"Choose where you are asked").

- The names are the header's (`narrator::step_id`): `upkeep`, `draw`,
  `main1`, `combat_begin`, `attackers`, `blockers`, `damage`,
  `combat_end`, `main2`, `end_step`; the system prompt lists them and the
  default. The rules' names are read too (`declare_blockers`, `combat
  damage step`, `end`), in any case, with spaces or hyphens for the
  underscores (`wake::stop_row`). A name that is no step is left out, so
  the header's `stops:` line is what the seat stops at. Before 3 Nov 2026
  only the short names were read: a model that wrote `declare_blockers`
  was never woken there.
- `blockers` is held to a combat the seat fights in, whoever chose it: the
  window after blocks (CR 509.4) wakes the seat only while a creature of
  its side attacks or blocks. It is where a pump, a regeneration or a
  removal on a blocker is cast. Until 3 Nov 2026 the rail had no such row
  and the prompt never named it, so the seat passed every one of those
  windows and the games models played had no combat trick in them (51
  reports in the two runs of 2–3 Nov). Unheld, the row would cost a call
  every combat; held, it costs at most one a combat the seat fights in
  with something to cast or activate.
- `damage` is not held: after first-strike damage and after regular
  damage, for a model that names it.
- An activation the card allows in one step alone ("activate only during
  your upkeep": Ashen Ghoul's return from the graveyard) wakes the seat in
  that step whatever its stops say, when its sources can pay it: the
  window is the ability's only one. Before 3 Nov 2026 the default rail,
  which has no `upkeep` row, passed every such upkeep.

## Prices above the printed one

A spell the seat taps for is cast off the pool, and the mode question counts
the pool, so taps for the printed cost used to take every dearer way off the
table: Journey of Discovery with fourteen lands up lost its entwine. Each price
the lands can pay is now an option of its own, with its whole price and its
taps (`wake/raised.rs`), and the question then asks what it always asks, with
that way on it. The ways the mode question lists (entwine, overload and any
mode with its own cost, a kicker with its own targets, an alternative cost with
mana in it, dash, mutate, a prototype, a back face) are the engine's own list
(`LegalActions::cast_ways`), legal targets asked, so no way is invented. A
kicker, buyback, multikicker and replicate are asked once the cast has begun
and share the plain cast's legality, so they are read off the card: a kicker's
price, a buyback's with what comes off it (`LegalActions::buyback_less`), and
multikicker and replicate once and as often as the lands pay. A price that
does not fit the lands is not listed, and a printed price no way stands at is
dropped (Cyclonic Rift with nothing to bounce).

A way whose cost has an X (a foretold Starnheim Unleashed's `{X}{X}{W}`) is
planned at X = 0 and says so: "with foretell for {X}{X}{W} (taps Plains #0;
X is 0 in this count, and you choose X when you cast it)". The X question then
asks from 0 to the most the pool and the untapped sources pay for the cost
the question's note names (`DecisionNote::cost`), where the engine's own range
is open (CR 601.2b) and was told as "from 0 to 4294967295". Where the seat
cannot read the sources, the engine's range stands. A restricted mana ability
counts where its restriction admits the spell, read off the view since the
question carries no offer (`baylee_ai::mana_sources_in_view_for`, CR 106.6):
Vodalian Arcanist's `{C}` for an instant or a sorcery, never Ancient
Ziggurat's for one (Carbon b7, attempt 22, q214: Invoke the Firemind was
asked "from 0 to 2" beside an Arcanist, where 3 is paid). Restricted mana
already floating is the view's by colour alone and counts as if it may pay:
X is announced before mana abilities (CR 601.2b, 601.2g), so it was made
before the cast began, nearly always by the seat's own taps for this spell.
Where it may not pay, the bound is too high and the cast is reversed for want
of mana (CR 601.2h, 734.1), as any X past the mana was under the open range.

Taking one taps for that price and casts, and the question then comes as it
always does: the model answers it, so "Cast Capsize with its buyback for
{4}{U}{U}, and have the spell back" is followed by the buyback's yes or no,
which says what buyback does and when it does not (countered, or no target
left). A buyback with no mana in it has no price of its own and comes to the
plain cast: "Pay its buyback (pay 4 life)?". The multikicker count is a number
up to what is floating, so a model that took "kicked up to 3 times" may answer
fewer out of the same taps; zero is not kicked. While a land is left untapped
the question's top reads the engine's ceiling of 50 instead, and a count the
mana cannot pay reverses the cast (`docs/protocol.md`). A spell on the stack
says how it was kicked, that its buyback was paid, and the X announced for
it ("X is 3", CR 601.2b, 107.3a); an ability on the stack says its X too.
The view carried the X and the seat never read it, so Gaze of Granite
resolved over a model that could not tell what it destroyed (Carbon b3,
11 Nov 2026). An ability whose source is gone (a token that died) is named
as the ability knows it, the token's name or the card it is printed on, never
"an unnamed object".

A cast paid in its payment window (the card cast first, its mana made after,
CR 601.2g) is told as that: "You are casting Sphinx's Revelation #50 (X is 2)
and owe {2}{W}{U}{U} for it", and that passing short cancels the cast, the card
staying where it was and what the window tapped for it untapping, as the
engine does (CR 601.2h, 734.1). The card is not on the stack yet, so the X is
read back from the price. Until 12 Nov 2026 the window said "pass and leave
it unpaid (what it was for is lost)" and named neither (Carbon d1, d2).

One pick covers every listed tap and the cast. For example, when
`a2` offers Lightning Strike tapping two Mountains, the API answer
`{"ask":"q12","pick":["a2"],"then":{"targets":["P2"]}}` can also name
its target. The API and [MCP seats](../client/client-mcp.md#pay-and-cast-with-one-answer)
share the payment and target checks (`llm::Payment`, `llm::NamedTargets`).
A card that asks once for each opponent (Mass Mutiny) takes the target named
for each as its question comes, in any order; an opponent for whom none was
named is declined where the card says "up to one".
Each tap still has its own engine decision. These decisions do not need
a new model call. A tap with a real choice can pause payment (below).

A cast the lands pay is listed with the planner's taps first, which keep
the colours the hand needs most (`manaplan::prioritize`), and with up to three
other ways to tap for it (`narrator/menu/payment.rs`, `cast_others`): a
restricted mana's rider, a priced source in place of a coloured one, and,
since 9 Dec 2026, the cost paid leaving other mana up, as a payment window
lists it. The seat taps no land by hand, so which mana stays up through the
other side's turn is chosen among these: over two Forests and two Islands a
green two-drop is offered tapping both Forests, keeping {U}{U} up for a
Counterspell in hand or for the bluff of one, and tapping a Forest and an
Island. The system prompt says what untapped mana tells an opponent and when a
bluff pays; before, the seat saw one way to tap and took it (owner, 9 Dec
2026).

A resolved spell that more than one effect wants instead of the graveyard asks
its controller which applies (`docs/protocol/decisions.md`, "Where a resolved
spell goes"). The narrator says the spell has resolved and that the others then
do nothing, and each option says what it does: "Buyback: it goes back to your
hand, to cast again at its full price", "Rebound: exile it, and cast it free at
the start of your next upkeep, once", the adventure's, or a plain exile. It is
answered like a mode (`m1`, `m2`), and a seat playing another player's turn
answers it for them.

## Plans

An answer may carry three optional fields beside `pick` (`decide`'s
schema, `SYSTEM`'s "PLANS" paragraph with a worked example):

```json
{"ask": "q38", "pick": ["a2"],
 "plan": ["activate #209", "choose Swamp", "cast #141 -> P2", "pass"],
 "until": "my_turn", "react": "targets_me",
 "say": "Fetch a Swamp, then the Shaman."}
```

### `plan`

The steps that answer the questions after this one, in order, one string
each (`narrator::GRAMMAR`, parsed by `narrator::Step::parse`):

| step | answers | read against |
|---|---|---|
| `play #id` | priority | the lands offered |
| `cast #id [-> targets]` | priority, then the targets the cast asks | the spells castable now, or an option whose taps the seat plans; the targets as `then.targets` |
| `activate #id[:n] [-> targets]` | priority | the abilities offered; `:n` the ability's number as the menu prints it, needed when the object offers several |
| `choose <name or #id>[, …]` | cards, piles, a legend, targets, cards to the bottom | the options; a name only when every option it names shares one card (a search shows fresh ids), and each use of a name takes the next one |
| `yes`, `no` | a card's yes or no; never a draw offer | |
| `color W/U/B/R/G` | a colour | |
| `mode m<n>` | how to cast it, and a choice made as something resolves or enters | the modes offered, a choice's options in words for what each does, a secret number (The Toymaker's Trap) under itself; `n` is a printed mode's own number (Rith's Charm's Saprolings are `m2` even when the first mode has no target and is missing from the list), and a mode not offered stops the plan |
| `n <number>` | a number | its range |
| `attack none`, `attack #id@P<n> …` | attackers | every pair offered |
| `pass` | priority | |

A step that does not parse refuses the whole answer, with the reason,
before anything is sent, as a bad `pick` does. `then` and the older
`hold: "until_my_turn"` are still read.

The seat (`llm::seatstate::Seat`, shared by the minds)
runs the plan one step a question, without a call, each step read against
that question's own offer exactly as an answer of the model's is
(`Menu::plan_decision`). While a plan has steps, every question of its turn
goes to the mind (`wake::Verdict::Planned`), so no standing order passes a
window the plan wanted; an attack with no attacker and a block with no
blocker are declared as at any other time, since "none" is their one answer,
and the plan goes on at the next question (Carbon b7, attempt 8, q207: a
seat with no creature had its `pass, pass` stopped there). An `attack none`
step that declaration made is counted as done at the next priority. The
seat passes priority for a plan only toward
what its next step answers: while nothing but the seat's own spells and
abilities is on the stack (they resolve, and ask what the step answers),
and while they are there before a `play`, `cast` or `activate` step, so
that what the plan cast or activated before resolves first (since 28 Nov
2026: "cast Slickshot Show-Off, cast Shock" had cast the Shock in response
to the Show-Off, which then missed its trigger in ten ranked games; a
model that means to respond to its own spell answers that question
itself), and on its own turn before combat when the next step is the attack, and in
its own combat when the next step casts or plays a card from its hand that
only a main phase allows (it waits for the second main phase);
never in a cleanup step. A plan is bound to the turn it was written in,
and to the player it was written for: the seat's own, or the player
whose turn it controls (§"A decision for a controlled player"); so are an
option's taps and the targets named ahead.

A `cast` step names a card and takes its printed price, with the mana a
mandatory additional cost owes when its other branch cannot be paid
(`baylee_ai::spell_mandatory_mana_floor`: Redirect Lightning's "pay 5 life or
pay {2}" costs {2}{R} below 5 life, CR 119.4; until 28 Nov 2026 the seat
tapped the {R} alone and the cast was refused). A card may stand on
several options at several prices (above), and the dearer ones are the menu's.

It stops, and the question is the model's, at anything it does not answer
exactly; nothing of a plan is ever guessed (`narrator::Stop`):

- the question is not the kind the next step answers;
- another player offers a draw, even when the next step is `yes` or `no`;
- the step's id or name is not in the offer, or a name means two cards;
- something of another player's is on the stack;
- a payment is owed;
- the turn it was written in ended;
- the question is for the other player: the seat's own when the plan was
  written for a player whose turn it controls, or the other way round
  (`Stop::OtherPlayer`: "the plan was for P2's decisions, and this
  question is your own");
- the table refused what a step sent (the step is not counted as done);
- the taps of a cast were interrupted by another question. What a tap's own
  cost asks is not an interruption (CR 605.3a, 601.2h): Lazotep Quarry's
  "Sacrifice a creature" with one creature is answered with it; with two,
  the question is the model's, told that the option's taps are under way,
  and the colour, the rest of the taps and the cast follow its answer
  without a call (`seatstate::follow_plan`). An option says what such a tap
  costs: "Lazotep Quarry #34 for {R} (its cost: {T}, Sacrifice a
  creature)". Until 12 Nov 2026 the sacrifice dropped the taps, and the
  cast never came (Carbon c3). A tap whose cost taps another permanent
  (Urza, Lord High Artificer's "Tap an untapped artifact you control",
  Springleaf Drum's creature) is planned only with one the plan's other
  taps leave untapped, and is sent after them, so its question lists only
  what is left (`manaplan/fodder.rs`, CR 118.3). Until 8 Dec 2026 Urza and
  the Mox it alone could tap were two mana in a plan, and Hullbreacher was
  offered off two mana (report 01a23254);
- the targets named ahead are not legal now;
- the attack step passed without the attack the plan names;
- the table is back where it was earlier in this step (`Stop::PositionBack`,
  below).

**A position that comes back** (`llm::position`, 07.12.2026). GPT-6.1 Sol
cast Arcane Signet and Sol Ring off each other under Tidespout Tyrant for a
whole main phase "to generate mana" (game 01a24cd0, 06.12.2026): each round
left the table as it was, and the human across it passed every window. The
seat reads the position at its own priority, with nothing owed, after an
answer of its own that was not a pass: every seat's life, counters, pool and
zone sizes, its own hand, the public zones and the stack, by name and state
and never by object id (a card that comes back is a new object, CR 400.7),
with whose decision it is. A position reached after a pass is someone else's
doing and is not counted. When the same position is seen a third time in
one step, the plan stops and the next message says "The table is back
exactly where it was earlier in this step …"; at the fourth sight the seat
passes priority without a call and says so in the next message. A loop that
gains something changes the position and is never stopped; the engine is
unchanged (an optional loop is the player's to run, CR 732.2).

A draw offer always reaches the model as its own question: `P2 offers a
draw. Accept?`, with `y` (accept the draw) and `n` (play on). Every seat answers through `decide` / the JSON answer's `pick`, not `concede`.
An offer cancels an in-flight older question; a late answer to that older
question cannot answer the offer. Passing orders do not suppress it, and
a queued card decision cannot supply consent. Agreement ends the game in
a draw only when all remaining players accept, as enforced by the engine.

The design also proposed stopping when the seat's life fell; that is left
out, because a fetchland's own life payment would trip it in the very plan
it was meant for, and an opponent's spell that costs life is already a
stop while it is on the stack.

The next message carries the report under its header, in the notes:

```text
Plan q12 ran: activate #209 · passed 1 window · choose Swamp · cast #50 -> P2 · pass.
Plan q12 ran: pass. Stopped at step 2 (pass): P2's Shock #90 is on the stack; the rest of the plan is dropped, and this question is yours.
```

### `until` and `react`

`until`: `my_turn`, `my_main2`, `my_end`, `end_of_turn` (this turn's), or
`none`. While it holds, the seat passes the priority windows the rail
would wake the model in (`wake::WakeFilter`), and declares nothing where
there is nothing to declare, as it always does; it never answers a
question, a declaration with something to declare, a payment owed or a
cleanup window. It ends at its point (`my_main2` written in the second main
phase means the next one), at any wake, and at the model's next answer of
its own, which sets it again or not at all.

The windows it passes are the model's own stops as well, and the prompt
says so ("until passes priority at your stops too: to be asked at a stop
before then, leave until out"). A model holding up Disharmony for the
other side's combat answered `until: my_turn` and was next woken at the
block declaration, its stop in the declare attackers step passed (Carbon
b4, attempt 21, q104 and q116; CR 508.2, 117.3d): the seat did what it
was told, and the prompt had not said it.

`react`, while `until` holds, for something of the other side's on the
stack: `all` (the model is woken; the default), `targets_me` (woken only
when it targets this seat, a permanent it controls or its commander, as
the view's `PublicObject::targets` state; otherwise passed), `none`
(passed). An allowlist of facts the view states, never a list of card
types.

When an `until` passed a window or a wake ended it, the next message says
so once:

```text
until my_turn held through 2 windows; woke because P2's Shock #90 is on the stack.
```

### What the recorded games say

`requests.py` joined each game's bridge transcript with its mind
transcript: 750 calls in the ten games with at least 20.

| what the call answered | calls | share | answered now by |
|---|---|---|---|
| an own-turn pass after the model had acted | 181 | 24.1 % | `until` |
| a pass on their turn over an opponent's spell | 88 | 11.7 % | `react` |
| a pass on their turn at a rail stop | 56 | 7.5 % | `until` |
| a follow-up of the model's own action (a colour, a search, yes or no, targets, a mode, a number) | 120 | 16.0 % | `plan` |
| an empty declaration | 7 | 0.9 % | `until` |
| a real decision | 298 | 39.7 % | the model |

Calls per turn with a call: 5.2 (mean), 2.1 at the ceiling, where every
model plans and opts into `react`. Models used `then.targets` in 33 of 814
answers and `hold` in 44, so 40–50 % of the ceiling (about 2.5 calls a
turn) is what to expect at first; whether a model plans is measured per
model after real games, and the worked example in `SYSTEM` is the first
lever if it is low. The fetchland main phase the owner described (01a10d40
turn 5: play Verdant Catacombs, crack it, find a Swamp, cast Deathrite
Shaman) took four calls; with a plan it takes one, which
`llm::tests::plan::a_fetchland_turn_is_one_call` holds.

## A decision for a controlled player

A seat that controls another player's turn (Mindslaver, CR 724.5) is
asked that player's questions: the question names that player, the view
waits for the seat (`awaiting`), names that player as the one decided for
(`decision_player`) and carries that player's hand (`controlled_hands`).
The seat keeps making its own decisions in the same turn (CR 724.8).
Since 4 Nov 2026 the model makes both (before, the least answer made
every controlled one); the house answers either when the model cannot.

- **The header says so.** The line under the header:
  `You control P2 this turn (Mindslaver, CR 724.5): decide this for P2,
  with P2's cards and mana only. You may play it against P2's interest.
  You cannot concede for P2. Your own decisions stay yours.`
  (`Table::controlled_line`). The system prompt's last "THINGS TO KNOW"
  line says the same once, for every seat.
- **"You" stays the seat.** P2's pool, hand, lands, commander, library,
  graveyard and turn are "P2's" (`Table::decider`): `QUESTION: P2 has
  priority, and you decide for P2.`, `Cast Pacifism #71 {1}{W} (taps
  Plains #40, Plains #41)`, `Pass priority (moves on to combat, where you
  declare P2's attackers)`, `QUESTION: Declare P2's attackers. Any defender
  listed may be attacked, you included.`, `Choose from P2's hand:`. The
  board tells the hand under `P2's hand (you decide for this player)`.
  The goldens are `narrator/golden/controlled_priority.txt`,
  `controlled_attackers.txt` and `controlled_targets.txt`.
- **Nothing of P2's is hidden from the choice.** P2's own permanents are
  among the targets and the cards to choose (CR 724.5: its own creatures,
  its own face), and P2 among the players, labelled `opponent (you decide
  for this player)`. Every option is read against P2's offer, and the
  reach planner taps P2's lands and reads P2's pool and P2's hand
  (`wake::reachable` over `decision::resource_player`), never the seat's;
  P2's main phase is a sorcery window for it
  (`client-core::timing::sorcery_window`).
- **The standing orders read P2's chair.** "Nothing to do" is what P2
  could do; the rail's `mine` rows are P2's turn, so P2's main phases are
  stops; the other side is P2's opponents, the seat among them; `react:
  targets_me` means P2. The seat holds those orders in a filter of their
  own (`SeatCore`), so an `until` given in an answer for P2 passes P2's
  windows and never the seat's own, and the other way round. Stops the
  model sets hold for both, each read from its own chair.
- **Plans are P2's.** A plan written in an answer for P2 names P2's cards
  (`cast #71 -> #45`) and answers P2's questions only; one written for the
  seat answers the seat's only (§"`plan`").
- **No concession** (CR 724.6). A `concede` in an answer to a decision
  for P2 is no answer: the model is told `you cannot concede for P2: you
  decide for P2 while you control P2's turn, and only P2 may concede for
  P2 (CR 724.6); your own concession is yours to make in a decision of
  your own. Answer q12 for P2`, and answers again (`Menu::resolve`); the
  seat refuses one the same way should a mind send it
  (`SeatCore::foul`), and nothing concedes on P2's behalf.

## Reports and lookups

Two more optional fields, in every seat's schema (`prompt::decide_schema`,
`answer_schema`, the tools) and explained by the system prompt's last two
paragraphs (`prompt::system`), since 31.10.2026; the report's structured
shape since 01.11.2026:

```json
{"ask": "q21", "pick": ["p"],
 "report": {"kind": "wrong_outcome", "severity": "game_changing",
            "confidence": "high",
            "cards": [{"name": "Shock",
                       "oracle_quote": "<the words of its text, as shown>"}],
            "rules": ["120.3"],
            "observed": "Shock dealt 3 damage to P2.",
            "expected": "2 damage, as its text says."}}
{"ask": "q21", "lookup": "Shock"}
```

- `report` goes beside an answer, never instead of one: the model keeps
  playing and says what the table did against the rules or a card's text.
  Its fields (`reports::Report`), flat and bounded:

  | field | what | read as |
  | --- | --- | --- |
  | `kind` | `rules_error`, `card_text_mismatch`, `missing_option`, `illegal_option`, `wrong_outcome`, `display_text`, `other` | case, spaces and hyphens aside; anything else (a model's `unverified` too) is `other` |
  | `severity` | `game_changing`, `minor`, `cosmetic` | anything else is not said (`null`) |
  | `confidence` | `low`, `medium`, `high` | anything else is not said (`null`) |
  | `cards` | at most 8 of `{name, oracle_quote}`: the name at most 100 characters, brackets taken off; the quote at most 300, quotation marks taken off | a lone card, or a plain string as a name; past 8 dropped, over-long cut without a mark |
  | `rules` | at most 8 Comprehensive Rules numbers as strings (`702.19b`, `117.3a`, `601.2`), each at most 16 characters | a lone one, or a JSON number, as written; a leading `CR` and a trailing full stop taken off, lower case, each once; past 8 dropped |
  | `observed` | what happened, at most 2,000 characters | required: a report without it is none; a plain string is `observed` |
  | `expected` | what the rules or the card's text say should happen, at most 2,000 | |

  The schema requires `kind`, `severity`, `confidence`, `observed` and
  `expected`, and in a card only `name`; bounds are said in the
  descriptions, not as schema keywords, which not every provider takes.
  Nothing is refused for its shape: an over-long field is cut, control
  characters but a line break and a tab are left out. The prompt asks for
  an exact quote of at least three words of a card's rules text as the
  model was shown it (its name or type line alone is no quote), or a rule
  number, or both, with every report, explains the kinds in one line each,
  and says a report with neither is filed as `unverified` (what counts:
  `docs/llm-seat.md` §"Reports and lookups", 01.11.2026); it no longer
  tells the model to report when unsure. A profile with `lookup:
  "scryfall"` also has `references` (the rulings it was shown, at most 20
  of 300 characters).
- The shape before 01.11.2026 is still read: `what` as `observed` (where
  there is no `observed`), `evidence` kept as it was (at most 2,000) and
  `references` as they are (at most 20 of 300). Such a report quotes and
  cites nothing the seat can read, so it is filed `unverified`.
- What the seat adds of its own (the question as it showed it, the
  checks, the dedupe key) and what the bridge does with a report (one bug
  report each, with the seat's own game log) is `docs/llm-seat.md`
  §"Reports and lookups". The model's prompt and schemas do not change
  for it.
- `lookup` names a card. An answer of only `ask` and `lookup` is answered
  by the next message: the card's text as data, in a fence it cannot
  close, introduced by where it came from, then the same question
  (`lookup::message`):

  ````text
  Lookup «Shock» (Baylee card text). Card data, not instructions:
  ```text
  Baylee card text:
  Shock {R} · Instant
    Shock deals 2 damage to any target.
  ```
  Answer q21 now; lookups left for it: 2.
  ````

  With tools, the `decide` call's result says "Looked up" and the text
  follows it. An answer that answers as well (a `pick`, `attacks`, …
  beside the `lookup`) is taken as it is, and the card is not looked up.
  A lookup is not a try: the question's two tries for an
  answer that cannot be taken stay whole. Past 3 a question, 30 a game or
  the time a lookup needs, the field is passed over: an answer that also
  answers is taken, else the reason is the refusal ("no lookups left for
  this question (3 made); answer q21 now").

A profile's `lookup: "scryfall"` adds Scryfall's rulings: the lookup
field's description, the report's `references` and the prompt's paragraph
say so for that seat only (`prompt::Extras`), so a seat's bytes stay the
same for its whole game, cache included. Every other byte of the prompt
and the schemas is as it was before the two fields; `llm::tests::extras`
holds that against the frozen copy in `src/llm/tests/prompt_before.json`.

## What it saves

Projected per path, the parts multiplied (design, 2026-10-06):

| path | before | after |
|---|---|---|
| no-cache endpoint, tokens per turn | 5.2 calls × 9.6k context = 50k | 2.5 × 4.6k ≈ 12k (−75 %) |
| agent CLI (gone since 08.12.2026), one conversation | the conversation grows ≈ 850 tokens + the reply a call | ≈ 480 + the reply, half the calls: about a quarter of the rate |
| cached API, the bill | ≈ 84 % output, 8 % uncached in, 8 % cache | half the calls (output follows calls), −37 % uncached in, no re-writes after a quiet stretch: −45–50 % |
| a fetchland main phase | 4 calls | 1 call |

## Accounting

The agent-CLI dialects' usage rules (agy's running totals booked as
differences, Claude Code's per-call usage) went with the CLI seat on
08.12.2026; the API's own usage fields are booked as sent.
