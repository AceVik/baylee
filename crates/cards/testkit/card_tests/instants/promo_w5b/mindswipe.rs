//! `Mindswipe` — `{X}{U}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mindswipe() -> CardIndex {
    card_index("4682c39e-c21a-4c8b-bc63-9cbac59dc563")
}

/// Oracle: "Counter target spell unless its controller pays {X}. Mindswipe deals X damage to that spell's controller."
#[test]
fn mindswipe_counters_when_unpaid_and_still_damages_when_paid() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Case 1: P1 cannot / declines to pay {2} -> Bears countered and P1 takes 2 damage.
    let mut unpaid = Duel::new(SEED, mountain())
        .hand(0, &[mindswipe()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), mountain(), mountain(), mountain()])
        .battlefield(1, &[forest(), forest()])
        .start();
    keep_mulligans(&mut unpaid);
    reach_their_main_phase(&mut unpaid, p1);

    cast_from_hand(&mut unpaid, p1, index::GRIZZLY_BEARS);
    let spell = on_stack(&unpaid, p1, index::GRIZZLY_BEARS).unwrap();
    partials_w1b_kit::let_the_engine_step(&mut unpaid);

    tap_all_mana(&mut unpaid, p0);
    cast_with_floating(&mut unpaid, p0, mindswipe());
    unpaid.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    aim_at(&mut unpaid, p0, spell);
    partials_w1b_kit::drive(&mut unpaid, stack_is_empty, |_, pending| match pending {
        Pending::YesNo {
            prompt: YesNoPrompt::PayTax { .. },
            ..
        } => Some(PlayerAction::YesNo(false)),
        _ => None,
    });
    assert!(in_graveyard(&unpaid, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(life_of(&unpaid, p1), 18);

    // Case 2: P1 pays {2} -> Bears resolves onto battlefield, and P1 STILL takes 2 damage.
    let mut paid = Duel::new(SEED, mountain())
        .hand(0, &[mindswipe()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), mountain(), mountain(), mountain()])
        .battlefield(1, &[forest(), forest(), island(), island()])
        .start();
    keep_mulligans(&mut paid);
    reach_their_main_phase(&mut paid, p1);

    let f_ids: Vec<ObjectId> = paid
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            paid.state()
                .object(id)
                .is_some_and(|o| o.controller == p1 && o.card.is_some_and(|c| c.index == forest()))
        })
        .collect();
    for id in f_ids {
        paid.apply(p1, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut paid, p1, index::GRIZZLY_BEARS);
    let spell2 = on_stack(&paid, p1, index::GRIZZLY_BEARS).unwrap();
    partials_w1b_kit::let_the_engine_step(&mut paid);

    tap_all_mana(&mut paid, p0);
    cast_with_floating(&mut paid, p0, mindswipe());
    paid.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    aim_at(&mut paid, p0, spell2);
    partials_w1b_kit::drive(&mut paid, stack_is_empty, |eng, pending| match pending {
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayTax { mana },
            ..
        } => {
            assert_eq!((*player, *mana), (p1, 2));
            Some(PlayerAction::YesNo(true))
        }
        Pending::Priority { player, legal } if *player == p1 && eng.payment_window().is_some() => {
            legal
                .mana_abilities
                .first()
                .map(|&source| PlayerAction::ActivateManaAbility { source })
        }
        _ => None,
    });
    assert!(on_battlefield(&paid, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(life_of(&paid, p1), 18);
}
