//! Sandbender Scavengers: fed by the fallen, and traded for one of them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SCAVENGERS: CardIndex = index::SANDBENDER_SCAVENGERS;
const ALTAR: CardIndex = index::ALTAR_OF_DEMENTIA;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// Sacrifices the seat's `card` to the altar, which mills nobody's hand.
#[track_caller]
fn sacrifice(e: &mut Engine<RegistryLookup>, card: CardIndex) -> ObjectId {
    let (altar, victim) = (kit::obj(e, P0, ALTAR), kit::obj(e, P0, card));
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: altar,
            ability_index: 0,
        },
    )
    .unwrap();
    while !matches!(e.pending(), Pending::Priority { .. }) {
        match e.pending() {
            Pending::ChooseTargets { .. } => kit::aim(e, &[], &[P1]),
            _ => kit::choose(e, &[victim]),
        }
    }
    victim
}

/// "Whenever you sacrifice another permanent, put a +1/+1 counter on this
/// creature." "When you do, return target creature card with mana value less
/// than or equal to this creature's power": with the counter it was a 2/2, so
/// the two-drop is within reach and the three-drop is not.
#[test]
fn its_last_power_limits_what_comes_back() {
    for exile in [true, false] {
        let hand = [index::HILL_GIANT, index::TRAINED_ARMODON];
        let mut e = kit::game_now(SEED, &[SCAVENGERS, ALTAR, BEARS], &[], &hand, &[]);
        kit::into_graveyard(&mut e, P0, index::HILL_GIANT);
        kit::into_graveyard(&mut e, P0, index::TRAINED_ARMODON);
        let bears = sacrifice(&mut e, BEARS);
        kit::settle(&mut e);
        let scavengers = kit::obj(&e, P0, SCAVENGERS);
        assert_eq!(pt(&e, scavengers), (2, 2));
        sacrifice(&mut e, SCAVENGERS);
        kit::until_asked(&mut e);
        kit::yes_no(&mut e, exile);
        if exile {
            assert_eq!(pass_until_targets(&mut e, P0), vec![bears]);
            kit::aim(&mut e, &[bears], &[]);
        }
        kit::settle(&mut e);
        let (own, back) = if exile {
            (Zone::Exile, Zone::Battlefield)
        } else {
            (Zone::Graveyard, Zone::Graveyard)
        };
        assert_eq!(
            (kit::zone_of(&e, scavengers), kit::zone_of(&e, bears)),
            (own, back)
        );
    }
}
