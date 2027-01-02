//! One rule test per DSL mechanic the pool prints, played against a card
//! nobody printed.
//!
//! A mechanic that only card tests reach is a mechanic whose meaning is
//! whatever the one card that prints it happened to need. The files below
//! each take a sentence of the DSL — a trigger, a branch, an effect, a cost
//! part, a mana rider — and play it on a board built for it, with the
//! negative beside the positive: the moment the sentence must *not* fire is
//! what tells a working matcher from one that answers yes to everything.
//!
//! The bench is [`super::synthetic`]'s bargain, widened to both seats and to
//! a hand: every card here is leaked at a made-up index, the pool answers
//! for the Forests behind them, and nothing is asked of the engine except
//! through `pending()` and `apply()` once a player has something to decide.
//! Where a test sets a board up directly it says so, and it is the board and
//! never the rule that is set.

mod a_card_type_is_chosen;
mod airbend;
mod alike_and_repeated;
mod alone_attack;
mod alternate_casting_wave3;
mod amplify;
mod animate_and_attach;
mod any_player_may;
mod ascend_on_a_spell;
mod ask_players;
mod assignment_restrictions;
mod attached_host;
mod attack_bans;
mod attack_that_player;
mod attacking_tokens;
mod aura_graveyard_cohort;
mod aura_library_search;
mod bans;
mod battle_sba;
mod blocked_defender;
mod blocks;
mod branches;
mod by_name;
mod came_back;
mod caps_and_limits;
mod carried_divisions;
mod cast_and_attack_triggers;
mod choices_players_untap_tax;
mod chosen_count_entry;
mod class_levels;
mod color_source;
mod combat_and_keywords_wave4;
mod combat_memory;
mod command_and_combat_wave3;
mod compleated;
mod conjured_cards;
mod control;
mod copied_cast_from_exile;
mod cost_deeds;
mod cost_paid_instead;
mod cost_reductions_and_kicker;
mod costs;
mod costs_hexproof_counters;
mod counted_targets;
mod counter_payment;
mod counter_removal;
mod counter_subjects;
mod crew_saddle;
mod cycling;
mod damage_sentences;
mod damage_to_players_and_toxic;
mod damaged_object;
mod day_by_instruction;
mod deeds_instead;
mod deeds_this_way;
mod delayed_departure;
mod delayed_target_controller;
mod departed;
mod departed_choices;
mod departed_stand_ins;
mod destruction_order;
mod destruction_receipts;
mod divided_triggers;
mod done_first;
mod draw_instead;
mod draw_memory;
mod draw_replacements;
mod each_graveyard;
mod each_mode_once;
mod each_of_the_moved;
mod earth_bent_by_a_count;
mod effects;
mod ending_turns;
mod enters_attacking;
mod enters_with;
mod escalate;
mod every_land_type;
mod exchanges_and_taken_spells;
mod exile_activation;
mod exile_all_spells;
mod exile_counters;
mod exile_event_card;
mod exile_for_symbols;
mod exile_trig_and_dig_hand;
mod exiled_with;
mod exiled_with_token;
mod first_attack_and_combat;
mod first_draw_and_found_face_down;
mod first_matching_spell;
mod flanking;
mod flash_then_sacrifice;
mod flip_omen_set_state_meld;
mod forbidden_counters;
mod fought;
mod gains_suspend;
mod granted_abilities_and_phasing;
mod granted_cycling;
mod granted_last_words;
mod granted_replicate;
mod grantor;
mod graveyard_and_facedown_casting;
mod greatest_power;
mod greatest_toughness;
mod hand_to_library;
mod harmonize;
mod haunt;
mod increment_and_recover;
mod instead_of;
mod land_transformations;
mod lane_counters_put;
mod lane_effects;
mod lane_effects2;
mod lane_mixed2;
mod lane_mixed2_base;
mod lane_mixed2_entry_rules;
mod lane_mixed2_help;
mod lane_mixed2_paid;
mod lane_mixed2_rules;
mod lane_mixed2_vengeance;
mod lane_source_left;
mod lane_targets;
mod lane_triggers;
mod lane_triggers2_attacks;
mod lane_triggers2_chance;
mod lane_triggers2_counters;
mod lane_triggers2_events;
mod lane_triggers2_history;
mod lane_triggers2_phasing;
mod lane_triggers2_that_player;
mod lane_whole;
mod lane_zones2;
mod lane_zones2_faces;
mod lane_zones2_finds;
mod lane_zones2_kept;
mod lane_zones2_pair;
mod lane_zones2_search;
mod lane_zones2_tuck;
mod last_known;
mod later_sacrifice;
mod library_costs;
mod library_place;
mod library_top;
mod life_gain;
mod linked_top;
mod looks_and_prompts;
mod loses_all_other;
mod loss_and_life;
mod lost_boards;
mod loyalty_paid;
mod mana;
mod mana_from_creatures;
mod mana_on_named_spells;
mod mill_cost;
mod mill_within_the_library;
mod modal_activated;
mod modal_reflexives;
mod modes_instead;
mod more_static_rules;
mod name_and_chosen_color;
mod named_subjects;
mod names;
mod new_set_triggers;
mod newsets_attached_to_a_player;
mod newsets_exact_damage;
mod newsets_face_down_piles;
mod newsets_perpetual;
mod newsets_triggering_spell_and_remembered_players;
mod newsets_twice_the_life;
mod newsets_x_becomes;
mod no_mode_at_all;
mod nonbasic_land_type;
mod noncombat_damage;
mod numbered_reflexives;
mod odd_costs;
mod once_each_turn_choice;
mod once_each_turn_copy;
mod one_target_changed;
mod opponents_price;
mod outside;
mod own_alternative_cost;
mod own_cast_x;
mod own_targets_of_each_mode;
mod paradigm;
mod pick_each;
mod play_receipts;
mod play_remembered;
mod players_who_have_lost;
mod powerstone;
mod preparation;
mod prevention_shields;
mod price_together;
mod promo_w3w4_defects;
mod provoke;
mod put_into_graveyard;
mod random_targets;
mod readings_that_rest_on_old_parts;
mod regeneration_prohibitions;
mod related_targets;
mod replacement_choices;
mod replacements_and_prevention;
mod reselect_attacked;
mod returned_for_cost;
mod runtime_fixes_w1w2;
mod sacrifice_this;
mod sacrificed_card_comes_back;
mod sagas_and_reflexive_triggers;
mod several_modes;
mod several_player_targets;
mod spells_cast_by_one_player;
mod stack_costs;
mod stated_restrictions;
mod static_rules;
mod storm;
mod tapped_mana;
mod targets_once_paid;
mod that_player;
mod the_second_target_dies;
mod three_of_a_name;
mod time_travels;
mod together_at_the_end_step;
mod tokens;
mod tokens_for_each_permanent;
mod top_face_down;
mod transforms;
mod triggers;
mod turned_face_up;
mod types_of_the_rules;
mod unspent_mana_choices;
pub(super) mod untap_scope;
mod until_cast;
mod wave10a_freerunning_sneak_sunburst_ravenous_graft_endure;
mod wave10b_splice_awaken_conspire_cipher_champion_tribute;
mod wave11a_fixes_and_replacements;
mod wave11b_vote_costs_play;
mod wave11c_initiative_animate_pt_cr_fixes;
mod wave12a_triggers_filters_dig;
mod wave12b_tokens_counters_modes;
mod wave12c_reanimate_abilities_play;
mod wave13a_choose_and_piles;
mod wave13b_phases_attacks_lki;
mod wave13c_relative_costs_targets;
mod wave13d_optional_cost_counters;
mod wave14a_zone_play_flash_dynamic_filters;
mod wave14b_target_and_dynamic_cost_reductions;
mod wave14c_multi_target_chains;
mod wave14d_temp_modifiers_damage_control;
mod wave14e_sacrifice_modal_powerup_tokens;
mod wave14f_choose_number_and_move_attach;
mod wave15a_turn_history_and_comparisons;
mod wave15b_entry_attach_attacking_random;
mod wave15c_remembered_and_multi_targets;
mod wave15d_cost_reductions_and_temp_mods;
mod wave15e_replacements_and_counters;
mod wave16a_optional_flash_cost;
mod wave16a_trigger_ctx;
mod wave16b_costs_graveyard;
mod wave16c_observers_choices;
mod wave17a_panharmonicon_wascast_learn;
mod wave17b_empower_diffpower_counters;
mod wave17c_costs_graveyard_discardall;
mod wave18a_stack_combat_loyalty_graveyard;
mod wave18b;
mod wave18c;
mod wave28_dice_and_combat_text;
mod wave2_bugs_copy_and_dice;
mod wave30_mech;
mod wave3_repeat_choose_color;
mod wave3_rules;
mod wave3b_rules;
mod wave4_exile_and_costs;
mod wave4_triggers_auras_locks;
mod wave5_costs_and_manifest;
mod wave5b_keywords_heroic_enlist_bolster;
mod wave6a_triggers_costs_soulbond_modular;
mod wave6b_plot_casualty_backup;
mod wave6c_combat_damage_renown;
mod wave7a_impending_gift_linked_counters;
mod wave7b_incubate_exploit_craft_evolve_bloodthirst;
mod wave8a_warp_snow_devour_spree;
mod wave8b_retrace_scry_monstrosity_suspect_riot_unleash;
mod wave9a_umbra_mobilize_toughness_detain_locks;
mod wave9b_crime_expend_clash_addphase_transmute_scavenge;
mod wave9c_either_openinghand_ring_strive_firebending;
mod wearer_and_kept_haste;
mod zone_moves_together;
mod zones;
mod zones_and_filters;
mod zones_linked_and_remembered;

