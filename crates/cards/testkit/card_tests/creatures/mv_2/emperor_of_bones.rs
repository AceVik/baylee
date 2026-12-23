//! `cards/creatures/mv_2/emperor_of_bones.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::turn::Step;

/// Emperor of Bones has exiled Grizzly Bears from player 0's graveyard,
/// adapted and put them onto the battlefield, at the rules of `revision`.
fn bears_raised(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::EMPEROR_OF_BONES],
        &[],
        &[grizzly_bears()],
        &[index::RAY_OF_COMMAND],
    );
    let bears = lk::into_graveyard(&mut e, lk::P0, grizzly_bears());
    pass_until_targets(&mut e, lk::P0);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    let adapt = (0..4)
        .find(|n| lk::offered(&e, index::EMPEROR_OF_BONES, lk::P0, *n))
        .expect("adapt is offered");
    activate(&mut e, lk::P0, index::EMPEROR_OF_BONES, adapt);
    lk::resolve_with(&mut e, &[bears]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert!(keywords(&e, bears).contains(KeywordSet::HASTE));
    (e, bears)
}

/// "It gains haste. Sacrifice it at the beginning of the next end step."
#[test]
fn emperor_of_bones_sacrifices_what_it_raised() {
    let (mut e, bears) = bears_raised(RULES_REVISION);
    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile, "a finality counter");
}

/// You sacrifice only what you control (CR 701.21a), and the haste has no
/// printed end: Bears that player 1 has at the end step stay, and have haste
/// when they come back. Below rules revision 6 player 1 sacrificed them.
#[test]
fn emperor_of_bones_leaves_what_another_player_controls_and_its_haste_stays() {
    for (revision, zone) in [(RULES_REVISION, Zone::Battlefield), (5, Zone::Exile)] {
        let (mut e, bears) = bears_raised(revision);
        lk::pass_once(&mut e);
        lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, lk::P1, index::RAY_OF_COMMAND);
        lk::aim(&mut e, &[bears], &[]);
        lk::settle(&mut e);
        assert_eq!(e.state().object(bears).unwrap().controller, lk::P1);
        lk::to_step(&mut e, lk::P1, Step::Upkeep);
        assert_eq!(lk::zone_of(&e, bears), zone, "revision {revision}");
        if zone == Zone::Battlefield {
            assert_eq!(e.state().object(bears).unwrap().controller, lk::P0);
            assert!(keywords(&e, bears).contains(KeywordSet::HASTE));
        }
    }
}
