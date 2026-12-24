use super::*;
use baylee_cards::decks::{by_name, leader_of};
use baylee_client_core::{cardquery::PoolFactsBody, lobby::BlockedCard};

const CAPTURED: i64 = 1_798_000_000;
type Lists = [Vec<[Vec<String>; 3]>; 3];

fn fixture() -> (Facts, Lists) {
    let leader = baylee_cards::all()
        .find(|def| {
            matches!(
                def.coverage,
                baylee_cards::dsl::Coverage::Generated | baylee_cards::dsl::Coverage::Implemented
            ) && leader_of(def.index).is_some_and(|l| l.eligible_alone)
                && def
                    .color_identity
                    .contains(baylee_core::color::Color::Green)
                && by_name(def.name()) == Some(def.index)
        })
        .unwrap()
        .name();
    let mut cards: Vec<_> = ["Forest", "Swamp", "Island", "Plains", "Sol Ring", leader]
        .into_iter()
        .map(|name| vec![by_name(name).unwrap().get(), 0])
        .collect();
    cards.sort();
    let facts = Facts {
        gateway: "https://gateway.test".into(),
        fetched: facts::utc(CAPTURED),
        pool: PoolFactsBody {
            version: "0123456789abcdef".into(),
            formats: vec!["commander".into(), "standard".into(), "vintage".into()],
            sets: vec![],
            verdicts: vec!["lll".into()],
            cards,
        },
        blocked: vec![],
    };
    let rows = |main: &[&str], side: &[&str], lead: &[&str]| {
        [main, side, lead].map(|zone| zone.iter().map(ToString::to_string).collect())
    };
    let lists = [
        vec![
            rows(&["59 Island", "1 Forest"], &["1 Swamp"], &[]),
            rows(&["60 Plains"], &[], &[]),
        ],
        vec![
            rows(&["100 Island"], &[], &[]),
            rows(&["100 Plains"], &[], &[]),
        ],
        vec![
            rows(&["99 Forest"], &[], &[leader]),
            rows(&["98 Forest", "1 Sol Ring"], &[], &[leader]),
        ],
    ];
    (facts, lists)
}

fn check(facts: &Facts, lists: &Lists, time: i64) -> Result<Admitted> {
    check_shuffles(facts, lists, time, [[31], [32], [33]])
}

fn check_shuffles(
    facts: &Facts,
    lists: &Lists,
    time: i64,
    shuffles: [[u64; 1]; 3],
) -> Result<Admitted> {
    let formats = [Format::Standard, Format::Highlander, Format::Commander];
    let pools = std::array::from_fn(|i| Pool {
        format: formats[i],
        lists: &lists[i],
        shuffles: &shuffles[i],
    });
    admit(7, [1; 32], facts, time, &pools, &BTreeSet::new())
}

#[cfg(feature = "onnx")]
pub(super) fn admitted_fixture() -> Result<Admitted> {
    let (facts, lists) = fixture();
    check(&facts, &lists, CAPTURED)
}

#[cfg(feature = "onnx")]
pub(super) fn different_table(shuffle: u64, change_other: bool) -> Result<Admitted> {
    let (facts, mut lists) = fixture();
    if change_other {
        lists[0][1][0] = vec!["60 Swamp".into()];
    }
    check_shuffles(&facts, &lists, CAPTURED, [[shuffle], [32], [33]])
}

#[test]
fn bind_physical_copies_to_the_host_deck() -> Result<()> {
    let (facts, mut lists) = fixture();
    let original = check(&facts, &lists, CAPTURED)?;
    let (table, decks) = original.table(0).unwrap();
    let id = original.table_id(0).unwrap();
    assert_eq!(
        table.house_seeds,
        [0, 1].map(|seat| baylee_ai::policy_seed(&id, seat))
    );
    assert!(original.table_id(3).is_none());
    let [main, side, leaders] = ranked::playable_rows(decks[0]).unwrap();
    let actual = ranked::registration("standard", &main, &side, &leaders).unwrap();
    assert_eq!(table.decks[0], actual.digest);
    assert_eq!(original.table(2).unwrap().1[0].commanders.len(), 1);
    assert!(original.table(3).is_none());
    lists[0][0][0].reverse();
    let reordered = check(&facts, &lists, CAPTURED)?;
    assert_eq!(original.plan().registration, reordered.plan().registration);
    assert_eq!(decks[0].main, reordered.table(0).unwrap().1[0].main);
    lists[0][0][0][0].push_str(" scryfall=00000000-0000-0000-0000-000000000001");
    let alternate = check(&facts, &lists, CAPTURED)?;
    assert_ne!(original.plan().registration, alternate.plan().registration);
    assert_ne!(decks[0].main, alternate.table(0).unwrap().1[0].main);
    #[cfg(feature = "onnx")]
    {
        let err = alternate
            .deal(
                0,
                baylee_train_ops::evaluation::fair_duel::Opponent::Expert,
                1,
            )
            .err()
            .unwrap();
        assert!(err.to_string().contains("unresolved duel printing"));
    }
    Ok(())
}

