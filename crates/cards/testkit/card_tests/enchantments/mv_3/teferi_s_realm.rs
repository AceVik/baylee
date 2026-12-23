//! Teferi's Realm: each player in turn wishes a kind of thing away.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9851d934-2e07-49c8-b08b-15f96d0f3f0c")
}

/// Whether the permanent is phased out.
fn away(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let status = e.state().object(id).unwrap().status;
    status.contains(Status::PHASED_OUT)
}

/// "At the beginning of each player's upkeep, that player chooses artifact, creature, land, or
/// non-Aura enchantment. All nontoken permanents of that type phase out."
#[test]
fn the_active_player_names_the_kind_that_goes_on_both_sides() {
    let (bears, lotus) = (index::GRIZZLY_BEARS, index::BLACK_LOTUS);
    for kind in 0..4 {
        let board = [card(), lotus, bears, forest()];
        let mut e = kit::game_now(SEED, &board, &[bears], &[], &[]);
        let realm = kit::obj(&e, P0, card());
        let [lotus, bear, land] = [lotus, bears, forest()].map(|c| kit::obj(&e, P0, c));
        let theirs = kit::obj(&e, P1, bears);
        kit::to_step(&mut e, P1, Step::Upkeep);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        let Pending::ChooseCastMode {
            player, options, ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((player, options.len()), (P1, 4));
        let index = usize::try_from(options[kind].index).unwrap();
        e.apply(P1, PlayerAction::ChooseMode(index)).unwrap();
        kit::settle(&mut e);
        let gone = [lotus, bear, land, realm].map(|id| away(&e, id));
        let expected = [0, 1, 2, 3].map(|of| of == kind);
        assert_eq!(gone, expected);
        assert_eq!(away(&e, theirs), kind == 1);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
