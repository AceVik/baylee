//! `cards/creatures/mv_7/depthshaker_titan.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::turn::Step;

/// Depthshaker Titan has entered at the rules of `revision` and made player
/// 0's Mox Jet and Mox Ruby 3/3 creatures.
fn two_moxen_awake(revision: u16) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::MOX_JET, index::MOX_RUBY],
        &[],
        &[index::DEPTHSHAKER_TITAN],
        &[index::RAY_OF_COMMAND],
    );
    let jet = lk::obj(&e, lk::P0, index::MOX_JET);
    let ruby = lk::obj(&e, lk::P0, index::MOX_RUBY);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 7)]);
    cast_with_floating(&mut e, lk::P0, index::DEPTHSHAKER_TITAN);
    pass_until_targets(&mut e, lk::P0);
    lk::aim(&mut e, &[jet, ruby], &[]);
    lk::settle(&mut e);
    assert_eq!((pt(&e, jet), pt(&e, ruby)), ((3, 3), (3, 3)));
    (e, jet, ruby)
}

/// Lets player 0's end step pass, up to player 1's upkeep.
fn end_turn(e: &mut Engine<RegistryLookup>) {
    lk::to_step(e, lk::P1, Step::Upkeep);
}

/// "Sacrifice **them** at the beginning of the next end step."
#[test]
fn depthshaker_titan_sacrifices_every_artifact_it_woke() {
    let (mut e, jet, ruby) = two_moxen_awake(RULES_REVISION);
    end_turn(&mut e);
    assert_eq!(lk::zone_of(&e, jet), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, ruby), Zone::Graveyard);
}

/// You sacrifice only what you control (CR 701.21a), and nothing the Titan
/// says ends with the turn: a Mox that player 1 has at the end step is not
/// sacrificed, and it is still a 3/3 creature when it comes back.
#[test]
fn depthshaker_titan_leaves_what_another_player_controls_and_it_stays_a_creature() {
    for (revision, zone) in [(RULES_REVISION, Zone::Battlefield), (5, Zone::Graveyard)] {
        let (mut e, jet, _) = two_moxen_awake(revision);
        lk::pass_once(&mut e);
        lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, lk::P1, index::RAY_OF_COMMAND);
        lk::aim(&mut e, &[jet], &[]);
        lk::settle(&mut e);
        assert_eq!(e.state().object(jet).unwrap().controller, lk::P1);
        end_turn(&mut e);
        assert_eq!(lk::zone_of(&e, jet), zone, "revision {revision}");
        if zone == Zone::Battlefield {
            assert_eq!(e.state().object(jet).unwrap().controller, lk::P0);
            assert_eq!(pt(&e, jet), (3, 3));
        }
    }
}

/// Below rules revision 6 only the first of them was sacrificed, and the
/// other one was a creature until the turn ended.
#[test]
fn depthshaker_titan_sacrificed_one_artifact_below_revision_6() {
    let (mut e, jet, ruby) = two_moxen_awake(5);
    end_turn(&mut e);
    assert_eq!(lk::zone_of(&e, jet), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, ruby), Zone::Battlefield);
    let types = e.state().object(ruby).unwrap().characteristics().types;
    assert!(!types.contains(TypeSet::CREATURE));
}
