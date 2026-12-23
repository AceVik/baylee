//! Ruham Djinn: smaller while its color leads or ties, and only then.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("16ad3b64-a87f-47e8-8e7b-b97bf084a3d2")
}

/// "This creature gets -2/-2 as long as white is the most common color among all permanents or is
/// tied for most common."
#[test]
fn smaller_while_its_color_leads_or_ties() {
    let (other, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card()], &[other, other], &[bolt, bolt], &[]);
    let djinn = kit::obj(&e, P0, card());
    assert_eq!(
        pt(&e, djinn),
        (5, 5),
        "two of another color, one of its own"
    );

    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    let first = kit::obj(&e, P1, other);
    kit::cast_at(&mut e, P0, bolt, &[first], &[]);
    assert_eq!(pt(&e, djinn), (3, 3), "tied, one each");
    let second = kit::obj(&e, P1, other);
    kit::cast_at(&mut e, P0, bolt, &[second], &[]);
    assert_eq!(pt(&e, djinn), (3, 3), "alone, it leads");
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