use super::synthetic::{SyntheticLookup, forest, land_face, rare, walk_past};
use super::*;
use baylee_cards_dsl::{
    AbilityDef, ActivationLimit, ActivationTiming, ActivationZone, CardDef, CommanderRule, Cost,
    Coverage, Effect, FaceDef, FaceRare, KeywordSet, PartnerKind, TargetReq,
};
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::mana::ManaCost;
use baylee_core::preset::{
    AIProfile, DeckEntry, Finish, FormatId, GamePreset, PrintInfo, SeatController, SeatSpec,
};
use baylee_core::types::TypeSet;

/// The engine these tests drive.
pub(super) type Bench = Engine<SyntheticLookup>;

/// The seat that starts the game (`TurnInfo::new` is seat 0's turn 1).
pub(super) fn me() -> PlayerId {
    PlayerId::new(0)
}

/// The other seat.
pub(super) fn them() -> PlayerId {
    PlayerId::new(1)
}

// ----------------------------------------------------------------- cards

/// A face with a name, a cost and a type line, and every other
/// characteristic at the value a card that prints nothing for it has.
///
/// [`land_face`] is the one place those defaults are written; this only
/// says what makes a spell a spell.
pub(super) fn face(name: &'static str, cost: &'static str, types: TypeSet) -> FaceDef {
    FaceDef {
        mana_cost: ManaCost::parse(cost),
        types,
        castable_from_hand: true,
        ..land_face(name)
    }
}

