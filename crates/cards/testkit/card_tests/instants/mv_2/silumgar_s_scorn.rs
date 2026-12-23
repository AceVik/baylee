//! Silumgar's Scorn: a tax of one, or no way out for want of a Dragon.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1fb3b5a3-ca4b-4cbf-ab58-71c960f3efd0")
}
use baylee_engine::choice::CastModeKind;

/// Where P0's Dragon is, if there is one.
#[derive(Clone, Copy, PartialEq)]
enum Dragon {
    None,
    Shown,
    Hidden,
    OnTheBattlefield,
}

/// P1 casts Grizzly Bears with one mana to spare and pays it if asked; P0
/// answers with the Scorn. Whether P1 was asked and whether the Bears came.
fn scorned(dragon: Dragon) -> (bool, bool) {
    let bears = index::GRIZZLY_BEARS;
    let shivan = [index::SHIVAN_DRAGON];
    let in_play = dragon == Dragon::OnTheBattlefield;
    let held = matches!(dragon, Dragon::Shown | Dragon::Hidden);
    let mut hand = vec![card()];
    hand.extend(held.then_some(shivan[0]));
    let board: &[_] = if in_play { &shivan } else { &[] };
    let mut e = kit::game_now(SEED, board, &[], &hand, &[bears]);
    reach_their_main_phase(&mut e, P1);
    let spell = in_hand(&e, P1, bears).unwrap();
    kit::float(&mut e, P1, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P1, bears);
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, card());
    loop {
        match e.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let kind = match dragon {
                    Dragon::Shown => CastModeKind::OptionalCost,
                    _ => CastModeKind::Normal,
                };
                let mode = choose_cast_kind(&e, kind);
                e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            Pending::ChooseCards { options, .. } => {
                assert_eq!(options.len(), 1, "the Dragon in hand");
                kit::choose(&mut e, &options);
            }
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[spell], &[]),
            Pending::Priority { .. } => break,
            other => panic!("the cast does not ask {other:?}"),
        }
    }
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
    });
    let asked = matches!(e.pending(), Pending::YesNo { player: P1, .. });
    if asked {
        kit::yes_no(&mut e, true);
        kit::settle(&mut e);
    }
    (asked, on_battlefield(&e, P1, bears).is_some())
}

#[test]
fn a_dragon_leaves_nothing_to_pay() {
    assert_eq!(scorned(Dragon::None), (true, true), "one mana saves it");
    assert_eq!(scorned(Dragon::Hidden), (true, true), "you may reveal");
    assert_eq!(scorned(Dragon::Shown), (false, false));
    assert_eq!(scorned(Dragon::OnTheBattlefield), (false, false));
}
