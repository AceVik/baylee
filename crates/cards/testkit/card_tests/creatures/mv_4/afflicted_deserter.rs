//! Afflicted Deserter // Werewolf Ransacker: after a turn without spells it
//! turns over and may destroy an artifact, and hurts its controller if that
//! worked.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("52adc761-1a0a-43d1-a706-41a92bb7880c")
}

/// Lets the turn end without a spell and aims the Ransacker's trigger at
/// `artifact` of player 1; returns that artifact.
#[track_caller]
fn ransack(e: &mut Engine<RegistryLookup>, artifact: CardIndex) -> ObjectId {
    let target = kit::obj(e, P1, artifact);
    let options = pass_until_targets(e, P0);
    assert_eq!(options, [target], "target artifact");
    let deserter = kit::obj(e, P0, card());
    assert_eq!(pt(e, deserter), (5, 4), "it has turned over");
    kit::aim(e, &[target], &[]);
    kit::settle(e);
    target
}

/// "Whenever this creature transforms into Werewolf Ransacker, you may destroy
/// target artifact. If that artifact is put into a graveyard this way, this
/// creature deals 3 damage to that artifact's controller."
#[test]
fn a_destroyed_artifact_costs_its_controller_three() {
    let (thopter, bears) = (index::ORNITHOPTER, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card()], &[thopter, bears], &[], &[]);
    let target = ransack(&mut e, thopter);
    assert_eq!(kit::zone_of(&e, target), Zone::Graveyard);
    assert_eq!((kit::life(&e, P1), kit::life(&e, P0)), (17, 20));
}

/// An artifact that is not put into a graveyard costs nothing.
#[test]
fn an_indestructible_artifact_costs_nothing() {
    let myr = index::DARKSTEEL_MYR;
    let mut e = kit::game_now(SEED, &[card()], &[myr], &[], &[]);
    let target = ransack(&mut e, myr);
    assert_eq!(kit::zone_of(&e, target), Zone::Battlefield);
    assert_eq!(kit::life(&e, P1), 20);
}
