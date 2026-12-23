//! Canoptek Wraith — {3} — Artifact Creature — Wraith (2/1)
//! It slips through, and its end brings two more of a land you have.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("61849685-b407-4ed0-aafc-ec3a003200b9")
}

/// How many of `card` P0 has on the battlefield.
fn on_board(e: &Engine<RegistryLookup>, card: CardIndex) -> usize {
    e.state()
        .battlefield_seen()
        .filter(|id| {
            e.state()
                .object(*id)
                .is_some_and(|o| o.controller == P0 && o.card.is_some_and(|c| c.index == card))
        })
        .count()
}

/// Hits with the Wraith over a Giant that cannot block it, and stops at the
/// question for the payment.
fn hit() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[card(), forest(), forest(), index::ISLAND],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let (wraith, giant) = (
        kit::obj(&e, P0, card()),
        kit::obj(&e, P1, index::HILL_GIANT),
    );
    let offer = kit::attack(&mut e, &[wraith]);
    assert!(!kit::may_block(&offer, giant, wraith), "can't be blocked");
    kit::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    assert_eq!(kit::life(&e, P1), 18);
    (e, wraith)
}

/// Pays with the three lands and chooses `land`; every card the search offers is
/// taken.
fn pay_for(e: &mut Engine<RegistryLookup>, land: CardIndex) {
    let chosen = kit::obj(e, P0, land);
    kit::yes_no(e, true);
    tap_all_mana(e, P0);
    e.apply(P0, PlayerAction::PassPriority).unwrap();
    drive(
        e,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::ChooseCards { options, .. } if options.contains(&chosen) => {
                assert_eq!(options.len(), 3, "a land you control");
                Some(PlayerAction::ChooseObjects {
                    objects: vec![chosen],
                })
            }
            Pending::ChooseCards { options, max, .. } => Some(PlayerAction::ChooseObjects {
                objects: options.iter().copied().take(*max as usize).collect(),
            }),
            _ => None,
        },
    );
}

/// "You may pay {3} and sacrifice it. If you do, choose a land you control. Then
/// search your library for up to two basic land cards which have the same name as
/// the chosen land, put them onto the battlefield tapped, then shuffle."
#[test]
fn two_more_forests_come_for_the_wraith() {
    let (mut e, wraith) = hit();
    pay_for(&mut e, forest());
    assert_eq!(kit::zone_of(&e, wraith), Zone::Graveyard);
    assert_eq!(on_board(&e, forest()), 4);
    assert!(
        e.state()
            .battlefield_seen()
            .filter(|id| e.state().object(*id).is_some_and(|o| o.controller == P0))
            .all(|id| kit::tapped(&e, id)),
        "the new ones came in tapped"
    );
}

/// The library holds no second Island, so an Island finds nothing.
#[test]
fn only_the_name_of_the_chosen_land_counts() {
    let (mut e, wraith) = hit();
    pay_for(&mut e, index::ISLAND);
    assert_eq!(kit::zone_of(&e, wraith), Zone::Graveyard);
    assert_eq!(
        (on_board(&e, forest()), on_board(&e, index::ISLAND)),
        (2, 1)
    );
}

/// Unpaid, it lives on.
#[test]
fn the_wraith_stays_when_nothing_is_paid() {
    let (mut e, wraith) = hit();
    kit::yes_no(&mut e, false);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, wraith), Zone::Battlefield);
    assert_eq!(on_board(&e, forest()), 2);
}