#[test]
fn frozen_blocks_apply_to_all_zones_and_expire_at_capture() -> Result<()> {
    let (mut facts, lists) = fixture();
    let original = check(&facts, &lists, CAPTURED)?;
    assert!(check(&facts, &lists, CAPTURED + 1).is_err());
    for name in ["Island", "Swamp", &lists[2][0][2][0]] {
        facts.blocked = vec![BlockedCard {
            index: by_name(name).unwrap().get(),
            name: name.into(),
            reason: "fixture".into(),
            until: Some(facts::utc(CAPTURED + 1)),
        }];
        let err = check(&facts, &lists, CAPTURED).err().unwrap();
        assert!(err.to_string().contains("blocked card"));
        facts.blocked[0].until = Some(facts::utc(CAPTURED));
        let expired = check(&facts, &lists, CAPTURED)?;
        assert_eq!(expired.plan().tables, original.plan().tables);
        assert_ne!(expired.plan().registration, original.plan().registration);
    }
    Ok(())
}

#[test]
fn refuse_repeated_decks_wrong_shape_and_missing_legality() {
    let (mut facts, lists) = fixture();
    let mut bad = lists.clone();
    bad[0][1] = bad[0][0].clone();
    bad[0][1][0].reverse();
    assert!(check(&facts, &bad, CAPTURED).is_err());
    bad = lists.clone();
    bad[1][0] = lists[0][0].clone();
    assert!(check(&facts, &bad, CAPTURED).is_err());
    facts.pool.verdicts[0] = "ll-".into();
    assert!(check(&facts, &lists, CAPTURED).is_err());
}

#[cfg(feature = "onnx")]
#[test]
fn mirrored_sessions_only_change_the_controllers() -> Result<()> {
    use baylee_core::{
        ids::PlayerId,
        preset::{AIProfile, FormatId},
    };
    use baylee_gamehost::SeatKind;
    use baylee_train_ops::evaluation::fair_duel::Opponent;

    let (facts, lists) = fixture();
    let plan = check(&facts, &lists, CAPTURED)?;
    assert!(plan.deal(3, Opponent::Sharp, 0).is_err());
    assert!(plan.deal(0, Opponent::Expert, 2).is_err());
    for (index, format, life) in [
        (0, FormatId::Freeform, 20),
        (1, FormatId::Highlander, 20),
        (2, FormatId::Commander, 40),
    ] {
        let mut hashes = BTreeSet::new();
        for (opponent, profile) in [
            (Opponent::Sharp, AIProfile::SHARP),
            (Opponent::Expert, AIProfile::EXPERT),
        ] {
            for seat in [0, 1] {
                let session = plan.deal(index, opponent, seat)?;
                hashes.insert(session.snapshot_hash());
                assert!(session.record_pending() > 0);
                assert_eq!(session.decision_seq(), 0);
                assert!(session.fair_scouting());
                assert!(session.foresight_enabled());
                assert_eq!(session.direct_house_refusals(), 0);
                assert_eq!(session.state().format, format);
                assert!(session.state().players.iter().all(|p| p.life == life));
                assert_eq!(session.human_seats(), [PlayerId::new(seat)]);
                let Some(SeatKind::Ai(agent)) = session.seat_kind(PlayerId::new(1 - seat)) else {
                    panic!("no house player");
                };
                assert_eq!(agent.profile(), profile);
                assert_eq!(
                    agent.seed(),
                    baylee_ai::policy_seed(&plan.table_id(index).unwrap(), 1 - seat)
                );
            }
        }
        assert_eq!(hashes.len(), 1);
    }
    Ok(())
}
