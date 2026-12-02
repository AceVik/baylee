//! Audited `promo_w2` artifact card tests.

#[allow(clippy::wildcard_imports)]
use super::*;

mod arcbound_bruiser;
mod arcbound_crusher;
mod arcbound_fiend;
mod arcbound_hybrid;
mod arcbound_lancer;
mod arcbound_overseer;
mod arcbound_reclaimer;
mod arcbound_slith;
mod arcbound_stinger;
mod arcbound_worker;
mod darksteel_colossus;
mod drill_skimmer;
mod dross_golem;
mod general_s_kabuto;
mod ivory_crane_netsuke;
mod junktroller;
mod junkyo_bell;
mod memnarch;
mod oxidda_golem;
mod pentad_prism;
mod phyrexian_ironfoot;
mod possessed_portal;
mod razor_golem;
mod razorgrass_screen;
mod sawtooth_thresher;
mod silent_arbiter;
mod skyreach_manta;
mod solarion;
mod spellbinder;
mod spincrusher;
mod spire_golem;
mod suncrusher;
mod suntouched_myr;
mod sword_of_kaldra;
mod tangle_golem;
mod thought_dissector;
mod vedalken_shackles;
mod voltaic_construct;
mod wine_of_blood_and_iron;

#[track_caller]
fn advance_to_next_own_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let from = engine.state().turn.number;
    for _ in 0..200 {
        if engine.state().turn.number > from
            && matches!(engine.state().turn.phase, Phase::FirstMain)
            && engine.state().turn.active == seat
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
        {
            return;
        }
        let (player, action) = answer_one(engine).expect("advance to next own main");
        engine.apply(player, action).expect("legal advance");
    }
    panic!("did not reach next main phase for {seat:?}");
}
