//! `cards/instants/mv_2/bitter_triumph.rs`, played.
//!
//! Bitter Triumph ({1}{B}) — Instant:
//! "As an additional cost to cast this spell, discard a card or pay 3 life.
//! Destroy target creature or planeswalker."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "776341cb-d2ec-423f-9250-92dc8bd8d503"
fn bitter_triumph() -> CardIndex {
    card_index("776341cb-d2ec-423f-9250-92dc8bd8d503")
}

/// Answering "yes" (`YesNo(true)`) to `ChooseFirstCostBranch` chooses the first
/// printed cost option ("discard a card"), prompts `ChooseCards` to discard,
/// leaves life at 20, and destroys the target creature.
#[test]
fn bitter_triumph_yes_branch_discards_a_card_and_keeps_life() {
    let mut g = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .hand(0, &[bitter_triumph(), forest()])
        .life(0, 20)
        .battlefield(1, &[grizzly_bears()])
        .life(1, 20)
        .start();
    keep_mulligans(&mut g);
    reach_main_phase(&mut g, P0);

    let target = on_battlefield(&g, P1, grizzly_bears()).expect("target creature");
    let fodder = in_hand(&g, P0, forest()).expect("discard fodder in hand");

    tap_all_mana(&mut g, P0);
    cast_with_floating(&mut g, P0, bitter_triumph());
    lk::aim(&mut g, &[target], &[]);

    assert!(
        matches!(
            g.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::ChooseFirstCostBranch { index: 0 },
                ..
            } if *player == P0
        ),
        "expected ChooseFirstCostBranch when both discard and pay 3 life are payable, got {:?}",
        g.pending()
    );

    g.apply(P0, PlayerAction::YesNo(true))
        .expect("choose first branch (discard a card)");
    assert!(
        matches!(g.pending(), Pending::ChooseCards { player, .. } if *player == P0),
        "expected ChooseCards discard prompt on Yes branch, got {:?}",
        g.pending()
    );
    g.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![fodder],
        },
    )
    .expect("discard Forest");

    pass_until(&mut g, stack_is_empty);

    assert_eq!(lk::life(&g, P0), 20, "life unchanged when discarding");
    assert!(in_graveyard(&g, P0, forest()).is_some(), "Forest discarded");
    assert!(on_battlefield(&g, P1, grizzly_bears()).is_none());
    assert!(in_graveyard(&g, P1, grizzly_bears()).is_some());
}

/// Answering "no" (`YesNo(false)`) to `ChooseFirstCostBranch` chooses the
/// second printed cost option ("pay 3 life") without prompting `ChooseCards`
/// to discard, deducts 3 life, keeps the other card in hand, and destroys the
/// target creature.
#[test]
fn bitter_triumph_no_branch_pays_three_life_without_discarding() {
    let mut g = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .hand(0, &[bitter_triumph(), forest()])
        .life(0, 20)
        .battlefield(1, &[grizzly_bears()])
        .life(1, 20)
        .start();
    keep_mulligans(&mut g);
    reach_main_phase(&mut g, P0);

    let target = on_battlefield(&g, P1, grizzly_bears()).expect("target creature");

    tap_all_mana(&mut g, P0);
    cast_with_floating(&mut g, P0, bitter_triumph());
    lk::aim(&mut g, &[target], &[]);

    assert!(
        matches!(
            g.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::ChooseFirstCostBranch { index: 0 },
                ..
            } if *player == P0
        ),
        "expected ChooseFirstCostBranch prompt, got {:?}",
        g.pending()
    );

    g.apply(P0, PlayerAction::YesNo(false))
        .expect("choose second branch (pay 3 life)");
    assert!(
        !matches!(g.pending(), Pending::ChooseCards { .. }),
        "choosing pay 3 life must NOT prompt to discard a card, got {:?}",
        g.pending()
    );

    pass_until(&mut g, stack_is_empty);

    assert_eq!(lk::life(&g, P0), 17, "paid 3 life");
    assert!(in_hand(&g, P0, forest()).is_some(), "Forest kept in hand");
    assert!(on_battlefield(&g, P1, grizzly_bears()).is_none());
}
