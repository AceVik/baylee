//! The tests of the cards under `cards/instants/mv_2/`, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

mod moonmist;
mod ride_the_avalanche;

mod chain_of_plasma;
mod disturbed_slumber;
mod drown_in_the_loch;
mod elemental_uprising;
mod final_fortune;
mod jaded_response;
mod konstrari_charm;
mod lim_dul_s_vault;
mod reroute;
mod unexpectedly_absent;

mod abeyance;
mod abrade;
mod accelerate;
mod accumulated_knowledge;
mod adamant_will;
mod aegis_of_the_heavens;
mod aggressive_urge;
mod agony_warp;
mod alarum;
mod aleatory;
mod allay;
mod arcane_denial;
mod artifact_mutation;
mod assassin_s_trophy;
mod aura_blast;
mod aura_extraction;
mod aura_mutation;
mod backdraft;
mod barrin_s_unmaking;
mod beyeen_veil;
mod bind;
mod bitter_triumph;
mod blessed_reversal;
mod blessed_wine;
mod blood_frenzy;
mod blood_lust;
mod boomerang;
mod borne_upon_a_wind;
mod break_open;
mod burnout;
mod cabal_ritual;
mod call_to_glory;
mod chaotic_strike;
mod chill_haunting;
mod clear;
mod constant_mists;
mod consult_the_star_charts;
mod counterspell;
mod crushing_pain;
mod daze;
mod death_denied;
mod desculpting_blast;
mod destroy_evil;
mod devour_in_shadow;
mod diabolic_edict;
mod disempower;
mod disenchant;
mod disorder_in_the_court;
mod doom_blade;
mod early_frost;
mod eladamri_s_call;
mod energy_arc;
mod enervate;
mod evasive_action;
mod everybody_lives;
mod executioner_s_swing;
mod extinguish;
mod eye_for_an_eye;
mod false_cure;
mod false_memories;
mod false_summoning;
mod falter;
mod fend_off;
mod feral_instinct;
mod fiery_conclusion;
mod fire;
mod fire_prophecy;
mod first_volley;
mod fists_of_the_anvil;
mod flash_counter;
mod fling;
mod flowstone_strike;
mod force_away;
mod foreshadow;
mod fork;
mod formation;
mod gerrard_s_command;
mod ghoul_s_feast;
mod go_for_the_throat;
mod gorilla_war_cry;
mod growth_cycle;
mod guerrilla_tactics;
mod guided_strike;
mod headlong_rush;
mod headstone;
mod heliod_s_intervention;
mod hero_s_demise;
mod heroes_reunion;
mod heroic_intervention;
mod hisoka_s_defiance;
mod hog_monkey_rampage;
mod honorable_passage;
mod hoodwink;
mod hope_and_glory;
mod howling_gale;
mod humble;
mod hurkyl_s_recall;
mod illumination;
mod imps_taunt;
mod impulse;
mod incinerate;
mod interdict;
mod invulnerability;
mod jinx;
mod jwari_disruption;
mod kabira_takedown;
mod karn_s_touch;
mod kindle;
mod kjeldoran_war_cry;
mod last_gasp;
mod lead_astray;
mod legion_leadership;
mod liberate;
mod life_burst;
mod lightning_blow;
mod lightning_dart;
mod lightning_strike;
mod liliana_s_triumph;
mod lose_focus;
mod mage_s_guile;
mod magma_jet;
mod malicious_advice;
mod mana_drain;
mod mana_leak;
mod manhole_missile;
mod mighty_leap;
mod molten_influence;
mod moment_s_peace;
mod muscle_burst;
mod naturalize;
mod negate;
mod nightcreep;
mod nourish;
mod orim_s_cure;
mod peace_and_quiet;
mod peer_through_depths;
mod perilous_research;
mod predator_s_strike;
mod preemptive_strike;
mod price_of_progress;
mod prohibit;
mod provoke;
mod psychotic_fury;
mod purge;
mod raise_the_alarm;
mod rally;
mod rapid_decay;
mod ray_of_revelation;
mod razorgrass_ambush;
mod reality_anchor;
mod reality_ripple;
mod redeem;
mod remedy;
mod remove_soul;
mod repopulate;
mod resuscitate;
mod revelation_of_power;
mod reverse_polarity;
mod revitalize;
mod rhystic_shield;
mod roar_of_the_kha;
mod rouse;
mod rune_snag;
mod sacred_boon;
mod samite_ministration;
mod scent_of_nightshade;
mod scorching_lava;
mod searing_spear;
mod sejiri_shelter;
mod serene_offering;
mod shadowbane;
mod shatter;
mod shattering_pulse;
mod shelter;
mod sheoldred_s_edict;
mod shrapnel_blast;
mod silhouette;
mod simoon;
mod simulacrum;
mod sirocco;
mod skyshroud_blessing;
mod snap;
mod sonic_burst;
mod soothing_balm;
mod soul_rend;
mod squelch;
mod standardize;
mod strength_in_numbers;
mod stun;
mod surge_of_strength;
mod swift_maneuver;
mod sylvan_might;
mod symbiosis;
mod take_out_the_trash;
mod tangle;
mod tear_asunder;
mod teferi_s_response;
mod tel_jilad_justice;
mod temper;
mod terminate;
mod terror;
mod thunderbolt;
mod tidal_bore;
mod titanic_growth;
mod tolarian_winds;
mod toxic_stench;
mod tread_upon;
mod tribal_unity;
mod twincast;
mod updraft;
mod vanishing_verse;
mod vengeant_earth;
mod vengeful_dreams;
mod vitalizing_cascade;
mod volcanic_geyser;
mod volcanic_spite;
mod whiteout;
mod wicked_reward;
mod wild_might;
mod wildwood_rebirth;
mod winnow;
mod wipe_clean;
mod withering_boon;
mod word_of_blasting;
mod word_of_command;
mod words_of_wisdom;
mod worldly_counsel;
mod you_find_some_prisoners;
mod zealous_strike;

