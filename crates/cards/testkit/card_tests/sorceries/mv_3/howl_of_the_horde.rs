//! Howl of the Horde: the next instant or sorcery is copied, twice after an
//! attack.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("76d9c310-9d06-43e8-87a9-fb03318a6cb8")
}

/// P0 attacks or not, casts the Howl in the second main phase, then a
/// creature and two Shocks at P1, copies too; the damage of each Shock with
/// its copies.
fn shocks(attacked: bool) -> [i32; 2] {
    let hand = [card(), index::GRIZZLY_BEARS, index::SHOCK, index::SHOCK];
    let mut e = kit::game_now(SEED, &[index::SQUIRE], &[], &hand, &[]);
    if attacked {
        let squire = kit::obj(&e, P0, index::SQUIRE);
        kit::attack(&mut e, &[squire]);
        kit::block(&mut e, &[]);
    }
    kit::through_combat(&mut e);
    let mana = [(ManaColor::Red, 9), (ManaColor::Green, 9)];
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    [(); 2].map(|()| {
        let before = kit::life(&e, P1);
        cast_with_floating(&mut e, P0, index::SHOCK);
        kit::aim(&mut e, &[], &[P1]);
        loop {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseTargets { .. }) || stack_is_empty(e)
            });
            if !matches!(e.pending(), Pending::ChooseTargets { .. }) {
                break;
            }
            kit::aim(&mut e, &[], &[P1]);
        }
        before - kit::life(&e, P1)
    })
}

#[test]
fn an_attack_earns_a_second_copy() {
    assert_eq!(shocks(false), [4, 2], "the next one, and no creature spell");
    assert_eq!(shocks(true), [6, 2]);
}
