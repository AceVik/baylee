use super::*;
use baylee_core::generated::index::{BLOOD_MOON, GRIZZLY_BEARS, LIGHTNING_BOLT};
use std::collections::BTreeSet;

fn deal(
    source: &DraftSource,
    seats: usize,
    seed: u64,
    allowed: impl Fn(CardIndex) -> bool,
) -> Result<Vec<Pack>, String> {
    super::deal(source, seats, &mut seeds(seed), allowed)
}

fn edition(code: &str) -> DraftSource {
    DraftSource::Edition {
        set: code.to_owned(),
    }
}

fn cube_rows(rows: &[&str]) -> DraftSource {
    DraftSource::Cube {
        cards: rows.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn same_seed_same_packs_and_no_card_twice_in_a_baylee_pack() {
    for (source, size) in [
        (DraftSource::Baylee { set: None }, 15),
        (
            DraftSource::Baylee {
                set: Some("m11".into()),
            },
            15,
        ),
        (edition("DrK"), 8),
        (edition("FEM"), 8),
        (edition("CHAOS"), 8),
    ] {
        let pods = |seed| deal(&source, 8, seed, |_| true).unwrap();
        let packs = pods(7);
        assert_eq!(packs, pods(7));
        assert_ne!(packs, pods(8));
        assert_eq!(packs.len(), crate::rounds(&source) * 8);
        for pack in packs {
            assert_eq!(pack.len(), size);
            if matches!(source, DraftSource::Baylee { .. }) {
                assert_eq!(pack.iter().collect::<BTreeSet<_>>().len(), size);
            }
            assert!(pack.iter().copied().all(playable));
        }
    }
}

#[test]
fn every_round_has_a_seed_of_its_own_so_no_pack_tells_of_a_later_one() {
    let rows: Vec<_> = baylee_cards::all()
        .filter(|def| playable(def.index))
        .take(120)
        .map(|def| def.name().to_owned())
        .collect();
    for source in [
        DraftSource::Baylee { set: None },
        DraftSource::Booster { set: "LEG".into() },
        edition("FEM"),
        edition("CHAOS"),
        DraftSource::Cube { cards: rows },
    ] {
        let rounds = crate::rounds(&source);
        // The order of the two editions is drawn before the first round.
        let before = usize::from(matches!(source, DraftSource::Edition { .. }));
        let dealt = |changed: usize, by: u64| {
            let mut asked = 0;
            let mut seeds = || {
                asked += 1;
                asked as u64 + if asked > before + changed { by } else { 0 }
            };
            let packs = super::deal(&source, 2, &mut seeds, |_| true).unwrap();
            assert_eq!(asked, before + rounds, "{source:?}");
            packs
        };
        let packs = dealt(0, 0);
        for known in 1..rounds {
            let other = dealt(known, 1_000);
            let same = packs
                .chunks(2)
                .zip(other.chunks(2))
                .take_while(|(a, b)| a == b)
                .count();
            assert_eq!(same, known, "{source:?}");
        }
    }
}

#[test]
fn baylee_packs_balance_colors_without_dealing_basics() {
    for pack in deal(&DraftSource::Baylee { set: None }, 2, 0, |_| true).unwrap() {
        assert!(
            !pack
                .iter()
                .copied()
                .any(baylee_cards::formats::is_basic_land)
        );
        for color in Color::ALL {
            assert!(
                pack.iter()
                    .any(|&id| baylee_cards::formats::identity(id) == Some(ColorSet::of(color)))
            );
        }
    }
}

#[test]
fn baylee_sets_use_printed_membership_including_reprints_and_filter_blocks() {
    let m11 = sheets::pool(Some("M11"), &playable).unwrap();
    assert!(m11.common.contains(&LIGHTNING_BOLT));
    let source = DraftSource::Baylee {
        set: Some("M11".into()),
    };
    for pack in deal(&source, 8, 0, |id| id != LIGHTNING_BOLT).unwrap() {
        assert!(!pack.contains(&LIGHTNING_BOLT));
        assert_eq!(pack.iter().filter(|id| m11.common.contains(id)).count(), 11);
        assert_eq!(
            pack.iter().filter(|id| m11.uncommon.contains(id)).count(),
            3
        );
        assert_eq!(
            pack.iter()
                .filter(|id| m11.rare.contains(id) || m11.mythic.contains(id))
                .count(),
            1
        );
    }
    assert!(deal(&source, 2, 7, |id| !m11.common.contains(&id)).is_err());
    assert!(
        deal(
            &DraftSource::Baylee {
                set: Some("???".into())
            },
            2,
            0,
            |_| true
        )
        .is_err()
    );
}

#[test]
fn unavailable_editions_never_substitute_cards() {
    for code in ["DRK", "CHAOS"] {
        assert!(deal(&edition(code), 2, 0, |id| id != BLOOD_MOON).is_err());
    }
    assert!(deal(&edition("LEA"), 2, 0, |_| true).is_err());
    assert!(deal(&edition("FEM"), 2, 0, |id| id != BLOOD_MOON).is_ok());
}

#[test]
fn cube_uses_each_physical_copy_once() {
    let source = cube_rows(&[
        "Lightning Bolt",
        "29 Lightning Bolt (M11) 149",
        "60 Grizzly Bears",
    ]);
    let pod = deal(&source, 2, 0, |_| true).unwrap();
    assert_eq!(pod.len(), 6);
    assert!(pod.iter().all(|pack| pack.len() == 15));
    let count = |id| pod.iter().flatten().filter(|&&c| c == id).count();
    assert_eq!(count(LIGHTNING_BOLT), 30);
    assert_eq!(count(GRIZZLY_BEARS), 60);
    assert_eq!(pod, deal(&source, 2, 0, |_| true).unwrap());
    assert_ne!(pod, deal(&source, 2, 1, |_| true).unwrap());
    assert!(deal(&source, 2, 0, |id| id != LIGHTNING_BOLT).is_err());
}

#[test]
fn cube_checks_even_undealt_cards_before_shuffling_and_expanding_counts() {
    for rows in [
        &["89 Grizzly Bears"][..],
        &["1000000 Grizzly Bears"],
        &["100 Grizzly Bears", "1 Not A Real Card"],
        &["100 Grizzly Bears", "1 Cryptic Spires"],
        &["100 Grizzly Bears", "0 Lightning Bolt"],
        &["100 Grizzly Bears", "Lightning Bolt", "900 Lightning Bolt"],
    ] {
        assert!(deal(&cube_rows(rows), 2, 4, |_| true).is_err());
    }
}
