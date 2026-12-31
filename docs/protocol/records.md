# Keeping and recovering a game

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** record, recovery and mana stream formats.
**For** engine hosts, replay authors and training readers.

**In short.** Keep the input stream in order. The record can restore a
game. A [replay tape](replays.md) carries only a permitted perspective.

## The game record

Every game an engine plays is written down whole: the preset it was built
from, then every action the engine applied, in order, each with who produced
it (`seat`, `clock`, `house`, `stand_in`) and the engine's `snapshot_hash`
after it, the changes of who answers a chair and what each seat's client
declared answers it (`seats.md` §"Who answers a seat, as it says") as
annotations that replay passes over, and the end.
Enough to play the game again on a fresh engine of the same build and reach
the same hash at every step (`baylee_gamehost::record::replay`). A policy's
answer is not a line of its own: it is given inside `apply`, from settings
that are themselves recorded inputs. JSON Lines, so a record cut off with its
engine is readable up to the cut; the header names the build
(`baylee_build::short`).

Three more annotations are written so that a game can be picked up again
from its record after its server restarted
(`docs/history/2026-12-30-proposals/games-survive-restarts.md`,
`Session::resume_recorded`): a player's connection lost and back while the
chair stays theirs
(`{"kind":"connection","change":{"lost":{"wait_secs":180}}}` or `"back"`),
what a seat said about its hand (`{"kind":"setting","setting":…}`),
and on every input, chair, connection and setting line `sealed`, how many
lines of the game's log had been sent when it was written: only unsent lines
fold into a repeat, so a resumed log folds where the live one did. Replay
passes over all of them; a record from before them reads as it did.

