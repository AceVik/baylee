//! `cards/creatures/promo_w4/dimir_infiltrator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dimir_infiltrator() -> CardIndex {
    card_index("d215127b-5f1d-4d3c-935b-c228c9c7f874")
}

/// Dimir Infiltrator ({U}{B} 1/3 Spirit):
/// "This creature can't be blocked."
/// "Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for
/// a card with the same mana value as this card, reveal it, put it into your
/// hand, then shuffle. Transmute only as a sorcery.)"
#[test]
fn dimir_infiltrator_cannot_be_blocked() {
    let mut e = lk::game(
        SEED,
        &[dimir_infiltrator()],
        &[grizzly_bears(), air_elemental()],
        &[],
        &[],
    );
    let inf = lk::obj(&e, lk::P0, dimir_infiltrator());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_air = lk::obj(&e, lk::P1, air_elemental());
    assert_eq!(pt(&e, inf), (1, 3));
    assert!(keywords(&e, inf).contains(KeywordSet::UNBLOCKABLE));

    let offer = lk::attack(&mut e, &[inf]);
    assert!(!lk::may_block(&offer, opp_bear, inf));
    assert!(!lk::may_block(&offer, opp_air, inf));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);
}

#[test]
fn dimir_infiltrator_transmutes_at_sorcery_speed_for_mana_value_two() {
    // Library filled with Grizzly Bears (MV 2), matching Dimir Infiltrator (MV 2).
    let mut e = Duel::new(SEED, grizzly_bears())
        .hand(0, &[dimir_infiltrator()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let lib_before = library_size(&e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
        ],
    );
    assert!(lk::offered(&e, dimir_infiltrator(), lk::P0, 0));
    activate(&mut e, lk::P0, dimir_infiltrator(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P0, dimir_infiltrator()).is_some());
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);

    // Transmute is sorcery-speed only: not offered on opponent's turn.
    let mut e2 = Duel::new(SEED, grizzly_bears())
        .hand(0, &[dimir_infiltrator()])
        .start();
    keep_mulligans(&mut e2);
    reach_their_main_phase(&mut e2, lk::P1);
    lk::pass_once(&mut e2);
    lk::float(
        &mut e2,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
        ],
    );
    assert!(!lk::offered(&e2, dimir_infiltrator(), lk::P0, 0));
}
