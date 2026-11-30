# Strict ranked seat: local contract and coverage

This is a local implementation and audit, not a rollout or a game result.
The normal `seat4 ranked` default stays measured. The explicit
`--strict-raw-policy` requires an exact compiled card catalog and uses the raw
network; the adapter does not substitute its draw heuristic. It rejects a
fallback, a grouped individual object, an unproved forced action, a failed
decode, or an invalid engine answer. Failures stop the ranked pilot without
asking the runner's house pilot to take over. The ranked engine's disconnect
and clock paths determine concession or table closure.

The strict subset sampler takes Bernoulli MAP choices, applies encoded
cardinality bounds in logit order, then checks exact decoding and engine
legality. It may stop on other restrictions even if another legal subset
exists. The blocker sampler exhaustively maximizes neural score for a fully
represented offer of at most 16 pairs; multi-block capacity is excluded.
Attacks with several defenders and many other forced shapes remain unsupported.
The live wire accepts E10; this does not make a checkpoint from another
catalog compatible. Neither arbitrary-deck playability nor win strength is
established here.

The previously produced exact native replay exports at
`/mnt/xdata/baylee/v6t-ranked-strategie-20261130/daten/{fit,control}-sparse/`
contain 61 fit and 16 control games. Their reports count 2,308 and 667
verified action candidates; respectively 301 and 74 are not single-choice,
and 1,712 and 508 yielded exact numeric single-choice rows. In those rows,
the chosen action is an object group of size greater than one in 120 fit and
33 control rows (153/2,220, 6.9%). A grouped choice is available somewhere
in 694 fit and 236 control menus (930/2,220, 41.9%). These are historical
teacher actions and menus, not predictions of this model's future choices.
They exclude earlier replay rejections and do not give a full-game failure
rate. The single-choice encoder records group size divided by ten in candidate
feature 46; its subset use of that slot is irrelevant to these single-choice
exports. Reproduce each split's aggregates with:

```text
jq -s '[.[] | select(.numeric_rows|type=="array") | .numeric_rows[]] | {rows:length, chosen_grouped:(map(select(.candidates[.chosen_index][46] > 0.15))|length), any_grouped_menu:(map(select(any(.candidates[]; .[46] > 0.15)))|length)}' /mnt/xdata/baylee/v6t-ranked-strategie-20261130/daten/fit-sparse/*.json
```

Replace `fit-sparse` with `control-sparse` for the control split. This is a
feature-derived count; a new full replay is required to measure grouping over
all original inputs. The targeted strict library tests passed offline on CPU;
no live deployment or benchmark game was run.

## Group-member follow-up

Encoder 10 groups these objects into a shared entity and SingleChoice
candidate. Calling the same unmodified network again cannot identify a group
member: its per-member representations have already been collapsed. A
separate experimental member head was trained on 338 fit and 105 control
LLM decisions recovered from 61 and 16 exact replayed games. Every member
action was checked against the engine offer and encoded back to the same group.
Its own-view features include first-observed battlefield age, plus common E10
context, without an object-ID input. Fit top-1 was 42.16% versus 34.84%
uniform; control was 31.43% versus 30.86% uniform. These small-sample results
do not establish useful strength. Three fit decisions and no control decisions
had an exact maximum-score tie. CPU ONNX and PyTorch outputs differed by at
most 2.39e-7 for the checked example, and a permutation check passed.

The predeclared local source, numeric samples, report, and experimental model
are under `/mnt/xdata/baylee/v6t-ranked-strategie-20261130/member-data/`.
E10 grouping and seat-knowledge source files are identical between the
replayed `12a98cea80` build and this branch's original base, but the replay
reconstructs views at input boundaries while the live adapter consumes wire
view frames. Equivalent full age history and catalog binding have not been
established. Consequently `--strict-member-head` deliberately fails before
starting Ranked; it does not load or run this head. Group choices remain
fail-closed. Do not treat the ONNX parity check as a live seat qualification.

## Verification on acenb

The subsequent host replay used the original engine commit `12a98cea80` and
fed its serialized envelopes into each seat's real `TableMemory` from
opening. All 338 FIT choices (1,114 members) and 105 control choices (407
members) reproduced both features and group ordering exactly. Of 27,920
recorded inputs, 27,914 matched an outstanding socket question. The six
remaining inputs were terminal concessions. The evidence covers these 77
archive records and the regenerated host stream. Original wire captures were
unavailable.

The optional E10 strict seat now binds the audited ONNX member head before
opening. In a teacher-forced prefix from archival record SHA-256
`d60fc01c6079b2eec4452ee180840f5c6cf2241cc0824618725867663404eb00`,
the trained K2 deliberation model selected a group of two at input 91.
Seat 1's member head chose an individually offered action with no tie.
The original engine accepted it and reached state hash `f9e53a6ce6c0d558`.
The action differed from the teacher's. The prefix contained 22 earlier
differences between seat proposals and the actions actually replayed.
The test ended on acceptance. The local receipts, model bindings and audit
sources are in `/home/ace/baylee-training/member-tablememory-acenb-01`.
