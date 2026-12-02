//! `crates/cards/sets/2005/src/rav/dimir_house_guard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn dimir_house_guard() -> CardIndex {
    card_index("35c027cd-f754-4e41-9242-8a9d0481171c")
}

/// Dimir House Guard ({3}{B} 2/3 Skeleton):
/// "Fear."
/// "Sacrifice a creature: Regenerate this creature."
/// "Transmute {1}{B}{B}."
#[test]
fn dimir_house_guard_has_fear_and_sacrifices_creature_to_regenerate() {
    let mut e = lk::game(
        SEED,
        &[dimir_house_guard(), index::LANTERN_KAMI],
        &[index::GRIZZLY_BEARS, index::SCATHE_ZOMBIES],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let guard = lk::obj(&e, lk::P0, dimir_house_guard());
    let kami = lk::obj(&e, lk::P0, index::LANTERN_KAMI);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Fear: green Bears cannot block, black Scathe Zombies can.
    let offer = lk::attack(&mut e, &[guard]);
    assert!(!lk::may_block(&offer, bears, guard));
    assert!(lk::may_block(&offer, zombies, guard));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Ability 1: sacrifice Lantern Kami to regenerate Dimir House Guard against Lightning Bolt.
    activate(&mut e, lk::P0, dimir_house_guard(), 1);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&kami));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![kami],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[guard], &[]);
    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, guard), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, guard), 0);
}

#[test]
fn dimir_house_guard_transmutes_for_mv_4_card_at_sorcery_speed() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[dimir_house_guard(), index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[],
    );
    let giant = in_hand(&e, lk::P0, index::HILL_GIANT).unwrap();
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [giant, bears] {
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

    // Sorcery speed: not offered during opponent's main phase.
    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    assert!(!lk::offered(&e, dimir_house_guard(), lk::P0, 0));

    // On P0's main phase, Transmute {1}{B}{B} searches only for MV 4 cards.
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, dimir_house_guard(), 0);
    assert!(in_graveyard(&e, lk::P0, dimir_house_guard()).is_some());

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
    assert_eq!(options, vec![giant], "only MV 4 Hill Giant matches");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![giant],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Hand);
}
