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
