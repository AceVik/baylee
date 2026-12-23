//! March of Swirling Mist: blue cards exiled from hand for {2} each, and up
//! to X creatures phase out.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("debc69ea-372a-4720-838a-16856cd50b07")
}

fn phased_out(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .is_some_and(|o| o.status.contains(baylee_engine::object::Status::PHASED_OUT))
}

/// One blue card and {U}: X is 2. "Up to X target creatures phase out", and
/// each comes back in its controller's own untap step.
#[test]
fn two_creatures_of_two_players_phase_out() {
    let unsummon = index::UNSUMMON;
    let mine = index::GRIZZLY_BEARS;
    let theirs = index::HILL_GIANT;
    let mut e = kit::game_now(
        SEED,
        &[mine],
        &[theirs, gray_ogre()],
        &[card(), unsummon],
        &[],
    );
    let (bears, giant) = (kit::obj(&e, P0, mine), kit::obj(&e, P1, theirs));
    let ogre = kit::obj(&e, P1, gray_ogre());
    let named = in_hand(&e, P0, unsummon).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[named]);
    pay::say(&mut e, 2);
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("targets are chosen, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2), "up to X");
    kit::aim(&mut e, &[bears, giant], &[]);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert!(phased_out(&e, bears) && phased_out(&e, giant));
    assert!(!phased_out(&e, ogre));
    kit::next_main(&mut e, P1);
    assert!(!phased_out(&e, giant), "its controller has untapped");
    assert!(phased_out(&e, bears), "its controller has not");
    kit::next_main(&mut e, P0);
    assert!(!phased_out(&e, bears));
}
