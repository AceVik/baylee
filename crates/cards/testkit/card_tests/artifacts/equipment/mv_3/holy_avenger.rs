//! Holy Avenger: double strike, and after each combat damage an Aura of the
//! hand onto the creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("86df1de7-967a-4420-847f-7a77d0217a15")
}

/// "Equipped creature has double strike. Whenever equipped creature deals
/// combat damage, you may put an Aura card from your hand onto the battlefield
/// attached to it."
#[test]
fn each_of_its_two_blows_brings_an_aura() {
    let (bears, strength, pacifism) = (index::GRIZZLY_BEARS, index::HOLY_STRENGTH, index::PACIFISM);
    let mut e = kit::game_now(
        SEED,
        &[card(), bears, bears],
        &[],
        &[strength, pacifism],
        &[],
    );
    let bearer = kit::obj(&e, P0, bears);
    let (first, second) = (
        in_hand(&e, P0, strength).unwrap(),
        in_hand(&e, P0, pacifism).unwrap(),
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::use_ability(&mut e, P0, card(), 2, &[bearer], &[]);
    kit::attack(&mut e, &[bearer]);
    kit::block(&mut e, &[]);
    let (asked, offered) = kit::card_choice(&mut e);
    assert_eq!(asked, P0);
    assert_eq!(offered.len(), 2, "both Auras of the hand");
    kit::choose(&mut e, &[first]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 18, "the first blow");
    assert_eq!(kit::zone_of(&e, first), Zone::Battlefield);
    assert_eq!(e.state().object(first).unwrap().attached_to, Some(bearer));
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(
        kit::life(&e, P1),
        15,
        "the second one is bigger by the Aura"
    );
    assert_eq!(offered, [second]);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, second), Zone::Hand, "it was a may");
}
