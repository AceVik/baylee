//! The tests of the cards under `cards/artifacts/mv_5/`, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Sets the counters of `kind` on `id` (harness door) and refreshes the offer.
fn set_counters(engine: &mut Engine<RegistryLookup>, id: ObjectId, kind: CounterKind, n: u16) {
    let state = engine.dev_state_mut(PlayerId::new(0)).expect("harness");
    state.object_mut(id).expect("object").counters.set(kind, n);
    state.invalidate_projections();
    engine.refresh_offer();
}
mod al_abara_s_carpet;
mod amulet_of_unmaking;
mod atmospheric_greenhouse;
mod belbe_s_portal;
mod blinkmoth_urn;
mod cauldron_of_souls;
mod chocobo_racetrack;
mod citanul_flute;
mod coat_of_arms;
mod cryptic_gateway;
mod dawnsire_sunstar_dreadnought;
mod debris_field_crusher;
mod dragon_arch;
mod eldrazi_monument;
mod farsight_mask;
mod forethought_amulet;
mod gauntlets_of_chaos;
mod gilded_lotus;
mod lifeline;
mod luxurious_locomotive;
mod mercadian_atlas;
mod meteorite;
mod mind_s_eye;
mod mishra_s_helix;
mod myr_matrix;
mod ornate_kanzashi;
mod predator_flagship;
mod puffer_extract;
mod rage_extractor;
mod ring_of_immortals;
mod ring_of_renewal;
mod ring_of_three_wishes;
mod scourglass;
mod seal_of_the_guildpact;
mod soratami_cloud_chariot;
mod stone_calendar;
mod the_eternity_elevator;
mod the_hive;
mod thought_prison;
mod timeless_lotus;
mod trigon_of_thought;
