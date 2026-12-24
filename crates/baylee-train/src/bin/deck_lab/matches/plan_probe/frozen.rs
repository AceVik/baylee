//! An opt-in Rust/PyTorch integration test. Only inputs of the accepted
//! opening decisions cross a local pipe. No game data is written to disk.
use super::alignment::relations;
use super::{
    EntityFrame, Plan, project,
    tests::{bear_preset, opening_preset},
};
use crate::matches::{Pilot, neural};
use anyhow::{Context as _, Result, ensure};
use baylee_core::ids::PlayerId;
use baylee_core::preset::GamePreset;
use baylee_driver::rowdump::{DumpRow, TensorData};
use baylee_gamehost::Session;
use baylee_train::features4::SourceKind4;
use baylee_train::netplay4::NetPlayer4;
use baylee_train::netplay4::capture::RowCapture4;
use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Stdio};

mod casts;
use casts::payoff::lord::transfer;

fn two_bears() -> (Plan, GamePreset) {
    opening_preset(&[
        "24 Forest".into(),
        "18 Grizzly Bears".into(),
        "18 Runeclaw Bear".into(),
    ])
}

fn mixed_spells() -> (Plan, GamePreset) {
    let (plan, mut preset) = opening_preset(&[
        "24 Forest".into(),
        "10 Grizzly Bears".into(),
        "10 Runeclaw Bear".into(),
        "16 Hill Giant".into(),
    ]);
    preset.seed = 41;
    (plan, preset)
}

#[test]
fn mixed_opening_exposes_distinct_mechanical_scores() -> Result<()> {
    let (plan, preset) = mixed_spells();
    let game = Session::new(&preset).context("mixed opening")?;
    let (_, view) = [PlayerId::new(0), PlayerId::new(1)]
        .into_iter()
        .find_map(|s| game.view_for_with_announcement_context(s))
        .context("opening question")?;
    let scores = view
        .hand
        .iter()
        .filter_map(|card| plan.features(card.card.index))
        .map(|axes| axes[2].to_bits())
        .collect::<std::collections::BTreeSet<_>>();
    ensure!(
        scores.len() >= 2,
        "need two distinct visible synergy scores"
    );
    Ok(())
}

#[test]
fn opening_spells_have_a_mechanical_link_only_with_a_distinct_partner() {
    use baylee_core::generated::index::{GRIZZLY_BEARS, RUNECLAW_BEAR};
    let (alone, _) = bear_preset();
    let (paired, _) = two_bears();
    assert_eq!(alone.features(GRIZZLY_BEARS), Some([0.; 4]));
    for card in [GRIZZLY_BEARS, RUNECLAW_BEAR] {
        assert!(paired.features(card).unwrap()[2] > 0.);
    }
}

fn fixture(
    net: &mut NetPlayer4,
    (plan, preset): (Plan, GamePreset),
    choice: Option<casts::Choice>,
) -> Result<Value> {
    capture_fixture(net, &plan, &preset, choice, None)
}

