# The trained AI (`BayleeKI`)

Star, Traitor, Hidden Teams, Archenemy and both
[Emperor](play/emperor.md) range settings use the house for every
decision, including opening choices, passes and draws. The live adapter
reports these as house answers under `game_type`. The policy has no
representation for these alliances. Traitor and Hidden Teams decisions
are excluded from the live diagnostic journal.

**Current work (27 October 2026):** BayleeAI v5 adds an explicit relational
architecture (`model_version = 5`); archived v4 remains a separate loadable
model family. The matched BC pilot below is research, with no playing-strength
claim or automatic promotion. Historical v4 implementation through
`88bc2b07f` is on
`main`; the v5 pipeline and subsequent training corrections were integrated
into `main` on 27 October. The
[latest review and run results](history/trained-ai-v4-review-2026-10-24.md) and
[takeover and training log](history/trained-ai-v4-codex-run-2026-10-22.md)
record the repaired observation clock, contract versions, measured model size,
checks and remaining limitations. v4 uses structural card features and
persistent seat memory; the older pipeline below describes v1–v3.
The [structured encoder implementation](history/trained-ai-v4-structured-encoder-2026-10-23.md)
adds encoder 6 / model 3: complete ordered typed rule trees, neural hierarchical
card/ability representations, public identity and selected-rule references.
Its dataset and checkpoint contract is separate from encoder 5 / model 2.
The runtime can still evaluate archived encoder-5 models with their original
17-input interface, allowing comparisons in the same engine executable.
CUDA inference is measured and rollout-probability audited on the 4070 Ti;
see the log for whole-game CPU/GPU comparisons. v4 fallbacks use legal offered
answers, valid clock defaults, or the ordinary view-only house AI. A question
without a clock default must never be answered with an invented priority pass.
Band formation currently uses an explicit house fallback that declines the
optional band. The neural subset sampler represents cardinality, but not the
banding/bands-with-other membership restriction; such decisions carry house
provenance, no behavior probability and no neural policy target. This avoids
invalid multi-member bands without changing sampling version 2. It sacrifices
band tactics until those constraints are represented for neural sampling.
Experienced-human strength and Phoenix NPU deployment are not established.

**Requested-card choices (2 November 2026):** The shared v4 candidate reader
also offers the foretell special action from the engine's `foretellable` list.
It appends these candidates after existing priority actions, using the existing
cast feature and scalar slot 18 (`0.5` for foretell, `1.0` for suspend).
Tensor widths and candidates outside these new offers stay unchanged.
For `ChoicePrompt::Vote`, candidate slots 16/17/18 hold the votes for that
permanent divided by eight, the vote marker, and ballots cast divided by
eight. They read only the public `PlayerView::ballots`; other card choices
keep their previous bytes. The observation hash includes ballots only while
nonempty. These additions make the actions and information representable;
they do not establish that an existing checkpoint has learned their value.

**Opt-in payment context (28 October 2026):** Encoder 8 is a new observation
contract for **BayleeAI v5**, requiring relational revision 2; it is not a new
model generation or a demonstrated strength improvement. Encoder 7 remains
the default and byte-compatible for existing data, checkpoints and ongoing
training. Tensor widths and candidate sampling are unchanged, but the feature
semantics differ: entity feature 33 marks the announced spell in its visible
zone, including the owner's hand, and persists through nested mana-color
questions. Global 29 still means permission to cancel; global 36 means a spell
is being announced. Globals 37/38 carry the engine's exact numeric prompt
minimum/maximum, and 39 carries an explicit stable prompt-kind code (zero when
there is no numeric prompt). These bounds describe legal answers, not a proof
that a chosen X is payable with the available mana sources.

**Buyback and multikicker (4 November 2026):** no width, no feature index and
no existing byte moves. `NumberPrompt::Multikicker` takes prompt-kind code 11
in global 39 (Encoder 8 only; a new prompt, so no stored row changes), and
`YesNoPrompt::Buyback` is a yes-or-no like any other, with no feature of its
own: the net can answer it and is told nothing about it beyond the card. The
view's `times_kicked` and `bought_back` are not read. In the rule tree the two
`FaceDef` fields are written only where a card prints one (`build.rs`), so a
face without them keeps the tree it had: an older export needs
`--catalog-drift` for the cards of the buyback batch, whose trees changed, and
only those are withdrawn. The DSL summary and `cardwalk` read neither field; their widths are
contracts, and a checkpoint has learned nothing about either keyword.

**A resolved spell's ending (4 November 2026):** `CastModeKind::SpellEnding` is
a new question, so no stored row changes, and no width moves. Its candidates
share slot 40 with `MutatePosition`, the other "where does it go" of a resolving
spell, as Foretell shares the alternative cost's, and scalar 46 tells the four
endings apart. `mode_kind` gives it `Counter`'s 14. The net can answer the
question and has learned nothing about it.

The separate owner-only `PlayerView.announced_cast` observation is supplied by
`Session::view_for_with_payment_context` and
`observe_view_with_payment_context`. It survives X and nested mana questions
without granting `CancelCast`. Existing default, socket and `with_context`
views remain unchanged. Encoder 8 is currently an **offline experiment**:
conversion selects `--encoder-version 8`, and native `eval4` uses the matching
payment-context views and versioned observation hashes. Live `seat4` rejects
Encoder 8 until the wire has the required payment-context capability; the
legacy `arena` path also rejects it. Existing wire `casting` must not be used
as a substitute for the persistent source.

The separate experimental native methods
`Session::view_for_with_announcement_context` and
`observe_view_with_announcement_context` additionally expose optional
`announced_x`. They distinguish an unsettled X from settled zero, retain the
fact across nested mana/miracle payment, and enforce resource-owner/authorized
controller visibility. **Encoder 9 (29 October 2026)** consumes this field with
an explicit 82-wide global tensor: the unchanged 80 Encoder-8 globals followed
by X-presence and selected X (zero when absent). Entity width remains 128.
Selected X uses the versioned raw `u32` to `f32` scalar representation, so very
large integers lose numeric precision; observation hashes include the exact
integer and presence separately. Native collection, passive/decision clocks,
conversion, packed caches, checkpoints and all loaded depth graphs validate
this contract. Encoder 9 requires model 5, relational revision 2 and candidate
context revision 1 or 2. Encoder 7, Encoder 8, default/socket views and their
hashes retain their previous semantics; sampling remains version 2.

Encoder 9 is offline-only: use explicit `--encoder-version 9` conversion and
the matching `eval4` model. Live `seat4`, legacy `arena`, shadow-BC and LLM-BC
conversion reject it until their context/provenance paths support it. A fresh
supervised experiment can use `--encoder-warmstart-to9` to copy Encoder-7/8
weights, retain the first 80 global-projection columns and zero the two new
columns. Optimizer, scheduler, sampler and recurrent state start fresh. Frozen
trunk warmstarts are rejected because the new input columns must learn.
An Encoder-7 transition also includes Encoder-8 semantics; only an Encoder-8
control isolates the added X observation contract. X changes also participate
in the observation clock, so even zero-padding an Encoder-8 projection does
not guarantee identical recurrent behavior on a full history. Existing
artifacts and behavior probabilities are never relabelled.

Deterministic Fireball fixtures establish selected-X aliasing in the old
projections and matching native runtime/converter histories after the fix.
Tiny-model learning, all-five-depth CPU ONNX parity and native loading with
the full compiled catalog passed. These are integration checks: neither a
playing-strength gain nor a fix for the observed X=0, unaffordable multi-target
announcements is established. No guard or admission rule is relaxed. See the
[dated research report](history/trained-ai-v5-rust-refactor-2026-10-29.md).

Datasets, caches, checkpoints and exports bind the explicit encoder identity.
A new v5 Encoder-8 training experiment may import Encoder-7 weights only with
`--encoder-warmstart-from7`; this is a weights-only transition, not a compatible
resume. Existing Encoder-7 artifacts must not be silently relabelled or reused
as Encoder-8 caches. Focused checks passed two gamehost tests (including actual
X/dual-land nested color, owner privacy and unchanged legacy serialization)
and one engine miracle-payment regression. The Python CPU checks passed 42
tests: 31 covering encoder contracts, export and legacy BC paths, plus 11
policy-diagnostic tests. A tiny v5 relational-revision-2 Encoder-8 checkpoint
also passed actual CPU ONNX Runtime export parity for K=0/1/2/4/8 over 15
frames (maximum absolute error 9.54e-7), with Encoder-8 identity verified in
the exported metadata. This numerical fixture does not certify gameplay or
all model shapes. Subsequent state/clock, replay, live-contract, native model
identity and converter/seat/evaluator binary tests also passed. A two-update
CPU smoke on real records passed 25-frame ONNX parity and bounded native
inference, with no refusal or fallback. Its tiny model and intentionally capped
game establish integration only; no gameplay benefit is established. See the
[dated verification report](history/llm-collector-recovery-2026-10-28.md).

Executed LLM BC records may also come from `codex:gpt-6.1-terra` at low effort
and from `agy` Gemini 4 at every effort its family offers: Hydrogen and Neon
low to xhigh, Argon and Carbon low to high (Hydrogen medium was the first); the
declared effort must be the model id's tier. Terra and every Gemini 4 teacher
above low effort require a pinned `input_receipt` binding the requested models
and exact declared minds to the technical admission receipt
(`llm_freeze::requires_pinned_request`). The converter checks this
binding independently; changing a provider/model label is insufficient. Legacy
low-effort agy records remain supported. Model answers become BC targets only after
technical replay/provenance validation; standing and fallback answers are not
external-model policy targets, and none of these records are PPO behavior data.

Those `codex` and `agy` records were played by the agent-CLI seat, which no
Baylee program starts any more (owner, 08.12.2026): they stay readable and
valid as records, and the collector now schedules only API profiles
(`docs/llm-seat.md` §"An agent over MCP").

Training deck tools admit fully read Implemented and Generated cards from the
compiled catalog. Separate deck-family holdouts and replay and action
provenance checks still apply to teaching games.

