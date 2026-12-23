//! Dawn-Blessed Pennant: a banner for one people.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const PENNANT: CardIndex = index::DAWN_BLESSED_PENNANT;
const ELVES: CardIndex = index::LLANOWAR_ELVES;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// "As this artifact enters, choose Elemental, Elf, ...", "Whenever a
/// permanent you control of the chosen type enters, you gain 1 life",
/// "Return target card of the chosen type from your graveyard to your hand".
#[test]
fn elves_are_counted_and_called_back() {
    use baylee_core::generated::subtypes::creature::ELF;
    let hand = [PENNANT, ELVES, ELVES, BEARS, BEARS];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[ELVES]);
    let dead = kit::into_graveyard(&mut e, P0, ELVES);
    kit::into_graveyard(&mut e, P0, BEARS);
    kit::into_graveyard(&mut e, P1, ELVES);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    e.apply(
        P0,
        PlayerAction::CastSpell {
            card: in_hand(&e, P0, PENNANT).unwrap(),
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    e.apply(P0, PlayerAction::ChooseSubtype(ELF)).unwrap();
    kit::settle(&mut e);
    kit::cast_at(&mut e, P0, BEARS, &[], &[]);
    assert_eq!(kit::life(&e, P0), 20);
    kit::cast_at(&mut e, P0, ELVES, &[], &[]);
    assert_eq!(kit::life(&e, P0), 21);
    let pennant = kit::obj(&e, P0, PENNANT);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: pennant,
            ability_index: 1,
        },
    )
    .unwrap();
    assert_eq!(pass_until_targets(&mut e, P0), vec![dead]);
    kit::aim(&mut e, &[dead], &[]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, dead),
        Zone::Hand,
        "its type is known though it is gone"
    );
    assert_eq!(kit::zone_of(&e, pennant), Zone::Graveyard);
}