enum Trio<'a> {
    Single(&'a transfer::Position),
    Dual(&'a transfer::dual::DualPosition, DualProbe),
}

#[derive(Clone, Copy)]
enum DualProbe {
    Both,
    Masks,
}

fn opening_game(
    net: &mut NetPlayer4,
    preset: &GamePreset,
    choice: Option<casts::Choice>,
) -> Result<(Session, PlayerId)> {
    ensure!(choice.is_some() == preset.house_rules.scenario.is_some());
    let mut game = Session::new(preset).context("opening game")?;
    let seat = [PlayerId::new(0), PlayerId::new(1)]
        .into_iter()
        .find(|&s| game.view_for_with_announcement_context(s).is_some())
        .context("opening seat")?;
    game.set_fair_scouting(true);
    game.discard_frames();
    ensure!(game.take_over(seat), "opening seat unavailable");
    net.reseed(0);
    net.init_game(preset);
    // Both seats can be asked at the opening. As in the match loop, feed
    // each passive view before advancing the other seat's pending answer.
    let mut observations = super::Observations::new(&[], None);
    for _ in 0..16 {
        if !game.needs_pump() {
            break;
        }
        neural::step(net, &mut game, seat.get(), &mut observations)?;
    }
    ensure!(!game.needs_pump(), "other seat still has pending answers");
    if let Some(choice) = choice {
        choice.tap_forests(&mut game, seat, |view| net.observe(view))?;
    }
    net.observe(&game.observe_view_with_announcement_context(seat))?;
    Ok((game, seat))
}

fn capture_fixture(
    net: &mut NetPlayer4,
    plan: &Plan,
    preset: &GamePreset,
    choice: Option<casts::Choice>,
    trio: Option<&Trio<'_>>,
) -> Result<Value> {
    let (mut game, seat) = opening_game(net, preset, choice)?;
    let (pending, view) = game
        .view_for_with_announcement_context(seat)
        .context("opening question")?;
    let mut capture = RowCapture4::one_decision();
    capture.set_context(0, seat.get());
    ensure!(net.set_capture(Some(capture)).is_none());
    let answer = net
        .act_strict_raw(&view, &pending, &[None, None])
        .map_err(|_| anyhow::anyhow!("strict opening decision failed"))?;
    let captured = net.set_capture(None).context("missing capture")?;
    ensure!(answer.provenance.source == SourceKind4::Net);
    let (state, menu) = net.policy_encoding(&view, &pending, &[None, None]);
    let frame = project(plan, &view, &state);
    let masks = matches!(trio, Some(Trio::Dual(_, DualProbe::Masks)));
    let (casts, sources) = match trio {
        Some(Trio::Single(position)) => (
            json!(position.locate(&pending, &view, &state, &menu)?),
            None,
        ),
        Some(Trio::Dual(position, _)) => {
            let rows = position.locate(&pending, &view, &state, &menu)?;
            (json!(rows.casts), Some(rows.sources))
        }
        None => (
            json!(
                choice
                    .map(|pair| pair.locate(&pending, &view, &state, &menu))
                    .transpose()?
            ),
            None,
        ),
    };
    game.act_slice(seat, answer.action, 0)
        .map_err(|_| anyhow::anyhow!("opening decision refused"))?;
    let row = captured.into_decision()?;
    ensure!(row.meta.k == 2 && row.meta.graph == 2 && row.meta.seat == seat.get());
    ensure!(row.meta.candidates >= 2 && row.meta.candidates as usize == menu.candidates.len());
    let actual = row
        .tensor("entity_feat")
        .and_then(|t| t.f32s())
        .context("entity input")?;
    ensure!(
        actual.iter().eq(state.entity_feat.iter().flatten()),
        "entity ordering differs"
    );
    let candidates = row
        .tensor("cand_feat")
        .and_then(|t| t.f32s())
        .context("candidate input")?;
    ensure!(
        candidates
            .iter()
            .eq(menu.candidates.iter().flat_map(|c| &c.feat)),
        "menu differs"
    );
    ensure!(
        net.rule_refs_left_out() == 0,
        "missing references in the tested decision"
    );
    let mut value = payload(row, &frame)?;
    value["casts"] = casts;
    if let Some(rows) = sources {
        value["sources"] = json!(rows);
    }
    let links = relations::links(&view, &pending, &state, &menu);
    value["counts"] = json!(relations::candidate_counts(&links, menu.candidates.len()));
    value["mana_counts"] = json!(relations::mana_cast_counts(&links, menu.candidates.len()));
    value["lord_counts"] = json!(relations::lord_counts(&links, menu.candidates.len()));
    value["artifact_counts"] = json!(relations::artifact_mana_counts(
        &view, &pending, &state, &menu
    ));
    value["links"] = json!(links);
    if masks {
        let [first, second] = sources.context("missing source rows")?;
        ensure!(first != second && links.iter().all(|l| [first, second].contains(&l.partner)));
        // Keep the board, menu and baseline untouched. Only the extra
        // projection receives a different subset of the original links.
        let (archdruid, kudro): (Vec<_>, Vec<_>) =
            links.into_iter().partition(|l| l.partner == first);
        ensure!(archdruid.len() == 3 && kudro.len() == 3);
        let n = menu.candidates.len();
        value["mask_counts"] = json!([
            relations::lord_counts(&archdruid, n),
            relations::lord_counts(&kudro, n),
            relations::lord_counts(&[], n),
        ]);
    }
    Ok(value)
}

fn payload(row: DumpRow, frame: &EntityFrame) -> Result<Value> {
    let mut tensors = serde_json::Map::new();
    for t in row.tensors {
        let (dtype, data) = match t.data {
            TensorData::F32(v) => ("f32", json!(v)),
            TensorData::I64(v) => ("i64", json!(v)),
            TensorData::Bool(v) => ("bool", json!(v)),
        };
        let tensor = json!({"dims": t.dims, "dtype": dtype, "data": data});
        ensure!(tensors.insert(t.name, tensor).is_none(), "duplicate tensor");
    }
    Ok(json!({"tensors": tensors, "frame": frame}))
}

fn comparison(net: &mut NetPlayer4) -> Result<Value> {
    use casts::Choice::{BearElf, CourserSpider, IngotTome};
    let alone = fixture(net, bear_preset(), None)?;
    let paired = fixture(net, two_bears(), None)?;
    let mixed = fixture(net, mixed_spells(), None)?;
    let [bears, elves] = casts::paired_presets();
    let casts = fixture(net, bears, Some(BearElf))?;
    let elf_casts = fixture(net, elves, Some(BearElf))?;
    let mut cases = json!({
        "schema": "deck_plan_frozen_v12", "alone": alone, "paired": paired, "mixed": mixed,
        "casts": casts, "elf_casts": elf_casts,
    });
    for (name, _, position) in casts::payoff::positions() {
        cases[name] = fixture(net, position, Some(BearElf)).context(name)?;
    }
    for (name, _, position) in casts::payoff::mana_value::positions() {
        cases[name] = fixture(net, position, Some(CourserSpider)).context(name)?;
    }
    for (name, _, position) in casts::payoff::mana_value::artifact_positions() {
        cases[name] = fixture(net, position, Some(IngotTome)).context(name)?;
    }
    for (name, position) in casts::payoff::lord::frozen_positions() {
        cases[name] = fixture(net, position, Some(BearElf)).context(name)?;
    }
    Ok(cases)
}

#[test]
#[ignore = "requires a trusted local V5/E11 checkpoint, matching FP32 graphs and PyTorch"]
fn frozen_deck_projection_on_an_accepted_decision() -> Result<()> {
    run_frozen(
        "test_deck_plan_frozen.FrozenDeckPlanTests.test_e11_frozen_policy",
        comparison,
    )
}

#[test]
#[ignore = "requires a trusted local V5/E11 checkpoint, matching FP32 graphs and PyTorch"]
fn frozen_subtype_transfer() -> Result<()> {
    run_frozen(
        "test_subtype_transfer.SubtypeTransferTests.test_e11_transfer",
        |net| transfer_fixture(net, "deck_plan_subtype_transfer_v1", transfer::positions()),
    )
}

#[test]
#[ignore = "requires a trusted local V5/E11 checkpoint, matching FP32 graphs and PyTorch"]
fn frozen_subtype_switch() -> Result<()> {
    run_frozen(
        "test_subtype_transfer.SubtypeTransferTests.test_e11_switch",
        |net| {
            transfer_fixture(
                net,
                "deck_plan_subtype_switch_v1",
                transfer::switched_positions(),
            )
        },
    )
}

#[test]
#[ignore = "requires a trusted local V5/E11 checkpoint, matching FP32 graphs and PyTorch"]
fn frozen_subtype_dual() -> Result<()> {
    run_frozen(
        "test_subtype_transfer.SubtypeTransferTests.test_e11_dual",
        |net| dual_fixture(net, DualProbe::Both),
    )
}

#[test]
#[ignore = "requires a trusted local V5/E11 checkpoint, matching FP32 graphs and PyTorch"]
fn frozen_subtype_masks() -> Result<()> {
    run_frozen(
        "test_subtype_transfer.SubtypeTransferTests.test_e11_masks",
        |net| dual_fixture(net, DualProbe::Masks),
    )
}

fn dual_fixture(net: &mut NetPlayer4, probe: DualProbe) -> Result<Value> {
    let schema = match probe {
        DualProbe::Both => "deck_plan_subtype_dual_v1",
        DualProbe::Masks => "deck_plan_subtype_masks_v1",
    };
    let reference = transfer_reference(net)?;
    let mut cases = serde_json::Map::new();
    for position in transfer::dual::positions() {
        let value = capture_fixture(
            net,
            &position.plan,
            &position.preset,
            Some(casts::Choice::BearElf),
            Some(&Trio::Dual(&position, probe)),
        )
        .with_context(|| position.name.clone())?;
        ensure!(cases.insert(position.name, value).is_none());
    }
    ensure!(cases.len() == 6);
    Ok(json!({"schema": schema, "reference": reference, "cases": cases}))
}

fn transfer_reference(net: &mut NetPlayer4) -> Result<Value> {
    let (_, base) = casts::payoff::lord::frozen_positions()
        .find(|(name, _)| *name == "archdruid")
        .context("missing reference")?;
    fixture(net, base, Some(casts::Choice::BearElf))
}

fn transfer_fixture(
    net: &mut NetPlayer4,
    schema: &str,
    positions: impl Iterator<Item = transfer::Position>,
) -> Result<Value> {
    let reference = transfer_reference(net)?;
    let mut cases = serde_json::Map::new();
    for position in positions {
        let value = capture_fixture(
            net,
            &position.plan,
            &position.preset,
            Some(casts::Choice::BearElf),
            Some(&Trio::Single(&position)),
        )
        .with_context(|| position.name.clone())?;
        ensure!(cases.insert(position.name, value).is_none());
    }
    ensure!(cases.len() == 12);
    Ok(json!({"schema": schema, "reference": reference, "cases": cases}))
}

fn run_frozen(test_name: &str, build: fn(&mut NetPlayer4) -> Result<Value>) -> Result<()> {
    let root = Path::new(&std::env::var("BAYLEE_DECK_FROZEN_ROOT")?).canonicalize()?;
    let digest = std::env::var("BAYLEE_DECK_FROZEN_SHA256")?;
    ensure!(baylee_train_ops::files::sha256(&root.join("net.pt"))? == digest);
    let drift = std::env::var("BAYLEE_TEST_CATALOG_DRIFT").as_deref() == Ok("1");
    let Pilot::Net(mut net) = neural::load(&root.join("graphs"), drift)? else {
        anyhow::bail!("expected a neural pilot");
    };
    let identity = net.model_identity();
    ensure!(identity.encoder_version == 11 && identity.model_version == 5);
    ensure!(identity.source_checkpoint_sha256.as_deref() == Some(digest.as_str()));
    ensure!(identity.depth_graph_sha256.get(&2) == Some(&identity.onnx_sha256));
    let value = build(&mut net)?;
    let trainer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/trainer");
    let python = if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    };
    let mut child = Command::new(trainer.join(python))
        .current_dir(&trainer)
        .env("BAYLEE_DECK_FROZEN_ROOT", &root)
        .env("BAYLEE_DECK_FROZEN_SHA256", digest)
        .args(["-m", "unittest", "-v", test_name])
        .stdin(Stdio::piped())
        .spawn()?;
    let sent = serde_json::to_writer(child.stdin.take().context("missing test pipe")?, &value);
    let result = child.wait()?;
    sent?;
    ensure!(result.success(), "frozen PyTorch test failed");
    Ok(())
}
