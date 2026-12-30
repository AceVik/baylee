//! `cards/sorceries/promo_w4/search_for_tomorrow.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "9cdc9f99-c6fa-40cd-90b0-e47d43a8cc3c"
fn search_for_tomorrow() -> CardIndex {
    card_index("9cdc9f99-c6fa-40cd-90b0-e47d43a8cc3c")
}

/// `Search for Tomorrow` (`{2}{G}`, Suspend 2—`{G}`): searches for a basic land
/// (excluding nonbasics) onto the battlefield untapped, both from hand and via
/// Suspend 2 on turn 5 upkeep.
#[test]
fn search_for_tomorrow_fetches_basic_untapped_from_hand_and_suspend() {
    let p0 = PlayerId::new(0);

    // Case 1: cast from hand for {2}{G}; verify nonbasic Badlands is excluded.
    let mut cast = Duel::new(SEED, forest())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[search_for_tomorrow(), badlands()])
        .start();
    keep_mulligans(&mut cast);
    reach_main_phase(&mut cast, p0);

    let badlands_id = in_hand(&cast, p0, badlands()).unwrap();
    hand_to_library_top(&mut cast, p0, badlands());

    cast_from_hand(&mut cast, p0, search_for_tomorrow());
    pass_until(&mut cast, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = cast.pending().clone() else {
        panic!("expected SearchLibrary prompt, got {:?}", cast.pending());
    };
    assert!(
        !options.contains(&badlands_id),
        "nonbasic Badlands excluded"
    );
    let fetched = options[0];
    cast.apply(
        p0,
        PlayerAction::ChooseObjects {
            objects: vec![fetched],
        },
    )
    .unwrap();
    pass_until(&mut cast, stack_is_empty);

    assert_eq!(
        cast.state().object(fetched).unwrap().zone,
        Zone::Battlefield
    );
    assert!(
        !is_tapped(&cast, fetched),
        "fetched basic land enters untapped"
    );

    // Case 2: suspend for {G} with 2 time counters -> fetches untapped basic on turn 5.
    let mut susp = Duel::new(SEED, forest())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[forest()])
        .hand(0, &[search_for_tomorrow()])
        .start();
    keep_mulligans(&mut susp);
    reach_main_phase(&mut susp, p0);

    let card = in_hand(&susp, p0, search_for_tomorrow()).unwrap();
    tap_all_mana(&mut susp, p0);
    susp.apply(p0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Exile);
    assert_eq!(counters_on(&susp, card, CounterKind::Time), 2);

    accept_free_cast(&mut susp, p0);
    pass_until(&mut susp, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    assert_eq!(
        susp.state().turn.number,
        5,
        "casts on P0's second upkeep after Suspend 2"
    );
    let Pending::ChooseCards { options, .. } = susp.pending().clone() else {
        panic!("expected SearchLibrary prompt, got {:?}", susp.pending());
    };
    let fetched_s = options[0];
    susp.apply(
        p0,
        PlayerAction::ChooseObjects {
            objects: vec![fetched_s],
        },
    )
    .unwrap();
    pass_until(&mut susp, stack_is_empty);

    assert_eq!(
        susp.state().object(fetched_s).unwrap().zone,
        Zone::Battlefield
    );
    assert!(!is_tapped(&susp, fetched_s));
    assert_eq!(susp.state().object(card).unwrap().zone, Zone::Graveyard);
}
