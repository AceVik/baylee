//! Roar of Jukai: every blocked creature, and a splice cost that is an
//! opponent's life.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d611c594-dd2d-4f4b-a958-1f05f22f7f36")
}

/// P0 attacks with two Bears, P1 blocks one of them with an Ogre; P0 has the
/// mana for `mana` and priority after blocks.
fn a_block(land: CardIndex, hand: &[CardIndex]) -> (Engine<RegistryLookup>, [ObjectId; 3]) {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[land, bears, bears], &[gray_ogre()], hand, &[]);
    let two = all_on_battlefield(&e, P0, bears);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::attack(&mut e, &two);
    kit::block(&mut e, &[(ogre, two[0])]);
    pay::priority_to(&mut e, P0);
    (e, [two[0], two[1], ogre])
}

/// "If you control a Forest, each blocked creature gets +2/+2 until end of
/// turn."
#[test]
fn each_blocked_creature_grows_beside_a_forest() {
    for (land, grown) in [(forest(), (4, 4)), (island(), (2, 2))] {
        let (mut e, [blocked, free, ogre]) = a_block(land, &[card()]);
        kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            at_rest(e) || kit::zone_of(e, blocked) != Zone::Battlefield
        });
        assert_eq!(pt(&e, blocked), grown);
        assert_eq!(pt(&e, free), (2, 2), "attacking, but not blocked");
        assert_eq!(pt(&e, ogre), (2, 2), "it blocks; it is not blocked");
    }
}

/// "Splice onto Arcane—An opponent gains 5 life."
#[test]
fn an_opponent_gains_five_life_to_splice_it() {
    let haze = index::ETHEREAL_HAZE;
    let (mut e, [blocked, ..]) = a_block(forest(), &[card(), haze]);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    let roar = in_hand(&e, P0, card()).unwrap();
    let host = in_hand(&e, P0, haze).unwrap();
    cast_with_floating(&mut e, P0, haze);
    let (_, prompt, _, options) = pay::asked(&e);
    assert_eq!((prompt, options), (ChoicePrompt::Splice, vec![roar]));
    kit::choose(&mut e, &[roar]);
    pay::is_cast(&e, P0, host);
    assert_eq!(kit::life(&e, P1), 25);
    assert_eq!(
        kit::zone_of(&e, roar),
        Zone::Hand,
        "a spliced card stays in hand"
    );
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        pt(&e, blocked),
        (4, 4),
        "the words of the Roar are the Haze's now"
    );
}
