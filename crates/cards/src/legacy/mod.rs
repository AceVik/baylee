//! Cards as an earlier rules revision plays them (`HouseRules::rules_revision`).
//!
//! A fix that changes how a card plays is written for a revision
//! (`baylee_core::preset::RULES_REVISION`), and the card's file holds the
//! fixed definition. The definition from before the fix stays here, a
//! verbatim copy, so a game below that revision, every record from before
//! the fix among them, plays the card it was played with, down to the
//! hashes it recorded (owner, 07.12.2026: the trained AI learns from those
//! records). [`before`] is the one door; the engine asks it through
//! `CardLookup::card_at_revision`.
//!
//! Adding one: copy the card's definition as it was before the fix into a
//! file here (`r<last revision it held>_<slug>.rs`), unchanged below its
//! module comment, and add a row to [`ROWS`] with the revision the fix was
//! written for. Never edit a copy afterwards.
//!
//! `COMPAT(rules_revision 1)`: every row here exists for records below
//! the revision its fix was written for; a row goes when they are retired.
//!
//! A copy opens with the printed name, a proper noun, which `doc_markdown`
//! can take for code ("Henry Wu, InGen Geneticist"). As for the card files
//! themselves, one place says so for all of them.
#![allow(clippy::doc_markdown)]

use baylee_cards_dsl::CardDef;
use baylee_core::ids::CardIndex;
use std::sync::LazyLock;

mod r0_balduvian_dead;
mod r0_bifurcate;
mod r0_binding_agony;
mod r0_clamavus;
mod r0_commander_william_riker;
mod r0_d_7_battle_cruiser;
mod r0_dorothea_vengeful_victim;
mod r0_ebony_charm;
mod r0_elephant_grass;
mod r0_farsight_adept;
mod r0_flumph;
mod r0_force_of_rage;
mod r0_gemini_engine;
mod r0_hand_to_hand;
mod r0_harried_dronesmith;
mod r0_haunting_apparition;
mod r0_hungry_for_more;
mod r0_kavaron_harrier;
mod r0_l_rell_fierce_visionary;
mod r0_lagomos_hand_of_hatred;
mod r0_love_song_of_night_and_day;
mod r0_mangara_s_blessing;
mod r0_mask_of_the_mimic;
mod r0_mordor_trebuchet;
mod r0_nurturing_pixie;
mod r0_pallimud;
mod r0_princess_irulan_corrino;
mod r0_purphoros_s_intervention;
mod r0_relentless_assault;
mod r0_rhox;
mod r0_rysorian_badger;
mod r0_salt_road_skirmish;
mod r0_secret_rendezvous;
mod r0_sky_crier;
mod r0_soldevi_heretic;
mod r0_stature_size_shifter;
mod r0_tetsuko_umezawa_fugitive;
mod r0_thatcher_revolt;
mod r0_thieves_tools;
mod r0_thorn_elemental;
mod r0_tidal_wave;
mod r0_toxrill_the_corrosive;
mod r0_undergrowth;
mod r0_urabrask_s_forge;
mod r0_urza_s_saga;
mod r0_warping_wurm;
mod r0_your_temple_is_under_attack;
mod r2_aragorn_king_of_gondor;
mod r2_arcane_denial;
mod r2_arrester_s_zeal;
mod r2_awe_for_the_guilds;
mod r2_barrage_of_boulders;
mod r2_black_panther_wakandan_king;
mod r2_carom;
mod r2_clone_legion;
mod r2_code_of_constraint;
mod r2_conformer_shuriken;
mod r2_courier_of_comestibles;
mod r2_dalakos_crafter_of_wonders;
mod r2_deadeye_tracker;
mod r2_deepway_navigator;
mod r2_demoralize;
mod r2_destructive_tampering;
mod r2_devour_intellect;
mod r2_fire_of_orthanc;
mod r2_flaming_tyrannosaurus;
mod r2_flash_of_defiance;
mod r2_forum_familiar;
mod r2_goblin_locksmith;
mod r2_grand_architect;
mod r2_grimgrin_corpse_born;
mod r2_gruul_charm;
mod r2_guardian_of_the_ages;
mod r2_hargilde_kindly_runechanter;
mod r2_heirloom_mirror;
mod r2_hero_of_oxid_ridge;
mod r2_highway_robbery;
mod r2_kishla_skimmer;
mod r2_lion_sash;
mod r2_lochmere_serpent;
mod r2_magmatic_chasm;
mod r2_memory_worm;
mod r2_mesmeric_fiend;
mod r2_mirkwood_trapper;
mod r2_mournwillow;
mod r2_myr_reservoir;
mod r2_not_dead_after_all;
mod r2_olivia_voldaren;
mod r2_oracle_of_tragedy;
mod r2_orb_of_dragonkind;
mod r2_perpetual_timepiece;
mod r2_pyrophobia;
mod r2_razia_boros_archangel;
mod r2_reality_scramble;
mod r2_renewing_touch;
mod r2_renowned_weaponsmith;
mod r2_ruthless_invasion;
mod r2_seismic_elemental;
mod r2_seismic_stomp;
mod r2_slobad_iron_goblin;
mod r2_smokebraider;
mod r2_stoneshock_giant;
mod r2_student_of_elements;
mod r2_sworn_defender;
mod r2_syrix_carrier_of_the_flame;
mod r2_tail_swipe;
mod r2_tayam_luminous_enigma;
mod r2_tectonic_rift;
mod r2_temur_charm;
mod r2_the_bath_song;
mod r2_the_curse_of_fenric;
mod r2_vedalken_engineer;
mod r2_wand_of_vertebrae;
mod r2_wayta_trainer_prodigy;
mod r4_primitive_etchings;
mod r4_replenish;
mod r4_rowen;
mod r5_abeyance;
mod r5_abundance;
mod r5_academy_wall;
mod r5_agonizing_memories;
mod r5_ajani_s_aid;
mod r5_alloy_golem;
mod r5_ancient_ooze;
mod r5_angrath_the_flame_chained;
mod r5_anurid_scavenger;
mod r5_anvil_of_bogardan;
mod r5_apprentice_necromancer;
mod r5_arcum_dagsson;
mod r5_armor_of_thorns;
mod r5_arms_race;
mod r5_ashiok_s_forerunner;
mod r5_ashling_the_limitless;
mod r5_assassin_s_trophy;
mod r5_astor_bearer_of_blades;
mod r5_attack_in_the_box;
mod r5_author_of_shadows;
mod r5_aven_shrine;
mod r5_avengers_disassembled;
mod r5_avengers_quinjet;
mod r5_avenging_druid;
mod r5_avizoa;
mod r5_battlefield_scrounger;
mod r5_bestial_fury;
mod r5_blastoneuron;
mod r5_boldwyr_heavyweights;
mod r5_bone_harvest;
mod r5_borderland_explorer;
mod r5_boseiju_who_endures;
mod r5_brackwater_elemental;
mod r5_brine_seer;
mod r5_broken_visage;
mod r5_burning_wish;
mod r5_c_70_000_light_years_from_home;
mod r5_cabal_conditioning;
mod r5_cabal_shrine;
mod r5_cabaretti_confluence;
mod r5_cadaverous_bloom;
mod r5_calming_licid;
mod r5_captain_kirk_boldly_going;
mod r5_carrion_cruiser;
mod r5_cephalid_shrine;
mod r5_chandra_flameshaper;
mod r5_chandra_s_firemaw;
mod r5_charmed_griffin;
mod r5_chatterfang_squirrel_general;
mod r5_chimeric_coils;
mod r5_chrome_dome;
mod r5_chronozoa;
mod r5_cinder_seer;
mod r5_city_of_solitude;
mod r5_cleansing_wildfire;
mod r5_clear_the_land;
mod r5_cloud_ex_soldier;
mod r5_cogwork_assembler;
mod r5_come_back_wrong;
mod r5_compost;
mod r5_contamination;
mod r5_convulsing_licid;
mod r5_coral_fighters;
mod r5_cornered_market;
mod r5_corpse_harvester;
mod r5_corrupting_licid;
mod r5_courier_of_comestibles;
mod r5_crawlspace;
mod r5_cryptoplasm;
mod r5_cunning_wish;
mod r5_dark_supplicant;
mod r5_death_wish;
mod r5_deathknell_kami;
mod r5_demolition_field;
mod r5_depthshaker_titan;
mod r5_determined_iteration;
mod r5_devout_invocation;
mod r5_discordant_dirge;
mod r5_dominion_infiltration;
mod r5_domri_s_nodorog;
mod r5_draco;
mod r5_dream_cache;
mod r5_drown_in_the_loch;
mod r5_dusk_legion_sergeant;
mod r5_dwarven_shrine;
mod r5_earth_king_s_lieutenant;
mod r5_electroduplicate;
mod r5_elspeth_s_devotee;
mod r5_emperor_of_bones;
mod r5_enduring_sliver;
mod r5_energy_field;
mod r5_enraging_licid;
mod r5_enslaved_horror;
mod r5_ensnare;
mod r5_eradicate;
mod r5_essence_leak;
mod r5_ethereal_elk;
mod r5_exhume;
mod r5_falling_timber;
mod r5_fatal_frenzy;
mod r5_fatigue;
mod r5_feldon_of_the_third_path;
mod r5_felhide_spiritbinder;
mod r5_ferocity;
mod r5_final_fortune;
mod r5_firecat_blitz;
mod r5_firewake_sliver;
mod r5_flagstones_of_trokair;
mod r5_flame_of_anor;
mod r5_flamekin_harbinger;
mod r5_flameshadow_conjuring;
mod r5_flash_of_insight;
mod r5_footsteps_of_the_goryo;
mod r5_forbidden_crypt;
mod r5_forging_the_anchor;
mod r5_fugitive_druid;
mod r5_gaea_s_blessing;
mod r5_gallifrey_stands;
mod r5_garruk_s_warsteed;
mod r5_general_tazri;
mod r5_genestealer_patriarch;
mod r5_geomancer_s_gambit;
mod r5_ghost_quarter;
mod r5_gideon_s_resolve;
mod r5_gilded_light;
mod r5_gisa_and_geralf;
mod r5_gliding_licid;
mod r5_golden_wish;
mod r5_goldmane_griffin;
mod r5_grand_abolisher;
mod r5_grave_servitude;
mod r5_griffin_rider;
mod r5_grindstone;
mod r5_guidelight_pathmaker;
mod r5_guild_summit;
mod r5_hakim_loreweaver;
mod r5_harmony_of_nature;
mod r5_hate_mirage;
mod r5_haunting_misery;
mod r5_hazoret_s_favor;
mod r5_heartwood_dryad;
mod r5_heat_shimmer;
mod r5_helm_of_the_host;
mod r5_henry_wu_in_gen_geneticist;
mod r5_hidden_retreat;
mod r5_highland_berserker;
mod r5_hired_giant;
mod r5_hunted_wumpus;
mod r5_hunter_sliver;
mod r5_immovable_rod;
mod r5_impromptu_raid;
mod r5_inalla_archmage_ritualist;
mod r5_incandescent_soulstoke;
mod r5_indentured_djinn;
mod r5_information_dealer;
mod r5_insidious_dreams;
mod r5_intrepid_paleontologist;
mod r5_intuition;
mod r5_ivory_gargoyle;
mod r5_ivory_mask;
mod r5_ivy_seer;
mod r5_jaddi_lifestrider;
mod r5_jandor_fortuned_traveler;
mod r5_jasmine_seer;
mod r5_jaxis_the_troublemaker;
mod r5_jeska_s_will;
mod r5_jilt;
mod r5_jirina_kudro;
mod r5_johan;
mod r5_joraga_bard;
mod r5_jungle_wayfinder;
mod r5_junkyo_bell;
mod r5_kalitas_bloodchief_of_ghet;
mod r5_kamahl_s_druidic_vow;
mod r5_kami_of_industry;
mod r5_katabatic_winds;
mod r5_kazuul_warlord;
mod r5_killer_instinct;
mod r5_kindred_charge;
mod r5_krovikan_elementalist;
mod r5_krovikan_vampire;
mod r5_ledev_champion;
mod r5_leeching_licid;
mod r5_lightning_reflexes;
mod r5_lim_dul_s_vault;
mod r5_living_wish;
mod r5_longhorn_firebeast;
mod r5_lowland_oaf;
mod r5_lurking_evil;
mod r5_mach_1_swooping_scoundrel;
mod r5_marshaling_the_troops;
mod r5_martha_jones;
mod r5_meddle;
mod r5_metalworker;
mod r5_millikin;
mod r5_minas_tirith_garrison;
mod r5_mind_maggots;
mod r5_minion_reflector;
mod r5_mirror_march;
mod r5_mischievous_quanar;
mod r5_molten_echoes;
mod r5_moment_of_silence;
mod r5_momo_s_heist;
mod r5_moonstone_harbinger;
mod r5_mundungu;
mod r5_murderous_betrayal;
mod r5_mwonvuli_ooze;
mod r5_mystic_veil;
mod r5_nantuko_shrine;
mod r5_necromancy;
mod r5_new_frontiers;
mod r5_niambi_faithful_healer;
mod r5_nightshade_seer;
mod r5_noble_benefactor;
mod r5_not_dead_after_all;
mod r5_nurturing_licid;
mod r5_oath_of_lieges;
mod r5_ogre_marauder;
mod r5_old_growth_dryads;
mod r5_old_thrush;
mod r5_one_with_nature;
mod r5_orchard_warden;
mod r5_origin_of_the_avengers;
mod r5_orphans_of_the_wheat;
mod r5_orthion_hero_of_lavabrink;
mod r5_overburden;
mod r5_pack_hunt;
mod r5_painful_memories;
mod r5_parapet;
mod r5_pardic_miner;
mod r5_path_to_redemption;
mod r5_pedantic_learning;
mod r5_pendrell_flux;
mod r5_phantom_wings;
mod r5_phyrexian_splicer;
mod r5_planar_void;
mod r5_planebound_accomplice;
mod r5_plargg_dean_of_chaos;
mod r5_port_inspector;
mod r5_powerbalance;
mod r5_price_of_freedom;
mod r5_priest_of_the_wakening_sun;
mod r5_primeval_titan;
mod r5_prophecy;
mod r5_psionic_sliver;
mod r5_pulse_of_llanowar;
mod r5_purphoros_bronze_blooded;
mod r5_pursuit_of_knowledge;
mod r5_quash;
mod r5_quicksilver_dragon;
mod r5_ranger_captain_of_eos;
mod r5_rapid_decay;
mod r5_ratadrabik_of_urborg;
mod r5_raven_clan_war_axe;
mod r5_recantation;
mod r5_recruiter_of_the_guard;
mod r5_recycle;
mod r5_redcap_melee;
mod r5_redeem;
mod r5_relic_ward;
mod r5_repopulate;
mod r5_reprocess;
mod r5_reverent_silence;
mod r5_reviving_vapors;
mod r5_reward_the_faithful;
mod r5_rionya_fire_dancer;
mod r5_rivaz_of_the_claw;
mod r5_rootwater_thief;
mod r5_rowan_s_stalwarts;
mod r5_rumbling_crescendo;
mod r5_runeforge_champion;
mod r5_sacred_guide;
mod r5_sage_of_the_falls;
mod r5_saheeli_rai;
mod r5_saheeli_the_sun_s_brilliance;
mod r5_sanctum_of_all;
mod r5_sandworm;
mod r5_scalding_salamander;
mod r5_scour;
mod r5_scouting_trek;
mod r5_scroll_rack;
mod r5_seascape_aerialist;
mod r5_serene_sunset;
mod r5_serra_avatar;
mod r5_serra_bestiary;
mod r5_serra_s_liturgy;
mod r5_seven_of_nine;
mod r5_shadow_guildmage;
mod r5_show_and_tell;
mod r5_siege_striker;
mod r5_sift_through_sands;
mod r5_sigarda_champion_of_light;
mod r5_skeletal_swarming;
mod r5_skirk_alarmist;
mod r5_skyclave_apparition;
mod r5_skyshroud_cutter;
mod r5_slave_of_bolas;
mod r5_sneak_attack;
mod r5_snort;
mod r5_soar;
mod r5_soldevi_sage;
mod r5_solemn_simulacrum;
mod r5_solfatara;
mod r5_solitary_confinement;
mod r5_soothsaying;
mod r5_sorin_s_guide;
mod r5_soulless_one;
mod r5_soulshriek;
mod r5_sowing_salt;
mod r5_spellseeker;
mod r5_spider_climb;
mod r5_splinter;
mod r5_stabilizer;
mod r5_stinging_licid;
mod r5_storm_cauldron;
mod r5_streambed_aquitects;
mod r5_sun_blessed_mount;
mod r5_supernatural_rescue;
mod r5_tale_of_momo;
mod r5_tangle_wire;
mod r5_teferi_s_puzzle_box;
mod r5_teferi_s_wavecaster;
mod r5_temper;
mod r5_tempestra_dame_of_games;
mod r5_temporary_insanity;
mod r5_tempt_with_bunnies;
mod r5_tempting_licid;
mod r5_tempting_wurm;
mod r5_thought_devourer;
mod r5_thought_eater;
mod r5_thought_nibbler;
mod r5_through_the_breach;
mod r5_thwart;
mod r5_tidal_bore;
mod r5_timeless_witness;
mod r5_tomb_tyrant;
mod r5_torch_courier;
mod r5_tornado;
mod r5_totentanz_swarm_piper;
mod r5_transmogrifying_licid;
mod r5_truce;
mod r5_true_believer;
mod r5_turf_wound;
mod r5_upwelling;
mod r5_urge_to_feed;
mod r5_uugguu_the_omniplasm;
mod r5_vaultborn_tyrant;
mod r5_venser_fervent_forger;
mod r5_veteran_explorer;
mod r5_vile_requiem;
mod r5_village_cannibals;
mod r5_visage_of_bolas;
mod r5_volatile_fault;
mod r5_volcanic_wind;
mod r5_volrath_s_dungeon;
mod r5_wall_of_diffusion;
mod r5_wan_shi_tong_librarian;
mod r5_ward_of_lights;
mod r5_warped_devotion;
mod r5_weird_harvest;
mod r5_wheel_and_deal;
mod r5_white_orchid_phantom;
mod r5_white_plume_adventurer;
mod r5_windfall;
mod r5_yanling_s_harbinger;
mod r5_yavimaya_granger;
mod r5_zuberi_golden_feather;
mod r6_aggressive_sabotage;
mod r6_covetous_elegy;
mod r6_divine_reckoning;
mod r6_keldon_firebombers;
mod r6_limited_resources;
mod r6_planetary_annihilation;
mod r6_razia_s_purification;
mod r6_single_combat;
mod r6_will_riker_first_in_the_field;
mod r7_a_good_day_to_die;
mod r7_clavileno_first_of_the_blessed;
mod r7_dueling_coach;
mod r7_epic_fight;
mod r7_firefright_mage;
mod r7_invasion_of_segovia;
mod r7_kenku_artificer;
mod r7_konstrari_charm;
mod r7_nori_teller_of_tales;
mod r7_spirit_bonds;
mod r7_szarel_genesis_shepherd;
mod r8_acrobatic_cheerleader;
mod r8_aim_for_the_head;
mod r8_alela_cunning_conqueror;
mod r8_arahbo_roar_of_the_world;
mod r8_archivist_of_gondor;
mod r8_at_knifepoint;
mod r8_avengers_assemble;
mod r8_avenging_arrow;
mod r8_axgard_armory;
mod r8_barrowin_of_clan_undurr;
mod r8_battle_cry_goblin;
mod r8_beluna_grandsquall;
mod r8_bishop_of_the_bloodstained;
mod r8_black_sun_s_twilight;
mod r8_blade_splicer;
mod r8_blinding_beam;
mod r8_blood_tribute;
mod r8_boarded_window;
mod r8_broodcaller_scourge;
mod r8_catastrophe;
mod r8_cautious_survivor;
mod r8_cemetery_prowler;
mod r8_chainer_dementia_master;
mod r8_chandra_s_defeat;
mod r8_charred_graverobber;
mod r8_cid_timeless_artificer;
mod r8_circle_of_solace;
mod r8_clear_the_stage;
mod r8_codie_vociferous_codex;
mod r8_commander_mustard;
mod r8_commander_s_insight;
mod r8_compound_fracture;
mod r8_cordial_vampire;
mod r8_corpses_of_the_lost;
mod r8_cranial_extraction;
mod r8_crush_of_tentacles;
mod r8_cynical_loner;
mod r8_daredevil_dragster;
mod r8_darling_of_the_masses;
mod r8_death_baron;
mod r8_deep_forest_hermit;
mod r8_deepway_navigator;
mod r8_defiant_survivor;
mod r8_dementia_sliver;
mod r8_desert_were_worm;
mod r8_dimir_cutpurse;
mod r8_dinosaur_stampede;
mod r8_dragonsoul_knight;
mod r8_dralnu_s_crusade;
mod r8_dreamcaller_siren;
mod r8_dungeoneer_s_pack;
mod r8_dwarven_armorer;
mod r8_edgar_charmed_groom;
mod r8_emeria_the_sky_ruin;
mod r8_endless_ranks_of_the_dead;
mod r8_eowyn_shieldmaiden;
mod r8_erkenbrand_lord_of_westfold;
mod r8_everybody_lives;
mod r8_evolved_sleeper;
mod r8_executioner_s_swing;
mod r8_exuberant_wolfbear;
mod r8_fathom_fleet_captain;
mod r8_felidar_guardian;
mod r8_fell_flagship;
mod r8_fifty_feet_of_rope;
mod r8_fire_servant;
mod r8_flesh;
mod r8_for_the_ancestors;
mod r8_force_away;
mod r8_frenetic_raptor;
mod r8_frenzied_gorespawn;
mod r8_from_the_rubble;
mod r8_galadriel_elven_queen;
mod r8_glimmer_seeker;
mod r8_glyph_of_delusion;
mod r8_glyph_of_reincarnation;
mod r8_goblin_flectomancer;
mod r8_goblin_king;
mod r8_goblin_pyromancer;
mod r8_goblin_tinkerer;
mod r8_greatsword_of_tyr;
mod r8_griffin_canyon;
mod r8_growth_cycle;
mod r8_hagra_diabolist;
mod r8_haldir_lorien_lieutenant;
mod r8_hamlet_captain;
mod r8_harald_unites_the_elves;
mod r8_haunted_one;
mod r8_head_of_the_hunt;
mod r8_heart_shaped_herb;
mod r8_heroism;
mod r8_heron_s_grace_champion;
mod r8_horn_of_gondor;
mod r8_house_cartographer;
mod r8_huatli_dinosaur_knight;
mod r8_hungry_lynx;
mod r8_ian_the_reckless;
mod r8_ichthyomorphosis;
mod r8_imperious_perfect;
mod r8_incremental_blight;
mod r8_incremental_growth;
mod r8_inspirit_flagship_vessel;
mod r8_jasmine_dragon_tea_shop;
mod r8_jodah_the_unifier;
mod r8_karvanista_loyal_lupari;
mod r8_kellan_the_fae_blooded;
mod r8_kezzerdrix;
mod r8_knight_of_the_mists;
mod r8_kona_rescue_beastie;
mod r8_kozilek_the_great_distortion;
mod r8_kraken_of_the_straits;
mod r8_krang_shredder;
mod r8_kumena_s_speaker;
mod r8_legion_lieutenant;
mod r8_lightwheel_enhancements;
mod r8_lord_of_the_nazgul;
mod r8_lord_of_tresserhorn;
mod r8_lossarnach_captain;
mod r8_lotus_field;
mod r8_mabel_heir_to_cragflame;
mod r8_machine_god_s_effigy;
mod r8_mana_charged_dragon;
mod r8_marauding_raptor;
mod r8_marshal_of_zhalfir;
mod r8_master_splicer;
mod r8_memoricide;
mod r8_merfolk_mistbinder;
mod r8_mindculling;
mod r8_misery_charm;
mod r8_mishra_eminent_one;
mod r8_monstrosity_of_the_lake;
mod r8_moonmist;
mod r8_mordant_dragon;
mod r8_mortuary_mire;
mod r8_most_decrepit_old_bird;
mod r8_moxite_refinery;
mod r8_ms_marvel_kamala_khan;
mod r8_myriad_construct;
mod r8_mystic_sanctuary;
mod r8_nazgul;
mod r8_nemata_primeval_warden;
mod r8_nesting_grounds;
mod r8_nettling_nuisance;
mod r8_new_way_forward;
mod r8_nullstone_gargoyle;
mod r8_nut_collector;
mod r8_ogre_slumlord;
mod r8_olivia_voldaren;
mod r8_one_with_the_stars;
mod r8_origin_of_the_hidden_ones;
mod r8_otepec_huntmaster;
mod r8_ouphe_vandals;
mod r8_padeem_consul_of_innovation;
mod r8_palani_s_hatcher;
mod r8_photon_lady_of_light;
mod r8_pirate_s_cutlass;
mod r8_polukranos_unchained;
mod r8_promise_of_tomorrow;
mod r8_provoke;
mod r8_psychic_spear;
mod r8_psychic_symbiont;
mod r8_purgatory;
mod r8_pyrophobia;
mod r8_quakebringer;
mod r8_questing_phelddagrif;
mod r8_quirion_druid;
mod r8_raiders_spoils;
mod r8_raven_s_run;
mod r8_ravenous_demon;
mod r8_rebellious_captives;
mod r8_red_guardian_super_soldier;
mod r8_regal_imperiosaur;
mod r8_regisaur_alpha;
mod r8_reidane_god_of_the_worthy;
mod r8_reluctant_role_model;
mod r8_rend_spirit;
mod r8_rescue_retriever;
mod r8_restoration_angel;
mod r8_restore_the_peace;
mod r8_revelation_of_power;
mod r8_reverend_mother_jessica;
mod r8_ride_the_avalanche;
mod r8_rohgahh_kher_keep_overlord;
mod r8_rootwise_survivor;
mod r8_ruinous_intrusion;
mod r8_rulik_mons_warren_chief;
mod r8_salt_vampire;
mod r8_sanctuary_lockdown;
mod r8_savior_of_the_small;
mod r8_scarecrow;
mod r8_sepulchral_primordial;
mod r8_serpent_of_yawning_depths;
mod r8_shrewd_storyteller;
mod r8_sidisi_undead_vizier;
mod r8_simian_sling;
mod r8_slayer_of_the_wicked;
mod r8_sliver_overlord;
mod r8_sokka_and_suki;
mod r8_sorin_imperious_bloodlord;
mod r8_sorrow_s_path;
mod r8_soulherder;
mod r8_squirrel_sovereign;
mod r8_storm_king_s_thunder;
mod r8_strategic_intervention;
mod r8_strongbox_raider;
mod r8_stubborn_denial;
mod r8_suki_kyoshi_captain;
mod r8_sunfrill_imitator;
mod r8_svogthos_the_restless_tomb;
mod r8_swarmyard_massacre;
mod r8_sword_of_hearth_and_home;
mod r8_sylvan_primordial;
mod r8_tajuru_paragon;
mod r8_take_out_the_trash;
mod r8_take_to_the_streets;
mod r8_teferi_who_slows_the_sunset;
mod r8_tegwyll_duke_of_splendor;
mod r8_tendershoot_dryad;
mod r8_the_black_arrow;
mod r8_the_curse_of_fenric;
mod r8_the_lady_of_otaria;
mod r8_thelonite_hermit;
mod r8_theoden_king_of_rohan;
mod r8_thief_of_blood;
mod r8_thirsting_bloodlord;
mod r8_thran_lens;
mod r8_thundering_spineback;
mod r8_tiana_ship_s_caretaker;
mod r8_tilonalli_s_knight;
mod r8_tireless_provisioner;
mod r8_torment_of_scarabs;
mod r8_tormentor_s_helm;
mod r8_torsten_founder_of_benalia;
mod r8_treacherous_greed;
mod r8_treebeard_gracious_host;
mod r8_tuktuk_scrapper;
mod r8_twisted_sewer_witch;
mod r8_ugin_s_conjurant;
mod r8_vaan_street_thief;
mod r8_varchild_betrayer_of_kjeldor;
mod r8_vault_87_forced_evolution;
mod r8_vessel_of_nascency;
mod r8_veteran_survivor;
mod r8_vihaan_goldwaker;
mod r8_void_stalker;
mod r8_walking_desecration;
mod r8_watchdog;
mod r8_weight_of_conscience;
mod r8_whippoorwill;
mod r8_witch_s_cottage;
mod r8_yennett_cryptic_sovereign;
mod r8_you_find_some_prisoners;
mod r9_aspiring_champion;
mod r9_beorn_s_hospitality;
mod r9_blade_of_the_bloodchief;
mod r9_boldwyr_intimidator;
mod r9_bonds_of_faith;
mod r9_burden_of_proof;
mod r9_clutch_of_undeath;
mod r9_dreadhorde_invasion;
mod r9_duggan_private_detective;
mod r9_equestrian_skill;
mod r9_fearless_swashbuckler;
mod r9_feline_sovereign;
mod r9_flaming_tyrannosaurus;
mod r9_floodpits_drowner;
mod r9_gift_of_fangs;
mod r9_goblin_ski_patrol;
mod r9_gornog_the_red_reaper;
mod r9_graham_o_brien;
mod r9_guardian_archon;
mod r9_haunted_screen;
mod r9_hired_giant;
mod r9_holy_justiciar;
mod r9_hope_against_hope;
mod r9_howl_of_the_hunt;
mod r9_hunted_ghoul;
mod r9_in_the_trenches;
mod r9_iraxxa_empress_of_mars;
mod r9_jace_s_mindseeker;
mod r9_kargan_intimidator;
mod r9_keeper_of_secrets;
mod r9_killian_ink_duelist;
mod r9_lavamancer_s_skill;
mod r9_memory_worm;
mod r9_mild_mannered_librarian;
mod r9_mindblade_render;
mod r9_myth_realized;
mod r9_nico_minoru_runaway;
mod r9_osgood_operation_double;
mod r9_overgrowth_elemental;
mod r9_possessed_goat;
mod r9_poxwalkers;
mod r9_sanctum_seeker;
mod r9_sea_legs;
mod r9_seasoned_dungeoneer;
mod r9_shifting_sliver;
mod r9_silver_bolt;
mod r9_sisterhood_of_karn;
mod r9_sorcerer_s_wand;
mod r9_sun_droplet;
mod r9_sunbird_s_invocation;
mod r9_surge_engine;
mod r9_taborax_hope_s_demise;
mod r9_taigam_ojutai_master;
mod r9_the_curse_of_fenric;
mod r9_the_thirteenth_doctor;
mod r9_thought_shucker;
mod r9_undead_alchemist;
mod r9_variable_chaser;
mod r9_vega_the_watcher;
mod r9_will_of_the_jeskai;

