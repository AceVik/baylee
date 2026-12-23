use super::*;
use baylee_client_core::cardquery::PoolFactsBody;
use std::collections::BTreeSet;

pub(crate) fn test_facts() -> facts::Facts {
    let mut cards: Vec<Vec<u32>> = baylee_cards::all()
        .filter(|d| {
            d.index.get().is_multiple_of(3) || baylee_cards::formats::is_basic_land(d.index)
        })
        .map(|d| vec![d.index.get(), 0])
        .collect();
    cards.sort();
    facts::Facts {
        gateway: "https://gateway.test".into(),
        fetched: "2026-12-01T00:00:00Z".into(),
        blocked: Vec::new(),
        pool: PoolFactsBody {
            version: "0123456789abcdef".into(),
            formats: vec!["commander".into(), "standard".into(), "vintage".into()],
            sets: Vec::new(),
            verdicts: vec!["lll".into()],
            cards,
        },
    }
}

#[test]
fn legal_builds_and_swaps_preserve_limits_and_round_trip() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let facts = test_facts();
    let checker = Checker::new(&facts);
    let now = &facts.fetched;
    let model = synergy::Model::default();
    let pool = Pool::from_cards(
        baylee_cards::all()
            .map(|def| def.index)
            .filter(|id| checker.playable(Format::Standard, *id, now)),
        &BTreeSet::new(),
    );
    for format in [Format::Standard, Format::Highlander, Format::Commander] {
        let d = Designer {
            checker: &checker,
            format,
            now,
            model: &model,
            pool: &pool,
            cards: pool.entries.iter().map(|c| (c.card, &c.profile)).collect(),
        };
        let (base, trials) = d.build(88, 1)?;
        assert_eq!(trials.len(), 1);
        assert_eq!(
            base.main.len() + base.leaders.len(),
            if format == Format::Standard { 60 } else { 100 }
        );
        assert_eq!(base.leaders.is_empty(), format != Format::Commander);
        let series = series::Series::default();
        let (child, edits) = d.improve(&base, 1, true, &series)?;
        assert_eq!(edits.len(), 1);
        assert_eq!(base.leaders, child.leaders);
        assert_eq!(base.main.len(), child.main.len());
        let changed: Vec<_> = base
            .main
            .iter()
            .zip(&child.main)
            .filter(|(old, new)| old != new)
            .collect();
        assert_eq!(changed.len(), 1);
        assert!(d.control(&base, &base, 37).is_err());
        let (control, _) = d.control(&base, &child, 37)?;
        assert_eq!(control.hash(), d.control(&base, &child, 37)?.0.hash());
        assert_ne!(control.hash(), child.hash());
        assert_ne!(control.hash(), base.hash());
        let differences: Vec<_> = child
            .main
            .iter()
            .zip(&control.main)
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(differences.len(), 1);
        let (proposal, alternate) = differences[0];
        assert_eq!(proposal, changed[0].1);
        assert_eq!(d.cards[proposal].mana_value, d.cards[alternate].mana_value);
        assert_eq!(d.checked(&control.rows())?.hash(), control.hash());
        let rows = save(dir.path(), format.as_str(), &d, &child)?;
        let blocked = checker_copy(&facts, *changed[0].1);
        assert!(!blocked.check(format, &rows, now).passed());
        assert_eq!(d.checked(&rows)?.hash(), child.hash());
        assert_eq!(d.improve(&base, 1, true, &series)?.0.hash(), child.hash());
        if format == Format::Standard {
            check_probe(&d, &base, &child, &control)?;
            let dir = dir.path();
            save(dir, "selected.txt", &d, &base)?;
            let mut report = json!({
                "schema":"deck_lab_v1", "format":"standard", "selected_hash":base.hash(),
                "decision":"keep_unconfirmed", "comparison_kind":"edits",
                "comparison":{"unclean_games":0}, "swaps":edits, "recent":Feedback::default(),
                "base": d.describe(&base), "proposal": d.describe(&child)
            });
            write_report(dir, "result.json", &report)?;
            let mut history = series::Series::default();
            let (retained, _) = history.resume(dir, &d)?;
            assert_eq!(retained.hash(), base.hash());
            let (next, _) = d.improve(&retained, 1, true, &history)?;
            assert_ne!(child.hash(), next.hash());
            assert_ne!(base.hash(), next.hash());
            report["selected_hash"] = json!(child.hash());
            write_report(dir, "result.json", &report)?;
            assert!(history.resume(dir, &d).is_err());
        }
    }
    Ok(())
}

// On/off parity for a complete paired table, including the matched control.
fn check_probe(d: &Designer<'_>, base: &List, child: &List, control: &List) -> Result<()> {
    let plans = matches::Plans {
        trace: None,
        base: Plan::build(d, base),
        challenger: Plan::build(d, child),
        control: Some(Plan::build(d, control)),
    };
    let play = |probe| -> Result<Value> {
        Ok(serde_json::to_value(matches::evaluate(
            &base.rows(),
            &child.rows(),
            Some(&control.rows()),
            &[base.rows()],
            d.format,
            71,
            1,
            None,
            false,
            probe,
        )?)?)
    };
    let plain = play(None)?;
    let mut measured = play(Some(&plans))?;
    assert_eq!(measured["unclean_games"], 0);
    for arm in ["base_by_seat", "challenger_by_seat", "control_by_seat"] {
        let pair = measured["tables"][0][arm].as_array_mut().unwrap();
        assert_eq!(pair.len(), 2);
        for game in pair {
            let probe = game.as_object_mut().unwrap().remove("plan_probe").unwrap();
            assert!(probe["observations"].as_u64().unwrap() > 0);
            assert!(probe["first_match"].is_object());
        }
    }
    assert_eq!(measured, plain);
    Ok(())
}

fn checker_copy(facts: &facts::Facts, id: baylee_core::ids::CardIndex) -> Checker<'_> {
    Checker::new(facts).excluding(&BTreeSet::from([id]))
}

#[test]
fn trace_is_explicit_and_never_part_of_confirmation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let parse = |flag| {
        Args::try_parse_from([
            "deck_lab", "--facts", "absent", "--format", "standard", "--out", "unused", "--tables",
            "1", flag,
        ])
    };
    let mut args = parse("--plan-probe")?;
    args.out = dir.path().join("fresh");
    assert!(args.plan_probe == Some(ProbeMode::Summary));
    validate(&args)?;
    assert!(!should_compare(&args, true)?);
    for flag in ["--plan-probe=trace", "--plan-probe=replay"] {
        let mut trace = parse(flag)?;
        trace.out.clone_from(&args.out);
        assert!(validate(&trace).is_err());
        trace.model = Some(PathBuf::from("net"));
        validate(&trace)?;
        assert!(should_compare(&trace, false)?);
        assert!(should_compare(&trace, true).is_err());
        trace.confirm_tables = 1;
        assert!(validate(&trace).is_err());
        assert!(!trace.out.exists());
    }
    Ok(())
}

#[test]
fn research_never_overwrites_or_silently_substitutes_a_pilot() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut args = Args::try_parse_from([
        "deck_lab", "--facts", "absent", "--format", "standard", "--out", "unused",
    ])?;
    args.out = dir.path().to_owned();
    assert!(
        run(&args)
            .unwrap_err()
            .to_string()
            .contains("new research directory")
    );
    args.out = dir.path().join("fresh");
    args.model = Some(PathBuf::from("nonexistent_model"));
    assert!(run(&args).unwrap_err().to_string().contains("--tables"));
    assert!(!args.out.exists());
    Ok(())
}
