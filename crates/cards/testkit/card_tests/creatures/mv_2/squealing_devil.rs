//! Squealing Devil: X mana makes a creature stronger, and only black mana
//! keeps the Devil.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9a5b404c-b55f-47ad-8f5d-322a1ec6650f")
}

/// "When this creature enters, you may pay {X}. If you do, target creature
/// gets +X/+0 until end of turn. When this creature enters, sacrifice it
/// unless {B} was spent to cast it."
#[test]
fn it_pumps_for_x_and_stays_for_black_mana() {
    for (color, zone) in [
        (ManaColor::Black, Zone::Battlefield),
        (ManaColor::Red, Zone::Graveyard),
    ] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
        let target = kit::obj(&e, P0, bears);
        let devil = in_hand(&e, P0, card()).unwrap();
        kit::float(&mut e, P0, &[(color, 1), (ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, card());
        // The abilities of the creature that entered: in whichever order,
        // and one of them asks for its target.
        pass_until(&mut e, |e| kit::zone_of(e, devil) != Zone::Stack);
        kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        for _ in 0..12 {
            match e.pending().clone() {
                Pending::ChooseTargets { .. } => kit::aim(&mut e, &[target], &[]),
                Pending::ChooseNumber { player, .. } => {
                    e.apply(player, PlayerAction::ChooseNumber(3)).unwrap();
                }
                _ if stack_is_empty(&e) => break,
                _ => pass_until(&mut e, |e| {
                    stack_is_empty(e)
                        || matches!(
                            e.pending(),
                            Pending::ChooseTargets { .. } | Pending::ChooseNumber { .. }
                        )
                }),
            }
        }
        assert_eq!(pt(&e, target), (5, 2), "{color:?}");
        assert_eq!(kit::pool_total(&e, P0), 0, "three were paid");
        assert_eq!(kit::zone_of(&e, devil), zone, "{color:?}");
    }
}