Check every engine hash when reproducing [the recorded rules](rules-revision.md).
A tape can also verify the public result across builds. The header and
every input carry
`seen` (`baylee_gamehost::record::seen`, 16 hex like `hash`): FNV-1a 64 of
the **public** table in a fixed encoding of our own numbers (turn, active
seat, the step in CR 500.1's order; per seat in the game, life, poison,
hand, library and exile counts and the graveyard's cards; the battlefield's
card, controller, tapped and face-down, sorted; the stack's size), cards by
their append-only `CardIndex`. It means the same on every build, so a replay
on a later one is checked against what the table showed (`replays.md`
§"Replays"). The encoding is frozen (a golden test pins it): a change is a new
field name, never an edit. The end line carries `turn`, the turn the game ended
on, and `acts`: which seat's turn was the first (`began`), and as
`[CardIndex, times]` pairs how often each card was `cast` or played as a land
and how often an ability of it was `used`, counted from the game's log for the
administration's sums (`orders.md` §"More of the administration from the
client"). No replay reads them. All are optional and skipped when absent: a
record from before them reads as it did, `RECORD_VERSION` stays 1, and a replay
of it on a later build is unverified.

`record::replay` tells the two apart by the header's `build` against its
own (`record::this_build`): a record of this build is held to every engine
hash, and a record of another build to the engine hash or, where that
moved, to `seen` beside it; `Replayed::checked` says whether `seen` had to
stand in (`Checked::Seen`). A record of another build without `seen` is
held to its hashes. `record::replay_exact` holds any record to every hash,
for the readers that need the whole state rather than the table (training
labels with behaviour probabilities, the research episodes), and
`Session::resume_recorded` checks as `replay` does.

The engine sends it to the gateway as `GameRecordChunk{game_id, seq, data,
last}` on the engine link, a piece once 32 KiB of it have gathered
(`RECORD_CHUNK_BYTES`) and the rest, `last`, just before `GameEnded`. Each
`data` is one gzip member, so the pieces stored in `seq` order are one gzip
stream of the record. See [measurements for a two-seat game](../history/2026-11-26-record-size.md).

Three events can send a piece before it reaches 32 KiB. A report or a
restored game needs the moves since the last full piece.

- **A report asks.** `POST /reports` naming a game that goes on, from a
  player who sits at it, sends the game's engine `FlushRecord{game_id,
  nonce}`. The engine sends what has gathered as a piece that is not `last`
  and then `RecordFlushed{game_id, nonce, pieces}` (`pieces`: how many it has
  sent, the next `seq`), on the same socket and so after the piece. It
  answers every ask: with nothing waiting, before the game is built and
  after it ended the answer is `RecordFlushed` alone, never an empty piece.
  The gateway hands the answer to the game's record writer behind the pieces
  before it, and the report waits until those are *stored*, not merely
  received, at most `FLUSH_WAIT` (3 s, `crates/baylee-gateway/src/report/mod.rs`).
  Then it reads the record as the store has it, which reaches the moment the
  report was filed: played again it ends on the hash the engine had when the
  report arrived. An engine that does not answer in time (busy, stuck, gone,
  or from before the ask) costs the report the wait and never the report:
  it goes with the record as stored until then. A flush moves nothing in the
  game: no pump, no clock, no frame to a seat.
- **Time passes.** Record that has waited `RECORD_FLUSH_MS` (2 s of wall
  time, `crates/baylee-engine-runner/src/lib.rs`) goes
  without being asked, counted from when those bytes began to wait rather
  than from the last piece, so a quiet game sends no piece per action. It
  keeps a game lost with its engine, or reported on after it ended that way,
  at most two seconds short, and a game resumed after a crash
  (`docs/history/2026-12-30-proposals/games-survive-restarts.md`) as far
  back. Not while the curtain is down: loading seats have the database to
  themselves, and the first move after it rises finds the header overdue.
- **The gateway stops.** A gateway told to stop (`SIGTERM`, Ctrl-C) asks
  every running game's engine for its record with `hold` and waits, five
  seconds at most (`record::FLUSH_ON_STOP`), until each answer is stored,
  then exits cleanly. An engine that answered a `hold` moves nothing more
  (no answer, no clock, no house move) until its link closes, so the stored
  record is the game as the players last saw it. A Tower engine and a
  ranked duel's protected engines are not asked. A write the database fails
  meanwhile is tried again for up to 15 minutes before a game's record is
  given up (`record.rs`, `RETRY_FOR`).

## Recovering a running game

**A running game outlives a restart of its gateway** (stopped, or killed),
on the same engine build
(`docs/history/2026-12-30-proposals/games-survive-restarts.md` §"Step 3b:
the gateway keeps its running games"). From its record's first stored piece
until it ends, the gateway keeps each running casual game, and each ranked
duel it plays alone, in `running_game`: the room and who may open each chair
(seat token hashes, the session key each chair is bound to), at most five
seconds behind the lobby (`crates/baylee-gateway/src/keep/`). A reissued
seat token (`POST /lobby/games/{id}/seat`) is kept before it is handed out,
and the route answers `503` when it could not be; the write is tried again
at every sweep, and until it goes through a restart restores the token
before the reissue. A stop writes every game once more after the holds and
then nothing. Tower runs, challenges, and a game whose record stopped being
stored are not kept.

A ranked duel's row names its match and assignment at Central and no account.
It is kept once its engine says a link of `RESUMING_RANKED_LINK`: an older
engine ends such a game instead of resuming it. The restarted gateway claims
the match again, both players come back through Central as after a lost
connection, and the question they are asked has its whole time again. A duel
mirrored on two gateways has no row: Central's journal is its record
(`ranked.md` §"Engine control for a protected ranked assignment").

At start, before it serves, the gateway reads every kept game back, running
and waiting for an engine; the preset and the engine artifact are its
record's header. A kept chair of an account that is gone is emptied. A row
that does not read, a record without a header and an artifact the gateway
does not know each end that one game. When an agent offering the game's
exact artifact says hello, the engine is ordered, also while an admission
hold stands, and its `GameSetup` carries the stored record whole
(`resume_record`) and how many pieces it is (`resume_pieces`): the engine
plays it again on its own build only (another build ends the game with
`the stored record does not resume on this engine`), checks every hash,
opens the table without a curtain with every seat away, and goes on at
piece `resume_pieces`. An engine that has not attached five minutes after
the start ends its game (`keep::RESTORE_WAIT_SECS`). The attached engine's
link takes messages up to 72 MiB, room for the largest record the gateway
stores. A seat comes back as after a lost connection, with its token and a
session the restarted gateway knows: a local session is in the database, a
Central session comes back with the client's next sign-in.

Where a piece breaks changes nothing else: the pieces are gzip members of
their own, and the record they make is the same bytes with or without
flushes (`flushes_at_any_moment_change_nothing_but_where_the_pieces_break`).
The gateway [compacts a finished game](../history/2026-11-26-record-size.md).
Once the last piece is stored, it keeps the record as one piece
(`baylee_db::records::compact`, `a_finished_record_is_kept_as_one_piece`);
a record that cannot be compacted stays in its pieces and reads the same.

Training and balancing read records only through the operator's export,
`baylee-gateway records export --out <dir>` (no route): every complete
record, one gzip member each, `000001.jsonl.gz` onward, without its game
id, with every `at` 0 and a `Human` seat's account number 0, refused when a
line is of an unknown kind or the text holds anything that names an account
seated at the game. It still replays on the build that played it.
`docs/privacy.md` §"Game records and reports (#315, #307, #308)" says what it keeps.
The store takes pieces of any size in `seq` order, under the same 64 MiB
bound.

- **It is omniscient, so no seat is ever sent it.** The gateway stores the
  pieces and forwards none; nothing a seat socket or the lobby can ask reads
  them. Two readers a route reaches: `POST /reports`, for a player who sat
  at the game, which passes it to the feedback service, or files it with
  Baylee Central where `BAYLEE_REPORTS_TO=central` (`docs/feedback.md`),
  through `records::for_seated` (and `POST …/chair/report`, for a host's
  seat bridge, the one game its seat token opens, through
  `records::for_delegate`); and a replay job (`replays.md` §"Replays"), which
  hands it only to an engine on the engine link through
  `records::for_projection` after the route found the account's seat. A
  replay is a projection, never the record.
  `POST /client/reports` (the official gateway's, for a client signed in
  nowhere) reads none: the only record it files is one the client wrote of
  a game it hosted itself, checked as a record's shape and marked as the
  client's (`docs/feedback/gateway.md` §"To Baylee Central instead").
  For a person signed in through Central, only the official gateway adds
  `human: {sid, request_id}` to the metadata it posts to Central at
  `POST /v1/reports`. It takes the session ID from the live login and
  generates a fresh UUIDv7 for the submission. Both are 16-byte arrays.
  This applies to every kind, including crashes, without requiring a seat.
  Central checks the login at filing for [Telegram notices](../feedback.md#administrator-notifications).
  A reviewed manual bug with a valid `bughunter_request_id` beside `client`
  carries only `bughunter`, which also qualifies for a notice. Each proof
  travels with a per-submission alias and stays out of the uploads and
  game record. See [account credit and retries](../feedback.md#bughunter-account-credit).
- **It names nobody.** Seats are numbers, and the gateway keeps which account
  sat where beside it (`game_record_seat`), a link that goes with the
  account (`ON DELETE SET NULL`) while the record stays. The seat names a
  table was described with never enter it.
- **It is kept without a limit**, in `game_record`,
  `game_record_chunk` and `game_record_seat` (migration 000009). A record
  whose engine died stays `complete = false`. One game's record is bounded at
  64 MiB in the store; past that the gateway drops the rest and says so.
- **No protocol bump.** Only an engine sends it and only a gateway reads it,
  and both ship in one build; a gateway from before it ignores the message.
  The same holds for `FlushRecord` and `RecordFlushed`: engine link
  only, and a peer from before them decodes either as an envelope with no
  message and passes over it (prost skips a field number it does not know;
  `an_envelope_from_a_newer_peer_is_read_as_nothing_rather_than_refused`).
  An older engine never answers, so a report to it waits `FLUSH_WAIT` and
  carries what was stored, as before.

## Mana payments for training

From 0.3.4 on, a hosted game keeps beside its record a stream of how each
player paid for things, for the Mana-AI: the suggestion the client showed,
the sources as it read them, how each tap was made, the corrections, the
timing. The record stays the ground truth for the state; the stream carries
what never reaches the engine. Contract `mana_payment_v1`
(`baylee_protocol::mana`); the issue is its specification.

**The join.** A record line and a stream line meet on `(game, seat, n)`,
`n` the record line's position after its header. A client cannot count
the record's lines, so the engine tells it: just before the state frame
that shows an action, a seat is sent `SeatInputs` (envelope field 53),
the record lines its inputs became since it was last sent a view, oldest
first, each with who answered (its socket, the clock, the house, a
stand-in). At most 64 wait for a seat that is sent no view
(`MAX_APPLIED`); a spectator is sent none, and a table without a record
(the client's own against the house, a Tower or replicated Ranked engine)
sends none. It is an envelope of its own rather than a field of
`StateDelta`, so no view, no frame and no protocol number moved: a client
or seat from before it passes over it. A client writes a stream only for a
game that tells it lines.

**The stream.** The game client sends `POST /games/{game}/mana` with its
session's bearer: a `Batch` of at most 32 lines of its own seat's stream,
at most 64 KiB, `from` the index of its first line. The gateway keeps it
when the account sat at that seat of that game (`game_record_seat`), the
session accepted the terms in force (as every route asks), the gateway has
a training key (`BAYLEE_TRAINING_KEY`), and the batch keeps to its contract
and bounds (`Batch::check`). It answers `200` with `{"kept": <lines the
stream now holds>}`; a batch from beyond that count is refused (`409`, with
the count) and one sent again keeps nothing twice. A stream holds at most
2,000 lines. Without a training key the route answers `404` and the client
stops sending for that game. The
collection is always on and cannot be switched off: the terms of use and
their AI training policy cover it.

The gateway writes the stream's head itself, never the client: the player
as HMAC-SHA256 of the account id under the training key (the same for
every game of the account, nothing without the key, which never leaves the
gateway), the account's recorded games before this one, the seat's kind,
the client the first batch named, and the terms version it was kept under.

**Mana comparisons.** `POST /games/{game}/mana/compare` takes a
`mana_compare_v1` batch under the same session, seat, terms and training
key checks. The gateway adds the player key and terms version. A batch
holds comparison counts and up to eight base64 samples, each at most
3,072 bytes decoded and starting with `MCS1`. The request limit is 48 KiB.
The gateway accepts up to 40 batches and 200 samples per game and seat
(`409` when full) and up to 30 batches per account per hour (`429`).
These also count towards the payment stream's rate limits. A `404` stops
the client's comparison sender for that gateway session.

**The export.** `baylee-gateway records export` writes, beside a game's
`NNNNNN.jsonl.gz`, each kept seat's stream as `NNNNNN.mana.<seat>.jsonl.gz`:
the head first, its `game` the file stem since the export keeps no game id,
then the lines as kept. Only a record that ends in its `end` line takes its
streams along, and a stream whose client-written text (`build`, `planner`,
`format`, `mode`) holds a seated account's name is left out. `builds.json`
lists every build the exported records were played on with the execution
identity it names, the commit to check out to replay a record on its own
build.
The Mana-AI's comparison batches (`POST /games/{game}/mana/compare`, table
`mana_compare`) go the same way, one file a seat, as
`NNNNNN.manacompare.<seat>.jsonl.gz`: a line a batch (`contract`, `game` the
file stem, `seat`, `client`, `model`, `mode`, `format`, `seats`, `counts`,
`samples`), without the player key and the terms; a seat whose batches hold a
seated account's name in `build`, `planner`, `format`, `mode`, `model` or a
reason key in `counts.outside` is left out.
Times in a stream are milliseconds since the stream began on the client's
monotonic clock, never a wall clock, and stay as they are.
