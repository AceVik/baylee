//! `cards/creatures/scg/bladewing_s_thrall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn bladewing_s_thrall() -> CardIndex {
    card_index("f068a0f3-48bc-4d5d-be79-c23c0be11c27")
}

/// Bladewing's Thrall ({2}{B}{B} 3/3 Zombie):
/// "This creature has flying as long as you control a Dragon."
/// "When a Dragon enters, you may return this card from your graveyard to the battlefield."
#[test]
fn bladewing_s_thrall_returns_on_dragon_etb_and_flies_only_with_your_dragon() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            bladewing_s_thrall(),
            shivan_dragon(),
            swords_to_plowshares(),
        ],
        &[],
    );
    hand_to_graveyard(&mut e, lk::P0, bladewing_s_thrall());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, shivan_dragon());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let thrall = lk::obj(&e, lk::P0, bladewing_s_thrall());
    let dragon = lk::obj(&e, lk::P0, shivan_dragon());
    assert_eq!(pt(&e, thrall), (3, 3));
    assert!(keywords(&e, thrall).contains(KeywordSet::FLYING));

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, swords_to_plowshares(), &[dragon], &[]);
    assert!(!keywords(&e, thrall).contains(KeywordSet::FLYING));
}

#[test]
fn bladewing_s_thrall_triggers_on_opponent_dragon_and_respects_decline() {
    let mut e = lk::game(SEED, &[], &[], &[bladewing_s_thrall()], &[shivan_dragon()]);
    hand_to_graveyard(&mut e, lk::P0, bladewing_s_thrall());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P1, shivan_dragon());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, bladewing_s_thrall()).is_some());
    assert!(on_battlefield(&e, lk::P0, bladewing_s_thrall()).is_none());
}