/// One card's definition below the revision that changed it.
struct Row {
    card: CardIndex,
    /// The first revision that plays the card's current definition.
    fixed_in: u16,
    old: &'static CardDef,
}

/// Every card a revision changed, by card; one row per change.
static ROWS: &[Row] = &[
    Row {
        card: baylee_core::generated::index::A_GOOD_DAY_TO_DIE,
        fixed_in: 8,
        old: &r7_a_good_day_to_die::CARD,
    },
    Row {
        card: baylee_core::generated::index::ABEYANCE,
        fixed_in: 6,
        old: &r5_abeyance::CARD,
    },
    Row {
        card: baylee_core::generated::index::ABUNDANCE,
        fixed_in: 6,
        old: &r5_abundance::CARD,
    },
    Row {
        card: baylee_core::generated::index::ACADEMY_WALL,
        fixed_in: 6,
        old: &r5_academy_wall::CARD,
    },
    Row {
        card: baylee_core::generated::index::ACROBATIC_CHEERLEADER,
        fixed_in: 9,
        old: &r8_acrobatic_cheerleader::CARD,
    },
    Row {
        card: baylee_core::generated::index::AGGRESSIVE_SABOTAGE,
        fixed_in: 7,
        old: &r6_aggressive_sabotage::CARD,
    },
    Row {
        card: baylee_core::generated::index::AGONIZING_MEMORIES,
        fixed_in: 6,
        old: &r5_agonizing_memories::CARD,
    },
    Row {
        card: baylee_core::generated::index::AIM_FOR_THE_HEAD,
        fixed_in: 9,
        old: &r8_aim_for_the_head::CARD,
    },
    Row {
        card: baylee_core::generated::index::AJANI_S_AID,
        fixed_in: 6,
        old: &r5_ajani_s_aid::CARD,
    },
    Row {
        card: baylee_core::generated::index::ALELA_CUNNING_CONQUEROR,
        fixed_in: 9,
        old: &r8_alela_cunning_conqueror::CARD,
    },
    Row {
        card: baylee_core::generated::index::ALLOY_GOLEM,
        fixed_in: 6,
        old: &r5_alloy_golem::CARD,
    },
    Row {
        card: baylee_core::generated::index::ANCIENT_OOZE,
        fixed_in: 6,
        old: &r5_ancient_ooze::CARD,
    },
    Row {
        card: baylee_core::generated::index::ANGRATH_THE_FLAME_CHAINED,
        fixed_in: 6,
        old: &r5_angrath_the_flame_chained::CARD,
    },
    Row {
        card: baylee_core::generated::index::ANURID_SCAVENGER,
        fixed_in: 6,
        old: &r5_anurid_scavenger::CARD,
    },
    Row {
        card: baylee_core::generated::index::ANVIL_OF_BOGARDAN,
        fixed_in: 6,
        old: &r5_anvil_of_bogardan::CARD,
    },
    Row {
        card: baylee_core::generated::index::APPRENTICE_NECROMANCER,
        fixed_in: 6,
        old: &r5_apprentice_necromancer::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARAGORN_KING_OF_GONDOR,
        fixed_in: 3,
        old: &r2_aragorn_king_of_gondor::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARAHBO_ROAR_OF_THE_WORLD,
        fixed_in: 9,
        old: &r8_arahbo_roar_of_the_world::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARCANE_DENIAL,
        fixed_in: 3,
        old: &r2_arcane_denial::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARCHIVIST_OF_GONDOR,
        fixed_in: 9,
        old: &r8_archivist_of_gondor::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARCUM_DAGSSON,
        fixed_in: 6,
        old: &r5_arcum_dagsson::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARMOR_OF_THORNS,
        fixed_in: 6,
        old: &r5_armor_of_thorns::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARMS_RACE,
        fixed_in: 6,
        old: &r5_arms_race::CARD,
    },
    Row {
        card: baylee_core::generated::index::ARRESTER_S_ZEAL,
        fixed_in: 3,
        old: &r2_arrester_s_zeal::CARD,
    },
    Row {
        card: baylee_core::generated::index::ASHIOK_S_FORERUNNER,
        fixed_in: 6,
        old: &r5_ashiok_s_forerunner::CARD,
    },
    Row {
        card: baylee_core::generated::index::ASHLING_THE_LIMITLESS,
        fixed_in: 6,
        old: &r5_ashling_the_limitless::CARD,
    },
    Row {
        card: baylee_core::generated::index::ASPIRING_CHAMPION,
        fixed_in: 10,
        old: &r9_aspiring_champion::CARD,
    },
    Row {
        card: baylee_core::generated::index::ASSASSIN_S_TROPHY,
        fixed_in: 6,
        old: &r5_assassin_s_trophy::CARD,
    },
    Row {
        card: baylee_core::generated::index::ASTOR_BEARER_OF_BLADES,
        fixed_in: 6,
        old: &r5_astor_bearer_of_blades::CARD,
    },
    Row {
        card: baylee_core::generated::index::AT_KNIFEPOINT,
        fixed_in: 9,
        old: &r8_at_knifepoint::CARD,
    },
    Row {
        card: baylee_core::generated::index::ATTACK_IN_THE_BOX,
        fixed_in: 6,
        old: &r5_attack_in_the_box::CARD,
    },
    Row {
        card: baylee_core::generated::index::AUTHOR_OF_SHADOWS,
        fixed_in: 6,
        old: &r5_author_of_shadows::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVEN_SHRINE,
        fixed_in: 6,
        old: &r5_aven_shrine::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVENGERS_ASSEMBLE,
        fixed_in: 9,
        old: &r8_avengers_assemble::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVENGERS_DISASSEMBLED,
        fixed_in: 6,
        old: &r5_avengers_disassembled::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVENGERS_QUINJET,
        fixed_in: 6,
        old: &r5_avengers_quinjet::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVENGING_ARROW,
        fixed_in: 9,
        old: &r8_avenging_arrow::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVENGING_DRUID,
        fixed_in: 6,
        old: &r5_avenging_druid::CARD,
    },
    Row {
        card: baylee_core::generated::index::AVIZOA,
        fixed_in: 6,
        old: &r5_avizoa::CARD,
    },
    Row {
        card: baylee_core::generated::index::AWE_FOR_THE_GUILDS,
        fixed_in: 3,
        old: &r2_awe_for_the_guilds::CARD,
    },
    Row {
        card: baylee_core::generated::index::AXGARD_ARMORY,
        fixed_in: 9,
        old: &r8_axgard_armory::CARD,
    },
    Row {
        card: baylee_core::generated::index::BALDUVIAN_DEAD,
        fixed_in: 1,
        old: &r0_balduvian_dead::CARD,
    },
    Row {
        card: baylee_core::generated::index::BARRAGE_OF_BOULDERS,
        fixed_in: 3,
        old: &r2_barrage_of_boulders::CARD,
    },
    Row {
        card: baylee_core::generated::index::BARROWIN_OF_CLAN_UNDURR,
        fixed_in: 9,
        old: &r8_barrowin_of_clan_undurr::CARD,
    },
    Row {
        card: baylee_core::generated::index::BATTLE_CRY_GOBLIN,
        fixed_in: 9,
        old: &r8_battle_cry_goblin::CARD,
    },
    Row {
        card: baylee_core::generated::index::BATTLEFIELD_SCROUNGER,
        fixed_in: 6,
        old: &r5_battlefield_scrounger::CARD,
    },
    Row {
        card: baylee_core::generated::index::BELUNA_GRANDSQUALL,
        fixed_in: 9,
        old: &r8_beluna_grandsquall::CARD,
    },
    Row {
        card: baylee_core::generated::index::BEORN_S_HOSPITALITY,
        fixed_in: 10,
        old: &r9_beorn_s_hospitality::CARD,
    },
    Row {
        card: baylee_core::generated::index::BESTIAL_FURY,
        fixed_in: 6,
        old: &r5_bestial_fury::CARD,
    },
    Row {
        card: baylee_core::generated::index::BIFURCATE,
        fixed_in: 1,
        old: &r0_bifurcate::CARD,
    },
    Row {
        card: baylee_core::generated::index::BINDING_AGONY,
        fixed_in: 1,
        old: &r0_binding_agony::CARD,
    },
    Row {
        card: baylee_core::generated::index::BISHOP_OF_THE_BLOODSTAINED,
        fixed_in: 9,
        old: &r8_bishop_of_the_bloodstained::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLACK_PANTHER_WAKANDAN_KING,
        fixed_in: 3,
        old: &r2_black_panther_wakandan_king::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLACK_SUN_S_TWILIGHT,
        fixed_in: 9,
        old: &r8_black_sun_s_twilight::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLADE_OF_THE_BLOODCHIEF,
        fixed_in: 10,
        old: &r9_blade_of_the_bloodchief::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLADE_SPLICER,
        fixed_in: 9,
        old: &r8_blade_splicer::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLASTONEURON,
        fixed_in: 6,
        old: &r5_blastoneuron::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLINDING_BEAM,
        fixed_in: 9,
        old: &r8_blinding_beam::CARD,
    },
    Row {
        card: baylee_core::generated::index::BLOOD_TRIBUTE,
        fixed_in: 9,
        old: &r8_blood_tribute::CARD,
    },
    Row {
        card: baylee_core::generated::index::BOARDED_WINDOW,
        fixed_in: 9,
        old: &r8_boarded_window::CARD,
    },
    Row {
        card: baylee_core::generated::index::BOLDWYR_HEAVYWEIGHTS,
        fixed_in: 6,
        old: &r5_boldwyr_heavyweights::CARD,
    },
    Row {
        card: baylee_core::generated::index::BOLDWYR_INTIMIDATOR,
        fixed_in: 10,
        old: &r9_boldwyr_intimidator::CARD,
    },
    Row {
        card: baylee_core::generated::index::BONDS_OF_FAITH,
        fixed_in: 10,
        old: &r9_bonds_of_faith::CARD,
    },
    Row {
        card: baylee_core::generated::index::BONE_HARVEST,
        fixed_in: 6,
        old: &r5_bone_harvest::CARD,
    },
    Row {
        card: baylee_core::generated::index::BORDERLAND_EXPLORER,
        fixed_in: 6,
        old: &r5_borderland_explorer::CARD,
    },
    Row {
        card: baylee_core::generated::index::BOSEIJU_WHO_ENDURES,
        fixed_in: 6,
        old: &r5_boseiju_who_endures::CARD,
    },
    Row {
        card: baylee_core::generated::index::BRACKWATER_ELEMENTAL,
        fixed_in: 6,
        old: &r5_brackwater_elemental::CARD,
    },
    Row {
        card: baylee_core::generated::index::BRINE_SEER,
        fixed_in: 6,
        old: &r5_brine_seer::CARD,
    },
    Row {
        card: baylee_core::generated::index::BROKEN_VISAGE,
        fixed_in: 6,
        old: &r5_broken_visage::CARD,
    },
    Row {
        card: baylee_core::generated::index::BROODCALLER_SCOURGE,
        fixed_in: 9,
        old: &r8_broodcaller_scourge::CARD,
    },
    Row {
        card: baylee_core::generated::index::BURDEN_OF_PROOF,
        fixed_in: 10,
        old: &r9_burden_of_proof::CARD,
    },
    Row {
        card: baylee_core::generated::index::BURNING_WISH,
        fixed_in: 6,
        old: &r5_burning_wish::CARD,
    },
    Row {
        card: baylee_core::generated::index::C_70_000_LIGHT_YEARS_FROM_HOME,
        fixed_in: 6,
        old: &r5_c_70_000_light_years_from_home::CARD,
    },
    Row {
        card: baylee_core::generated::index::CABAL_CONDITIONING,
        fixed_in: 6,
        old: &r5_cabal_conditioning::CARD,
    },
    Row {
        card: baylee_core::generated::index::CABAL_SHRINE,
        fixed_in: 6,
        old: &r5_cabal_shrine::CARD,
    },
    Row {
        card: baylee_core::generated::index::CABARETTI_CONFLUENCE,
        fixed_in: 6,
        old: &r5_cabaretti_confluence::CARD,
    },
    Row {
        card: baylee_core::generated::index::CADAVEROUS_BLOOM,
        fixed_in: 6,
        old: &r5_cadaverous_bloom::CARD,
    },
    Row {
        card: baylee_core::generated::index::CALMING_LICID,
        fixed_in: 6,
        old: &r5_calming_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::CAPTAIN_KIRK_BOLDLY_GOING,
        fixed_in: 6,
        old: &r5_captain_kirk_boldly_going::CARD,
    },
    Row {
        card: baylee_core::generated::index::CAROM,
        fixed_in: 3,
        old: &r2_carom::CARD,
    },
    Row {
        card: baylee_core::generated::index::CARRION_CRUISER,
        fixed_in: 6,
        old: &r5_carrion_cruiser::CARD,
    },
    Row {
        card: baylee_core::generated::index::CATASTROPHE,
        fixed_in: 9,
        old: &r8_catastrophe::CARD,
    },
    Row {
        card: baylee_core::generated::index::CAUTIOUS_SURVIVOR,
        fixed_in: 9,
        old: &r8_cautious_survivor::CARD,
    },
    Row {
        card: baylee_core::generated::index::CEMETERY_PROWLER,
        fixed_in: 9,
        old: &r8_cemetery_prowler::CARD,
    },
    Row {
        card: baylee_core::generated::index::CEPHALID_SHRINE,
        fixed_in: 6,
        old: &r5_cephalid_shrine::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHAINER_DEMENTIA_MASTER,
        fixed_in: 9,
        old: &r8_chainer_dementia_master::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHANDRA_FLAMESHAPER,
        fixed_in: 6,
        old: &r5_chandra_flameshaper::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHANDRA_S_DEFEAT,
        fixed_in: 9,
        old: &r8_chandra_s_defeat::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHANDRA_S_FIREMAW,
        fixed_in: 6,
        old: &r5_chandra_s_firemaw::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHARMED_GRIFFIN,
        fixed_in: 6,
        old: &r5_charmed_griffin::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHARRED_GRAVEROBBER,
        fixed_in: 9,
        old: &r8_charred_graverobber::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHATTERFANG_SQUIRREL_GENERAL,
        fixed_in: 6,
        old: &r5_chatterfang_squirrel_general::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHIMERIC_COILS,
        fixed_in: 6,
        old: &r5_chimeric_coils::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHROME_DOME,
        fixed_in: 6,
        old: &r5_chrome_dome::CARD,
    },
    Row {
        card: baylee_core::generated::index::CHRONOZOA,
        fixed_in: 6,
        old: &r5_chronozoa::CARD,
    },
    Row {
        card: baylee_core::generated::index::CID_TIMELESS_ARTIFICER,
        fixed_in: 9,
        old: &r8_cid_timeless_artificer::CARD,
    },
    Row {
        card: baylee_core::generated::index::CINDER_SEER,
        fixed_in: 6,
        old: &r5_cinder_seer::CARD,
    },
    Row {
        card: baylee_core::generated::index::CIRCLE_OF_SOLACE,
        fixed_in: 9,
        old: &r8_circle_of_solace::CARD,
    },
    Row {
        card: baylee_core::generated::index::CITY_OF_SOLITUDE,
        fixed_in: 6,
        old: &r5_city_of_solitude::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLAMAVUS,
        fixed_in: 1,
        old: &r0_clamavus::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLAVILENO_FIRST_OF_THE_BLESSED,
        fixed_in: 8,
        old: &r7_clavileno_first_of_the_blessed::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLEANSING_WILDFIRE,
        fixed_in: 6,
        old: &r5_cleansing_wildfire::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLEAR_THE_LAND,
        fixed_in: 6,
        old: &r5_clear_the_land::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLEAR_THE_STAGE,
        fixed_in: 9,
        old: &r8_clear_the_stage::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLONE_LEGION,
        fixed_in: 3,
        old: &r2_clone_legion::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLOUD_EX_SOLDIER,
        fixed_in: 6,
        old: &r5_cloud_ex_soldier::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLUTCH_OF_UNDEATH,
        fixed_in: 10,
        old: &r9_clutch_of_undeath::CARD,
    },
    Row {
        card: baylee_core::generated::index::CODE_OF_CONSTRAINT,
        fixed_in: 3,
        old: &r2_code_of_constraint::CARD,
    },
    Row {
        card: baylee_core::generated::index::CODIE_VOCIFEROUS_CODEX,
        fixed_in: 9,
        old: &r8_codie_vociferous_codex::CARD,
    },
    Row {
        card: baylee_core::generated::index::COGWORK_ASSEMBLER,
        fixed_in: 6,
        old: &r5_cogwork_assembler::CARD,
    },
    Row {
        card: baylee_core::generated::index::COME_BACK_WRONG,
        fixed_in: 6,
        old: &r5_come_back_wrong::CARD,
    },
    Row {
        card: baylee_core::generated::index::COMMANDER_MUSTARD,
        fixed_in: 9,
        old: &r8_commander_mustard::CARD,
    },
    Row {
        card: baylee_core::generated::index::COMMANDER_S_INSIGHT,
        fixed_in: 9,
        old: &r8_commander_s_insight::CARD,
    },
    Row {
        card: baylee_core::generated::index::COMMANDER_WILLIAM_RIKER,
        fixed_in: 1,
        old: &r0_commander_william_riker::CARD,
    },
    Row {
        card: baylee_core::generated::index::COMPOST,
        fixed_in: 6,
        old: &r5_compost::CARD,
    },
    Row {
        card: baylee_core::generated::index::COMPOUND_FRACTURE,
        fixed_in: 9,
        old: &r8_compound_fracture::CARD,
    },
    Row {
        card: baylee_core::generated::index::CONFORMER_SHURIKEN,
        fixed_in: 3,
        old: &r2_conformer_shuriken::CARD,
    },
    Row {
        card: baylee_core::generated::index::CONTAMINATION,
        fixed_in: 6,
        old: &r5_contamination::CARD,
    },
    Row {
        card: baylee_core::generated::index::CONVULSING_LICID,
        fixed_in: 6,
        old: &r5_convulsing_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::CORAL_FIGHTERS,
        fixed_in: 6,
        old: &r5_coral_fighters::CARD,
    },
    Row {
        card: baylee_core::generated::index::CORDIAL_VAMPIRE,
        fixed_in: 9,
        old: &r8_cordial_vampire::CARD,
    },
    Row {
        card: baylee_core::generated::index::CORNERED_MARKET,
        fixed_in: 6,
        old: &r5_cornered_market::CARD,
    },
    Row {
        card: baylee_core::generated::index::CORPSE_HARVESTER,
        fixed_in: 6,
        old: &r5_corpse_harvester::CARD,
    },
    Row {
        card: baylee_core::generated::index::CORPSES_OF_THE_LOST,
        fixed_in: 9,
        old: &r8_corpses_of_the_lost::CARD,
    },
    Row {
        card: baylee_core::generated::index::CORRUPTING_LICID,
        fixed_in: 6,
        old: &r5_corrupting_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::COURIER_OF_COMESTIBLES,
        fixed_in: 3,
        old: &r2_courier_of_comestibles::CARD,
    },
    Row {
        card: baylee_core::generated::index::COURIER_OF_COMESTIBLES,
        fixed_in: 6,
        old: &r5_courier_of_comestibles::CARD,
    },
    Row {
        card: baylee_core::generated::index::COVETOUS_ELEGY,
        fixed_in: 7,
        old: &r6_covetous_elegy::CARD,
    },
    Row {
        card: baylee_core::generated::index::CRANIAL_EXTRACTION,
        fixed_in: 9,
        old: &r8_cranial_extraction::CARD,
    },
    Row {
        card: baylee_core::generated::index::CRAWLSPACE,
        fixed_in: 6,
        old: &r5_crawlspace::CARD,
    },
    Row {
        card: baylee_core::generated::index::CRUSH_OF_TENTACLES,
        fixed_in: 9,
        old: &r8_crush_of_tentacles::CARD,
    },
    Row {
        card: baylee_core::generated::index::CRYPTOPLASM,
        fixed_in: 6,
        old: &r5_cryptoplasm::CARD,
    },
    Row {
        card: baylee_core::generated::index::CUNNING_WISH,
        fixed_in: 6,
        old: &r5_cunning_wish::CARD,
    },
    Row {
        card: baylee_core::generated::index::CYNICAL_LONER,
        fixed_in: 9,
        old: &r8_cynical_loner::CARD,
    },
    Row {
        card: baylee_core::generated::index::D_7_BATTLE_CRUISER,
        fixed_in: 1,
        old: &r0_d_7_battle_cruiser::CARD,
    },
    Row {
        card: baylee_core::generated::index::DALAKOS_CRAFTER_OF_WONDERS,
        fixed_in: 3,
        old: &r2_dalakos_crafter_of_wonders::CARD,
    },
    Row {
        card: baylee_core::generated::index::DAREDEVIL_DRAGSTER,
        fixed_in: 9,
        old: &r8_daredevil_dragster::CARD,
    },
    Row {
        card: baylee_core::generated::index::DARK_SUPPLICANT,
        fixed_in: 6,
        old: &r5_dark_supplicant::CARD,
    },
    Row {
        card: baylee_core::generated::index::DARLING_OF_THE_MASSES,
        fixed_in: 9,
        old: &r8_darling_of_the_masses::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEADEYE_TRACKER,
        fixed_in: 3,
        old: &r2_deadeye_tracker::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEATH_BARON,
        fixed_in: 9,
        old: &r8_death_baron::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEATH_WISH,
        fixed_in: 6,
        old: &r5_death_wish::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEATHKNELL_KAMI,
        fixed_in: 6,
        old: &r5_deathknell_kami::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEEP_FOREST_HERMIT,
        fixed_in: 9,
        old: &r8_deep_forest_hermit::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEEPWAY_NAVIGATOR,
        fixed_in: 3,
        old: &r2_deepway_navigator::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEEPWAY_NAVIGATOR,
        fixed_in: 9,
        old: &r8_deepway_navigator::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEFIANT_SURVIVOR,
        fixed_in: 9,
        old: &r8_defiant_survivor::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEMENTIA_SLIVER,
        fixed_in: 9,
        old: &r8_dementia_sliver::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEMOLITION_FIELD,
        fixed_in: 6,
        old: &r5_demolition_field::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEMORALIZE,
        fixed_in: 3,
        old: &r2_demoralize::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEPTHSHAKER_TITAN,
        fixed_in: 6,
        old: &r5_depthshaker_titan::CARD,
    },
    Row {
        card: baylee_core::generated::index::DESERT_WERE_WORM,
        fixed_in: 9,
        old: &r8_desert_were_worm::CARD,
    },
    Row {
        card: baylee_core::generated::index::DESTRUCTIVE_TAMPERING,
        fixed_in: 3,
        old: &r2_destructive_tampering::CARD,
    },
    Row {
        card: baylee_core::generated::index::DETERMINED_ITERATION,
        fixed_in: 6,
        old: &r5_determined_iteration::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEVOUR_INTELLECT,
        fixed_in: 3,
        old: &r2_devour_intellect::CARD,
    },
    Row {
        card: baylee_core::generated::index::DEVOUT_INVOCATION,
        fixed_in: 6,
        old: &r5_devout_invocation::CARD,
    },
    Row {
        card: baylee_core::generated::index::DIMIR_CUTPURSE,
        fixed_in: 9,
        old: &r8_dimir_cutpurse::CARD,
    },
    Row {
        card: baylee_core::generated::index::DINOSAUR_STAMPEDE,
        fixed_in: 9,
        old: &r8_dinosaur_stampede::CARD,
    },
    Row {
        card: baylee_core::generated::index::DISCORDANT_DIRGE,
        fixed_in: 6,
        old: &r5_discordant_dirge::CARD,
    },
    Row {
        card: baylee_core::generated::index::DIVINE_RECKONING,
        fixed_in: 7,
        old: &r6_divine_reckoning::CARD,
    },
    Row {
        card: baylee_core::generated::index::DOMINION_INFILTRATION,
        fixed_in: 6,
        old: &r5_dominion_infiltration::CARD,
    },
    Row {
        card: baylee_core::generated::index::DOMRI_S_NODOROG,
        fixed_in: 6,
        old: &r5_domri_s_nodorog::CARD,
    },
    Row {
        card: baylee_core::generated::index::DOROTHEA_VENGEFUL_VICTIM,
        fixed_in: 1,
        old: &r0_dorothea_vengeful_victim::CARD,
    },
    Row {
        card: baylee_core::generated::index::DRACO,
        fixed_in: 6,
        old: &r5_draco::CARD,
    },
    Row {
        card: baylee_core::generated::index::DRAGONSOUL_KNIGHT,
        fixed_in: 9,
        old: &r8_dragonsoul_knight::CARD,
    },
    Row {
        card: baylee_core::generated::index::DRALNU_S_CRUSADE,
        fixed_in: 9,
        old: &r8_dralnu_s_crusade::CARD,
    },
    Row {
        card: baylee_core::generated::index::DREADHORDE_INVASION,
        fixed_in: 10,
        old: &r9_dreadhorde_invasion::CARD,
    },
    Row {
        card: baylee_core::generated::index::DREAM_CACHE,
        fixed_in: 6,
        old: &r5_dream_cache::CARD,
    },
    Row {
        card: baylee_core::generated::index::DREAMCALLER_SIREN,
        fixed_in: 9,
        old: &r8_dreamcaller_siren::CARD,
    },
    Row {
        card: baylee_core::generated::index::DROWN_IN_THE_LOCH,
        fixed_in: 6,
        old: &r5_drown_in_the_loch::CARD,
    },
    Row {
        card: baylee_core::generated::index::DUELING_COACH,
        fixed_in: 8,
        old: &r7_dueling_coach::CARD,
    },
    Row {
        card: baylee_core::generated::index::DUGGAN_PRIVATE_DETECTIVE,
        fixed_in: 10,
        old: &r9_duggan_private_detective::CARD,
    },
    Row {
        card: baylee_core::generated::index::DUNGEONEER_S_PACK,
        fixed_in: 9,
        old: &r8_dungeoneer_s_pack::CARD,
    },
    Row {
        card: baylee_core::generated::index::DUSK_LEGION_SERGEANT,
        fixed_in: 6,
        old: &r5_dusk_legion_sergeant::CARD,
    },
    Row {
        card: baylee_core::generated::index::DWARVEN_ARMORER,
        fixed_in: 9,
        old: &r8_dwarven_armorer::CARD,
    },
    Row {
        card: baylee_core::generated::index::DWARVEN_SHRINE,
        fixed_in: 6,
        old: &r5_dwarven_shrine::CARD,
    },
    Row {
        card: baylee_core::generated::index::EARTH_KING_S_LIEUTENANT,
        fixed_in: 6,
        old: &r5_earth_king_s_lieutenant::CARD,
    },
    Row {
        card: baylee_core::generated::index::EBONY_CHARM,
        fixed_in: 1,
        old: &r0_ebony_charm::CARD,
    },
    Row {
        card: baylee_core::generated::index::EDGAR_CHARMED_GROOM,
        fixed_in: 9,
        old: &r8_edgar_charmed_groom::CARD,
    },
    Row {
        card: baylee_core::generated::index::ELECTRODUPLICATE,
        fixed_in: 6,
        old: &r5_electroduplicate::CARD,
    },
    Row {
        card: baylee_core::generated::index::ELEPHANT_GRASS,
        fixed_in: 1,
        old: &r0_elephant_grass::CARD,
    },
    Row {
        card: baylee_core::generated::index::ELSPETH_S_DEVOTEE,
        fixed_in: 6,
        old: &r5_elspeth_s_devotee::CARD,
    },
    Row {
        card: baylee_core::generated::index::EMERIA_THE_SKY_RUIN,
        fixed_in: 9,
        old: &r8_emeria_the_sky_ruin::CARD,
    },
    Row {
        card: baylee_core::generated::index::EMPEROR_OF_BONES,
        fixed_in: 6,
        old: &r5_emperor_of_bones::CARD,
    },
    Row {
        card: baylee_core::generated::index::ENDLESS_RANKS_OF_THE_DEAD,
        fixed_in: 9,
        old: &r8_endless_ranks_of_the_dead::CARD,
    },
    Row {
        card: baylee_core::generated::index::ENDURING_SLIVER,
        fixed_in: 6,
        old: &r5_enduring_sliver::CARD,
    },
    Row {
        card: baylee_core::generated::index::ENERGY_FIELD,
        fixed_in: 6,
        old: &r5_energy_field::CARD,
    },
    Row {
        card: baylee_core::generated::index::ENRAGING_LICID,
        fixed_in: 6,
        old: &r5_enraging_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::ENSLAVED_HORROR,
        fixed_in: 6,
        old: &r5_enslaved_horror::CARD,
    },
    Row {
        card: baylee_core::generated::index::ENSNARE,
        fixed_in: 6,
        old: &r5_ensnare::CARD,
    },
    Row {
        card: baylee_core::generated::index::EOWYN_SHIELDMAIDEN,
        fixed_in: 9,
        old: &r8_eowyn_shieldmaiden::CARD,
    },
    Row {
        card: baylee_core::generated::index::EPIC_FIGHT,
        fixed_in: 8,
        old: &r7_epic_fight::CARD,
    },
    Row {
        card: baylee_core::generated::index::EQUESTRIAN_SKILL,
        fixed_in: 10,
        old: &r9_equestrian_skill::CARD,
    },
    Row {
        card: baylee_core::generated::index::ERADICATE,
        fixed_in: 6,
        old: &r5_eradicate::CARD,
    },
    Row {
        card: baylee_core::generated::index::ERKENBRAND_LORD_OF_WESTFOLD,
        fixed_in: 9,
        old: &r8_erkenbrand_lord_of_westfold::CARD,
    },
    Row {
        card: baylee_core::generated::index::ESSENCE_LEAK,
        fixed_in: 6,
        old: &r5_essence_leak::CARD,
    },
    Row {
        card: baylee_core::generated::index::ETHEREAL_ELK,
        fixed_in: 6,
        old: &r5_ethereal_elk::CARD,
    },
    Row {
        card: baylee_core::generated::index::EVERYBODY_LIVES,
        fixed_in: 9,
        old: &r8_everybody_lives::CARD,
    },
    Row {
        card: baylee_core::generated::index::EVOLVED_SLEEPER,
        fixed_in: 9,
        old: &r8_evolved_sleeper::CARD,
    },
    Row {
        card: baylee_core::generated::index::EXECUTIONER_S_SWING,
        fixed_in: 9,
        old: &r8_executioner_s_swing::CARD,
    },
    Row {
        card: baylee_core::generated::index::EXHUME,
        fixed_in: 6,
        old: &r5_exhume::CARD,
    },
    Row {
        card: baylee_core::generated::index::EXUBERANT_WOLFBEAR,
        fixed_in: 9,
        old: &r8_exuberant_wolfbear::CARD,
    },
    Row {
        card: baylee_core::generated::index::FALLING_TIMBER,
        fixed_in: 6,
        old: &r5_falling_timber::CARD,
    },
    Row {
        card: baylee_core::generated::index::FARSIGHT_ADEPT,
        fixed_in: 1,
        old: &r0_farsight_adept::CARD,
    },
    Row {
        card: baylee_core::generated::index::FATAL_FRENZY,
        fixed_in: 6,
        old: &r5_fatal_frenzy::CARD,
    },
    Row {
        card: baylee_core::generated::index::FATHOM_FLEET_CAPTAIN,
        fixed_in: 9,
        old: &r8_fathom_fleet_captain::CARD,
    },
    Row {
        card: baylee_core::generated::index::FATIGUE,
        fixed_in: 6,
        old: &r5_fatigue::CARD,
    },
    Row {
        card: baylee_core::generated::index::FEARLESS_SWASHBUCKLER,
        fixed_in: 10,
        old: &r9_fearless_swashbuckler::CARD,
    },
    Row {
        card: baylee_core::generated::index::FELDON_OF_THE_THIRD_PATH,
        fixed_in: 6,
        old: &r5_feldon_of_the_third_path::CARD,
    },
    Row {
        card: baylee_core::generated::index::FELHIDE_SPIRITBINDER,
        fixed_in: 6,
        old: &r5_felhide_spiritbinder::CARD,
    },
    Row {
        card: baylee_core::generated::index::FELIDAR_GUARDIAN,
        fixed_in: 9,
        old: &r8_felidar_guardian::CARD,
    },
    Row {
        card: baylee_core::generated::index::FELINE_SOVEREIGN,
        fixed_in: 10,
        old: &r9_feline_sovereign::CARD,
    },
    Row {
        card: baylee_core::generated::index::FELL_FLAGSHIP,
        fixed_in: 9,
        old: &r8_fell_flagship::CARD,
    },
    Row {
        card: baylee_core::generated::index::FEROCITY,
        fixed_in: 6,
        old: &r5_ferocity::CARD,
    },
    Row {
        card: baylee_core::generated::index::FIFTY_FEET_OF_ROPE,
        fixed_in: 9,
        old: &r8_fifty_feet_of_rope::CARD,
    },
    Row {
        card: baylee_core::generated::index::FINAL_FORTUNE,
        fixed_in: 6,
        old: &r5_final_fortune::CARD,
    },
    Row {
        card: baylee_core::generated::index::FIRE_OF_ORTHANC,
        fixed_in: 3,
        old: &r2_fire_of_orthanc::CARD,
    },
    Row {
        card: baylee_core::generated::index::FIRE_SERVANT,
        fixed_in: 9,
        old: &r8_fire_servant::CARD,
    },
    Row {
        card: baylee_core::generated::index::FIRECAT_BLITZ,
        fixed_in: 6,
        old: &r5_firecat_blitz::CARD,
    },
    Row {
        card: baylee_core::generated::index::FIREFRIGHT_MAGE,
        fixed_in: 8,
        old: &r7_firefright_mage::CARD,
    },
    Row {
        card: baylee_core::generated::index::FIREWAKE_SLIVER,
        fixed_in: 6,
        old: &r5_firewake_sliver::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLAGSTONES_OF_TROKAIR,
        fixed_in: 6,
        old: &r5_flagstones_of_trokair::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLAME_OF_ANOR,
        fixed_in: 6,
        old: &r5_flame_of_anor::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLAMEKIN_HARBINGER,
        fixed_in: 6,
        old: &r5_flamekin_harbinger::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLAMESHADOW_CONJURING,
        fixed_in: 6,
        old: &r5_flameshadow_conjuring::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLAMING_TYRANNOSAURUS,
        fixed_in: 3,
        old: &r2_flaming_tyrannosaurus::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLAMING_TYRANNOSAURUS,
        fixed_in: 10,
        old: &r9_flaming_tyrannosaurus::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLASH_OF_DEFIANCE,
        fixed_in: 3,
        old: &r2_flash_of_defiance::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLASH_OF_INSIGHT,
        fixed_in: 6,
        old: &r5_flash_of_insight::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLESH,
        fixed_in: 9,
        old: &r8_flesh::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLOODPITS_DROWNER,
        fixed_in: 10,
        old: &r9_floodpits_drowner::CARD,
    },
    Row {
        card: baylee_core::generated::index::FLUMPH,
        fixed_in: 1,
        old: &r0_flumph::CARD,
    },
    Row {
        card: baylee_core::generated::index::FOOTSTEPS_OF_THE_GORYO,
        fixed_in: 6,
        old: &r5_footsteps_of_the_goryo::CARD,
    },
    Row {
        card: baylee_core::generated::index::FOR_THE_ANCESTORS,
        fixed_in: 9,
        old: &r8_for_the_ancestors::CARD,
    },
    Row {
        card: baylee_core::generated::index::FORBIDDEN_CRYPT,
        fixed_in: 6,
        old: &r5_forbidden_crypt::CARD,
    },
    Row {
        card: baylee_core::generated::index::FORCE_AWAY,
        fixed_in: 9,
        old: &r8_force_away::CARD,
    },
    Row {
        card: baylee_core::generated::index::FORCE_OF_RAGE,
        fixed_in: 1,
        old: &r0_force_of_rage::CARD,
    },
    Row {
        card: baylee_core::generated::index::FORGING_THE_ANCHOR,
        fixed_in: 6,
        old: &r5_forging_the_anchor::CARD,
    },
    Row {
        card: baylee_core::generated::index::FORUM_FAMILIAR,
        fixed_in: 3,
        old: &r2_forum_familiar::CARD,
    },
    Row {
        card: baylee_core::generated::index::FRENETIC_RAPTOR,
        fixed_in: 9,
        old: &r8_frenetic_raptor::CARD,
    },
    Row {
        card: baylee_core::generated::index::FRENZIED_GORESPAWN,
        fixed_in: 9,
        old: &r8_frenzied_gorespawn::CARD,
    },
    Row {
        card: baylee_core::generated::index::FROM_THE_RUBBLE,
        fixed_in: 9,
        old: &r8_from_the_rubble::CARD,
    },
    Row {
        card: baylee_core::generated::index::FUGITIVE_DRUID,
        fixed_in: 6,
        old: &r5_fugitive_druid::CARD,
    },
    Row {
        card: baylee_core::generated::index::GAEA_S_BLESSING,
        fixed_in: 6,
        old: &r5_gaea_s_blessing::CARD,
    },
    Row {
        card: baylee_core::generated::index::GALADRIEL_ELVEN_QUEEN,
        fixed_in: 9,
        old: &r8_galadriel_elven_queen::CARD,
    },
    Row {
        card: baylee_core::generated::index::GALLIFREY_STANDS,
        fixed_in: 6,
        old: &r5_gallifrey_stands::CARD,
    },
    Row {
        card: baylee_core::generated::index::GARRUK_S_WARSTEED,
        fixed_in: 6,
        old: &r5_garruk_s_warsteed::CARD,
    },
    Row {
        card: baylee_core::generated::index::GEMINI_ENGINE,
        fixed_in: 1,
        old: &r0_gemini_engine::CARD,
    },
    Row {
        card: baylee_core::generated::index::GENERAL_TAZRI,
        fixed_in: 6,
        old: &r5_general_tazri::CARD,
    },
    Row {
        card: baylee_core::generated::index::GENESTEALER_PATRIARCH,
        fixed_in: 6,
        old: &r5_genestealer_patriarch::CARD,
    },
    Row {
        card: baylee_core::generated::index::GEOMANCER_S_GAMBIT,
        fixed_in: 6,
        old: &r5_geomancer_s_gambit::CARD,
    },
    Row {
        card: baylee_core::generated::index::GHOST_QUARTER,
        fixed_in: 6,
        old: &r5_ghost_quarter::CARD,
    },
    Row {
        card: baylee_core::generated::index::GIDEON_S_RESOLVE,
        fixed_in: 6,
        old: &r5_gideon_s_resolve::CARD,
    },
    Row {
        card: baylee_core::generated::index::GIFT_OF_FANGS,
        fixed_in: 10,
        old: &r9_gift_of_fangs::CARD,
    },
    Row {
        card: baylee_core::generated::index::GILDED_LIGHT,
        fixed_in: 6,
        old: &r5_gilded_light::CARD,
    },
    Row {
        card: baylee_core::generated::index::GISA_AND_GERALF,
        fixed_in: 6,
        old: &r5_gisa_and_geralf::CARD,
    },
    Row {
        card: baylee_core::generated::index::GLIDING_LICID,
        fixed_in: 6,
        old: &r5_gliding_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::GLIMMER_SEEKER,
        fixed_in: 9,
        old: &r8_glimmer_seeker::CARD,
    },
    Row {
        card: baylee_core::generated::index::GLYPH_OF_DELUSION,
        fixed_in: 9,
        old: &r8_glyph_of_delusion::CARD,
    },
    Row {
        card: baylee_core::generated::index::GLYPH_OF_REINCARNATION,
        fixed_in: 9,
        old: &r8_glyph_of_reincarnation::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOBLIN_FLECTOMANCER,
        fixed_in: 9,
        old: &r8_goblin_flectomancer::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOBLIN_KING,
        fixed_in: 9,
        old: &r8_goblin_king::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOBLIN_LOCKSMITH,
        fixed_in: 3,
        old: &r2_goblin_locksmith::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOBLIN_PYROMANCER,
        fixed_in: 9,
        old: &r8_goblin_pyromancer::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOBLIN_SKI_PATROL,
        fixed_in: 10,
        old: &r9_goblin_ski_patrol::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOBLIN_TINKERER,
        fixed_in: 9,
        old: &r8_goblin_tinkerer::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOLDEN_WISH,
        fixed_in: 6,
        old: &r5_golden_wish::CARD,
    },
    Row {
        card: baylee_core::generated::index::GOLDMANE_GRIFFIN,
        fixed_in: 6,
        old: &r5_goldmane_griffin::CARD,
    },
    Row {
        card: baylee_core::generated::index::GORNOG_THE_RED_REAPER,
        fixed_in: 10,
        old: &r9_gornog_the_red_reaper::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRAHAM_O_BRIEN,
        fixed_in: 10,
        old: &r9_graham_o_brien::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRAND_ABOLISHER,
        fixed_in: 6,
        old: &r5_grand_abolisher::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRAND_ARCHITECT,
        fixed_in: 3,
        old: &r2_grand_architect::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRAVE_SERVITUDE,
        fixed_in: 6,
        old: &r5_grave_servitude::CARD,
    },
    Row {
        card: baylee_core::generated::index::GREATSWORD_OF_TYR,
        fixed_in: 9,
        old: &r8_greatsword_of_tyr::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRIFFIN_CANYON,
        fixed_in: 9,
        old: &r8_griffin_canyon::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRIFFIN_RIDER,
        fixed_in: 6,
        old: &r5_griffin_rider::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRIMGRIN_CORPSE_BORN,
        fixed_in: 3,
        old: &r2_grimgrin_corpse_born::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRINDSTONE,
        fixed_in: 6,
        old: &r5_grindstone::CARD,
    },
    Row {
        card: baylee_core::generated::index::GROWTH_CYCLE,
        fixed_in: 9,
        old: &r8_growth_cycle::CARD,
    },
    Row {
        card: baylee_core::generated::index::GRUUL_CHARM,
        fixed_in: 3,
        old: &r2_gruul_charm::CARD,
    },
    Row {
        card: baylee_core::generated::index::GUARDIAN_ARCHON,
        fixed_in: 10,
        old: &r9_guardian_archon::CARD,
    },
    Row {
        card: baylee_core::generated::index::GUARDIAN_OF_THE_AGES,
        fixed_in: 3,
        old: &r2_guardian_of_the_ages::CARD,
    },
    Row {
        card: baylee_core::generated::index::GUIDELIGHT_PATHMAKER,
        fixed_in: 6,
        old: &r5_guidelight_pathmaker::CARD,
    },
    Row {
        card: baylee_core::generated::index::GUILD_SUMMIT,
        fixed_in: 6,
        old: &r5_guild_summit::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAGRA_DIABOLIST,
        fixed_in: 9,
        old: &r8_hagra_diabolist::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAKIM_LOREWEAVER,
        fixed_in: 6,
        old: &r5_hakim_loreweaver::CARD,
    },
    Row {
        card: baylee_core::generated::index::HALDIR_LORIEN_LIEUTENANT,
        fixed_in: 9,
        old: &r8_haldir_lorien_lieutenant::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAMLET_CAPTAIN,
        fixed_in: 9,
        old: &r8_hamlet_captain::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAND_TO_HAND,
        fixed_in: 1,
        old: &r0_hand_to_hand::CARD,
    },
    Row {
        card: baylee_core::generated::index::HARALD_UNITES_THE_ELVES,
        fixed_in: 9,
        old: &r8_harald_unites_the_elves::CARD,
    },
    Row {
        card: baylee_core::generated::index::HARGILDE_KINDLY_RUNECHANTER,
        fixed_in: 3,
        old: &r2_hargilde_kindly_runechanter::CARD,
    },
    Row {
        card: baylee_core::generated::index::HARMONY_OF_NATURE,
        fixed_in: 6,
        old: &r5_harmony_of_nature::CARD,
    },
    Row {
        card: baylee_core::generated::index::HARRIED_DRONESMITH,
        fixed_in: 1,
        old: &r0_harried_dronesmith::CARD,
    },
    Row {
        card: baylee_core::generated::index::HATE_MIRAGE,
        fixed_in: 6,
        old: &r5_hate_mirage::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAUNTED_ONE,
        fixed_in: 9,
        old: &r8_haunted_one::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAUNTED_SCREEN,
        fixed_in: 10,
        old: &r9_haunted_screen::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAUNTING_APPARITION,
        fixed_in: 1,
        old: &r0_haunting_apparition::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAUNTING_MISERY,
        fixed_in: 6,
        old: &r5_haunting_misery::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAZORET_S_FAVOR,
        fixed_in: 6,
        old: &r5_hazoret_s_favor::CARD,
    },
    Row {
        card: baylee_core::generated::index::HEAD_OF_THE_HUNT,
        fixed_in: 9,
        old: &r8_head_of_the_hunt::CARD,
    },
    Row {
        card: baylee_core::generated::index::HEART_SHAPED_HERB,
        fixed_in: 9,
        old: &r8_heart_shaped_herb::CARD,
    },
    Row {
        card: baylee_core::generated::index::HEARTWOOD_DRYAD,
        fixed_in: 6,
        old: &r5_heartwood_dryad::CARD,
    },
    Row {
        card: baylee_core::generated::index::HEAT_SHIMMER,
        fixed_in: 6,
        old: &r5_heat_shimmer::CARD,
    },
    Row {
        card: baylee_core::generated::index::HEIRLOOM_MIRROR,
        fixed_in: 3,
        old: &r2_heirloom_mirror::CARD,
    },
    Row {
        card: baylee_core::generated::index::HELM_OF_THE_HOST,
        fixed_in: 6,
        old: &r5_helm_of_the_host::CARD,
    },
    Row {
        card: baylee_core::generated::index::HENRY_WU_IN_GEN_GENETICIST,
        fixed_in: 6,
        old: &r5_henry_wu_in_gen_geneticist::CARD,
    },
    Row {
        card: baylee_core::generated::index::HERO_OF_OXID_RIDGE,
        fixed_in: 3,
        old: &r2_hero_of_oxid_ridge::CARD,
    },
    Row {
        card: baylee_core::generated::index::HEROISM,
        fixed_in: 9,
        old: &r8_heroism::CARD,
    },
    Row {
        card: baylee_core::generated::index::HERON_S_GRACE_CHAMPION,
        fixed_in: 9,
        old: &r8_heron_s_grace_champion::CARD,
    },
    Row {
        card: baylee_core::generated::index::HIDDEN_RETREAT,
        fixed_in: 6,
        old: &r5_hidden_retreat::CARD,
    },
    Row {
        card: baylee_core::generated::index::HIGHLAND_BERSERKER,
        fixed_in: 6,
        old: &r5_highland_berserker::CARD,
    },
    Row {
        card: baylee_core::generated::index::HIGHWAY_ROBBERY,
        fixed_in: 3,
        old: &r2_highway_robbery::CARD,
    },
    Row {
        card: baylee_core::generated::index::HIRED_GIANT,
        fixed_in: 6,
        old: &r5_hired_giant::CARD,
    },
    Row {
        card: baylee_core::generated::index::HIRED_GIANT,
        fixed_in: 10,
        old: &r9_hired_giant::CARD,
    },
    Row {
        card: baylee_core::generated::index::HOLY_JUSTICIAR,
        fixed_in: 10,
        old: &r9_holy_justiciar::CARD,
    },
    Row {
        card: baylee_core::generated::index::HOPE_AGAINST_HOPE,
        fixed_in: 10,
        old: &r9_hope_against_hope::CARD,
    },
    Row {
        card: baylee_core::generated::index::HORN_OF_GONDOR,
        fixed_in: 9,
        old: &r8_horn_of_gondor::CARD,
    },
    Row {
        card: baylee_core::generated::index::HOUSE_CARTOGRAPHER,
        fixed_in: 9,
        old: &r8_house_cartographer::CARD,
    },
    Row {
        card: baylee_core::generated::index::HOWL_OF_THE_HUNT,
        fixed_in: 10,
        old: &r9_howl_of_the_hunt::CARD,
    },
    Row {
        card: baylee_core::generated::index::HUATLI_DINOSAUR_KNIGHT,
        fixed_in: 9,
        old: &r8_huatli_dinosaur_knight::CARD,
    },
    Row {
        card: baylee_core::generated::index::HUNGRY_FOR_MORE,
        fixed_in: 1,
        old: &r0_hungry_for_more::CARD,
    },
    Row {
        card: baylee_core::generated::index::HUNGRY_LYNX,
        fixed_in: 9,
        old: &r8_hungry_lynx::CARD,
    },
    Row {
        card: baylee_core::generated::index::HUNTED_GHOUL,
        fixed_in: 10,
        old: &r9_hunted_ghoul::CARD,
    },
    Row {
        card: baylee_core::generated::index::HUNTED_WUMPUS,
        fixed_in: 6,
        old: &r5_hunted_wumpus::CARD,
    },
    Row {
        card: baylee_core::generated::index::HUNTER_SLIVER,
        fixed_in: 6,
        old: &r5_hunter_sliver::CARD,
    },
    Row {
        card: baylee_core::generated::index::IAN_THE_RECKLESS,
        fixed_in: 9,
        old: &r8_ian_the_reckless::CARD,
    },
    Row {
        card: baylee_core::generated::index::ICHTHYOMORPHOSIS,
        fixed_in: 9,
        old: &r8_ichthyomorphosis::CARD,
    },
    Row {
        card: baylee_core::generated::index::IMMOVABLE_ROD,
        fixed_in: 6,
        old: &r5_immovable_rod::CARD,
    },
    Row {
        card: baylee_core::generated::index::IMPERIOUS_PERFECT,
        fixed_in: 9,
        old: &r8_imperious_perfect::CARD,
    },
    Row {
        card: baylee_core::generated::index::IMPROMPTU_RAID,
        fixed_in: 6,
        old: &r5_impromptu_raid::CARD,
    },
    Row {
        card: baylee_core::generated::index::IN_THE_TRENCHES,
        fixed_in: 10,
        old: &r9_in_the_trenches::CARD,
    },
    Row {
        card: baylee_core::generated::index::INALLA_ARCHMAGE_RITUALIST,
        fixed_in: 6,
        old: &r5_inalla_archmage_ritualist::CARD,
    },
    Row {
        card: baylee_core::generated::index::INCANDESCENT_SOULSTOKE,
        fixed_in: 6,
        old: &r5_incandescent_soulstoke::CARD,
    },
    Row {
        card: baylee_core::generated::index::INCREMENTAL_BLIGHT,
        fixed_in: 9,
        old: &r8_incremental_blight::CARD,
    },
    Row {
        card: baylee_core::generated::index::INCREMENTAL_GROWTH,
        fixed_in: 9,
        old: &r8_incremental_growth::CARD,
    },
    Row {
        card: baylee_core::generated::index::INDENTURED_DJINN,
        fixed_in: 6,
        old: &r5_indentured_djinn::CARD,
    },
    Row {
        card: baylee_core::generated::index::INFORMATION_DEALER,
        fixed_in: 6,
        old: &r5_information_dealer::CARD,
    },
    Row {
        card: baylee_core::generated::index::INSIDIOUS_DREAMS,
        fixed_in: 6,
        old: &r5_insidious_dreams::CARD,
    },
    Row {
        card: baylee_core::generated::index::INSPIRIT_FLAGSHIP_VESSEL,
        fixed_in: 9,
        old: &r8_inspirit_flagship_vessel::CARD,
    },
    Row {
        card: baylee_core::generated::index::INTREPID_PALEONTOLOGIST,
        fixed_in: 6,
        old: &r5_intrepid_paleontologist::CARD,
    },
    Row {
        card: baylee_core::generated::index::INTUITION,
        fixed_in: 6,
        old: &r5_intuition::CARD,
    },
    Row {
        card: baylee_core::generated::index::INVASION_OF_SEGOVIA,
        fixed_in: 8,
        old: &r7_invasion_of_segovia::CARD,
    },
    Row {
        card: baylee_core::generated::index::IRAXXA_EMPRESS_OF_MARS,
        fixed_in: 10,
        old: &r9_iraxxa_empress_of_mars::CARD,
    },
    Row {
        card: baylee_core::generated::index::IVORY_GARGOYLE,
        fixed_in: 6,
        old: &r5_ivory_gargoyle::CARD,
    },
    Row {
        card: baylee_core::generated::index::IVORY_MASK,
        fixed_in: 6,
        old: &r5_ivory_mask::CARD,
    },
    Row {
        card: baylee_core::generated::index::IVY_SEER,
        fixed_in: 6,
        old: &r5_ivy_seer::CARD,
    },
    Row {
        card: baylee_core::generated::index::JACE_S_MINDSEEKER,
        fixed_in: 10,
        old: &r9_jace_s_mindseeker::CARD,
    },
    Row {
        card: baylee_core::generated::index::JADDI_LIFESTRIDER,
        fixed_in: 6,
        old: &r5_jaddi_lifestrider::CARD,
    },
    Row {
        card: baylee_core::generated::index::JANDOR_FORTUNED_TRAVELER,
        fixed_in: 6,
        old: &r5_jandor_fortuned_traveler::CARD,
    },
    Row {
        card: baylee_core::generated::index::JASMINE_DRAGON_TEA_SHOP,
        fixed_in: 9,
        old: &r8_jasmine_dragon_tea_shop::CARD,
    },
    Row {
        card: baylee_core::generated::index::JASMINE_SEER,
        fixed_in: 6,
        old: &r5_jasmine_seer::CARD,
    },
    Row {
        card: baylee_core::generated::index::JAXIS_THE_TROUBLEMAKER,
        fixed_in: 6,
        old: &r5_jaxis_the_troublemaker::CARD,
    },
    Row {
        card: baylee_core::generated::index::JESKA_S_WILL,
        fixed_in: 6,
        old: &r5_jeska_s_will::CARD,
    },
    Row {
        card: baylee_core::generated::index::JILT,
        fixed_in: 6,
        old: &r5_jilt::CARD,
    },
    Row {
        card: baylee_core::generated::index::JIRINA_KUDRO,
        fixed_in: 6,
        old: &r5_jirina_kudro::CARD,
    },
    Row {
        card: baylee_core::generated::index::JODAH_THE_UNIFIER,
        fixed_in: 9,
        old: &r8_jodah_the_unifier::CARD,
    },
    Row {
        card: baylee_core::generated::index::JOHAN,
        fixed_in: 6,
        old: &r5_johan::CARD,
    },
    Row {
        card: baylee_core::generated::index::JORAGA_BARD,
        fixed_in: 6,
        old: &r5_joraga_bard::CARD,
    },
    Row {
        card: baylee_core::generated::index::JUNGLE_WAYFINDER,
        fixed_in: 6,
        old: &r5_jungle_wayfinder::CARD,
    },
    Row {
        card: baylee_core::generated::index::JUNKYO_BELL,
        fixed_in: 6,
        old: &r5_junkyo_bell::CARD,
    },
    Row {
        card: baylee_core::generated::index::KALITAS_BLOODCHIEF_OF_GHET,
        fixed_in: 6,
        old: &r5_kalitas_bloodchief_of_ghet::CARD,
    },
    Row {
        card: baylee_core::generated::index::KAMAHL_S_DRUIDIC_VOW,
        fixed_in: 6,
        old: &r5_kamahl_s_druidic_vow::CARD,
    },
    Row {
        card: baylee_core::generated::index::KAMI_OF_INDUSTRY,
        fixed_in: 6,
        old: &r5_kami_of_industry::CARD,
    },
    Row {
        card: baylee_core::generated::index::KARGAN_INTIMIDATOR,
        fixed_in: 10,
        old: &r9_kargan_intimidator::CARD,
    },
    Row {
        card: baylee_core::generated::index::KARVANISTA_LOYAL_LUPARI,
        fixed_in: 9,
        old: &r8_karvanista_loyal_lupari::CARD,
    },
    Row {
        card: baylee_core::generated::index::KATABATIC_WINDS,
        fixed_in: 6,
        old: &r5_katabatic_winds::CARD,
    },
    Row {
        card: baylee_core::generated::index::KAVARON_HARRIER,
        fixed_in: 1,
        old: &r0_kavaron_harrier::CARD,
    },
    Row {
        card: baylee_core::generated::index::KAZUUL_WARLORD,
        fixed_in: 6,
        old: &r5_kazuul_warlord::CARD,
    },
    Row {
        card: baylee_core::generated::index::KEEPER_OF_SECRETS,
        fixed_in: 10,
        old: &r9_keeper_of_secrets::CARD,
    },
    Row {
        card: baylee_core::generated::index::KELDON_FIREBOMBERS,
        fixed_in: 7,
        old: &r6_keldon_firebombers::CARD,
    },
    Row {
        card: baylee_core::generated::index::KELLAN_THE_FAE_BLOODED,
        fixed_in: 9,
        old: &r8_kellan_the_fae_blooded::CARD,
    },
    Row {
        card: baylee_core::generated::index::KENKU_ARTIFICER,
        fixed_in: 8,
        old: &r7_kenku_artificer::CARD,
    },
    Row {
        card: baylee_core::generated::index::KEZZERDRIX,
        fixed_in: 9,
        old: &r8_kezzerdrix::CARD,
    },
    Row {
        card: baylee_core::generated::index::KILLER_INSTINCT,
        fixed_in: 6,
        old: &r5_killer_instinct::CARD,
    },
    Row {
        card: baylee_core::generated::index::KILLIAN_INK_DUELIST,
        fixed_in: 10,
        old: &r9_killian_ink_duelist::CARD,
    },
    Row {
        card: baylee_core::generated::index::KINDRED_CHARGE,
        fixed_in: 6,
        old: &r5_kindred_charge::CARD,
    },
    Row {
        card: baylee_core::generated::index::KISHLA_SKIMMER,
        fixed_in: 3,
        old: &r2_kishla_skimmer::CARD,
    },
    Row {
        card: baylee_core::generated::index::KNIGHT_OF_THE_MISTS,
        fixed_in: 9,
        old: &r8_knight_of_the_mists::CARD,
    },
    Row {
        card: baylee_core::generated::index::KONA_RESCUE_BEASTIE,
        fixed_in: 9,
        old: &r8_kona_rescue_beastie::CARD,
    },
    Row {
        card: baylee_core::generated::index::KONSTRARI_CHARM,
        fixed_in: 8,
        old: &r7_konstrari_charm::CARD,
    },
    Row {
        card: baylee_core::generated::index::KOZILEK_THE_GREAT_DISTORTION,
        fixed_in: 9,
        old: &r8_kozilek_the_great_distortion::CARD,
    },
    Row {
        card: baylee_core::generated::index::KRAKEN_OF_THE_STRAITS,
        fixed_in: 9,
        old: &r8_kraken_of_the_straits::CARD,
    },
    Row {
        card: baylee_core::generated::index::KRANG_SHREDDER,
        fixed_in: 9,
        old: &r8_krang_shredder::CARD,
    },
    Row {
        card: baylee_core::generated::index::KROVIKAN_ELEMENTALIST,
        fixed_in: 6,
        old: &r5_krovikan_elementalist::CARD,
    },
    Row {
        card: baylee_core::generated::index::KROVIKAN_VAMPIRE,
        fixed_in: 6,
        old: &r5_krovikan_vampire::CARD,
    },
    Row {
        card: baylee_core::generated::index::KUMENA_S_SPEAKER,
        fixed_in: 9,
        old: &r8_kumena_s_speaker::CARD,
    },
    Row {
        card: baylee_core::generated::index::L_RELL_FIERCE_VISIONARY,
        fixed_in: 1,
        old: &r0_l_rell_fierce_visionary::CARD,
    },
    Row {
        card: baylee_core::generated::index::LAGOMOS_HAND_OF_HATRED,
        fixed_in: 1,
        old: &r0_lagomos_hand_of_hatred::CARD,
    },
    Row {
        card: baylee_core::generated::index::LAVAMANCER_S_SKILL,
        fixed_in: 10,
        old: &r9_lavamancer_s_skill::CARD,
    },
    Row {
        card: baylee_core::generated::index::LEDEV_CHAMPION,
        fixed_in: 6,
        old: &r5_ledev_champion::CARD,
    },
    Row {
        card: baylee_core::generated::index::LEECHING_LICID,
        fixed_in: 6,
        old: &r5_leeching_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::LEGION_LIEUTENANT,
        fixed_in: 9,
        old: &r8_legion_lieutenant::CARD,
    },
    Row {
        card: baylee_core::generated::index::LIGHTNING_REFLEXES,
        fixed_in: 6,
        old: &r5_lightning_reflexes::CARD,
    },
    Row {
        card: baylee_core::generated::index::LIGHTWHEEL_ENHANCEMENTS,
        fixed_in: 9,
        old: &r8_lightwheel_enhancements::CARD,
    },
    Row {
        card: baylee_core::generated::index::LIM_DUL_S_VAULT,
        fixed_in: 6,
        old: &r5_lim_dul_s_vault::CARD,
    },
    Row {
        card: baylee_core::generated::index::LIMITED_RESOURCES,
        fixed_in: 7,
        old: &r6_limited_resources::CARD,
    },
    Row {
        card: baylee_core::generated::index::LION_SASH,
        fixed_in: 3,
        old: &r2_lion_sash::CARD,
    },
    Row {
        card: baylee_core::generated::index::LIVING_WISH,
        fixed_in: 6,
        old: &r5_living_wish::CARD,
    },
    Row {
        card: baylee_core::generated::index::LOCHMERE_SERPENT,
        fixed_in: 3,
        old: &r2_lochmere_serpent::CARD,
    },
    Row {
        card: baylee_core::generated::index::LONGHORN_FIREBEAST,
        fixed_in: 6,
        old: &r5_longhorn_firebeast::CARD,
    },
    Row {
        card: baylee_core::generated::index::LORD_OF_THE_NAZGUL,
        fixed_in: 9,
        old: &r8_lord_of_the_nazgul::CARD,
    },
    Row {
        card: baylee_core::generated::index::LORD_OF_TRESSERHORN,
        fixed_in: 9,
        old: &r8_lord_of_tresserhorn::CARD,
    },
    Row {
        card: baylee_core::generated::index::LOSSARNACH_CAPTAIN,
        fixed_in: 9,
        old: &r8_lossarnach_captain::CARD,
    },
    Row {
        card: baylee_core::generated::index::LOTUS_FIELD,
        fixed_in: 9,
        old: &r8_lotus_field::CARD,
    },
    Row {
        card: baylee_core::generated::index::LOVE_SONG_OF_NIGHT_AND_DAY,
        fixed_in: 1,
        old: &r0_love_song_of_night_and_day::CARD,
    },
    Row {
        card: baylee_core::generated::index::LOWLAND_OAF,
        fixed_in: 6,
        old: &r5_lowland_oaf::CARD,
    },
    Row {
        card: baylee_core::generated::index::LURKING_EVIL,
        fixed_in: 6,
        old: &r5_lurking_evil::CARD,
    },
    Row {
        card: baylee_core::generated::index::MABEL_HEIR_TO_CRAGFLAME,
        fixed_in: 9,
        old: &r8_mabel_heir_to_cragflame::CARD,
    },
    Row {
        card: baylee_core::generated::index::MACH_1_SWOOPING_SCOUNDREL,
        fixed_in: 6,
        old: &r5_mach_1_swooping_scoundrel::CARD,
    },
    Row {
        card: baylee_core::generated::index::MACHINE_GOD_S_EFFIGY,
        fixed_in: 9,
        old: &r8_machine_god_s_effigy::CARD,
    },
    Row {
        card: baylee_core::generated::index::MAGMATIC_CHASM,
        fixed_in: 3,
        old: &r2_magmatic_chasm::CARD,
    },
    Row {
        card: baylee_core::generated::index::MANA_CHARGED_DRAGON,
        fixed_in: 9,
        old: &r8_mana_charged_dragon::CARD,
    },
    Row {
        card: baylee_core::generated::index::MANGARA_S_BLESSING,
        fixed_in: 1,
        old: &r0_mangara_s_blessing::CARD,
    },
    Row {
        card: baylee_core::generated::index::MARAUDING_RAPTOR,
        fixed_in: 9,
        old: &r8_marauding_raptor::CARD,
    },
    Row {
        card: baylee_core::generated::index::MARSHAL_OF_ZHALFIR,
        fixed_in: 9,
        old: &r8_marshal_of_zhalfir::CARD,
    },
    Row {
        card: baylee_core::generated::index::MARSHALING_THE_TROOPS,
        fixed_in: 6,
        old: &r5_marshaling_the_troops::CARD,
    },
    Row {
        card: baylee_core::generated::index::MARTHA_JONES,
        fixed_in: 6,
        old: &r5_martha_jones::CARD,
    },
    Row {
        card: baylee_core::generated::index::MASK_OF_THE_MIMIC,
        fixed_in: 1,
        old: &r0_mask_of_the_mimic::CARD,
    },
    Row {
        card: baylee_core::generated::index::MASTER_SPLICER,
        fixed_in: 9,
        old: &r8_master_splicer::CARD,
    },
    Row {
        card: baylee_core::generated::index::MEDDLE,
        fixed_in: 6,
        old: &r5_meddle::CARD,
    },
    Row {
        card: baylee_core::generated::index::MEMORICIDE,
        fixed_in: 9,
        old: &r8_memoricide::CARD,
    },
    Row {
        card: baylee_core::generated::index::MEMORY_WORM,
        fixed_in: 3,
        old: &r2_memory_worm::CARD,
    },
    Row {
        card: baylee_core::generated::index::MEMORY_WORM,
        fixed_in: 10,
        old: &r9_memory_worm::CARD,
    },
    Row {
        card: baylee_core::generated::index::MERFOLK_MISTBINDER,
        fixed_in: 9,
        old: &r8_merfolk_mistbinder::CARD,
    },
    Row {
        card: baylee_core::generated::index::MESMERIC_FIEND,
        fixed_in: 3,
        old: &r2_mesmeric_fiend::CARD,
    },
    Row {
        card: baylee_core::generated::index::METALWORKER,
        fixed_in: 6,
        old: &r5_metalworker::CARD,
    },
    Row {
        card: baylee_core::generated::index::MILD_MANNERED_LIBRARIAN,
        fixed_in: 10,
        old: &r9_mild_mannered_librarian::CARD,
    },
    Row {
        card: baylee_core::generated::index::MILLIKIN,
        fixed_in: 6,
        old: &r5_millikin::CARD,
    },
    Row {
        card: baylee_core::generated::index::MINAS_TIRITH_GARRISON,
        fixed_in: 6,
        old: &r5_minas_tirith_garrison::CARD,
    },
    Row {
        card: baylee_core::generated::index::MIND_MAGGOTS,
        fixed_in: 6,
        old: &r5_mind_maggots::CARD,
    },
    Row {
        card: baylee_core::generated::index::MINDBLADE_RENDER,
        fixed_in: 10,
        old: &r9_mindblade_render::CARD,
    },
    Row {
        card: baylee_core::generated::index::MINDCULLING,
        fixed_in: 9,
        old: &r8_mindculling::CARD,
    },
    Row {
        card: baylee_core::generated::index::MINION_REFLECTOR,
        fixed_in: 6,
        old: &r5_minion_reflector::CARD,
    },
    Row {
        card: baylee_core::generated::index::MIRKWOOD_TRAPPER,
        fixed_in: 3,
        old: &r2_mirkwood_trapper::CARD,
    },
    Row {
        card: baylee_core::generated::index::MIRROR_MARCH,
        fixed_in: 6,
        old: &r5_mirror_march::CARD,
    },
    Row {
        card: baylee_core::generated::index::MISCHIEVOUS_QUANAR,
        fixed_in: 6,
        old: &r5_mischievous_quanar::CARD,
    },
    Row {
        card: baylee_core::generated::index::MISERY_CHARM,
        fixed_in: 9,
        old: &r8_misery_charm::CARD,
    },
    Row {
        card: baylee_core::generated::index::MISHRA_EMINENT_ONE,
        fixed_in: 9,
        old: &r8_mishra_eminent_one::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOLTEN_ECHOES,
        fixed_in: 6,
        old: &r5_molten_echoes::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOMENT_OF_SILENCE,
        fixed_in: 6,
        old: &r5_moment_of_silence::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOMO_S_HEIST,
        fixed_in: 6,
        old: &r5_momo_s_heist::CARD,
    },
    Row {
        card: baylee_core::generated::index::MONSTROSITY_OF_THE_LAKE,
        fixed_in: 9,
        old: &r8_monstrosity_of_the_lake::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOONMIST,
        fixed_in: 9,
        old: &r8_moonmist::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOONSTONE_HARBINGER,
        fixed_in: 6,
        old: &r5_moonstone_harbinger::CARD,
    },
    Row {
        card: baylee_core::generated::index::MORDANT_DRAGON,
        fixed_in: 9,
        old: &r8_mordant_dragon::CARD,
    },
    Row {
        card: baylee_core::generated::index::MORDOR_TREBUCHET,
        fixed_in: 1,
        old: &r0_mordor_trebuchet::CARD,
    },
    Row {
        card: baylee_core::generated::index::MORTUARY_MIRE,
        fixed_in: 9,
        old: &r8_mortuary_mire::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOST_DECREPIT_OLD_BIRD,
        fixed_in: 9,
        old: &r8_most_decrepit_old_bird::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOURNWILLOW,
        fixed_in: 3,
        old: &r2_mournwillow::CARD,
    },
    Row {
        card: baylee_core::generated::index::MOXITE_REFINERY,
        fixed_in: 9,
        old: &r8_moxite_refinery::CARD,
    },
    Row {
        card: baylee_core::generated::index::MS_MARVEL_KAMALA_KHAN,
        fixed_in: 9,
        old: &r8_ms_marvel_kamala_khan::CARD,
    },
    Row {
        card: baylee_core::generated::index::MUNDUNGU,
        fixed_in: 6,
        old: &r5_mundungu::CARD,
    },
    Row {
        card: baylee_core::generated::index::MURDEROUS_BETRAYAL,
        fixed_in: 6,
        old: &r5_murderous_betrayal::CARD,
    },
    Row {
        card: baylee_core::generated::index::MWONVULI_OOZE,
        fixed_in: 6,
        old: &r5_mwonvuli_ooze::CARD,
    },
    Row {
        card: baylee_core::generated::index::MYR_RESERVOIR,
        fixed_in: 3,
        old: &r2_myr_reservoir::CARD,
    },
    Row {
        card: baylee_core::generated::index::MYRIAD_CONSTRUCT,
        fixed_in: 9,
        old: &r8_myriad_construct::CARD,
    },
    Row {
        card: baylee_core::generated::index::MYSTIC_SANCTUARY,
        fixed_in: 9,
        old: &r8_mystic_sanctuary::CARD,
    },
    Row {
        card: baylee_core::generated::index::MYSTIC_VEIL,
        fixed_in: 6,
        old: &r5_mystic_veil::CARD,
    },
    Row {
        card: baylee_core::generated::index::MYTH_REALIZED,
        fixed_in: 10,
        old: &r9_myth_realized::CARD,
    },
    Row {
        card: baylee_core::generated::index::NANTUKO_SHRINE,
        fixed_in: 6,
        old: &r5_nantuko_shrine::CARD,
    },
    Row {
        card: baylee_core::generated::index::NAZGUL,
        fixed_in: 9,
        old: &r8_nazgul::CARD,
    },
    Row {
        card: baylee_core::generated::index::NECROMANCY,
        fixed_in: 6,
        old: &r5_necromancy::CARD,
    },
    Row {
        card: baylee_core::generated::index::NEMATA_PRIMEVAL_WARDEN,
        fixed_in: 9,
        old: &r8_nemata_primeval_warden::CARD,
    },
    Row {
        card: baylee_core::generated::index::NESTING_GROUNDS,
        fixed_in: 9,
        old: &r8_nesting_grounds::CARD,
    },
    Row {
        card: baylee_core::generated::index::NETTLING_NUISANCE,
        fixed_in: 9,
        old: &r8_nettling_nuisance::CARD,
    },
    Row {
        card: baylee_core::generated::index::NEW_FRONTIERS,
        fixed_in: 6,
        old: &r5_new_frontiers::CARD,
    },
    Row {
        card: baylee_core::generated::index::NEW_WAY_FORWARD,
        fixed_in: 9,
        old: &r8_new_way_forward::CARD,
    },
    Row {
        card: baylee_core::generated::index::NIAMBI_FAITHFUL_HEALER,
        fixed_in: 6,
        old: &r5_niambi_faithful_healer::CARD,
    },
    Row {
        card: baylee_core::generated::index::NICO_MINORU_RUNAWAY,
        fixed_in: 10,
        old: &r9_nico_minoru_runaway::CARD,
    },
    Row {
        card: baylee_core::generated::index::NIGHTSHADE_SEER,
        fixed_in: 6,
        old: &r5_nightshade_seer::CARD,
    },
    Row {
        card: baylee_core::generated::index::NOBLE_BENEFACTOR,
        fixed_in: 6,
        old: &r5_noble_benefactor::CARD,
    },
    Row {
        card: baylee_core::generated::index::NORI_TELLER_OF_TALES,
        fixed_in: 8,
        old: &r7_nori_teller_of_tales::CARD,
    },
    Row {
        card: baylee_core::generated::index::NOT_DEAD_AFTER_ALL,
        fixed_in: 3,
        old: &r2_not_dead_after_all::CARD,
    },
    Row {
        card: baylee_core::generated::index::NOT_DEAD_AFTER_ALL,
        fixed_in: 6,
        old: &r5_not_dead_after_all::CARD,
    },
    Row {
        card: baylee_core::generated::index::NULLSTONE_GARGOYLE,
        fixed_in: 9,
        old: &r8_nullstone_gargoyle::CARD,
    },
    Row {
        card: baylee_core::generated::index::NURTURING_LICID,
        fixed_in: 6,
        old: &r5_nurturing_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::NURTURING_PIXIE,
        fixed_in: 1,
        old: &r0_nurturing_pixie::CARD,
    },
    Row {
        card: baylee_core::generated::index::NUT_COLLECTOR,
        fixed_in: 9,
        old: &r8_nut_collector::CARD,
    },
    Row {
        card: baylee_core::generated::index::OATH_OF_LIEGES,
        fixed_in: 6,
        old: &r5_oath_of_lieges::CARD,
    },
    Row {
        card: baylee_core::generated::index::OGRE_MARAUDER,
        fixed_in: 6,
        old: &r5_ogre_marauder::CARD,
    },
    Row {
        card: baylee_core::generated::index::OGRE_SLUMLORD,
        fixed_in: 9,
        old: &r8_ogre_slumlord::CARD,
    },
    Row {
        card: baylee_core::generated::index::OLD_GROWTH_DRYADS,
        fixed_in: 6,
        old: &r5_old_growth_dryads::CARD,
    },
    Row {
        card: baylee_core::generated::index::OLD_THRUSH,
        fixed_in: 6,
        old: &r5_old_thrush::CARD,
    },
    Row {
        card: baylee_core::generated::index::OLIVIA_VOLDAREN,
        fixed_in: 3,
        old: &r2_olivia_voldaren::CARD,
    },
    Row {
        card: baylee_core::generated::index::OLIVIA_VOLDAREN,
        fixed_in: 9,
        old: &r8_olivia_voldaren::CARD,
    },
    Row {
        card: baylee_core::generated::index::ONE_WITH_NATURE,
        fixed_in: 6,
        old: &r5_one_with_nature::CARD,
    },
    Row {
        card: baylee_core::generated::index::ONE_WITH_THE_STARS,
        fixed_in: 9,
        old: &r8_one_with_the_stars::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORACLE_OF_TRAGEDY,
        fixed_in: 3,
        old: &r2_oracle_of_tragedy::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORB_OF_DRAGONKIND,
        fixed_in: 3,
        old: &r2_orb_of_dragonkind::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORCHARD_WARDEN,
        fixed_in: 6,
        old: &r5_orchard_warden::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORIGIN_OF_THE_AVENGERS,
        fixed_in: 6,
        old: &r5_origin_of_the_avengers::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORIGIN_OF_THE_HIDDEN_ONES,
        fixed_in: 9,
        old: &r8_origin_of_the_hidden_ones::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORPHANS_OF_THE_WHEAT,
        fixed_in: 6,
        old: &r5_orphans_of_the_wheat::CARD,
    },
    Row {
        card: baylee_core::generated::index::ORTHION_HERO_OF_LAVABRINK,
        fixed_in: 6,
        old: &r5_orthion_hero_of_lavabrink::CARD,
    },
    Row {
        card: baylee_core::generated::index::OSGOOD_OPERATION_DOUBLE,
        fixed_in: 10,
        old: &r9_osgood_operation_double::CARD,
    },
    Row {
        card: baylee_core::generated::index::OTEPEC_HUNTMASTER,
        fixed_in: 9,
        old: &r8_otepec_huntmaster::CARD,
    },
    Row {
        card: baylee_core::generated::index::OUPHE_VANDALS,
        fixed_in: 9,
        old: &r8_ouphe_vandals::CARD,
    },
    Row {
        card: baylee_core::generated::index::OVERBURDEN,
        fixed_in: 6,
        old: &r5_overburden::CARD,
    },
    Row {
        card: baylee_core::generated::index::OVERGROWTH_ELEMENTAL,
        fixed_in: 10,
        old: &r9_overgrowth_elemental::CARD,
    },
    Row {
        card: baylee_core::generated::index::PACK_HUNT,
        fixed_in: 6,
        old: &r5_pack_hunt::CARD,
    },
    Row {
        card: baylee_core::generated::index::PADEEM_CONSUL_OF_INNOVATION,
        fixed_in: 9,
        old: &r8_padeem_consul_of_innovation::CARD,
    },
    Row {
        card: baylee_core::generated::index::PAINFUL_MEMORIES,
        fixed_in: 6,
        old: &r5_painful_memories::CARD,
    },
    Row {
        card: baylee_core::generated::index::PALANI_S_HATCHER,
        fixed_in: 9,
        old: &r8_palani_s_hatcher::CARD,
    },
    Row {
        card: baylee_core::generated::index::PALLIMUD,
        fixed_in: 1,
        old: &r0_pallimud::CARD,
    },
    Row {
        card: baylee_core::generated::index::PARAPET,
        fixed_in: 6,
        old: &r5_parapet::CARD,
    },
    Row {
        card: baylee_core::generated::index::PARDIC_MINER,
        fixed_in: 6,
        old: &r5_pardic_miner::CARD,
    },
    Row {
        card: baylee_core::generated::index::PATH_TO_REDEMPTION,
        fixed_in: 6,
        old: &r5_path_to_redemption::CARD,
    },
    Row {
        card: baylee_core::generated::index::PEDANTIC_LEARNING,
        fixed_in: 6,
        old: &r5_pedantic_learning::CARD,
    },
    Row {
        card: baylee_core::generated::index::PENDRELL_FLUX,
        fixed_in: 6,
        old: &r5_pendrell_flux::CARD,
    },
    Row {
        card: baylee_core::generated::index::PERPETUAL_TIMEPIECE,
        fixed_in: 3,
        old: &r2_perpetual_timepiece::CARD,
    },
    Row {
        card: baylee_core::generated::index::PHANTOM_WINGS,
        fixed_in: 6,
        old: &r5_phantom_wings::CARD,
    },
    Row {
        card: baylee_core::generated::index::PHOTON_LADY_OF_LIGHT,
        fixed_in: 9,
        old: &r8_photon_lady_of_light::CARD,
    },
    Row {
        card: baylee_core::generated::index::PHYREXIAN_SPLICER,
        fixed_in: 6,
        old: &r5_phyrexian_splicer::CARD,
    },
    Row {
        card: baylee_core::generated::index::PIRATE_S_CUTLASS,
        fixed_in: 9,
        old: &r8_pirate_s_cutlass::CARD,
    },
    Row {
        card: baylee_core::generated::index::PLANAR_VOID,
        fixed_in: 6,
        old: &r5_planar_void::CARD,
    },
    Row {
        card: baylee_core::generated::index::PLANEBOUND_ACCOMPLICE,
        fixed_in: 6,
        old: &r5_planebound_accomplice::CARD,
    },
    Row {
        card: baylee_core::generated::index::PLANETARY_ANNIHILATION,
        fixed_in: 7,
        old: &r6_planetary_annihilation::CARD,
    },
    Row {
        card: baylee_core::generated::index::PLARGG_DEAN_OF_CHAOS,
        fixed_in: 6,
        old: &r5_plargg_dean_of_chaos::CARD,
    },
    Row {
        card: baylee_core::generated::index::POLUKRANOS_UNCHAINED,
        fixed_in: 9,
        old: &r8_polukranos_unchained::CARD,
    },
    Row {
        card: baylee_core::generated::index::PORT_INSPECTOR,
        fixed_in: 6,
        old: &r5_port_inspector::CARD,
    },
    Row {
        card: baylee_core::generated::index::POSSESSED_GOAT,
        fixed_in: 10,
        old: &r9_possessed_goat::CARD,
    },
    Row {
        card: baylee_core::generated::index::POWERBALANCE,
        fixed_in: 6,
        old: &r5_powerbalance::CARD,
    },
    Row {
        card: baylee_core::generated::index::POXWALKERS,
        fixed_in: 10,
        old: &r9_poxwalkers::CARD,
    },
    Row {
        card: baylee_core::generated::index::PRICE_OF_FREEDOM,
        fixed_in: 6,
        old: &r5_price_of_freedom::CARD,
    },
    Row {
        card: baylee_core::generated::index::PRIEST_OF_THE_WAKENING_SUN,
        fixed_in: 6,
        old: &r5_priest_of_the_wakening_sun::CARD,
    },
    Row {
        card: baylee_core::generated::index::PRIMEVAL_TITAN,
        fixed_in: 6,
        old: &r5_primeval_titan::CARD,
    },
    Row {
        card: baylee_core::generated::index::PRIMITIVE_ETCHINGS,
        fixed_in: 5,
        old: &r4_primitive_etchings::CARD,
    },
    Row {
        card: baylee_core::generated::index::PRINCESS_IRULAN_CORRINO,
        fixed_in: 1,
        old: &r0_princess_irulan_corrino::CARD,
    },
    Row {
        card: baylee_core::generated::index::PROMISE_OF_TOMORROW,
        fixed_in: 9,
        old: &r8_promise_of_tomorrow::CARD,
    },
    Row {
        card: baylee_core::generated::index::PROPHECY,
        fixed_in: 6,
        old: &r5_prophecy::CARD,
    },
    Row {
        card: baylee_core::generated::index::PROVOKE,
        fixed_in: 9,
        old: &r8_provoke::CARD,
    },
    Row {
        card: baylee_core::generated::index::PSIONIC_SLIVER,
        fixed_in: 6,
        old: &r5_psionic_sliver::CARD,
    },
    Row {
        card: baylee_core::generated::index::PSYCHIC_SPEAR,
        fixed_in: 9,
        old: &r8_psychic_spear::CARD,
    },
    Row {
        card: baylee_core::generated::index::PSYCHIC_SYMBIONT,
        fixed_in: 9,
        old: &r8_psychic_symbiont::CARD,
    },
    Row {
        card: baylee_core::generated::index::PULSE_OF_LLANOWAR,
        fixed_in: 6,
        old: &r5_pulse_of_llanowar::CARD,
    },
    Row {
        card: baylee_core::generated::index::PURGATORY,
        fixed_in: 9,
        old: &r8_purgatory::CARD,
    },
    Row {
        card: baylee_core::generated::index::PURPHOROS_BRONZE_BLOODED,
        fixed_in: 6,
        old: &r5_purphoros_bronze_blooded::CARD,
    },
    Row {
        card: baylee_core::generated::index::PURPHOROS_S_INTERVENTION,
        fixed_in: 1,
        old: &r0_purphoros_s_intervention::CARD,
    },
    Row {
        card: baylee_core::generated::index::PURSUIT_OF_KNOWLEDGE,
        fixed_in: 6,
        old: &r5_pursuit_of_knowledge::CARD,
    },
    Row {
        card: baylee_core::generated::index::PYROPHOBIA,
        fixed_in: 3,
        old: &r2_pyrophobia::CARD,
    },
    Row {
        card: baylee_core::generated::index::PYROPHOBIA,
        fixed_in: 9,
        old: &r8_pyrophobia::CARD,
    },
    Row {
        card: baylee_core::generated::index::QUAKEBRINGER,
        fixed_in: 9,
        old: &r8_quakebringer::CARD,
    },
    Row {
        card: baylee_core::generated::index::QUASH,
        fixed_in: 6,
        old: &r5_quash::CARD,
    },
    Row {
        card: baylee_core::generated::index::QUESTING_PHELDDAGRIF,
        fixed_in: 9,
        old: &r8_questing_phelddagrif::CARD,
    },
    Row {
        card: baylee_core::generated::index::QUICKSILVER_DRAGON,
        fixed_in: 6,
        old: &r5_quicksilver_dragon::CARD,
    },
    Row {
        card: baylee_core::generated::index::QUIRION_DRUID,
        fixed_in: 9,
        old: &r8_quirion_druid::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAIDERS_SPOILS,
        fixed_in: 9,
        old: &r8_raiders_spoils::CARD,
    },
    Row {
        card: baylee_core::generated::index::RANGER_CAPTAIN_OF_EOS,
        fixed_in: 6,
        old: &r5_ranger_captain_of_eos::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAPID_DECAY,
        fixed_in: 6,
        old: &r5_rapid_decay::CARD,
    },
    Row {
        card: baylee_core::generated::index::RATADRABIK_OF_URBORG,
        fixed_in: 6,
        old: &r5_ratadrabik_of_urborg::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAVEN_CLAN_WAR_AXE,
        fixed_in: 6,
        old: &r5_raven_clan_war_axe::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAVEN_S_RUN,
        fixed_in: 9,
        old: &r8_raven_s_run::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAVENOUS_DEMON,
        fixed_in: 9,
        old: &r8_ravenous_demon::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAZIA_BOROS_ARCHANGEL,
        fixed_in: 3,
        old: &r2_razia_boros_archangel::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAZIA_S_PURIFICATION,
        fixed_in: 7,
        old: &r6_razia_s_purification::CARD,
    },
    Row {
        card: baylee_core::generated::index::REALITY_SCRAMBLE,
        fixed_in: 3,
        old: &r2_reality_scramble::CARD,
    },
    Row {
        card: baylee_core::generated::index::REBELLIOUS_CAPTIVES,
        fixed_in: 9,
        old: &r8_rebellious_captives::CARD,
    },
    Row {
        card: baylee_core::generated::index::RECANTATION,
        fixed_in: 6,
        old: &r5_recantation::CARD,
    },
    Row {
        card: baylee_core::generated::index::RECRUITER_OF_THE_GUARD,
        fixed_in: 6,
        old: &r5_recruiter_of_the_guard::CARD,
    },
    Row {
        card: baylee_core::generated::index::RECYCLE,
        fixed_in: 6,
        old: &r5_recycle::CARD,
    },
    Row {
        card: baylee_core::generated::index::RED_GUARDIAN_SUPER_SOLDIER,
        fixed_in: 9,
        old: &r8_red_guardian_super_soldier::CARD,
    },
    Row {
        card: baylee_core::generated::index::REDCAP_MELEE,
        fixed_in: 6,
        old: &r5_redcap_melee::CARD,
    },
    Row {
        card: baylee_core::generated::index::REDEEM,
        fixed_in: 6,
        old: &r5_redeem::CARD,
    },
    Row {
        card: baylee_core::generated::index::REGAL_IMPERIOSAUR,
        fixed_in: 9,
        old: &r8_regal_imperiosaur::CARD,
    },
    Row {
        card: baylee_core::generated::index::REGISAUR_ALPHA,
        fixed_in: 9,
        old: &r8_regisaur_alpha::CARD,
    },
    Row {
        card: baylee_core::generated::index::REIDANE_GOD_OF_THE_WORTHY,
        fixed_in: 9,
        old: &r8_reidane_god_of_the_worthy::CARD,
    },
    Row {
        card: baylee_core::generated::index::RELENTLESS_ASSAULT,
        fixed_in: 1,
        old: &r0_relentless_assault::CARD,
    },
    Row {
        card: baylee_core::generated::index::RELIC_WARD,
        fixed_in: 6,
        old: &r5_relic_ward::CARD,
    },
    Row {
        card: baylee_core::generated::index::RELUCTANT_ROLE_MODEL,
        fixed_in: 9,
        old: &r8_reluctant_role_model::CARD,
    },
    Row {
        card: baylee_core::generated::index::REND_SPIRIT,
        fixed_in: 9,
        old: &r8_rend_spirit::CARD,
    },
    Row {
        card: baylee_core::generated::index::RENEWING_TOUCH,
        fixed_in: 3,
        old: &r2_renewing_touch::CARD,
    },
    Row {
        card: baylee_core::generated::index::RENOWNED_WEAPONSMITH,
        fixed_in: 3,
        old: &r2_renowned_weaponsmith::CARD,
    },
    Row {
        card: baylee_core::generated::index::REPLENISH,
        fixed_in: 5,
        old: &r4_replenish::CARD,
    },
    Row {
        card: baylee_core::generated::index::REPOPULATE,
        fixed_in: 6,
        old: &r5_repopulate::CARD,
    },
    Row {
        card: baylee_core::generated::index::REPROCESS,
        fixed_in: 6,
        old: &r5_reprocess::CARD,
    },
    Row {
        card: baylee_core::generated::index::RESCUE_RETRIEVER,
        fixed_in: 9,
        old: &r8_rescue_retriever::CARD,
    },
    Row {
        card: baylee_core::generated::index::RESTORATION_ANGEL,
        fixed_in: 9,
        old: &r8_restoration_angel::CARD,
    },
    Row {
        card: baylee_core::generated::index::RESTORE_THE_PEACE,
        fixed_in: 9,
        old: &r8_restore_the_peace::CARD,
    },
    Row {
        card: baylee_core::generated::index::REVELATION_OF_POWER,
        fixed_in: 9,
        old: &r8_revelation_of_power::CARD,
    },
    Row {
        card: baylee_core::generated::index::REVEREND_MOTHER_JESSICA,
        fixed_in: 9,
        old: &r8_reverend_mother_jessica::CARD,
    },
    Row {
        card: baylee_core::generated::index::REVERENT_SILENCE,
        fixed_in: 6,
        old: &r5_reverent_silence::CARD,
    },
    Row {
        card: baylee_core::generated::index::REVIVING_VAPORS,
        fixed_in: 6,
        old: &r5_reviving_vapors::CARD,
    },
    Row {
        card: baylee_core::generated::index::REWARD_THE_FAITHFUL,
        fixed_in: 6,
        old: &r5_reward_the_faithful::CARD,
    },
    Row {
        card: baylee_core::generated::index::RHOX,
        fixed_in: 1,
        old: &r0_rhox::CARD,
    },
    Row {
        card: baylee_core::generated::index::RIDE_THE_AVALANCHE,
        fixed_in: 9,
        old: &r8_ride_the_avalanche::CARD,
    },
    Row {
        card: baylee_core::generated::index::RIONYA_FIRE_DANCER,
        fixed_in: 6,
        old: &r5_rionya_fire_dancer::CARD,
    },
    Row {
        card: baylee_core::generated::index::RIVAZ_OF_THE_CLAW,
        fixed_in: 6,
        old: &r5_rivaz_of_the_claw::CARD,
    },
    Row {
        card: baylee_core::generated::index::ROHGAHH_KHER_KEEP_OVERLORD,
        fixed_in: 9,
        old: &r8_rohgahh_kher_keep_overlord::CARD,
    },
    Row {
        card: baylee_core::generated::index::ROOTWATER_THIEF,
        fixed_in: 6,
        old: &r5_rootwater_thief::CARD,
    },
    Row {
        card: baylee_core::generated::index::ROOTWISE_SURVIVOR,
        fixed_in: 9,
        old: &r8_rootwise_survivor::CARD,
    },
    Row {
        card: baylee_core::generated::index::ROWAN_S_STALWARTS,
        fixed_in: 6,
        old: &r5_rowan_s_stalwarts::CARD,
    },
    Row {
        card: baylee_core::generated::index::ROWEN,
        fixed_in: 5,
        old: &r4_rowen::CARD,
    },
    Row {
        card: baylee_core::generated::index::RUINOUS_INTRUSION,
        fixed_in: 9,
        old: &r8_ruinous_intrusion::CARD,
    },
    Row {
        card: baylee_core::generated::index::RULIK_MONS_WARREN_CHIEF,
        fixed_in: 9,
        old: &r8_rulik_mons_warren_chief::CARD,
    },
    Row {
        card: baylee_core::generated::index::RUMBLING_CRESCENDO,
        fixed_in: 6,
        old: &r5_rumbling_crescendo::CARD,
    },
    Row {
        card: baylee_core::generated::index::RUNEFORGE_CHAMPION,
        fixed_in: 6,
        old: &r5_runeforge_champion::CARD,
    },
    Row {
        card: baylee_core::generated::index::RUTHLESS_INVASION,
        fixed_in: 3,
        old: &r2_ruthless_invasion::CARD,
    },
    Row {
        card: baylee_core::generated::index::RYSORIAN_BADGER,
        fixed_in: 1,
        old: &r0_rysorian_badger::CARD,
    },
    Row {
        card: baylee_core::generated::index::SACRED_GUIDE,
        fixed_in: 6,
        old: &r5_sacred_guide::CARD,
    },
    Row {
        card: baylee_core::generated::index::SAGE_OF_THE_FALLS,
        fixed_in: 6,
        old: &r5_sage_of_the_falls::CARD,
    },
    Row {
        card: baylee_core::generated::index::SAHEELI_RAI,
        fixed_in: 6,
        old: &r5_saheeli_rai::CARD,
    },
    Row {
        card: baylee_core::generated::index::SAHEELI_THE_SUN_S_BRILLIANCE,
        fixed_in: 6,
        old: &r5_saheeli_the_sun_s_brilliance::CARD,
    },
    Row {
        card: baylee_core::generated::index::SALT_ROAD_SKIRMISH,
        fixed_in: 1,
        old: &r0_salt_road_skirmish::CARD,
    },
    Row {
        card: baylee_core::generated::index::SALT_VAMPIRE,
        fixed_in: 9,
        old: &r8_salt_vampire::CARD,
    },
    Row {
        card: baylee_core::generated::index::SANCTUARY_LOCKDOWN,
        fixed_in: 9,
        old: &r8_sanctuary_lockdown::CARD,
    },
    Row {
        card: baylee_core::generated::index::SANCTUM_OF_ALL,
        fixed_in: 6,
        old: &r5_sanctum_of_all::CARD,
    },
    Row {
        card: baylee_core::generated::index::SANCTUM_SEEKER,
        fixed_in: 10,
        old: &r9_sanctum_seeker::CARD,
    },
    Row {
        card: baylee_core::generated::index::SANDWORM,
        fixed_in: 6,
        old: &r5_sandworm::CARD,
    },
    Row {
        card: baylee_core::generated::index::SAVIOR_OF_THE_SMALL,
        fixed_in: 9,
        old: &r8_savior_of_the_small::CARD,
    },
    Row {
        card: baylee_core::generated::index::SCALDING_SALAMANDER,
        fixed_in: 6,
        old: &r5_scalding_salamander::CARD,
    },
    Row {
        card: baylee_core::generated::index::SCARECROW,
        fixed_in: 9,
        old: &r8_scarecrow::CARD,
    },
    Row {
        card: baylee_core::generated::index::SCOUR,
        fixed_in: 6,
        old: &r5_scour::CARD,
    },
    Row {
        card: baylee_core::generated::index::SCOUTING_TREK,
        fixed_in: 6,
        old: &r5_scouting_trek::CARD,
    },
    Row {
        card: baylee_core::generated::index::SCROLL_RACK,
        fixed_in: 6,
        old: &r5_scroll_rack::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEA_LEGS,
        fixed_in: 10,
        old: &r9_sea_legs::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEASCAPE_AERIALIST,
        fixed_in: 6,
        old: &r5_seascape_aerialist::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEASONED_DUNGEONEER,
        fixed_in: 10,
        old: &r9_seasoned_dungeoneer::CARD,
    },
    Row {
        card: baylee_core::generated::index::SECRET_RENDEZVOUS,
        fixed_in: 1,
        old: &r0_secret_rendezvous::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEISMIC_ELEMENTAL,
        fixed_in: 3,
        old: &r2_seismic_elemental::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEISMIC_STOMP,
        fixed_in: 3,
        old: &r2_seismic_stomp::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEPULCHRAL_PRIMORDIAL,
        fixed_in: 9,
        old: &r8_sepulchral_primordial::CARD,
    },
    Row {
        card: baylee_core::generated::index::SERENE_SUNSET,
        fixed_in: 6,
        old: &r5_serene_sunset::CARD,
    },
    Row {
        card: baylee_core::generated::index::SERPENT_OF_YAWNING_DEPTHS,
        fixed_in: 9,
        old: &r8_serpent_of_yawning_depths::CARD,
    },
    Row {
        card: baylee_core::generated::index::SERRA_AVATAR,
        fixed_in: 6,
        old: &r5_serra_avatar::CARD,
    },
    Row {
        card: baylee_core::generated::index::SERRA_BESTIARY,
        fixed_in: 6,
        old: &r5_serra_bestiary::CARD,
    },
    Row {
        card: baylee_core::generated::index::SERRA_S_LITURGY,
        fixed_in: 6,
        old: &r5_serra_s_liturgy::CARD,
    },
    Row {
        card: baylee_core::generated::index::SEVEN_OF_NINE,
        fixed_in: 6,
        old: &r5_seven_of_nine::CARD,
    },
    Row {
        card: baylee_core::generated::index::SHADOW_GUILDMAGE,
        fixed_in: 6,
        old: &r5_shadow_guildmage::CARD,
    },
    Row {
        card: baylee_core::generated::index::SHIFTING_SLIVER,
        fixed_in: 10,
        old: &r9_shifting_sliver::CARD,
    },
    Row {
        card: baylee_core::generated::index::SHOW_AND_TELL,
        fixed_in: 6,
        old: &r5_show_and_tell::CARD,
    },
    Row {
        card: baylee_core::generated::index::SHREWD_STORYTELLER,
        fixed_in: 9,
        old: &r8_shrewd_storyteller::CARD,
    },
    Row {
        card: baylee_core::generated::index::SIDISI_UNDEAD_VIZIER,
        fixed_in: 9,
        old: &r8_sidisi_undead_vizier::CARD,
    },
    Row {
        card: baylee_core::generated::index::SIEGE_STRIKER,
        fixed_in: 6,
        old: &r5_siege_striker::CARD,
    },
    Row {
        card: baylee_core::generated::index::SIFT_THROUGH_SANDS,
        fixed_in: 6,
        old: &r5_sift_through_sands::CARD,
    },
    Row {
        card: baylee_core::generated::index::SIGARDA_CHAMPION_OF_LIGHT,
        fixed_in: 6,
        old: &r5_sigarda_champion_of_light::CARD,
    },
    Row {
        card: baylee_core::generated::index::SILVER_BOLT,
        fixed_in: 10,
        old: &r9_silver_bolt::CARD,
    },
    Row {
        card: baylee_core::generated::index::SIMIAN_SLING,
        fixed_in: 9,
        old: &r8_simian_sling::CARD,
    },
    Row {
        card: baylee_core::generated::index::SINGLE_COMBAT,
        fixed_in: 7,
        old: &r6_single_combat::CARD,
    },
    Row {
        card: baylee_core::generated::index::SISTERHOOD_OF_KARN,
        fixed_in: 10,
        old: &r9_sisterhood_of_karn::CARD,
    },
    Row {
        card: baylee_core::generated::index::SKELETAL_SWARMING,
        fixed_in: 6,
        old: &r5_skeletal_swarming::CARD,
    },
    Row {
        card: baylee_core::generated::index::SKIRK_ALARMIST,
        fixed_in: 6,
        old: &r5_skirk_alarmist::CARD,
    },
    Row {
        card: baylee_core::generated::index::SKY_CRIER,
        fixed_in: 1,
        old: &r0_sky_crier::CARD,
    },
    Row {
        card: baylee_core::generated::index::SKYCLAVE_APPARITION,
        fixed_in: 6,
        old: &r5_skyclave_apparition::CARD,
    },
    Row {
        card: baylee_core::generated::index::SKYSHROUD_CUTTER,
        fixed_in: 6,
        old: &r5_skyshroud_cutter::CARD,
    },
    Row {
        card: baylee_core::generated::index::SLAVE_OF_BOLAS,
        fixed_in: 6,
        old: &r5_slave_of_bolas::CARD,
    },
    Row {
        card: baylee_core::generated::index::SLAYER_OF_THE_WICKED,
        fixed_in: 9,
        old: &r8_slayer_of_the_wicked::CARD,
    },
    Row {
        card: baylee_core::generated::index::SLIVER_OVERLORD,
        fixed_in: 9,
        old: &r8_sliver_overlord::CARD,
    },
    Row {
        card: baylee_core::generated::index::SLOBAD_IRON_GOBLIN,
        fixed_in: 3,
        old: &r2_slobad_iron_goblin::CARD,
    },
    Row {
        card: baylee_core::generated::index::SMOKEBRAIDER,
        fixed_in: 3,
        old: &r2_smokebraider::CARD,
    },
    Row {
        card: baylee_core::generated::index::SNEAK_ATTACK,
        fixed_in: 6,
        old: &r5_sneak_attack::CARD,
    },
    Row {
        card: baylee_core::generated::index::SNORT,
        fixed_in: 6,
        old: &r5_snort::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOAR,
        fixed_in: 6,
        old: &r5_soar::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOKKA_AND_SUKI,
        fixed_in: 9,
        old: &r8_sokka_and_suki::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOLDEVI_HERETIC,
        fixed_in: 1,
        old: &r0_soldevi_heretic::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOLDEVI_SAGE,
        fixed_in: 6,
        old: &r5_soldevi_sage::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOLEMN_SIMULACRUM,
        fixed_in: 6,
        old: &r5_solemn_simulacrum::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOLFATARA,
        fixed_in: 6,
        old: &r5_solfatara::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOLITARY_CONFINEMENT,
        fixed_in: 6,
        old: &r5_solitary_confinement::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOOTHSAYING,
        fixed_in: 6,
        old: &r5_soothsaying::CARD,
    },
    Row {
        card: baylee_core::generated::index::SORCERER_S_WAND,
        fixed_in: 10,
        old: &r9_sorcerer_s_wand::CARD,
    },
    Row {
        card: baylee_core::generated::index::SORIN_IMPERIOUS_BLOODLORD,
        fixed_in: 9,
        old: &r8_sorin_imperious_bloodlord::CARD,
    },
    Row {
        card: baylee_core::generated::index::SORIN_S_GUIDE,
        fixed_in: 6,
        old: &r5_sorin_s_guide::CARD,
    },
    Row {
        card: baylee_core::generated::index::SORROW_S_PATH,
        fixed_in: 9,
        old: &r8_sorrow_s_path::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOULHERDER,
        fixed_in: 9,
        old: &r8_soulherder::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOULLESS_ONE,
        fixed_in: 6,
        old: &r5_soulless_one::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOULSHRIEK,
        fixed_in: 6,
        old: &r5_soulshriek::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOWING_SALT,
        fixed_in: 6,
        old: &r5_sowing_salt::CARD,
    },
    Row {
        card: baylee_core::generated::index::SPELLSEEKER,
        fixed_in: 6,
        old: &r5_spellseeker::CARD,
    },
    Row {
        card: baylee_core::generated::index::SPIDER_CLIMB,
        fixed_in: 6,
        old: &r5_spider_climb::CARD,
    },
    Row {
        card: baylee_core::generated::index::SPIRIT_BONDS,
        fixed_in: 8,
        old: &r7_spirit_bonds::CARD,
    },
    Row {
        card: baylee_core::generated::index::SPLINTER,
        fixed_in: 6,
        old: &r5_splinter::CARD,
    },
    Row {
        card: baylee_core::generated::index::SQUIRREL_SOVEREIGN,
        fixed_in: 9,
        old: &r8_squirrel_sovereign::CARD,
    },
    Row {
        card: baylee_core::generated::index::STABILIZER,
        fixed_in: 6,
        old: &r5_stabilizer::CARD,
    },
    Row {
        card: baylee_core::generated::index::STATURE_SIZE_SHIFTER,
        fixed_in: 1,
        old: &r0_stature_size_shifter::CARD,
    },
    Row {
        card: baylee_core::generated::index::STINGING_LICID,
        fixed_in: 6,
        old: &r5_stinging_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::STONESHOCK_GIANT,
        fixed_in: 3,
        old: &r2_stoneshock_giant::CARD,
    },
    Row {
        card: baylee_core::generated::index::STORM_CAULDRON,
        fixed_in: 6,
        old: &r5_storm_cauldron::CARD,
    },
    Row {
        card: baylee_core::generated::index::STORM_KING_S_THUNDER,
        fixed_in: 9,
        old: &r8_storm_king_s_thunder::CARD,
    },
    Row {
        card: baylee_core::generated::index::STRATEGIC_INTERVENTION,
        fixed_in: 9,
        old: &r8_strategic_intervention::CARD,
    },
    Row {
        card: baylee_core::generated::index::STREAMBED_AQUITECTS,
        fixed_in: 6,
        old: &r5_streambed_aquitects::CARD,
    },
    Row {
        card: baylee_core::generated::index::STRONGBOX_RAIDER,
        fixed_in: 9,
        old: &r8_strongbox_raider::CARD,
    },
    Row {
        card: baylee_core::generated::index::STUBBORN_DENIAL,
        fixed_in: 9,
        old: &r8_stubborn_denial::CARD,
    },
    Row {
        card: baylee_core::generated::index::STUDENT_OF_ELEMENTS,
        fixed_in: 3,
        old: &r2_student_of_elements::CARD,
    },
    Row {
        card: baylee_core::generated::index::SUKI_KYOSHI_CAPTAIN,
        fixed_in: 9,
        old: &r8_suki_kyoshi_captain::CARD,
    },
    Row {
        card: baylee_core::generated::index::SUN_BLESSED_MOUNT,
        fixed_in: 6,
        old: &r5_sun_blessed_mount::CARD,
    },
    Row {
        card: baylee_core::generated::index::SUN_DROPLET,
        fixed_in: 10,
        old: &r9_sun_droplet::CARD,
    },
    Row {
        card: baylee_core::generated::index::SUNBIRD_S_INVOCATION,
        fixed_in: 10,
        old: &r9_sunbird_s_invocation::CARD,
    },
    Row {
        card: baylee_core::generated::index::SUNFRILL_IMITATOR,
        fixed_in: 9,
        old: &r8_sunfrill_imitator::CARD,
    },
    Row {
        card: baylee_core::generated::index::SUPERNATURAL_RESCUE,
        fixed_in: 6,
        old: &r5_supernatural_rescue::CARD,
    },
    Row {
        card: baylee_core::generated::index::SURGE_ENGINE,
        fixed_in: 10,
        old: &r9_surge_engine::CARD,
    },
    Row {
        card: baylee_core::generated::index::SVOGTHOS_THE_RESTLESS_TOMB,
        fixed_in: 9,
        old: &r8_svogthos_the_restless_tomb::CARD,
    },
    Row {
        card: baylee_core::generated::index::SWARMYARD_MASSACRE,
        fixed_in: 9,
        old: &r8_swarmyard_massacre::CARD,
    },
    Row {
        card: baylee_core::generated::index::SWORD_OF_HEARTH_AND_HOME,
        fixed_in: 9,
        old: &r8_sword_of_hearth_and_home::CARD,
    },
    Row {
        card: baylee_core::generated::index::SWORN_DEFENDER,
        fixed_in: 3,
        old: &r2_sworn_defender::CARD,
    },
    Row {
        card: baylee_core::generated::index::SYLVAN_PRIMORDIAL,
        fixed_in: 9,
        old: &r8_sylvan_primordial::CARD,
    },
    Row {
        card: baylee_core::generated::index::SYRIX_CARRIER_OF_THE_FLAME,
        fixed_in: 3,
        old: &r2_syrix_carrier_of_the_flame::CARD,
    },
    Row {
        card: baylee_core::generated::index::SZAREL_GENESIS_SHEPHERD,
        fixed_in: 8,
        old: &r7_szarel_genesis_shepherd::CARD,
    },
    Row {
        card: baylee_core::generated::index::TABORAX_HOPE_S_DEMISE,
        fixed_in: 10,
        old: &r9_taborax_hope_s_demise::CARD,
    },
    Row {
        card: baylee_core::generated::index::TAIGAM_OJUTAI_MASTER,
        fixed_in: 10,
        old: &r9_taigam_ojutai_master::CARD,
    },
    Row {
        card: baylee_core::generated::index::TAIL_SWIPE,
        fixed_in: 3,
        old: &r2_tail_swipe::CARD,
    },
    Row {
        card: baylee_core::generated::index::TAJURU_PARAGON,
        fixed_in: 9,
        old: &r8_tajuru_paragon::CARD,
    },
    Row {
        card: baylee_core::generated::index::TAKE_OUT_THE_TRASH,
        fixed_in: 9,
        old: &r8_take_out_the_trash::CARD,
    },
    Row {
        card: baylee_core::generated::index::TAKE_TO_THE_STREETS,
        fixed_in: 9,
        old: &r8_take_to_the_streets::CARD,
    },
    Row {
        card: baylee_core::generated::index::TALE_OF_MOMO,
        fixed_in: 6,
        old: &r5_tale_of_momo::CARD,
    },
    Row {
        card: baylee_core::generated::index::TANGLE_WIRE,
        fixed_in: 6,
        old: &r5_tangle_wire::CARD,
    },
    Row {
        card: baylee_core::generated::index::TAYAM_LUMINOUS_ENIGMA,
        fixed_in: 3,
        old: &r2_tayam_luminous_enigma::CARD,
    },
    Row {
        card: baylee_core::generated::index::TECTONIC_RIFT,
        fixed_in: 3,
        old: &r2_tectonic_rift::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEFERI_S_PUZZLE_BOX,
        fixed_in: 6,
        old: &r5_teferi_s_puzzle_box::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEFERI_S_WAVECASTER,
        fixed_in: 6,
        old: &r5_teferi_s_wavecaster::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEFERI_WHO_SLOWS_THE_SUNSET,
        fixed_in: 9,
        old: &r8_teferi_who_slows_the_sunset::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEGWYLL_DUKE_OF_SPLENDOR,
        fixed_in: 9,
        old: &r8_tegwyll_duke_of_splendor::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMPER,
        fixed_in: 6,
        old: &r5_temper::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMPESTRA_DAME_OF_GAMES,
        fixed_in: 6,
        old: &r5_tempestra_dame_of_games::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMPORARY_INSANITY,
        fixed_in: 6,
        old: &r5_temporary_insanity::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMPT_WITH_BUNNIES,
        fixed_in: 6,
        old: &r5_tempt_with_bunnies::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMPTING_LICID,
        fixed_in: 6,
        old: &r5_tempting_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMPTING_WURM,
        fixed_in: 6,
        old: &r5_tempting_wurm::CARD,
    },
    Row {
        card: baylee_core::generated::index::TEMUR_CHARM,
        fixed_in: 3,
        old: &r2_temur_charm::CARD,
    },
    Row {
        card: baylee_core::generated::index::TENDERSHOOT_DRYAD,
        fixed_in: 9,
        old: &r8_tendershoot_dryad::CARD,
    },
    Row {
        card: baylee_core::generated::index::TETSUKO_UMEZAWA_FUGITIVE,
        fixed_in: 1,
        old: &r0_tetsuko_umezawa_fugitive::CARD,
    },
    Row {
        card: baylee_core::generated::index::THATCHER_REVOLT,
        fixed_in: 1,
        old: &r0_thatcher_revolt::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_BATH_SONG,
        fixed_in: 3,
        old: &r2_the_bath_song::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_BLACK_ARROW,
        fixed_in: 9,
        old: &r8_the_black_arrow::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_CURSE_OF_FENRIC,
        fixed_in: 3,
        old: &r2_the_curse_of_fenric::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_CURSE_OF_FENRIC,
        fixed_in: 9,
        old: &r8_the_curse_of_fenric::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_CURSE_OF_FENRIC,
        fixed_in: 10,
        old: &r9_the_curse_of_fenric::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_LADY_OF_OTARIA,
        fixed_in: 9,
        old: &r8_the_lady_of_otaria::CARD,
    },
    Row {
        card: baylee_core::generated::index::THE_THIRTEENTH_DOCTOR,
        fixed_in: 10,
        old: &r9_the_thirteenth_doctor::CARD,
    },
    Row {
        card: baylee_core::generated::index::THELONITE_HERMIT,
        fixed_in: 9,
        old: &r8_thelonite_hermit::CARD,
    },
    Row {
        card: baylee_core::generated::index::THEODEN_KING_OF_ROHAN,
        fixed_in: 9,
        old: &r8_theoden_king_of_rohan::CARD,
    },
    Row {
        card: baylee_core::generated::index::THIEF_OF_BLOOD,
        fixed_in: 9,
        old: &r8_thief_of_blood::CARD,
    },
    Row {
        card: baylee_core::generated::index::THIEVES_TOOLS,
        fixed_in: 1,
        old: &r0_thieves_tools::CARD,
    },
    Row {
        card: baylee_core::generated::index::THIRSTING_BLOODLORD,
        fixed_in: 9,
        old: &r8_thirsting_bloodlord::CARD,
    },
    Row {
        card: baylee_core::generated::index::THORN_ELEMENTAL,
        fixed_in: 1,
        old: &r0_thorn_elemental::CARD,
    },
    Row {
        card: baylee_core::generated::index::THOUGHT_DEVOURER,
        fixed_in: 6,
        old: &r5_thought_devourer::CARD,
    },
    Row {
        card: baylee_core::generated::index::THOUGHT_EATER,
        fixed_in: 6,
        old: &r5_thought_eater::CARD,
    },
    Row {
        card: baylee_core::generated::index::THOUGHT_NIBBLER,
        fixed_in: 6,
        old: &r5_thought_nibbler::CARD,
    },
    Row {
        card: baylee_core::generated::index::THOUGHT_SHUCKER,
        fixed_in: 10,
        old: &r9_thought_shucker::CARD,
    },
    Row {
        card: baylee_core::generated::index::THRAN_LENS,
        fixed_in: 9,
        old: &r8_thran_lens::CARD,
    },
    Row {
        card: baylee_core::generated::index::THROUGH_THE_BREACH,
        fixed_in: 6,
        old: &r5_through_the_breach::CARD,
    },
    Row {
        card: baylee_core::generated::index::THUNDERING_SPINEBACK,
        fixed_in: 9,
        old: &r8_thundering_spineback::CARD,
    },
    Row {
        card: baylee_core::generated::index::THWART,
        fixed_in: 6,
        old: &r5_thwart::CARD,
    },
    Row {
        card: baylee_core::generated::index::TIANA_SHIP_S_CARETAKER,
        fixed_in: 9,
        old: &r8_tiana_ship_s_caretaker::CARD,
    },
    Row {
        card: baylee_core::generated::index::TIDAL_BORE,
        fixed_in: 6,
        old: &r5_tidal_bore::CARD,
    },
    Row {
        card: baylee_core::generated::index::TIDAL_WAVE,
        fixed_in: 1,
        old: &r0_tidal_wave::CARD,
    },
    Row {
        card: baylee_core::generated::index::TILONALLI_S_KNIGHT,
        fixed_in: 9,
        old: &r8_tilonalli_s_knight::CARD,
    },
    Row {
        card: baylee_core::generated::index::TIMELESS_WITNESS,
        fixed_in: 6,
        old: &r5_timeless_witness::CARD,
    },
    Row {
        card: baylee_core::generated::index::TIRELESS_PROVISIONER,
        fixed_in: 9,
        old: &r8_tireless_provisioner::CARD,
    },
    Row {
        card: baylee_core::generated::index::TOMB_TYRANT,
        fixed_in: 6,
        old: &r5_tomb_tyrant::CARD,
    },
    Row {
        card: baylee_core::generated::index::TORCH_COURIER,
        fixed_in: 6,
        old: &r5_torch_courier::CARD,
    },
    Row {
        card: baylee_core::generated::index::TORMENT_OF_SCARABS,
        fixed_in: 9,
        old: &r8_torment_of_scarabs::CARD,
    },
    Row {
        card: baylee_core::generated::index::TORMENTOR_S_HELM,
        fixed_in: 9,
        old: &r8_tormentor_s_helm::CARD,
    },
    Row {
        card: baylee_core::generated::index::TORNADO,
        fixed_in: 6,
        old: &r5_tornado::CARD,
    },
    Row {
        card: baylee_core::generated::index::TORSTEN_FOUNDER_OF_BENALIA,
        fixed_in: 9,
        old: &r8_torsten_founder_of_benalia::CARD,
    },
    Row {
        card: baylee_core::generated::index::TOTENTANZ_SWARM_PIPER,
        fixed_in: 6,
        old: &r5_totentanz_swarm_piper::CARD,
    },
    Row {
        card: baylee_core::generated::index::TOXRILL_THE_CORROSIVE,
        fixed_in: 1,
        old: &r0_toxrill_the_corrosive::CARD,
    },
    Row {
        card: baylee_core::generated::index::TRANSMOGRIFYING_LICID,
        fixed_in: 6,
        old: &r5_transmogrifying_licid::CARD,
    },
    Row {
        card: baylee_core::generated::index::TREACHEROUS_GREED,
        fixed_in: 9,
        old: &r8_treacherous_greed::CARD,
    },
    Row {
        card: baylee_core::generated::index::TREEBEARD_GRACIOUS_HOST,
        fixed_in: 9,
        old: &r8_treebeard_gracious_host::CARD,
    },
    Row {
        card: baylee_core::generated::index::TRUCE,
        fixed_in: 6,
        old: &r5_truce::CARD,
    },
    Row {
        card: baylee_core::generated::index::TRUE_BELIEVER,
        fixed_in: 6,
        old: &r5_true_believer::CARD,
    },
    Row {
        card: baylee_core::generated::index::TUKTUK_SCRAPPER,
        fixed_in: 9,
        old: &r8_tuktuk_scrapper::CARD,
    },
    Row {
        card: baylee_core::generated::index::TURF_WOUND,
        fixed_in: 6,
        old: &r5_turf_wound::CARD,
    },
    Row {
        card: baylee_core::generated::index::TWISTED_SEWER_WITCH,
        fixed_in: 9,
        old: &r8_twisted_sewer_witch::CARD,
    },
    Row {
        card: baylee_core::generated::index::UGIN_S_CONJURANT,
        fixed_in: 9,
        old: &r8_ugin_s_conjurant::CARD,
    },
    Row {
        card: baylee_core::generated::index::UNDEAD_ALCHEMIST,
        fixed_in: 10,
        old: &r9_undead_alchemist::CARD,
    },
    Row {
        card: baylee_core::generated::index::UNDERGROWTH,
        fixed_in: 1,
        old: &r0_undergrowth::CARD,
    },
    Row {
        card: baylee_core::generated::index::UPWELLING,
        fixed_in: 6,
        old: &r5_upwelling::CARD,
    },
    Row {
        card: baylee_core::generated::index::URABRASK_S_FORGE,
        fixed_in: 1,
        old: &r0_urabrask_s_forge::CARD,
    },
    Row {
        card: baylee_core::generated::index::URGE_TO_FEED,
        fixed_in: 6,
        old: &r5_urge_to_feed::CARD,
    },
    Row {
        card: baylee_core::generated::index::URZA_S_SAGA,
        fixed_in: 1,
        old: &r0_urza_s_saga::CARD,
    },
    Row {
        card: baylee_core::generated::index::UUGGUU_THE_OMNIPLASM,
        fixed_in: 6,
        old: &r5_uugguu_the_omniplasm::CARD,
    },
    Row {
        card: baylee_core::generated::index::VAAN_STREET_THIEF,
        fixed_in: 9,
        old: &r8_vaan_street_thief::CARD,
    },
    Row {
        card: baylee_core::generated::index::VARCHILD_BETRAYER_OF_KJELDOR,
        fixed_in: 9,
        old: &r8_varchild_betrayer_of_kjeldor::CARD,
    },
    Row {
        card: baylee_core::generated::index::VARIABLE_CHASER,
        fixed_in: 10,
        old: &r9_variable_chaser::CARD,
    },
    Row {
        card: baylee_core::generated::index::VAULT_87_FORCED_EVOLUTION,
        fixed_in: 9,
        old: &r8_vault_87_forced_evolution::CARD,
    },
    Row {
        card: baylee_core::generated::index::VAULTBORN_TYRANT,
        fixed_in: 6,
        old: &r5_vaultborn_tyrant::CARD,
    },
    Row {
        card: baylee_core::generated::index::VEDALKEN_ENGINEER,
        fixed_in: 3,
        old: &r2_vedalken_engineer::CARD,
    },
    Row {
        card: baylee_core::generated::index::VEGA_THE_WATCHER,
        fixed_in: 10,
        old: &r9_vega_the_watcher::CARD,
    },
    Row {
        card: baylee_core::generated::index::VENSER_FERVENT_FORGER,
        fixed_in: 6,
        old: &r5_venser_fervent_forger::CARD,
    },
    Row {
        card: baylee_core::generated::index::VESSEL_OF_NASCENCY,
        fixed_in: 9,
        old: &r8_vessel_of_nascency::CARD,
    },
    Row {
        card: baylee_core::generated::index::VETERAN_EXPLORER,
        fixed_in: 6,
        old: &r5_veteran_explorer::CARD,
    },
    Row {
        card: baylee_core::generated::index::VETERAN_SURVIVOR,
        fixed_in: 9,
        old: &r8_veteran_survivor::CARD,
    },
    Row {
        card: baylee_core::generated::index::VIHAAN_GOLDWAKER,
        fixed_in: 9,
        old: &r8_vihaan_goldwaker::CARD,
    },
    Row {
        card: baylee_core::generated::index::VILE_REQUIEM,
        fixed_in: 6,
        old: &r5_vile_requiem::CARD,
    },
    Row {
        card: baylee_core::generated::index::VILLAGE_CANNIBALS,
        fixed_in: 6,
        old: &r5_village_cannibals::CARD,
    },
    Row {
        card: baylee_core::generated::index::VISAGE_OF_BOLAS,
        fixed_in: 6,
        old: &r5_visage_of_bolas::CARD,
    },
    Row {
        card: baylee_core::generated::index::VOID_STALKER,
        fixed_in: 9,
        old: &r8_void_stalker::CARD,
    },
    Row {
        card: baylee_core::generated::index::VOLATILE_FAULT,
        fixed_in: 6,
        old: &r5_volatile_fault::CARD,
    },
    Row {
        card: baylee_core::generated::index::VOLCANIC_WIND,
        fixed_in: 6,
        old: &r5_volcanic_wind::CARD,
    },
    Row {
        card: baylee_core::generated::index::VOLRATH_S_DUNGEON,
        fixed_in: 6,
        old: &r5_volrath_s_dungeon::CARD,
    },
    Row {
        card: baylee_core::generated::index::WALKING_DESECRATION,
        fixed_in: 9,
        old: &r8_walking_desecration::CARD,
    },
    Row {
        card: baylee_core::generated::index::WALL_OF_DIFFUSION,
        fixed_in: 6,
        old: &r5_wall_of_diffusion::CARD,
    },
    Row {
        card: baylee_core::generated::index::WAN_SHI_TONG_LIBRARIAN,
        fixed_in: 6,
        old: &r5_wan_shi_tong_librarian::CARD,
    },
    Row {
        card: baylee_core::generated::index::WAND_OF_VERTEBRAE,
        fixed_in: 3,
        old: &r2_wand_of_vertebrae::CARD,
    },
    Row {
        card: baylee_core::generated::index::WARD_OF_LIGHTS,
        fixed_in: 6,
        old: &r5_ward_of_lights::CARD,
    },
    Row {
        card: baylee_core::generated::index::WARPED_DEVOTION,
        fixed_in: 6,
        old: &r5_warped_devotion::CARD,
    },
    Row {
        card: baylee_core::generated::index::WARPING_WURM,
        fixed_in: 1,
        old: &r0_warping_wurm::CARD,
    },
    Row {
        card: baylee_core::generated::index::WATCHDOG,
        fixed_in: 9,
        old: &r8_watchdog::CARD,
    },
    Row {
        card: baylee_core::generated::index::WAYTA_TRAINER_PRODIGY,
        fixed_in: 3,
        old: &r2_wayta_trainer_prodigy::CARD,
    },
    Row {
        card: baylee_core::generated::index::WEIGHT_OF_CONSCIENCE,
        fixed_in: 9,
        old: &r8_weight_of_conscience::CARD,
    },
    Row {
        card: baylee_core::generated::index::WEIRD_HARVEST,
        fixed_in: 6,
        old: &r5_weird_harvest::CARD,
    },
    Row {
        card: baylee_core::generated::index::WHEEL_AND_DEAL,
        fixed_in: 6,
        old: &r5_wheel_and_deal::CARD,
    },
    Row {
        card: baylee_core::generated::index::WHIPPOORWILL,
        fixed_in: 9,
        old: &r8_whippoorwill::CARD,
    },
    Row {
        card: baylee_core::generated::index::WHITE_ORCHID_PHANTOM,
        fixed_in: 6,
        old: &r5_white_orchid_phantom::CARD,
    },
    Row {
        card: baylee_core::generated::index::WHITE_PLUME_ADVENTURER,
        fixed_in: 6,
        old: &r5_white_plume_adventurer::CARD,
    },
    Row {
        card: baylee_core::generated::index::WILL_OF_THE_JESKAI,
        fixed_in: 10,
        old: &r9_will_of_the_jeskai::CARD,
    },
    Row {
        card: baylee_core::generated::index::WILL_RIKER_FIRST_IN_THE_FIELD,
        fixed_in: 7,
        old: &r6_will_riker_first_in_the_field::CARD,
    },
    Row {
        card: baylee_core::generated::index::WINDFALL,
        fixed_in: 6,
        old: &r5_windfall::CARD,
    },
    Row {
        card: baylee_core::generated::index::WITCH_S_COTTAGE,
        fixed_in: 9,
        old: &r8_witch_s_cottage::CARD,
    },
    Row {
        card: baylee_core::generated::index::YANLING_S_HARBINGER,
        fixed_in: 6,
        old: &r5_yanling_s_harbinger::CARD,
    },
    Row {
        card: baylee_core::generated::index::YAVIMAYA_GRANGER,
        fixed_in: 6,
        old: &r5_yavimaya_granger::CARD,
    },
    Row {
        card: baylee_core::generated::index::YENNETT_CRYPTIC_SOVEREIGN,
        fixed_in: 9,
        old: &r8_yennett_cryptic_sovereign::CARD,
    },
    Row {
        card: baylee_core::generated::index::YOU_FIND_SOME_PRISONERS,
        fixed_in: 9,
        old: &r8_you_find_some_prisoners::CARD,
    },
    Row {
        card: baylee_core::generated::index::YOUR_TEMPLE_IS_UNDER_ATTACK,
        fixed_in: 1,
        old: &r0_your_temple_is_under_attack::CARD,
    },
    Row {
        card: baylee_core::generated::index::ZUBERI_GOLDEN_FEATHER,
        fixed_in: 6,
        old: &r5_zuberi_golden_feather::CARD,
    },
];

