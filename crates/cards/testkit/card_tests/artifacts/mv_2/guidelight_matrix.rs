//! Guidelight Matrix: a card, and later a saddled Mount or a moving Vehicle.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::types::TypeSet;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("98005890-d566-4a27-906f-625513171e85")
}

/// "When this artifact enters, draw a card. {2}, {T}: Target Mount you control
/// becomes saddled until end of turn. Activate only as a sorcery. {2}, {T}:
/// Target Vehicle you control becomes an artifact creature until end of turn."
#[test]
fn it_draws_saddles_and_crews() {
    let (ghoda, skiff) = (index::GILDED_GHODA, index::SKY_SKIFF);
    let mut e = kit::game_now(SEED, &[ghoda, skiff], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
    let mount = kit::obj(&e, P0, ghoda);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    activate(&mut e, P0, card(), 1);
    assert_eq!(pass_until_targets(&mut e, P0), [mount]);
    kit::aim(&mut e, &[mount], &[]);
    kit::settle(&mut e);
    kit::attack(&mut e, &[mount]);
    kit::block(&mut e, &[]);
    assert_eq!(
        tokens_of(&e, P0).len(),
        1,
        "a Treasure: it attacked while saddled"
    );

    kit::next_main(&mut e, P0);
    let vehicle = kit::obj(&e, P0, skiff);
    pass_until(&mut e, |e| e.state().turn.step == Step::CombatBegin);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!kit::offered(&e, card(), P0, 1), "saddling is a sorcery");
    kit::use_ability(&mut e, P0, card(), 2, &[vehicle], &[]);
    kit::attack(&mut e, &[vehicle]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(
        !e.state()
            .object(vehicle)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
}
