//! Reality Scramble: something of the same kind.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const SCRAMBLE: CardIndex = index::REALITY_SCRAMBLE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const RING: CardIndex = index::SOL_RING;

/// "Put target permanent you own on the bottom of your library. Reveal cards
/// from the top of your library until you reveal a card that shares a card type
/// with that permanent. Put that card onto the battlefield and the rest on the
/// bottom of your library in a random order."
#[test]
fn a_card_of_the_same_type_comes() {
    let mut e = kit::game_now(SEED, &[BEARS], &[], &[SCRAMBLE], &[]);
    let bears = kit::obj(&e, P0, BEARS);
    let angel = kit::put_on_top(&mut e, P0, index::SERRA_ANGEL);
    let ring = kit::put_on_top(&mut e, P0, RING);
    let size = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Library(P0)).len();
    let before = size(&e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, SCRAMBLE);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Library);
    assert_eq!(kit::zone_of(&e, angel), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, ring), Zone::Library);
    assert_eq!(size(&e), before);
    let bottom = e.state().zones.list(ZoneLocation::Library(P0))[0];
    assert_eq!(bottom, ring, "the rest go below what was put there first");
}

/// A token has no card in the library, and what it was still counts
/// (CR 608.2h).
#[test]
fn a_token_is_remembered() {
    let mut e = kit::game_now(SEED, &[], &[], &[index::RAISE_THE_ALARM, SCRAMBLE], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
    kit::settle(&mut e);
    let token = tokens_of(&e, P0)[0];
    let angel = kit::put_on_top(&mut e, P0, index::SERRA_ANGEL);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, SCRAMBLE);
    kit::aim(&mut e, &[token], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, angel), Zone::Battlefield);
    assert_eq!(tokens_of(&e, P0).len(), 1);
}

/// A land that was a creature is compared as it was on the battlefield
/// (CR 608.2h).
#[test]
fn an_animated_land_finds_a_creature() {
    let vault = index::MUTAVAULT;
    let mut e = kit::game_now(SEED, &[vault], &[], &[SCRAMBLE], &[]);
    let land = kit::obj(&e, P0, vault);
    let angel = kit::put_on_top(&mut e, P0, index::SERRA_ANGEL);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    kit::use_ability(&mut e, P0, vault, 1, &[], &[]);
    cast_with_floating(&mut e, P0, SCRAMBLE);
    kit::aim(&mut e, &[land], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, land), Zone::Library);
    assert_eq!(kit::zone_of(&e, angel), Zone::Battlefield);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, SCRAMBLE));
}
