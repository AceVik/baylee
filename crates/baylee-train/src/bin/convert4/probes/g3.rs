//! G3 learns only from completed pairs. Keep the original frames and the
//! full JSON audit even where the training index leaves out a probe.

use super::{BTreeMap, BTreeSet, DISTILL_PROBE_CONTRACT, Row, Step4, Value, ensure, json};
use crate::{Args, bundle_distill};

mod split;
pub(crate) use split::TrainPool;

pub(super) const SELECTION: &str = "g3_terminal_pairs_v1";

pub(crate) fn configure(args: &mut Args) -> anyhow::Result<()> {
    ensure!(
        args.encoder_version == 11,
        "--g3-outcomes needs --encoder-version 11"
    );
    let dir = args.out.join("bundle-distill");
    ensure!(
        args.coarse_classes.as_ref().is_none_or(|path| path == &dir),
        "--g3-outcomes writes --coarse-classes under {}",
        dir.display()
    );
    args.coarse_classes = Some(dir);
    Ok(())
}

/// `Runs::admit` has already checked every deck against the train manifest
/// and checked the mode, rival and public prior of any search present.
fn admit(run: &Value) -> anyhow::Result<()> {
    let search = &run["search"];
    ensure!(
        run["deck_split"] == "train"
            && run["numbers_only"] == false
            && run["policy_mode"] == "raw"
            && run["distill"]["contract"] == bundle_distill::DISTILL_CONTRACT
            && run["distill"]["probe"]["contract"] == DISTILL_PROBE_CONTRACT
            && search["candidates"] == 2
            && search["provenance"] == "the_policys_own",
        "--g3-outcomes needs raw train records with fair, measured distillation probes"
    );
    ensure!(
        search["until_game_over"] == true
            && search["house_in_worlds"] == "stops"
            && search["rollout"] == "net_for_every_chair_other_seats_from_world_view_only",
        "--g3-outcomes needs --search-until-game-over --search-house-free --search-neural-opponent"
    );
    Ok(())
}

/// The replay has already bound the two indices to N and R. It must also
/// have played N and be able to write both entries to the coarse sidecar.
pub(crate) fn check_recorded(row: &Row, step: &Step4) -> Result<(), String> {
    let label = step.distill.as_ref().and_then(|block| block.label.as_ref());
    if !label.is_some_and(|label| {
        label.label_kind == "priority"
            && label.played == Some(row.n_idx)
            && label.net_answer.single_idx == Some(row.n_idx)
    }) || step
        .cand_classes
        .as_ref()
        .is_none_or(|classes| usize::from(row.n_idx.max(row.r_idx)) >= classes.len())
    {
        return Err(format!(
            "--g3-outcomes needs recorded N and both coarse classes at game {} seat {} cursor {}",
            row.game, row.seat, row.cursor
        ));
    }
    Ok(())
}

fn exclusion(row: &Row) -> Option<&'static str> {
    let expected = 2 * u64::from(row.worlds);
    if row.worlds < 4 {
        Some("too_few_worlds")
    } else if row.rollouts != expected {
        Some("incomplete_round")
    } else if row.house_answers != 0 {
        Some("house_answers")
    } else if row.stops != 0 || u64::from(row.terminal) != expected {
        Some("nonterminal")
    } else if !(row.halves.iter().all(|&x| x > 0.0) || row.halves.iter().all(|&x| x < 0.0)) {
        Some("halves_tied_or_disagree")
    } else if !row.mean.is_finite() || !(row.r_ahead() || row.n_ahead()) {
        Some("within_standard_error")
    } else {
        None
    }
}

pub(super) fn select(
    rows: &mut Vec<Row>,
    validation_games: &BTreeSet<u32>,
) -> anyhow::Result<Value> {
    let total = rows.len();
    let mut by_reason = BTreeMap::<_, usize>::new();
    rows.retain(|row| {
        if let Some(reason) = exclusion(row) {
            *by_reason.entry(reason).or_default() += 1;
            return false;
        }
        true
    });
    let validation = rows
        .iter()
        .filter(|row| validation_games.contains(&row.game))
        .count();
    let training = rows.len() - validation;
    let counts = json!({"total": total, "kept": rows.len(), "training": training,
        "validation": validation, "dropped": total - rows.len(),
        "dropped_by_reason": by_reason});
    ensure!(
        training > 0 && validation > 0,
        "--g3-outcomes needs terminal pairs in both training and validation: {counts}"
    );
    eprintln!("[convert4] {SELECTION} {counts}");
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser as _;

    #[test]
    fn g3_requires_a_bundle_and_writes_the_recorded_choices_beside_the_probes() {
        let base = [
            "convert4",
            "--runs",
            "train",
            "--out",
            "data",
            "--train-manifest",
            "m.json",
            "--g3-outcomes",
        ];
        assert!(Args::try_parse_from(base).is_err());
        assert!(Args::try_parse_from(base.into_iter().chain(["--bundle-distill"])).is_err());
        assert!(
            Args::try_parse_from([
                "convert4",
                "--out",
                "data",
                "--train-manifest",
                "m.json",
                "--bundle-distill",
                "--g3-outcomes",
                "--val-runs",
                "validation"
            ])
            .is_err()
        );
        let parse = |extra: &[&str]| {
            Args::try_parse_from(
                base.into_iter()
                    .chain(["--bundle-distill", "--val-runs", "validation"])
                    .chain(extra.iter().copied()),
            )
        };
        assert!(parse(&["--val-every", "10"]).is_err());
        assert!(configure(&mut parse(&[]).unwrap()).is_err());
        let mut args = parse(&["--encoder-version", "11"]).unwrap();
        configure(&mut args).unwrap();
        assert_eq!(args.coarse_classes, Some(args.out.join("bundle-distill")));
        configure(&mut args).unwrap();
        args.coarse_classes = Some("elsewhere".into());
        assert!(configure(&mut args).is_err());
    }

    #[cfg(feature = "onnx")]
    #[test]
    fn g3_accepts_eval4_terminal_measurement_and_rejects_other_sources() {
        use baylee_train::netplay4::search::{Rival4, SearchConfig4, Selection4};
        let search = SearchConfig4::new(2, 4, 512)
            .unwrap()
            .with_rival(Rival4::Distill)
            .with_selection(Selection4::Measure)
            .unwrap()
            .with_fair(true)
            .with_game_end(true)
            .with_neural_opponent(true)
            .with_house_free(true);
        let source = json!({
            "deck_split": "train", "numbers_only": false, "policy_mode": "raw",
            "distill": {"contract": bundle_distill::DISTILL_CONTRACT,
                "probe": {"contract": DISTILL_PROBE_CONTRACT}},
            "search": search.metadata(),
        });
        admit(&source).unwrap();
        for (path, value) in [
            ("/numbers_only", json!(true)),
            ("/deck_split", json!("test")),
            ("/policy_mode", json!("tactical")),
            ("/distill/probe", Value::Null),
            ("/search", Value::Null),
            (
                "/search/provenance",
                json!("search_without_behavior_logprob"),
            ),
            ("/search/until_game_over", json!(false)),
            ("/search/house_in_worlds", json!("plays")),
            (
                "/search/rollout",
                search.with_neural_opponent(false).metadata()["rollout"].clone(),
            ),
        ] {
            let mut other = source.clone();
            *other.pointer_mut(path).unwrap() = value;
            assert!(admit(&other).is_err(), "{path}");
        }
    }
}
