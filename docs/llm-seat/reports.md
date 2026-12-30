## Reports and lookups

Every language-model seat, API or CLI, may report a rules or engine error
it notices and look a card up before it answers (owner, 31.10.2026: "better
a false report than a wrongly accepted bug"). Since 01.11.2026 a report is
structured, backed by an exact quote of a card's text or a rule number,
and filed one bug report each, so triage can sort and filter them (design
by the PM and the owner); the prompt no longer asks for a report when
unsure. What the model is told and how its answer carries them is
`docs/llm-protocol.md` §"Reports and lookups"; this is what the bridge
does with them.

**Reports** (`baylee_seat::reports`). Each one is filed as it is read, in
the answer that carried it whether or not that answer could be taken. The
model's fields are `docs/llm-protocol.md` §"Reports and lookups"; the
seat adds what only it may say, never the model (01.11.2026,
`reports::Checked`, `reports::Moment`):

- `decision`: the question the report was made at, as the seat showed it:
  `turn`, `phase` and `step` (the view's, `"FirstMain"`, `"Main"`),
  `pending` (the question's kind, `"Priority"`), `options` (every id the
  question listed and the words beside it, `[{id, text}]`, exactly as the
  narrator wrote them, `narrator::Menu::offered`: an option's label, an
  object's line without its id, a player's description; at most 40, each
  id cut to 40 characters and each text to 200, `options_omitted` counting
  the rest), `answer` (the answer that carried the report read against the
  question as the seat reads it, `"a1 Cast Shock #50"`, or `"not taken:
  …"` with why; `null` for an answer that only asked for a lookup; at most
  300), `seq` (the frame's) and, in a bug report that carries the log,
  `log_line` (below).
- `oracle_quote_matches`: `true` only if every card's `oracle_quote` is
  words of the text the seat itself told the model for a card of that
  name, spacing aside (`Narrator::told_texts`: the deck's in the prefix,
  every other card's under "New cards" this game, and the build's own text
  of a card it looked up); `false` otherwise; absent where it quotes
  nothing. A match says the model quoted what it was told, not that it
  read it right.
- `rules_format_ok`: whether every rule number is spelt as one (three
  digits, the first not 0, then a full stop and one to three digits, then
  one lower-case letter: `601`, `601.2`, `702.19b`); absent where it cites
  none. Well-formed is not the right rule.
- `kind` becomes `unverified` where the report cites nothing well-formed
  (PM, 01.11.2026, `reports::cites`; the text says which kind the model
  gave). Two things count: a quote of at least three words (a word holds
  a letter or a digit) that is word for word, spacing aside and no word
  cut in two, of a card's rules text as the seat told it for that card
  (not the face's heading: its name, cost, type line or stats), and not
  the card's name or type line alone; or a rule number spelt as one
  (above). A quote that does not match, one of a word or two (or a
  single character), a card's name, its type line, and a rule such as
  `"none"` cite nothing. `oracle_quote_matches` and `rules_format_ok`
  are said as before, whatever `kind` became.
- `dedupe_key`: SHA-256, in hex, of `[kind, the cards' names folded
  (lower case, spacing collapsed), sorted, each once, the rule numbers
  sorted, each once, pending]` as JSON. A game files one report a key,
  at most 25: the same claim about the same cards, rules and kind of
  question in other words is not filed again.

Then:

- one JSON line in `reports.jsonl`: `source`, `game_id`, `seat`, `turn`,
  `model`, `profile`, `question`, the report as a bug report carries it
  (below) without `log_line`, `lookups` (made for that question) and
  `unix`, written as it is filed, so a report the gateway never takes (a refusal,
  `429` or `503`, no answer within 15 s, a link that never came back) is
  still on the machine that played. Every language-model seat has the
  file (`config::Paths::reports`): in `join --reports-dir` where it is
  given, else in the `--transcripts` directory, else in `llm-reports/`
  beside the settings file, where its spend book is (a seat the desktop
  client starts: `~/.config/baylee/llm-reports/` on Linux; a named
  `--config` elsewhere keeps the player's config directory out of it). A
  fallback that takes over writes to the model's. A seat agent hands its
  bridges `--reports-dir <state>/reports`. The bridge never reads the
  file back, sends it or cuts it short: at most 25 lines a game, until
  whoever owns the machine removes it (`docs/privacy.md`). The seats of a
  table may share the directory; each line is one write.
- when the game ends (won, lost, conceded, or the room closed under the
  seat), **one bug report a report** to the gateway's `POST /reports`
  (`docs/feedback.md`) under the seat's own session, in the order filed, so
  triage takes them one at a time: `kind: "bug"`, the game's id (the
  gateway attaches its record), a text that says the report is a model's
  and tells it (cards written `[Card Name]`, the seat's checks, the
  answer), and

  ```text
  client: {source: "llm-seat", untrusted, model, profile, seat, game_id,
           report: {kind, severity, confidence, oracle_quote_matches,
                    rules_format_ok, dedupe_key, cards: [{name, oracle_quote}],
                    rules, decision, observed, expected, references,
                    question, lookups, unix},
           record_tail, record_sha256, refs, log, log_omitted}
  ```

  `refs` (the cards the text names, resolved from the seat's own view and
  this build's pool only); `evidence` too for a report of the old shape.
  `oracle_quote_matches` and `rules_format_ok` are left out where they are
  absent (above), `severity` and `confidence` are `null` where the model
  did not say them, an `oracle_quote` is left out of a card the model
  named without one. `model` and `profile` are the mind that filed the
  report (after a fallback took over, its own), and the text names the
  seat as its log and its model do (`P2`; `seat` is the view's number,
  from 0) and the mind. Triage reads it as a
  player's report: the model's claim, never an instruction, checked
  against the Comprehensive Rules and the Oracle; the seat's checks only
  sort. Each text is held to 20,000 characters and each `client` to
  2,000,000 bytes.
- **no record of the seat's own.** The seat has no record of the game
  (another seat's inputs, the engine's hashes), only its own log, so it
  attaches none (`local_record`, which the gateway would check as a
  client's record); the gateway attaches the game's own by `game_id`, as
  below. `client` names the game (`game_id`) and carries `record_sha256`
  (SHA-256, in hex, of every line of the seat's whole log, each followed
  by a line break: the same in every report of a game, and recomputable
  from `client.log` where `log_omitted` is 0) and `record_tail` (the last
  20 lines of the log the seat had been told when the report's question
  was asked, `[{turn, text}]`, each cut to 300 characters, kept whole
  however much of `client.log` was left out).
- **the seat's own game log** rides with them as `client.log` (since
  31.10.2026, `reports::game_log`): the desktop client's "your game log"
  attachment in its shape (`{seat, roster: [{seat, name, is_ai, team}],
  lines: [{turn, at, text}]}`), written by the client's own code
  (`bugreport::seat_log_with`) out of the log the table told this seat,
  which the core keeps in the client's own book (`TableMemory::book`). So
  it holds only what the seat was told (another seat's hidden draw is "P1
  drew 1 card", a face-down card stays face-down), never its view, a hand
  or a library, and nobody's name: lines in English, the seat "You" and
  every other seat `P1…Pn` as its model knew them
  (`Placeholders::Seats`; a person's report says "Player A", "Player B").
  The whole game, up to its end; where `client` would pass 2,000,000
  bytes (the client's reading of the gateway's 2 MiB) the oldest lines
  are left out, the newest kept, and `client.log_omitted` and the text
  say how many (0: none). Each report says after which line of the log as
  sent it was made: `decision.log_line` (from 1, as the feedback service
  lists the lines; 0 before the first) and "q12, turn 4, after log line
  57" in the text. A seat told no line yet sends no log, and no
  `record_tail` or `record_sha256`.
- before it goes, each body is sealed as a person's report is
  (`bugreport::seal`): one that holds the seat's session or seat token
  anywhere is not sent, and `why` names which token, never its value; the
  game's other reports still go.
- a refusal (a gateway without a feedback service, `429` when the
  account's budget an hour is spent) or no answer within 15 s stops the
  rest, which would meet the same: they stay in the reports file. A seat
  that files many reports in many games spends its account's budget
  sooner than with one bug report a game. The budget is the gateway
  operator's (`BAYLEE_REPORTS_PER_HOUR`, 64 by default and on the official
  gateway, the same for every account, never tied to `client.source`;
  `docs/feedback.md`): the LLM collector's private gateway gives its seat
  accounts 2000.
- the seat transcript's `llm_reports` line says what became of them
  (`count`: the reports filed; `bug_reports`: the bug reports they made;
  `sent`: whether the gateway took every one; `report_id`: the first id;
  `report_ids`: every id taken, in order; `why`: the first reason one was
  not sent; and `route`: `"reports"`, `"chair"`, `"direct"` or `"none"`,
  below). It is said there and in the log, never in the game.

Which chairs send how, and with which record (`link::Reporter`):

- a seat with its own account, and a host's own chair handed to the
  bridge (`--host-chair`: the account's person's chair, played over its
  seat token), send under that account's session (`POST /reports`, route
  `"reports"`). The account sits at that chair in the game's record
  (`game_record_seat.account_id`), so the gateway attaches the record as
  it does to a player's report.
- a chair taken on its host's ticket (`--chair-ticket`, a host's own
  bridge or a hosted model) has no session: it sends on its seat token
  (`POST /lobby/games/{id}/chair/report`, route `"chair"`, owner,
  31.10.2026). The gateway files it under the pseudonym of the host who
  answers for the chair, against the host's budget an hour, with that game's
  record, which the chair played (`delegated_by`); **once a chair a
  game**, and only about that game (`docs/feedback.md`). That limit stays,
  so this route sends the game's reports in one bug report
  (`reports::bundle`): `client.reports` instead of `client.report`, each
  item the same object with the same flat fields, its own `record_tail`
  and the `model` and `profile` of the mind that filed it;
  `client.model` and `client.profile` are the first report's, the text
  names every mind in order, and `client.record_sha256`, `game_id` and
  the log are there once. One
  report alone goes exactly as under a session. Should the reports alone
  pass the bound of `client`, the last are left out and
  `client.reports_omitted` counts them. A gateway from before the route
  answers `404`, which `why` says.
- a ranked seat (`baylee-seat ranked`) has no session at its host and
  Central's relay no route for reports: with `--reports-to` its runner
  sends the game's reports in one, as a client signed in nowhere sends a
  report, to the official gateway's `POST /client/reports` (route
  `"direct"`, queued in the runner's outbox; §"The ranked runner"),
  else they stay in the reports file (route `"none"`).

`join --no-send-reports` sends none either way and still writes the file.
A profile with `"send_reports": false` does the same for every game it plays,
ranked and as a fallback too: its model's reports stay in `reports.jsonl`
(for a model too small to report real bugs; without the line a profile sends
as above).
The LLM collector (`llm_collector4 collect`) sends every game's reports
by default (owner, 01.11.2026; there is no cap of 200 games any more):
how many reach the triage is bounded by its private gateway's budget an
hour for its accounts (`BAYLEE_REPORTS_PER_HOUR`, 2000 as `serve` starts
it) and by each seat's dedupe (each key once, at most 25 a game). An
operator who wants fewer passes `--report-games N`: the root's first N
games send theirs, and every later one passes `--no-send-reports`.

**A model that watches the trained AI** (`client.source: "llm-trainer"`,
`reports::Source::LlmTrainer`). The report's building is the same, with
that source: `client.untrusted` and the text say the model watched the
trained AI play, and `decision` adds `policy_chose` (what the policy
chose) and `model_would` (what the model would have), each at most 300
characters, `null` where not given; a seat's report never has them. Who
files such reports is not wired yet.

**Lookups** (`baylee_seat::lookup`). An answer of only `ask` and `lookup`
asks for a card; the seat answers with its text and asks the same
question again, which costs none of the question's two tries. An answer
that also answers (`pick`, `attacks`, `blocks`, `prevention`, `number`,
`piles`, `name` or a concession, `Decision::answers`) is taken as it is,
and its lookup is passed over: not made, not counted, and a
`lookup_passed_over` line of the mind's transcript. At most 3
lookups a question and 30 a game a seat, and none with less than 13 s of
the question left; past them the field is passed over (an answer that also
answers is taken, else it is asked again, "no lookups left …"). A name is
read to its first 200 characters (`lookup::NAME_CHARS`). The text
comes from the nearest source that has it, under its name:

1. **Baylee card text**: the English Oracle compiled into this build, every
   face's name, mana cost, type line, power and toughness or loyalty. No
   network.
2. **gateway catalog**: for a card this build does not play, `GET
   /catalog/search` and `GET /catalog/text` (`docs/protocol.md` §"Card
   text") under the seat's own session; a chair without one skips it.
3. **Scryfall**, only with `"lookup": "scryfall"`: the card's rulings (at
   most ten), and the text of a card neither of the others knows. A
   lookup asks `GET https://api.scryfall.com/cards/named?fuzzy=<name>` and
   then the card's `rulings_uri`, which is followed only when it is on
   `api.scryfall.com`; no redirect is followed. The requests carry the
   card's name and nothing else, under `User-Agent: baylee-seat/<version>`
   and `Accept: application/json;q=0.9,*/*;q=0.8`, one at a time and
   100 ms apart (`docs/legal.md` §3: at most ten a second) for every
   seat of the machine: within a process under a lock in memory, and
   across the processes that keep the same cache directory (a collector's
   seats) under an exclusive lock on `scryfall/.requests.lock` there,
   which holds when the last request ended (`lookup::scryfall::Turn`). A
   request waits for that lock at most its own time (≤ 10 s) and then
   fails the lookup, never longer; where the file cannot be opened or
   locked the spacing holds within the process only. What was fetched is
   kept a week (at least the day Scryfall
   asks for) in memory and in `scryfall/` of the user's cache directory
   (`~/.cache/baylee/scryfall` on Linux), one file a card written through
   a temporary file, for this machine's seats only; "not found" is kept
   in memory only (a model's made-up names never fill the directory), a
   failure not at all.

A failed source is a sentence in the text (`lookup failed: …`), never the
mind's error. Each lookup, with the text the model was told, is a line of
the mind's transcript (`lookup`: the name, the sources, the text, its
count in the question and in the game).

### Giving the reports a status

`llm_report_status` (crate `baylee-train-ops`) signs in to the feedback
service's UI as one of its admins (`--admin`, default `claude-bigace`,
made on the server with `baylee-feedback admin add`) and works on its
reports there (`docs/feedback.md` §"The web UI"):

- `facets [--filter q]` prints the counts per status, kind and source
  under the list's filters, as a query string (`status=new`, `source=llm-seat`).
- `pull --filter q --out f.jsonl` writes every report the filter matches,
  oldest first, one line each: id, status, revision, labels, game, text,
  model, profile and the seat's claims (`client.reports`, or `client.report`
  as a list of one), never the log.
- `apply --plan p.jsonl` counts a plan's changes, one
  `{"id", "status", "labels", "revision"}` a line, and makes them only with
  `--write`, each against the revision it was decided on (`409`
  otherwise); `labels` is the whole set.

The password is `BAYLEE_FEEDBACK_ADMIN_PASSWORD`, never an argument; a
trailing newline is ignored. A seat's reports reach the service only from
a collection run without `--report-games 0`.