/// A creature face: [`face`] with a body.
pub(super) fn creature_face(
    name: &'static str,
    cost: &'static str,
    power: i16,
    toughness: i16,
) -> FaceDef {
    FaceDef {
        power: Some(power),
        toughness: Some(toughness),
        ..face(name, cost, TypeSet::CREATURE)
    }
}

/// A one-faced card at a made-up index, leaked so the engine can hold it for
/// `'static` the way it holds a compiled card.
pub(super) fn card(
    index: u32,
    face: FaceDef,
    keywords: KeywordSet,
    abilities: &'static [AbilityDef],
) -> &'static CardDef {
    assert_ne!(
        index,
        forest(),
        "a made-up index must not shadow the pool's Forest, which fills every \
         library here"
    );
    Box::leak(Box::new(CardDef {
        index: CardIndex::new(index),
        oracle_id: "test",
        scryfall_id: "test",
        faces: Box::leak(Box::new([face])),
        color_identity: baylee_core::color::ColorSet::EMPTY,
        keywords,
        commander: CommanderRule::NotEligible,
        partner: PartnerKind::None,
        coverage: Coverage::Implemented,
        abilities,
        ..CardDef::DEFAULT
    }))
}

/// "{0}: `effects`" — an activated ability that costs nothing, at instant
/// speed, from the battlefield.
///
/// The probe most of these files hang their sentence on. Free, so no mana
/// stands between the test and the effect; an activated ability rather than
/// a spell, so there is no hand, no cast and no timing to get past.
pub(super) const fn free(effects: &'static [Effect], targets: Option<TargetReq>) -> AbilityDef {
    paid(Cost::FREE, effects, targets)
}

/// The same probe, behind a cost.
pub(super) const fn paid(
    cost: Cost,
    effects: &'static [Effect],
    targets: Option<TargetReq>,
) -> AbilityDef {
    AbilityDef::Activated {
        cost,
        effects,
        targets,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    }
}

// ----------------------------------------------------------------- boards

/// What one seat starts with.
#[derive(Default, Clone)]
pub(super) struct Seat {
    pub battlefield: Vec<u32>,
    pub hand: Vec<u32>,
    pub life: Option<i32>,
}

impl Seat {
    /// A seat with these permanents.
    pub(super) fn with(battlefield: &[u32]) -> Self {
        Self {
            battlefield: battlefield.to_vec(),
            ..Self::default()
        }
    }

