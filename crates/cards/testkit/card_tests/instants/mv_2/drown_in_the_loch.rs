//! Drown in the Loch, played: what it counters or destroys is measured against its controller's own graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::zones2_kit::table_now;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

const COUNTER: usize = 0;
const DESTROY: usize = 1;

fn card() -> CardIndex {
    card_index("0f264e5b-264e-4e97-9a8d-8ae1d6a286ce")
}

fn mana(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
}

/// "Destroy target creature with mana value less than or equal to the number
/// of cards in its controller's graveyard": the Bears need two cards there,
/// and yours are counted against your own creature.
#[test]
fn a_creature_is_measured_against_its_controllers_graveyard() {
    let bolt = lightning_bolt();
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS, gray_ogre()],
        &[card(), bolt, bolt],
        &[bolt, bolt],
    );
    let [bears, ogre] = [index::GRIZZLY_BEARS, gray_ogre()].map(|c| kit::obj(&e, P1, c));
    kit::into_graveyard(&mut e, P0, bolt);
    kit::into_graveyard(&mut e, P0, bolt);
    kit::into_graveyard(&mut e, P1, bolt);
    mana(&mut e);
    let own = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    assert_eq!(targets_of(&mut e, DESTROY), [own], "one card is too few");

    kit::into_graveyard(&mut e, P1, bolt);
    mana(&mut e);
    let mut offered = targets_of(&mut e, DESTROY);
    offered.sort_unstable();
    let mut both = [own, bears];
    both.sort_unstable();
    assert_eq!(offered, both, "two cards drown the Bears and not the Ogre");
    kit::announce(&mut e, P0, card(), DESTROY, 0, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
}

/// "Counter target spell with …": the spell's own controller is asked, and a
/// graveyard emptied in response saves it.
#[test]
fn a_spell_is_measured_as_the_spell_resolves_too() {
    for emptied in [false, true] {
        let bolt = lightning_bolt();
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[bolt, bolt]);
        let buried = kit::into_graveyard(&mut e, P1, bolt);
        let shot = in_hand(&e, P1, bolt).unwrap();
        kit::pass_once(&mut e);
        kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P1, bolt);
        kit::aim(&mut e, &[], &[P0]);
        kit::pass_once(&mut e);
        mana(&mut e);
        kit::announce(&mut e, P0, card(), COUNTER, 0, &[shot], &[]);
        if emptied {
            exile(&mut e, buried);
        }
        kit::settle(&mut e);
        let hurt = kit::life(&e, P0) < 20;
        assert_eq!(hurt, emptied, "countered only while a card lies there");
    }
}

/// With three players each creature is read against another graveyard.
#[test]
fn every_opponent_has_a_graveyard_of_their_own() {
    let (bolt, bears) = (lightning_bolt(), index::GRIZZLY_BEARS);
    let mut e = table_now(
        SEED,
        &[
            (&[], &[card()]),
            (&[bears], &[bolt, bolt]),
            (&[bears], &[bolt]),
        ],
    );
    let [second, third] = [1, 2].map(PlayerId::new);
    kit::into_graveyard(&mut e, second, bolt);
    kit::into_graveyard(&mut e, second, bolt);
    kit::into_graveyard(&mut e, third, bolt);
    mana(&mut e);
    let drowned = kit::obj(&e, second, bears);
    assert_eq!(targets_of(&mut e, DESTROY), [drowned]);
}

/// Announces the mode and gives its targets, then takes the cast back.
#[track_caller]
fn targets_of(e: &mut Engine<RegistryLookup>, mode: usize) -> Vec<ObjectId> {
    cast_with_floating(e, P0, card());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let way = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Mode(m) if m == mode))
            .expect("the mode can be chosen");
        e.apply(
            P0,
            PlayerAction::ChooseMode(usize::try_from(way.index).unwrap()),
        )
        .unwrap();
    }
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen, got {:?}", e.pending());
    };
    e.apply(P0, PlayerAction::CancelCast).unwrap();
    options
}

/// The card is exiled, as a response would do it.
fn exile(e: &mut Engine<RegistryLookup>, id: ObjectId) {
    use baylee_engine::{event::Cause, zone::ZonePosition};
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    let owner = state.object(id).expect("a card").owner;
    state
        .move_object(
            id,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Setup,
        )
        .expect("the card moves");
}
