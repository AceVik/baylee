//! The tests of the cards under `cards/sorceries/mv_5/`, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

mod aether_mutation;
mod angelic_edict;
mod apocalypse;
mod balance_of_power;
mod bribery;
mod brilliant_plan;
mod burning_fields;
mod cave_in;
mod concussive_bolt;
mod cone_of_flame;
mod demon_s_grasp;
mod devastate;
mod doomskar;
mod dosan_s_oldest_chant;
mod dregs_of_sorrow;
mod enlarge;
mod epicenter;
mod essence_drain;
mod essence_fracture;
mod exotic_disease;
mod extinction;
mod extortion;
mod fearsome_awakening;
mod frenzied_tilling;
mod fumarole;
mod global_ruin;
mod head_games;
mod hellfire;
mod hymn_of_rebirth;
mod implode;
mod incremental_blight;
mod incremental_growth;
mod jagged_lightning;
mod lava_axe;
mod lava_flow;
mod make_your_own_luck;
mod makindi_stampede;
mod mana_geyser;
mod march_of_souls;
mod mind_sludge;
mod natural_spring;
mod ordered_migration;
mod overrun;
mod planar_despair;
mod planetary_annihilation;
mod reign_of_terror;
mod restock;
mod rhystic_syphon;
mod rout;
mod scrap_mastery;
mod sever_soul;
mod single_combat;
mod slimefoot_s_survey;
mod song_mad_treachery;
mod soul_feast;
mod spring_of_eternal_peace;
mod suppression_ray;
mod swarmyard_massacre;
mod take_to_the_streets;
mod temporal_firestorm;
mod temporal_fissure;
mod thoughtcast;
mod tidings;
mod traumatize;
mod urborg_uprising;
mod void;
mod wave_of_reckoning;
mod winds_of_rath;

/// "Another" excludes the first creature and "a third" excludes both.
#[track_caller]
fn three_distinct_creatures(spell: CardIndex, color: ManaColor, kind: CounterKind) {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    use baylee_core::preset::RULES_REVISION;
    for revision in [8, RULES_REVISION] {
        let hunter = fangren_hunter();
        let mut e = lk::game_at(revision, SEED, &[hunter; 3], &[], &[spell], &[]);
        let ids = all_on_battlefield(&e, lk::P0, hunter);
        lk::float(&mut e, lk::P0, &[(color, 5)]);
        lk::cast_until_asked(&mut e, lk::P0, spell);
        lk::aim(&mut e, &[ids[0]], &[]);
        assert!(
            matches!(e.pending(),Pending::ChooseTargets{options,..} if !options.contains(&ids[0]))
        );
        lk::aim(&mut e, &[ids[1]], &[]);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(options.len(), if revision == 8 { 2 } else { 1 });
        lk::aim(&mut e, &[ids[2]], &[]);
        lk::settle(&mut e);
        assert_eq!([0, 1, 2].map(|i| counters_on(&e, ids[i], kind)), [1, 2, 3]);
    }
}
mod step_between_worlds;