    /// And these cards in hand.
    pub(super) fn holding(mut self, hand: &[u32]) -> Self {
        self.hand = hand.to_vec();
        self
    }

    /// And this life total.
    pub(super) const fn at(mut self, life: i32) -> Self {
        self.life = Some(life);
        self
    }
}

fn entry(card: u32) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: CardIndex::new(card),
        print: PrintRef::new(0),
    }
}

/// [`bench`] at the current rules revision
/// ([`baylee_core::preset::RULES_REVISION`]), as a new table plays it;
/// [`bench`] plays revision 0, as training and every older record do, unless
/// the run says another (`testkit::rules_revision`).
pub(super) fn bench_now<const N: usize>(
    seed: u64,
    cards: Vec<&'static CardDef>,
    seats: [Seat; N],
) -> Bench {
    bench_at(baylee_core::preset::RULES_REVISION, seed, cards, seats)
}

/// A game over these cards, one seat per entry (two, or three where a test
/// needs a player who is neither attacking nor attacked): the seats as given,
/// Forests in every library, and every opening hand kept.
pub(super) fn bench<const N: usize>(
    seed: u64,
    cards: Vec<&'static CardDef>,
    seats: [Seat; N],
) -> Bench {
    bench_at(crate::engine::testkit::rules_revision(), seed, cards, seats)
}

/// [`bench`] at rules revision `revision`.
pub(super) fn bench_at<const N: usize>(
    revision: u16,
    seed: u64,
    cards: Vec<&'static CardDef>,
    seats: [Seat; N],
) -> Bench {
    let deck: Vec<DeckEntry> = (0..60).map(|_| entry(forest())).collect();
    let seat = |s: Seat| SeatSpec {
        controller: SeatController::Ai(AIProfile::default()),
        capabilities: baylee_core::preset::SeatCapabilities {
            dev_commands: true,
            see_hidden: false,
        },
        deck: deck.clone(),
        sideboard: vec![],
        commanders: vec![],
        starting_life: s.life,
        starting_hand: Some(s.hand.into_iter().map(entry).collect()),
        starting_battlefield: s.battlefield.into_iter().map(entry).collect(),
        emblems: vec![],
        team: None,
    };
    let preset = GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed,
        house_rules: HouseRules {
            starting_player: Some(0),
            rules_revision: revision,
            ..HouseRules::default()
        },
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: seats.into_iter().map(seat).collect(),
    };
    let mut engine =
        Engine::new(&preset, SyntheticLookup::new(cards)).expect("a game over the bench");
    // Every seat keeps (the synthetic helper answers two).
    while let Pending::Mulligan { player, .. } = engine.pending().clone() {
        engine
            .apply(player, PlayerAction::MulliganKeep)
            .expect("a seat keeps its hand");
    }
    engine
}

// ---------------------------------------------------------------- reading

/// Every object of one card index in one zone.
pub(super) fn objects(engine: &Bench, zone: ZoneLocation, index: u32) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(zone)
        .iter()
        .copied()
        .filter(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == index))
        })
        .collect()
}

/// The one object of this card index in this zone.
#[track_caller]
pub(super) fn the(engine: &Bench, zone: ZoneLocation, index: u32) -> ObjectId {
    let found = objects(engine, zone, index);
    assert_eq!(found.len(), 1, "exactly one {index} in {zone:?}: {found:?}");
    found[0]
}

/// A seat's life total.
pub(super) fn life(engine: &Bench, seat: PlayerId) -> i32 {
    engine.state().players[seat.get() as usize].life
}

/// How many times the triggered ability printed first on `source` has
/// triggered this game — each trigger in these files is its card's
/// ability 0.
///
/// Read off the journal rather than off what the ability did, because a
/// trigger that never went on the stack and one that went on and did
/// nothing end with the same board. The index is asked as well as the
/// source because an *activation* is journalled under the same event: the
/// Raider's own "{0}: deal 1 damage" goes on the stack as its ability 1.
pub(super) fn triggered(engine: &Bench, source: ObjectId) -> usize {
    engine
        .journal()
        .entries()
        .iter()
        .filter(|e| {
            matches!(
                e.event,
                crate::event::GameEvent::AbilityTriggered { source: s, ability_index: 0, .. }
                    if s == source
            )
        })
        .count()
}

/// The offer the seat holding priority has right now.
#[track_caller]
pub(super) fn offer(engine: &Bench) -> (PlayerId, LegalActions) {
    let Pending::Priority { player, legal } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending())
    };
    (player, *legal)
}

