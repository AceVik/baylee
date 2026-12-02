//! `cards/creatures/promo_w6f/intimidator_initiate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn intimidator_initiate() -> CardIndex {
    card_index("227f95ba-65b1-4399-8b12-39f8b1327d62")
}

/// Intimidator Initiate ({R} 1/1 Goblin Shaman):
/// "Whenever a player casts a red spell, you may pay {1}. If you do, target
/// creature can't block this turn."
#[test]
fn intimidator_initiate_triggers_on_any_players_red_spell_and_ignores_other_colors() {
    let mut e = lk::game(
        SEED,
        &[intimidator_initiate()],
        &[grizzly_bears()],
        &[giant_growth(), lightning_bolt()],
        &[lightning_bolt()],
    );
    let init = lk::obj(&e, lk::P0, intimidator_initiate());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, init), (1, 1));

    // Casting a green spell does NOT trigger Intimidator Initiate.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[init], &[]);
    assert!(!keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));

    // Casting a red spell triggers it: target opponent's Bear and pay {1}.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));
    let offer = lk::attack(&mut e, &[init]);
    assert!(!lk::may_block(&offer, opp_bear, init));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Opponent casting a red spell also triggers it; declining {1} leaves the creature able to block.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P0]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 1);
    assert!(!keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));
}
