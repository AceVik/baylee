//! Necromancy, played: an enchantment that comes with a creature out of any graveyard and leaves with it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("699b192c-f3f2-4ac5-9ca9-e35bcf08ad8a")
}

/// Player 0 casts it now and takes `chosen` out of a graveyard.
fn raise(e: &mut Engine<RegistryLookup>, chosen: ObjectId) -> ObjectId {
    kit::float(e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(e, P0, card());
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    kit::aim(e, &[chosen], &[]);
    kit::settle(e);
    let aura = kit::obj(e, P0, card());
    assert_eq!(kit::zone_of(e, chosen), Zone::Battlefield);
    let raised = e.state().object(chosen).unwrap();
    assert_eq!(raised.controller, P0, "under your control");
    assert_eq!(e.state().object(aura).unwrap().attached_to, Some(chosen));
    aura
}

/// "Put target creature card from a graveyard onto the battlefield under
/// your control": an opponent's too. Cast in a main phase it stays, and when
/// it leaves the creature is sacrificed into its owner's graveyard.
#[test]
fn it_raises_an_opponents_creature_and_takes_it_along() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::DISENCHANT],
        &[index::CRAW_WURM],
    );
    let wurm = kit::into_graveyard(&mut e, P1, index::CRAW_WURM);
    let aura = raise(&mut e, wurm);
    let subtypes = e.state().object(aura).unwrap().characteristics().subtypes;
    assert!(
        subtypes.contains(baylee_core::generated::subtypes::enchantment::AURA),
        "it becomes an Aura"
    );
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Battlefield, "no cleanup debt");
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, index::DISENCHANT, &[aura], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, aura), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
    let theirs = e.state().zones.list(ZoneLocation::Graveyard(P1));
    assert!(theirs.contains(&wurm), "its owner's graveyard");
}

/// "You may cast this spell as though it had flash. If you cast it any time
/// a sorcery couldn't have been cast, the controller of the permanent it
/// becomes sacrifices it at the beginning of the next cleanup step."
#[test]
fn cast_on_the_opponents_turn_both_are_gone_with_it() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::CRAW_WURM], &[]);
    let wurm = kit::into_graveyard(&mut e, P0, index::CRAW_WURM);
    kit::next_main(&mut e, P1);
    kit::pass_once(&mut e);
    let aura = raise(&mut e, wurm);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, aura), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
}

/// With no creature card in any graveyard it stays a plain enchantment.
#[test]
fn without_a_creature_card_it_enchants_nothing() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::settle(&mut e);
    let own = kit::obj(&e, P0, card());
    assert_eq!(e.state().object(own).unwrap().attached_to, None);
}

/// Below rules revision 6 the card is the stub old games recorded.
#[test]
fn an_old_game_plays_it_as_it_was() {
    let mut e = kit::game_at(5, SEED, &[], &[], &[card(), index::CRAW_WURM], &[]);
    let wurm = kit::into_graveyard(&mut e, P0, index::CRAW_WURM);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
}
