//! Ilharg, the Raze-Boar: a creature from the hand joins its attack for the
//! turn, and its death puts it third from the top.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8d571129-9030-47e0-9624-a49fb63e5a1b")
}

/// "You may put a creature card from your hand onto the battlefield tapped and
/// attacking. Return that creature to your hand at the beginning of the next
/// end step."
#[test]
fn a_creature_from_the_hand_attacks_for_a_turn() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[card()], &[], &[ogre], &[]);
    let (boar, held) = (kit::obj(&e, P0, card()), in_hand(&e, P0, ogre).unwrap());
    let able = kit::attackers_offered(&mut e);
    assert!(able.contains(&boar));
    let attackers = vec![(boar, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!((player, options), (P0, vec![held]));
    kit::choose(&mut e, &[held]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, held), Zone::Battlefield);
    assert!(kit::tapped(&e, held));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 6 - 2);
    pass_until(&mut e, |e| kit::zone_of(e, held) == Zone::Hand);
    assert_eq!(e.state().turn.active, P0, "at the end of the same turn");
    assert_eq!(kit::zone_of(&e, boar), Zone::Battlefield);
}

/// "When Ilharg dies or is put into exile from the battlefield, you may put
/// it into its owner's library third from the top."
#[test]
fn dead_or_exiled_it_goes_third_from_the_top() {
    let (blade, swords) = (index::MURDER, index::SWORDS_TO_PLOWSHARES);
    for (removal, wants) in [(blade, true), (swords, true), (blade, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[removal], &[]);
        let boar = kit::obj(&e, P0, card());
        kit::float(&mut e, P0, &[(ManaColor::Black, 3), (ManaColor::White, 1)]);
        cast_with_floating(&mut e, P0, removal);
        kit::aim(&mut e, &[boar], &[]);
        assert_eq!(kit::until_asked(&mut e), P0);
        let away = kit::zone_of(&e, boar);
        assert_eq!(
            away,
            if removal == swords {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        kit::yes_no(&mut e, wants);
        kit::settle(&mut e);
        if wants {
            assert_eq!(kit::top_of(&e, P0, 3)[2], boar);
        } else {
            assert_eq!(kit::zone_of(&e, boar), away);
        }
    }
}