/// Resolve a burn spell with and without putting a card under the library.
#[track_caller]
fn private_bottom_and_draw(spell: CardIndex, target: CardIndex) {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    use baylee_core::preset::RULES_REVISION;
    use baylee_engine::event::GameEvent;

    for (revision, take, public) in [
        (8, true, true),
        (RULES_REVISION, true, false),
        (RULES_REVISION, false, false),
    ] {
        let mut e = lk::game_at(revision, SEED, &[], &[target], &[spell, island()], &[]);
        let victim = lk::obj(&e, lk::P1, target);
        let card = in_hand(&e, lk::P0, island()).unwrap();
        let library = ZoneLocation::Library(lk::P0);
        let top = *e.state().zones.list(library).last().unwrap();
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
        lk::cast_until_asked(&mut e, lk::P0, spell);
        lk::aim(&mut e, &[victim], &[]);
        lk::go_on(&mut e);
        assert!(
            matches!(e.pending(),Pending::ChooseCards{player,options,min:0,max:1,..} if *player==lk::P0 && options.contains(&card))
        );
        lk::choose(
            &mut e,
            if take {
                std::slice::from_ref(&card)
            } else {
                &[]
            },
        );
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, victim), Zone::Graveyard);
        if take {
            assert_eq!(e.state().zones.list(library).first(), Some(&card));
            assert_eq!(lk::zone_of(&e, top), Zone::Hand);
        } else {
            assert_eq!(lk::zone_of(&e, card), Zone::Hand);
            assert_eq!(e.state().zones.list(library).last(), Some(&top));
        }
        let revealed = e.journal().entries().iter().any(|entry| {
            matches!(&entry.event,
            GameEvent::Revealed { cards, .. } if cards.contains(&card))
        });
        assert_eq!(
            revealed, public,
            "revision {revision}, chose a card: {take}"
        );
    }
}
mod tale_s_end;
