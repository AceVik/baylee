//! Demigod of Revenge: casting one brings back every other one, before it
//! resolves itself.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("602ce676-380d-4c3c-b97a-9234ccdc2904")
}

/// "When you cast this spell, return all cards named Demigod of Revenge from
/// your graveyard to the battlefield."
#[test]
fn casting_one_returns_all_the_others_first() {
    let (demigod, bears) = (card(), index::GRIZZLY_BEARS);
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[demigod, demigod, demigod, bears],
        &[demigod],
    );
    let theirs = kit::into_graveyard(&mut e, P1, demigod);
    let dead = kit::into_graveyard(&mut e, P0, bears);
    let first = kit::into_graveyard(&mut e, P0, demigod);
    let second = kit::into_graveyard(&mut e, P0, demigod);
    let spell = in_hand(&e, P0, demigod).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 3), (ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, demigod);
    pass_until(&mut e, |e| kit::zone_of(e, first) == Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, second), Zone::Battlefield);
    assert_eq!(
        kit::zone_of(&e, spell),
        Zone::Stack,
        "the spell is still to resolve"
    );
    assert_eq!(kit::zone_of(&e, dead), Zone::Graveyard);
    assert_eq!(
        kit::zone_of(&e, theirs),
        Zone::Graveyard,
        "your graveyard only"
    );
    kit::settle(&mut e);
    assert_eq!(all_on_battlefield(&e, P0, demigod).len(), 3);
}

/// Countered in answer to its ability, it lies in the graveyard with the others
/// when that ability resolves, and comes back with them.
#[test]
fn countered_too_early_it_returns_itself_as_well() {
    let demigod = card();
    let mut e = kit::game_now(SEED, &[], &[], &[demigod, demigod], &[index::COUNTERSPELL]);
    let dead = kit::into_graveyard(&mut e, P0, demigod);
    let spell = in_hand(&e, P0, demigod).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, P0, demigod);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P1, index::COUNTERSPELL, &[spell], &[]);
    assert_eq!(kit::zone_of(&e, dead), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
}
