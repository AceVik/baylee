//! The tests of the `promo_w2` planeswalkers and lands, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

mod ajani_caller_of_the_pride;
mod ajani_goldmane;
mod ajani_mentor_of_heroes;
mod chandra_the_firebrand;
mod daretti_scrap_savant;
mod domri_rade;
mod elspeth_knight_errant;
mod elspeth_sun_s_champion;
mod elspeth_tirel;
mod freyalise_llanowar_s_fury;
mod garruk_caller_of_beasts;
mod garruk_primal_hunter;
mod garruk_wildspeaker;
mod gideon_ally_of_zendikar;
mod gideon_champion_of_justice;
mod jace_beleren;
mod jace_the_living_guildpact;
mod kiora_the_crashing_wave;
mod liliana_the_last_hope;
mod liliana_vess;
mod nissa_revane;
mod ob_nixilis_of_the_black_oath;
mod potential_horizon;
mod risa;
mod romulus;
mod sarkhan_the_dragonspeaker;
mod sarkhan_unbroken;
mod sorin_markov;
mod sorin_solemn_visitor;
mod spatial_anomaly;
mod subspace_anomaly;
mod temporal_anomaly;
mod the_unicomplex;
mod tibalt_the_fiend_blooded;
mod unexplored_territory;
mod vulcan;

#[track_caller]
fn cross_into_the_next_own_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let from = engine.state().turn.number;
    for _ in 0..200 {
        if engine.state().turn.number > from
            && matches!(engine.state().turn.phase, Phase::FirstMain)
            && engine.state().turn.active == seat
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
        {
            return;
        }
        let (player, action) = answer_one(engine).expect("a rest on the way to the next turn");
        engine.apply(player, action).expect("the answer is legal");
    }
    panic!("never reached {seat:?}'s next main phase");
}

fn float_mana(engine: &mut Engine<RegistryLookup>, seat: PlayerId, color: ManaColor, amount: u32) {
    engine
        .dev_state_mut(seat)
        .expect("dev state")
        .players[usize::from(seat.get())]
        .mana_pool
        .add(color, amount);
    engine.refresh_offer();
}

fn add_loyalty(engine: &mut Engine<RegistryLookup>, seat: PlayerId, walker: ObjectId, delta: u16) {
    engine
        .dev_state_mut(seat)
        .expect("dev state")
        .object_mut(walker)
        .expect("walker exists")
        .counters
        .add(CounterKind::Loyalty, delta);
    engine.refresh_offer();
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

fn assert_tapped_new_planet_makes_any_color(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    planet: ObjectId,
) {
    assert!(is_tapped(engine, planet));
    assert!(types(engine, planet).contains(TypeSet::LAND));
    assert!(
        engine
            .state()
            .object(planet)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::land::PLANET)
    );

    cross_into_the_next_own_main(engine, seat);
    assert!(!is_tapped(engine, planet));
    engine
        .apply(
            seat,
            PlayerAction::ActivateAbility {
                source: planet,
                ability_index: 0,
            },
        )
        .unwrap();
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", engine.pending());
    };
    assert!(
        [
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red,
            ManaColor::Green,
        ]
        .iter()
        .all(|c| options.contains(c))
    );
    engine
        .apply(seat, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(
        engine.state().players[usize::from(seat.get())]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );
}