// ---------------------------------------------------------------- driving

/// Answers the turn's own questions (priority, empty attacks, no blocks)
/// until `done` holds, and panics on anything else: a question the board
/// under test was not built to ask is a finding, not something to answer.
#[track_caller]
pub(super) fn walk_until(engine: &mut Bench, done: impl Fn(&Bench) -> bool) {
    for _ in 0..600 {
        if done(engine) {
            return;
        }
        let pending = engine.pending().clone();
        assert!(
            walk_past(engine, &pending),
            "unexpected question: {pending:?}"
        );
    }
    panic!("never got there");
}

/// Whether `seat` holds priority in `step` of its own turn with nothing on
/// the stack.
pub(super) fn holds_priority_in(engine: &Bench, seat: PlayerId, step: crate::turn::Step) -> bool {
    engine.state().turn.active == seat
        && engine.state().turn.step == step
        && engine.state().zones.stack_is_empty()
        && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
}

/// Walks to `seat`'s next main phase, holding priority on an empty stack.
#[track_caller]
pub(super) fn to_main(engine: &mut Bench, seat: PlayerId) {
    walk_until(engine, |e| {
        holds_priority_in(e, seat, crate::turn::Step::Main)
            && e.state().turn.phase == Phase::FirstMain
    });
}

/// Passes priority until the stack is empty and `seat` holds priority again.
#[track_caller]
pub(super) fn settle(engine: &mut Bench, seat: PlayerId) {
    walk_until(engine, |e| {
        e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == seat)
    });
}

/// Activates ability `index` of `source` for `seat`, through the offer.
#[track_caller]
pub(super) fn activate(engine: &mut Bench, seat: PlayerId, source: ObjectId, index: u32) {
    let (player, legal) = offer(engine);
    assert_eq!(player, seat, "the seat activating holds priority");
    assert!(
        legal.abilities.contains(&(source, index)),
        "the engine offers ability {index} of {source:?}: {:?}",
        legal.abilities
    );
    engine
        .apply(
            seat,
            PlayerAction::ActivateAbility {
                source,
                ability_index: index,
            },
        )
        .expect("the engine takes the ability it offered");
}

/// Taps every land `seat` controls for its intrinsic mana.
pub(super) fn float_all(engine: &mut Bench, seat: PlayerId) {
    let (player, legal) = offer(engine);
    assert_eq!(player, seat, "the seat tapping holds priority");
    for source in legal.mana_abilities {
        engine
            .apply(seat, PlayerAction::ActivateManaAbility { source })
            .expect("a land taps for its own mana");
    }
}

mod goal_mem_slice_a;
mod granted_emerge;
mod has_dealt_damage;
mod lane_filters;
mod lane_filters_combat;
mod lane_filters_counts;
mod lane_filters_targets;
mod lane_filters_teamwork;
mod lane_values_at_once;
mod lane_values_attached;
mod lane_values_auras;
mod lane_values_copies;
mod lane_values_counts;
mod lane_values_damage;
mod lane_values_destroyed;
mod lane_values_exact_loss;
mod lane_values_exiled_cost;
mod lane_values_experience;
mod lane_values_last_known;
mod lane_values_life;
mod lane_values_mana;
mod lane_values_payments;
mod lane_values_players_counted;
mod lane_values_redirect;
mod lane_values_returns;
mod lane_values_sacrifice;
mod lane_values_shields;
mod lane_values_skips;
mod lane_values_spells;
mod lane_values_spread;
mod lane_values_this_way;
mod lane_values_thresholds;
mod lane_values_tied_copies;
mod lane_values_tokens;
mod mech_engine_gaps_w29;

/// `n` mana of `color` in the pool of `seat`, and what it can do with it.
pub(super) fn add_pool(
    engine: &mut Bench,
    seat: PlayerId,
    color: baylee_core::mana::ManaColor,
    n: u32,
) {
    engine.state.players[usize::from(seat.get())]
        .mana_pool
        .add(color, n);
    engine.refresh_offer();
}

/// `card` put into the graveyard of its owner `seat`.
pub(super) fn move_to_graveyard(engine: &mut Bench, seat: PlayerId, card: ObjectId) {
    let _ = engine.state.move_object(
        card,
        ZoneLocation::Graveyard(seat),
        crate::zone::ZonePosition::Top,
        crate::event::Cause::Effect,
    );
    engine.refresh_offer();
}
mod newsets_tokens_instead;
mod shuffle_searched;
mod whom_a_trigger_means;
