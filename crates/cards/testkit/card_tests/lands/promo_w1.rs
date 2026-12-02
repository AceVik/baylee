//! The tests of the `promo_w1` lands and planeswalkers, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

mod andoria;
mod artificial_anomaly;
mod bajor;
mod cardassia_prime;
mod dedicated_commons;
mod earth_sector_001;
mod fatehold_annex;
mod federation_outpost;
mod ferenginar;
mod formidable_commons;
mod gaseous_anomaly;
mod gobland;
mod hexhaven_dueling_arena;
mod innovative_commons;
mod konstrari_annex;
mod meteor_crater;
mod meticulous_commons;
mod multiversal_passage;
mod ni_var_science_academy;
mod orion;
mod qo_no_s;
mod quark_s_bar;
mod room_of_refuge;
mod shore_leave_planet;
mod stingerquill_annex;
mod theorix_annex;
mod transformative_commons;
mod turbulent_crater;
mod turbulent_shore;
mod turbulent_wetlands;
mod ugin_s_labyrinth;
mod under_construction_skyscraper;
mod value_town;
mod vigorbloom_annex;
mod wrenn_and_one;

fn float_mana(engine: &mut Engine<RegistryLookup>, seat: PlayerId, color: ManaColor, amount: u32) {
    engine.dev_state_mut(seat).expect("dev state").players[usize::from(seat.get())]
        .mana_pool
        .add(color, amount);
    engine.refresh_offer();
}

fn check_planeswalker_dual(
    land_card: CardIndex,
    first: ManaColor,
    second: ManaColor,
    seed_base: u64,
) {
    let p0 = PlayerId::new(0);

    // Without any planeswalker on your side, it enters tapped.
    let mut bare = Duel::new(seed_base, forest())
        .battlefield(0, &[forest()])
        .hand(0, &[land_card])
        .start();
    keep_mulligans(&mut bare);
    reach_main_phase(&mut bare, p0);
    let tapped_bare = play_land(&mut bare, p0, land_card);
    assert!(entered_tapped(&bare, tapped_bare));

    // Only an opponent's planeswalker does not untap it.
    let mut opp_pw = Duel::new(seed_base + 1, forest())
        .battlefield(0, &[forest()])
        .battlefield(1, &[jace_the_mind_sculptor()])
        .hand(0, &[land_card])
        .start();
    keep_mulligans(&mut opp_pw);
    reach_main_phase(&mut opp_pw, p0);
    let tapped_opp = play_land(&mut opp_pw, p0, land_card);
    assert!(entered_tapped(&opp_pw, tapped_opp));

    // With a planeswalker you control, it enters untapped and taps for either color.
    let mut engine = Duel::new(seed_base + 2, forest())
        .battlefield(0, &[jace_the_mind_sculptor()])
        .hand(0, &[land_card])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, land_card);
    assert!(!entered_tapped(&engine, land));

    for color in [first, second] {
        if is_tapped(&engine, land) {
            cross_into_the_next_own_main(&mut engine, p0);
            assert!(!is_tapped(&engine, land));
        }
        activate(&mut engine, p0, land_card, 0);
        let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
            panic!("expected ChooseColor, got {:?}", engine.pending());
        };
        assert!(options.contains(&first) && options.contains(&second));
        assert_eq!(options.len(), 2);
        engine.apply(p0, PlayerAction::ChooseColor(color)).unwrap();
        assert_eq!(engine.state().players[0].mana_pool.available(color), 1);
        assert!(is_tapped(&engine, land));
    }
}

fn check_gain_planet(land_card: CardIndex, first: ManaColor, second: ManaColor, seed_base: u64) {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(seed_base, forest()).hand(0, &[land_card]).start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let life_before = engine.state().players[0].life;
    let land = play_land(&mut engine, p0, land_card);
    assert!(entered_tapped(&engine, land));
    assert!(
        engine
            .state()
            .object(land)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::land::PLANET)
    );

    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, life_before + 1);

    for color in [first, second] {
        cross_into_the_next_own_main(&mut engine, p0);
        assert!(!is_tapped(&engine, land));
        activate(&mut engine, p0, land_card, 1);
        let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
            panic!("expected ChooseColor, got {:?}", engine.pending());
        };
        assert!(options.contains(&first) && options.contains(&second));
        assert_eq!(options.len(), 2);
        engine.apply(p0, PlayerAction::ChooseColor(color)).unwrap();
        assert_eq!(engine.state().players[0].mana_pool.available(color), 1);
        assert!(is_tapped(&engine, land));
    }
}

fn check_turbulent_dual(
    land_card: CardIndex,
    sub1: baylee_core::ids::SubtypeId,
    sub2: baylee_core::ids::SubtypeId,
    first: ManaColor,
    second: ManaColor,
    seed_base: u64,
) {
    let p0 = PlayerId::new(0);

    // 7 opponent lands + 2 own lands = 9 total on table, but < 8 opponent lands -> tapped.
    let mut seven = Duel::table(seed_base, forest(), 3)
        .battlefield(0, &[forest(), forest()])
        .battlefield(1, &[forest(), forest(), forest(), forest()])
        .battlefield(2, &[forest(), forest(), forest()])
        .hand(0, &[land_card])
        .start();
    keep_mulligans(&mut seven);
    reach_main_phase(&mut seven, p0);

    let tapped = play_land(&mut seven, p0, land_card);
    assert!(entered_tapped(&seven, tapped));
    let subs = &seven
        .state()
        .object(tapped)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(subs.contains(sub1) && subs.contains(sub2));

    // 4 + 4 = 8 lands controlled by opponents -> enters untapped and produces either color.
    let mut eight = Duel::table(seed_base + 1, forest(), 3)
        .battlefield(1, &[forest(), forest(), forest(), forest()])
        .battlefield(2, &[forest(), forest(), forest(), forest()])
        .hand(0, &[land_card])
        .start();
    keep_mulligans(&mut eight);
    reach_main_phase(&mut eight, p0);

    let land = play_land(&mut eight, p0, land_card);
    assert!(!entered_tapped(&eight, land));

    for color in [first, second] {
        if is_tapped(&eight, land) {
            cross_into_the_next_own_main(&mut eight, p0);
            assert!(!is_tapped(&eight, land));
        }
        assert!(!priority_offer(&eight).mana_abilities.contains(&land));
        activate(&mut eight, p0, land_card, 0);
        let Pending::ChooseColor { options, .. } = eight.pending().clone() else {
            panic!("expected ChooseColor, got {:?}", eight.pending());
        };
        assert!(options.contains(&first) && options.contains(&second));
        assert_eq!(options.len(), 2);
        eight.apply(p0, PlayerAction::ChooseColor(color)).unwrap();
        assert_eq!(eight.state().players[0].mana_pool.available(color), 1);
        assert!(is_tapped(&eight, land));
    }
}
