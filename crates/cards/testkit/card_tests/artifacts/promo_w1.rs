//! Audited `promo_w1` artifact card tests.

#[allow(clippy::wildcard_imports)]
use super::*;

mod basalt_golem;
mod baton_of_courage;
mod battered_golem;
mod catalyst_stone;
mod chimeric_coils;
mod clearwater_goblet;
mod credit_voucher;
mod crumbling_sanctuary;
mod etched_oracle;
mod fist_of_suns;
mod heliophial;
mod jester_s_cap;
mod keldon_battlewagon;
mod legacy_weapon;
mod lion_s_eye_diamond;
mod lunar_avenger;
mod mask_of_intolerance;
mod mirari;
mod myr_quadropod;
mod myr_servitor;
mod noetic_scales;
mod opaline_bracers;
mod otarian_juggernaut;
mod phyrexian_grimoire;
mod power_conduit;
mod rust_elemental;
mod sand_golem;
mod scrabbling_claws;
mod skyship_weatherlight;
mod synod_sanctum;
mod vulshok_gauntlets;

fn next_own_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let other = PlayerId::new(1 - seat.get());
    reach_their_main_phase(engine, other);
    reach_their_main_phase(engine, seat);
}
