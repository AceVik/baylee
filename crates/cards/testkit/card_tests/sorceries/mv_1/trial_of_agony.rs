//! Trial of Agony — {R} — Sorcery
//! Its owner names the one that burns, and the other stands aside.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4ef07e5a-3dc3-41dd-a3a9-e8812b4d40d3")
}

/// "Choose two target creatures controlled by the same opponent. That player
/// chooses one of those creatures. Trial of Agony deals 5 damage to that
/// creature, and the other can't block this turn." The third creature is free to
/// block.
#[test]
fn the_other_player_picks_and_the_spared_one_stays_out_of_the_way() {
    let (giant, wurm, elf, bears) = (
        index::HILL_GIANT,
        index::CRAW_WURM,
        index::LLANOWAR_ELVES,
        index::GRIZZLY_BEARS,
    );
    let mut e = kit::game_now(SEED, &[bears], &[giant, wurm, elf], &[card()], &[]);
    let [giant, wurm, elf] = [giant, wurm, elf].map(|c| kit::obj(&e, P1, c));
    let bears = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    if let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    {
        assert_eq!(
            (min, max, options.len()),
            (2, 2, 3),
            "an opponent's creatures"
        );
        assert!(!options.contains(&bears));
    }
    kit::aim(&mut e, &[giant, wurm], &[]);
    let mut asked = 0;
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } => {
            assert_eq!((*player, *min, *max, options.len()), (P1, 1, 1, 2));
            asked += 1;
            Some(PlayerAction::ChooseObjects {
                objects: vec![wurm],
            })
        }
        _ => None,
    });
    assert_eq!(asked, 1);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, giant), 0);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(!kit::may_block(&offer, giant, bears));
    assert!(kit::may_block(&offer, elf, bears));
}
