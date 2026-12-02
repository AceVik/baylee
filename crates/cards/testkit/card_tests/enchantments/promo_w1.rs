//! Promotion wave 1 behavioral tests for Enchantment cards, one module per card.

#[allow(clippy::wildcard_imports)]
use super::*;

mod aluren;
mod ana_sanctuary;
mod browse;
mod brutal_suppression;
mod casting_of_bones;
mod ceta_sanctuary;
mod charisma;
mod collective_restraint;
mod dega_sanctuary;
mod divine_presence;
mod elfhame_sanctuary;
mod eye_of_singularity;
mod familiar_ground;
mod furnace_of_rath;
mod hidden_stag;
mod illusionary_terrain;
mod impatience;
mod infernal_genesis;
mod limited_resources;
mod malignant_growth;
mod manabond;
mod necra_sanctuary;
mod necropotence;
mod oath_of_lieges;
mod oath_of_lim_dul;
mod overabundance;
mod pandemonium;
mod pure_reflection;
mod purgatory;
mod seer_s_vision;
mod sneak_attack;
mod sulfuric_vapors;
mod unnatural_hunger;
mod vernal_equinox;

fn shock() -> CardIndex {
    card_index("a9d288b8-cdc1-4e55-a0c9-d6edfc95e65d")
}

fn next_own_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let other = PlayerId::new(1 - seat.get());
    reach_their_main_phase(engine, other);
    reach_their_main_phase(engine, seat);
}
