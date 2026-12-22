use super::*;
use baylee_client_core::cardquery::PoolFactsBody;
use std::collections::BTreeSet;

fn test_facts() -> facts::Facts {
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
        let (child, edits) = d.improve(&base, 1, true)?;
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
        let rows = save(dir.path(), format.as_str(), &d, &child)?;
        let blocked = checker_copy(&facts, *changed[0].1);
        assert!(!blocked.check(format, &rows, now).passed());
        assert_eq!(d.checked(&rows)?.hash(), child.hash());
        assert_eq!(d.improve(&base, 1, true)?.0.hash(), child.hash());
    }
    Ok(())
}

fn checker_copy(facts: &facts::Facts, id: baylee_core::ids::CardIndex) -> Checker<'_> {
    Checker::new(facts).excluding(&BTreeSet::from([id]))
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
