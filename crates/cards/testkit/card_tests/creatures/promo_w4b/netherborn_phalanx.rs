//! `crates/cards/sets/2005/src/rav/netherborn_phalanx.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn netherborn_phalanx() -> CardIndex {
    card_index("1a6ed882-ea6c-4dc2-8614-541e4a56b43c")
}

/// Netherborn Phalanx ({5}{B} 2/4 Horror):
/// "When this creature enters, each opponent loses 1 life for each creature
/// they control."
/// "Transmute {1}{B}{B}."
#[test]
fn netherborn_phalanx_drains_each_opponent_by_their_own_creature_count() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, swamp(), 3)
        .battlefield(0, &[index::LANTERN_KAMI])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::SCATHE_ZOMBIES])
        .battlefield(
            2,
            &[
                index::GRIZZLY_BEARS,
                index::SCATHE_ZOMBIES,
                index::HILL_GIANT,
            ],
        )
        .hand(0, &[netherborn_phalanx()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    lk::float(
        &mut e,
        p0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 5)],
    );
    lk::cast_at(&mut e, p0, netherborn_phalanx(), &[], &[]);

    assert_eq!(lk::life(&e, p0), 20, "controller loses no life");
    assert_eq!(lk::life(&e, p1), 18, "P1 controls 2 creatures -> loses 2");
    assert_eq!(lk::life(&e, p2), 17, "P2 controls 3 creatures -> loses 3");
}

#[test]
fn netherborn_phalanx_transmutes_for_mv_6_card() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            netherborn_phalanx(),
            index::SHIVAN_DRAGON,
            index::HILL_GIANT,
        ],
        &[],
    );
    let dragon = in_hand(&e, lk::P0, index::SHIVAN_DRAGON).unwrap();
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [dragon, giant] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, netherborn_phalanx(), 0);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![dragon], "only MV 6 Shivan Dragon matches");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![dragon],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, dragon), Zone::Hand);
}
