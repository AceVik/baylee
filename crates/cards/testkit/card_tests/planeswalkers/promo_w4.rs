//! The tests of the Wave 4 planeswalkers under `planeswalkers/promo_w4/`, one module per card.

#[allow(clippy::wildcard_imports)]
use super::*;

mod ajani_resolute;
mod archangel_elspeth;
mod ashiok_sculptor_of_fears;
mod basri_devoted_paladin;
mod chandra_spark_hunter;
mod commodore_guff;
mod domri_city_smasher;
mod dovin_grand_arbiter;
mod elspeth_sun_s_nemesis;
mod garruk_savage_herald;
mod gideon_the_oathsworn;
mod jace_arcane_strategist;
mod jiang_yanggu_wildcrafter;
mod kaito_cunning_infiltrator;
mod kiora_behemoth_beckoner;
mod liliana_death_mage;
mod nahiri_heir_of_the_ancients;
mod narset_parter_of_veils;
mod niko_aris;
mod nissa_who_shakes_the_world;
mod ob_nixilis_the_hate_twisted;
mod quintorius_history_chaser;
mod ral_crackling_wit;
mod ral_storm_conduit;
mod samut_tyrant_smasher;
mod sifa_grent;
mod teyo_the_shieldmage;
mod the_wanderer;
mod tibalt_rakish_instigator;
mod wrenn_and_seven;

pub(super) fn pw_start(duel: Duel) -> (Engine<RegistryLookup>, PlayerId, PlayerId) {
    let mut e = duel.start();
    keep_mulligans(&mut e);
    let p0 = PlayerId::new(0);
    reach_main_phase(&mut e, p0);
    (e, p0, PlayerId::new(1))
}

#[track_caller]
pub(super) fn set_loyalty(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    pw: ObjectId,
    amount: u16,
) {
    e.dev_state_mut(seat)
        .expect("dev state")
        .object_mut(pw)
        .expect("planeswalker")
        .counters
        .set(CounterKind::Loyalty, amount);
    e.refresh_offer();
}

pub(super) fn float_all_mana(e: &mut Engine<RegistryLookup>, seat: PlayerId, amount: u32) {
    let pool =
        &mut e.dev_state_mut(seat).expect("dev state").players[usize::from(seat.get())].mana_pool;
    for color in ManaColor::ALL {
        pool.add(color, amount);
    }
    e.refresh_offer();
}

#[track_caller]
pub(super) fn choose_targets(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    objects: Vec<ObjectId>,
    players: Vec<PlayerId>,
) {
    assert!(
        matches!(e.pending(), Pending::ChooseTargets { .. }),
        "expected ChooseTargets, got {:?}",
        e.pending()
    );
    e.apply(seat, PlayerAction::ChooseTargets { objects, players })
        .unwrap();
}

#[track_caller]
pub(super) fn choose_objects(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    objects: Vec<ObjectId>,
) {
    assert!(
        matches!(e.pending(), Pending::ChooseCards { .. }),
        "expected ChooseCards, got {:?}",
        e.pending()
    );
    e.apply(seat, PlayerAction::ChooseObjects { objects })
        .unwrap();
}

pub(super) fn cross_turn(e: &mut Engine<RegistryLookup>, p0: PlayerId, p1: PlayerId) {
    reach_their_main_phase(e, p1);
    reach_their_main_phase(e, p0);
}