/// The table as [`before`] searches it, made from [`ROWS`] on the first
/// lookup: whoever adds a row need not keep any order.
static BY_CARD: LazyLock<ByCard> = LazyLock::new(|| ByCard::of(ROWS));

struct ByCard {
    /// Every row, by card and then by the revision its fix was written for.
    rows: Vec<&'static Row>,
    /// The newest revision a fix was written for: from it on, no row speaks.
    newest: u16,
}

impl ByCard {
    fn of(table: &'static [Row]) -> Self {
        let mut rows: Vec<_> = table.iter().collect();
        rows.sort_by_key(|row| (row.card, row.fixed_in));
        let newest = rows.iter().map(|row| row.fixed_in).max().unwrap_or(0);
        Self { rows, newest }
    }

    fn before(&self, card: CardIndex, revision: u16) -> Option<&'static CardDef> {
        if revision >= self.newest {
            return None;
        }
        // The first row of this card that a later revision fixed, if it has
        // one: the rows up to it are of lower cards or of fixes the revision
        // already plays.
        let at = self
            .rows
            .partition_point(|row| (row.card, row.fixed_in) <= (card, revision));
        let row = self.rows.get(at)?;
        (row.card == card).then_some(row.old)
    }
}

/// The definition `card` had at rules revision `revision`, when a later fix
/// changed it; `None` when the card's own file is what that revision plays.
/// With two fixes of one card, the earliest one the revision is below wins.
///
/// The engine asks this at every card lookup of a game, so it does not read
/// the table through.
#[must_use]
pub fn before(card: CardIndex, revision: u16) -> Option<&'static CardDef> {
    BY_CARD.before(card, revision)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What [`before`] answers, read off the whole table: the yardstick.
    fn scanned(card: CardIndex, revision: u16) -> Option<&'static CardDef> {
        ROWS.iter()
            .filter(|row| row.card == card && revision < row.fixed_in)
            .min_by_key(|row| row.fixed_in)
            .map(|row| row.old)
    }

    /// The search gives every card of the pool, at every revision up to one
    /// past the current one, the very copy the whole table gives it, a card
    /// fixed twice among them.
    #[test]
    fn the_search_answers_what_the_whole_table_does() {
        let revisions = 0..=baylee_core::preset::RULES_REVISION + 1;
        let (mut asked, mut copies) = (0_usize, 0_usize);
        for card in crate::all() {
            for revision in revisions.clone() {
                let (found, scanned) =
                    (before(card.index, revision), scanned(card.index, revision));
                assert_eq!(
                    found.map(std::ptr::from_ref),
                    scanned.map(std::ptr::from_ref),
                    "{} at revision {revision}",
                    card.name()
                );
                asked += 1;
                copies += usize::from(found.is_some());
            }
        }
        assert_eq!(asked, crate::count() * revisions.count());
        assert!(
            copies >= ROWS.len(),
            "{copies} copies of {} rows",
            ROWS.len()
        );
        assert!(
            ROWS.iter().any(|row| ROWS
                .iter()
                .any(|other| other.card == row.card && other.fixed_in != row.fixed_in)),
            "no card was fixed twice, so nothing here proves which row wins"
        );
    }

    /// The order is the code's own: a table with one card's two rows newest
    /// first, a lower card after a higher one and one row filed twice answers
    /// as the sorted one would, and the first of the twins wins.
    #[test]
    fn a_table_in_any_order_is_searched_sorted() {
        const LOW: CardIndex = CardIndex::new(3);
        const HIGH: CardIndex = CardIndex::new(8);
        static MIXED: [Row; 5] = [
            Row {
                card: HIGH,
                fixed_in: 5,
                old: &r5_abeyance::CARD,
            },
            Row {
                card: HIGH,
                fixed_in: 2,
                old: &r5_abundance::CARD,
            },
            Row {
                card: LOW,
                fixed_in: 4,
                old: &r5_volcanic_wind::CARD,
            },
            Row {
                card: HIGH,
                fixed_in: 5,
                old: &r5_warped_devotion::CARD,
            },
            Row {
                card: LOW,
                fixed_in: 1,
                old: &r5_zuberi_golden_feather::CARD,
            },
        ];
        let table = ByCard::of(&MIXED);
        let answers = |card| {
            (0..=6)
                .map(|revision| table.before(card, revision).map(CardDef::name))
                .collect::<Vec<_>>()
        };
        let [abeyance, abundance, wind, zuberi] = [
            r5_abeyance::CARD.name(),
            r5_abundance::CARD.name(),
            r5_volcanic_wind::CARD.name(),
            r5_zuberi_golden_feather::CARD.name(),
        ]
        .map(Some);
        assert_eq!(answers(LOW), [zuberi, wind, wind, wind, None, None, None]);
        assert_eq!(
            answers(HIGH),
            [
                abundance, abundance, abeyance, abeyance, abeyance, None, None
            ]
        );
        assert_eq!(answers(CardIndex::new(5)), [None; 7]);
        assert_eq!(answers(CardIndex::new(9)), [None; 7]);
    }

    /// Every copy names the card its row is for, no fix is written for a
    /// revision this build does not play, and a card fixed twice has the older
    /// copy up to its first fix and the newer one after it.
    #[test]
    fn every_row_is_its_own_card_at_a_known_revision() {
        let is = |found: Option<&'static CardDef>, row: &Row| {
            found.is_some_and(|old| std::ptr::eq(old, row.old))
        };
        for row in ROWS {
            assert_eq!(row.old.index, row.card);
            assert!((1..=baylee_core::preset::RULES_REVISION).contains(&row.fixed_in));
            let next = ROWS
                .iter()
                .filter(|other| other.card == row.card && other.fixed_in > row.fixed_in)
                .min_by_key(|other| other.fixed_in);
            let after = before(row.card, row.fixed_in);
            assert!(next.map_or(after.is_none(), |next| is(after, next)));
            assert!(is(before(row.card, row.fixed_in - 1), row));
        }
    }
}
