//! Ghost-Lit Stalker — {B} — Creature — Spirit (1/1)
//! "{4}{B}, {T}: Target player discards two cards. Activate only as a sorcery.
//!  Channel — {5}{B}{B}, Discard this card: Target player discards four cards.
//!  Activate only as a sorcery."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghost_lit_stalker() -> CardIndex {
    card_index("90a4c5ed-d268-4216-9b55-0a38406efd74")
}

#[test]
fn ghost_lit_stalker_discards_2_or_channels_4_at_sorcery_speed_only() {
    let mut e = lk::game(
        21,
        &[ghost_lit_stalker()],
        &[],
        &[ghost_lit_stalker(), lightning_bolt()],
        &[
            plains(),
            island(),
            swamp(),
            mountain(),
            forest(),
            grizzly_bears(),
        ],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 4)],
    );
    assert!(!lk::offered(&e, ghost_lit_stalker(), lk::P0, 0));
    assert!(!lk::offered(&e, ghost_lit_stalker(), lk::P0, 1));
    lk::settle(&mut e);

    activate(&mut e, lk::P0, ghost_lit_stalker(), 0);
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected 2-card discard choice, got {:?}", e.pending());
    };
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: options.into_iter().take(2).collect(),
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P1)).len(), 4);

    let in_h = in_hand(&e, lk::P0, ghost_lit_stalker()).unwrap();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 5)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: in_h,
            ability_index: 1,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected 4-card discard choice, got {:?}", e.pending());
    };
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: options.into_iter().take(4).collect(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, ghost_lit_stalker()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P1)).len(), 0);

    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    assert!(!lk::offered(&e, ghost_lit_stalker(), lk::P0, 0));
}
