use super::*;
use baylee_cards::draft::{DraftSet, ProductKind};

fn sets() -> [DraftSet; 3] {
    let catalog = draft_sets(|_| true);
    assert!(catalog.products.contains(&ProductKind::Sealed));
    assert!(catalog.products.contains(&ProductKind::Chaos));
    let mut full = catalog.sets.into_iter().filter(DraftSet::full_size);
    std::array::from_fn(|_| full.next().unwrap())
}

#[test]
fn six_private_boosters_go_straight_to_the_builder() {
    let [set, ..] = sets();
    let source = DraftSource::Sealed { set: set.code };
    for seats in 2..=8 {
        let mut bots = vec![true; seats];
        bots[0] = false;
        let mut pod = Draft::new(&source, bots, 12).unwrap();
        let deal = packs::deal(&source, seats, &mut packs::seeds(12), |_| true).unwrap();
        assert_eq!(pod.phase(), DraftPhase::Building);
        for seat in 0..seats {
            let view = pod.view(seat).unwrap();
            assert!(view.pack.is_empty());
            assert_eq!(view.ready[seat], seat != 0);
            assert_eq!(view.pool.len(), 6 * usize::from(set.size));
            assert_eq!(view.main.len(), MIN_MAIN);
            assert!(
                view.pool
                    .iter()
                    .eq(deal.iter().skip(seat).step_by(seats).flatten())
            );
        }
        assert!(pod.view(seats).is_none());
        let before = pod.view(0).unwrap();
        let spell = *before.pool.iter().find(|id| !BASICS.contains(id)).unwrap();
        assert!(
            pod.act(
                0,
                DraftAction::Submit {
                    main: vec![spell; MAX_MAIN]
                }
            )
            .is_err()
        );
        assert!(
            pod.act(
                0,
                DraftAction::Pick {
                    round: 1,
                    pick: 1,
                    index: 0
                }
            )
            .is_err()
        );
        assert_eq!(pod.view(0).unwrap(), before);
        pod.timeout();
        assert_eq!(pod.decks().unwrap().len(), seats);
    }
}

#[test]
fn three_distinct_sets_with_one_pack_per_chair_per_round() {
    let sets = sets();
    let codes = sets.each_ref().map(|s| s.code.clone());
    let source = DraftSource::Chaos {
        sets: Some(codes.clone()),
    };
    let mut pod = Draft::new(&source, vec![false, true], 77).unwrap();
    for (i, set) in sets.iter().enumerate() {
        let view = pod.view(0).unwrap();
        assert_eq!(usize::from(view.round), i + 1);
        assert_eq!(view.pack.len(), usize::from(set.size));
        for _ in 0..set.size {
            pod.timeout();
        }
    }
    assert_eq!(pod.phase(), DraftPhase::Building);
    pod.act(0, DraftAction::AutoBuild).unwrap();
    assert_eq!(pod.decks().unwrap().len(), 2);
    let random = DraftSource::Chaos { sets: None };
    let draw = || Draft::new(&random, vec![false; 2], 12).unwrap();
    let first = draw();
    assert_eq!(first.view(0), draw().view(0));
    assert_eq!(first.product(&random), draw().product(&random));
    assert_eq!(first.product(&random).name.unwrap().split(" + ").count(), 3);
    let [a, b, c] = codes;
    for bad in ["DRK".to_owned(), "unknown".to_owned(), a.to_lowercase()] {
        let source = DraftSource::Chaos {
            sets: Some([a.clone(), b.clone(), bad]),
        };
        assert!(Draft::new(&source, vec![false; 2], 0).is_err());
    }
    let blocked = packs::sheets::product(&c).unwrap().cards();
    assert!(
        Draft::new_filtered(
            &source,
            vec![false; 2],
            || panic!("dealt"),
            |id| !blocked.contains(&id)
        )
        .is_err()
    );
}

#[test]
fn legacy_chaos_keeps_its_request_and_six_small_packs() {
    let source = DraftSource::Edition {
        set: "CHAOS".into(),
    };
    assert_eq!(
        serde_json::to_string(&source).unwrap(),
        r#"{"Edition":{"set":"CHAOS"}}"#
    );
    let pod = Draft::new(&source, vec![false; 2], 3).unwrap();
    let view = pod.view(0).unwrap();
    assert_eq!((view.rounds, view.pack.len()), (6, 8));
}
