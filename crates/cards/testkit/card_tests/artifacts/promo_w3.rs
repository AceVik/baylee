//! The tests of the cards under `cards/artifacts/promo_w3/`, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

pub(super) fn next_own_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let opp = PlayerId::new(1 - seat.get());
    reach_their_main_phase(engine, opp);
    reach_their_main_phase(engine, seat);
}

pub(super) fn tap_lands(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let lands: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == seat
                    && o.characteristics().types.contains(TypeSet::LAND)
                    && !o.status.contains(Status::TAPPED)
            })
        })
        .collect();
    for land in lands {
        if priority_offer(engine).mana_abilities.contains(&land) {
            engine
                .apply(seat, PlayerAction::ActivateManaAbility { source: land })
                .unwrap();
        }
    }
}

mod angelheart_vial;
mod argentum_armor;
mod bonehoard;
mod brittle_effigy;
mod chimeric_mass;
mod cloak_and_dagger;
mod contagion_clasp;
mod copper_carapace;
mod decimator_web;
mod everflowing_chalice;
mod explorer_s_scope;
mod flayer_husk;
mod flight_spellbomb;
mod graveyard_shovel;
mod grimoire_of_the_dead;
mod hammer_of_ruin;
mod heavy_arbalest;
mod horizon_spellbomb;
mod ichor_wellspring;
mod inquisitor_s_flail;
mod keening_stone;
mod minion_reflector;
mod mirrorworks;
mod mortarpod;
mod muse_vessel;
mod myr_reservoir;
mod myr_turbine;
mod nihil_spellbomb;
mod obsidian_battle_axe;
mod origin_spellbomb;
mod panic_spellbomb;
mod pennon_blade;
mod phyrexian_totem;
mod piston_sledge;
mod relic_of_progenitus;
mod runechanter_s_pike;
mod rusted_relic;
mod sorcerer_s_strongbox;
mod sword_of_body_and_mind;
mod throne_of_geth;
mod trailblazer_s_boots;
mod trigon_of_corruption;
mod trigon_of_infestation;
mod venser_s_journal;
mod veteran_s_armaments;
