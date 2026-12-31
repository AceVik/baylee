# Which build can convert a record?

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** A record of changes to questions and hashes through
12 November 2026. **For** maintainers interpreting older datasets.

**In short.** Use the runtime that wrote the data when a conversion meets
one of these boundaries. A public-table match cannot establish that the
offered actions, private choices and training labels are the same.

## Mana offers

Whether a payment window would have anything in it is
`LegalActions::has_mana_source` of the finished offer narrowed as a window
narrows it (`narrow_to_mana`): there `abilities` holds mana abilities
alone. Of any other list it answers a different question, because an
entry in `abilities` is any activation at all. Four offers asked it of
another list until 10 November 2026:

- **A granted action with a mana cost** the pool cannot pay (Nafs Asp's
  and Guardian Angel's "pay {1}") was offered while `compute_legal` was
  still building the offer, when `abilities` held every activation, also
  one no mana paid. A seat with no land untapped was offered the action,
  and `start_granted_action`'s window found nothing to pay with and refused
  it (deal 359 of the v6 priority probe). `settle_granted_offers` now
  decides at the end of `compute_legal`, on the finished offer narrowed and
  without the unpaid grants themselves, so a grant cannot vouch for itself.
- **The free-cast offers** (a linked or immediate free play, a transformed
  back face, a cast an effect commands) asked it of the finished,
  un-narrowed offer, where a Prodigal Sorcerer's tap reads as mana to come.
  They ask `free_cast_makes_mana`, which is `can_make_mana_for_cast`.

Neither the legal list nor this question is in `Engine::snapshot_hash`, so
no hash moves. A granted action that left the offer was one `apply`
refused, so no record replays differently for it; what a seat is offered
moves at exactly those positions, and a policy that reads the list (the
net's candidates) sees one answer fewer there.
`engine/granted_offer_tests.rs` plays the change in lockstep against the
engine as it was (`ASK_MANA_AS_BEFORE`): over a debt deck built to reach
it and the house decks, the hashes and answers are equal throughout, and
the questions differ only by granted actions the engine as it was offered
and then refused. Those games never reach a free cast with mana left to
pay and no land to make it; `granted_tests::a_free_cast_counts_on_mana_
only_a_window_could_make` holds the question there. A free-cast option
that left the offer was one whose payment found no mana, and a record
that chose one would no longer replay at that answer.

## Phasing and untapping

Until 11 November, a permanent phasing back in regained its static
effects only after untapping. A recorded turn where a returning Aura
would prevent untapping can therefore diverge at the untap step.

## The activator boundary

**An activation is in progress from its press until it ends**, and what it
captured for its push is part of it: `activating_abilities` (the source's
ability list, read before a cost can move the source — the Glasspool Mimic
case) and `activating_grant` (a granted ability's definition). Each way an
activation ends empties both: the push takes them, and a mana ability, which
goes on no stack and resolves at once (CR 605.3b), and a reversal after an
answer (`reverse_activation`) release them
(`Engine::release_activation_capture`). So the fork's refusal on these two
fields names an activation still being made. Until 10 November 2026 a mana
ability and a reversal left the capture standing, keyed by its source, until
the next push or activation took or overwrote it, and the settled priority
after any mana ability but a basic land type's (which taps without the
activation checklist) was refused as `Continuation("activating_abilities")`:
2,901 of 6,859 roots one `eval4 --search` run attempted. In play the release
changes nothing: the only later readers of a stale capture were the next push
from the same source (a trigger) and what is read of that source's activated
abilities before its next activation captures afresh (the offer's
conditions, words and target walls, a mode question). Each of them now reads
the source itself, which gives the same list unless the source's abilities
or words changed in between, where the stale list was the wrong one. The
capture is in neither snapshot hash (it is in `Engine::fingerprint` and the
decision checkpoint). The lockstep games in
`engine/activation_capture_tests.rs` hold that: every house deck plays its
neighbour with the release and without it (a test-only switch), the two take
the same answers to the same snapshot hashes and differ in the two capture
fields alone, and four in five of the forks taken in them were refused
before.

**The activator** (`activation_target_choice`: who is activating, for a
target question another seat may answer, and the seats it named) is held
the same way, and its release does move hashes, because it is in
`Engine::snapshot_hash`. `start_activation` used to name it before three
returns that are no activation — turning a permanent face up (CR 116.2b) and
unlocking a door (CR 116.2m), special actions taken through the activation
door, and a prepared cast — and a loyalty activation, which finishes in
`finish_loyalty_activation`, pushed its ability and kept it. Each left the
activator standing with nothing in flight until the next activation was
pressed, and every position in between hashed it in and was refused as
`Continuation("activation_target_choice")`. From commit eb40dc593 (the
**activator boundary**) it is named after those returns and released where
a loyalty ability is pushed, as every other activation releases it. Nothing
reads it but its own target question, the hash, the fork and the prints, so
play is unchanged; the hashes of exactly those positions move.
`engine/activation_choice_tests.rs` plays the change in lockstep against the
engine as it was, on a deck built to reach every path and on the house
decks: the same answers, the same hashes everywhere but at those positions,
and there the activator is the whole difference, and the hash the old engine
wrote is `Engine::snapshot_hash_naming_stale_activator` of the new one.

A record written before the boundary carries the old hash at every input
after a loyalty ability, a face-up, a door unlock or a prepared cast (during
the cast too), up to the next activation pressed (or the next granted mana
ability), and no other. **Convert records written before eb40dc593 with the
runtime that wrote them.** A later `convert4` holds to that: its exact audit
(`record::replay_exact`) diverges at those inputs, and where every
divergence is that activator (`convert4::activator_boundary::refusal`) the
game is refused by name — the build that wrote it, the build converting
it, the boundary and the rule — and the run stops after
`rejected-games.json` lists every such game; it never leaves the game out
as an ordinary divergence, and `--llm-bc-skip-unreplayable` does not take
it. The header's build string (`version+build.N (commit)`) names a commit
but not where it stands to the boundary, so the hashes decide. Only a record
that opens with the converting build's hash meets this refusal; one that
opens otherwise is another build's to `convert4` already (checked by `seen`
in an LLM-BC conversion, an opening divergence in every other).
`record::replay` on a later build accepts such a record through `seen`, as it
does every hash a change moves. Datasets already converted stay valid as
converted. `boundary_scan4 --root <dir> | --run <run> | --dataset
<meta.json> --out <jsonl>` (`baylee-train`) lists, per run, the games that
cross the boundary (read from their actions alone), the games that open with
its own build's hash, and the games a `convert4` of that build refuses
(both).

### The offer boundary (e1d85f5d0)

Three changes of 11.11.2026 change what a seat is *offered* and not what the
engine does. From e1d85f5d0 `LegalActions::cast_ways` names every way of
casting a castable or payable card that lies outside the hand and the command
zone (its flashback, escape, disturb face, foretell cost), from protocol 43
`restricted_taps` and `restricted_floating` name what restricted mana may pay
for (CR 106.6), and from 1e29094fb the planners, the house's included, read
each `{2/C}` of a cost on its own (CR 107.4e). `LegalActions` is in neither
snapshot hash, no answer is taken or refused differently, and every record
replays. What moves is what binds a question by its JSON: a shadow label's
`pending_sha256` and view hash, and a house answer asked again where a mixed
`{2/C}` cost now plans. **Convert shadow labels written before e1d85f5d0 with
the runtime that wrote them** (`docs/trained-ai.md`); `convert4` names the
boundary when it meets one (`convert4::shadow_bc::offer_boundary`).

### The question boundary (c55a8c6eb, a5eb549ca)

Two changes of 12.11.2026 take questions away. From c55a8c6eb no order is
asked between damage effects that cannot change the event (§"Damage,
prevention and redirection", `damage::order_matters`: protection on two
creatures, a redirection onto protection), and from a5eb549ca nothing is
asked once the game is decided (§"Ending the game by effect",
`end_a_decided_game`). No position both builds reach hashes differently:
the engine as it was, answered either way, reaches the board this one
reaches without asking, and at a question after the decision it hashed the
board this one ends on (`protection_flow_tests`, `game_end_tests`). But a
record written before holds the answers. A later build parts from it at the
input before a removed order question and meets its hash again after the
record's answers to it, and is over where the record still answers. **Convert
records written before c55a8c6eb with the runtime that wrote them.** A later
`convert4` refuses such a record by name (`convert4::question_boundary`:
`QUESTION_REFUSAL`, the builds, the first input and `QUESTION_RULE`) when it
opens with the converting build's hash, and the run stops after
`rejected-games.json` lists every such game, as at the activator boundary;
`--llm-bc-skip-unreplayable` does not take it. A record of another build that
departs only that way is named in its seen audit's reason, which stays one
the flag may leave out. The recognition replays the record and accepts only
those two departures: answers to damage-order questions between a hash this
build parts from and the record's return to this build's hash, and answers
to questions alone after this build's game is over, up to the end line.

`engine::recorded_lockstep_tests` (ignored) plays recorded runs on both
engines in lockstep, the old one through the cfg(test) switches, and lists
the records that part. Over all 192,984 games under `~/baylee-data/v6` on
12.11.2026: 1,406 records answer a removed order question and 5 answer after
the decision, of which 287 replayed exactly on the build before
(241 in `train/v6d-phase-d-run` and `-run2` eval records, 31 in
`v6f-v5-benchmark` eval records, 14 in `v6t-campaign/distill/gate`, 1 in
`v6s-league`); the other 1,124, the LLM-corpus game in `run-haiku-bulk-b`
among them, were already another build's. The lists are in
`~/baylee-data/v6/train/question-boundary-c55a8c6eb/` (`lockstep-parted.jsonl`
with whether each replayed exactly before, `lockstep-all.jsonl`).

### The count boundary (445a4e276)

From 445a4e276 "for each creature, its controller sacrifices a permanent of
their choice unless they pay {1}" counts first, asks the active player's
payments and sacrifices before any other player's and sacrifices everything
chosen at once (§"For each permanent, its controller"). Unlike the question
boundary, the game itself goes another way: the count is in the snapshot
hash while it is open, so a record written before parts from a later build
at the input on which Fade Away begins to resolve, and from there the two
builds ask different players different questions and can sacrifice
different permanents. **Convert records written before 445a4e276 with the
runtime that wrote them.** A later `convert4` refuses such a record by name
(`convert4::count_boundary`: `COUNT_REFUSAL`, the builds, the first input and
`COUNT_RULE`) when it opens with the converting build's hash and parts from
it first where that build holds a count open (`Engine::count_open`), before
the input or after it, and the run stops after `rejected-games.json` lists
every such game, as at the other two boundaries; `--llm-bc-skip-unreplayable`
does not take it. A record of another build that parts there by its public
table is named in its seen audit's reason.

`engine::recorded_lockstep_tests` with `BAYLEE_LOCKSTEP_BEFORE=for-each`
switches back this fix alone, and `BAYLEE_LOCKSTEP_EXPORTS` reads an LLM
collector's attempts, which export one game to a file. Over all 195,578
games under `~/baylee-data/v6` on 12.11.2026 (the 316 runs with a
`games.jsonl`, and the collectors' exports) 24 records part, every one at
the input on which a Fade Away begins to resolve and every one a record that
replayed exactly before: 21 in `train/v6t-campaign/distill/gate`
(`records-r1b-raw-1v1-r0h2` 11, `records-a1-raw-1v1-r0h2` 5,
`records-b1-raw-1v1-r0h2` 5), 2 in `train/v6s-league/gen4` and Carbon's
seg2 `attempt-000000033` (input 258, turn 12). `convert4` refuses them by
name (checked on the Carbon game and on one record each of the gate and the
league). 157,950 are alike, and 37,604, older builds' records, are refused
by both builds at the same input, as they were before this fix. The lists are
in `~/baylee-data/v6/train/count-boundary-445a4e276/` (`parted-only.jsonl`,
the parted records and the summary; `lockstep-parted.jsonl`, every record
not alike).

### The protocol-44 boundary

Three changes of 12.11.2026, from the Carbon seats' reports, change what a
seat is told and not what the engine does. An offer names a suspend whose mana
is still in the lands (`LegalActions::unpaid_suspend`, beside `suspendable`,
filled in the hand scan of `compute_legal` and kept only while a mana ability
is on offer, as `unpaid_foretell` is), a view names the division a spell on
the stack announced (`PlayerView::divided`, read from `GameState::divided`,
beside the stack so a stack object keeps its shape and the house its position
hash), and a log line names its step (`LogEntry::step`, so a combat's two damage
steps are told apart). `queued_trigger` names a source that has ceased to exist
from the incarnation the trigger saw (`GameState::damage_source`, which keeps
a gone token after `ceased` is cleared). `LegalActions`, views and the log are
in neither snapshot hash, no answer is taken or refused differently, and every
record replays. What moves is what binds a question by its JSON: a shadow
label's `pending_sha256` and view hash where the offer names an unpaid
suspend. **Convert shadow labels written before protocol 44
with the runtime that wrote them**; `convert4` names the boundary when it
meets one (`convert4::shadow_bc::protocol44_boundary`).

Two reports of the same block are answered by the seat and not here, because
the engine's answer must not move. The question "pay {21}?" is put whether or
not it can be paid (`resolve/choices.rs`, CR 605.3a: the mana may be made in
the window); a seat leaves the yes out where nothing it has untapped reaches
the price (CR 118.3, 608.2d). And a division of combat damage is asked as
declare blockers (or the first-strike damage step) hands over to the damage
step (`banding::ask_combat_division`), so the view stands in the step before;
the seat heads the question with the damage step it belongs to (CR 510.1).