A collector pairing (`llm_collector4 collect --pairings-file`) may name
`house:<level>` for a seat instead of a profile: the house plays it at that
level (`baylee-seat join --mind house`), so each teacher can be measured
against the opponent the trained net is benchmarked against (`house:sharp`).
A seated house answers as the evaluator's in-process chair does since
10.11.2026: from its socket's view, the note the table sends beside each
question (the decision context's public part) and the deck it brought
(`baylee_ai::noted::answer_as_seated`, `docs/house-ai.md` §"The seated
house"). Before that it answered from the view alone and was about eight
points weaker. `eval4 --house-as-seat` plays the net against the seated
kind, so a ladder's house rung and the evaluator can be compared on the
same opponent.
It sits in the chair of the slot's second account, `HOUSE-bench-<slot>`
(hosting where it plays seat 0, joining chair 1 otherwise): a chair ticket
seats only a language model, and a chair must be called what plays it.
The house reserves nothing and reads no key; its answers are counted as the
house's (`house_answers` in `stats.json`, never `llm`), and the house against
the house is refused. Such a game is a measurement: the LLM freeze and the
converter hold both seats to an agent-CLI model and refuse it as BC input.

`collect --starting-life N` starts every player at `N` life (1–999, the room
setup's bound) instead of the format's, for long games that put most of each
deck into play: a bug hunt for the models' rules reports (`reports.jsonl`),
not ordinary teacher data. The value is frozen in each attempt's request
(`starting_life_override`, `null` without it), the table builds the room from
it, and the audit holds every seat's starting life to the requested room. Such
games want `--game-timeout-seconds` and the profiles' `game_usd`/`game_calls`
caps raised to match.

New `convert4` datasets carry `idle_pass_weighting_revision = 2`. For live and
LLM behavior-cloning labels, a priority pass during visible casting, announced
casting or an outstanding payment keeps its normal policy weight. It can finish
payment and is not an ordinary idle pass, including on an opponent's turn with
an empty stack. Ordinary idle-pass discounts and source eligibility are unchanged.
Missing metadata means legacy revision 1; existing datasets are not relabelled.
Reconversion changes the sealed metadata/shard content and therefore the native
cache fingerprint. This changes supervision only, not legal cancellation or
sampling behavior; validation replays used to diagnose it remain out of training.

Raw action verification and replay of explicit `SourceKind4::Net` sidecars
preserve the executed subset members and defenders. They use
`encode_executed_action4`; canonical BC teacher targets remain separate.
Canonicalizing an executed grouped attack could previously reject a legal
choice or change its replay target while retaining its behavior probability.
Evaluator and converter builds containing this correction must be pinned
together; archived datasets retain their original producer/converter identity.

**Learning diagnostics and isolated ablations (27 October):**
`tools/trainer/diagnose_policy4.py` reads strict v4/v5 checkpoints and complete
seat histories. Its independent reports group policy errors by head, pending
question, verified source format and game namespace. Genuine categorical
choices exclude forced/padded/zero-weight targets. Subset/pair scores describe
free-entry BCE and threshold agreement; they do not certify the legality of a
decoded engine action. On CUDA, use `--bf16 --num-workers 2` when comparing
against the current optimized validation protocol; the diagnostic CLI otherwise
defaults to FP32. Existing checkpoint-selection metrics remain separate.

Supervised loss4 remains the default. `train4.py`/`train5.py --loss-version 5`
permit independent `--outcome-weighting-off`,
`--loss-normalization unroll_per_head`, `--detach-value-input` and
`--detach-aux-input` ablations. Full-unroll normalization changes relative
head/value gradient scaling; it is a learning experiment. Checkpoints retain
the complete objective contract and reject incompatible resume requests.
Loss5 records `categorical_weighting: "symmetric_v1"`: categorical targets,
including priority passes and payment settlement, receive only their explicit
label and optional outcome weights. Candidate features and padding never add
an implicit pass discount. Historical loss5 contracts without this marker
are ambiguous and cannot resume exactly; use a declared weights-only `--init`
continuation. The loss4 objective and canonical contract remain unchanged.
Loss5 requires an optimized execution path; reference execution and package
`--init-state` are explicitly unsupported. Compare variants with fixed data,
initial weights, seeds, update budgets and unchanged validation definitions.

`eval4 --raw-policy --record-out DIR --shadow-teacher sharp` (or `expert`)
can collect separate, view-only teacher labels on states visited by the neural
actor. The original executed-action record and rollout probabilities remain
separate from the teacher labels. `convert4 --runs DIR --train-manifest MANIFEST --out NEW_DIR --include-passive-obs --shadow-bc`
replays complete records, verifies source/view/menu identities and reconstructs
each teacher target. Unlabelled decisions retain their chronological position
with zero policy weight; actual outcomes remain available for value/auxiliary
targets. Completed metadata and hashed `shadow-bc/` companion files are required
before Python cache admission. These datasets are explicitly BC-only and both
PPO admission paths reject them. Streaming partial packages are unsupported.
The real-network greedy pilot passed full replay and a plain-versus-shadow
comparison of all 150,393 frames and 5,964 teacher targets. Observations, menus,
outcomes, auxiliary targets and memory clocks were unchanged. The stochastic
sidecar test failed exact floating-point equality; repeated shadow-off runs also
varied slightly. Those stochastic records remain excluded and are not certified
for PPO. The 256-game greedy corrective collection completed; 252 games passed
complete replay/admission after excluding the whole four-seat rotation of a
table with capped games. This selected collection is training data, not an
unbiased strength estimate. Its first 1500-update mixed-data pilot did not
establish a playing-strength improvement over matched old-data training.

A language model can watch instead (`--shadow-teacher llm:<profile>
--llm-profiles <seat settings file>`, feature `llm`; owner, 01.11.2026: the
LLM trainer). The neural seat still answers every question. The model sits
in that seat as an LLM seat would, through the seat's own frames: the
evaluator hands the frames the table routes to the taken-over chair to a
`SeatCore` whose mind is the profile's model, and asks the question again
(`Session::reask`) where no frame carried it. The watcher's copy of the static
frame names the chair `LLM-watcher`, because a seat logic leaves a chair named
anything else; the game's roster and record keep the evaluator's names. Where
the seat logic hands a question to the mind, its answer to the question the
policy answers next is the label (`teacher_source: "llm"`, its seat
`teacher_question`). Standing orders, the house's answer for a failed mind
and refused answers label nothing (`teacher_refits`). The seat's notes go
beside the labels as `shadow/<game>.seat.jsonl`, hashed in the footer, and
the mind's own log goes to `shadow/transcripts/<game>/`. `convert4` refuses an
LLM label without that transcript, or with one whose `answered` row by the
mind for its question says another action. The house's labels are recomputed
as before. Converted LLM labels carry `SourceKind4::External`, as an LLM seat's
own answers do. A model that says a limit ends the run: no further deal
starts. The fixture test plays one game with and without a watching
`ScriptedMind`. It shows the same record, behavior probabilities and
observations, and labels on 73 of 245 neural decisions.

**The offer boundary (e1d85f5d0, 11.11.2026).** A shadow label binds the
question it was given by the SHA-256 of its JSON and by the view hash
(`view_only_state_hash`, which hashes the question too), and a house label is
asked again. From e1d85f5d0 the question names the ways of casting a card from
a graveyard or from exile (`LegalActions::cast_ways`), from protocol 43 what
restricted mana may pay for (`restricted_taps`, `restricted_floating`), and
from 1e29094fb the house plans each `{2/C}` of a cost on its own. None moves
`snapshot_hash` or an answer the engine takes, so records replay; but a label
written before the boundary and converted by a later build no longer binds
where the question names one of them, or where the house answers a mixed
`{2/C}` cost otherwise. **Convert shadow labels written before e1d85f5d0 with
the runtime that wrote them.** `convert4` refuses such a label by name
(`convert4::shadow_bc::offer_boundary`: `OFFER_REFUSAL`, the game, the input
and `OFFER_RULE`) rather than as a generic mismatch: it rebuilds the question
as a build before the boundary wrote it, and a label that binds that question
is one such a build wrote. Datasets already converted stay valid as converted.
The encoded states and menus do not read the new fields, so they are unchanged.

**The question boundary (c55a8c6eb and a5eb549ca, 12.11.2026).** From
c55a8c6eb the engine asks no order between damage effects that cannot change
the event (protection on two creatures, a redirection onto protection), and
from a5eb549ca nothing once the game is decided. No hash a position both
builds reach moves, but a record written before holds answers to those
questions, and a later build no longer asks them. **Convert records written
before c55a8c6eb with the runtime that wrote them.** `convert4` refuses one
that opens with its own hash by name (`convert4::question_boundary`:
`QUESTION_REFUSAL`, the builds, the first input and `QUESTION_RULE`) and stops
the run, as at the activator boundary; a record of another build that departs
only there is named in its seen audit's reason, which
`--llm-bc-skip-unreplayable` may leave out like any other rule change. Over
`~/baylee-data/v6` (12.11.2026) 287 records replayed exactly before and do not
after: eval records of `v6d-phase-d-run`/`-run2` (241) and `v6f-v5-benchmark`
(31), 14 of `v6t-campaign/distill/gate`, 1 of `v6s-league`. Of the LLM corpus,
one game crosses (`run-haiku-bulk-b`, line 307: a legend-rule choice answered
after the game was decided), from an older build that converts by its public
table. The lists are in `~/baylee-data/v6/train/question-boundary-c55a8c6eb/`
(`docs/history/2026-11-12-engine-records.md` §"The question boundary
(c55a8c6eb, a5eb549ca)"). Datasets already converted stay valid as converted.

**The count boundary (445a4e276, 12.11.2026).** From 445a4e276 "for each
creature, its controller sacrifices a permanent of their choice unless they
pay {1}" (Fade Away) counts first, asks the active player's payments and
sacrifices before any other player's, and sacrifices everything chosen at
once; a build before it asked creature by creature in battlefield order and
sacrificed each choice at once. Every Fade Away resolution plays differently
from its first question, and the count is in the snapshot hash while it is
open. **Convert records written before 445a4e276 with the runtime that wrote
them.** `convert4` refuses one that opens with its own hash by name
(`convert4::count_boundary`: `COUNT_REFUSAL`, the builds, the first input and
`COUNT_RULE`) and stops the run, as at the other boundaries; a record of
another build that parts there by its public table is named in its seen
audit's reason. Over `~/baylee-data/v6` (12.11.2026) 24 records replayed
exactly before and do not after, each from its first Fade Away: 21 of
`v6t-campaign/distill/gate`, 2 of `v6s-league/gen4` and Carbon's seg2
`attempt-000000033` (from input 258). The list is in
`~/baylee-data/v6/train/count-boundary-445a4e276/`
(`docs/history/2026-11-12-engine-records.md` §"The count boundary
(445a4e276)"). Datasets already converted stay valid as converted.

**The split boundary (7c879ff33, 12.11.2026).** From 7c879ff33 a split card
whose halves are instants and sorceries is both of its halves everywhere but
the stack (CR 709.4): Fire // Ice in a hand, a library, a graveyard or exile
is a blue and red card of mana value 4, where a build before it read Fire
alone. Every object's characteristics are in the snapshot hash, so a record
whose decks hold such a card opens with another hash, whether or not the game
ever asked about it; the view shows the card's other mana value and colours,
and the encoded states read them. **Convert records written before 7c879ff33
whose decks hold a split card with the runtime that wrote them.** `convert4`
refuses one held to this build's hashes by name (`convert4::split_boundary`:
`SPLIT_REFUSAL`, the builds, the split cards and `SPLIT_RULE`) and stops the
run: its opening hash is the one a build before the boundary wrote
(`Engine::snapshot_hash_reading_split_cards_by_left_half`). A record of
another build converts by its public table as before, since `seen` reads
cards by index and no characteristic. Over `~/baylee-data/v6` (12.11.2026,
`BAYLEE_LOCKSTEP_BEFORE=split`) 24,539 of 195,591 records part, every one at
its opening hash; 3,960 of them replayed exactly before and do not after:
1,853 of `v6d-phase-d-run2` and 355 of `v6d-phase-d-run` (eval records),
820 of `v6t-campaign` (656 `distill`, 108 `s1`, 36 `q3`, 20 `mem`), 420 of
`v6f-v5-benchmark`, 348 of `v6s-league`, 132 of `v6r-refresh`, 9 of
`v6e-data`, and of the LLM corpus 12 of `llm-mix-20261106` and 11 of Carbon's
seg2 (attempts 16, 27, 29, 32, 36, 40, 49, 58, 60, 62 and 71). The other
20,579 did not replay exactly on this build before the change either. The
report and the 3,960 (`parted-exact-before.jsonl`) are in
`~/baylee-data/v6/train/split-boundary-7c879ff33/`
(`docs/engine-internals/casting.md` §"A split card is both of its halves").
Datasets already converted stay valid as converted.

**The protocol-44 boundary (12.11.2026).** From protocol 44 a question names a
suspend whose mana is still in the lands (`LegalActions::unpaid_suspend`). It
moves neither `snapshot_hash` nor an answer the engine takes, the house does
not read it, and the encoded states and menus do not read it, so records
replay and convert as before; but a shadow label written before binds another
question JSON where the offer names one. The view's division of a spell on the
stack (`PlayerView::divided`) and a log line's step are in no observation a
label binds (`ObservableView` leaves the division out). **Convert shadow
labels written before protocol 44 with the runtime that wrote them.**
`convert4` refuses such a label by name
(`convert4::shadow_bc::protocol44_boundary`: `PROTOCOL44_REFUSAL`, the game,
the input and `PROTOCOL44_RULE`): it rebuilds the question as a build of
protocol 43 wrote it, and a label that binds that is one such a build wrote.
Datasets already converted stay valid as converted.

`train5.py --bc-replay-data DIR` opts into two separate supervised data stores
with fixed half-batch trajectory lanes. The primary `--data` contributes the
same stable table half in both comparisons. Passing that same directory as
replay uses its complementary table half for the old-data control; a different
directory contributes all of its training games for the corrective arm.
Source game indices must remain available to prove table identity, seat coverage
and separation from `--validation-data`. Local game IDs stay within their own
stores, and checkpoints bind the mixture and its source identities. This is
half the physical lanes, not necessarily half the labels or loss. A bounded
comparison must fit inside both arms' fully occupied lane prefixes; exhausted
lanes otherwise produce padding. Existing single-source training is unchanged.

For full-coverage mixtures, opt-in `--bc-epoch-batches N` repeats exhausted
child schedules with deterministic cycle seeds until exactly N batches. N must
cover both sources' complete first passes. Complete trajectories retain their
chronological frames and genuine H resets; per-pass lane tail padding remains.
The final repeated pass may stop mid-trajectory at the explicit epoch boundary.
Checkpoints bind the budget, seed rule and epoch-zero source repetition/padding
report; the sampler can report later epochs separately. Both matched arms must
use the same anchor source, seed and budget. This does not equalize labels or
loss mass, and stopping early with `--max-steps` still forfeits full coverage.
Zero (the default) preserves the original exhausted-source padding behavior.

Legacy nondecision frames may store default provenance `thinking_steps=1`.
Execution derives their effective K=0 from `is_decision`; the stored value does
not advance scratchpad thinking. A final genuine decision may also carry
`is_terminal=true` and still have a valid policy target. Audits must preserve
these flags and compare effective observation semantics rather than reject
valid legacy metadata or discard terminal decisions.

For execution experiments, `--compact-thinking-rows` restricts scratchpad
thinking to CPU-planned decision rows while preserving every observation and
persistent-memory update. It is off by default and requires deferred readouts
and zero dropout. CPU forward/memory/gradient parity passes. A bounded CUDA
screen passed its one-batch numerical tolerances, but compact thinking provided
no throughput gain over 20 timed early-game updates. Broader shape/history and
repeatability checks remain required before adoption. `bench_training5.py`
restores the declared architecture, objective and optimizer groups into disposable probes;
`bench_training4.py` is not a valid benchmark for current v5 optimizer/K settings.
Use immutable checkpoint copies and an idle GPU. A short fresh-trajectory probe
does not establish performance on late-game Commander boards.
Future probes include `baseline-repeat` by default to measure repeat-computation
variation. They record effective precision flags and mark numerical coverage as
`FIRST_UNROLL_ONLY`; a failing repeat control makes comparisons inconclusive.
`--float32-precision inherit` preserves existing flags, while `highest` explicitly
disables TF32 for the whole probe. Results under a different precision policy
need separate validation before applying them to training.

Rust controllers may use `baylee_train_ops::digests::InputDigestCache`. Repeated unchanged inputs then
reuse a SHA-256 receipt after checking resolved path, device/inode, size and
nanosecond modification/change times. A changed identity forces a fresh read;
changes during that read fail. Controllers must keep their expected sealed
digests separately and call `cache.verify(expected)` before and after consumers.
This avoids repeatedly streaming the same large immutable dataset for each
job. Receipts are never loaded as trusted persistent caches, and default
`guard::run` behavior remains full hashing. It is not a filesystem lock.

### Native experiment control and PPO admission

`baylee-train-ops` owns operational tooling. Python entry points are limited to
PyTorch model, optimizer, sampler and tensor work; their `torch_io4` and
`trajectory_store4` adapters call native binaries without a Python fallback.
Build the binaries with `cargo build --release -p baylee-train-ops --bins`.
`BAYLEE_TRAIN_OPS` can pin the exact `train_ops` executable for a tensor worker.
Rebuild `trajectory_cache4` alongside it when changing the dataset contract.

`train_ops pipeline --manifest PATH` runs an explicit version-1 JSON plan:
absolute `root` and `cwd`, finite `total_timeout_seconds`, and ordered `stages`.
Each stage declares a unique `name`, literal `command` array, `timeout_seconds`,
`memory_gib`, immutable `inputs`, distinct absolute `required_outputs`, and an
optional absolute `gpu_lock`. Use a fresh UUIDv7 run directory and the shared
GPU lock for every GPU stage. There is no implicit training recipe or promotion.
Every child has an isolated process group; deadlines, interruption and memory
limits clean up owned descendants before reaping the leader. Limits use summed
proportional memory, avoiding repeated counting of shared pages. Failed attempts
remain quarantined; starting a new attempt is an explicit research decision.
Include executed scripts, configuration, provider libraries and dataset seals
in `inputs`; untracked scripts are not covered by the tracked Git patch alone.
The working directory needs a Git identity. For a detached experiment copy,
create an isolated snapshot commit and retain its original checkout receipt.
Dataset files must resolve inside their declared dataset root. An isolated
dataset made of symlinks back to another root is refused; copy and verify the
files instead. Before reserving the GPU, exercise the actual native-backed
dataset constructor in the final directory on CPU and load a complete history.
A generic successful command under the process guard does not validate the
data loader or the model worker's inputs.
The guard executes the resolved invocation path, preserving symlinks and
`argv[0]` semantics such as a virtual environment's Python executable. Its
schema-3 receipt records both `executable_invocation` and the canonical
`executable` target plus its hash. Reuse and postflight require the same
invocation, target and bytes; older receipts without that binding are retained
but cannot certify reuse. A worker preflight must import Torch through the
same guarded invocation and environment that the update will use.
The pipeline seals all external inputs before its first stage and rechecks
them and completed producer outputs before each consumer. Generated inputs
must name an earlier stage's declared outputs; forward dependencies fail.

The initial native PPO collection contract is deliberately narrower than general
gameplay. `eval4 --collection-purpose on-policy-training` requires 1v1, no teams,
Raw/FP32, K2 and temperature 0.7. `--against` chooses a house opponent;
`--opponent-model PATH --opponent-role historical` or `--opponent-role self-play`
uses independent neural actors. Each seat has its own memory and RNG. Collection
manifests bind source records, completion indices, source checkpoints and seat
roles. Complete losing games are retained; cap, fallback, refusal and unencoded
frames reject the initial collection. Ordinary evaluation cannot certify itself
as PPO data. Encoder 8 or 9 conversion requires the matching explicit
`--encoder-version`, `--include-passive-obs` and `--val-every 0` for this
training-only collection.

`train_ops admit-policy --data DIR --source-checkpoint FILE
--collection-manifest FILE --out FILE` audits full histories and creates the
learner-only receipt. Both `train_policy4.py` and `train_rl4.py` require it as
`--admission`. `verify-admission` rechecks actual content, then the PyTorch worker
replays behavior probabilities before updating. Opponent/teacher actions never
become learner PPO targets merely because they were marked neural. Packed cache
reuse independently verifies source, data and index digests, including before
each worker's first lazy mmap; older unsealed caches are rebuilt.

Full-model PPO recomputes the current policy's entire preceding observation
history at each segment boundary, detaches there and differentiates through H
within the unroll. Its initial episode-return contract is gamma=lambda=1;
segment boundaries are not terminal events. Only referenced public rule subtrees
are encoded. KL rejection restores model, optimizer and RNG together. A small
synthetic capacity probe does not certify real Commander-board memory use.
Full-PPO resume contract version 2 explicitly binds
`behavior_probability_reference='recorded_executed_action'`: replay checks the
recorded likelihoods without replacing the PPO denominator. Older or differently
marked optimizer continuations fail before restoration; their weights remain
usable through a fresh `--init` experiment. The complete-collection KL audit
uses `collection_audit=current_policy_streaming_v1`: under fixed current
weights it streams each full history once and resets H on lane reuse. It
does not reuse behavior-policy H or change the differentiable training
segments' separate current-policy burn-in. A bounded 256-frame R6 inference
probe measured 15.10 s for repeated prefixes versus 3.59 s for streaming,
with identical action logprobs. This is a probe of the audit implementation,
not a complete training-speed or full-model memory benchmark. The same pass
measures the decisions without a certified probability against the frozen
source, head by head, and the update is refused on them as on the certified
rows (`uncertified_drift=source_kl_per_head_v1`, part of the resume contract;
the runbook says what that does and does not protect).

`monitor_ops4 --root PATH --check` observes configured round, review, quota-probe
and maintenance state. It preserves the existing event IDs and delivery ledger,
and never starts a controller. Probe completion requests technical review;
it does not itself authorize resuming collectors. The per-experiment watcher is
described below. Existing historical Python scripts retained with old artifacts
are evidence, not supported operational entry points.

Freeze the complete evaluator runtime, including its provider libraries. The
current Linux CUDA evaluator loads `libonnxruntime_providers_shared.so` and
`libonnxruntime_providers_cuda.so` beside the executable; copying only `eval4`
failed even with the original library directory in `LD_LIBRARY_PATH`. Pin the
executable and library hashes together, and run a short actual CUDA match
before a long training/evaluation chain. `eval4 --help` and Python ONNX export
parity do not exercise that native runtime. Preserve failed jobs and recover
evaluation in a new directory using the verified completed checkpoints.

The local `seat4` preview accepts frozen v4 exports and explicit v5 relational
v1/v2 exports. V5 selection binds the architecture, relational revision and
model dimensions; it cannot silently switch between architecture revisions.
Inference stays on CPU while training may use the GPU. `--raw-policy` opts
into the unmodified neural policy; the default retains tactical overrides.
Waiting, pinned-model and aggregate reports record this policy mode. Selecting
a newer checkpoint makes no claim that it plays more strongly.

`cargo build --release -p baylee-train --features live-seat --bin seat4`
builds an optional local v4/v5 opponent for the ordinary gateway protocol.
`seat4 --model /path/to/exported/model --name v4-R02 --acceptance Victory`
opens a two-player room at `http://127.0.0.1:28766`, signs in as `NET-v4-R02`,
and starts when the other socket player joins with a deck and says ready.
`--deck` accepts an exported deck instead, `--join <room>` joins an existing
two-socket room, and `--games 0` hosts another room after each completed game.
An engine agent and a gateway accepting guests must already be running.
Use a frozen exported checkpoint; this is a playtest, not model promotion.
The guest keeps a ticketed lobby socket open across games, answering heartbeats
so the gateway retains its next waiting room after the previous game socket
closes, and `--games 0` opens a fresh waiting room if an idle room expires
before play starts. Losing either live connection stops the adapter; it does not reconnect
over missing game history. Local aggregate reports are retained on failure too.

This adapter uses `baylee-seat`'s lobby, ticketed socket and `TableMemory`
transport helpers, with its own `live4` core instead of the LLM `SeatCore` or
`WakeFilter`. Every distinct authorized view advances recurrent state at K=0;
the fixed decision budget defaults to K=2 with greedy selection and the
tactical layer with the 18-group bundle (§"Rule groups over the tactical
layer"): what BayleeAI is measured at, read from `baylee_train_ops::measured`,
which `ladder4`'s `measured` mode passes too. Only the
submitted own deck and public teams initialize knowledge. Repeated statics do
not reset memory. An observation failure or an opened socket's interruption
ends the session; reconnecting with a latest snapshot cannot reconstruct missed
observations. Aggregate reports separate neural, forced and fallback answers.
Archived Encoder-5/6 policies clear socket `casting` and `targeting` before
observation hashing, memory updates and answering; the authorized wire view
remains intact. Encoder 7 retains this permitted context, matching its offline
contract. Encoders 8 and 9 remain rejected before initialization or observation:
the socket does not declare or supply their persistent announcement contract.
The current wire has no neural `SeatMind` kind, so the visible `NET-` name and
local report identify it without claiming to be an LLM. `seat4 ranked` plays
Baylee AI's account in Ranked on the same adapter (§"Baylee AI in Ranked (seat4
ranked)").

`seat4 --raw-policy --temperature 0.7 --policy-seed 77 --decision-audits DIR`
opts into stochastic version-2 neural sampling. Temperature must be zero or
finite and above 0.35; stochastic live play requires all three explicit options.
The independent seed is mixed with the completed-game index rotated left by
17 and the physical seat number, never with the shuffle seed. Each game's
local audit pins its effective seed, policy contract, running executable SHA256,
build revision/dirty stamp, and exact model/metadata/depth-graph hashes.
The normal preview stays greedy.
Its local audit UUID also appears in the pinned-model and aggregate reports;
the hash/probability file itself names no gateway game or account.

The optional `live_decision_audit_v1` JSONL files contain hashes of the exact
normalized policy view, its separate semantic observation-clock projection,
semantic pending question and outgoing action, the distinct-observation clock,
and a SHA256 history chain over own-deck/public-team
initialization, consumed observations and prior decisions. They retain runtime
`StepProvenance4` unchanged, including conditional log-probability only where the
runtime supplies one. Forced, scalar, tactical, fallback and live draw-rule
answers do not acquire a neural behavior probability. A draw override clears
the replaced neural answer's probability. Duplicate frames/questions create no
decision entry. Raw views, decks, questions, actions, account IDs, names and
credentials are absent; on Unix the newly created files have mode 0600.
The semantic observation/history digests exclude transport sequence, running
clocks and presentation fields using the same projection as the observation
clock. The separate exact policy-view digest intentionally includes those
bytes for wire diagnosis and cannot serve as offline semantic replay identity.

The writer durably records `generated` before attempting the socket send and
`socket_sent` only after that send completes. A send completion does not prove
engine acceptance; a cancellation/failure may leave only `generated`. These are
local diagnostics, explicitly neither anonymous exports nor admitted BC/PPO
data. Complete official anonymous export, replay matching of executed actions
and observation histories, probability verification and technical admission
remain required before training. This preparation does not enable Encoder 9
on the wire or change any converter/admission guard.

`seat4 --model-selection /path/to/selected-model.json` optionally reads a local
supervisor manifest at the start of each game, before the first view. A model
stays pinned for that entire game. The manifest carries the absolute frozen
directory, label, benchmark ID, score and SHA-256 of every model file. A later
selection must improve the same benchmark, preserve encoder/catalog contracts
and load successfully; otherwise the previous valid selection remains. Local
reports include the exact model, hash, game and neural seat for diagnosis.
They are operational metadata, not anonymous training exports.

The native `publish_live_model4` binary in `baylee-train-ops` verifies completed paired evaluation jobs,
identical deals and house baselines, export parity and evaluated model hashes
before publishing that manifest atomically. A job records its inputs as it
declared them (relative to its `cwd`, or through a symlink such as macOS's
`/var`); publication finds them by canonical path, and refuses one file
recorded twice with two digests. Receipts the corpus tools write are keyed by
canonical path too. Ranking is development mean side
utility across duel and Commander suites, not a statistically established
strength promotion. Native `live_play_maintenance4` checks the registered experiment
every 30 seconds and imports completed official gateway exports every five
minutes. A changed benchmark requires new comparable evidence. It never
restarts a live game, changes a checkpoint or trains on unfinished records.

The local adapter answers actual draw offers using `critic_draw_rule_v1`:
compare the neural continuation side utility with the agreed-draw utility
(0.5 in duels; divided among surviving sides otherwise). Accept only if it is
more than 0.10 lower. This is a heuristic decision margin, not a confidence
interval or a calibrated pure win probability. Unavailable/nonfinite inference
declines. The ordinary policy logits do not determine this reply: it is marked
as a rule/House override with separate draw counters and values in the report.
Other yes/no questions remain unchanged. Frozen evaluation and training actors
do not acquire this live-only rule. A learned draw policy needs explicit
prompt/proposer features in a new encoder contract.

New `export_onnx4.py` metadata also binds `critic_semantics`: ordinary side
outcomes use `mtg_side_outcome_utility_v1`; the separate research worker uses
`failure_terminal_research_utility_v1` with its exact objective and target
contract. Malformed or conflicting research checkpoints are refused before
export. The native identity parser rejects unknown or inconsistent markers;
offline policy evaluation can load either supported meaning. The live adapter
rejects research-utility critics before initialization, observation or answering
because their targets are incompatible with `critic_draw_rule_v1`.
The preview publisher rejects research, unknown or conflicting critic metadata
before replacing an existing live selection.

Unmarked archival exports retain their legacy identity and live behavior. This
compatibility is not an inference about arbitrary weights: research exports
made before the marker existed must remain offline and be re-exported from
their original research checkpoint for future use. Do not add metadata to a
frozen experiment or erase training provenance during a later warm start.

The owner authorized human playtest records for training on 25 October 2026.
Native `import_live_records4` reads only numbered files from the official anonymized
gateway export, deduplicates uncompressed content and creates an immutable,
train-only staging corpus. Confirmed human, neural, clock and house origins
stay distinct; house smoke opponents are excluded, unknown/mixed opponent
declarations quarantined. These are not automatically good imitation labels.
Greedy neural moves have no behavior probabilities and are not PPO data.
Staging does not mean replay validation, conversion or optimization has run.

The [live information audit](history/trained-ai-v4-live-information-audit-2026-10-25.md)
records the encoder-6 omissions and successive Encoder 7 implementation claims.
Those dated milestones are history, not evidence that every proposed field is
connected end to end. The current Encoder 7 contract has 128 entity, 64 seat,
80 global and 48 candidate features. It includes public commander designations,
ordered-zone features, projected characteristics, mana/payment features,
registered-deck inventory bookkeeping and permanent grouping with
explicit multiplicity (`entity_feat[122]`). The v4 runtime dispatches archived
encoder-6 and Encoder 7 models separately; `upgrade_state_dict_to_v7` zero-pads
older input projections and initializes the candidate-context residual.

Class advancement uses the existing progression feature alongside lore and
level counters. Encoder 7 also keeps its exact level-counter feature, and
permanents at different Class levels remain distinct in its battlefield groups.

**Known Encoder 7 gaps remain:** inventory bookkeeping and aggregate counts do
not emit all unseen own-library/sideboard cards as graph entities; payable-cast
candidate coverage is incomplete. Inventory uncertainty and some payment and
public rule relationships still need audited end-to-end contracts. Existing
features do not establish complete rules understanding. The v5 pilot reuses this
same Encoder 7 ABI and therefore inherits these gaps. New semantic edge kinds
such as legal-target, legal-block or tutor-match relationships require a
separately versioned, view-only encoder change; they are not silently supplied
by the new model.

### Rule proposals as exploration (`eval4 --explore-rules`)

On-policy RL lets the net learn to play alone from self-play outcomes. The rule
groups over the tactical layer (§"Rule groups over the tactical layer") take
part only as *exploration proposals* while collecting: never a label, never at
evaluation. Contract `rule_proposal_mixture_v1`
(`baylee_train_ops::exploration`, `netplay4::explore`).

**Collection.** `eval4 --collection-purpose on-policy-training --explore-rules
GROUPS --explore-epsilon EPS` (a list as `--tactics-rules` reads it, `all`, or
`measured` for the 18-group bundle; 0 < ε < 1). At every learner decision the
raw sampler draws the net's answer N at temperature 0.7 as before; the layer
with those groups answers R on the same logits at temperature 0, as
`--choice-guard tactical --tactics-rules` plays it, read on copies of the net's
stream, groups and guard exactly as `eval4 --distill-labels` reads its R
(`netplay4::distill::rules_target`), so the net's own draw is unchanged. One coin per
explored decision comes from the mixture's own stream, seeded per game with
the learner's policy seed xor a fixed salt. Where R differs from N and the coin
falls under ε, R is played. Every head is covered: priority and the other
single choices (targets, modes, mulligans), subsets (attackers, several
targets, cards), blocker pairs and numbers. Only the learner explores; a
self-play copy plays its own policy. Evaluations, a tactician, search, a guard
or `--tactics-rules` refuse it.

**What a step records** (`rollout_sidecar[i].exploration`): π, the net's
probability of the executed action at 0.7, stays the behaviour log-probability
the replay must reproduce; μ(a) = (1 − ε)·π(a) + ε·1[a = R] (μ = π where the
layer has no answer that decodes exactly); `rule` (`same`, `differs`,
`absent`), `played`, the coin and its draw index, and the proposer: `net`,
`rule:<group>` when exactly one group changed the layer's answer, else
`rules`. A number has no density: π is the point mass at the net's answer and
the step claims no probability. Only a menu the collector's contract
certifies (`features4::certifies_behavior_probability4`, `docs/training-runbook.md`)
has a π and a μ, and both are exact: under `injective_categorical_menu_v1` a
single choice whose whole menu has a one-to-one action mapping, under
`injective_categorical_menu_exact_combat_v2` also an attackers' subset or a
blockers' assignment every draw of which is its own answer (and under
`injective_categorical_menu_exact_combat_mana_v3`, what `eval4` collects under,
a menu whose one alias is a land's intrinsic mana beside its own indexed
activation, with the drawn index's π), whose π for the layer's answer is the product of the sampler's terms
over that answer's canonical free entries. Any other subset or pair and any other single
choice (a duplicate or aliased action, a payment, a question kind the predicate
does not name) may reach the executed answer from several draws, and the sum
over them is not computed: the step records no π (`has_logprob` false, logprob
0) and its `mixture_logprob` is `null`, never a zero or a number's point mass
in its place. A layer answer outside the sampler's support is never played. `games.jsonl` gives each game's stream (seed, draws, played);
`run.json` says `exploration` with records `exploration` and labels
`outcomes_only`. Without the flags no byte of a record changes.

**Conversion and admission.** `convert4` checks every exploring game against
its seeded stream (each coin, played exactly when the answer differs and the
coin is under ε, the proposer, ln μ to the bit) and writes ln μ into the BST4
header's reserved word: flag bit 3 marks it, bit 4/5 a same/different answer,
bit 6 a played one, bits 8–15 the proposer's index in `meta.json`
`behavior_mixture.proposers`; bit 16 marks an explored decision without a
behaviour probability (no ln μ: a zero word and no log-probability bit); bit 7
stays bundle distillation's N ≠ R. Frames
without exploration keep the mixture bits and the word at zero, so
old datasets read as before. Exploration records are no supervised data:
`convert4` refuses them for shadow, LLM, live, self-imitation,
search-distillation and bundle-distillation conversions and outside an
on-policy collection, gives
every decision of an exploring game policy weight 0 and writes
`supervised_eligible: false`; `collection.json` names each exploring game's ε.
`admit-policy`/`verify-admission` audit π as before and check that every
learner decision the net answered carries μ, no other frame does, μ matches π,
ε and the recorded proposal (by the row's head: a number's point mass, and no μ
exactly on a blocker answer without π, which counts as no actor decision), and
no decision weighs anything supervised; the
receipt counts explored decisions and played answers.

**Learning from it.** `train_rl4.py` and `train_policy4.py` take
`--behavior-denominator executed_policy|behavior_mixture`; exploration data
must name one, other data keeps π. With `behavior_mixture` ln μ is the PPO
denominator (`behavior_lp`), π stays beside it (`executed_policy_lp`) and is
still replayed at 0.001; the full-PPO resume contract binds which one a run
used. The KL gate still reads `behavior_lp`, so against μ an explored row starts
with a nonzero divergence: the learner effort chooses its anchor. A supervised
anchor of exploration records is refused. `dataset4` gives a frame
`behavior_mixture_logprob` and `has_behavior_mixture` only in a dataset whose
`meta.json` declares `behavior_mixture`; every other dataset's frames keep
their keys.

**An iteration.** `league4 plan --spec SPEC --out PLAN` writes the pipeline of
one RL iteration: collections (self-play with the current snapshot, historical
runs against past snapshots, runs against a house profile), each with its deals,
first deal seed and policy seed, all with the same optional exploration; then
`convert4` and `admit-policy` bound to the snapshot's checkpoint. The learner
stage is planned elsewhere. Nothing here is measured yet: it records and checks
exploration, it claims no strength.

### Encoder 10: the side of a target candidate (November 2026)

Encoder 10 is Encoder 7 with one signed value on target candidates: candidate slot
12, which no other question writes, holds `+1` on the side of the table the effect
wants, `-1` on the other, and `0` where the question has no side to read or the
candidate has none (a card in a graveyard or in exile, "no target"). The net sees who
controls a candidate and which spell is asking; on removal and helpful effects it had
not learnt to cross the two.

The reading is `baylee_engine::target_side`, the table the house takes its signs
from, carried to the chooser as `TargetingContext::side`, so conversion, `eval4` and a
live seat read the same value from the view. It is an input, never a label. No width
moves and no graph changes shape: `CAND_FEAT_WIDTH` stays 48, an older export reads
zero, and an Encoder 10 export with that column at zero plays as Encoder 7.

`--train-candidate-column 12` (with `--encoder-version 10 --encoder-warmstart-to10`)
starts that column from zero and trains nothing else. A candidate with the slot at
zero then gets no gradient and scores as the initial network does.

Effects outside the table (regenerate, life loss, mill, "can't block",
control and mana Auras, equip) read as `0`. So does a pump by a number that is not on
the card ("double target creature's power", "+X/+X, where X is the number of …"). The
house reads its sign since generation 40 (`target_side::effects_side`); the encoders
stay with `target_side::counted_side`, because a net that has learnt the slot learnt
it with `0` there. The next encoder can take the sign, with games that carry it. A
teammate on a separate turn reads as across the table.

In Two-Headed Giant the other head and its permanents read as friendly.
Both heads have the active flag on their shared turn. The single active
seat reference identifies the captain. The captain's combat decisions
consider creatures on both boards and damage to either head. Mana and
spell decisions stay with each player. These readings use the existing
feature widths. The observable view includes `active_partner` only during
shared turns, preserving prior observation hashes.

A seat's experience counters (`SeatView::experience`, view 118) are not a
feature yet; poison, energy and rad are. Neither are the Ring and completed
dungeons (`ring_temptations`, `ring_bearer`, `dungeons_completed`, view 118):
the seat slots that are still free have been zero in every game the shipped
nets learned from, so a value there would be noise to them. They belong into
the next encoder, with games that carry them.

### PR #410's questions in Encoders 4 and 7–9 (1 November 2026)

PR #410 added a card-type question, the foretell special action and cast,
and nonland naming. Each lands on a slot the encoders already had, so no
input, head, width or slot count moved and no checkpoint changes shape.
Encoder 6 (the v4 encoder) and Encoders 7–9 share one candidate builder
(`features4::encode_candidates4`, which `encode_candidates7_grouped` wraps),
so they answer each question the same way:

| Engine | Encoder 6 (v4) | Encoders 7, 8, 9 |
| --- | --- | --- |
| `LegalActions.foretellable`, answered `PlayerAction::Foretell { card }` | A Priority candidate per card, after the granted actions, marked as suspend is (`feat[3]`, cast family) with `feat[18] = 0.5` where suspend has 1.0, pointing at the card's hand row; the row's `entity_feat[27]` ("offered to cast") is set | The same candidates; the v7 state sets the same bit, `encode_candidates7` counts them, permanent grouping keys them (kind 9) |
| `CastModeKind::Foretell` (the later cast) | An alternative cost: cast-mode slot 28 (and 2 in the v3 `policy::mode_kind`); no extra rule reference (the structure catalog has no foretell entry) | The same |
| `Pending::ChooseCardType` | The subtype question: `PendingKind4::ChooseSubtype` (global 34), and kind 9 in the v3 `features::question`; one candidate per offered type in the engine's order, `feat[15]` and `feat[18] = index / 16` | The same |
| `Pending::ChooseCardName.excluded_types` | No candidate for a face with an excluded type: an excluded teacher name is unencodable (`unencoded_decisions`), and the policy cannot decode one | The same |
| `Pending::ChooseCardName.excluded_supertypes` | No candidate for a face with an excluded supertype, with the same teacher and decoder behavior as excluded types | The same |

The v3 policy leaves the card-type question to its fallback, as it does a
card name, and never foretells. Foretell is marked as suspend because it is
the same act (pay from the pool, exile from hand, cast on a later turn); the
card and the scalar tell the two apart, and a slot of its own would be one
no trained net has read. A pass with a foretell on offer keeps its full imitation weight
(`convert4::idle_pass`), and the tactical guards count a foretell offer where
they count a suspend offer. Like suspend, foretell is offered only once {2}
floats, and the tactical guard taps mana only for a sink it can see, so in
tactical mode the net foretells only with mana already floating; raw mode
has no such guard.

Ninjutsu needs an unblocked attacker. The engine can list the unpaid
activation in `LegalActions.unpaid_abilities` after blockers. That hint
is for planning. The ordinary activation candidate appears in
`LegalActions.abilities` once the pool can pay, including for commander
ninjutsu from the command zone. The tactical layer checks the offered
price and reachable colors for the cost of returning an unblocked attacker.
This keeps usable mana sources selectable even when the ability comes
from outside the battlefield. The player can still pass.

To diagnose a missed activation, replay the player's actions through
blockers and check which card is still available, the mana pool, untapped
sources and both lists above. Compare a separate replay that hands control
to the player at the same window with the mana sources untapped. A third
probe can stop just after payment to check the activation's candidate
index and decoded source. Score only the unassisted game as a solve.
Raw G3 puzzle runs bypass tactical choices. A change to mana planning
in tactical play leaves the raw model and its training labels unchanged.

Older encodings are byte for byte as they were:
`encoder_contract::pins` hashes everything the four encoders write on two
scripted games against digests taken before the change, and convert4 output
for 48 house-AI games with Encoders 7, 8 and 9 was identical before and after.
`encoder_contract::mechanics` plays each question on a real table through
each encoder (candidate, teacher target, decoding, the engine taking the
decoded answer), and `netplay4::policy::questions_tests` has both sampling
modes play the favoured answer with no house fallback.

**Votes.** The engine asks each ballot of Council's Judgment (CR 701.38a)
as `Pending::ChooseCards { prompt: ChoicePrompt::Vote, min: 1, max: 1 }`,
in turn order from the caster, and every ballot cast so far is public in
`PlayerView::ballots`. Every encoder reads the question as the ChooseCards
kind, one single-choice candidate per permanent (`feat[6]`), and a vote's
candidates also carry the tally: `feat[16]` the votes for that permanent,
`feat[17] = 1` (a vote), `feat[18]` the ballots cast (both `/ 8`).
Encoders 7–9 group identical permanents into one candidate; for a vote the
group key includes `feat[16]`, so a permanent that already has a vote
stays a candidate of its own. A teacher's ballot for it is then learned as
cast, and the net can vote with the caster instead of forcing a tie that
exiles both. Every other question writes 0 there, so no older encoding
moved. `encoder_contract::mechanics` plays a second ballot over two
identical Sol Rings through each encoder.

**Current objective (`LOSS_VERSION = 4`):** categorical cross-entropy and ordinary
Bernoulli BCE use symmetric class treatment and unit policy-head coefficients.
Earlier loss versions retained asymmetric behavior that their “calibrated” label
overstated. Explicit per-step/outcome weights still apply: this is weighted
imitation, not a guarantee of calibrated action probabilities or critic win
probabilities. Changing the loss version requires fresh `--init`, not resuming
an incompatible optimizer/objective. Re-evaluate source and candidate with the
same current validator before comparing their losses.

**Which number means what** (owner, 6.11.2026): a model's playing strength is
measured with the tactical layer, as `seat4` plays by default, and its learning
progress with `--raw-policy`. A report names which one it gives, and two numbers
compare only within one mode and one build. Tactical records stay out of
training: the layer is the house AI's reasoning, and the house AI is no teacher.

**Raw versus tactical provenance:** `PolicyMode4::Raw` uses unmodified neural
outputs and the sampling-version-2 constraints (`raw_neural_sampler2_v1`).
`Tactical`, the default, includes deterministic playtest heuristics and records
successful non-forced answers as House demonstrations
(`tactical_house_demonstrations_v1`), without neural behavior probabilities.
Raw mode records stochastic neural probabilities only at finite temperature
above 0.35 and for the menus the collection's contract certifies (the runbook's
"Record, replay and admit PPO data"): categorical menus under
`injective_categorical_menu_v1`, and under `injective_categorical_menu_exact_combat_v2`
also attackers' subsets and blockers' assignments whose every draw is its own
answer; under `injective_categorical_menu_exact_combat_mana_v3` (what `eval4`
collects under now) besides those the priority menus whose one alias is a
land's intrinsic mana beside its own indexed activation, with the probability
of the drawn index, which the sidecar names and the converter checks against
the recorded answer. Temperature zero is greedy and has no PPO behavior probability. Numbers,
payments, aliased menus, other subsets and pairs, and every block whose attackers'
counts can move a draw record none. A blocker draw that the attackers' stated
counts changed (menace: a lone blocker joined or withdrawn,
`sample_pairs_constrained`) shows why: its free bits describe the
draw, not the answer, and its exact probability would be a sum over every draw
the counts turn into it. Admission, the research cache and the research
collection accept such a row without one and count it as no actor
decision. Forced and fallback answers remain distinct.
Evaluation/collection records must preserve the mode and executable/model
identity. Historical tactical improvements and mislabeled tactical PPO samples
do not establish raw-policy learning or valid on-policy PPO data.

### Batched GPU inference and FP16 graphs

By default every `eval4` worker owns its sessions and runs one step per
call: eight workers held eight copies of each depth graph (9 GB on a 12 GB
card) and kept the GPU busy with small calls while the CPU idled.
`eval4 --inference-batch N` instead shares one copy of each graph
(`netplay4::BatchedNet4`): a thread per depth graph takes every step the
games queued while its previous call ran and pads them into one call of at
most N rows (and N×512 entity plus candidate tokens), grouping similar
sizes. Padding is the masking a single step already uses; rows never mix.
Batched runs are not bitwise reproducible (kernel choice depends on the
call's shapes); reports record the limits and call counts under
`inference_batch`, and batched record runs name `inference_batch_rows`.

`export_onnx4.py` writes the FP32 graphs and, in `MODEL/fp16`, an FP16 export
whose graphs compute in FP16 behind FP32 inputs and outputs, so the Rust ABI and
the recurrent memory handed between steps stay FP32 (`--precision float32` skips
it, `--precision float16 [--out DIR]` writes only it, in its own directory). Its
metadata says `"precision": "float16"`; the model identity carries it, and
collection contracts report it, so PPO admission keeps refusing anything but FP32
rollouts.

FP16 is the default for evaluation. `eval4 --precision auto`, the default, runs
`MODEL/fp16` for an evaluation on the GPU when that export exists, for the seat
under test and for a neural opponent alike; `--precision float32` keeps the model
as given, and `float16` fails when there is no export. A collection always keeps
FP32, and so does the CPU, where FP16 graphs gain nothing, so `ladder4` and the
seats are unchanged. The report keeps `--model` as asked for and says what ran under
`precision`; `phase_a4 table` refuses to pair two precisions unless told they are
exports of one net (`--exports`).

Measured on 31 October with arm a (paired `dev1024`, 16 workers for the
batched runs; `~/baylee-data/v6/eval/v6p-inference/`):

| Path | Wins | Wall time | VRAM |
| --- | ---: | ---: | ---: |
| FP32, one step per call, 8 workers | 354 | 991 s | 9.0 GB |
| FP32, `--inference-batch 32` | 354, every deal identical | 597 s | 1.4 GB |
| FP16, `--inference-batch 32` | 352 (2 better, 4 worse) | 392 s | 0.8 GB |

FP16 against FP32: −0.2 pp [−0.7, +0.3]. On real game states
(`netplay4::batch_tests`, ignored, run with `BAYLEE_TEST_MODEL=DIR` and
`BAYLEE_TEST_MODEL_FP16=DIR`) batched rows match single steps within
2.6e-5 and the FP16 export picks the FP32 top choice in all 267 menus. For
pure net games, FP16 throughput grows with workers until about 64
(`--threads 64 --inference-batch 64`: 3.7 games per second, about 18 rows
per call, 1.3 GB).

Measured on 7 November for B-refresh with plain tactics against `sharp`, 1024
deals each, one frozen runtime (`--threads 64 --inference-batch 96`):

| Deals | FP32 | FP16 | FP16 minus FP32 | Better/worse | Wall time | VRAM |
| --- | ---: | ---: | --- | --- | --- | --- |
| dev | 500 | 500 | 0.0 pp [−0.5, +0.5] | 3 / 3 | 595 → 268 s | 2.4 → 1.3 GB |
| fresh | 503 | 504 | +0.1 pp [−0.3, +0.5] | 3 / 2 | 543 → 234 s | 2.4 → 1.3 GB |
| both | 1003 | 1004 | +0.0 pp [−0.2, +0.4] | 6 / 5 | | |

What FP16 rollouts would do to PPO, measured the same night. `precision_gap4.py`
replays a recorded rollout through the frozen FP32 learner as
`prepare_policy_targets` does and reports the gap instead of refusing it; the ratio is
exp(learner − recorded), where PPO's first update starts. B-refresh, raw, T = 0.7,
against `sharp`, 512 games each:

| | FP32 rollouts | FP16 rollouts |
| --- | --- | --- |
| Choices | 104,951 | 104,262 |
| Mean log ratio | −6e-10 | −4e-6 |
| abs log ratio, mean / p99 / p99.9 / max | 3e-7 / 3e-6 / 1e-5 / 2e-4 | 9e-4 / .010 / .032 / .48 |
| Ratio range | .9999 to 1.0002 | .89 to 1.62 |
| Above the audit's .002 | 0 | 10.9 % |
| Outside the clip of ±.2 | 0 | 2 choices |

There is no bias, and subsets carry the widest gap (p99 .043) because their log
probability sums one term per card. The value output moves little: on 167,599 net
decisions, each run with its own memory, the K = 0 value differs by .0027 on average,
.011 at p99 and .145 at most (`phase_a4 value-gap`). So FP16 rollouts look safe for
PPO's ratio, but the parity audit would refuse every one of them, and widening its
maximum would stop it catching decoding bugs. Admission stays FP32 until the audit
becomes a bound on the distribution and one PPO update has run on FP16 rollouts.

### Card catalog compatibility

`--catalog-superset`, `--catalog-drift`

A structured export (v4, v5, relational v1/v2; `PlayerNet5` extends
`PlayerNet4`, and encoders 7, 8 and 9 differ only in entity and global
features) reads a card through two channels:

- its **DSL summary** (`entity_dsl`, `cand_dsl`), computed at run time from
  the card's current definition by the versioned Rust encoder; and
- its **rule-tree references** (`entity_rules`, `cand_rules`: `c/`, `i/`,
  `a/`, `alt/` keys of a card, `t/`, `ta/` of a token, `q/` of a reserved
  ability), looked up in the model's own `roots` and read as rows of
  `FrozenRules.table`. `export_onnx4.py` freezes that table from the
  catalog the model was trained on (`card_structure.json`, digest in
  `structure_sha256`); it is a constant of the ONNX graph.

There is no per-card id embedding in a v4/v5 graph. Node 0 is absence: the
frozen module masks it out (`ids != 0`), so a left-out reference and node 0
are the same input, and a card the encoder cannot identify (`UNKNOWN_CARD`)
produces no references at all. Rule references only feed the encoder:
answers are decoded from the run-time candidate menu, never from the
catalog.

By default a model loads only when this build compiles the same catalog,
digest for digest. The digest covers the DSL source hash, every operator,
every node and every root, so an added card, a rules fix or an edited DSL
comment refuses every older export. `card_structure4 --check-model DIR`
compares a model's catalog with this build's tree by tree, by tag *name*,
bytes and ordered children (node and tag ids are traversal positions and
move whenever anything is added), and prints what changed, what was added,
the new operators, and which cards drift would withdraw.

Add `--operator-coverage` to `--check-model DIR` to measure the reach of
new operators in this build's catalog. The `by_tag` counts include zero
for an operator no root uses. Each root counts once per tag, even for
repeated subtrees. Several faces or abilities on one card count as one
card. `any_new_tag` counts the union across operators, separating cards,
tokens and reserved abilities. This says nothing about how often a
training game encounters a rule. The strict comparison still fails when
a known rule changed or disappeared.

For the card stage add `--card-stage-labels FILE` with the matching
`card_structure4 --labels` output. This checks catalog identity and
completeness of the face index. Only the labeled `c/` roots contribute.
The split holds out all faces of cards whose index is divisible by
`--holdout-every` (default 10), as in `card_stage4.py`. The report lists
operators found in both parts, in just one or in neither. An operator
seen only in validation cannot learn from the training faces. Keep the
split fixed and measure actual gradients separately.

The report binds two lists of zero-based face rows to the exact label
file through `labels_sha256`. A row in `train_tag_faces` references at
least one new operator present in training. A row in
`validation_only_tag_faces` references a new operator seen only in
validation. These masks can overlap. A held-out face can change through
its shared operators even though its exclusive symbols are frozen.
Rows outside the first list must retain their embeddings after a
`new-tags` step on the same catalog.

Two additional row lists describe the affected training faces.
`train_single_card_tag_faces` selects faces with at least one new
operator found on only one distinct training card, even when that
card has several faces. `train_repeated_node_faces` selects faces
with at least two paths from the face root to the same interned node
carrying a new operator. Two different nodes with the same operator
do not establish subtree reuse. A face may meet both criteria.

**Superset** (`eval4 --catalog-superset`) accepts a newer catalog when every
root the model knows is in it with an identical tree. References the model
knows read the same row of its own table as in training, bit for bit.
References to roots only this build has (cards and tokens appended since)
are left out, so such a card reads as one whose rules the encoder cannot
see: no references, and still its public features and DSL summary. A key
neither catalog has is still an error. Where it holds, this is the rule to
use.

**Drift** (`eval4 --catalog-drift`: indices stable, structures may drift)
also accepts cards and tokens whose tree changed since the export, or which
lost or gained a root. The export cannot read a drifted card's new tree: its
table has no row for it, only the old tree's, which describes rules the card
no longer has. So drift withdraws the card whole. Every reference to it is
left out like an appended card's, and its DSL summary, computed from its
current rules, is all the model learns of its rules. A drifted entry cannot
break decoding; it can only make the model know less about that card. Drift
does not detect a reused index, which reads as a drifted card; the ledger is
append-only.

`run.json` and the summary name the binding (`catalog`): the policy, both
digests, `appended_cards`, `appended_tokens`, added roots, new operators,
`changed_roots`, and under drift every withdrawn card or token with its name.
The summary also counts `rule_refs_left_out`, how much the run read without
trees. Read such an evaluation with that caveat: it measures the export on
this build's rules, knowing the drifted and appended cards only by their
summaries.

Both flags are for evaluation only: `eval4` refuses them with any other
`--collection-purpose`. `convert4` re-encodes every record with this build's
whole catalog, so a probability recorded under another binding would belong
to another observation. A run that names `catalog` therefore never
certifies a policy-gradient dataset (`certified_run`), and an on-policy
source that names one is refused (`RunBinding::load`).

`v6s-selfimit/s1` against this branch (1 November 2026): of its 39,496 roots,
39,492 are unchanged, none are gone, 176 are new (51 cards and tokens
appended), and 4 changed: Mana Drain (card 623, `5c5bda190`) and Everybody
Lives! (card 26615, `522380714`), both rules fixes. The strict superset therefore refuses s1, and drift binds it with
those two withdrawn. The train-split decks never meet either card: the
measured runs left 0 references out. PR #410 drifts many more: about 67
former stubs implemented, hand-owned cards edited (Chrome Mox, Smokestack,
Oath of Druids, Fireblast, Dream Beavers, Cabal Therapy and others), and card
names changed by the new `excluded_types` field. After #410 only drift binds
an older export, and decks that play those cards are read without their
trees.

A field added to a rule type changes the tree of every card that holds one
unless the encoder writes it only where it says something (`build.rs`:
`FaceDef`'s later keywords, `third_targets`, `TargetReq.count_is_times_kicked`,
`TokenDef.words`, `ModalTriggered.choose`).
The d67bfbbf export (3 December) against main showed what happens otherwise:
23,755 of its 96,964 roots changed, 23,636 of them first at a `TargetReq`
that had gained `count_is_times_kicked` in every targeted ability
(`ed0ee8b1db`), so drift withdrew 10,876 cards and 43 tokens. Read with that
field left out where it is false, 133 roots of 90 cards still differ, all
rules changes (abilities added to cards that had none, effects rewritten).
Written only where it is set, the field moves only the cards whose targets
scale with kicking.
`a_plain_face_keeps_its_41_children` and
`a_plain_target_requirement_keeps_its_6_children` fail when a new field of
either type is written always; `a_plain_token_keeps_its_11_children` and
`a_modal_trigger_that_chooses_one_keeps_its_6_children` do so for tokens and
modal triggers (their two fields had withdrawn 4,400 cards of the 5 December
export on 24 December).

A model meant to *play* drifted or new cards needs a new export instead.
`refresh_structure4.py` rebinds the learned operator weights by name to a
refreshed catalog (`card_structure4 --out`, then `export_onnx4.py`, then the
regressions), so every card built from known operators gets its tree's
embedding from the same weights. It refuses operators the model never
learned unless `--allow-new-operators` initializes them from donors,
untrained. This build already uses 65 such operators (among them
`Effect::DelayedManaAtNextMain`, Mana Drain's fix), and #410's
`excluded_types` field adds more. So the refresh needs a fine-tuning phase
on the new catalog: replayed feature data converted against it, so the new
operators and the drifted cards' new trees are trained. Fresh memory and
optimizer, as `refresh_structure4.py` records.

Replaying LLM games recorded on an older build is where a rules change
shows: the replay audit refuses an input, or finds a different table, in
each game whose cards now play differently (47 of the 1,008 games of
`dataset-e7-v3a10` on the build after #410). An LLM-BC conversion publishes
only when every game converts, so a second conversion of the same runs
takes the first one's `rejected-games.json` as
`convert4 --llm-bc --llm-bc-skip-unreplayable <file>`: it leaves those
games out and records them, with their reasons and the list's digest, as
`llm_bc_skipped_unreplayable` in `meta.json`. Only replay-audit refusals
may be listed, and a list naming a game the runs lack is refused, so the
selection never depends on an outcome or goes stale silently.

Who answered decides too (the corpus rule, the ladder's clean rule; owner
and coordinator, 12 November). The collector admits a game on technical
grounds only, so a game whose model session broke is admitted with the
house answering that seat in its place (two Carbon games of segment 2, the
house at 82 % and 98 % of a seat). `convert4 --llm-bc` therefore leaves out
every game whose technical result says the house answered more than 5 %
(`llm_bc::house_share::MAX_HOUSE_SHARE_PERCENT`; exactly 5 % is kept) of
either seat's questions, house / (house + llm) of
`seats[s].transcript_answer_counts`, both seats with it, and every game that
does not say: before any game converts, by name and reason ("house answered
49 of 60 (81.7 %) of seat 1's questions, over 5 %"), in
`llm-refused-house-share.json` and in `meta.json` as
`llm_bc_refused_house_share` (the rule, the threshold, the games considered
and refused). The selection never reads an outcome, and no excluded list has
to be kept by hand; the admission check of each game (`LlmBc4::load`) holds
the same rule beside the teacher's identity.

Astra needs more evidence (20 November). A game with a `gpt-6.2-astra` seat
converts only with an independent provider audit, and a game without one may
not carry an audit. `astra_admission` (an example of `baylee-seat`, built with
`--features astra-admission`) replays
the attempt exactly, compares it with the public tape and the provider's own
log, and names per reply whether the executed input is the reply's direct
choice; `prepare_llm_bc4 --provider-audits <dir>` (one `<attempt>.json` each)
freezes the audit and the provider transcripts beside the collector's
artifacts. The conversion then weights an Astra label only where the audit
calls it direct, the menu left a choice, and the encoded target decodes to
exactly the executed action. Astra may play Astra at low or medium effort, or
Terra at low effort. An Astra-medium game binds both seats to medium effort.
In a mixed game `--llm-bc-focal-model <model>` publishes the complete
history of that model's one seat and records it in `meta.json`. The first
four games of this kind gave 107 direct labels in 4,182 frames.

`llm_collector4 self-hosted` collects such games with `--train-manifest`
(single-attempt waves on Constructed TRAIN decks, instead of the evaluation
plan), `--gateway-launcher` (a wrapper that starts the gateway) and
`--report-games` (how many games per wave may file reports).

A record names its loop policy, and every replay runs the engine it was
played on: projection and conversion build `NoLoopDetection` for
`LoopPolicy::Off` and `DetectLoops` for the other two.

#### Reading the cards a record played (`--rules-revision`)

A record also names its rules revision (`HouseRules::rules_revision`), and
its replay plays each card as that revision does: a card a fix for a later
revision changed is read from its copy in `baylee_cards::legacy`
(`r0_*`). The trainer reads the current definitions unless told otherwise,
so a revision-0 record of such a card replays the old card while the DSL
summary, the card tables and the rule tree show the new one, and
`card_structure4 --check-model` withdraws it. `convert4 --rules-revision N`
and `card_structure4 --rules-revision N` read every card as N plays it,
for the whole process (`baylee_train::card_revision`): observations,
`card_dsl.bin`, `card_dsl_back.bin`, `card_abilities.bin` and the catalog
with its labels. A record of another revision is refused by name ("rules
revision X differs from --rules-revision N"), and `meta.json` names the
revision. Without the flag nothing changes (owner, 08.12.2026: the training
data stays fully usable).

Measured on 08.12.2026 on the build PC over 15 sources (eval4 kits, the live export
of 06.12.2026, the bc-astra stagings): at `--rules-revision 0` every source
keeps the same games whole, cut and refused as without it. Without it, the
output equals the plain build byte for byte, `elapsed_secs` and the worker
assignment aside. `--check-model` frees Nurturing Pixie, Stature, Tetsuko
Umezawa and Thieves' Tools. For nets exported before 08.12.2026 (terra11,
link3, `90065dc5`) it withdraws one card more than their own catalog did,
Urza's Saga (`a/21519/0/2`, `c/21519/0`). That is the correct reading and
not a regression: those exports were made on a build that played the
06.12.2026 fix of Urza's Saga ungated at revision 0, which revision 0 now
plays as it was before. `v6s-league-r1-4eb` withdraws the same 1,306 cards
either way.

#### Bringing a model onto a new catalog, step by step

New cards keep arriving; this is the repeatable procedure, as run on
7 November for B-refresh (`~/baylee-data/v6/train/v6r-refresh-notes.md`).
`C` is the commit the cards landed in, `R` its runtime, `M` the model.

1. **One frozen runtime from one commit.** `git worktree add --detach
   runtime/src-C C`, build there (`cargo build --locked --release -p
   baylee-train-ops --bins`; `cargo build --locked --profile selfplay -p
   baylee-train --features onnx-cuda --bin eval4`; the same without the feature
   for `convert4 card_structure4`), copy every binary, `trajectory_cache4`
   included, and the ONNX provider libraries into `runtime/C`, write
   `SHA256SUMS`. `eval4` reads decks and engine sources from the checkout it
   was built in (`repo_root()`), so it is built in the frozen worktree, never
   in a working one. A runtime missing `trajectory_cache4`, or carrying an older
   `train_ops`, makes the trainer fall back to a checkout's `target/` build:
   on 7 November that build predated Encoder 10, and the refresh failed with
   "Unsupported encoder version" (the refusal now names the binary and the
   version).
2. **Decks outside the checkout.** `import_decks --imported-dir
   <data>/decks-<date>/imported --manifest-out <data>/decks-<date>/manifest.v4.json
   --rejected-out ... --report-out ...` with absolute paths: the manifest names
   the decks absolutely and no checkout changes. Check that `eval4` loads the
   number of decks the manifest's filters give: `accepted_deck_count`, and
   `manifest_skipped_decks` empty (builds before a6e029cfa skipped an
   unreadable deck without a word).
3. **What changed.** `card_structure4 --out <data>/structure-C.json` and
   `card_structure4 --check-model M`. Read `changed`, `new_tags` and
   `withdrawn_under_drift`. A change to nearly every card is an encoding
   change, not cards: on 7 November `FaceDef.madness` was written on every
   face and all 12,681 face roots drifted; `build.rs` writes a face field only
   where a card prints it, and `a_plain_face_keeps_its_41_children` fails
   until a new field joins that list. Count how many test decks hold a changed
   card: if few do, the test split cannot show whether the cards were learnt.
4. **Baseline.** The old export on the new runtime with `--catalog-drift`,
   raw (`--raw-policy`) and tactics (`--raw-policy --choice-guard tactical`),
   fixed deals and seeds, through `train_ops pipeline` with the GPU lock.
5. **Refresh.** Through a pipeline whose `PATH` starts with `R`:
   `refresh_structure4.py --model M --catalog <data>/structure-C.json --out
   <new dir> --allow-new-operators`, then `export_onnx4.py --precision
   float16`. `card_structure4 --check-model <export>` must hold with nothing
   changed; a smoke game, then the baseline's evaluations without drift,
   paired with `phase_a4 table --exports --root <dir> refresh-raw~base-raw
   refresh-tac~base-tac`.
6. **Data on the new catalog.** `convert4` always encodes against its own
   build's catalog. Convert the frozen LLM runs with `R/convert4
   --encoder-version <the model's> --llm-bc --include-passive-obs`; when games
   fail the replay audit, move the output aside and convert again with
   `--llm-bc-skip-unreplayable <failed>/rejected-games.json`. Make a new list
   for every build: on 5aed5359c 367 of 1,128 games failed (47 had on the build
   after #410). Own eval and self-play records of an older build do not
   replay; house choices, tactical records and v3/v5 games are never labels.
7. **Card stage** (`card_structure4 --labels`, then `card_stage4.py`): the
   rule encoder learns what each face is, costs and does, through linear
   probes. `--train new-tags` moves only operators the old model never had,
   so every other card keeps its embedding bit for bit; `--train encoder`
   moves the whole encoder with every unchanged root anchored to the old
   model's value. For `new-tags`, `--face-batch-size N` limits the active
   rule subtrees for each backward pass to those needed by N training
   faces. The default 0 keeps the full catalog. Each step still accumulates
   gradients from every training face before clipping once and updating
   once. Numeric heads weight each batch by its share of faces with that
   stat. Probe warm-up and measurement still use the full catalog. The
   checkpoint records a positive batch size in `card_stage.face_batch_size`.
   A card stage leaves the trunk as it was, so it cannot move
   play by itself; it is judged on the held-out probes, with play not worse,
   and its worth in play shows only through a fine-tune that starts from it.
8. **Game fine-tune** with fresh memory and optimizer: `train5.py --init
   <refreshed or card-stage dir>` on the converted data, either
   `--train-rules-only` (only the encoder learns, through the frozen trunk) or
   the whole net with `--anchor-l2` (L2 to the `--init` weights).
9. **Gate.** A step that changes play counts only when the paired lower bound
   against the baseline is above zero in raw or tactics and neither arm's upper
   bound is below zero, pooled over three seeds. Imitation metrics have
   improved while play got worse (−5.1 pp), so they never decide play.

Measured on 7 November (runtime 5aed5359c, 512 test deals against `sharp`,
B-refresh with drift as the baseline: 155 of 512 raw, 241 with tactics). After
the madness fix 27 rules had changed, and one test deck of 83 held such a card.
The refresh played every raw deal as the baseline did (+0.0 pp, tactics
−0.2 pp [−2.0, +1.6]). The card stage, `--train encoder`, three seeds, raised
the held-out probes from B-refresh's encoder (mana value .30 → .82–.91, power
.41 → .98, toughness .36 → .97, types F1 .72 → .90, effect families .16 →
.21–.23, keywords .02 → .04–.06) and left play where it was (raw +0.1 pp
[−1.6, +1.8], tactics +0.3 pp [−1.6, +2.2]): the encoder learns printed numbers
and types far better than what an effect does, and the trunk does not use
either until a fine-tune teaches it to.

The game fine-tune did not teach it to. On the 761 language-model games that
replay on this build (367 of 1,128 did not), 4,000 updates, three seeds each,
against the same baseline: the whole net from the refresh, anchored to it
(`--anchor-l2 0.1`), lost raw play (−4.4 pp [−7.6, −1.2], tactics −0.2 pp)
while its imitation of held-out language-model games improved, the third time
that pattern showed; the rule encoder alone (`--train-rules-only`, lr 1e-4)
kept play where it was (raw −1.4 pp [−4.2, +1.5], tactics +0.3 pp), and so did
the same from the card stage (raw −0.4 pp, tactics +0.2 pp). None passed the
gate. A model meant to learn new cards from games needs a signal that rewards
play, not imitation alone.

Two instruments came out of the same night. `eval4 --random-policy` seats a
player that answers uniformly among the offered answers (`policy::random_answer`,
seeded by the deal): against `sharp` on the same 512 deals it won 21 (4.1 %),
B-refresh 153 raw and 239 with tactics. `gamelog4 audit` counts, per decision
window, what the evaluated seat answered and how often a fresh `sharp` agent on
the same view would have answered the same: B-refresh passes 99.8 % of its
priority decisions in the opponent's turn and 100 % in its own combat, where
`sharp` acts in about a third, and never takes a mulligan; with tactics it
takes them (17 %) but still does not act at instant speed. A random seat wins
69 of the same 512 against B-refresh raw and 26 against B-refresh with tactics.

#### Does the net read a card or name it?

Two of a card's references name it rather than describe it: `i/<card>/<face>`,
a `CardIdentity` node whose bytes are the card's index, and the printed name, a
string leaf under `FaceDef.name` inside the rules tree `c/<card>/<face>`. Two
switches take each away, for a measurement only:

- `eval4 --leave-out-identity` leaves every `i/` reference of the seat under
  test out at bind time, as drift leaves out a withdrawn card's
  (`CatalogRead4`; the binding records `identity_left_out`).
- `export_onnx4.py --blind-card-names --out DIR` encodes the frozen rule table
  from the catalog with every face-name string emptied (same node ids and
  digest; `rule_table_ablation` in `model.onnx.json`). The table is a constant
  of the graph, so this half is an export, not an `eval4` switch. `eval4` loads
  such an export only with `--ablated-rule-table`; every other loader refuses it.

Both are refused outside an evaluation against the house. Measured on 8
November (B-refresh FP16 with drift, the 512 test deals, each arm paired with
the unchanged export on the same build, 153 raw and 239 with tactics):

| Left out | Raw | Tactics |
| --- | --- | --- |
| identity references | +2.7 pp [−0.8, +6.3] (35 better / 20 worse) | +0.2 pp [−3.3, +3.7] |
| printed names | +0.0 pp [−1.6, +1.6] (no game changed) | +0.0 pp [−1.8, +1.8] (1/1) |
| both | +2.7 pp [−0.8, +6.3] | −0.2 pp [−3.7, +3.1] |

The net plays no worse without either. On B-refresh's encoder, emptying the
names moves a card's rule row by a median 1.0 % of its length while two
different cards' rows lie 125 % apart, and the `i/` rows of two different cards
differ by only 4.7 %: the index, read through the shared byte table, nearly
collapses to one vector. Cards are told apart by their compiled rules.

### The tactician

Stage 1 (`eval4 --tactician-windows`)

A head that learns from game outcomes where the tactical layer earns most of its
+12.9 pp: declaring attackers, declaring blockers and choosing one target
(`netplay4::tactician`, owner's decision of 7 November; plan and every number
in `~/baylee-data/v6/train/v6r-refresh-notes.md`). It sits on the frozen trunk of
refreshed B-refresh (`r1`). The rules may propose answers to explore; outcomes
are its only target, and no tactical, house or teacher answer is a label.

**Answers.** At such a question the seat holds the net's raw greedy answer `N`,
the tactical layer's answer `R` on the same logits (as `--choice-guard tactical`
plays it, read on copies) and the *neighbors* of `N`: the legal answers one
change away (another target; one attacker in or out; one blocker unblocked or
onto another attacker). Every answer is a mask over the question's units, its
candidates or its blocker-attacker pairs.

**Collection** (`--tactician-explore ε --tactician-out DIR`): `N` with `1 − ε`,
`R` with `ε/3` when it differs, the rest spread over the neighbors; the played
answer's probability under the whole mixture is exact. Each decision is kept
(`tactician_records_v1`: `wNN.jsonl` with the deal's utility for the seat, and
`wNN.f32` with the embeddings, window codes and looks). These runs are
evaluations; their records train the tactician head and nothing else.

**Inputs.** `export_onnx4.py --embeddings` adds `state_emb` (the thought-through
global slot), `cand_emb` and `pair_emb` (each head's last hidden layer) to every
depth graph; the old outputs are the same ops. Per unit the head reads
`[state | unit | window code (16) | look (112)]`, and a null row with no unit.

**The look** is a one-step read of the other side's answers per unit. The engine
forked only at ordinary priority when this was built (combat declarations fork
since November 10; a target
mid-cast a `Continuation`), so it is computed: the expected castable
instant-speed cards in their hand by effect family, over a fixed prior of the
train-split decks conditioned only on what the seat sees (colours shown, open
mana, hand size), never on their real list; and view-only reads per unit (who
may block an attacker and what survives, who kills whom in a block, a target's
side, body, worth and protections, lives, open mana, visible lethal). It takes
the view and the prior, nothing else; a test deals the hidden cards again and
asserts the same belief.

**Training** (`tactician4.py`): one MLP, 2d + 128 → 1,408 → 1,408 → 1 (3.97 M
parameters at d = 640, four times the plain head); the played answer's advantage
is the null score plus the played units' scores, its target the utility minus
the net's value at the decision, weighted by min(1/μ, 10); every tenth table is
held out, and train and held-out loss are reported per epoch beside the zero
predictor's. **Play** (`--tactician DIR`): of `N`, `R` and the neighbors the head
plays the best, and leaves `N` only past the margin in `tactician.json`, chosen
on held-out decisions by a one-step importance estimate.

**Gates.** Against B-refresh (raw 153, tactics 239 of the 512 test deals), three
seeds pooled: the lower bound above zero in raw or tactics, no upper bound below
zero. A rule group goes only when "tactician, group off" against "tactics, group
on" has its lower bound above −1.5 pp and its point at or above −0.5 pp, pooled
over three seeds, on the test deals and on fresh ones.

Measured on 8 November (one frozen runtime, 5aed5359c's engine; references on
it: B-refresh 153 raw, 238 with tactics). Collection: 8 × 1,024 train deals in
29 minutes, half raw, half with tactics outside the windows, ε 0.25: 68,919
window decisions, 17,280 played away from the net's answer. The tactician costs
a median 0.12 ms per decision (at most 0.21), so no candidate cap is needed.
Three heads: held-out loss tracks training loss in every seed (no overfitting),
but the null row alone fits almost as well as the whole head (held-out MSE 0.164
against 0.162; 0.211 for predicting nothing): what is learnt is mostly the state
baseline, as the net's value is about 0.2 too optimistic. The heads leave the
net's answer in 3–8 % of the questions.

| Arm (three seeds pooled) | Test, 512 deals | Fresh, 1,536 deals |
| --- | --- | --- |
| tactician, raw elsewhere, against raw | +0.8 pp [−1.2, +2.9] | |
| tactician, tactics elsewhere, against tactics | −1.6 pp [−4.9, +1.7] | |
| at attacks only, against tactics | −1.8 pp [−4.8, +1.2] | |
| at blocks only | −1.2 pp [−3.8, +1.4] | |
| at single targets only | +1.2 pp [−1.0, +3.5] | +0.3 pp [−0.9, +1.5] |
| the raw net's own target there, against tactics | +1.4 pp [−1.0, +3.7] | +0.3 pp [−0.9, +1.4] |

The tactician does not pass its gate. At single targets the tactical layer's
part passes the test for dropping it, but the raw net's own targeting passes it
as well and the heads add nothing to it (+0.0 pp [−0.7, +0.7] on the fresh
deals): the layer earns nothing there, the head is not why.

### Deliberation over the answers (thinking revision 2)

Off by default; design, cost and the measurement plan are in
`docs/history/2026-12-30-proposals/baylee-ai-thinking.md`. The legacy thinking
steps move no answer (K = 0, 1, 4, 8 against K = 2 change the top answer in
1-2 % of r1's decisions): they never see a candidate and were never supervised
per step. `Config5.thinking_revision = 2` adds a block that runs after the
heads' first scores, over the 16 best answers: each step reads its previous
proposal, compares the answers, looks at the board again and corrects the
logits, and states a confidence in its top answer. Its correction starts at
zero, so a net with the block attached plays as its source until trained.

- Train: `train5.py --thinking-revision 2 --thinking-warmstart --init SOURCE
  --train-thinking-only --think-supervision --decision-chunk N` (N > 1; the
  per-step terms read the trace of deferred readouts). `--thinking-steps` is
  then the trunk's scratchpad depth and must be the source's; the block runs
  `--deliberation-steps`. `[think] right_by_step` in the log is the share of
  decisions each step answers as the target (step 0: the first proposal).
- Export: `export_onnx4.py` as before; a depth graph `model.kK.onnx` runs K
  deliberation steps and outputs `think_confidence` beside the five outputs.
- Play: `--thinking-steps K` picks the depth as before. `seat4` and `eval4`
  `--think-adaptive DEEP,THRESHOLD` think a decision through again at DEEP
  steps when the first pass states a confidence below THRESHOLD; a step costs
  under a millisecond on the CPU, so this is a measurement of the confidence,
  not a saving.
- Measure: `thinking_probe5.py` (what each step corrects and breaks,
  confidence calibration), `bench_thinking5.py` (latency per depth graph).

### G3 from G2-C (thinking revision 3)

G3 keeps the G2-C K2 scratchpad and observes each new view once. One
shared candidate block reads the initial candidate states, the encoded
board and the previous proposal. Each update receives the fraction of
the requested steps used and the budget divided by eleven. A learned
sigmoid gate scales each component of the change in the latent state.
The output correction starts at zero. The first 16 candidates are picked
once by the initial scores. Scalar and blocker-pair heads remain unchanged.

The four budgets are 3, 5, 7 and 11. K0 observes only. A shorter budget
has a different clock, so a K3 trace is not a prefix of K11. Export
produces exactly five graphs with the `deliberation_v2` confidence contract.
The Rust players validate the complete graph set and select the
requested graph directly. The default decision budget is 3. Older graphs
keep their existing depth mapping.

The first G3 checkpoint is a weights-only transfer of the accepted G2-C
round 1 checkpoint. Keep the original untouched and use separate outputs.
The transfer checks the input digest, copies the Terra-low pilot vector
onto the viewing seat as a fixed buffer, and discards the old PPO state.
Its weights still implement the source policy until trained.

```text
python3 tools/trainer/attach_thinking5.py --g3 --init G2_C_R1_DIR --out G3_INIT_DIR --source-sha256 5347cf2c50cc6e312f51178bae4054d806ab774327ca58d38b7a3e1195489a99
python3 tools/trainer/export_onnx4.py --model G3_INIT_DIR --out G3_FP32_DIR --precision float32
```

For the first supervised run use a separate training split and a held-out
split with the same Encoder11 rule catalog. Add the following to the
`train5.py` dataset, optimizer and output arguments.

```text
--init G3_INIT_DIR --encoder-version 11 --relational-revision 2 --d-model 640 --heads 10 --layers 18 --d-ff 2560 --activation-checkpointing --thinking-steps 2 --thinking-revision 3 --train-thinking-only --think-supervision --board-chunk 2 --decision-chunk 2 --loss-version 5 --loss-normalization unroll_per_head
```

The consumed batch number cycles through 3, 5, 7 and 11 with one budget
per batch. The saved cursor restores the phase. The scratchpad remains
at two. Per-step supervision uses the actual trace for each budget.
Validation selects by the three-step model to bound cost. Compare all
four depths separately in paired play before interpreting a strength
change. The trained-step field in the graph manifest describes the maximum
configured budget. It does not certify training or playing strength.

#### G3 on unfamiliar decks

Changing the shuffle seed tests a new deal. To test transfer, set aside the
deck lists before collecting any targets. Run `audit_unseen4` once per
candidate pool. Supply the actual previously seated decks, including
validation and parent training history, plus any pools reserved for fitting
or model selection. Each `--history` takes a deck_catalog4 export, an eval4
run.json or a v4 deck manifest. Only manifests use `--history-split`.

```text
audit_unseen4 --history parent.json --history pilot.json --history current.json --history-split train --candidates current.json --split test --near 0.8 --out test-audit
```

In `audit.json`, inspect the nearest neighbours by distinct cards and by
copies in the nonbasic main deck. Either similarity reaching the threshold,
a matching key or identical combined cards excludes the candidate. A v4
input yields a filtered `clean-manifest.json` in original order. A common
commander is reported separately. An older run with flattened cards cannot
establish commander identity. The result is relative to the supplied
history. A new combination of familiar cards may still be a familiar
strategy. Reserve entire archetypes separately when testing that claim.

Play the same matchups twice per seed with the model seats reversed. Match
the initial and trained weights on the same tables, opponent, search settings
and exact catalog. Report results per format and deck, including the
disagreements, failed games and uncertainty by paired table. Record prior
deck strength with independent house pilots. Keep test outcomes away from
selection, data collection and updates.

#### Blind puzzle evaluation

`puzzle4 --model G3_FP32_DIR --out NEW_DIR [--traces]` (feature
`onnx`) plays the 24 local Advent positions at depths 3, 5, 7 and 11.
Each attempt starts with a fresh greedy raw seat, an exact catalog, no
deck list and only the player's observations. Each result must agree
with a second play through the Advent verifier. Incomplete attempts are
errors, never losses. Read `report.json` for the model, graph calls and
per-position results. Compare the same doors across depths as paired
observations. Keep Advent and its private traces out of training.

With `--authored`, supply one file path per line on stdin. Sol writes
one position at a time after reviewing the preceding attempt. The runner
reads explicit positions, never generates puzzles or reads solution notes.
Each JSON object has a `name`, two starting life totals (`life`), a
solver `hand`, two lists of permanents (`board`), two basic land names
(`library`, twenty copies each), and a turn limit (`max_turns`). The
solver starts in first main against a fixed house opponent with an empty
hand. The turn limit is inclusive and must be between 1 and 100. Board
entries are permanent names only. This reader cannot set an opening combat
step, tapped or summoning-sick flags, counters, attachments or graveyards.
It rejects unknown fields. Omitting a required setup detail to make a file
parse would change the intended position. Check solvability by replaying
a win in a fresh session. Keep the private notes separate. Follow failures
with a simpler decision before combining it with other mechanics, then
check transfer on new cards.

For offline setup checks, run
`cargo run --locked -p baylee-train --bin puzzle_preset4 -- FILE`.
Use a JSON object with exactly five required fields. Set `format` to
`sol_scenario_v1`, `start_step` to `first_main` or `combat_begin`, and
`position` to the six-field object described above. Supply both
`starting_tapped` and `starting_summoning_sick` as arrays, empty when
unused. Each entry is an object such as `{"seat":0,"permanent":1}` for
the second entry of the first seat's original board. Both indices start
at zero. Within each list, order entries strictly by seat and then by
index. A permanent may occur in both lists. No actions precede the setup.

The tool validates the full preset and prints only its identity. Save
that JSON privately and pass `--expect IDENTITY_FILE` to require the
same format, step, SHA-256 of the original file bytes and SHA-256 of
the complete preset serialized with `serde_json::to_vec`. The default
check does not start a game, prove the first choice or admit training data.
For an authorized rules check on a cloud CPU, use
`puzzle_preset4 FILE --expect IDENTITY_FILE --opening`. Take the expected
identity from the independent assignment. This starts one fresh session
without answering anything and prints the identity, phase, step and
digests of the solver's view and question. It requires the solver's own
first priority, empty pools and stack, and exactly one command besides
passing. The engine offer, ungrouped Encoder 7 and Encoder 11 must agree
on the command and its visible source. The check supplies no outcome.

For Sol's curriculum, keep each block of 100 hand-authored positions in
ordered learning paths. Record the prerequisite, a replayed win and a
replayed loss per position outside the repository. Hold back whole paths
with different cards for transfer checks. Measure complete blind solves,
losses and incomplete trials separately, by stage and depth. Use the
results to choose the next block's prerequisites and difficulty. A longer
recorded solution can still admit a short alternative. The first target
is one frozen policy at one depth solving all 24 doors and both current
calendar positions. Never fit a policy on the calendar or its witnesses.

#### Checking Daily and Weekly offline

Use `puzzle4 --model G3_FP32_DIR --out NEW_DIR --calendar MANIFEST.json`.
Obtain a saved public Central `Response::Catalogue` and the operator's
matching private [challenge evidence](play/challenges.md#producing-and-retaining-stock).
Paths are relative to the manifest. Supply at least one of the two slots.
Use UTC Unix seconds for `at` to select the day and the week starting Monday.

```json
{
  "source": "catalogue",
  "at": 1798243200,
  "catalogue": "catalogue.json",
  "daily": {"id": "<daily UUIDv7>", "publication": "day/publication.json", "report": "day/report.json"},
  "weekly": {"id": "<weekly UUIDv7>", "publication": "week/publication.json", "report": "week/report.json"}
}
```

The public entry must be open and unwithdrawn with matching ID, description
and digest. For a local practice check use `"source": "local"`, omit
`catalogue` and supply the 64 lowercase hex digits of `Publication.digest`
as each ID. Local checks do not establish which task was published.
Both modes require the exact executor and certified Mana-AI. Use trusted
reports only. Legacy reports lack the publication digest. The runner
reads no solution records, writes no action traces, submits no attempts
and checks terminal results by replay. Keep the inputs and results private.

#### Training priority decisions in authored puzzles

For private Sol positions, run
`puzzle4 --model G3_FP32_DIR --out NEW_DIR --timing-pairs PAIRS.json`.
The manifest is a JSON array. Each entry has a `split` (`fit` or `dev`)
and three paths relative to the manifest. `position` names the authored
position, `win` and `loss` name arrays of solver actions. An optional
`additional_losses` array names further losing lines from that position.
By default both pair modes parse all starting positions with the same
first-main reader as `--authored` and check for duplicate presets before loading the
model, creating the output directory or opening any continuation. They
retain those presets in memory for replay in manifest order. Streaming
`--authored` still reads one path at a time.

Each line must replay to the claimed winner. Compare the winning line
with each losing line at the first differing action. That choice must
contrast passing priority with activating a mana ability. Require one
comparison at the initial decision, and both initial directions in each
split. For a held mana source, also supply a line that passes during
the last useful casting window. This tests when the solver should act.

The exporter replays each shared prefix with the observation cadence of
blind play. It captures the solver's view, recurrent state and legal menu
at depth 3. Only the player-visible history before the choice enters
the inputs. Duplicate presets, repeat comparisons at the same prefix
and identical neural inputs are rejected. Keep the solutions and the
Advent evaluation separate. Use fresh boards and different key cards
in development to check transfer.

For other decisions use
`puzzle4 --model G3_FP32_DIR --out NEW_DIR --choice-pairs PAIRS.json`
with the same manifest. A winning and a losing replay can first diverge
at any decision, including an activation, a spell, a target or a yes/no
answer. The exporter requires two distinct candidates in one single-choice
menu. It records forced, unsupported and ambiguous comparisons in
`skipped`, with the split, position digest, prefix length and reason.
Both splits need at least one usable comparison. Invalid replays still fail
the export. The `sol_choice_v1` rows identify the preferred and rejected
candidate and the decision kind. The contrast is evidence from two played
lines. It does not prove that the rejected move loses with every continuation.
Keep whole puzzles in one split across trials, including additional losses.

For separately admitted, phase-bound two-action openings only, pass
`--opening-bindings PINS.json` alongside `--choice-pairs`. Pin both files
in the trusted run manifest. The pins are a JSON array in the same order
as the pairs. Each item must contain exactly these fields.

| Fields | Source |
| --- | --- |
| `split`, `start_step` | Assigned role (`fit` or `dev`) and scheduled start (`first_main` or `combat_begin`) |
| `position_sha256`, `win_sha256`, `loss_sha256` | Original file digests from the accepted replay |
| `preset_sha256` | Serialized game preset shared by the opening and replay |
| `view_sha256`, `pending_sha256` | Initial observation and question digests from the matched opening proof |

After admission, the trusted Rust caller can use
[`opening_pins::project`](../crates/baylee-train-ops/src/opening_pins.rs)
to build this array. Pass the independently approved order and the matching
proofs in that order. Qualify IDs by registration across batches. Copy the
two outcome digests by field name from the pinned replay. The projection
checks the registration against the final slot, joins the offer and replay
by their respective input digests and requires matching observations at
the opening and divergence. It returns the whole array or an error.
Keep the approved order independent of the proof stream. Reordering both
inputs together or relabelling a trusted digest cannot be detected from
these fields alone.

Preserve all three replay files byte for byte, including the mandatory
`start_step` field in the position. Each pair has one losing line. The
exporter checks the role, position and reconstructed preset before loading
the model, and checks each continuation before using it. It requires the
first action to differ, a choice between passing and one other action at
the scheduled priority window, matching observation digests and the
corresponding step in the captured K3 inputs. A skipped decision fails
the bound export. Pins check consistency only. Admission, split independence
and the checks on unrestricted play remain separate requirements.
Report the number of skipped comparisons alongside the full blind results,
which include puzzles without a training label.

For independently admitted `sol_scenario_v1` starts, use
`puzzle4 --model G3_FP32_DIR --out NEW_DIR --choice-pairs PAIRS.json --scenario-bindings PINS.json`.
Keep both manifests independently pinned. Use
[`opening_pins::scenario::project`](../crates/baylee-train-ops/src/opening_pins/scenario.rs)
to check the version and complete preset against the approved order,
final slot, opening and replay, together with all the checks above.
Each pin has exactly two fields, `format` set to `sol_scenario_v1` and
`opening` containing the eight fields in the table. Use one format
throughout the batch. The older `--opening-bindings` accepts its original
inputs only. The new path never combines alternative commands.

The exporter checks every position and both continuation files for
every pair before starting a session. It then verifies each first
question and the two exact opening commands before loading G3.
Replay uses the same resolved preset and rechecks the continuation
digests before establishing the winners. Each accepted `sol_choice_v1`
row carries its `scenario_binding` outside the neural inputs. All
admission and independent evaluation requirements still apply.

For a choice between passing and casting, count every command at the
first priority window. An untapped mana source can add both an activation
and an announcement before payment, even if payment would fail. Inspect
the engine question and the ungrouped Encoder 7 menu as well as Encoder 11.
The [opening tests](../crates/baylee-train/src/bin/puzzle4/timing/opening/tests.rs)
exercise cost reductions and alternative payments with an empty mana pool.
They follow each cast through payment to the stack. A legal cast alone
cannot establish whether casting now or waiting wins.

Ordinary two-command openings keep `sol_choice_v1`. One decision can have
three commands when the only alternatives to passing are tapping the same
unmodified basic land directly or through its indexed mana ability. Rust
checks the source, payment, mana produced and observations. It follows
both commands along the submitted continuation and requires the engine
states, including their turn histories, to converge before accepting the
pair. This establishes equivalence along that line only.

An export with such a pair uses `sol_choice_tap_v2`. Each affected row
records the pass, direct and indexed candidate indices in `tap_alias`.
`tap_binding_sha256` binds the ordered aliases to the existing mana digest.
The trainer compares the higher tap logit with the pass logit once and
counts either tap as correct when tapping wins. The K3 check and KL loss
still use the original candidates. The mana penalty applies only to
the recorded command.

Run `python3 tools/trainer/train_puzzle5.py --init G3_DIR --pairs NEW_DIR/pairs.json --out NEW_TRIAL --device cuda --cycles 8 --lr 0.00005`
with the matching `trajectory_cache4` on PATH. The trainer checks the
checkpoint digest and depth-3 action against Rust, freezes the rest of
G3 and fits its deliberation block at depths 3, 5, 7 and 11. Only fit
positions contribute gradients. Each puzzle has equal total weight,
divided among its decisions. The optional `--trust-kl` coefficient
(default zero) penalizes divergence from the frozen policy over the full
menu at the same depth. The trial writes `delta.pt` and `report.json`.
The trainer reads single-decision `sol_timing_v1`, multi-decision
`sol_timing_v2` and `sol_choice_v1` exports. Count positions and decisions separately.
`accuracy` and `margin` average by position. `correct` and `count`
count individual decisions. Accuracy checks the top choice across
the full menu. Other actions such as casting before paying have no outcome label.
A winning and a losing continuation can also differ later in the game.

For each split and depth the trainer still evaluates one decision at a time.
It reads back finite flags, top indices and margins in three separate
columns for up to 32 decisions at once. This keeps indices integral.
The first nonfinite output in input order fails the evaluation. Position
weights are computed over the entire split, even for a position whose
decisions span two batches.

`report.json` records `fit_coverage` with the number of fit `decisions`,
`fixed_margins` and forward passes `reused_per_update`. A margin is fixed
when a full shortlist of legal actions strictly outranks every compared
action in the frozen proposal after clamping. This includes every tap in
a timing comparison. Cutoff ties stay in the fit. Menus with just two
legal choices always fit in the shortlist. A fit with only fixed margins
stops before the first update. Otherwise their loss terms and original
position weights stay in the objective. Full-menu KL still runs every
forward pass. Both K3 checks and the complete before and after evaluations
always use the model. The remaining comparisons can still have zero gradient.

To evaluate full puzzles locally, use the same `--init` and `--pairs`
with `--apply-delta NEW_TRIAL/delta.pt --out NEW_CANDIDATE`. This checks
both source digests and restores just the deliberation block into a
weights-only candidate. Export with `export_onnx4.py --model NEW_CANDIDATE
--out NEW_CANDIDATE/onnx --precision float32` and run the blind evaluation
above on both models. Include unseen cards and check for regressions
at every depth before drawing conclusions about solving ability.

#### Targeting an avoidable mana tap

For a paired ablation, add `--verify-mana-waste` to the Rust
`--choice-pairs` export. Use the same resulting file and starting checkpoint
for both fits. Add `--mana-penalty` to `train_puzzle5.py` only for the
treatment arm. The flag is off by default. A run requesting the penalty
fails if no verified tap can receive its gradient. Keep the two outputs
separate. Never sum previous deltas, mix checkpoint identities or train on
held-out groups, calendar tasks, diagnostic games or live records.

For new penalty fits use an export with `mana_binding_sha256`. The
exporter binds the checkpoint and ordered decisions to their position,
prefix, split, candidate indices, captured inputs and any mana charge.
The trainer checks the binding before loading the model, including on
the control arm when the field is present. It rejects duplicate inputs
even if their declared decision IDs differ. This detects accidental
edits such as moving a charge between two menus with the same indices.
It relies on a trusted exporter. Older unbound files remain readable
for comparisons and restoring existing deltas. A new penalty fit requires
a fresh verified export.

The `sol_expired_tap_v1` annotation is additional evidence on a fit row.
After capturing the inputs, the exporter follows the losing witness from
the exact divergence against a winning pass. It requires a voluntary,
ungrouped basic-land tap. Both the direct mana command and an indexed
activation can qualify. For an indexed activation the exact offered index
must identify the ordinary intrinsic tap with no grants. The exporter
replays the recorded command and labels only its own candidate. It never
transfers the observation to another entry for the same land.
Both paths require an empty pool, a single unit produced,
no payment opportunity, the recorded pass and an observed step change
with an empty pool. This proves expiry on the witnessed line. It cannot
establish that every continuation after the tap loses. Ambiguous cases
keep only their existing choice label.

An indivisible source that produces more than a useful payment needs
incurs no penalty, even if the remaining mana expires at the boundary.
For example, Sol Ring can produce two mana to pay a cost of one.

The cost is 0.002 per verified unit, capped at 0.02 per turn and 0.5 per
game. Even alternative branches from the same puzzle share those limits
in prefix order. The auxiliary loss multiplies the cost by the sigmoid
of the tap score minus the detached pass score, with the same position
weight as the ordinary pair loss. Only the tap gets a direct additional
gradient. Shared deliberation weights can still affect other decisions.
Count verified taps outside the frozen shortlist separately. Compare free
solves, useful payments and missed defenses at all four depths as well as
the incidence of waste. A lower auxiliary loss alone is insufficient.

#### Learning when to pass the stack

Run `priority4 --fit FIT_RECORDS --dev DEV_RECORDS --out NEW_REPORT.json`
on two disjoint raw, greedy Encoder11 training runs from the same model
and depth (`eval4 --distill-labels all` with measured search). The Rust
tool verifies the records, hashes and sidecars and skips incomplete,
capped, fallback or refused games. It fits on neural decisions only.
Each question class needs four agreeing examples on at least two seeds.
One contrary example in fitting disables its shortcut. The class uses
turn, controller, targets and kind. With a possible response it also
requires the same printed spell or ability. A tap that only produces mana
can be an alternative to passing. It does not prove a forced answer.

On development games the frozen table proposes passing the visible
stack or stopping before the first object it would leave to G3. Watch
the stack on both seats' actions. Interrupt on growth, replacement,
loss of the mark, arrival at the mark, or payment. Reconsider the actual
offers at each priority. Only an eligible `MayDo` with a known ability
and an earlier matching answer this turn can get a repeated yes or no.

These are **offline predictions**. The recorded action always plays.
Count disagreements separately, including the first response a shortcut
would have missed. Compare the number of proposals with neural choices,
not all frames. A policy hit saves no recurrent observation. The table
measures agreement with a seat that can itself make mistakes. Before
using shortcuts in play, measure actual latency and game outcomes on
fresh paired games with long stacks and interventions. Keep automated
answers out of neural labels and log probabilities. Never treat a
learned pass as a forced action.

#### Learning from two completed continuations

Use two disjoint pools within the **training** split for fitting and
development validation. The separate final benchmark stays sealed. In
each pool collect fresh raw-policy games. At a priority decision where
the tactical layer suggests another legal answer, the model plays its
own choice. In the background, the engine compares both answers in the
same sampled worlds. Hidden cards are sampled from the player's information.
The net plays all seats in each continuation, each from its own view.

```text
eval4 --model G3_FP32_DIR --thinking-steps 3 --shape constructed --decks-manifest POOL --deck-split train --generated 0 --against sharp --no-baseline --seats 2 --deals DEALS --first-seed FIRST --raw-policy --temperature 0 --distill-labels all --search 2,4,512 --search-fair --search-neural-opponent --search-house-free --search-select measure --search-rival distill --search-until-game-over --search-min-turn 6 --search-max-decisions-per-game 2 --record-out RECORDS --out SUMMARY
convert4 --runs FIT_RECORDS --val-runs DEV_RECORDS --train-manifest COMBINED_TRAIN_MANIFEST --out DATA --encoder-version 11 --bundle-distill --include-passive-obs --g3-outcomes
```

Use separate seed ranges. `convert4` writes `g3_terminal_pairs_v1` in
the probe header and dataset metadata. Each selected pair has at least
four worlds, every continuation reached a result, and none used a house
answer. The even and odd worlds must both favour the same move, and
the absolute mean difference must exceed one standard error. These are
filters for a training signal. They do not establish playing strength.
The full histories remain intact, with rejection counts in the sidecar.

For `train5.py` keep `--train-thinking-only`, omit `--think-supervision`
and add the following options to the G3 recipe.

```text
--distill-bundle --distill-kinds 0 --distill-advantage pairwise --distill-advantage-min-worlds 4 --checkpoint-selection distill_advantage
```

Only the final scores at that batch's budget receive the pairwise loss.
The target moves toward whichever choice did better. The KL on the other
decisions and the pairwise reference both use the frozen starting G3 at
the same budget, even for an already trained block. Validation compares
both networks at three steps and requires examples favouring each side.
This first experiment covers priority decisions with a tactical alternative.
The existing candidate shortlist and the unchanged scalar and blocker heads
still limit which mistakes the block can correct.

### Grouped decode at priority (`--grouped-decode`)

Off by default, in `seat4` and `eval4` (`netplay4::grouped`, contract
`grouped_decode_v1`). At the first tap of a cast the net often puts most of
its probability on acting, split across near-equal taps, while the single pass
stays its top answer. With the flag, a priority question that offers both is
read as two groups by the coarse classes of `crate::coarse_class`
(`coarse_class_v1`, the one definition the converter's class files use too):
pass (`PassPriority`, `CancelCast`) and act (tap, cast, activate, land,
other). The group with the larger summed probability wins (softmax at the
sampling temperature; at temperature 0 the plain softmax; a tie keeps the top
answer's group) and the answer is the best candidate inside it. The losing
group leaves the menu's logits where that decides the answer: when the greedy
answer changes, and always when the answer is sampled. The tactical layer, if
on, then reads those logits. Every other question is untouched.

An answer the grouping decided carries no behaviour probability
(`has_logprob = false`), and `eval4` refuses the flag for collection. The run
summary's `grouped_decode` (and each deal's) counts the priority questions with
both groups, the answers changed, and of those pass to act and act to pass; a
journal's menu carries the two masses. Whether it helps play is unmeasured.

### The tactician, stage S1

`eval4 --tactician-imitate`, `tactician_head_v2`

The owner's decision of 10 November: a separately trained tactician that in the
end plays alone, trunk and tactician, no rule. Its bootstrap, and only its
bootstrap, imitates the tactical layer at the windows (attack, block, single
target); the trunk and every other training are unchanged. At play it builds the
answer itself (`netplay4::tactician::{imitate, build, net}`). The owner's
decision of the same evening: priority goes into the net's own policy head by
DAgger, not into the tactician; the look stays an input that reads and decides
nothing. Mulligan and other instant-speed windows are not built.

**Collection, the layer plays** (`--tactician-imitate ε --tactician-out DIR`,
with `--raw-policy --choice-guard tactical --tactics-rules …`, against `sharp`
or a self-play copy of the seat, `--opponent-role self-play`, whose windows are
kept too). The layer answers first; at a window its answer `R` is the label. The
seat plays `R` with probability `1 − ε`, `N` with `ε/3` when it differs, the rest
of `ε` spread over the neighbors of `R`; the played answer's probability under
the mixture is exact. With ε = 0 the games are the layer's own, decision for
decision. Train decks only.

**Collection, the student plays** (DAgger: `--tactician DIR --tactician-relabel
GROUPS --tactician-out DIR`): a `tactician_head_v2` net plays its windows, and
the layer's answer under `GROUPS`, read on copies at the same view and logits,
is the label; nothing of the layer is played there (elsewhere the arm's own
policy plays). A test holds that this read equals what the layer with those
groups plays.

**Records** (`tactician_imitation_v1`): a stage-1 line with `label: "rules"`,
`rows_read_rules: false` and `groups` (each unit's attacker or blocker; one
group at a target) beside the blob of the state, the units' embeddings and the
rows' tails. The tails never carry `R`: window-code columns 5 and 11 stay zero.

**Priority records** (`--tactician-windows priority`, never part of `all`):
every priority decision of the recorded seat (cast, pass, play a land, activate,
tap for mana, pay) is kept like a window, with the net's logits over the
candidates, `N`, `R`, `fired`, the state and each candidate's embedding. The look
of a priority row (columns 76–99) reads the candidate action: its kind, whether
it is instant speed and on the other side's turn, whether it can be cast now
(`legal.castable` or `payable`), what is on the stack, the body of the object it
names. Stage S1 rows carry the trivial facts in look columns 100–111 (whose
turn, stack, untapped mana on both sides, hands, step, paying, turn). "Instant
speed" reads the instant type; flash is not visible on a hand card.
`tools/trainer/probe_priority.py` fits the set transformer on four feature
sets on one read of the records: logits and facts; plus the embeddings; plus
the look; the look without the prior's castable instants (columns 0–24). It
reports exact top-1 at `N ≠ R` on held-out tables per set, per decision kind
(pass, spend, cast, instant on their turn, pay, mana, activate, land) and per
rule group that fired.

**Whole-net distillation** (`bundle_distillation_v1`). `eval4 --distill-labels
GROUPS` (with `--record-out`, temperature 0, against `sharp` or a self-play
copy) labels every answer the policy gives: `N`, and `R` under `GROUPS` read on
copies at the same view and logits exactly as `--choice-guard tactical
--tactics-rules GROUPS` plays it, with the groups that changed it, the menu the
targets index and the answer executed (`netplay4::distill`). Covered: priority,
the other single choices (targets, modes), subsets (attackers, several targets,
cards), pairs (blockers) and numbers; forced answers, fallbacks and trigger
orders carry none. The labels go to `games.jsonl` as `distill_sidecar`, one
entry per `rollout_sidecar` step. Whoever plays: the layer, or the net as the
student (DAgger: `--raw-policy` and no guard; `R` is never played). A test
holds, at every kind of decision, that the copy read is what the layer plays.
`convert4 --bundle-distill --include-passive-obs` reads only runs whose
`run.json` declares the contract (every other conversion and reader refuses
it): at each labelled decision of the recorded seats it checks the seat, the
menu and the executed answer against the record, makes `R` the policy target
(`single_idx`, `multi_mask`, `free_mask`, `scalar_norm`) at weight 1 and keeps
beside it what a trainer selects and weights by; every other decision frame
keeps its place at weight 0, and the value targets are the outcomes. Each
priority label names its subtype, the probe's decision kinds by the same rule
(`DistillSubtype4::of`): `pay` (a cost owed), `pass` (`R` passes),
`instant_their_turn` (`R` casts or activates in the other side's turn), `spend`
(`R` casts or activates in its own turn where `N` passes), else by `R`'s action
`cast`, `activate`, `mana`, `land`, `other`. A single-choice target question
(pending kind 8, `ChooseTargets`) is `target` where `side` or `aim` changed
`R` (a counterspell or removal aimed at its own side or a lesser object;
`DistillSubtype4::of_single`), and has no subtype otherwise; subsets, pairs and
numbers have none. Round 0 distils `--distill-kinds 0,8 --distill-subtypes
cast,pass,instant_their_turn,spend,target` to `R`. The dataset's JSON steps,
`bundle-distill/game-NNNNNN.jsonl` (a header, one line per labelled frame, a
`completed` footer), hold per frame `game_id`, `seat`, `step_cursor`,
`label_kind`, `n_ne_r`, `net_answer` (`N`), `distill_subtype` (where there is one)
and `fired` (the groups that changed `R`). In the BST4, flags bit 7 is `N ≠ R`
(clear of bits 0–2 and the RL branch's 3–6 and 8–15), and every decision frame
of a recorded seat ends, after its free mask, in a 16-byte block: `BDX1`, the
subtype's code as a byte (255: none, at another kind of label and at a
fallback, which keeps weight 0), three zero bytes, and a little-endian `u64`
mask of the groups that fired. `meta.json`'s `bundle_distillation` (version 2)
names the codes (`subtypes`: cast, pass, instant_their_turn, spend, pay, mana,
activate, land, other, target) and the bits (`groups`, the layer's 20 groups in its
table order), with the counts by kind, by subtype and at `N ≠ R` by group,
and each JSON steps file's SHA-256 is beside it. A game that does not bind, a
label whose subtype is not the one its kind, question and groups give it (a
priority label recorded before subtypes) or a group with no bit fails the
conversion. `--train-manifest` (required) names the deck manifest: a run any of
whose `run.json` decks (every deck its tables are taken from) the manifest
puts outside the train split, or does not list, is refused with the deck and
its split; `meta.json` keeps the manifest, its SHA-256 and the count of decks,
all train. The readers that check a frame's length
(`trajectory::packing`, behind `trajectory_cache4`) admit exactly one valid
block and nothing else; the Python readers take the masks at the payload's end
(`trajectory_store4.bst4_payload_end`, `bst4_distill_block`). `eval4
--deck-weights FILE` (a JSON object of manifest deck id to a whole weight)
plays each selected deck as often as its weight, the copies in rounds through
the deck list, and records the weights in `run.json`. In self-play the same
net sits in both chairs: at temperature 0 the two deals of a table (the focal
seat swapped) are one game, and with both seats labelled each would be
trained twice, so a self-play collection plays one deal per table (`--deals
2N --only-deals` the even deals: N distinct games). In the CPU smoke of 10
November (2 deals with the layer playing, 2 DAgger deals against `sharp`, 2 in
self-play) every one of 1,545 labels bound; 289 had `N ≠ R` (245 at priority,
mostly without a group firing: the layer's own reads), the layer played `R` at
every labelled step and the student `N`, never `R`; with the flags off the game
records are the same as before.

**House-teacher distillation** (`house_distillation_v1`). `eval4
--distill-teacher house:<level>` labels the same decisions with a fair house
level's answer `H` in `R`'s place: at every decision of a net seat, before the
net answers, `Session::teacher_answer` (gamehost, `session/teacher.rs`) asks a
`Teacher` holding the agent a house chair of the table would hold (the level,
the sides, `policy_seed(game id, seat)`; never the deal's seed) what it
answers the seat's question with, from the seat's own view and deck; where
the level has a foresight tier, its search runs as a chair's does (priority
with nothing begun, attackers, blockers; the chosen target where the seat then
cast that spell), always dealing the hidden cards from the seat's public
prior, and in the teacher's own counts, so the table's searches and pending
targets stay its own. A level that peeks is refused, and so is any run that
is not a raw temperature-0 collection on train decks (`--decks-manifest`,
`--deck-split train`, `--generated 0`). `H` is handed to the net
(`Distill4::give`), which encodes it against its own menu as a
behaviour-cloning teacher's answer and labels as above with no group fired;
an `H` the menu cannot hold leaves the decision unlabelled and is counted.
The net's own answer is played. Tests hold that a teacher answers the same
whatever is hidden, that one holding a chair's agent answers each question as
that chair with foresight did, and that at every kind of decision the label is
`H` with `N` the answer played. `run.json`'s `distill` block names the
contract and the `teacher` (level, profile, generation, foresight budget,
fair); `games.jsonl` keeps per game `house_teacher`: answers by how they were
found (heuristic, kept, replaced, refused, planned), labels by kind with `N ≠
H`, the teacher's wall time (in all and per label; the searches' p50, p95 and
worst), and `H`'s own answers at priority by coarse class, with nothing owed
and paying, with its pass share and chain-start share (tap, cast, activate)
at a free priority, and beside it at the same free priorities (`at_free`) the
answer the seat played and `N` (at a forced step the one answer there was),
so behaviour, `N` and `H` are compared at the same states; the run's summary
sums them (`house_teacher`). `convert4 --bundle-distill` admits either
contract, one per dataset (and one teacher): `bundle_distillation.contract`
and `.teacher` name them, and the JSON steps' header carries the contract;
every other reader refuses both. The coarse-class sidecar's version 2 adds
`coarse-classes.played.bin`, one 8-byte row per index row: the record's
(played) candidate and its class, and whether the priority was free (no cost
owed), so a trainer reads the played answer at labelled frames. In the CPU
smoke of 11 November (r1 with the bundle and raw r1 against `sharp-2026-11`,
two train deals each, taught by `house:expert`) every step the net answered
was labelled, forced steps were not, and nothing was unencodable: 1,003 labels
(940 priority, 18 single, 36 subset, 9 scalar), 234 with `N ≠ H` (212 at
priority, 78 of those the same intent by other mechanics: another mana
source, or tapping first where the other casts). The teacher cost 8–13 CPU
seconds a game (0.04–0.05 a label; a search 175–180 ms at the median, under
0.5 s at worst, 44–69 searches a game, 3–4 % refused), and the game records
with and without it were byte for byte the same.

**Search-advantage labels** (`search_advantage_v1`, `convert4
--search-advantage`). A fork-search run (`eval4 --search … --record-out`)
keeps every searched decision's worlds (`search_events`); the student learns
the search's fork advantages with their uncertainty, not its top-1 choice
(coordinator, 12 November). At each searched priority root of a recorded seat
the replay keeps, beside the frame, the root's payable menu: the frame's own
menu and after it the spells the planner pays for (`netplay4::PayableMenu4`,
the one builder of the student's second pass at roots). Each search candidate
takes an item of that menu (`search_labels::macro_items`: a planned cast its
added "cast X" item, everything else its own item as the encoder groups it),
and the sidecar `search-advantage/` keeps per root the policy's own item, the
search's choice over its four worlds and on worlds {0, 2} and {1, 3}
(`search_labels::halves`, margin 0.03), and per item the advantage over the
policy's own answer with its paired standard error (`search_labels::paired`;
NaN where no candidate took it; 0 and 0 at the policy's own), whether it was
searched, whether the payable menu added it, and its coarse class. Each
labelled root has a twin in the split `search-advantage-menus/` under the
root's own key, its frame again with the payable menu and the recorded answer
at its own index, ending in the 16-byte block BSA1 (kind 1, the root cursor):
a frame of that split ends in the block and a frame of no other split does, or
no cache is built. `trajectory_cache4 build --split search-advantage-menus`
caches the shards `meta.json` lists (a build that names no `--shard` takes all
of them; a dataset without the split is refused). Every frame of the dataset
keeps policy weight 0, so no answer the search played becomes a policy target.

Only fair searches are read (`--search-fair`: the run's `search.decks` is the
public prior's), so no label knows a list the seat does not, and every run of
a dataset was played with one `search`; a run for numbers only is refused. A
root is labelled only where its event was accepted, none of its rollouts was
stopped, its game had no fallback or refused answer, its own answer has a root
kind, it has two worlds or more and every candidate maps to an item of its own;
every other root is counted by its reason. An answer the table refused has no
record input (`not_accepted`); a priority answer the sidecar has no kind for (a
suspend, a foretell, a granted action) is `no_root_kind`, since the trainer
reads no rows together whose headers name other kinds; a single world has no
standard error (`one_world`); an answer the search tried at two targets takes
one item twice (`target_variants`, beside `shared_item`); a root the replay
gave no frame for is `no_frame`. `intents.bin` says what a bare tap at a root
was for: the spell every world that plays the chain out names, else the one the
record's chain cast, colours answered on the way; arm V takes the tap and that
cast as one answer.

Records of the fork-search runtimes before 445a4e276 (the count boundary)
convert with one converter, c42/shared up to 253beb52b with the house-teacher
line, after its frames were shown to be byte for byte those of the collection's
own convert4; the meta names the collection's build, the converter's and that
check, the whole `search` of each run, and the SHA-256 of every file of the
sidecar (`files_sha256`).

**Afterstates** (`search_afterstate_v1`, `convert4 --search-advantage
--search-afterstates`, encoder 10). For a head that judges an answer by the
position it leads to, each searched candidate of a labelled root also gets the
seat's observation of the table right after it: the replay's table is forked
with the seat's public prior (no real hidden card is in the fork), the
candidate is played as the search played it, a planned cast by the planner's
taps and a target variant on to its target, and the capture stops at the next
question (`baylee_train::convert4::afterstates`). It is made in two forks dealt
from two seeds and kept only where the fork's frame of the root is the
replay's, both forks give the same frame, neither fork showed the seat a card
it dealt (in a view or a reveal), and neither drew from its random stream (a
coin, a die, a choice at random; a shuffle draws too and is refused with them).
The last two are checked and not left to the frames, because two deals hold the
same card, and two coins fall alike, now and then. An event that only moves a
hidden card, an opponent's draw, shows none and is kept; what reads a hidden
card without showing it is caught where the two deals make the frames differ,
and only there. A row's `stop` code says why an afterstate is not kept. The
frames are the split `search-afterstate-frames` (observation frames, policy
weight 0, cursor `8 * root cursor + candidate`, so a run that searched more
than eight candidates is refused); the rows are the sidecar
`search-afterstates/` (`bin/convert4/afterstates.rs` has the layout), whose
files' digests `meta.json` names as it does the labels'. The trainer's arm V
(`training4/afterstate.py`) captures r1's value of each afterstate, fits V0 (a
small head, r1 frozen) or V1 (a tower of r1's upper layers) to the measured
advantages, and `decide` reads the report half once, under the
pre-registration, for fits of exactly these afterstate files: it never
overwrites a decision, and names the stages it left out because they have no
outputs. A frame's rule references are node ids of its dataset's card catalog
(`card_structure.json`), so the rows' dataset, the afterstate dataset and the
net must share one `structure_sha256`; captures and towers refuse any other.
Convert a dataset and its afterstates with one converter build.

**Probing the layer's answers** (`distill_probe_v1`, "learn from the
wheels"). Imitating `R` everywhere taught the raw net the layer's holds
without the follow-through that makes them pay (round 0). A probe measures
instead, on the net's own play, what `R` is worth beside `N` where they
differ: `eval4 --raw-policy --distill-labels GROUPS --search 2,P,H
--search-fair --search-turns T --search-house-free --search-select measure
--search-rival distill`. `--search-select measure` (`Selection4::Measure`)
plays the policy's own answer with its own provenance and only reports the
worlds, so the game and its record are the unsearched ones (the run's
`search` metadata says `played`/`provenance`). `--search-rival distill`
(`Rival4::Distill`) makes a root's one other candidate the layer's answer
from the same decision's label (`SearchPlayer4::rival_answer`, its menu
entry as the policy ranked it): roots are priority decisions in any phase
(end steps and upkeeps included, where instants answer) where `R ≠ N`,
nothing is owed and the two are not both mana abilities (counted as
`no_rival` and `mana_only`; an `R` the ranking does not hold as
`no_alternative`). The rollouts play on with the raw net, so `R` is credited
only where it pays given the net's own follow-through. The labeller is
taken out while the worlds play (no rollout labels a decision or replaces
the root's label), and the probed decision's label keeps the worlds as its
`probe` (`DistillProbe4`: `[N, R]` per world, how each rollout ended, both
menu entries, rollouts and house answers). `eval4` admits `--distill-labels`
beside `--search` only as this probe: fair worlds, two candidates, measure,
no targets, combat roots, macros, stall guard, choice guard or tactics
rules; `run.json`'s `distill.probe` names the contract.
`convert4 --bundle-distill` admits a searched run only when its search is
such a fair measurement, rejects a game whose probe does not belong to its
label (a priority `N ≠ R` decision, `N`'s and `R`'s own menu entries, a finite
score and an end per world), keeps each probe whole in the JSON steps line, and
writes the probe sidecar `bundle-distill/probe.index.bin` + `probe.json`
(`bin/convert4/probes.rs`): one 56-byte row per probed frame keyed by
(game, seat, cursor) like the coarse classes, with `N`'s and `R`'s menu
entries, the fired groups, `R`'s mean fork advantage over `N` and its
standard error over the worlds, each half's mean, both mean scores and the
rollouts that ended the game or stopped short; the header tallies the rows
by subtype and group (`R` ahead: mean − se > 0; `N` ahead: mean + se < 0).
`fork_advantage4 --distill --games …` reads the probes from the labels and
reports, for all probes, the clean games, and by subtype, rule group
(`none` for the layer's own reading), the kinds of `R` and `N` and how the
rollouts ended: the mean advantage and the share `R` ahead less the share
`N` ahead per 100 probes with standard errors by game, and, of the probes
where both halves of the worlds lean one way or the other (`halves_lean`),
how often they lean the same way. A half whose mean is zero leans neither way
and is no disagreement. In a run played with `--search-until-game-over`, which
the `run.json` beside the games says, a rollout that ended at its horizon is
censored and counted apart (`some_rollout_censored_at_the_horizon`); elsewhere
the horizon is an end like the others. A probe has no choice to make, so
`--margin` is refused there. The report is `distill_probe_report_v2`.
The trainer learns from the probes with `--distill-bundle --distill-kinds 0
--distill-advantage pairwise --checkpoint-selection distill_advantage`
(`training4/distill_probe.py`; `--distill-advantage-beta` 0.05,
`-clip` 3, `-weight` 1, `-min-worlds` 2). At a probed frame the loss is a
pairwise logistic on `R` against `N`, `z_s = s[R] − s[N]`, toward
`q = σ(z_r1 + clamp(mean / β, ±clip))` (`bce_adv_pairwise`): a mean above
zero moves the student toward `R`, one below toward its own `N`, and a mean
of zero with the student at r1 moves nothing. There is no cross-entropy to
`R` anywhere else: unprobed `N ≠ R` frames keep only the KL to r1
(`kl_adv_unprobed`), pooled with the `N = R` frames, and every other kind
keeps its KL. A probed row weighs the same however many share its batch: the
term is the batch's sum over its probed rows divided by a constant of the run,
the training split's usable probes per training batch (at least 1), where it
was the batch's mean until 25 November (a row alone in its batch weighed thirty
times one of thirty); the run's identity names the rule (`row_weight`,
`constant_v2`) and the number. The reported `bce_adv_pairwise` is the rows' mean
either way, and `--distill-advantage-weight` keeps its meaning: over an epoch
the term is that mean where a batch holds a probe or more on average.
The sidecar is joined by (game, seat, cursor) and checked against the frame:
`R` is its target, `N` is on the menu, unmasked, not `R`, and the recorded `N`
where the dataset has the coarse-class sidecar (`coarse_n_idx`; the frame alone
does not hold `N`; the two sidecars are compared as a run loads them, of any
bundle run and of the audit), and the subtype, the fired groups and the `N ≠ R` flag are
the frame's. The file is checked against `meta.json` (rows, contract, SHA-256),
and the run's identity names the digests of the training and of the validation
probes. Validation reports where `R` is ahead (mean − se > 0) the student's and
r1's top-1 agreement with `R` (`val_adv_r_ahead_top1_r`, `_r1`), where `N` is
ahead their agreement with `N` (`val_adv_n_ahead_top1_n`, `_r1`), the
correlation of the student's shift with the clipped advantage
(`val_adv_shift_corr`), and selects on the mean of the two agreements
(`val_adv_selection`), which needs rows on both sides: with `R` ahead alone a
student that always answers `R` would score 1. So before it builds a net a run
counts the probes of each split's loaded trajectories and refuses data with no
training probe of at least `-min-worlds` worlds, or with no held-out probe where
`R` is ahead or none where `N` is (`distill_probe.check_splits`). The
chain-start pre-gate and `training4.pregate` run as before, with an
`[advantage]` line.

**Imitation labels train the tactician and nothing else.** The record directory
has its own `run.json` (`contract: tactician_imitation_v1`), and `--record-out`'s
`run.json` names it too (`labels`, `tactician.record_contract`).
`baylee_train_ops::tactician_labels::refuse_imitation` refuses any run whose
`run.json` names that contract anywhere; convert4 (every run, and its research
reader), the self-imitation groups, the research cache and the corpus index call
it, and the stage-1 trainer (`tactician4.py`) reads only `tactician_records_v1`.

**The net** (`tools/trainer/tactician_v3`, `train_tactician_v3.py`): a set
transformer over one question's rows `[state | unit | window code and look]`,
the null row first standing for the question (width 512, 4 layers, 8 heads by
default), with per-unit logits and a confidence (the probability that its
decoded answer is the label). Refinement passes (`--passes T`, shared weights,
a pass embedding and the previous pass's proposal per unit as input, a loss at
every pass) are an option; `T = 1` is the default until a measurement shows more
help. Losses: binary cross-entropy per unit at attacks and blocks, at blocks
also a softmax per blocker over its attackers and "none" (logit 0, as the decoder
reads a blocker), softmax cross-entropy at targets, binary cross-entropy of the
confidence. Whole tables are held out by seed (`seed % 10 == 0`), split again by
seed into a half that selects the checkpoint and a half that is reported. The
checkpoint is chosen on exact agreement with `R` where `N ≠ R`, not on the loss:
an earlier arm lowered the loss while its top-1 there fell. The report gives,
per window and pass, exact-mask agreement and per-unit accuracy on every
decision and on the `N ≠ R` ones (and the accuracy on the units where `N` and
`R` differ), beside `N`'s, and the confidence's calibration. `--stage1-probe`
fits the stage-1 records instead (their `R`, the layer with no rule group, as
the label, columns 5 and 11 zeroed on reading); `--zero-parts state,unit,look`
reads parts of the rows as zero, to see which part carries what the label needs.

**The probe, measured on 10 November** (CPU, width 256, 4 layers, `T = 1`, 14
epochs, still rising when the cap stopped it; the stage-1 records of r1, 68,919
decisions; the reported half of the held-out tables, 3,802 decisions, 795 with
`N ≠ R`; the label is the layer with no rule group, so no group can be named):

| Window, `N ≠ R` | Decisions | Exact | Per unit | Changed units |
| --- | --- | --- | --- | --- |
| attack | 439 | 54.9 % | 67.6 % | 56.8 % |
| block | 193 | 54.4 % | 88.7 % | 58.8 % |
| target | 163 | 41.1 % | 75.5 % | 45.4 % |
| all | 795 | 52.0 % | 80.9 % | 54.7 % |

On every decision it agrees with `R` in 87.6 % (`N` in 79.1 %); its confidence is
calibrated (ECE 0.010). A sample of the training tables reads 56.6 % at `N ≠ R`:
underfit, not overfit. With the trunk's embeddings read as zero the head learnt
as fast (44 % at `N ≠ R` after four epochs, the whole head 32 %); with the look
read as zero it stayed at 12 %: what the layer reads is in the look, not in the
frozen embedding.

Joint decoding, the same inputs, split and settings (`--independent`: each
token attends to itself only, so every unit is scored from its own row):

| Head, `N ≠ R` (exact / per unit / changed units) | Attack (439) | Block (193) | Target (163) | All (795) |
| --- | --- | --- | --- | --- |
| set transformer | 54.9 / 67.6 / 56.8 % | 54.4 / 88.7 / 58.8 % | 41.1 / 75.5 / 45.4 % | 51.9 / 80.9 / 54.7 % |
| independent per unit | 49.4 / 64.4 / 49.9 % | 40.9 / 84.7 / 38.3 % | 44.8 / 77.0 / 48.2 % | 46.4 / 78.2 / 46.4 % |

Attention across units buys the blocks (+13.5 pp, the changed units +20.5 pp)
and some of the attacks (+5.5 pp); a single target does as well alone (−3.7 pp
for the set transformer, 163 decisions). One seed each, both still rising at
the cap of 14 epochs.

**Export** (`tactician_head_v2`): `tactician.onnx` takes `rows` `[U, 2d + 128]`
(the null row first) and gives `logits` `[U − 1]` (the last pass's) and
`confidence` `[1]`; `T` is fixed per export (`passes`; `train_tactician_v3.py
export --passes T` re-exports a trained net). Each export is checked against
PyTorch on random rows of every window and on held-out recorded rows (at most
1e-4).

**Play** (`--tactician DIR` with a `tactician_head_v2`, `--tactician-windows`).
Its logits replace the net's for the window's head and go through the raw
policy's own decoders at temperature 0 (`sample_subset_constrained`,
`sample_pairs_constrained`, the greedy single choice), so every answer is legal;
an answer that does not decode exactly falls back to `N`. The bare net plays: the
confidence is recorded but used only with `--tactician-confidence τ` (then below
τ the seat plays `N`, never a rule). The rule groups are chosen apart with
`--tactics-rules`. The headline arm is `--raw-policy` with the tactician at the
windows and no guard at all, as an absolute rate against `sharp`; the drop gate
for each group plays the layer elsewhere with the window groups off (`race`,
`walker`, `trip`, `trade`, `wall`, `chump`, `aim`; `side` and `void` also strike
at priority and stay) and the tactician at the windows, against the bundle. The
summary's `tactician.latency` gives the tactician's cost per decision and the
net's forward alone, by window and in all (median, p90, p99, max); it runs on
the CPU, one intra-op thread per session, a pool of eight sessions per process.
At width 512, 4 layers (13.9 M parameters, d = 640) a decision cost a median
4.3 ms at `T = 1`, 8.5 ms at 2, 12.3 ms at 3 and 15.2 ms at 4 (p90 5.0, 9.8,
13.8, 17.5 ms), almost all of it the net's forward (10 November, CPU smoke,
4 deals per `T` on a loaded machine; the stage-1 head took 0.12 ms).

### What the recurrent memory buys (`eval4 --memory-reset`)

A measurement of the recurrent memory H, which an architecture review suspects
of making the net brittle (`netplay4::MemoryReset4`). `--memory-reset decision`
forgets H before every view's observation update (K=0), so each answer reads
H = K0(0, its own view) and the K-step readout starts from there: the answer a
player with no memory gives when shown only that view. `--memory-reset turn`
forgets H before the first view of each new turn number, so H carries the
current turn only. The reset is never placed between the K=0 update and the
readout: a net always read its decision view through that update in training.
What is kept is the explicit observation ledger (`SeatKnowledge4`: own-deck
inventory, revealed cards, public history counters), part of the encoded view,
not the learned memory under test. Only the seat under test forgets; a neural
opponent keeps its memory. Evaluation only, without search, a shadow teacher or
a tactician. `run.json` and the summary name `memory_reset`, `phase_a4 table`
pools an arm's runs only when they forget alike and its report names both
sides, and `convert4` refuses the records as data.

`--decision-trace` (with `--record-out`) writes `decisions.jsonl`: one line per
decision of the seat under test with its kind, head, source, answer and the
margin of the logits the net read (the best less the second best at a single
choice, the smallest `|logit|` at a subset or pair head, none for a number).
`phase_a4 diverge --reference NORMAL --other RESET --out REPORT` reads two such
runs of the same deals: at temperature 0 their games are one game up to the
first differing answer, so the report gives per deal that decision, its kind,
head and the normal run's margin, and a table of kinds by margin.

### Lookahead search (`eval4 --search K,P,H`)

The first thinking BayleeAI does beyond one forward pass, for **training and
evaluation only**: it needs the real engine, so it runs where the evaluator
hosts its games in-process and never for a seat over the gateway
(`docs/history/2026-12-30-proposals/lookahead-design.md` stays the design
for that one). `netplay4::search` holds the algorithm; `Session::fork_for`
(gamehost) and `Engine::fork_for` (`docs/engine-internals/simulation.md`
§"Forking a simulation (training and evaluation)") make the worlds.

**Roots.** Only the net's `Pending::Priority` in a main phase or combat whose
answer is the policy's own (not forced, unsupported, guarded against a
repeated view or a fallback) is searched. Everything else is answered as
without a search and counted by reason (`not_priority`, `phase`,
`not_policy`); a position the engine cannot fork faithfully (a suspended
operation, face-down objects, a loop signature, a static that works in a
hidden zone (`MarkedHiddenCard`), …) is answered by the policy and counted
under the engine's `ForkRefusal`, each by its own name in
`search.counts.refused`. What the seat can see now (a hand a static reveals,
a hand it may inspect, a library top a static reveals) is kept in a fork,
not dealt again. The fork exists only under the engine's `fork` feature, which
`baylee-train/onnx` turns on through gamehost's `simulation`
(`docs/engine-internals/simulation.md` §"Forking a simulation (training and
evaluation)"), so every `eval4` build can search.

**Candidates.** K answers: the policy's own answer first, then the other
legal answers of the same decision by the raw candidate logit of the same
inference, ties in menu order (`rank_single_choice`; a candidate decoding to
an illegal or already ranked action is dropped). In tactical mode the
policy's own answer is the tactical choice; the others are still ranked by
raw logits.

**Targets as candidates (v3, `--search-targets T`).** A target is chosen at
the question after the cast, mid-announcement, where the engine does not
fork (`ForkRefusal::Continuation`), so a v2 search never compares targets:
on s1r's dev1024 games the target head alone aimed Swords to Plowshares at
the net's own creatures 29 times though another target was legal, and the
search left that alone (`gamelog4 patterns`). With T > 0 each candidate
that casts a spell or activates a non-mana ability is applied in world 0;
when the seat's next question there is a single target (the policy's
`SingleChoice` target menu) with two or more answers, the candidate becomes
one per answer, up to T: the policy's own target first, then its next by
raw logit (the same rule as the root's candidates). Each is tried at its
target in every world: the cast is applied, the seat's target question
answered with that target as the net's own choice (it decides, then
finishes with the target), and the rollout goes on as before. Targets on
the battlefield, on the stack and players are public and keep their ids in
a fork, so every world and the table offer the same ones; a world that
asks something else after the cast, or refuses the target, refuses the
candidate like any other. A candidate's prior is the root's probability
times the target's (the softmax of the raw logits at the target question).
When a candidate with a target is chosen, the answer at the root is its
cast and `SearchedAnswer4::follow` carries the target. The harness answers
the seat's next question with it if that question is the seat's target
question and offers it as a ranked answer (`follow_decision`); the answer is
then recorded as `Search`, with the target's menu index as its teacher
target, so `convert4 --search-targets` distills target choices too.
Otherwise the policy answers and the target is dropped. The policy's own
target, chosen, is followed the same way, so every searched cast's target
is a searched answer. T = 0 (the default) is v2 exactly; T > 0 names the
contract `belief_lookahead_v3` and adds `targets`, `target_candidates`,
`target_prior` and `target_follow` to the metadata. A cast with a mode, an
X or a cost choice before its target, a triggered ability's target (an
enters trigger such as Flametongue Kavu's), and menus of more than one
target (`SubsetPick`) are not expanded yet; "up to one" is a single target
whose answers include none.

**Combat declarations as roots (v4, `--search-combat N`).** The engine forks
at a declaration of attackers or blockers as at priority (the offer is
public; `docs/engine-internals/simulation.md` §"Forking a simulation
(training and evaluation)"). With N > 0 such a declaration is a root when the
policy's declaration is its own: it is compared with up to N − 1 others built
from it — no attack or no block, all in, the policy's attackers all at each
defender (focus in a team game or on a planeswalker), and each creature's
part changed alone (an attacker added or taken out at its defender; a blocker
dropped or moved to another attacker it may block) — those world 0 refuses
dropped before the rounds. The subset and pair heads give no ranking over
declarations, so the policy's declaration has prior 1 and every other 0:
under `prior` selection another declaration must beat its mean by c / (1 +
n). A changed declaration is recorded as the search's answer; `convert4`
encodes its mask from the recorded declaration. The contract is
`belief_lookahead_v4`. Its worlds are dealt from the real decks like every
search's, so it is an offline teacher only (owner, 6 November: hidden cards
as an offline target, never an input or in the shipped path).

**Fair worlds, turn horizons, macro candidates (v5, `--search-fair`,
`--search-turns N`, `--search-macros`).** Three switches, each off by
default, any of which names the contract `belief_lookahead_v5`. Together
they are the search a seat could run from what it sees, measured here in
the evaluator; nothing of it ships.

- *Fair worlds.* With `--search-fair` a world is forked with
  `DeckKnowledge::Prior` (`search::PriorDecks`): every card the seat cannot
  see is dealt from the public prior its own view and its own list give
  (`Session::public_prior`, the one builder the house's foresight uses,
  `baylee_ai::foresight::prior`), never from another player's list. Two
  deals that differ only in what the seat cannot see are searched alike,
  answer for answer and report for report
  (`a_fair_search_answers_the_same_whatever_is_hidden`; the same deals
  under known decks fork into other worlds,
  `known_decks_tell_the_twin_deals_apart`). A fair search is a measurement
  of the seat, so it is the one search `--choice-guard` and
  `--tactics-rules` run with: the net with its tactical bundle then plays
  the seat at the root and in every world, and with
  `--search-neural-opponent` every other chair of a world too, from that
  chair's view of the world, so no house plays in a world.
- *Turn horizons.* With `--search-turns N` a rollout is not stopped at the
  seat's first settled pass or at the end of its next turn. It is played to
  the N-th turn boundary past the root and scored at the first position of
  the turn that starts there (`leaves.boundary`): with 2 in a duel, a
  question of the seat's own turn is scored after the other player's whole
  turn. H still caps the seat's decisions, so give it room (`K,P,64`). The
  settled stop scored 77 % of the leaves of the s1 probe inside the seat's
  own turn, 2.6 of its decisions past the root, before any reply.
- *Macro candidates.* At priority a spell is on the engine's offer only
  with its mana floating, so a cast starts at one of several equivalent
  taps, and the next K − 1 answers by raw logit are mostly those taps. With
  `--search-macros` the candidates are read off the offer
  (`search/macros.rs`): the policy's answer, a pass, each spell the planner
  can pay for (`baylee_ai::plan_for_spell`; its taps and the cast are one
  candidate, a `netplay4::Script4`, the same chain `--menu-payable`
  follows), each spell castable as things stand, each land and each ability
  that is not a mana ability, one per card, K in all. A planned cast the
  first world refuses is dropped before the rounds. The policy's answer has
  the whole prior, as a declaration has. A root is the seat's priority at
  the start of a chain (nothing floating, no spell being cast, no payment
  owed) where the policy acts, or in the seat's own main phase with an
  empty stack, or with another player's object on top of the stack; other
  priority is skipped as `mid_chain` or `phase`, and a root with nothing to
  compare as `no_alternative`. When a planned cast is chosen, the answer at
  the root is its first tap and `SearchedAnswer4::script` carries the rest:
  the harness answers the seat's next questions from it
  (`search::follow_script`, recorded as `Search`) until the spell is sent or
  the plan breaks; the summary counts `scripts`, `scripts_done` and
  `scripts_broken`, and a change to a planned cast as `Planned<kind>`.

*No house in a world, and the records a teacher is read from.* A rollout
can still meet a house answer: the net's own fallback (a question it does
not support, a repeated view, a failed decode) or the fork's house standing
in for an answer the fork refused, as the evaluator does at the table. They
are counted (`house_answers`, per event and in the summary). With
`--search-house-free` a rollout stops before the first of them and the
position before it is scored (`leaves.house_stop`), so no house answer is
in a world whose scores become labels: the house is no label source. Every
searched decision's event in `games.jsonl` holds each candidate's score in
each world (`worlds[p][i]`, the same worlds for every candidate); the fork
advantage of an answer is its score less the policy's own in the same
world. `fork_advantage4 --games <games.jsonl…> [--margin 0.03]` judges those
choices as the house's search was judged: chosen on every second world and
judged on the others, both ways round, beside the same choice judged in the
worlds it was made in, for all decisions, in the games no house answer
touched, by the kind of the policy's answer, by the class of the answer a
half chose in its place (a planned cast by its spell), and by how the
rollouts ended (every one at its end, some stopped before a house answer or
otherwise, or, with `--search-until-game-over`, some censored at the horizon).
It gives the lead's standard error by decision and by game
(one game's decisions are not independent), and how often the two halves
chose the same answer, and the same class, where either replaced the
policy's. A lead that holds on the other half is a signal a student can
learn; one that vanishes there is the search fitting its few worlds.

Each event also says how every one of those rollouts ended, `ends[p][i]`
beside `worlds[p][i]` (`terminal`, `boundary`, …, `stopped`, `house_stop`,
`taken_back`; the summary's `leaves` counts `taken_back` among `stopped`
as it does `house_stop`). A score at a stop is the value of a position the
rollout did not play on from, which a label may leave out: a rollout whose
root cast the engine took back is scored just under the root's own value,
and so is a loop the net's repeated-view fallback ends before a house
answer. Where the policy's own answer is a bare tap (the first of a chain,
not a planned cast), `own_intents[p]` says what it was for in world `p`:
the seat's first answer at priority after it that is not a mana ability (a
cast, an ability, or a pass that let the mana go), `null` where the rollout
ended first and for any other answer. A switch from that tap to a planned
cast of the same spell is then the same spell paid for otherwise.

*The stall guard (`--search-stall-guard`).* A cast the engine cannot
finish (no legal target once an X is announced, a cost it cannot pay) is
taken back and the game is where it was. Its rollouts score that frozen
position, which in a position that only gets worse beats every answer that
plays on, so the search chose the cast again until the table's own
repeated-view guard handed the seat to the house (a confirmation deal, 13
house answers). With the guard the harness remembers, as the house's
`StallMemory` does, the search's answers to one seat's priority questions
from one position (`HeuristicAgent::position`) and the question's number;
asked again from that position by a new question, the engine took them
back, and the search is told so (`search_decision_avoiding`): such an
answer is dropped from the candidates, and if it is the policy's own, that
one is still rolled out for the others to be compared with but the best
mean of the others is played. A root with nothing else left is the
policy's, skipped as `taken_back`. The event names the answers set aside
(`taken_back`), the summary counts them, and the metadata says the guard
was on. A pass is never taken back. Off by default, so earlier runs read
the same.

The leaf is unchanged: the value head of the model that plays. The house's
leaf round found that a search wins by the few answers that are plainly
wrong and finds them with any sensible leaf (`house-ai-strength.md` §6a),
and candidates are compared in the same worlds, where a head's constant
optimism cancels; a counts leaf fitted on BayleeAI's own self-play
(`fit_leaf`) is the fallback if a probe shows the leaf to be the limit.

**Worlds.** For each world p of P, the table is forked for the deciding seat
with the policy seed `derive(search_seed, "world", decision_seq, p)`, where
`search_seed = derive(deal policy seed, "search")` (SplitMix64, each purpose
its own tag; never the deal's shuffle seed). The fork deals every hidden card
again from that seed (`DeckKnowledge::Known`: the evaluator chose every
deck at the table, so it asserts the lists known), rolls its own dice, and
reseeds every house agent from it. Every candidate meets the same P worlds.
In a world every other chair, a teammate the net controls included, is
handed to the house it kept; the net plays the deciding seat from its own
memory at the root (`NetPlayer4::snapshot`/`restore`), its sampling stream
reseeded per world.

**Rollouts (v2, settled leaves).** Apply the candidate, then repeat as the
evaluator does: the net observes the seat's view, then one action is taken
(the house's, or the net's for the seat; a refused net answer falls back to
the house's). H = 0 scores the candidate's own position. Otherwise a
rollout ends:

- at the game's end;
- when the seat holds priority in a main phase *after the root's phase*,
  with an empty stack, no spell being cast, no payment owed and no mana
  floating, *and its own answer there is to pass* (`settled`; the position
  is scored before the pass). Every candidate is thus scored at the same
  point of the game, the seat's first settled pass after the root's phase,
  with what it did in between: a land drop with the spells it enables, a
  pass with the land played later, an attack with its damage. Scoring at the
  seat's first settled pass instead, in the root's own phase, compared a
  land drop before combat with a pass after it, and combat's damage chose
  the pass;
- when the seat's next own turn has ended (`turn_end`);
- when H of the seat's decisions are spent (`horizon`). A decision counts
  unless it is forced or a mana ability, whether a basic land type's
  (`ActivateManaAbility`) or one a card prints (`ActivateAbility` on a mana
  ability, CR 605.1);
- when nobody can answer, an answer is refused, or 4,096 actions have passed
  (`stopped`, a guard, not a budget).

v1 counted H in single actions, every chair's, and stopped when the seat was
asked in its next turn: mana activations used it up, and leaves fell on
transient positions.

**Scores and choice.** A finished game scores the side utility of the
deciding seat as the evaluator scores it (`terminal_utility`: 1 win, 0 loss,
a draw shared among the sides); any other leaf scores the value head's
output of the seat's latest K = 0 observation (`NetPlayer4::observed_value`,
the observation the rollout just ran, so no extra inference), which under
`mtg_side_outcome_utility_v1` is the probability that the seat's side wins.
Only complete rounds (every candidate in world p) count; a candidate refused
in its world before one round completed answers with the policy
(`candidate_refused`). Every candidate meets the same worlds (deal, house
seeds and the net's sampling stream), so its scores pair with the policy's
answer's world by world. The policy's answer is played unless the selection
(`Selection4`, `--search-select`) finds another better:

- `prior` (the default, `--search-prior-c 1.0`): the PUCT exploitation
  score with equal visits, meanᵢ + c · priorᵢ / (1 + n), where priorᵢ is the
  policy's probability of the answer (softmax of the raw logits over every
  legal answer) and n the complete rounds. The policy's preference fades as
  worlds accumulate; the best score wins, ties to the policy's answer.
- `paired` (`--search-margin 0.05 --search-z 1.0`): candidate i overrides
  only if its mean paired improvement d̄ᵢ = mean over worlds of
  (scoreᵢ − score₀) exceeds max(margin, z · se), se being the standard error
  of those differences. With one world there is no standard error and only
  z = 0 can override. Of the candidates that pass, the largest d̄ wins.
- `mean`: v1's best mean, ties to the policy's answer, then candidate order.

`paired` is not the default. It guards against noise between worlds, and on
s1 there was little: with greedy rollouts and leaves inside the turn, the
re-dealt hidden cards often change nothing, so the paired differences agree
in every world and their standard error is 0, and only the margin is left
to guard. Against what remained, the value head's consistent preference for
a pass in some positions, it replaced one land drop in seven with a pass
(14 of 93), at gains of 0.07 to 0.27; `prior` asks for more evidence the
surer the policy is and replaced 3 of 79 (measured below).

Research-utility critics are refused at start-up.

**Provenance.** A searched answer is recorded with `SourceKind4::Search`, the
net's temperature and depth, and no behavior probability; the player ends
exactly as if it had answered the chosen action itself (only its coverage
counts the decision as searched), and the table is never touched by a world
(`session/tests/simulation.rs`, `netplay4/search/tests.rs`). `run.json`
names the search (`"search"`: K, P, H and their units, the selection and its
parameters, the stop rules, the per-game cap, the critic and the contract
`belief_lookahead_v2`); unsearched runs do not name it. The summary adds
`search.counts`: decisions offered, searched (by the kind of the policy's
answer), changed (by `policy kind->played kind`), skipped and refused by
reason, rounds, rollouts, rollout steps, the seat's counted decisions,
leaves by kind, the targets followed (`followed`), not offered as a ranked
answer (`follow_declined`) or left without their target question
(`follow_lost`), a change that kept the cast at another target counted as
`<kind>->retarget`, and the wall time of searched decisions (`latency_ms`
leaves them out, also those of a measuring search, which plays the policy's own
answer). Each game's line in `games.jsonl` adds `search_events`:
per searched decision its candidates in order (the policy's first) and
their targets (`null` where the policy chooses), their
means, paired improvements and standard errors, priors, selection scores,
the choice, rounds and leaves, bound to the recorded input like a fallback
event (`record_input_n`). An event whose answer the table refused, whoever's it
was, says `accepted: false` and names no input. `convert4` replays searched
records: a `Search` step's target is encoded as a teacher action, it is written with `src_kind = 3` and no
log-probability, so PPO actor masks (`source_kind == 0`) never take it; and
`certified_run` refuses any run that names a search, so a searched run never
certifies a policy-gradient dataset.

**Rollouts at once (v3).** Under `--inference-batch N` every worker's net
runs on one shared batched session (`BatchedNet4`), and a search runs up to
`--search-threads` (default 16) of its K × P rollouts at once, each on a
thread, a world and a twin of the net of its own
(`NetPlayer4::twin_on_shared_net`: the same batched session, temperature,
policy mode and depth, in the root's memory), whose steps join the same
batches as every other worker's. The deciding player is not touched until
the choice. A new rollout starts as soon as one ends, so a long rollout
does not hold the others back. The rollouts are tallied in the serial order
(world by world, candidate by candidate), and whatever ends the rounds (a
refused candidate, a failed rollout, a world the table will not fork) ends
them at the same rollout as it would one by one; rollouts past it that
already ran are not counted. With a stand-in net the report, the answer, the
player and the recorded game are the serial ones byte for byte
(`parallel_rounds_are_the_serial_rounds`,
`parallel_rollouts_record_the_serial_game`). A player on sessions of its own
lends no twin, so without `--inference-batch` the rollouts run one by one
and the run's metadata says `threads: 1`. A batch can then hold up to
`--threads × (--search-threads + 1)` rows, which is what to size
`--inference-batch` to; `search.counts.parallel` counts the decisions
searched at once. Running the rollouts at once changes how fast, not what is
searched: the contract stays `belief_lookahead_v2`, and its metadata adds
`threads` and `bitwise_reproducible` (false under `--inference-batch`, in
`run.json` and the summary alike).

**Options.** `--search K,P,H` (off by default; K 1..=32, P 1..=256,
H 0..=10000), `--search-select prior|paired|mean|measure` (default `prior`; `measure` plays
the policy's own answer and only reports the worlds) with
`--search-prior-c` (default 1), `--search-margin` and `--search-z` (finite,
non-negative; run metadata names the selection used and the default),
`--search-max-decisions-per-game N` (0 = no cap; later decisions answer
without searching, counted as `budget`), `--search-threads N` (1..=256,
default 16; only with `--inference-batch`), and `--search-targets T`
(0..=8, default 0; targets as candidates, above). Refused with
`--legacy-v3`, an archived v3 opponent, a research-utility critic, any
collection purpose but `evaluation`, and `--shadow-teacher`.

**Determinism.** A search is a function of the table, the player's state at
the root, K, P, H, the selection and the deal's policy seed: budgets are
counts, worlds and house seeds are derived from the policy seed, the engine
and the house are deterministic, and the net is on the owned CPU path; time
is measured only for the report. `--inference-batch` is not bitwise
reproducible, with or without search: a row's outputs in a batch differ from
its outputs alone by under 1e-3, and which rows share a batch depends on
timing, so a greedy rollout can turn another way. `--inference-batch 1`
is: every call holds one row, the single step's, whichever server runs it.

**Servers and lockstep (19 November 2026).** Two ways to spend more cores or
a bigger accelerator on one searched decision. `--inference-servers N` opens
N sessions of each depth graph, each on its own thread, that answer the
batched calls at once (`BatchedNet4::load_served`); with
`--inference-batch 1` the search is the one-core search bit for bit
(`served_calls_of_one_row_are_the_single_step_bit_for_bit`, and
`phase_a4 search-parity` on the records of two runs). It is the CPU's way:
there a call costs about as much per row whatever it holds (r1, Ryzen 3900X,
one intra-op thread: observation rows 32 ms, decision rows 42 ms alone and
33 ms in calls of 8 to 32; four intra-op threads at 24 rows 10 to 12 ms a
row, against about 8 ms from four single-threaded servers;
`batched_call_cost_on_the_cpu`). `--search-lockstep` starts every rollout
of a decision at once and sends their model steps as one group whenever
every rollout still playing waits on one (`netplay4::lockstep`), so a call
holds as many rows as rollouts still play: the batches a GPU, an iGPU or an
NPU pays for. Which rows share a group follows from the rollouts, never
from timing; the summary's `inference_batch.lockstep_groups` gives the
group sizes and `learner_by_depth` the rows per call of each graph. Where
the time of a rollout goes, measured with `perf` (K4P2, one core): 98 % in
ONNX Runtime, 89 % in its float GEMM kernel; the engine, the views and the
encoders together under 2 %. About 70 % of the model's rows are
observations (depth 0): every frame a seat sees moves its memory, and a
decision row (depth 2) costs about as much. Smoke (2 holdout2 deals, 8
searched decisions, fair 2-turn search with the bundle, Ryzen 3900X): K4P2
19.4 s a searched decision on one core, 5.7 s with four servers and eight
rollouts at once on four cores; full 6×4 40.7 s and 11.7 s; records,
choices and world scores identical to the one-core run. Lockstep groups of
K4P2 held 5.4 steps on average (median 6, at most 8).

On the GPU (19 November 2026, RTX 4070 Ti, r1 FP16, full 6×4 2-turn fair
search with the bundle, holdout2 seed 1191961e15, the machine loaded by
other jobs: load average 26–48, GPU busy 30–76 %): one game at a time,
16 deals × 8 searched decisions, a searched decision took 3.71 s (p50 3.46,
p95 6.75) with `--search-threads 16 --inference-batch 32` and 2.38 s (p50
2.34, p95 3.69) with `--search-lockstep --inference-batch 64`, whose
groups held 12.4 steps (at most 24). 64 deals with 16 games at once took
1,078 s with the settings of the 19 November play (`--search-threads 16
--inference-batch 272`), 876 s in lockstep (batch 512) and 595 s in
lockstep with 32 games at once (batch 1,024: calls of 79 observation rows
and 33 decision rows on average, at most 354). Every deal ended alike in 63
or 64 of 64; FP16 batch noise moved a few rollouts.

**A cheaper rollout net (parked, 19 November 2026).** `--rollout-net DIR`
lets another net play the worlds in the net's place (`RolloutNet4`; the other
chairs too under `--search-neural-opponent`): the net still decides at the root
and gives the prior, and the rollout net watches every view at the table beside
it, so its memory at a root is the game's. What only the net that answers at
the table notes there, how often it was asked from each view (the
repeated-view guard) and the spell or ability it announced last, is carried
into the rollout net's state at every root
(`SearchPlayer4::carry_table_notes`). `--rollout-leaf` scores a rollout by the
rollout net's own value (`student`), by the net's value of the seat's last frame seen once from its
memory at the root (`jump`, one step of the net a rollout), or by the net
watching every frame of the seat (`follow`, today's leaf). With the net as
its own rollout net and `follow` the search is the plain one.
`--rollout-compare` records, at each root of the net's own search, the same
worlds searched under each leaf (`variants`), and `rollout_curve4` judges
them by the net's worlds as the live-search curve does (`rollout_net_curve_v2`).
Its selection and report halves split the games by table: tables of an even
seed choose the leaf, tables of an odd seed report, and every deal of a table
is in one half, since they play the same decks from the same shuffle. Its
standard error is the one `fork_advantage4` gives by game, a game being a games
file and deal. Events the table refused are left out, a leaf that did not
search a root is left out of that root alone, both counted, and a run that
leaves no judged leaf is an error. `--worlds` is the runs' P (4). A rollout net
plays the worlds of one net seat: it is refused beside a neural opponent, the
deadline seat and `--search-rival distill`, and where its critic is a research
utility. `run.json` names its identity and, where the run accepts another
catalog than this build's, its catalog binding (`catalog.rollout`); where leaves
are only compared (`--rollout-compare`) `rollout` and the leaf are the net's
own. `inference_batch.rollout_net` gives its calls, rows and seconds beside the
net's. Parked by the owner (19 November): the search plays the big net; a small
rollout net would be a separate fork. The trainer's separate-reference imitation
mode for such a net is kept outside the tree, in the campaign's `rolloutnet/`
directory.

**Terminal and paired measurements.** Three options are for fair measuring
searches alone (`--search-rival distill`, or a payable pair).
`--search-until-game-over` plays a rollout past the settled and turn stops to
the end of the game; a decision, action or refusal guard still censors it, so
only a terminal leaf is an outcome. `--search-min-turn N` leaves roots before
public turn N to the policy (`before_min_turn`). `--search-payable-pair`
compares the policy's answer with two distinct spells the seat can pay for at
the root, their whole mana plans included (`payable_pair` and `candidate_order`
in the run's search; `--search 3,P,H --search-macros`, house-free, the raw net).
`astra_visible4` (feature `llm`) renders such a pair from the deciding seat's replay before the
action, without scores or endings, and keeps the join to the record in a file
of its own.

**A five-second deadline** (`--offline-deadline-seat`, an offline experiment).
The seat always plays the model's FP32 CPU export, and a fair lockstep macro
search on a separate batched backend gets five seconds from the moment the
question is offered; whatever is not ready by then is answered by the policy.
One table worker, recorded, numbers only, greedy, 1v1 TRAIN against the house.
Each question's timing and outcome is in the deal's `offline_deadline`; the
answers depend on the wall clock, so the run says `bitwise_reproducible: false`.
`run.json` names the seat (`offline_deadline_seat`: the FP32 CPU export that
answers, the budget, whether it searches); its `model_identity` is the export
the worlds are played on. A root whose search was not ready is counted in
`search.counts.skipped` under the reason its question's `status` gives:
`f_late` (the seat's own answer took the time), `busy` (an earlier question's
search still ran), `prepare_deadline` (the worlds were not dealt in time;
preparing them stops there), `deadline` (the search was not done) and
`incomplete_rounds`. A search that fails or panics ends the run, also when its
question was answered without it. An answer the table refuses is counted and
repaired by the house as without a deadline, and its question has no
`record_input_n`.

**Limits.** The worlds are dealt from the real remaining decks of the
evaluator's known lists — an upper bound on what a seat without deck
knowledge could do. What the seat can see now is kept (a hand a static
reveals, a hand it may inspect, a library top a static reveals); what it
knew earlier about a hidden card (a top it saw, a card revealed from a hand
and kept there) is lost (`docs/engine-internals/simulation.md` §"Forking a
simulation (training and evaluation)"). Only priority roots; attack and
block declarations, targets and other questions are the policy's. The rest
of the net's side plays as the house in a world. Every observation in a
rollout costs a model step: one call at a time on a net with sessions of its
own, shared batches under `--inference-batch`.

**v1 measured (1 November 2026, CPU, a loaded 24-core workstation).** The
machinery alone (`lookahead::tests::measure_the_search_machinery_without_a_model`,
`--profile ci-release`, stand-in net, one Victory mirror, 464 decisions,
128 searched): K,P,H = 1,1,0 0.32 ms per searched decision; 4,2,0 1.6 ms;
4,2,8 9.4 ms (7.8 actions per rollout); 4,2,32 29 ms; 8,4,32 82 ms. With
`v6s-selfimit/s1` (d_model 640, encoder 7, `--raw-policy`, greedy, K = 2,
`BAYLEE_EP=cpu`, 4 deals against steady on 4 threads, train-split
manifest decks): without search a decision takes 57 ms (p50) and the 4
games 78 s. `--search 4,2,0`: 14 % of 1451 offered decisions searched (refused:
316 mid-activation, 8 trigger scans; skipped: 440 not the policy's, 338
phase, 139 not priority), 7.5 worlds and 511 ms (p50 518, p95 673) per
searched decision, 129 s in all. `--search 4,2,8`: 189 searched, 7.6 worlds
of 8.0 actions each, 6.5 s (p50 7.0, p95 10.0) per searched decision, 897 s;
every leaf was a value leaf. One game in four was won in each arm; nothing
about strength can be read from that. That model's card structure predates
this branch's catalog, so the runs used a local build with the catalog
check removed (never committed); indices are unchanged between the two
revisions and no answer fell back.

What the search changes is a warning. H = 0 changed 81 % of searched
answers (H = 8: 61 %), and a recorded 2-deal run (`search_events`) shows
what: a pass swapped for tapping a land for mana and back, and of 140
searched decisions 27 land drops and 6 casts replaced by a pass or a mana
ability, on value differences of a few hundredths (median 0.037). H = 8
does not cure it: in a capped 2-deal run (51 searched) 30 answers changed,
7 of 14 land drops and 1 of 2 casts among them, median difference 0.015.
The value head's opinion of a transient state (mana floating, priority
passed) is not a judgement of the move. v1 is plumbing to measure with, not
a player: a leaf should be a settled position (the seat's next own priority
with an empty stack, or its next turn), and a change should need a margin
over the noise, before any strength is claimed. The search is converted by `convert4` end to end (4
games, 189 `Search` frames, no policy-gradient certification).

**v2 measured (1 November 2026, CPU, load average 20 to 78 from other
sessions' test suites).** Committed path, no bypass: `c21cd263c`,
`v6s-selfimit/s1` bound with `--catalog-drift` (0 references left out on
these decks), `--raw-policy`, greedy, K = 2, `BAYLEE_EP=cpu`, 16 deals
against sharp on train-split manifest decks, 4 threads per arm, guarded
jobs (`train_ops run`) compared by `paired_eval4`. Search at K,P,H = 4,2,6:

| arm | won | searched | changed | land drop → pass / mana | cast → pass / mana | s per searched (mean, p50, p95) |
| --- | --- | --- | --- | --- | --- | --- |
| no search | 3/16 | — | — | — | — | — (117 ms p50 per decision) |
| `paired` 0.05, z 1 | 4/16 | 816 of 5,272 | 76 (9.3 %) | 14 / 7 of 93 | 0 / 2 of 37 | 19.0, 14.2, 58.0 |
| `prior` c 1 | 4/16 | 856 of 5,182 | 52 (6.1 %) | 3 / 0 of 79 | 0 / 3 of 47 | 17.8, 14.4, 48.9 |
| `mean` (4 deals) | 1/4 | 313 of 1,681 | 166 (53 %) | 22 / 12 of 52 | 3 / 7 of 18 | 17.4, 14.7, 40.0 |

Both search arms beat no search on one deal (deal 12, loss to win) and lose
none: paired utility +0.0625 over 8 independent tables, a small sample from
which no strength can be read. A game with search took 11 times as long
(4,533 s against 405 s for the 16 deals). Per searched decision: 7.5
rollouts of 15 actions, 3.1 of them the seat's counted decisions; 73 % of
leaves settled, 26 % reached H, 1 % ended the game.

What changed: the prior rule leaves land drops and casts alone in all but 3
of 79 and 3 of 47, and its other changes are one land for another (13) or a
mana tap skipped (16). The paired rule still replaced 14 of 93 land drops
with a pass, at large paired gains (0.07 to 0.27) against policy priors of
0.02 to 0.08 for the pass. The value head, given the policy's continuation,
consistently prefers the pass in those positions. 40 of the paired rule's 76
overrides had a standard error of 0: with greedy rollouts and leaves within
the turn, the re-dealt hidden cards often change nothing, so two worlds show
no noise, and only the margin guards. Selection by the mean alone changes
half of all searched answers, so v1's churn came from the rule as much as
from the leaves.

So the paired test guards against world-to-world noise, not against the
critic's systematic misjudgement; the prior rule does, by asking more
evidence the surer the policy is, and is the default since (1 November
2026). A margin calibrated on the value head's
validation error, more worlds, or sampled rollouts would give the paired
test something to measure; none of the three rules is evidence of a stronger
player yet. An earlier v2 that scored a settled pass in the root's own phase
compared a land drop before combat with a pass after it (`c21cd263c`).

**v3 measured (1 November 2026, CPU, load average about 4).** `7ee2fa72e`,
`v6s-selfimit/s1` as above, 2 deals against sharp, one worker,
`--inference-batch 16`, `--search 4,2,6` (prior), at most 12 searched
decisions per game. Both arms searched the same 24 decisions, ran the same
186 rollouts of 2,704 actions and changed the same 4 answers, so batching
turned no greedy rollout here:

| `--search-threads` | calls (rows 6,493) | rows per call | s per searched (mean, p50, max) | searched total | run |
| --- | --- | --- | --- | --- | --- |
| 1 | 6,493 | 1.00 | 5.87, 3.69, 17.0 | 141 s | 314 s |
| 4 | 5,250 | 1.24 | 4.06, 2.37, 11.7 | 97 s | 271 s |

On the CPU a call's cost grows with its rows (each lane runs on one
intra-op thread), so four rollouts at once gain 1.45 times, mostly from
encoding and the engine running beside inference. Batches stay small because
each twin encodes its next row while the lane runs the others'. The gain
this is built for is on the GPU, where a call's cost grows little with its
rows (§"Batched GPU inference and FP16 graphs"); not measured yet.

**v3 measured on the GPU (2 November 2026).** `f9f2dd4bd`, `v6s-selfimit/s1`
with `--catalog-drift`, `dev1024` against sharp, 8 workers,
`--inference-batch 136`, `--search-threads 16`, `--search 4,4,6` (prior):
430 of 1024 won (42.0 %) against 372 (36.3 %) without search, +5.6 points;
deal by deal 103 better, 45 worse, 876 equal (sign test z ≈ 4.8). 67,399 of
314,178 decisions were searched (21 %) and 4,277 answers changed (6.3 % of
them; most often a mana ability for a pass and back, and one land drop for
another). A searched decision took 0.80 s (p95 1.61 s); the 1024 games
9,280 s against 626 s.

**Search distillation (`convert4 --search-targets`).** A searched run's
games become a BC-only dataset in which the answers the search played are
the policy targets: a decision answered as `Search` keeps its weight, the
net's own unsearched decisions keep `--search-unsearched-weight` (default 0)
of theirs, and the house's, forced answers and passive frames keep their
frames for memory and value but no policy weight. Every run must name a
search in its `run.json` and carry its rollout sidecar, and must say it was
played by the raw policy alone: `policy_mode` raw, `choice_guard` off, no
`tactics_rules`, not `numbers_only`. A run in tactics mode records the
tactical layer's answer as the policy's own, so its unchanged answers would
enter as targets, and tactical records stay out of training; a run that
does not say is refused too. Separate `--val-runs` are refused. The dataset
header records the weighting and each run's search under
`search_distillation` and is not PPO-eligible. Its games are played by the
search, so the value targets are the searched player's outcomes.

**Teammates' hands in a replay (`convert4::TeamHands`).** Which hands a seat
saw is a seat setting the record does not hold. `eval4` shares every team's
hands on the net's tables and says so in `run.json`
(`"team_hand_sharing": true`); `convert4` shows teammate hands in a replay
only when the run says it shared them, none when it says `false`, and
refuses a team game whose run does not say, so a team game of people,
language models or a shadow seat never gives a seat's features a hand it did
not see.

### The search student (`--search-student DIR`, eval4 and seat4)

The fair search above plays better than the seat it searches for, but
costs minutes of rollouts a game, so it cannot ship. Its records teach a
small head instead (`netplay4::student`, contract
`search_advantage_head_v1`): at each searched macro root the search's
worlds give every candidate a fork advantage over the seat's own answer
with its error (`search_labels`, the labels `search_advantage_v1`), and the
head learns to score those candidates on the net's own embeddings.

At play, at a macro root (the search's root rule, `macro_root_skip`) the
seat answers as always: its menu is never changed. Then the net reads the
root once more with the payable menu (`PayableMenu4::extend`: each spell the
planner pays for is one item, so a cast is one candidate, not a chain of
equivalent taps) from the same memory, which a decision step never moves.
The search's macro candidates at the root (up to six, the seat's own first)
are mapped to that menu's items (`search_labels::macro_items`; a root with
an unmapped candidate is left to the seat), and each gets a row
`[state_emb | cand_emb[item] | coarse class one hot, payable-added, own]`.
The head scores the rows; the best candidate is played in the seat's place
only when its score is above the seat's answer's by more than the head's
margin (chosen on held-out games), ties keeping the seat's. A chosen planned
cast is paid by the planner's taps, answer by answer, as `--menu-payable`
pays its own. An answer the table took back from a position is not offered
there again (`StallMemory4`, the search's stall guard).

The head's `advantage.json` names the checkpoint whose embeddings it was fit
on; a net with another checkpoint or width refuses it. The net's graph must
export embeddings (`tactician_embeddings_v1`). eval4 refuses the student with
a search, the payable menu arm, the tactician, a shadow teacher, a random or
v3 seat and any collection; its summary counts the roots read and scored,
the roots left to the seat by why, the overrides by `own class -> class`,
and the plans begun, tapped, cast and broken. seat4 takes the same flag and
names the head in its journal, so the shipped seat plays the student exactly
as the evaluator measured it.

### BayleeAI v5 relational pilot

`model5.Config5` / `PlayerNet5` identify the new major family with
`model_version = 5`, `model_family = "v5"` and architecture
`baylee_ai_v5_relational_v1` or `baylee_ai_v5_relational_v2`. A small identity
hook leaves archived `PlayerNet4` behavior unchanged. V5 adds two shared-weight
message-passing rounds with a
160-wide bottleneck after the existing typed-edge block and before the
transformer. Messages depend nonlinearly on source, destination, relation and
direction; gated updates receive directed log-degree counts and public grouped
multiplicity. A zero-initialized output projection gives an exact v4 warmstart.
`relational_steps=0` bypasses the new processing. This is graph relational
processing over existing public entities, not new physical coordinates or
additional engine knowledge.

New `train5.py` runs default to relational revision 2. Revision 1 remains
loadable: a missing `Config5.relational_revision` means revision 1, never an
implicit upgrade. Revision 2 adds input normalization, source-multiplicity
weighted message means accumulated in FP32, separate group and source-card
counts for each directed relation, and accumulated residual deltas. Synthetic
fanout tests exposed saturation in revision 1's unnormalized sums; they do not
establish a playing-strength gain for revision 2. The zero-output warmstart,
public-information boundary and observation clock remain unchanged.

Optional `--relational-lr`, `--relational-output-lr` and
`--relational-warmup-steps` configure only the new parameters. Shared backbone
and critic rates retain their existing semantics. Checkpoints record group
membership, rates and warmup; resume rejects a changed schedule. Leaving these
options disabled preserves the old optimizer layout.

The module preserves initialization RNG for matched experiments, supports
activation checkpointing, and leaves the once-per-view recurrent observation
contract unchanged. CPU tests cover exact transfer, permutation/masking/count
behavior, two-hop dependence, learning after the first output update and
checkpointed gradients. ONNX parity covers actual nonzero relational weights,
all exported K budgets and variable/empty/duplicate-edge cases. Additional GPU
memory and throughput costs must be measured, not inferred from the design.
`train5.py` selects v5 explicitly; checkpoint/export loaders require its
architecture identity. Explicit v4-to-v5 initialization transfers the backbone
with a fresh optimizer. Isolated value-head calibration supports explicit v5
revisions 1 and 2 as described below. The original October-27 pilot did not
support v5 PPO or optimizer/package continuation. Current strict v5 loaders
support the explicitly versioned training, export and continuation contracts;
the PPO admission and head/full-model paths are documented above. Both PPO
paths require native whole-collection admission and recorded-probability replay.
The bounded real-history head-PPO experiment establishes one technical update,
not playing strength; full-model gameplay training remains unproven.

The matched pilot lives at
`~/baylee-data/v4/experiments/v5-relational-20261027`. Its admission audit
contains 185 complete training games (639,954 frames) and 19 complete held-out
validation games (164,055 frames), with no overlapping source records. Both
arms start from the same 75.37M-parameter clean 12-layer, width-640 stage-a BC
checkpoint (`net.pt` SHA-256
`9ec9035f9689683cdb16099c3c430a4b68934bd28b2fbe469f0e3a2ab88240e0`).
They use 1,000 full-model updates, loss 4, seed 31437, K2, batch 8, unroll 32,
learning rate 1e-5 and combined held-out checkpoint selection. The control's
frozen Python revision is `df838e9952f36a4e56e4a6be9a99c281ce0a5b11`;
V5 implementation is `753535908` with separately versioned export/loader
support. Both arms completed. Active-choice validation accuracy was 59.36%
for control and 59.25% for v5 revision 1, versus 57.96% initially; this is a
small supervised feasibility result, not a playing-strength verdict. Game
evaluation stopped before any deals: the current compiled catalog has 47 new
rule tags, so these old-catalog exports cannot be evaluated by that engine.
Failed startup artifacts and original checkpoints are retained.

The [v5 takeover and training plan](history/trained-ai-v5-takeover-2026-10-27.md)
records the three-model review, revised architecture and fresh-data follow-up.
New rule tags require explicit initialization followed by training; a catalog
refresh with donor-initialized symbols is not a lossless model migration.
Raw-policy and tactical match comparisons remain separate, with pinned engine,
catalog, model, deck files, seeds and execution provider. Validation selection
is not an independent test. Engine-derived
public combat/target/stack auxiliary supervision is a future separately audited
objective. No result here establishes stronger play or human-level ability.

The eight-round Sharp experiment is complete with **no confirmed playing
improvement** on its new-seed confirmation. A completed nonpositive mean
confirmation now vetoes publication of that candidate. The publisher writes
`<selection>.confirmation-status.json`, and maintenance exposes this as
`selection_review`; an already active preview is retained and explicitly
marked for review. This is a conservative operational filter, not a test of
statistical significance. Pending confirmation still means an experimental
development preview, never a confirmed strength promotion.

The preview requires two socket chairs, no house-AI chairs, and CPU inference
(`BAYLEE_EP=cpu` or unset); it refuses CUDA to keep training independent.
`BAYLEE_ENGINE_PUMP_STEPS=1` on the engine agent limits attached host pumping;
it is not a guarantee of observation parity for arbitrary mixed house tables.
No gateway/engine hidden state is passed to the neural adapter. The native
client accepts cleartext only on numeric loopback, so another local device can
use an SSH port forward and add `http://127.0.0.1:28766` to its gateway list.
For example: `ssh -N -L 28766:127.0.0.1:28766 user@linux-host`. Gateway and client
must speak the same protocol; this does not require running the model on the
client's device.

The `watch_run4` completion wake-up through `codex queue` is gone (owner,
08.12.2026: no Baylee program calls an agent CLI). A long experiment is
observed by reading its `status.json` and the controller's Linux boot ID and
process start ticks (PID reuse cannot make a dead run look live), by hand or
with `monitor_ops4 --check` (`docs/training-runbook.md`); the
`scripts/systemd/baylee-training-watch@.*` units no longer wake a thread. The
dated design of the old watcher is in the
[depth-pilot plan](history/trained-ai-v4-depth-pilot-2026-10-24.md).

`deepen4.py --model SOURCE --out NEW --layers 12` grows the eight-layer v4
trunk without discarding its learned behavior. Existing layers retain their
order; inserted pre-norm residual blocks start with zero attention/FFN output
projections and initially compute the identity. Their output projections get
gradients immediately and their internal projections learn after the first
update. CPU float32 transfer requires dropout=0 and preserves the catalog,
action heads and `h_out -> h_in` memory contract. It records source hashes and
the layer mapping; source checkpoints are never overwritten. Start the new
experiment with `--init NEW --layers 12`, fresh optimizer and trajectory lanes.
This is inspired by function-preserving network growth
([Net2Net](https://arxiv.org/abs/1511.05641)); greater playing strength must be
measured, not inferred from depth. The
[depth-pilot plan](history/trained-ai-v4-depth-pilot-2026-10-24.md) also records
the subsequent learner-game/critic work and the house-AI improvement loop.

`calibrate_value4.py` strictly loads v4 or explicitly identified v5 relational
revision 1/2 checkpoints. V5 architecture/config disagreement, missing v2
revision, incompatible family/version, corrupt state or declared catalog
mismatch is refused. Old v1 configs may omit their revision only with an explicit
v1 architecture. The calibrated checkpoint preserves source model identity,
config and structural catalog, with source file hash and architecture in
provenance. Feature-cache compatibility includes both model families' source
code. CPU tests exercise nonzero learned relational weights and verify that all
policy/backbone/memory tensors and outputs remain unchanged after fitting and
reloading the value head.

This bounded extension retains genuine stochastic-neural-trajectory eligibility.
Current house-teacher packages and greedy evaluation reports are refused as
calibration inputs; they must not be relabeled to pass that gate. Greedy own
states could support future critic fitting under a separate explicit provenance
and eligibility contract. Teacher-state critic metrics do not establish
calibration on the deployed actor's visited-state distribution.

Trajectory-version-2 conversion emits separate deduplicated K0 observation rows,
including the acting seat, before its positive-K decision readout. Calibration
consumes those observation rows and does not observe the decision view again;
adding a K0 update to every decision would double-advance memory. This contract
is covered by real v5 extraction tests, rather than inferred from the model's
positive-K forward alone.

`calibrate_value4.py` fits only `seat_value_head` from complete games visited by
the frozen source actor. Its `value_calibration4/` package advances recurrent
memory through every chronological observation in float32, then caches sampled
readout features outside the repository. First/terminal states and every 64th
cursor are retained by default. Only trajectories containing genuine stochastic
neural decisions enter fitting (source Net at a temperature above 0.35, whether or
not the answer carries a probability: an attack, a block or a payment is as much
the net's draw as a certified menu); earlier passive observations of those
trajectories remain eligible. Each trajectory has equal loss weight, with equal weights among
its sampled states, so long losing games cannot dominate merely by length.
Training and validation game IDs must be disjoint. Epoch zero is a selection
candidate, and reports compare held-out MSE/calibration with the original head,
uniform side prior and training-derived seat-count prior. Selection does not
establish improvement on an untouched test set or in playing strength.

The new checkpoint verifies every non-value tensor bit-for-bit and carries no
stale optimizer, recurrent lanes or validation metrics. Cache identity includes
source/data/implementation hashes and device type; record content is hash-checked.
`--collection-plan plan.json` additionally requires the collecting model's hash
to match `--model`. The experiment controller must still verify the actual
collection job manifests: a plan alone is not proof of who produced the games.
Output is published atomically to a new directory. This is an isolated critic
experiment, not a policy update or automatic promotion. See the
[own-game critic pilot](history/trained-ai-v4-own-critic-2026-10-24.md).

`train_value_head6.py` is the same idea for v6, with what `calibrate_value4.py`
refuses let in on purpose: greedy own games, duels and language model games. Its
only target is who won, so no choice of the house or anyone else is a label.
`extract` runs the trunk once over a dataset's K=0 stream, a net seat's or every
seat's, and keeps the head's inputs (`[global, own seat, other seat]`, float16) at
each position a seat answers; decision rows never reach the trunk. Read back, a
position's value equals `eval4 --value-log` to four decimals. `fit` trains a copy of
`seat_value_head`, each turn of each game weighing the same, and merges it into a
new `net.pt` with every other tensor bit-identical; `log` writes a set as value-log
lines, so `phase_a4 values` scores games that were never played through `eval4`.
Sets are `DIR=WEIGHT:HOLD:DOMAIN`: every HOLD-th game stays out, and each domain
but the first has an intercept of its own, because base rates depend on who sits
opposite and the head stays calibrated for the first domain.
`--step-weight` reads the same label a second time on the change of the logit
between one turn's first settled position and the next, wins and losses balanced per
domain, because a search compares positions a move apart. On its own that stretches
the logit to twice its calibrated width; `--learn-step-gain` gives the step a scale
of its own.

Measured on 7 November on B-refresh's frozen trunk, K = 0 head, settled positions,
first of each turn (`phase_a4 values`, baselines fitted on dev). Data: 3,072 greedy
and 1,024 sampled games against `sharp`, 1,024 sampled duels, 760 language model
games, train decks only, weights 1, .5, .5, 1, step weight 3, every game's result the
only target. Exported and played through `eval4`, the policy unchanged on every deal:

| Deals | Head | Step AUC (board) | Brier (constant) | Mean (outcome) | AUC (board) |
| --- | --- | --- | --- | --- | --- |
| fresh | old | .671 (.715) | .2219 (.2323) | .531 (.366) | .734 (.718) |
| fresh | new, mean of 5 seeds | .733 (.715) | .2010 (.2323) | .373 (.366) | .741 (.718) |
| 1070301… | old | .670 (.718) | .2177 (.2269) | .526 (.344) | .755 (.734) |
| 1070301… | new, seed 1 | .731 (.718) | .1870 (.2269) | .367 (.344) | .762 (.734) |

Step minus board on all turns is +.018 [+.008, +.028] and +.013 [+.002, +.024]. On
fresh the head did not beat the board in every turn band: 13–18 is a tie (.771 against
.772), and which band falls short moves between sets of deals. Its slope is .50, too
confident at the ends. On language model games no head was fit on (381 games, both
seats) the step is .742 against .695, and with tactics on the fresh deals .723 against
.710. With `--learn-step-gain` the slope is 1.2 and the step .738 against .712 on new
deals, every band above the board, but the mean sits .056 high: on decks it has not seen
the head reads too much into them. No search has been run with either head yet.

`fit --weights bfloat16 [--update-rounding stochastic] [--state bfloat16]` keeps no
32-bit copy between steps. At lr 3e-4 plain BF16 costs .007 of step AUC; at lr 3e-5 it
stalls (validation Brier .1986 against .1885) because updates fall below BF16's step.
Stochastic rounding brings it back within .0001 of Brier, and BF16 Adam moments cost
nothing more. That is a head on fixed features; the trunk has not been tried.

`train_policy4.py` provides a separate, bounded action-head PPO path in
`policy_training4/`. It audits complete learner histories against recorded
stochastic probabilities in FP32 before fitting. House-only histories are
excluded from this audit; every observation of a learner history remains.
Raw conditional masks and provenance must be valid, not loader-invented defaults.
PPO admission requires `policy_provenance_version = 2`, certifying the exact
sampled-choice-to-action decoding gate. Version 1 predates that gate and is
rejected for PPO even if numerical probability parity passes; it remains
available for supervised imitation.
Terminal Monte Carlo outcomes (`gamma=lambda=1`) supply returns. The fixed critic
is a state baseline, not a judge assigning labels to individual moves.

Only candidate/pair action heads learn. Shared encoding, thinking, recurrent
memory, scalar and value heads remain bit-identical. At least 128 genuine choices
are accumulated per update by default, with one decision-count denominator across
all microbatches. Forced/no-choice answers cannot meet that minimum; zero-policy
and zero-gradient groups never advance Adam. Updates that exceed sampled behavior
KL restore both parameters and optimizer state. A final audit over all eligible
rollout decisions must pass before the changed policy is published; otherwise the
unchanged source is published with zero accepted updates. The candidate scorer
also reads attackers, payments and aliased menus, which carry no probability: their
drift from the source is held to the same limit per head, after each step on its
segments and at the end on all of them (`policy_training4/drift.py`, the runbook's
"Record, replay and admit PPO data"). This empirical guard
does not certify behavior outside the recorded states. See the
[Sharp-intensive experiment](history/trained-ai-v4-sharp-intensive-2026-10-25.md).

The v4 Python CLI remains `tools/trainer/train4.py`; its implementation is split
into `training4/` (driver, losses, validation and execution planning), and the
network into the `model4/` package. `--board-chunk 8` batches independent spatial
encodings across eight observations while retaining sequential per-seat memory
updates and the same batch lanes/unroll. Loss statistics remain on the device;
`--reference-execution` provides the previous synchronized loss path for checks.
Ordinary AdamW step counters stay on the CPU on resume; only capturable/fused
optimizers put them on the device. Optional `--fused-optimizer` is a measured
execution choice, not a change to the model/encoder contract. Freeze these package
directories as well as the top-level scripts when snapshotting a trainer.
`--compile-regions` additionally compiles the repeated transformer/thinking blocks
without changing checkpoint keys; it is optional and currently CUDA-verified.
`--compile-readouts` extends that choice to the recurrent update and the
candidate/pair/seat-value readouts; benchmark both cold compilation and sustained
throughput before enabling it for a run. The 54M comparison rejected this extra
mode: it was slower, hit recompilation limits and amplified BF16 differences.
`--cache-thinking-kv` optionally reuses the unchanged board's cross-attention
key/value projections within one multi-step decision. The projections retain
their autograd history and are discarded after that forward call; they never
carry across observations or optimizer updates. This adds no persistent model
state and leaves the portable ONNX inference path unchanged.
`--prune-unused-policy-heads` omits only policy branches absent from the current
frame's supervised loss. It keeps value/auxiliary supervision and every memory
update, including passive observations. Suppressed logits are placeholders for
training only; ordinary inference/export computes every policy output.
For frozen-trunk head training, a batch with no differentiable supervised loss
still advances the chronological memory, but does not call AdamW or advance its
warmup. Checkpoints distinguish consumed `step_num` batches from actual
`optimizer_updates`; metadata also records batches without an update. This
prevents passive observations from causing weight decay or fictitious learning
steps, and keeps resumed optimizer schedules aligned with real updates.
`--decision-chunk N` is an opt-in execution path: it first advances memory in
strict chronological order, then groups independent readouts using each frame's
own already-computed state. It requires grouped boards and dropout=0. Grouping
respects thinking depth and candidate/pair size; large candidate sets reduce
the group size instead of truncating choices. No future observation enters an
earlier decision, and gradients still traverse the full recurrent chain.
`--gpu-prefetch 1` adds one future batch on a dedicated CUDA copy stream, using
the loader's pinned RAM. Values 2/3 provide triple/quadruple buffering. Each queued
GPU input batch is limited to 128 MiB; oversized/unpinned inputs retain the
ordinary transfer/streaming path. Events establish copy-before-use ordering,
and allocator stream tracking prevents premature reuse of retired GPU buffers.
This is separate from the existing DataLoader CPU prefetch and filesystem cache;
benchmark the complete update before enabling it.
`--saved-activation-layers N` retains the last N trunk layers' intermediate
activations instead of checkpoint-recomputing them. It requires activation
checkpointing, defaults to zero and spends VRAM to avoid backward recomputation;
benchmark worst-case entity/candidate shapes before selecting it. It does not
change model weights, the loss or the recurrent memory contract.
`--offload-checkpoint-inputs` instead stores CUDA checkpoint inputs in pinned
CPU RAM and restores them for backward recomputation. It requires
`--activation-checkpointing`, applies to trunk and v5 relational checkpoints,
and leaves the default and CPU paths unchanged. It trades host RAM and transfer
time for VRAM without changing batch/unroll lengths, RNG preservation, the
full recurrent graph, model configuration or state-dict keys; existing
checkpoints remain resumable. Compiled CUDA/BF16 numerical parity is not
guaranteed: compare gradients and optimizer updates against a repeat control
before adopting it for a run.
`--async-checkpoint` stages one immutable CPU snapshot of `last.pt`, then writes
and atomically publishes it in a background thread. CUDA staging uses pinned RAM
and a copy stream. The next optimizer mutation waits for staging, while forward/
backward may overlap it. This relies on v4's forward not mutating model buffers;
models with running-statistic updates would need an earlier barrier. At most one
snapshot is pending, write failures propagate and normal/exceptional context
exit drains the writer. The default remains synchronous until measured.
Changing optimizer batch lanes is a learning experiment, not an equivalent
execution change: saved recurrent state and sampler cursors cannot be reassigned
to a new batch size. The benchmark's `--fresh-trajectories --batch-size N` resets
both at trajectory boundaries and reports valid frames/decisions per second;
its results alone do not justify a production batch-size change.
Benchmark continuation restores the checkpoint's sampler version, seed, epoch
and cursor before reusing its saved H. The old helper hardcoded seed 42, which
assigned that H to different trajectories for checkpoints trained with another
seed. Such a benchmark was not a valid continuation. `--sampler-seed` overrides
require `--fresh-trajectories`; incompatible or missing resume metadata is
rejected. Frozen trainers already checked their actual saved seed.
For learning pilots, `--validation-batch-size 8` keeps validation lanes and
per-head normalization fixed even when the training batch size changes. The
default follows the training batch size for compatibility. Resume checks this
scoring setting; old checkpoints implicitly used their training batch size.
Full optimized validation logs progress every 500 batches without per-frame
device synchronization.
Learner throughput levers (`training4/learner_options.py`), all off by default:
`--phase-profile PATH` writes per-phase step times for a warmup/measured window
(`--phase-profile-sync` waits for the GPU at each boundary, so phases are
completion times; without it they are the host's issue times), with NVML GPU
utilization and the card-naming steps' share. `--passive-grad-window W` keeps
gradient only on frames up to W before a decision of the same lane; the other
frames encode their boards under no_grad and detach their memory update
(burn-in), while value/auxiliary heads still train on them. With W covering an
unpadded unroll the update is bit-identical to the default.
`--window-burn-in B` trains only the windows `[decision - B, decision]`, merged
per trajectory and packed into `--window-length` lanes; each piece starts from a
stored H, so gradient never crosses a piece start. The stored H comes from a
no-grad pass of the current weights over every passive frame at each epoch
(`--window-state-refresh N` also every N updates); `--window-state-cache` reuses
the pass of the untouched `--init` weights (a JSON key beside a `.states` file;
an older Torch cache is refused unread). The stored H lives in a file in the
cache's or the run's directory, read and written with positional I/O, so it
sits in the reclaimable page cache and never in a process's resident set.
`--window-state-seats S` stores memory slots 0..S only (2 for duels, a third of
every slot; the other slots hold nothing any output reads, and a frame with a
seat beyond S fails); `--window-state-bf16` halves the store and rounds H.
The pass's loader collates only the board inputs and step flags
(`collate_boards`): workers hand every batch over through /dev/shm, and the
training collate pads every frame of a batch to its widest candidate list, so
one card-naming question made a 32 x 32 batch tens of GB there.
`--window-state-prefetch` (2) batches per worker wait there at most.
Before the pass the run refuses an estimate of its host memory above
`--memory-budget-fraction` (0.5) of the limit (`--memory-limit-gib`, else the
cgroup's `memory.max`, else MemTotal), an estimate of the largest loader's
/dev/shm use above `--shm-budget-fraction` (0.5) of this user's tmpfs quota
there (`--shm-limit-gib` tightens it) and a store above the free disk;
`--report-peak-rss` prints VmHWM, ru_maxrss and the cgroup's peak after the
pass and at the end, and the pass logs the user's peak /dev/shm use.
`python -m training4.state_pass_probe` runs the pass's loader alone on the CPU
and reports its batch sizes and /dev/shm use. `--window-entity-buckets` packs
pieces of similar size together. These runs start fresh from `--init` only.
`--vectorized-rule-closure` builds the active rule closure's index arrays with
numpy (identical tensors). `--skip-final-validation` is for throughput probes.
Bundle distillation (`training4/distill.py`, `training4/partial.py`), off by
default and for fresh `--init` runs only: `--distill-bundle` reads
`bundle_distillation_v1` datasets, whose policy targets hold R, the tactical
layer's answer with the bundle, at the recorded seat's decisions, and whose
header flag bit 7 marks N != R (N, the net's greedy answer). Such a dataset is
refused without the flag, and the flag refuses any other dataset. The loss is
cross-entropy to R at `--distill-kinds` (pending kinds, priority = 0 by default)
where N != R, plus `--distill-kl-weight` times KL to the frozen `--init` policy
everywhere else (those kinds where N = R, other single choices, subsets and
pairs per free entry, the scalar's squared distance); each term is logged.
`--checkpoint-selection distill_n_ne_r` keeps the snapshot with the highest
top-1 agreement with R where N != R at the distilled kinds; validation reports
that agreement per group, every KL and the value's drift from r1. What learns:
`--train-policy-head-only` (stage A, the candidate head), `--adapter-on-candidate-head R`
(stage A, a rank-R update of `cand_scorer.0` merged into its weight in every
saved checkpoint, so exports keep the plain architecture),
`--trainable-trunk-from-layer L` (stage B, layers >= L, thinking block and
heads; no gradient is recorded below L) and `--freeze-value-head`. With the
trunk frozen the reference reads the student's own boards and memory, and the
decision-window learner's stored H stays exact, so it is computed once.
Stage B with `--compile-regions` and `--activation-checkpointing` needs
`--saved-activation-layers` of at least `layers - L`: every trunk layer shares
one compiled code object, frozen and trainable layers fill its cache with a
graph per requires_grad and shape case, and on CUDA a backward recompute ran
another graph than its forward (a `torch.utils.checkpoint` metadata mismatch).
Keeping the trainable layers' activations means no compiled layer is
recomputed (more GPU memory, no recompute time). A distillation run prints
`[distill] epoch` with the epoch's terms and validation's agreement with R
(the `[train4] epoch` line's behaviour-cloning terms are unused there), and a
run shorter than 25 steps still prints its step line and terms.
`--distill-subtypes cast,pass,instant_their_turn,spend` narrows the
cross-entropy to those subtypes of the distilled kinds; their other subtypes stay
under their own reported KL (`kl_kind_out_of_scope`), and validation reports the
`N ≠ R` agreement per subtype while selection keeps the pooled scope. Single-choice
target questions join the same way: with `--distill-kinds 0,8` (priority,
ChooseTargets) and the subtype `target`, which the data side sets only where
`side` or `aim` fired, they get cross-entropy to R; other target questions carry
no subtype and stay under the KL.
`--distill-group-weights mass=2,...` weights a cross-entropy row by the product
of the weights of the rule groups that fired there (others 1). Frames carry the
subtype and the fired groups as JSON step fields (`distill_subtype`, `fired`) or
in an optional BST4 trailing block `BDX1` (u8 subtype, three reserved bytes, u64
group mask), indexing `meta.json`'s `bundle_distillation.subtypes` and `.groups`.
`--distill-out-of-scope ce-n` (default `kl`) holds the distilled kinds'
out-of-scope single choices at N, r1's own top-1, by cross-entropy weighted by
`--distill-out-of-scope-weight` (default 1), its own term `ce_n_out_of_scope`
beside `ce_r`; their KL is still reported but no longer trained. Round 0's
head-only arm A, with the KL there (0.18 at the end), moved the shared head off
those answers (out-of-scope top-1 to R 73.8 to 45.2 %). For the distilled kinds'
single choices, validation reports by group and subtype the student's
agreement with N (`_top1_n`), the share it answers neither N nor R
(`_top1_neither`), r1's own agreement with R (`_r1_top1_r`) and where r1's top-1
disagrees with the recorded `N ≠ R` flag (`_n_flag_mismatch`).
`python -m training4.distill_audit` computes the same for a checkpoint on the
CPU, over every k-th validation trajectory, with the actions (by the candidate's
priority column) the student moved to where it answers neither.
`--distill-coarse {act,class,act-exact,act-best}` teaches the priority decisions where `N ≠ R`
by a group of answers: `act` splits pass (PassPriority, CancelCast) from acting
(tap, cast, activate, land, other), `class` takes the six coarse classes
(rule `coarse_class_v1`). Where R's group differs from N's, cross-entropy to
R's group on the student's summed probability of it (`ce_coarse_r`), so both
directions are taught (R acts where N passes, R passes where N acts). Inside
one group a `cast` decision keeps its cross-entropy to R (which spell); any
other gets cross-entropy to N's recorded candidate (`ce_fine_n`: a tap's source
or order). The KL keeps `N = R`, and target questions keep their cross-entropy to R.
`act-exact` groups as `act`, but where R acts and N passes `ce_coarse_r` is the
cross-entropy to R's own candidate: the summed act mass can rise while it stays
spread over equivalent taps and the single pass keeps the top-1 the net plays
(A″ acted at 1.4 % of those validation rows). `act-best` there takes
`-log(p_best_act / (p_best_act + p_pass))`, which moves only the student's
leading act and the pass group and is below `log 2` exactly when an act is the
top-1. `python -m training4.direction_probe` checks both directions on the
CPU: `capture` (whole validation trajectories) or `capture-windows` (sampled
training decisions, each from its stored window state) keeps what the
candidate head reads at those rows (under `--train-policy-head-only` the same
for r1 and every student from it) and counts where a grouped decode (act or
pass by group mass) would change r1's top-1; `evaluate`, `show` and `fit` (the
overfit test, with or without the L2 anchor) use the head alone. The
classes come from the dataset's sidecar `bundle-distill/coarse-classes.*`
(written by the data side, outside the shards, so the store's fingerprint and
a window-state cache stay valid): one class per candidate of every labelled
priority frame, joined by (game, seat, cursor). The candidate features alone
cannot tell a mana ability taken through `ActivateAbility`. A labelled priority
frame the sidecar misses or contradicts fails the run. Validation reports the
coarse confusion (R's class against the student's top-1 class) over every
labelled priority decision and at `N ≠ R` (`val_distill_coarse_confusion`,
`_n_ne_r`, `val_distill_coarse_top1_r`), and act/pass agreement per direction.
It also follows R's acting chains (`ChainCounter`): a chain is a run of
labelled priority decisions of one trajectory where R taps, casts or activates;
its start follows a pass of R's, and R's land drops (which the student keeps
making) neither start, continue nor end one. At the start, mid-chain (teacher
forced), where R passes and at R's land drops,
overall and by subtype and class (`val_distill_chain_by`), it reports the
student's top-1 against R and N and how often the student and r1 act, plus
the share of chains the student, and r1, act through
(`val_distill_chain_completion`, `_r1`). Round 0's head-only arm A started 3.6 %
of R's mana chains against r1's 62.6 % and acted through 3.2 % against 59.4 %;
in play its casts fell to 5.4 % of r1's.
The offline pre-gate (`distill.pregate`) fails a run whose student starts
chains less than `MIN_RATIO` times as often as r1 on the same rows
(`val_distill_pregate_start_act_ratio`), or passes where R passes less than
`MIN_RATIO` times as often as r1 (`val_distill_pregate_pass_ratio`). It runs
three ways, each exiting 3 on failure:
- `--pregate-chain-start MIN_RATIO` on train5, after the checkpoint is saved;
- `python -m training4.pregate --model DIR`, which reads `meta.json` in a
  second, as a stage after the export and before any play gate;
- `python -m training4.distill_audit` on a checkpoint from an older run.

Two diagnostics follow the pass drift. At chain starts, validation and the
audit report the mean margin of the best pass logit over the best acting
candidate (`val_distill_chain_start_pass_margin`, `_r1`, by class in
`val_distill_chain_margin_by`; positive: passing leads). Training prints the
same margin over the chain starts it trains on as `[distill] drift` every 25
steps and in `[distill] epoch`; the sidecar marks those frames
(`coarse_chain_start`). `python -m training4.trained_balance` rebuilds a window
run's epoch from its sampler (seed, lanes, entity buckets; the per-piece
entity counts from its window-state cache) for the batches it consumed. It
counts, per subtype, the cross-entropy frames each loss mode (`kl`, `ce-n`,
`act`, `class`) gives an acting or a passing target, decoding no frame and
running no network.

**The house teacher** (`--distill-bundle --distill-teacher house`,
`training4.house`) reads `house_distillation_v1` datasets: the same layout with
R := H, the gen-7 house expert's answer computed with foresight on a fork of
the game for the student's seat (fair levels only), at every decision the
recorded seat answers; the meta's `bundle_distillation.teacher` names the
expert. Each teacher reads only its own contract. Every labelled kind is
taught, each term the mean over its rows, all printed apart and per pending
kind (`[distill] train {..., "kinds": {name: [mean, rows]}}`, also in
`[distill] epoch` and `val_distill_kinds`):
- N ≠ H at priority, where H's act/pass group differs from N's: H acts,
  `-log(p_best_act / (p_best_act + p_pass))` (`ce_h_group`, act-best: round 0's
  overfit showed the summed act mass rising while spread over equivalent taps);
  H passes, `-log P(pass group)`. Inside H's group, where it offers more than one
  answer, H's exact candidate, `-log(p_H / P(group))` (`ce_h_within`), which
  moves no mass between the groups;
- N ≠ H at every other single choice (mulligan, targets, cards, modes, mana
  abilities): `-log p_H` (`ce_h_single`); at subsets (attackers, multiple
  targets) and pairs (blocks), binary cross-entropy to H's mask on every free
  entry (`bce_h_subset`, `bce_h_pair`); at numbers, the squared error to H's
  normalized value (`sq_h_scalar`);
- N = H: KL to r1 at every head (`kl_distilled_n_eq_r`, `kl_subset`,
  `kl_pair`, `sq_scalar`), times `--distill-kl-weight`;
- `--distill-value-weight W`: W times the value readout's squared distance to
  r1's at every frame (`sq_value_r1`, always reported), for a trainable trunk
  under a frozen value head.

The groups come from the coarse-class sidecar (CancelCast passes), else the
candidates' action columns; N is the sidecar's recorded answer, else r1's top-1.
Arm a is `--train-policy-head-only --train-pair-scalar-heads` (the candidate,
pair and scalar heads learn; the trunk stays shared with the reference); arm b
is `--trainable-trunk-from-layer 8 --freeze-value-head --saved-activation-layers
4 --distill-value-weight 1`. Neither takes `--anchor-l2`: round 0's overfit
showed the 0.15 anchor capping the act direction at about 61 % on the training
rows themselves, and here the KL at every N = H decision of every kind (most of
the labels) holds what H does not teach, the value term holds the value
readout, and validation's agreement at N = H shows any drift. Validation (and
`distill_audit` on a held-out set) reports per kind the student's and r1's
top-1 agreement with H at N ≠ H and at N = H (`val_house_top1_n_ne_h`,
`_by_kind`), the chain-start act rate of the student, H and r1 where H's last
priority answer was a pass (`val_house_chain_start_act`, `_h`, `_r1`; the
chain counter's `opportunity` rows), whole-chain completion, the pass share at
priority of each (`val_house_priority_pass_share`, `_h`, `_r1`), and the gate
(`house.house_gate`, `val_house_gate`). At priority many N ≠ H rows are the
same intent through other mechanics (another mana source; H casting with
automatic payment where N taps first), so priority at N ≠ H is split by H's and
N's coarse class (`val_house_priority_n_ne_h_by_pair`) into exact, same class,
same act/pass group, and `within` (the student's best candidate inside H's
group is H's). The gate reads agreement at N ≠ H of at least 70 % with
priority by act/pass group and every other kind exactly
(`val_house_gate_top1_n_ne_h`; the raw exact top-1 beside it), and the
student's chain-start act rate at least 0.9 times H's (one-sided, since
passivity was round 0's failure; above 1.3 times the verdict says
`more_active_than_teacher` and the play check judges it). At free priority
(sidecar version 2's flag: no cost owed; else every labelled priority) it sets
the pass and chain-start (tap, cast, activate) shares of the student's top-1,
H, N and what the seat played side by side (`val_house_free_priority`): before
training the student is r1, so this is H against the behaviour. It selects
checkpoints on the gate's agreement; `[distill] epoch` carries the student's
agreement with H at N = H per kind (`val_house_top1_n_eq_h_by_kind`), the drift
watch; `training4.pregate` and the audit print `[house-gate]` and exit 3 when it
fails. `distill_audit --split train` reads the training games.

In stage B the r1 reference runs only its own layers from L on, on the inputs the
student's layer L received.
**With the deliberation block** (arms "A + block" and "B + block"): add
`--thinking-revision 2 --thinking-warmstart --think-supervision
--deliberation-steps 4 [--thinking-lr RATE]` to the stage's own flag. The block
trains wherever the candidate head trains (`partial_training.deliberation =
trains`); it sits after the heads, so in stage A the reference still shares
boards and memory. Its per-step terms take this loss's targets
(`distill.thinking_terms`): R in scope where N != R, r1 everywhere else, at
single choices and subsets; no consequence term. The reference's own block is
switched off, so it stays r1. A block the warm start has just attached is left
out of `--anchor-l2` (it has no trained value to stay near) and keeps weight
decay; `--thinking-lr` gives it its own rate. `--train-thinking-only` trains the
block alone and combines with no stage flag. Validation adds
`val_distill_think_top1_r_at_n_ne_r_by_step`: the share of in-scope N != R
decisions each step answers as R (step 0 the heads' first proposal, the last
step the selection metric), and the training log's `[think] right_by_step` is
the same share on the training batches.
`last.pt` also records `last_validation_step` and `last_validation_metrics`;
metrics apply only to that step, which may precede its latest optimizer step.
`net.pt` is now selected by validation policy loss by default. The previous
`policy + 2*value` criterion remains explicit `--checkpoint-selection combined`
for controlled comparisons; it is not a playing-strength criterion.
`--validate-initial` includes the unchanged initial weights in snapshot selection.
Loss version 2 removes forced single-option rows from the policy denominator,
while retaining their observations and value/auxiliary targets. Exact resume
rejects a different loss or selection protocol. `--init` starts a new experiment
with transferred weights and fresh optimizer/memory. Validation additionally
reports `val_choice_nll`, `val_choice_top1_acc` and `val_choices` over supervised
single-choice questions with at least two legal candidates. Optional passes count;
forced non-pass answers do not. The historical `val_active_top1_acc` means
non-pass labels and is retained only as a separately named comparison metric.
The current converter already omits forced policy rows; the full 24 October
bootstrap audit found none. This is defensive loss validation, not an explanation
of that run's weak match results. Older/other producers can differ; re-evaluate
both checkpoints with the same validator for a versioned comparison.
Evaluate unique parameter sets: a resumed run may keep the same earlier best
checkpoint while `last.pt` contains newer weights worth a separate diagnostic.

The v4 converter streams complete games instead of retaining all encoded frames
of a game in RAM. An initial replay verifies every recorded state hash and
derives terminal training labels. Feature encoding then retains one pending
frame per seat for next-observation targets; actor inputs still come only from
that seat's current view. Each game is compressed privately, closed and published
under `ready/` only after successful replay, semantic-reference and coverage
checks. A failed game never becomes a ready training shard. `--schedule-seed`
mixes the processing order reproducibly without changing game IDs or splits;
`--package-steps` is a consumer size hint, not a per-game truncation limit.

`package_ops4 prepare` groups only complete training games and builds their
random-access caches on the CPU. `package_ops4 consume --manifest PATH` runs
only the explicitly declared, bounded training command under the shared GPU lock.
`ready.json` follows gzip integrity, cursor continuity and terminal checks;
version 2 also seals every shard and catalog asset by content hash.
The default queue holds two unconsumed packages (current and next); whole games
may exceed the requested frame count. Raw shards are hard-linked, and no running
dataset is modified. Package mixing uses available frame shares per source run,
seeded game order (`--seed`) and whole-game virtual finish times. It must not
re-sort a ready backlog by game ID: IDs follow source runs, producing blocks of
duels followed by large tables. Source balance is approximate because games are
indivisible and readiness can vary; manifests record the exact selected games.
`--validation-data` reuses a separate fixed validation set
with the same rule catalog. The consumer manifest declares its literal training
arguments; it never infers the retired curriculum recipe or chooses a bootstrap
checkpoint from validation scores. V4 `--init-state last.pt` transfers weights
and Adam state to a new package, resetting sampler lanes and recurrent memory;
v5 package optimizer continuation remains unsupported. Exact mid-package continuation remains `--resume`, which
requires matching training/validation fingerprints. This pipeline currently
distills recorded house games; fresh on-policy RL additionally needs policy
generation barriers and verified behavior probabilities, not arbitrary stale
packages. See the structured-encoder log for active jobs and measurements.

Training sampler version 2 balances whole trajectories by segment count across
persistent lanes, then shuffles their order independently within each lane.
It never reads outcome labels, drops tails or moves a live recurrent state to
another lane. Validation retains its existing fixed grouping. A measured
1,025,727-frame package previously ended with 637 single-lane updates and 500
consecutive winner-only updates; balancing reduced its 4,683 batches to 4,031,
with 99.93% lane occupancy. This is a batching correction, not a measured gain
in playing strength. Exact resume requires the same sampler version and seed;
older checkpoints can transfer weights/Adam via `--init-state` with fresh lanes.
This sampler transfer does not imply that an old loss version can resume exactly.
`deck_catalog4` also exports held-out-card presence across all deck sections,
including the sideboard and commanders, so new imports cannot silently move
held-out cards into training.

Composed copy abilities now use `PublicObject.ability_sources`: runtime ability
indices are mapped to their original printed/token source and exact quoted copy
modifier. A copied Effigy mana ability must not select a nonexistent ability of
the copied Goblin Striker or Thrun. The card catalog exports `/copy/N` roots for
quoted `CopyOnEnter` abilities. Its changed digest requires catalog refresh,
fresh export and replayed feature data; old frozen experiments stay unchanged.
Unresolved future provenance still rejects a game instead of silently discarding
the ability. Both the whole copied object and its selected action carry these
public references; unknown/face-down objects do not expose them.

The native `paired_eval4` binary in `baylee-train-ops` compares completed model evaluations case by
case against the same opponents. It verifies the frozen engine/deck hashes,
protocol, complete seed/deck/focal-seat set and repeated house-baseline outcomes.
It reports improvements, regressions, ties and unknown capped games, with
uncertainty clustered by table. `summarize_eval4` and paired reports declare the
fixed bootstrap stream as `splitmix64-rejection-v1/20261023`. Analytic estimates,
censoring bounds and independent-table bounds preserve the earlier definitions;
finite bootstrap draws differ from the archived NumPy stream. Losing deals remain included; two policies
losing a game does not establish that it was unwinnable. Fixed-start comparisons
control luck better than unrelated win rates, but actions can change later
draws. Keep final seed/deck holdouts separate from repeatedly consulted tuning
suites and complement match results with view-only tactical regression cases.

**Reading the games (`gamelog4`, feature `llm`).** Win rates say how often,
not why. `gamelog4 deals --summary S` lists the deals of an eval4 summary
with a house baseline where the net lost and the house, playing the same
seat of the same deal, won (`--which won|all` for the others).
`gamelog4 show --run R --game N` replays one game of the `--record-out`
directory: both boards and hands at each turn's start, the game's log
lines as the net's seat was told them, and every answer of that seat
marked `Net`, `Search`, `House` or `Forced` from the rollout sidecar, with
names and controllers (`White Knight/P2`); a passed priority lists what
else was legal (`cast?` for a card castable only while paid for, whose
mana is not checked). `gamelog4 patterns --run R --summary S` replays the
selected games on several threads and counts what each spell or ability
was aimed at, the net's own objects or itself against anything else, and
the net's own second main phases passed with a castable card or a land in
hand. In a run with distillation labels (`eval4 --distill-labels GROUPS`,
played with the same groups), `show` marks every answer the tactical layer
changed with who changed it and what the net would have answered
(`‹layer:scalar; net: ChooseNumber(14)›`), and `gamelog4 deciders --run R
[--summary S] [--focus NAME]` counts, by the card each answer is about, who
made it: `net` (its own greedy answer was played), `layer:<part>` (the part
`--choice-guard tactical-<part>` switches), or `rule:<groups>`; without a
summary it reads every game the run has played so far. A record is
omniscient, so this is for studying the net, never for a
seat. Measured on `s1r` (`dev1024`, 3 November 2026): 221 deals lost where
the house won, 76 the other way round; the net aims removal at its own
permanents about as often as at the opponent's (Swords to Plowshares 39
own / 20 other, Disenchant 14 / 1, Weight of the Underworld 13 / 4, Hero's
Downfall 8 / 5) while Lightning Bolt goes almost always elsewhere (7 / 111);
a Disenchant with no other target destroyed the net's own Fellwar Stone.
The search cannot correct this: it searches priority roots only, and
targets stay the policy's.
The optimized validator uses the same metric definitions with device-side
reductions and float64 accumulators. Grouped BF16 execution has normal rounding
differences; verify gradients, full validation and actual game results.

Baylee's own Magic AI: a net that knows every card by its `CardIndex` alone,
reads only what its seat may see, scores only the answers the engine offers,
and runs on a player's CPU, GPU or NPU. This is how it is built, what its
interfaces promise, and where it stands. Code: `crates/baylee-train` (Rust) and
`tools/trainer/` (Python). Data and checkpoints live outside git
(`~/baylee-data/` on the training PC).

## The pipeline

### Tables with modes

Until a model is trained on table modes, the record converters exclude
games with any mode before emitting examples, including games that only
start with five lands. A live seat still uses its net. The face-up plane
is a command-zone entity and the roll an ordinary granted action, with
no new tensor columns. The generation 42 house policy chooses rolls and
the taps to pay for them. If it declines, the net chooses from the other
candidates. A strict seat checks a house answer against the same rule and
the actual offer. A roll's new price is part of the pending question hashed
by the repeated-view guard. Plane rules are absent from ordinary model
catalogs. The encoder keeps the plane and its triggers on the board and
leaves their unlearned rule references out of the model input.

### Recorded games

```
selfplay ──records──▶ convert ──columns──▶ train_value / train_policy ──▶ export_onnx ──▶ arena / client
(Session, house AI)   (replay + encode)     (PyTorch)                      (score tables)   (ort, Rust)
```

1. **Which cards.** Training deals fully read catalog cards with
   `Coverage::Implemented` or `Coverage::Generated` (`baylee_train::working`).
   The set's SHA-256 stamps every run. A deck containing a card outside the
   pool can use `--working-only` to replace it with a basic land from the deck.
   `xtask deck-check` measures the tested pool for deck certification.
2. **Games** (`selfplay`): every chair the house's, hosted by a `Session`, so a
   record is what a gateway keeps. Stopped by an answer cap (100k) and a wall
   cap (15 s, checked after every answer past half of it); stopped and panicked
   games are findings with a replayable record (`--name --only` replays one game
   byte for byte; `inspect` names where it stopped), never data.
3. **Decisions** (`convert`): each record is replayed with the hash checked after
   every input. A record that no longer replays was played by other rules (a card
   changed) and is refused whole — that is how a dataset drops the games a change
   touched. Each answer becomes one or more steps (see Encoding), written as flat
   column files a trainer memory-maps.
4. **Training** in PyTorch on the 4070 Ti (WSL2; `torch.compile`; CUDA graphs for
   inference).
5. **Export** of the fixed-shape part of the net to ONNX, checked against torch on
   held-out decisions before it is kept.
6. **Play** through ONNX Runtime from Rust (`netplay`, feature `onnx`): the net
   takes a chair (`Session::take_over` → `view_for` → `act`), exactly as a socket
   player would.

## Encoding (versioned: `features::ENCODER_VERSION`)

A decision is what the house AI answers from (`Session::agent_view`): no clock,
no policy acts, no teammate's hand. Hidden information is never an input to the
actor; the omniscient half (other hands, library tops) is written apart, for the
training-only critic and auxiliary heads.

- **Entities**: one row per object the seat sees (hand, stack, battlefield,
  command, looked-at, revealed tops, graveyards, exile), at most 256, the objects
  the question offers kept first. 38 raw columns: zone, controller and owner
  relative to the seat, status bits, types, colours, mana value, P/T, loyalty,
  damage, counters, relations as row numbers (attached to, attacks, blocks,
  targets), what the question offers to do with it, 128 keyword bits.
- **Card ids**: `CardIndex + 1` (0 is padding), one id for an object the seat may
  not identify, then the registry tokens. The embedding is sized for all 33,694
  ledger rows from the start; a new set adds rows, never layers.
- **Globals**: turn, phase, step, who is active and asked, question kind and
  answer count, per seat life, poison, energy, zone sizes, mana pool.
- **Options** (v2): every answer a `Pending` offers is a triple `(head, a, b)` —
  a fixed answer, something done with one object, one of its abilities, a pair of
  objects, an attacker and a player, a player, a colour, a creature type, a
  number, a way to cast (`policy.rs`). No option cap. A multi-pick answer is a
  sequence of single picks plus "done", the picks so far marked on their rows;
  `policy::assemble` puts picks back into one `PlayerAction` (tested as the exact
  inverse of `policy::steps` over whole games). `Arrange` and numbers above 63
  are not answered by the net yet and are counted per kind.
- **v3** (`features3`, `convert3`, `dataset3.py`, `model3.py`, `train3.py`,
  `export_onnx3.py`, `netplay3`). v2 stays as it is for the nets trained on it,
  and the arena plays either.
  - **Piles and runs.** Objects that differ in nothing a player reads are one
    row with a count and a picked count. The grouping key is the client's own
    (`PublicObject::summary_key`) together with the zone and what the question
    offers for the object. Objects keep a row of their own when others point at
    them or they point at others (combat, attachments, targets), and when they
    are face down. Consecutive identical stack items are one row. Grouping comes
    before the entity cap, and offered rows before others. A tested case: 300
    Forests offered for mana are one row where v2 dropped some. A pile's option
    stands for its lowest unpicked member, so a label never depends on which of
    two identical objects the house took.
  - **Seats** are rows of their own, up to 8, in turn order from the deciding
    seat. Each has its side, whether it is still in, whether it is active or
    asked, life, zones, commander damage and mana pool.
  - **The deck list.** The deciding seat's own list, and per card how many it
    has not seen yet (hand and owned public cards count as seen), read from the
    view alone. No other seat's list is an input. The critic's half has every
    seat's list and what is left of it in each library.
  - **Cards by structure.** The dataset carries the card table
    (`cardwalk::features`, one row per pool card and registry token). The net
    adds the projected structure to the id embedding. It replaces 40 % of ids
    in training by one "unseen card" vector, so a card it never saw is read
    from its structure. The export folds both into one table and gives every id
    that training never met the unseen vector.
  - **The value is a distribution over the seats.** Labels: the winners share
    it (a team alike); in a draw, the seats still in do. The deciding seat's
    win chance is the sum over its side, at any table size.

## The net

An entity transformer: every object a token (card embedding + its state), the
globals one more token (plus, for the policy, the house profile asked for), a
transformer encoder over all of them (pre-norm, no positions: order means only
what the cap keeps). Heads:

- **Value**: the win chance of the deciding seat, from the globals token. It is
  the win-chance bar and the critic's baseline.
- **Policy**: scores each option triple — fixed answers and parameters off the
  globals token, verbs and abilities off the object's token, pairs by a bilinear
  form of two tokens (`PolicyNet.tables` + `PolicyNet.score`).
- Later: the privileged critic (training only), auxiliary heads (opponent's hand,
  turns to the end, their next action), a GRU memory once the log rule is decided.

The profile input is the level knob at play time (novice … expert). Imitation
tops out at the house's own level; any level above expert comes from RL and is
labelled only once measured.

## A trampler's damage

`HouseRules::divide_trample` is set and stored as `order_triggers` below, so
training and evaluation play without it and nothing the net has seen moves. At a
table a share of a trampler's damage is a `NumberPrompt::CombatDamage` like any
other: its prompt-kind code stays 7 and `lethal` is in no encoder. `convert4`
treats it as it treats every share, left to the house and no training data.
`netplay4` answers it as the other shares, and takes `lethal` from the question,
which also covers the last blocker: there it leaves the rest to go past them.

## Colorless mana first

`HouseRules::colorless_pays_generic_first` (06.12.2026) has the engine spend a
pool's colorless mana on a generic cost before its colored mana. It is on only
at a new table and a ranked duel (`new_table`, `ranked`), and asks nothing: it
changes which floating units a payment spends, never what is offered.

- **Training and evaluation pay as before.** Self-play, `preset_for` and
  `preset_for_all` keep `HouseRules::default()`, `eval4`'s ranked duels pin the
  rule off beside their ranked rules, and the collector's duplicate matches
  build on `for_a_table`, which leaves it off. Their records and hashes are what
  they were, and every record from before the rule replays unit for unit.
- **Records of tables and ranked duels from 06.12.2026 have it on**: people's
  games, and the collector's games in rooms it opens through the gateway's
  lobby (`HouseRules::new_table`). `convert4` replays such a record under its
  own preset, so its states hold the pools the game really had; after a
  payment out of a mixed pool that is more colored mana left floating than the
  old order left. No encoder reads the rule, and no new input was added: the
  net sees the pool, as it always has.

## The order of triggers

The net is not asked what order its triggers go on the stack in, and its numbers
do not move:

- **Training and evaluation play without the question.** Self-play, `eval4` and
  every other preset built by `preset_for` or `preset_for_all` keep
  `HouseRules::default()`, where `order_triggers` is off, so their records and
  hashes are what they were. Only a table sets it (`HouseRules::for_a_table`).
- **A seat of the net at a table keeps the order offered.** `netplay4` answers
  before it encodes anything (`fallback::unsupported_choice_answer`, as for a
  band), with `SourceKind4::House` and no policy probability. It is the order
  every game it trained on played.
- **Collector games have it on**, being real rooms with language models in them.
  `convert4` reads such a record: a trigger-order step counts as forced, so it
  leaves no training step and no unencoded decision, and the model's order shows
  only as the stack it made. `a_game_that_asked_the_order_of_triggers_converts`
  holds it. Rows of the question are not in `ObservableView`, so they move no
  observation hash.

## Interfaces that stay fixed while the net grows

The owner asked that size never become a problem. Size is configuration; the
interfaces are what must not move silently.

1. **Size is configuration, not code.** Width, depth, heads and feed-forward
   width are a `Config` saved with every checkpoint and read back on load; the
   ONNX export records them in `policy.onnx.json`. The Rust player reads every
   shape from the model file (the pair width from the `pair_a` output, the
   entity count from the export's metadata) and assumes no size.
2. **The export interface is versioned**: the encoder version, the table
   layout (`PolicyNet.TABLES`, in order) and the entity count travel in
   `policy.onnx.json`; a loader refuses a mismatch. A bigger net drops in with
   no Rust change; a changed encoding is a version bump.
3. **Retraining stays cheap.** Records are kept and the converter is
   deterministic, so any net can be trained again from scratch. To grow in place:
   function-preserving widening and deepening (Net2Net: new layers start as the
   identity, widened units split), or distilling the old net into the bigger one
   before RL.
4. **Size is chosen by measurement**: trunks of about 5M, 20M and 60M on the same
   data, compared by held-out loss, calibration, agreement and win rate against
   compute; the report says where the curve flattens. The teacher trained here can
   be as large as that says; what ships is a distilled student.
5. **Headroom (the owner's 33 %)**: the deployed student is chosen so that a net
   one third larger would still meet every level's decision-latency budget on the
   reference laptop's CPU path (the laptop: Ryzen 7 PRO 7840U, 8 Zen 4 cores). The
   margin sits in the budget, so the net can grow by a third later without
   missing the target.

## Card verification levels

`cargo run -p xtask -- verify` (`xtask/src/verify.rs`) measures evidence
for card behavior at these levels:

| Level | Evidence |
|---|---|
| L1 | `Coverage::Implemented`: every clause of the card was read |
| L2 | and `validate` reports nothing for its file |
| L3 | and the engine's test code names it |
| L4 | and every ability of it fired in a test, no mechanic it uses is untested, and it leaves the battlefield clean |
| L5 | and removing any one of its abilities makes one of its tests fail |

L4's mechanics part is read now (`--coverage`, `xtask/src/mechanics.rs`). The
engine's rule tests run under `cargo llvm-cov` without the per-card tests.
`syn` reads the engine's `match` arms, `if let`s and checks on each DSL variant a
card can hold. A variant is tested where all of its sites ran, partly where some
did, untested where none did. Code that faces the AI rather than the rules
(`engine/decision.rs`), hashing and formatting are no evidence. The report
ranks what is missing by the house-deck and L3 cards that use it, and names the
functions whose arms never ran. A static's layer counts as structure: its
modifier decides it (`Modifier::layer`), and the modifier is the mechanic.

L4's firing part and L5 read the engine's test hooks (`docs/cards/verification-hooks.md`,
`xtask/src/hooks.rs`). `--ability-log <dir>` is a run of the engine's tests with
`BAYLEE_ABILITY_LOG=<dir>`. A card's abilities have all fired when every entry of
the pool inventory that a door logs appears in some test's file. An entry no door
logs (ward, toxic, …) passes when the rule tests run its variant. `--mutate`
replaces each ability of every L4 card by nothing (`BAYLEE_MUTATE`), one process
per ability, and runs the tests that fired the card. The card's own tests run
first; the five pool-wide sweeps run only if those let the mutant survive. The
card is L5 when every mutant is killed. L4's leave part has no hook yet. The
report says so, and grants L4 without it.

```text
cargo run -p xtask -- verify --coverage <llvm-cov export> --ability-log <dir> --mutate
```

Numbers on main (2026-09-30), without the hooks:

- The pool: 2716 cards, 2242 at L1, 2242 at L2, 2241 at L3.
- Of 387 variants the pool uses, 304 are tested, 49 partly, 11 untested and 23
  unsited (no engine code names them, for instance `ActivationTiming::InstantSpeed`,
  which is the absence of a restriction).
- Of the L3 cards, 2227 use no untested mechanic, and 762 use only fully run ones.

With the hooks (`c42/engine-verify-hooks`, not yet on main):

- The pool: 2749 cards, 2293 at L1, 2293 at L2, 2292 at L3, 2210 at L4 and 1855 at
  L5. L5 took 16.5 minutes for 2819 mutants.
- Of the 383 mutants that survive, 328 remove a mana ability. The only test that
  fires those abilities takes its expectation from the card itself, so a mutant
  that removes the ability also removes what the test expects.

The fuzzer (`bin/fuzz`) plays decks generated from the L3 pool. Half of each
chair's answers are picked at random among what the question offers, and the
house gives the rest. It reports:

- engine panics;
- offered answers the engine refuses;
- refusals that change the game;
- records that do not replay;
- games that do not end.

`--only N` plays a finding's game again, move for move:

```text
cargo run --profile selfplay -p baylee-train --bin fuzz -- --games 10000 --out ~/baylee-data/fuzz/f002
```

Against the engine fixes of `c42/engine-karn-targets`, 10,000 games left two
kinds: mana abilities of two-basic-type duals, and blocks of a menace attacker by
one creature. The second is a constraint `ChooseBlockers` does not state yet.

## A profile-guided build

The training binaries, `eval4` and `convert4`, can be built from a profile of a
collection: `cargo tools pgo baylee-train` (`baylee_pgo::TrainingPlan`). The owner
approved it for the collections, evaluations and conversions on Colab.
It takes the steps of `docs/releasing.md` §"Profile-guided builds" and keeps their
rules. It needs no GPU.

What it gains is the rules' share of a run. PGO took 27 to 32 % off the engine's own
time on the build PC, and as much on two shapes the profile never saw
(`docs/dev/perf-baseline.md` §"What a build for one CPU gains"). Those numbers leave out
the net. A whole `eval4` run with the net against `sharp` gained about 2 % of its wall
time and 7 % of its CPU time, because that run kept only two cores busy and the
engine was not what limited it. The command prints how long the plain and the
profiled binaries took for the proof's games on one thread. That is a reading, not a
benchmark: measure the run the binary is for.

**The selection.** Each binary is built as a training runtime builds it
(§"Bringing a model onto a new catalog, step by step"): `eval4` with
`-p baylee-train --features onnx-cuda --bin eval4`, and `convert4` with
`-p baylee-train --bin convert4`, which links no ONNX Runtime. A binary has the same
selection in all three of its builds: instrumented, profiled and plain. Otherwise
the crate hashes differ, and with them every mangled name, so the counts match
nothing. The two `cargo` runs of one kind share a target directory
(`target/pgo-baylee-train/generate`, `…/profiled`, `…/plain`), so a crate both
binaries select alike is compiled once, with the same flag either way. All three
directories are emptied first. That includes the plain one, because the records
carry the build's stamp (`baylee_build`). A used directory can keep a stamp the tree
no longer has, since its build script runs again when the commit moves, not when the
tree is edited.

The flag reaches the workspace's crates alone, through `RUSTC_WORKSPACE_WRAPPER`.
The ONNX Runtime is a downloaded library and gets none, so what the profile shapes
is the engine, the house, the encoders and the records.

**The workload** is fixed, under `target/pgo-profiles/baylee-train/workload`:

- Two collections as `league4 plan` writes them: one in self-play and one against
  `sharp`.
  - Both: `--collection-purpose on-policy-training`, raw FP32, K2, temperature 0.7,
    two seats, no baseline game, `BAYLEE_EP=cpu`.
  - Decks: the constructed decks of the train split of `data/decks/manifest.v4.json`
    (`--shape constructed --generated 0`).
  - Each collection has seeds of its own and plays 12 deals on every core.
- Then one `convert4` over both runs, as the iteration's conversion does: the model's
  encoder, passive observations, `--val-every 0`.

Each binary's runs write their counts into a directory of their own.
`league4`'s collections without `--generated 0` also seat the expanded decks of
every format. Those games, Commander's among them, are not in this profile.

**The model** is the caller's, because the repository holds no test export:
`--model <export directory>`. The directory must hold every file `eval4` opens:

- `model.onnx.json` and `model.onnx`;
- `card_structure.json`, the card catalog the export was trained on, which every
  model of Encoders 7 to 10 binds to this build's;
- each graph the metadata's `graphs` lists (`model.k0.onnx` to `model.k8.onnx` in an
  export of `export_onnx4.py`). The list must include depth 0, on which observations
  run, and depth 2, at which the collections think.

Copying `model.k2.onnx` alone is not enough: `eval4` fingerprints the depth graphs
present when it starts and refuses one that was not. The metadata must name a
`source_checkpoint_sha256`, which an on-policy collection requires. Its encoder must
be one of 7 to 10, which `convert4` converts. All of this is read before anything is
built, and a refusal names every missing file. For an export of an older catalog, add
`--catalog-superset` or `--catalog-drift` (§"Card catalog compatibility").

**What stops it.** Every step stops the build when it fails, and nothing falls back
to a plain binary:

- **No counts.** A binary whose run left no counts.
- **Counts that did not reach the build.** For each binary, the profiled build's
  report of functions without counts (`-pgo-warn-missing-function`) is held to the
  functions that binary's run recorded. At most 25 % may be without counts
  (`MOST_UNMATCHED_TRAINING_PERCENT`). That is the engine's figure, not measured for
  these binaries yet. The command prints both numbers.
- **A proof that fails.** The plain and the profiled `eval4` play the first two
  deals of each collection on one thread. One thread, because more workers write
  `games.jsonl` in the order their games end.
  - Every file under `records/` must be byte-equal: `run.json`, `games.jsonl`, the
    shards and `run.complete.json`.
  - `eval.json` must be equal without its `elapsed_secs` and `latency_ms`.
  - `games.jsonl` must hold every planned game.
  - Both `convert4` convert the plain records. Every file must be byte-equal, except
    `meta.json`'s `elapsed_secs` and `collection.json`'s SHA-256 of that `meta.json`.

  When the two differ, the plain binary plays again, and the failure says whether it
  repeats itself.
- **A refused game.** An on-policy conversion refuses a capped, refused or fallback
  game. Such a game in the workload stops the build with `convert4`'s reason.

A build that passed prints each binary's figures, the proof's times and the
directory of the binaries, `target/pgo-baylee-train/profiled/selfplay`. Beside them
it writes `pgo-training.json`:

- the source commit, from `SOURCE-COMMIT` where the tree carries one, else from
  git, else `unknown`;
- `rustc -vV`;
- the profile and its SHA-256;
- each binary's selection and figures;
- the workload and the model's metadata digest;
- the proof's times.

A directory without that file holds no proven build.

**On a Colab CPU runtime** (Ubuntu 22.04, rustup, the tree without history and with
its `SOURCE-COMMIT`). Run the commands as root in the tree:

```text
apt-get update && apt-get install -y pkg-config libsecret-1-dev
rustup component add llvm-tools
cargo tools pgo baylee-train --model /content/models/<export>
```

- `libsecret-1-dev` brings GLib with it. `baylee-ai` links the keyring through
  `baylee-client-core`, in both binaries.
- `rustup component add llvm-tools` adds the toolchain that `rust-toolchain.toml`
  names. Run it inside the tree.
- Without network access, set `LLVM_PROFDATA` to an `llvm-profdata` of rustc's own
  LLVM (`rustc -vV`). Unpacked from
  `static.rust-lang.org/dist/llvm-tools-<version>-x86_64-unknown-linux-gnu.tar.xz`,
  it needs no change to the toolchain. A distribution's `llvm-profdata` is usually
  older.

The time it takes has not been measured; read the first run. Its parts:

- building `baylee-tools`;
- six `cargo` runs, two of them instrumented, in three cold `selfplay` target
  directories. The second run of each kind reuses what both selections share;
- 24 instrumented games on every core and their conversion;
- 4 games on one thread for each of the two `eval4`, and two conversions of them.

Expect a few hours on a two-core runtime and about an hour on eight cores.

A runtime takes `eval4`, `convert4`, `pgo-training.json` and the
`libonnxruntime*.so*` beside them. The binaries read decks and engine sources from
the tree they were built in (`repo_root()`). Build them in the tree the runtime runs
from, and never move that tree.

- **A profile belongs to one source commit.** Build it again when the engine or the
  encoders change. A stale profile is not wrong; it stops paying, because code it has
  no counts for is optimised blind.
- **Gates and everyday builds set no flag.** Never put a profile flag in
  `.cargo/config.toml` or in `RUSTFLAGS`. A running job's frozen runtime is not
  rebuilt.

## Rule groups over the tactical layer

`netplay4::tactics::rules` holds groups of checks on top of the tactical layer, each with its own switch
(`seat4 --tactics-rules`, `eval4 --tactics-rules`, a comma list or `all`). With no group on, the layer plays as it did. Each group
takes one class of mistake a game against a language model showed, and reads it from the seat's view and the structure of the
cards' rules, never from a card's name and never from anything the view does not show:

| Group | What it does |
| --- | --- |
| `void` | strikes an option that changes nothing: a gate no target opens (Pyroblast with nothing blue), an amount of zero (Typhoon with no Island), a land animated while tapped or already a creature, a second copy of a legend, a kill on what the seat's own kill on the stack already names |
| `side` | a target on the wrong side, as `TargetingContext::side` reads the effect |
| `mass` | a sweep (damage, −X/−X, and X included) that takes more of the seat's board than theirs, or nothing of theirs, at every X it can pay (mana, or life but its last point; `tactics::sweep`), unless the seat is dying to the swing |
| `gift` | a lord without "you control" that lifts their swing (Goblin King into a board of Goblins with a Mountain under them) |
| `race` | keeps blockers home when the visible swing back kills within two turns and the seat cannot get there first |
| `trip` | blocks an attacker that does something when it connects (Goblin Lackey) |
| `aim` | a kill goes to what is worth killing: not far below the best target, and not a land with a creature in reach |
| `spend`, `react` | a pass turned to the proactive spell or instant the mana could pay (`guard`'s arms, on the layer) |
| `trade`, `wall`, `chump` | an even trade block, a blocker that would live, a chump when the seat would be left within one swing |
| `press`, `walker` | a creature nothing can block left at home; attackers turned on a planeswalker |
| `keep` | a hand of one land or none goes back; spare lands go to the bottom before spells |
| `land` | the land drop that pays for most of the hand this turn; a tapped land when nothing can be cast |
| `ping` | "sacrifice this: N damage" waits for a kill or for its creature's death, and is not lost with it |
| `curve` | a cheap spell does not strand the mana a dearer set would spend |
| `burn` | burn waits for something to kill or a game to close |
| `trick` | a pump goes off in the blocks when it turns a one-on-one fight |
| `counter` | with only their spells and abilities on the stack in their turn, a pass turned to any counter the seat can cast at instant speed, read by `reactivity::face_counters`: also one behind a payment (Mana Leak, Daze), in a mode (Izzet Charm) or on a flash body, which `react`'s single effect list does not see |
| `defer` | where the net passes and the layer acts only because a spell, a land or a planeswalker is there to play, it acts with those plays and the mana for them, never with an activated ability the net passed over; where a draw, a combat or a mana sink is the reason, abilities stay (for a sink, those that cost mana) |

`counter` and `defer` are not in the bundle; they were added as arms of the layer-fix measurement (`v6t-campaign/layerfix`).

The layer's own numbers (`--choice-guard tactical-scalar`, `tactics::number`) are prices where the question is X or a payment: an X
paid in life is never the whole X and never leaves the seat inside the other side's visible swing; an X that sizes a sweep (−X/−X, X
damage to each creature or player) is the least X that buys the best outcome on the board; any other life-paid X is the net's own
number, capped at that safe life; mana spent to prevent damage stops at the damage it prevents. A mana X the layer does not read stays
whole. Before 2026-11-19 every X and payment was answered with the most the menu allowed, so Toxic Deluge paid down to one life.

They answer through the tactical layer, so their records are tactical records and stay out of training. In on-policy collection they
may only propose exploration (`eval4 --explore-rules`, §"Rule proposals as exploration (eval4 --explore-rules)"): an answer played and recorded with its
behaviour probability, never a label. `eval4 --tactics-shadow` plays as the
layer plays and counts per deal what each group alone would have changed. A deal a group does not touch is the same game with it on, so
`phase_a4 group-plan` replays only the deals a group reaches (`eval4 --only-deals`) and `phase_a4 group-table` reads the whole paired
comparison from the shadow run and those replays.

A team run replays its games: deal `d` is table `d / seats` with focal seat `d % seats`, and the focal seats of one team play one game
(the same seed, decks and seats under the net). `eval4 --one-deal-per-game` plays only the deal whose focal seat is its team's first
seat: at `--teams 1,2,…` two games a table, so `--deals` = seats × tables plays 2 × tables, and the summary says `one_deal_per_game`.
Without teams it skips nothing.

Measured on 2026-11-06 for B-refresh against `sharp`, each group alone on 1024 dev and 1024 fresh deals against plain tactics (500 and 503 of 1024
won; raw plays 364 and 378). `mass` gives +3.5 pp [+2.7, +4.4] and `react` +2.4 [+1.4, +3.4], pooled over both splits; no other group's interval
lies above zero. A group with a negative estimate entered only if readers found its class deciding at least three ladder games: `keep` (-0.3 [-0.8, +0.2])
and `burn` (-0.4 [-0.8, 0.0]) passed that and cost a little here; `gift` (-0.4 [-0.8, -0.1]) and `press` (-0.1 [-0.3, +0.1]) did not and stayed out.
The bundle is the other 18: `race,trip,trade,wall,chump,keep,land,ping,curve,aim,void,side,mass,burn,trick,walker,spend,react`.
It is what every number since is measured with, at K=2, and what `seat4` plays by default (`baylee_train_ops::measured`; `seat4
--tactics-rules ''` plays the layer with no group). A change to that default is a change of the champion's play and comes with its
paired measurement.
It wins 571 and 579 of 1024, +7.2 pp [+5.4, +9.0], and on 1024 new deals 576 against 512, +6.2 pp [+3.9, +8.6]. Numbers are for that one runtime.

For a numbers-only evaluation, `--opponent-tactics-rules LIST` sets the historical tactical neural opponent's rule groups. `--tactics-rules` selects the groups for the seat under test. The collection contract records the opponent's list. The flag conflicts with `--mirror-tactics`, which applies one list to both seats.

### Reactive play, deck by deck

Which decks an `eval4` deal seats is `baylee_train::deals4`, for the evaluator, its research ledger and `--write-deals` alike: deal `d`
is table `d / seats` with the net in seat `d mod seats`. The `fixed` schedule (every run before it had a name) seats deck
`(table · seats + seat) mod n`, so at two seats and an even number of decks a deck only ever meets one opponent, whatever the seed.
`--deck-schedule round-robin` (two seats) moves the opponent on by one every `n` tables: over `2n(n−1)` deals each deck pilots against
every other once from each seat. `eval4 --write-deals FILE --pilot-decks KEYS` writes the deals of `--deals` whose net pilots one of
those decks (keys, or `@FILE` with a JSON list), out of the decks the same flags select, and plays nothing; `--only-deals FILE` then
plays just them. `matrix4` plans that as a block's `pilots`.

`phase_a4 table --by-deck` breaks each pair down by the deck the net piloted and by each deck it met, the largest difference first and
small decks marked; `--pilot-deck` and `--opponent-deck` keep the deals of one deck. `gamelog4 react` counts, per game of a recorded
run, the seat's counter windows (their object on top of the stack, a counterspell it can pay for in hand), which objects it countered
and which it let resolve, what its counters named (kind, mana value, whose; poor when its own side's, a mana source, or cheap), passes
through their attack and end step with a usable instant, and instants cast at their end step against those discarded or still in hand.
The `React` group's own window reads a spell's single effect list; the count's counter reading (`reactivity::face_counters`) also sees a
counter behind a payment or a mode, and says how many windows the group itself would see. `deck_reactivity4` ranks a split's decks by
counterspells, instant removal and flash read from the cards' rules, per 60 cards; only a train ranking writes the key list
(`--keys-out`) that collection may oversample.

`house/victory`, the owner's counter deck, is a test deck of the commander shape with two held-out cards (tier `unseen_cards`): the
constructed test protocol never seats it. It plays with `--shape commander --deck-split test --held-out-cards`, among 26 decks.

## The ladder against language models

`ladder4` plays `seat4` against `baylee-seat` on a private gateway (`llm_collector4 serve --guests`). A room left alone holds the gateway's default of
40 life and a free mulligan, so `ladder4` sets 20 and none through the host's configure call. It plays the main deck of a corpus list
(never `[sideboard]`). One gateway takes 10 guest sign-ins per address in five minutes and a game takes two, so a run of many games uses a gateway per
opponent. `--stop-spent` stops starting games at a sum of money; the book's cap stays the hard limit above it and has to hold the open games'
reservations, because a seat that sits down on less hands its game to the house, and such a game counts for nothing.
Every game keeps `seat4 --journal`: this seat's views, questions, answers and the net's ranking, local and never training data. `journal4 read`,
`ledger` and `audit` read them; `audit` runs the rule groups over them. `phase_a4 ladder-pairs` compares two arms paired by deck pair and seat;
`--later-reference` and `--later-arm` add a second round on the same deck pairs. A game is clean when the house gave at most 5 % of the answers it and
the model gave between them, and the seat closed with a summary: `agy` can die in mid-game, and the result the table then records says nothing.

For a long series on one private loopback gateway, `ladder4 --sessions-stdin --tables 1` accepts one newline-terminated JSON object on standard input.
Its fields `net_session` and `llm_session` carry distinct, normally issued sessions. Keep these in the coordinator's memory and pipe them directly
to the ladder. Each simultaneous table needs its own pair. The net host verifies the NET account. The opponent takes chair 1 under its disclosed
LLM account (HOUSE for a local house opponent) and uses the bridge's existing chair handoff. In this mode the ladder attempts each slot once.

A house arm (`--arm PROFILE:house=LEVEL:GAMES`, a fair level a player can choose) plays the language model against the house in the room's own
AI chair, played inside the game's engine as at any hosted table, with no `seat4`: the model's guest account (`LLM-l<game>`, one sign-in a game)
opens the room with the model's deck, sets the ladder's rules, makes chair 1 the house at LEVEL with the other deck, and hands chair 0 to the bridge
(`--host-chair`); the room starts once the bridge has said ready. A game's `won` and `net_deck` are then the house's. With an engine server built
with `house-foresight` (`docs/house-ai.md` §"Foresight") the house searches. `--only FIELD=VALUE` plays only the manifest's decks whose field says so
(`--only split=holdout2 --only format=constructed`). `phase_a4 ladder` reads the model's summary in either chair and sums its calls' tokens by kind
(uncached input, cache read, cache write, output) per arm.

Measured on 2026-11-06, B-refresh with plain tactics against the 18-group bundle, 20 life, train decks, net on both sides, bootstrap over deck pairs:

| Opponent | Round 1: slots, wins plain and bundle | Round 1 difference | Both rounds: slots | Both rounds difference |
| --- | --- | --- | --- | --- |
| `deepseek-low` | 95, 26 and 30.5 | +4.7 pp [-7.4, +17.4] | 167 | +5.1 pp [-2.7, +12.7] |
| `flash-low` | 94, 16 and 15 | -1.1 pp [-10.0, +7.7] | 187 | -2.9 pp [-9.8, +3.9] |
| `haiku-max` | 64, 10 and 16 | +9.4 pp [-1.6, +20.3] | 64 | +9.4 pp [-1.6, +20.3] |
| pooled | 253, 52 and 61.5 | +3.8 pp [-2.7, +10.1] | 418 | +2.2 pp [-2.6, +6.8] |

Round 1 is the comparison fixed before play. Round 2 was added after reading it, so the last two columns are extended after a look. The bundle's +7 pp
against `sharp` does not show here: no interval excludes zero, and against Flash it leans the other way.

## One rating scale

`rating4` (`baylee_train_ops::evaluation::rating`) puts `BayleeAI`'s champions and arms, the house levels, random and the language models on one
Bradley-Terry scale in Elo units: a player rated d above another scores 1 / (1 + 10^(-d/400)) against it. It plays nothing. It reads the
matches that exist: `eval4` summaries and `ladder4` roots (clean games only, as `phase_a4 ladder` counts them). A summary does not name its
arms, so a JSON spec names the two players of every input:
`{"matches": [{"file": "q6/eval-r1b-tac-1v1-test.json", "player": "r1+bundle", "opponent": "sharp-2026-11"}, {"ladder": "ladder/ds2a", ...}],
"anchors": {"sharp-2026-11": 1000}, "unfair": ["seer"]}`. An entry may name an `assumption`, something that has to hold for it to be a game
of those two players, such as an FP32 export playing as its FP16 one. It may also list `first_of` candidates, summaries of the same deals best
first. The first that exists is read, so a run on the main runtime takes the place of its older stand-in when it lands. Two inputs that hold
the same deal of one pair are refused. Each input records the house label its summary used (`against`): `sharp` and `sharp-2026-11` map to
one player while they play alike. A draw, or a deal stopped at its answer cap, counts one half. Each format (`1v1`, `2v2`, `3v3`, `ffaN`) is
a table of its own. In a team format a game is a table and the side the net controls. eval4 writes one row per seat of that team, and those
rows replay one game (they split in 1 table of 64 in 2v2), so they count once, at their mean. eval4 seeds the net's policy per deal, not per
table, so the rows replay exactly only at temperature 0; at a sampling temperature they are draws of the net's play on one deal, still one game.
eval4 writes the `game` key on every row and counts `games`, `game_wins`, `game_draws` and `game_losses` beside its row counts (`counted_as`
says which are which); `evaluation::games` is that rule, and `phase_a4 table`, `paired_eval4` and `rating4` read games through it.
Anchors hold their ratings. Fair players are fitted from fair games first, and unfair ones after, against the fair ratings held. A player
with no path of games to an anchor is refused. One that never dropped a point on any path to one is named above every rating instead of
being fitted to infinity. Each rating has two 95 % bootstrap intervals. **By deal** draws each input's deals again: an `eval4` table with
its seat rotations, or a ladder's deck pair with both seatings. **By deck** draws the format's decks again, a game weighing the product of
its two decks' draws; with more decks a game it draws the tables' deck sets. The table names how weakly a rating is held:
- `link`: the fewest games whose removal cuts a player off the anchors (a minimum cut), flagged under 200;
- **only through**: the players every path runs through;
- **rests on an assumption**: the rating would keep less than half its link without the inputs that assume it.

The fit check sets every pair's observed score beside the one the ratings imply.

`sharp-2026-11` = 1000 is the one anchor (10 November 2026). A second one at random = 0 cannot hold on this scale: random scores 4.3 % against
`sharp`, which is 539 Elo. So random is a measured floor, 496 [460, 529]. Its three paths agree: directly, through B-refresh raw, and through
B-refresh with the plain layer, each pair within 1.1 standard errors of the fit. The tables are in `v6t-campaign/rating/`.

In 1v1, r1 with the bundle is at 1034 [1018, 1051] and r1 raw at 867, both on 1024 deals each against the frozen sharp. The seated house is
at 943 and DeepSeek-low at 1116 [1060, 1175]. Both are reached only through r1 with the bundle and rest on its FP32 export playing as the
FP16 one; DeepSeek-low rests on 95 ladder games.

r1 with the bundle in the team formats:

| Format | Rating | Games | Runtime |
| --- | --- | --- | --- |
| 2v2 | 1086 [1055, 1120] | 256 | main |
| 3v3 | 1123 [1060, 1191] | 88 | df9c7e3ca stand-ins |
| 4v4 | 1120 [1044, 1211] | 48 | df9c7e3ca stand-ins |

Team win rates that count every row as a game count each 3v3 game three times and each 4v4 game four times. Their intervals are that much
too narrow.

## Optional G3 download and device selection

The `baylee-ai-pack` archive contains the FP32 G3 inference export. It stores shared
blocks once across K0, K3, K5, K7, K11, the default graph, metadata and rule catalog.
Only those eight files are installed. Model weights stay outside the client build.
The package excludes training checkpoints, optimizer state and game records.

```text
cargo run -p baylee-driver --features model-pack --bin g3_pack -- pack EXPORT FILE
cargo run -p baylee-driver --features model-pack --bin g3_pack -- verify FILE MANIFEST_SHA256
cargo run -p baylee-driver --features model-pack --bin g3_pack -- install FILE MANIFEST_SHA256 NEW_DIR
cargo run -p baylee-driver --features model-pack --bin g3_pack -- download HTTPS_URL MANIFEST_SHA256 NEW_DIR
cargo run -p baylee-train --features onnx-coreml,onnx-webgpu --example g3_device -- NEW_DIR 11
```

Only `download` contacts the package host. Distribute the manifest digest through a
trusted release channel independent of the file. A LAN peer cannot select a trusted
digest or URL. Use a fresh directory under a private parent. Installation verifies
the manifest, blocks and final files before publishing the directory. Allow space
for both the download and expanded files. A caller with seekable browser storage
can extract one verified file at a time with `copy_verified_file`.

The last command probes an installed model offline with an exact catalog. Change
the provider features for the target build. `BatchedNet4::load_g3_auto` binds the
same FP32 export for every candidate. Each runs a synthetic observation and then
the chosen decision depth using the resulting recurrent state. After one warmup,
five complete pairs must return finite outputs and a stable legal choice.
The lowest median time wins, with the slowest sample breaking ties. Native
NPU and GPU compete in one group. Only if none works does the driver try
WebGPU, then CPU when allowed. It releases a candidate before opening the next
and rechecks a winner that needs reopening. An initialization benchmark cannot
predict every board size or establish playing strength.

Automatic accelerator probes check ONNX Runtime's operator assignments on both
graphs. The selected provider must own the matrix products. The host can still
handle work such as shape operations. A provider may also schedule some work
internally on another device. A selected provider reports
the requested device class. It does not prove exclusive physical device use.
The pinned MIGraphX deployment retains its stricter ban on CPU nodes.
An optional new output file after the depth gives a JSON receipt separate from
diagnostics printed by the vendor libraries.

### G3 on Apple silicon

The native `onnx-coreml` build uses the ONNX Runtime Core ML provider with
ML Program. Auto measures three Core ML configurations. The `npu` setting
allows the CPU and Neural Engine, `gpu` allows the CPU and GPU, and
`accelerator` lets Core ML distribute work across all available devices.
The last setting also applies to an explicit `BAYLEE_EP=coreml` without a
device constraint. The export stays FP32. Core ML controls internal precision.

The dynamic export failed to compile on the M1. Before opening K0 and
the requested K3, K5, K7 or K11, bind all seven symbolic axes and check the
19 resulting input shapes. Each depth has one shared FIFO worker. A small
row uses B1 E64 M48 C32 P32 R8 Q8 and masks the padding. Auto sends a larger
row intact to a separate dynamic session in that worker, first trying WebGPU
then CPU if allowed. The worker keeps that session for later large rows.
An explicitly pinned, strict Core ML worker rejects oversize rows before
queueing. With graceful fallback enabled, an explicit Core ML request can
also switch to WebGPU or CPU if it fails startup. Core ML does not enable
the MIGraphX stack or menu transformations.

The default loads overflow sessions lazily to save memory. For a shared host
with room for both extra graphs, `BAYLEE_COREML_PREWARM=1` runs a synthetic
wide K0 and decision pair on the selected worker before it joins a table.
This shifts graph loading out of the first large decision. New tensor sizes
may still require additional kernel preparation.

First compilation can take several minutes. Set `BAYLEE_COREML_CACHE_DIR`
to a private local directory as described in `docs/dev/environment.md` to
reuse compiled models. Different weights, shapes, depths, compute units,
OS releases and runtime builds get separate cache entries. Allow several
GB of disk space. Interrupted generations are ignored. Stop every user of
the cache before clearing its contents. The source export is still required.

If all three Core ML configurations pass and agree on the legal choice,
the private cache records the fastest configuration for that graph pair.
When Core ML is the only native provider, Auto reopens that configuration
and repeats the warmup and five timings. A failed check or changed action
causes the other candidates to be tested. The `g3_device` example always
repeats the full comparison and refreshes the preference on success.

For an offline comparison with the same model on the CPU, set the export
and compute unit variables in `docs/dev/environment.md` and run

```text
cargo test -p baylee-train --lib --features live-seat,onnx-coreml,onnx-webgpu -- g3_coreml_overflow_parity --ignored --nocapture
```

The test carries each provider's K0 memory into K11, exercises menus of 8,
65 and 8 candidates and compares the selected legal action and value heads.

### Integrating the selected model

Run selection off the render thread, once per shared model and decision depth.
The host for offline and LAN games will own the model and pass only each seat's
view and pending choice to it. The game client's download and seat controls, the
host adapter and browser inference are still pending. Native ONNX Runtime WebGPU
uses Dawn. Browser WebGPU needs a browser runtime. Cross-compiling the archive
and selector only tests the portable Rust code.

## Baylee AI in Ranked (`seat4 ranked`)

`seat4 ranked` is the ranked runner (`baylee_seat::ranked::cli`, `docs/llm-seat.md` §"The ranked runner"; the same flags as
`baylee-seat ranked` but `--level`) with the trained net as its pilot (`seat4/ranked.rs`): the runner signs in with its runner token, offers the
account's decks, takes each match's admission and keeps its sessions; the pilot only plays a match's seat. Built as `seat4` is
(`cargo build --release -p baylee-train --features live-seat --bin seat4`; with `onnx-webgpu` too for a GPU, see **Where it runs** below):

```text
seat4 ranked --model <export dir> --central live --account <id | Name#tag> --token-file $CREDENTIALS_DIRECTORY/runner-token \
  --state /var/lib/baylee-ai/<account> --accept-host <host origin> --fallback-level expert --min-think-ms 1500
```

- **The key.** Central holds the account as kind `net` with the profile `net:<--net-label>`, by default `net:baylee`: a key for the
  account, not for one export, so Baylee AI keeps one rating as the champion moves on. The export's own name (its directory's) and the
  digest of its `net.pt` go into every match's record instead.
- **Depth.** `--thinking-steps K` sets the decision depth for every match. G3 supports 3 (default), 5, 7 and 11. Older exports
  support 1 through 8 and default to `baylee_train_ops::measured::THINKING_STEPS`. The runner checks the observation graph
  and selected decision graph before offering a seat. The start line and match records report the chosen depth.
- **What plays.** By default the net plays greedily with the 18 measured tactical rule groups. The optional
  [strict raw pilot](#ranked-strict-raw-pilot) plays without those groups and requires an exact catalog. For example, add
  `--strict-raw-policy --thinking-steps 11` for strict G3 at K11. The ordinary pilot binds the catalog by exact match, else strict superset,
  else drift (§"Card catalog compatibility"), and the start line says which: `r1-4eb` on the catalog of 27 November binds only by drift,
  1,095 cards withdrawn and 14,141 appended since its export. The net is loaded once at start (about 12 s and 1.1 GB on the build PC), so a
  model that does not load never offers, and again for each match, one brain a match: `max_games` 1 or 2. With `BAYLEE_EP`
  naming a GPU, one net serves every match instead (below).
- **Its memory.** The net's recurrent state is the game it saw from its opening, and a snapshot does not give back what it missed. So a
  socket that drops or fails, a frame or an observation it cannot take, a refused answer, and a first socket that opens mid-game (a
  runner that restarted and resumes a match: the seat's first question must be whether it keeps its opening hand,
  `LiveSeat4::require_opening`) hand the seat over (`Piloted::HandOver`, with the reason). The runner's house at `--fallback-level` then
  plays the rest on the same link and declares itself to the table; the net never dials again. A model that fails to load for a match
  hands that match over too and makes no further offer.
- **Pace.** A real decision is not answered sooner than `--min-think-ms` after the frame that completed its question, so a person can
  follow; a pass, a step of paying mana and a forced answer go at once (`LiveSeat4::paced`).
- **Where it runs.** G3 defaults to measured selection (`BAYLEE_EP` unset, empty or `auto`) before signing in. The shared
  model opens K0 and the requested depth. Older models default to per-match CPU sessions, also available via explicit `cpu`. With `BAYLEE_EP`
  naming an accelerator the build carries, `baylee-driver` opens one net for the whole process on it (`BatchedNet4::load_with_hardware`,
  the FP32 graph, at most four rows a call, both depth graphs opened before the first offer) and every match's player is built on it
  (`NetPlayer4::shared`). The provider is strict: one the build lacks or that does not start stops the runner instead of playing on the
  CPU unseen. The start line and every match record name it (`engine`). On the laptop (Radeon 780M, 03.12.2026, the commander export of that
  day, 2,000 decision rows of recorded games through `hw_capture4`/`hw_bench`): WebGPU (`--features live-seat,onnx-webgpu`, Vulkan through
  Dawn; the binary needs the `libwebgpu_dawn.so` the build copies beside it on its library path) chose as the FP32 CPU net did at 590 of
  590 decisions, 24 ms a step alone and 96 steps a second at four rows a call with the CPU nearly idle; the CPU took 35 ms a step on one
  core, 15 ms on four, and 97 steps a second as four one-thread sessions. The original MIGraphX trial could not locate `libhiprtc`.
- **G3 on an AMD iGPU.** Build `seat4` with `--features live-seat,onnx-migraphx`, put the matching ONNX Runtime shared and MIGraphX
  provider libraries alongside the executable, and select `BAYLEE_EP=migraphx` with `--thinking-steps 11`. Use the ROCm libraries that
  match the provider. On the 780M the ROCm 10.2 installation includes HIPRTC, the runtime and MIGraphX 2.19. Give the service render
  and KFD access. On this stack use `MIGRAPHX_DISABLE_PASSES=eliminate_concat` and
  `MIGRAPHX_GPU_HIP_FLAGS=-Wno-implicitly-unsigned-literal` (the HIP compiler diagnoses the emitted minimum int64 literal).
  A private `ORT_MIGRAPHX_MODEL_CACHE_PATH` avoids a multi-minute cold compile. Keep it separate across driver or model changes.
  The driver rejects CPU node placement. Only Encoder 11 G3 FP32 K0 and K11 are opened, both before sign-in.
  Each call takes one row with fixed E128 M96 C64 P256 R16 Q16. Masked padding is removed from the outputs.
  On stacks of at least 96 entries the fixed G3 path groups adjacent equivalent visible items, retaining the top individually.
  If a single-target menu would overflow, identical adjacent tensor rows for the same stack group share a score. Expansion
  restores each original legal action in order. This changes menu statistics and can tie differently positioned copies.
  Oversized distinct inputs fail before device dispatch. The existing per-seat failure policy still applies.
  Experimental `BAYLEE_MIGRAPHX_LARGE=1` opens separate E1024 M4096 C1024 P1024 sessions and excludes a second K11 worker.
  It is off on acenb. Never switch shapes inside a session. A C6144 compilation on the 780M caused repeated GPU resets.
  Use verified read-only compiled caches. Inspect K11 output bindings carefully on MIGraphX 2.19, where a cached output
  numbered ten or higher may have a non-decimal name. Reject any cache that fails known-row checks.
  Run the ignored `netplay4::migraphx::tests::g3_migraphx_fixed_rows` test with `BAYLEE_G3_MIGRAPHX_MODEL` naming the exact export
  under the same device permissions before enabling offers.
  The ignored `netplay4::migraphx::load_tests::g3_load_curve` times concurrent requests after warmup and checks finite
  outputs and the winning index. Compare `BAYLEE_MIGRAPHX_WORKERS=1` and `2` under the same power and memory limits.
  Both share K0. Each K11 worker owns its own session and takes requests in FIFO order.
- **Per-game memory.** With `BAYLEE_LIVE_SWAP_DIR` set, at most 16 frames per process enter the driver concurrently.
  Waiting sockets and minimum think times release their permits. The live pool keeps up to 64 hot FP32 states (16 MiB
  snapshot budget) and admits up to 512 states per process. Game views, knowledge, decks, connection buffers, scratch
  memory and model weights are separate. These limits do not set Central's account caps or predict playable game counts.
  Use a private local service-owned directory, with no other writers in the path. Pages use the existing local swap
  format for corruption detection. They contain private data and are unsuitable for sharing or crash recovery.
  Normal shutdown removes the pool directory. Remove abandoned directories only with the owning service stopped.
- **Sharing one G3 net.** Repeat `--share-account HANDLE STATE` to add up to fifteen accounts on the same MIGraphX process.
  Each must have an existing canonical state directory of its own. Use one runner credential covering all accounts and the same
  Central profile, model, policy and other flags. Do not start a separate runner for these accounts. The process checks for duplicate
  account IDs before any exchange. Each runner has its own Central session, decks, report outbox and transcripts. Recurrent memory
  belongs to one game. Sign-in failures wait an hour before retrying so a revoked credential cannot flood Central.
- **What it says.** Nothing to the table: the wire has no kind for a trained net (`v1::SeatMind`), and none is borrowed. People see
  Baylee AI through Central's badge. Each match's transcript (the runner's, under `--state`) is written in the bridge's own notes
  (`baylee_seat::transcript`): each question (`asked`) and its answer (`answered`, by `mind` for the policy or `house` for the
  runtime's own fallback, with the time the net took), a forced answer as the standing orders' `nothing_to_do`, and the end (`over`
  with the result, `closed`, or `left` with the hand-over's reason), then one line `{"net": …}`, which standard output repeats as
  `{"phase": "ranked-game", …}`: the build, the export, its digest, the catalog binding,
  how the flight ended, turns, the answers by source (the policy raw or under its tactical layer, forced, the runtime's own fallbacks
  by reason), the rule references left out, and the cards of its own deck the export does not read as trained.
- **Never training data.** The ranked path keeps no journal, no decision audit and no report file, and writes only beneath `--state`;
  no game with a person enters a corpus from here.
- **Its decks.** `card_structure4 --check-model <export dir> --unread-cards <file>` writes the name of every card this build has that the
  export does not read as trained (those drift withdraws and those appended since), one a line, sorted. A deck built without them
  (`baylee-seat deck lend --exclude <file>`) reads all its own cards as in training; the pilot names any it meets at the start of a
  match.
- **A room to try it in.** `seat4 --pilot` plays an ordinary gateway room through the same flight, pacing and opening check
  (`--min-think-ms`); a hand-over ends that game with an error, since a room has no runner whose house would take the seat.

## Where it stands (2026-09-30)

- **Value net v2** (8.2M parameters, d002→d003: 200k games, every 32nd decision):
  held-out Brier 0.160, log loss 0.477, accuracy 75.3 %, calibration error 0.006;
  rated under 10 % → won 4.1 %, over 90 % → won 96.2 %; calibrated in every turn
  bucket (ECE ≤ 0.011). A logistic model on life, hand, library and board scores
  Brier 0.209. It measures house AIs playing on, not people, on two decks.
- **Value net v1** overfit (20k games are 20k labels however many positions they
  are cut into); the fix was more distinct games, sparser positions and keeping
  the best checkpoint on held-out games.
- **Policy v1** (imitation of the house, d003): 90.5 % top-1 agreement on
  held-out games (a uniform pick among the offered options agrees 26 % of the
  time). In the arena (`bin/arena`, ONNX through `ort`) it wins 37.0 %
  [32.6, 41.6] of 463 games against the house: an imitation below its teacher, as
  expected before RL.
- **v3-a** (encoder v3, one 8.7M net for policy and value, d3-r003: r003's
  decisions under v3) against v2 on the same held-out games:
  - Policy agreement 92.9 % (v2 90.5 %): attackers 87.2 % (77.6 %), priority
    94.5 % (92.6 %), blockers 59.9 % (55.3 %).
  - Value Brier 0.1574 (0.1601), calibration error 0.004 (0.006). It is better
    in every turn band.
  - The v3 conversion of r003 dropped 35,707 offered objects, against v2's
    10,326,197.
  - In the arena, the same 1,000 games against the five house profiles (the
    same seeds, decks and engine): v3-a wins 40.8 % [37.7, 44.1] of decided
    games and v2's policy 36.0 % [33.0, 39.2]. v3-a is ahead against every
    profile, most against expert (39.3 % against 29.7 %).
  - About a tenth of the games (v3 104, v2 89) were stopped for both nets:
    refusal loops of the engine bugs the Karn fixes remove.
  - Per answer v3-a takes 56 ms and v2 50 ms, with 20 games at once on the
    CPU.
- **The value net's early edge** is partly the decks (a baseline on deck, seat and
  turn scores Brier 0.245 at turns 1–3, v2 0.238), but it survives mirror
  matches, where the deck says nothing (`tools/trainer/eval_value.py --no-deck`).
- **Historical v3 reinforcement learning** (`bin/league`, `train_rl.py`): the
  learner samples at temperature 0.7 against a league (the house profiles,
  policy-v1 as the frozen yardstick, itself and its two latest former
  selves). Each iteration is 2000 league games and one step on the learner's
  decisions, with a GAE advantage from its own value head.
  - Judge checkpoints paired, never by two intervals. Every arena game has a
    fixed seed, so native `paired_arena` compares two nets on the games both
    finished, with a sign test on the games only one won. At 300 games the
    intervals had shown a gain and a loss that 1000 paired games erased.
  - The old automatic loop and machine-switch shell scripts are retired.
    New operations use `train_ops pipeline --manifest PATH`; `stop_job4 --job PATH`
    signals only the identity-bound native supervisor and verifies its owned
    children exited. Copying artifacts and publishing code are explicit stages.
  - Advantage-weighted regression (AWR) sharpened the policy without a gain:
    over three steps the mean top probability rose 0.921 → 0.950 and the
    entropy fell 0.20 → 0.13 (`eval_shift.py`). Its weights are all positive,
    and 96 % of the samples are the net's own top answer. The data rated the
    off-top samples slightly better than expected (+0.09 sd).
  - A clipped policy-gradient step (PPO) moves probability between answers
    by a zero-mean advantage, against the frozen net that played, corrected
    for its sampling temperature, with an entropy bonus. Seven PPO steps later,
    rl-15 won 46.5 % of 849 paired games against the house's expert profile,
    where v3-a won 37.2 % (p < 0.001), and the climb had not flattened.
- **Engine findings** from self-play, handed to the engine agents with replayable
  records: Karn, the Great Creator's loyalty targets (a panic), a refused `apply`
  that changed the engine (records that do not replay), a question with no legal
  answer (`ChooseCards` min 2 of one), and quadratic legality checks on token
  swarms (fixed on `c42/engine-pay-scaling`).

## Open

- Multi-seat and broad-pool v3 data, once the engine fixes reach main.
  Self-play already seats 2 to 8 decks (`--seats`, `--teams`). A four-seat
  game of house decks takes about 3000 answers and 5 s, against 40 ms for a
  duel.
- RL: head-to-head against v3-a and against every house profile, not only
  expert; the value head as the critic is the noise floor of the advantage.
- The scaling measurement and the student's latency on the laptop.
- Regenerating data once the house AI's lethal-first fix lands: the policy
  imitates the house, so it learns whatever the house does.
# Ranked strict raw pilot

`seat4 ranked --strict-raw-policy` opts into a fail-closed raw policy; the
ordinary ranked pilot retains its measured policy and existing handover.
The model's card-structure catalog must exactly match the compiled engine.
The current live wire accepts encoders 10 and 11. Encoders 8 and 9 still need
additional wire context. G3 uses encoder 11 and cannot use the optional E10
`--strict-member-head`.

This strict implementation accepts neural scalar, subset and single-choice
answers. In E10, a selected single-choice group is resolved by rescoring that
group with each visible member's own battlefield age and entry-this-turn flag,
using the same recurrent memory and inference depth. Each concrete action must
be legal and round-trip to the selected group. Equal scores use the last member
in menu order. Subset
selection uses Bernoulli MAP and cardinality bounds, then requires the exact
decoded action to pass the engine's offer check. Attacks currently require one
defender. If other rules make the sampled subset illegal, the seat stops. Raw
decoder round-trip and the engine's offered-answer check must also succeed.
An engine-proven unique pass, mandatory mulligan keep, sole offered color or number,
mandatory sole target, empty or required singleton card selection, or empty combat declaration
with no attackers or blockers offered is accepted
as a forced answer and reported separately. Other forced
shapes, unsupported pair heads, unresolved groups, runtime fallbacks, decoding
failures, and observation failures stop the seat without invoking the ranked
runner's house fallback. The live draw heuristic is bypassed. A real ranked
table's own disconnect/clock handling decides the resulting concession or
table closure; this pilot cannot guarantee a completed game. This deliberately
limited coverage is not a claim that strict raw can play arbitrary decks.
Strict pair decisions maximize neural scores over fully represented legal
blocker assignments. With only per-blocker capacities, each blocker is solved
independently, including large menus and multi-block capacities. With
attacker-count bounds or block requirements, the exact enumeration accepts
menus of up to 16 pairs. A larger coupled menu or incomplete representation
stops the seat. The existing pair sampler's game preferences and blocker
repair are bypassed.

At an E10 trigger-order question, a complete seat-visible menu supplies the
trigger identities. Triggers in one engine-proven equivalence class have a
forced answer. For two to six visible triggers with distinct effects, the
net scores every permutation and the engine checks the selected order. A
missing representation or a larger distinct set still stops the strict seat.

For an exact-catalog E10 model, `--strict-member-head DIR` adds a second
greedy ONNX decision inside a selected single-choice group. The directory
contains `member-head.json` and `member-wire-head.onnx`. The adapter pins the
graph and catalog digests and reconstructs battlefield age and entry this
turn from this seat's answered questions since opening. Each member must be
visible, individually offered and encode back to the selected group. The
last maximum in menu order wins ties. The ranked receipt counts member
decisions and ties separately. The main head's group log probability is
cleared for the concrete action.

`eval4 --strict-raw-policy` uses the same raw decoder on both sides of a
ranked duel between two exact-catalog E10 nets. Use it with `--raw-policy`,
`--ranked-duel-format`, `--opponent-model`, `--no-baseline` and `--numbers-only`.
It uses greedy selection. An unsupported choice, observation failure, loop
guard or rejected answer stops that deal before any replacement is played.
The summary reports `net_strict_aborts` and names the seat and reason on each
affected row. Aborted and capped rows have no utility and their records are incomplete.
A `policy_cannot_answer` row keeps the counted `error` and adds its `cause`:
the refused action and its fault, or the fallback's kind and detail, beside
the `fallback` diagnostic. Taking back the seat's own cast (`CancelCast`)
answers no question, so the question's own check refuses it; the engine
takes it whenever the seat's view names the cast (`PlayerView::casting`,
filled from `Engine::cancellable_cast`), and the strict seat checks it there
(#542).
