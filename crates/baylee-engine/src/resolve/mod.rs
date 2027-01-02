//! Effect resolution: the op interpreter.
//!
//! Spells and abilities resolve by running their [`Effect`] list through a
//! small continuation machine: operations that need a player choice
//! (searches, scry) suspend into a `Pending::ChooseCards` and resume on the
//! answer. Everything runs through the normal event pipeline, so the
//! journal stays complete.

use crate::choice::{ArrangePile, ArrangePlace, ArrangePrompt, ChoicePrompt, Pending, YesNoPrompt};
use crate::engine::cost_wizard;
use crate::eval;
use crate::event::{Cause, DamageTarget, GameEvent};
use crate::object::{Characteristics, GameObject, ObjectKind};
use crate::sba;
use crate::state::GameState;
use crate::zone::{ZoneLocation, ZonePosition};
use baylee_cards_dsl::{Amount, CostPart, Effect, PlayerRel, SearchDest, TargetSlot, TargetSpec};
use baylee_core::color::ColorSet;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaColor;
use smallvec::SmallVec;

mod after_entry;
mod ask_players;
mod attachments;
mod battle_defeat;
mod behold;
mod bird_entry;
mod by_name;
mod exiled_with;
pub(crate) mod lane_mixed2;
mod library_place;
mod names;
mod outside;
mod own_mana_cost;
mod spell_detour;
pub(crate) mod wave4_combat;
pub use names::resume_name;
pub(crate) use wave4_combat::{
    creatures_may_join_combat, finish_enter_attacking, finish_sneak_enter_attacking,
};
mod chosen;
pub(crate) mod clash;
mod class;
mod colors;
mod conditional_grants;
mod continuous_subjects;
mod control;
mod control_choice;
mod control_observers;
mod copying;
mod damage_returns;
mod damage_together;
pub(crate) mod for_each;
mod joint_choice;
mod joint_payment;
mod one_event;
mod wave10b;
mod wave12a;
mod wave13a;
mod wave14d;
mod wave14f;
mod wave18c;
pub(crate) use wave14f::finish_variable_mana;
pub(crate) use wave18c::counter_on_reveal;
mod wave15b;
mod weakest;
use copying::{copy_spell, copy_target_ability};
mod coin;
pub mod coin_stakes;
#[cfg(test)]
mod coin_stakes_tests;
mod combat_watches;
mod counter_removal;
mod counters;
mod creature_type;
#[cfg(test)]
mod creature_type_tests;
mod deeds_instead;
mod delayed_general;
mod delayed_returns;
pub(crate) mod departed;
mod destruction_receipts;
mod draw_debts;
mod emblem;
mod equalize;
pub(crate) mod exile_counters;
mod explore;
mod future_attacks;
mod graveyard_choice;
mod greatest_exchange;
mod keep_one_of_each;
#[cfg(test)]
mod keep_one_of_each_tests;
mod landwalk;
mod target_groups;
pub(crate) mod unless_paid;
mod untap_suppression;
pub use damage_together::{printed_width, program};
pub(crate) use extra_turns::apply_rules as apply_turn_rules;
pub(crate) use immediate::REPEAT_CAP;
pub use landwalk::resume_with_subtype;
pub use lane_effects::resume_with_card_type;
mod any_player_payment;
mod attacking_tokens;
mod blocked_returns;
mod grant_about;
mod half_damage;
pub(in crate::resolve) mod lane_effects;
mod lane_effects2;
mod library_ends;
mod library_finds;
mod life;
pub(crate) mod linked_counters;
mod linked_permanents;
pub mod loot;
mod mana;
pub(crate) mod mana_life_payment;
mod milling;
mod move_remembered;
pub(crate) mod next_spell;
mod reanimation;
mod reflexive;
pub(crate) mod remembered;
pub(crate) use remembered::{
    RememberedObject, matches_remembered_filter, remembered_amount, remembered_controllers,
    remembered_opponents, remembered_owners, remembered_players_live, unremembered_players,
};
mod airbend;
mod alike;
mod any_player_pays;
mod pick_each;
mod play_remembered;
mod regeneration;
mod reselect_attacked;
pub use reselect_attacked::resume_reselected_player;
mod retarget;
pub(crate) use retarget::refresh_change;
mod reveal_put;
mod source_color;
pub(crate) mod subjects;
mod this_way;
mod token_choices;
pub(crate) mod token_offer;
mod top_card;
mod top_cards;
mod unspent;
mod would_destroy;
pub use subjects::{Asked, ModalTargetStep, ModeTargets, SubjectContext};
mod amass;
mod card_copies;
mod empower;
mod sacrifices;
#[cfg(feature = "test-support")]
pub mod tokens;
#[cfg(not(feature = "test-support"))]
pub(crate) mod tokens;
mod wave18b;
pub(crate) mod wave3_ops;
mod zones;

mod animate;
mod answers;
mod awaiting;
mod choices;
mod discard;
mod river;
pub use discard::{DiscardReveal, DiscardThen};
use discard::{discard_or_ask, resume_discard_destination};
mod counter_move;
pub(crate) mod dice;
mod dig;
mod directed_search;
#[cfg(test)]
mod directed_search_tests;
mod discard_any;
pub mod dungeon;
mod event_actions;
mod exile_hands;
mod hand_transfer;
mod immediate;
pub(crate) mod linked_reanimation;
mod meld;
pub(crate) mod mutate;
mod paradigm;
mod permissions;
mod piles;
mod player_number_choices;
pub(crate) mod price_together;
mod private_hand;
#[cfg(test)]
mod private_hand_tests;
mod private_library;
#[cfg(test)]
mod private_library_tests;
pub mod proliferate;
mod put_blocking;
mod repeated_graveyard_choice;
#[cfg(test)]
mod repeated_graveyard_tests;
mod repeated_payment;
#[cfg(test)]
mod reveal_search_tests;
mod set_state;
pub mod tap_energy;
pub(crate) mod tap_group;
mod tapped_mana;
pub mod time_travel;
use permissions::grant_play;
mod active;
mod each_search;
mod extra_turns;
mod graveyard_top;
pub(crate) mod hidden_exile;
mod planes2009;
pub(crate) mod play_cards;
pub(crate) mod player_loses;
mod resume;
mod search;
pub(crate) use search::forbidden as search_forbidden;
mod search_group;
mod search_revealed;
mod settle;
mod several_players;
mod shared_land;
mod upgrade;
pub(crate) mod vote;
pub use for_each::HeldChoice;
pub use vote::{Ballot, OptionBallot};

pub use answers::*;
pub use awaiting::*;
use choices::exec_choice;
use immediate::exec_immediate;
pub use piles::*;
pub use resume::*;
use search::{
    Search, begin_search, bottom_in_random_order, find_for, put_found, reveal_until, within,
};

/// "Untap enchanted creature", "regenerate enchanted creature": what an
/// Aura's own ability does to its host, which it names without targeting.
#[cfg(test)]
mod host_tests;

/// Twiddle's "tap or untap": a tapped target untaps and an untapped one taps.
#[cfg(test)]
mod toggle_tests;

/// A resolving permanent exchanges control with its target indefinitely.
#[cfg(test)]
mod source_exchange_tests;

/// Mana Short: "tap all lands target player controls and that player loses
/// all unspent mana". The player is the resolution's chosen one, and
/// nothing of anybody else's is touched.
#[cfg(test)]
mod mana_short_tests;

/// Disintegrate's "it can't be regenerated this turn" (CR 701.19c): the
/// resolution records the target as it is now, and a later destruction —
/// lethal damage, which no card calls unregeneratable — goes through the
/// shield it already had.
#[cfg(test)]
mod no_regeneration_tests;

/// Wheel of Fortune, Timetwister and Natural Selection: whole hands and
/// graveyards moved for each player named, and another player's library
/// looked at and ordered by the ability's controller.
#[cfg(test)]
mod whole_zone_tests;

/// "You may pay {1}. If you do, you gain 1 life" and its mirror, "… unless
/// you pay {1}": one question, one payment, and the effects on opposite
/// answers.
#[cfg(test)]
mod price_tests;

#[cfg(test)]
mod bound_now_tests;

/// Nothing a resolution would create for its controller is created once
/// they have left the game (CR 800.4d), though the resolution goes on
/// without them (CR 608.2m).
#[cfg(test)]
mod created_for_the_departed_tests;

#[cfg(test)]
mod counted_choice_tests;

#[cfg(test)]
mod controller_of_target_tests;
#[cfg(test)]
mod ice_combat_tests;

#[cfg(test)]
mod copied_decisions_tests;
#[cfg(test)]
mod protection_color_tests;

pub use control::resume_control_choice;
pub(crate) use life::{refresh_damage, resume_damage};
/// Which colours a mana source can produce right now, at this board.
///
/// Exported because `baylee-gamehost` projects the answer into the view
/// (`PublicObject::board_mana`) and a client cannot work it out: a Reflecting
/// Pool's colours are the union of `produced_colors` over one side's lands,
/// which is a *projected* characteristic no registry carries, and a Command
/// Tower's are its controller's commanders' identity. A second copy of either
/// fold would be a second answer, and the one that disagreed would be a
/// permanent the planner counts on and the engine refuses.
///
/// This is the same function [`add_mana`](mana) calls on the way to handing
/// the mana out, which is the whole point of exporting it rather than writing
/// a projection beside it.
pub use mana::{
    LandProduction, colors_of, colors_of_among, each_color_among, noted_activation_mana,
    noted_colors,
};

/// A running effect resolution (continuation).
#[derive(Clone, Debug)]
pub struct Resolution {
    /// The source permanent/spell of the effect.
    pub source: ObjectId,
    /// The stack object being resolved (spell or ability).
    pub on_stack: ObjectId,
    /// Controlling player.
    pub controller: PlayerId,
    /// Flattened effect operations.
    pub effects: Vec<Effect>,
    /// Program counter.
    pub pc: usize,
    /// Targets chosen at cast/activation.
    pub targets: SmallVec<[ObjectId; 2]>,
    /// Targets chosen for a second instance of the word "target", read
    /// through [`baylee_cards_dsl::TargetSlot::Second`] and by nothing that
    /// reads `targets` — see `GameObject::second_targets`.
    pub second_targets: SmallVec<[ObjectId; 1]>,
    /// X value, if any.
    pub x: Option<u32>,
    /// Chosen target player, if any.
    pub chosen_player: Option<PlayerId>,
    /// Players chosen as *targets* ("any target", CR 115.4).
    ///
    /// Distinct from `chosen_player`, which is the single player a
    /// `TargetSpec::AnyPlayer` names: this list rides alongside `targets`
    /// as the other half of one mixed choice, so a spell that hits two
    /// any-targets can hit two players.
    pub target_players: baylee_core::ids::SeatSet,
    /// The object the triggering event was about (event-driven triggers).
    pub event_object: Option<ObjectId>,
    /// Production captured by the triggering mana event.
    pub event_mana: Option<crate::trigger::EventMana>,
    /// The suspended choice, if any.
    pub awaiting: Option<AwaitingOp>,
    /// Whether the thing being resolved said "target" at all.
    ///
    /// [`Filter::This`](baylee_cards_dsl::Filter::This) names two different
    /// objects and this is what tells them apart: the *source* for an ability
    /// that never targeted ("this creature gets +2/+2 until end of turn") and
    /// the *target* for one that did. An empty `targets` used to mean the
    /// first of those unconditionally, which was safe only for as long as a
    /// targeted ability could never resolve without a target. "Up to one
    /// target" makes that reachable, and Karn, the Great Creator's `+1`
    /// activated with nothing to point at animated *Karn*, set his power and
    /// toughness to a mana value nobody had chosen, and the next state-based
    /// check swept the walker into the graveyard.
    pub targeted: bool,
    /// Whether this is a mana ability resolving off the stack (CR 605.3b).
    ///
    /// It changes what happens when the resolution *finishes*: there is no
    /// stack object to finalize, and its controller keeps priority.
    pub mana_ability: bool,
    /// The permanent whose ability an earlier effect of *this* resolution
    /// countered.
    ///
    /// Tishana's Tidebinder is one sentence in two effects — counter the
    /// ability, then strip the permanent it came from — and the second half
    /// has no way of its own to name that permanent: both read the same
    /// target, and an ability that has been countered ceases to exist
    /// (CR 701.6a), so the lookup finds nothing. It found nothing for as
    /// long as the card existed, and the rider had never once fired. The
    /// counter writes the answer down here on its way past instead, which
    /// is what makes the pair independent of the order the card lists them
    /// in.
    ///
    /// The incarnation the ability came from, not the bare handle: a
    /// permanent that left and came back while the counter waited is another
    /// object (CR 400.7).
    pub countered_source: Option<baylee_core::ids::DamageSourceRef>,
    /// What this resolution's targets looked like when it began.
    ///
    /// CR 608.2h: an effect that needs information about an object which is
    /// no longer in the zone it was expected to be in uses that object's
    /// *last known information*. A resolution expects its targets where they
    /// were when it started, so that is when the snapshot is taken — by
    /// [`run`], once, on the first pass, which is why the field is an
    /// `Option` and not an empty `Vec` that a re-entry after a player choice
    /// would refill from the wrong moment.
    ///
    /// It is `None` at every construction site for the same reason: nothing
    /// but `run` may decide when "the resolution began" was.
    pub target_lki: Option<Vec<TargetLki>>,
    /// Exact subject followed only through this resolution's own public-zone moves.
    pub subject: SubjectContext,
    /// Frozen effective words of this spell or ability.
    pub text: crate::text_changes::TextChangeMap,
    /// Where the effects of the second targeting mode of a spell cast with
    /// several modes begin (CR 700.2a, `progress::modal_program`), counted
    /// as the ops of the program still to run there: at that point
    /// `targets` becomes what that mode chose, the spell's second instance
    /// of the word "target". Its first mode's effects read the first
    /// instance up to there. `None` for everything else.
    ///
    /// Counted from the end and not as a program counter because the one
    /// thing that rewrites a program, a nested list that stops for a
    /// question ([`run_nested_with`]), replaces the op at the counter with
    /// what the nested list has left and moves everything after it; what
    /// is left after the point stays exactly what it was.
    ///
    /// `target_lki` includes both groups, so later instructions can still
    /// identify each targeted object's original incarnation and controller.
    pub retarget_left: Option<usize>,
    /// Connive/recruit state held while their draws may be replaced.
    pub loot: Option<Box<loot::Loot>>,
    /// Multi-stage coin contest, retained through life-gain draw replacements.
    pub coin_stake: Option<Box<coin_stakes::CoinStake>>,
    /// An instruction that does something to "the card drawn" whose draw
    /// had to wait for its replacements (`GameState::draws_to_offer`): how
    /// many cards had been drawn this turn and how many waiting draws had
    /// been replaced when it drew. It runs again once the draw is settled,
    /// and acts only on a card drawn plainly (CR 614.11b).
    pub draw_watch: Option<(usize, u32)>,
    /// Where "this way" (`Amount::ThisWay`) starts counting in the journal
    /// when an instruction narrowed it to one pass of a repeated process
    /// (`Effect::RepeatWhile`); `None` counts from the resolution's start.
    pub this_way_from: Option<usize>,
}

impl Resolution {
    /// Keep a private search's chosen Aura in view for its searcher while
    /// that same player chooses the host. The unchosen library stays hidden.
    pub(crate) fn inspected_aura_for(
        &self,
        state: &GameState,
        asked: Option<PlayerId>,
    ) -> Option<&ObjectId> {
        let Some(AwaitingOp::Entry {
            after: Some(after_entry::AfterEntry::ShuffleAfterForeignFind { searcher, find, .. }),
            ..
        }) = &self.awaiting
        else {
            return None;
        };
        (asked == Some(*searcher)
            && state.entries.choosing_aura_host() == Some(find.object)
            && state.object(find.object).is_some_and(|object| {
                object.zone == crate::zone::Zone::Library && object.version == find.version
            }))
        .then_some(&find.object)
    }

    /// Choices already made by earlier players during a sequential APNAP
    /// selection whose outcome happens simultaneously (CR 101.4b, CR 101.4d).
    pub(crate) fn held_choices(&self, state: &GameState) -> Vec<HeldChoice> {
        if let Some(count) = self.subject.counted.as_deref() {
            return count.held_choices(state);
        }
        let mut op = self.awaiting.as_ref();
        if let Some(AwaitingOp::DiscardDestination {
            then: DiscardThen::Choice { op: inner, .. },
            ..
        }) = op
        {
            op = Some(inner.as_ref());
        }
        match op {
            Some(AwaitingOp::DungeonTax(tax)) => tax.held_choices(state),
            Some(AwaitingOp::JointChoice(selection)) => selection.held_choices(state),
            Some(AwaitingOp::JointPayment(payments)) => payments.held_choices(state),
            Some(AwaitingOp::Equalize(selection)) => selection.held_choices(state),
            Some(AwaitingOp::KeepOneOfEach(selection)) => selection.held_choices(state),
            Some(AwaitingOp::DestroyChosen { chosen, .. }) => {
                chosen::held_choices(state, chosen, crate::event::ChosenAction::Destroy)
            }
            Some(
                AwaitingOp::SacrificeFilter { chosen, .. }
                | AwaitingOp::SacrificeAnyNumber { chosen, .. },
            ) => chosen::held_choices(state, chosen, crate::event::ChosenAction::Sacrifice),
            Some(AwaitingOp::ReturnChosen { chosen, .. }) => {
                chosen::held_choices(state, chosen, crate::event::ChosenAction::ReturnToHand)
            }
            Some(AwaitingOp::DiscardChain { selected, .. }) => selected
                .iter()
                .filter(|&&(card, player)| {
                    state
                        .zones
                        .list(crate::zone::ZoneLocation::Hand(player))
                        .contains(&card)
                })
                .map(|&(_, player)| HeldChoice {
                    player,
                    object: None,
                    action: crate::event::ChosenAction::Discard,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The full resumable program and captured operands, excluding the pending
    /// operation whose payload is fingerprinted by its owning continuation.
    pub(crate) fn program_fingerprint(&self) -> u64 {
        let mut hash = crate::state::structural_fingerprint(&(
            (
                self.source,
                self.on_stack,
                self.controller,
                &self.effects,
                self.pc,
            ),
            (
                &self.targets,
                &self.second_targets,
                self.x,
                self.chosen_player,
                self.target_players,
            ),
            (
                self.event_object,
                self.event_mana.map(crate::trigger::EventMana::key),
                self.targeted,
                self.mana_ability,
                self.countered_source.map(|source| source.object),
                self.text,
                self.retarget_left,
                &self.loot,
                self.draw_watch,
                self.this_way_from,
            ),
        ));
        hash = hash
            .wrapping_mul(31)
            .wrapping_add(self.subject.fingerprint());
        if let Some(contest) = &self.coin_stake {
            hash = hash
                .wrapping_mul(31)
                .wrapping_add(crate::state::structural_fingerprint(contest));
        }
        if let Some(targets) = &self.target_lki {
            hash = hash.wrapping_mul(31).wrapping_add(1);
            for target in targets {
                hash = hash
                    .wrapping_mul(31)
                    .wrapping_add(crate::state::structural_fingerprint(&(
                        target.id,
                        target.version,
                        target.controller,
                        crate::state::characteristics_fingerprint(&target.chars),
                    )));
            }
        }
        hash
    }
}

/// One target as it last existed where the resolution expected it.
///
/// The `version` is the discriminator and the whole of the fix: `version`
/// is bumped in exactly one place, `GameState::move_object`, so "the object
/// has a different version than when this resolution started" *is* "the
/// object is no longer in the zone the effect expected it in". A reader that
/// took the snapshot unconditionally would answer with stale information for
/// the opposite shape — an effect list that changes a permanent and then
/// reads it, still on the battlefield, which Inspirit Flagship Vessel does.
#[derive(Clone, Debug)]
pub struct TargetLki {
    /// The target this describes.
    pub id: ObjectId,
    /// Its `version` when the resolution began.
    pub version: u32,
    /// Controller before the target left its expected zone.
    pub controller: PlayerId,
    /// Its characteristics when the resolution began.
    pub chars: crate::object::Characteristics,
}

/// The exact permanent whose continuous effect granted the ability on the
/// stack. The reference survives both the recipient's and the grantor's
/// departure, so effects never mistake a later incarnation for the donor.
pub(super) fn granted_source(
    state: &GameState,
    on_stack: ObjectId,
) -> Option<baylee_core::ids::DamageSourceRef> {
    state
        .object(on_stack)?
        .riders
        .iter()
        .find_map(|rider| match rider {
            crate::object::Rider::GrantedSource(reference) => Some(*reference),
            _ => None,
        })
}

/// Identity and departure power retained for the triggering event's object.
pub(crate) fn event_object_identity(state: &GameState, res: &Resolution) -> Option<(u32, i16)> {
    if let Some((reference, power)) = res.subject.event_identity() {
        return Some((reference.version, power));
    }
    state
        .object(res.on_stack)?
        .riders
        .iter()
        .find_map(|r| match r {
            crate::object::Rider::EventObjectIdentity(version, power) => Some((*version, *power)),
            _ => None,
        })
}

/// The object of the event as the trigger saw it: that incarnation, wherever
/// it is by now (CR 608.2h).
fn event_object_as_seen<'a>(state: &'a GameState, res: &Resolution) -> Option<&'a GameObject> {
    let event = res.event_object?;
    let version = event_object_identity(state, res).map(|(version, _)| version);
    state
        .damage_source(event, version)
        .or_else(|| state.object_or_departed(event))
}

/// The source incarnation an ability captured, independent of later moves.
pub(crate) fn source_version(state: &GameState, res: &Resolution) -> Option<u32> {
    if let Some(version) = res.subject.source_version {
        return Some(version);
    }
    state
        .object(res.on_stack)?
        .riders
        .iter()
        .find_map(|r| match r {
            crate::object::Rider::AbilitySourceVersion(version) => Some(*version),
            _ => None,
        })
        .or_else(|| {
            state
                .recorded_ability_source(res.on_stack)
                .map(|r| r.version)
        })
}

/// Identifies the card imposing a resolving mana payment, including last-known sources.
pub(crate) fn payment_for(state: &GameState, res: &Resolution) -> crate::casting::SpendFor {
    let source = source_version(state, res)
        .map(|version| baylee_core::ids::DamageSourceRef {
            object: res.source,
            version,
        })
        .or_else(|| state.source_identity(res.source));
    // The same test `Filter::HasCumulativeUpkeep` asks, so mana spendable
    // only on cumulative upkeep pays exactly the abilities that filter sees.
    if baylee_cards_dsl::Effect::is_cumulative_upkeep(&res.effects) {
        return crate::casting::SpendFor::CumulativeUpkeep(source);
    }
    source.map_or(
        crate::casting::SpendFor::Other,
        crate::casting::SpendFor::OtherFrom,
    )
}

/// The permanent an Aura's or an Equipment's ability means by "enchanted
/// creature" or "equipped creature" as it resolves: the source's host now,
/// or the host it had as it left (CR 113.7a, CR 608.2h), which is the only
/// one an Aura sacrificed to pay for the ability has (Thrull Retainer,
/// Briar Shield). `None` where neither is on the battlefield.
pub(crate) fn attached_host(state: &GameState, res: &Resolution) -> Option<(ObjectId, u32)> {
    crate::eval::attached_for_ability(
        state,
        res.source,
        source_version(state, res),
        source_attachment_lki(state, res.on_stack),
    )
    .map(|host| (host.id, host.version))
}

/// Attachment captured when a waiting ability's source left the battlefield.
pub(crate) fn source_attachment_lki(
    state: &GameState,
    on_stack: ObjectId,
) -> Option<(ObjectId, u32)> {
    let riders = &state.object(on_stack)?.riders;
    let host = riders.iter().find_map(|rider| match rider {
        crate::object::Rider::SourceAttachmentLki(id) => Some(*id),
        _ => None,
    })?;
    let version = riders.iter().find_map(|rider| match rider {
        crate::object::Rider::SourceAttachmentVersion(version) => Some(*version),
        _ => None,
    })?;
    Some((host, version))
}

/// What an effect on [`Filter::This`](baylee_cards_dsl::Filter::This)
/// registers against: its exact current subject, including a public-zone
/// successor found by this resolution (CR 400.7j).
///
/// An ability that never said "target" is not removed when its object goes
/// (CR 115.1d; CR 608.2b checks targets only), so prowess on a token that
/// died in response still resolves. The token has ceased to exist
/// (CR 704.5d), and an effect that modifies characteristics fixes the
/// objects it affects as it begins (CR 611.2c): none. So it registers
/// nothing, as an ability that said "target" and got none does (#236).
///
/// Nor does it register against a phased-out permanent: a continuous effect
/// from a resolution leaves one out of its set, and "this includes
/// continuous effects that reference the permanent specifically"
/// (CR 702.26e).
pub(crate) fn this_to_affect(state: &GameState, res: &Resolution) -> Option<ObjectId> {
    subjects::this(state, res)
        .filter(|r| subjects::is_current(state, *r))
        .map(|r| r.object)
}

/// Whether the source is the tapped permanent it was when the ability was
/// put on the stack, for a "for as long as this remains tapped" about to
/// begin (CR 611.2b).
pub(super) fn source_still_tapped(state: &GameState, res: &Resolution) -> bool {
    !source_has_left(state, res)
        && state.object(res.source).is_some_and(|o| {
            o.zone == crate::zone::Zone::Battlefield
                && o.status.contains(crate::object::Status::TAPPED)
                && !o.status.contains(crate::object::Status::PHASED_OUT)
        })
}

/// Whether the permanent this resolution's ability came from has left the
/// battlefield since, also where it is back: what came back is a new object
/// (CR 400.7). A phased-out one has not left.
///
/// The stack object wrote it down if the source went while it waited there
/// (`GameObject::source_power_lki`). An ability that triggered, saw its
/// source go and only then went on the stack knows it by the incarnation it
/// triggered from.
pub(super) fn source_has_left(state: &GameState, res: &Resolution) -> bool {
    let wrote_it_down = state
        .object(res.on_stack)
        .is_some_and(|ability| ability.source_power_lki.is_some());
    // COMPAT(rules_revision 6): below it only what the stack object wrote
    // down counted, so such an ability acted for the object that came back.
    wrote_it_down
        || (state.rules_revision >= 6
            && subjects::source(state, res).is_some_and(|source| {
                state
                    .object(source.object)
                    .is_none_or(|now| now.version != source.version)
            }))
}

/// Whether `condition` is "if this is on the battlefield" and the permanent
/// the ability came from left it while the ability waited. What stands there
/// now is a new object (CR 400.7), so "until this leaves the battlefield" has
/// ended before it began and moves nothing (CR 610.3b).
fn asks_for_a_source_that_left(
    state: &GameState,
    res: &Resolution,
    condition: baylee_cards_dsl::Condition,
) -> bool {
    // COMPAT(rules_revision 6): below it the object that came back answered
    // for the one that had left.
    state.rules_revision >= 6
        && matches!(
            condition,
            baylee_cards_dsl::Condition::SourceInZone(baylee_cards_dsl::ZoneRef::Battlefield)
        )
        && source_has_left(state, res)
}

/// Whether `you` still control the permanent this resolution's ability came
/// from, as the object it was then ([`source_has_left`]).
pub(super) fn source_still_yours(state: &GameState, res: &Resolution, you: PlayerId) -> bool {
    !source_has_left(state, res)
        && state
            .object(res.source)
            .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield && o.controller == you)
}

/// What earthbend makes of its land (CR 701.66a): "a 0/0 land creature
/// with haste in addition to its other types". Three modifiers in three
/// layers (4, 7b and 6), one effect each, sharing one timestamp.
static EARTHBEND_ANIMATION: [baylee_cards_dsl::Modifier; 3] = [
    baylee_cards_dsl::Modifier::AddType(baylee_core::types::TypeSet::CREATURE),
    baylee_cards_dsl::Modifier::SetPT(0, 0),
    baylee_cards_dsl::Modifier::AddKeyword(baylee_cards_dsl::KeywordSet::HASTE),
];

/// Earthbend's delayed trigger (CR 701.66a): "return it to the battlefield
/// tapped under your control", "it" being the land that just died or was
/// exiled.
static EARTHBEND_RETURN: &[Effect] = &[Effect::ReturnToBattlefieldTapped {
    target: TargetSpec::EventObject,
}];

/// The first target's mana value, as the effect asking is entitled to see
/// it: [`target_chars`]'s, so X counts as chosen on the stack and as 0
/// anywhere else (CR 202.3e), and a target the resolution has moved is read
/// as it was where the resolution found it (CR 608.2h).
///
/// It used to read the card's own `x_value` for X wherever the card was.
/// A permanent keeps that number for its enter replacement, so Divine
/// Offering on a Chalice of the Void cast for one gained two life for a
/// mana value of zero. Mana Drain asked the projection instead, after its
/// own first sentence had put the spell in the graveyard, where X is 0: a
/// spell cast for X paid its printed cost (31.10.2026). One answer for both.
pub(super) fn target_mana_value(res: &Resolution, state: &GameState) -> u32 {
    target_chars(res, state).map_or(0, crate::object::Characteristics::mana_value)
}

pub(super) fn total_targets_mana_value(res: &Resolution, state: &GameState) -> u32 {
    res.targets.iter().copied().fold(0_u32, |acc, id| {
        acc.saturating_add(
            target_chars_of(res, state, id).map_or(0, crate::object::Characteristics::mana_value),
        )
    })
}

/// The first target's characteristics, as the effect asking is entitled to
/// see them (CR 608.2h).
///
/// Live while the object is still where the resolution left it, and the
/// snapshot [`run`] took once it is not. Swords to Plowshares is the card
/// that needs the second half: it exiles the creature and *then* reads its
/// power, and an object outside the battlefield reads its printed `base`,
/// because `move_object` clears the projection cache and the refresh pass
/// revisits only the battlefield and the stack. A Llanowar Elves with a
/// +1/+1 counter on it gained its controller one life instead of two — for
/// as long as the card has existed, the cache clear being older than every
/// entry that touches it.
fn target_chars<'a>(
    res: &'a Resolution,
    state: &'a GameState,
) -> Option<&'a crate::object::Characteristics> {
    let id = res.targets.first().copied()?;
    target_chars_of(res, state, id)
}

/// What a filter's "it" is: the first target, or the object of the event.
fn reference_chars<'a>(
    res: &'a Resolution,
    state: &'a GameState,
) -> Option<&'a crate::object::Characteristics> {
    target_chars(res, state).or_else(|| {
        res.event_object
            .and_then(|id| state.object(id))
            .map(GameObject::characteristics)
    })
}

fn target_chars_of<'a>(
    res: &'a Resolution,
    state: &'a GameState,
    id: ObjectId,
) -> Option<&'a crate::object::Characteristics> {
    let obj = state.object(id);
    let known = res
        .target_lki
        .as_ref()
        .and_then(|lki| lki.iter().find(|l| l.id == id));
    match (obj, known) {
        // Still the same object in the same zone: nothing is lost by asking
        // it, and an effect list that changed it wants the change.
        (Some(obj), Some(known)) if obj.version == known.version => Some(obj.characteristics()),
        (_, Some(known)) => Some(&known.chars),
        (Some(obj), None) => Some(obj.characteristics()),
        (None, None) => None,
    }
}

impl Resolution {
    /// The exact text captured by this resolving spell or ability.
    pub(crate) fn rule_context(&self) -> crate::text_changes::RuleContext {
        crate::text_changes::RuleContext {
            source: self.source,
            text: self.text,
            resolved_name: self
                .subject
                .called
                .or_else(|| self.subject.named.map(|(_, name)| name)),
            resolved_subtype: self.subject.chosen_subtype,
            // A relational filter's object: the first target, else the
            // triggering event's object (Glyph of Doom's delayed trigger
            // remembers its Wall as that).
            reference: self.targets.first().copied().or(self.event_object),
            event_mana_value: None,
            event_amount: None,
        }
    }

    /// Chosen color for this resolution: resolution-time choice first, else the
    /// exact originating source incarnation's `chosen_color` (including LKI in
    /// `state.damage_sources` after source removal or blink, CR 113.7a).
    pub(crate) fn source_chosen_color(&self, state: &GameState) -> Option<ManaColor> {
        self.subject.chosen_color.or_else(|| {
            if let Some(version) = source_version(state, self) {
                let reference = baylee_core::ids::DamageSourceRef {
                    object: self.source,
                    version,
                };
                if let Some(obj) = state.source_object(reference) {
                    return obj.chosen_color;
                }
            }
            state.object(self.source).and_then(|obj| obj.chosen_color)
        })
    }

    /// Chosen creature subtype for this resolution: resolution-time choice
    /// first, else the exact originating source incarnation's `chosen_subtype`.
    pub(crate) fn source_chosen_subtype(
        &self,
        state: &GameState,
    ) -> Option<baylee_core::ids::SubtypeId> {
        self.subject.chosen_subtype.or_else(|| {
            if let Some(version) = source_version(state, self) {
                let reference = baylee_core::ids::DamageSourceRef {
                    object: self.source,
                    version,
                };
                if let Some(obj) = state.source_object(reference) {
                    return obj.chosen_subtype;
                }
            }
            state.object(self.source).and_then(|obj| obj.chosen_subtype)
        })
    }
}

/// Amount evaluation with target context ([`Amount::TargetPower`]).
/// What a cost sacrificed, as `object`'s payment recorded it (CR 608.2h):
/// its mana value, power or toughness for the three `Sacrificed*` amounts,
/// 0 for none and for a negative power or toughness.
pub(crate) fn sacrificed_amount(object: Option<&GameObject>, amount: &Amount) -> u32 {
    let Some(lki) = object
        .and_then(|o| o.paid.as_ref())
        .and_then(|p| p.sacrificed_lki)
    else {
        return 0;
    };
    sacrificed_value(lki, amount)
}

fn sacrificed_value(lki: crate::object::SacrificedLki, amount: &Amount) -> u32 {
    match amount {
        Amount::SacrificedPower => u32::try_from(lki.power).unwrap_or(0),
        Amount::SacrificedToughness => u32::try_from(lki.toughness).unwrap_or(0),
        _ => lki.mana_value,
    }
}

#[allow(clippy::too_many_lines)] // one arm per resolution-only amount
pub(super) fn amount2(amount: &Amount, state: &GameState, you: PlayerId, res: &Resolution) -> u32 {
    use baylee_cards_dsl::Filter;
    // "If this permanent is saddled" and "if it has N counters" are
    // tests on the source, even when written as a count of one object.
    // COMPAT(rules_revision 9): only a live permanent could count.
    if state.rules_revision >= 9
        && let Amount::CountOf {
            filter:
                Filter::And(
                    [
                        Filter::This,
                        property @ (Filter::Saddled | Filter::CountersAtLeast(..)),
                    ],
                ),
            zone: baylee_cards_dsl::ZoneSel::Battlefield,
        } = amount
        && let Some(version) = source_version(state, res)
        && let Some(source) = state.damage_source(res.source, Some(version))
        && source.zone == crate::zone::Zone::Battlefield
    {
        return u32::from(eval::matches_with_context(
            property,
            state,
            source,
            you,
            res.rule_context(),
        ));
    }
    if matches!(
        amount,
        Amount::CountOf { .. } | Amount::GreatestManaValueAmong(_)
    ) && let Some(value) =
        eval::departed_equipment(amount, state, res.source, source_version(state, res))
    {
        return value;
    }
    match amount {
        Amount::CountersOnSource(kind) => state
            .damage_source(res.source, source_version(state, res))
            .map_or(0, |object| u32::from(object.counters.get(*kind))),
        Amount::TotalCountersOnSource => state
            .damage_source(res.source, source_version(state, res))
            .map_or(0, |object| object.counters.count(None)),
        Amount::DistinctCounterKindsOnSource => state
            .damage_source(res.source, source_version(state, res))
            .map_or(0, |object| {
                u32::try_from(object.counters.iter().filter(|&(_, n)| n > 0).count())
                    .unwrap_or(u32::MAX)
            }),
        Amount::HighestOpponentHandSize => eval::highest_opponent_hand_size(state, you),
        Amount::SourcePower => state
            .damage_source(res.source, source_version(state, res))
            .and_then(|source| source.characteristics().power)
            .map_or(0, |power| power.max(0) as u32),
        Amount::SourceToughness => state
            .damage_source(res.source, source_version(state, res))
            .and_then(|source| source.characteristics().toughness)
            .map_or(0, |toughness| toughness.max(0) as u32),
        Amount::DiscardedManaValue => state
            .object(res.on_stack)
            .and_then(|o| o.paid.as_ref())
            .map_or(0, |paid| {
                paid.discarded
                    .iter()
                    .filter_map(|&card| state.source_object(card))
                    .fold(0u32, |acc, obj| {
                        acc.saturating_add(obj.characteristics().mana_value())
                    })
            }),
        Amount::AttachedPower => eval::attached_for_ability(
            state,
            res.source,
            source_version(state, res),
            source_attachment_lki(state, res.on_stack),
        )
        .and_then(|host| host.characteristics().power)
        .map_or(0, |power| u32::try_from(power.max(0)).unwrap_or(0)),
        Amount::EventCounters(kind) => event_counters(state, res, Some(*kind)),
        Amount::EventCountersTotal => event_counters(state, res, None),
        Amount::EventPower => {
            let Some(source) = res.event_object else {
                return 0;
            };
            let identity = event_object_identity(state, res);
            let power = state
                .object(source)
                .filter(|o| {
                    matches!(
                        o.zone,
                        crate::zone::Zone::Battlefield | crate::zone::Zone::Stack
                    ) && identity.is_none_or(|(v, _)| o.version == v)
                })
                .map(|o| o.characteristics().power.unwrap_or(0))
                .or_else(|| identity.map(|(_, p)| p))
                .or_else(|| {
                    state
                        .ltb_powers
                        .iter()
                        .find(|(id, _)| *id == source)
                        .map(|(_, p)| *p)
                })
                .unwrap_or(0);
            u32::try_from(power).unwrap_or(0)
        }
        Amount::EventLastToughness => {
            if let Some(toughness) = state.object(res.on_stack).and_then(|o| {
                o.riders.iter().find_map(|r| match r {
                    crate::object::Rider::EventDeparture(_, toughness) => Some(*toughness),
                    _ => None,
                })
            }) {
                return u32::try_from(toughness.max(0)).unwrap_or(0);
            }
            let Some(source) = res.event_object else {
                return 0;
            };
            let identity = event_object_identity(state, res);
            let toughness = state
                .object(source)
                .filter(|o| {
                    o.zone == crate::zone::Zone::Battlefield
                        && identity.is_none_or(|(v, _)| o.version == v)
                })
                .and_then(|o| o.characteristics().toughness)
                .or_else(|| {
                    state
                        .last_known_characteristics(source)
                        .and_then(|c| c.toughness)
                })
                .or_else(|| {
                    res.subject
                        .event_identity()
                        .and_then(|(r, _)| res.subject.remembered_by_ref(r))
                        .and_then(|rem| rem.lki.toughness)
                })
                .or_else(|| {
                    state
                        .damage_source(source, identity.map(|(v, _)| v))
                        .and_then(|o| o.characteristics().toughness)
                })
                .unwrap_or(0);
            u32::try_from(toughness.max(0)).unwrap_or(0)
        }
        Amount::TargetPower => target_chars(res, state)
            .and_then(|c| c.power)
            .map_or(0, |p| p.max(0) as u32),
        Amount::TargetToughness => target_chars(res, state)
            .and_then(|c| c.toughness)
            .map_or(0, |t| t.max(0) as u32),
        Amount::TargetCmc => target_mana_value(res, state),
        Amount::TotalTargetsManaValue => total_targets_mana_value(res, state),
        Amount::TargetManaSpentToCast => {
            let Some(id) = res.targets.first().copied() else {
                return 0;
            };
            if let Some(known) = res
                .target_lki
                .as_ref()
                .and_then(|lki| lki.iter().find(|l| l.id == id))
                && let Some(paid) = state
                    .damage_source(id, Some(known.version))
                    .and_then(|o| o.paid.as_ref())
            {
                return paid.mana_spent;
            }
            eval::mana_spent_on(state, id, None)
        }
        Amount::EventManaSpentToCast => state
            .object(res.on_stack)
            .filter(|object| object.event_object == res.event_object)
            .and_then(|object| {
                object.riders.iter().find_map(|rider| match rider {
                    crate::object::Rider::EventManaSpent(value) => Some(*value),
                    _ => None,
                })
            })
            .or_else(|| {
                let ev = res.event_object?;
                let ver = event_object_identity(state, res).map(|(v, _)| v);
                state
                    .damage_source(ev, ver)
                    .or_else(|| state.object(ev))
                    .and_then(|o| o.paid.as_ref())
                    .map(|p| p.mana_spent)
            })
            .unwrap_or(0),
        Amount::EventColors => event_object_as_seen(state, res)
            .map_or(0, |object| u32::from(object.characteristics().colors.len())),
        Amount::EventManaSymbols(color) => event_object_as_seen(state, res).map_or(0, |object| {
            eval::mana_symbols_of(object, baylee_core::color::ColorSet::from_slice(&[*color]))
        }),
        // Off the triggered ability, where stacking it wrote the event's
        // amount.
        Amount::EventManaValue => state
            .object(res.on_stack)
            .filter(|object| object.event_object == res.event_object)
            .and_then(|object| {
                object.riders.iter().find_map(|rider| match rider {
                    crate::object::Rider::EventManaValue(value) => Some(*value),
                    _ => None,
                })
            })
            .or_else(|| {
                res.subject
                    .event_identity()
                    .and_then(|(r, _)| res.subject.remembered_by_ref(r))
                    .map(|rem| rem.lki.mana_value)
            })
            .or_else(|| {
                res.event_object
                    .and_then(|id| state.object_or_departed(id))
                    .map(|o| o.characteristics().mana_value())
            })
            .unwrap_or(0),
        Amount::EventAmount => state
            .object(res.on_stack)
            .map_or(0, GameObject::event_amount),
        Amount::LastDieRoll => res.subject.last_die_roll.unwrap_or(0),
        Amount::LastDiceEvenCount => res.subject.last_dice_stats.map_or(0, |s| s[0]),
        Amount::LastDiceOddCount => res.subject.last_dice_stats.map_or(0, |s| s[1]),
        Amount::LastDiceMaxFaceCount => res.subject.last_dice_stats.map_or(0, |s| s[2]),
        Amount::LastDiceDistinctCount => res.subject.last_dice_stats.map_or(0, |s| s[3]),
        Amount::TreasureManaSpent => state
            .object(res.on_stack)
            .and_then(|o| o.paid.as_ref())
            .map_or_else(
                || eval::treasure_mana_spent_on(state, res.source, source_version(state, res)),
                |paid| crate::mana_provenance::paid_treasure_mana_count(state, paid),
            ),
        Amount::CoinsWonThisResolution => res.subject.coins_won,
        Amount::ResolutionChosenNumber => res.subject.chosen_number.unwrap_or(0),
        Amount::RememberedCount
        | Amount::RememberedManaValue
        | Amount::RememberedPower
        | Amount::RememberedToughness => remembered_amount(amount, res.subject.remembered()),
        // Off the stack object, which is where the payment wrote it — a
        // spell's own, or the ability's rather than its permanent's.
        Amount::SacrificedManaValue | Amount::SacrificedPower | Amount::SacrificedToughness => {
            res.subject.sacrificed.map_or_else(
                || sacrificed_amount(state.object(res.on_stack), amount),
                |lki| sacrificed_value(lki, amount),
            )
        }
        Amount::ManaSpentToCast => state
            .object(res.on_stack)
            .and_then(|o| o.paid.as_ref())
            .map(|p| p.mana_spent)
            .filter(|&n| n > 0 || res.on_stack == res.source)
            .unwrap_or_else(|| eval::mana_spent_on(state, res.source, source_version(state, res))),
        Amount::SnowManaSpentToCast => state
            .object(res.on_stack)
            .map(eval::object_snow_mana_spent)
            .filter(|&n| n > 0)
            .unwrap_or_else(|| {
                eval::snow_mana_spent_on(state, res.source, source_version(state, res))
            }),
        Amount::ManaColorSpentToCast(color) => state
            .object(res.on_stack)
            .map(|o| eval::object_mana_color_spent(o, *color))
            .filter(|&n| n > 0 || res.on_stack == res.source)
            .unwrap_or_else(|| {
                eval::mana_color_spent_on(state, res.source, source_version(state, res), *color)
            }),
        Amount::ColorsOfManaSpentToCast => state
            .object(res.on_stack)
            .map(eval::object_colors_of_mana_spent)
            .filter(|&n| n > 0 || res.on_stack == res.source)
            .unwrap_or_else(|| {
                eval::colors_of_mana_spent_on(state, res.source, source_version(state, res))
            }),
        Amount::ConvokedCount => state
            .object(res.on_stack)
            .map(eval::object_convoked_count)
            .filter(|&n| n > 0 || res.on_stack == res.source)
            .unwrap_or_else(|| {
                eval::convoked_count_on(state, res.source, source_version(state, res))
            }),
        Amount::EntrySacrifices => state
            .object(res.on_stack)
            .and_then(|o| {
                o.riders.iter().find_map(|r| match r {
                    crate::object::Rider::EntrySacrifices(n) => Some(*n),
                    _ => None,
                })
            })
            .unwrap_or_else(|| eval::entry_sacrifices_on(state, res.source)),
        Amount::ManaTypeSpentOnX(color) => state
            .object(res.on_stack)
            .and_then(|o| o.paid.as_ref())
            .map_or(0, |p| p.mana_types_spent_on_x[color.index()]),
        Amount::SacrificedTotalPower => {
            if res.subject.sacrifice_stats.count > 0 {
                u32::try_from(res.subject.sacrifice_stats.total_power.max(0)).unwrap_or(u32::MAX)
            } else if let Some(p) = state.object(res.on_stack).and_then(|o| o.paid.as_ref()) {
                if p.sacrificed_many.is_empty() {
                    p.sacrificed_lki
                        .map_or(0, |lki| u32::try_from(lki.power.max(0)).unwrap_or(0))
                } else {
                    let total: i64 = p
                        .sacrificed_many
                        .iter()
                        .map(|(_, _, power)| i64::from(*power))
                        .sum();
                    u32::try_from(total.max(0)).unwrap_or(u32::MAX)
                }
            } else {
                res.subject
                    .sacrificed
                    .map_or(0, |lki| u32::try_from(lki.power.max(0)).unwrap_or(0))
            }
        }
        Amount::SacrificedTotalToughness => {
            if res.subject.sacrifice_stats.count > 0 {
                u32::try_from(res.subject.sacrifice_stats.total_toughness.max(0))
                    .unwrap_or(u32::MAX)
            } else if let Some(p) = state.object(res.on_stack).and_then(|o| o.paid.as_ref()) {
                if p.sacrificed_many.is_empty() {
                    p.sacrificed_lki
                        .map_or(0, |lki| u32::try_from(lki.toughness.max(0)).unwrap_or(0))
                } else {
                    let total: i64 = p
                        .sacrificed_many
                        .iter()
                        .map(|&(id, _, _)| {
                            state
                                .last_known_characteristics(id)
                                .or_else(|| {
                                    state
                                        .object_or_departed(id)
                                        .map(GameObject::characteristics)
                                })
                                .and_then(|c| c.toughness)
                                .map_or(0, i64::from)
                        })
                        .sum();
                    u32::try_from(total.max(0)).unwrap_or(u32::MAX)
                }
            } else {
                res.subject
                    .sacrificed
                    .map_or(0, |lki| u32::try_from(lki.toughness.max(0)).unwrap_or(0))
            }
        }
        Amount::SacrificedTotalManaValue => {
            if res.subject.sacrifice_stats.count > 0 {
                res.subject.sacrifice_stats.total_mana_value
            } else if let Some(p) = state.object(res.on_stack).and_then(|o| o.paid.as_ref()) {
                if p.sacrificed_many.is_empty() {
                    p.sacrificed_lki.map_or(0, |lki| lki.mana_value)
                } else {
                    p.sacrificed_many
                        .iter()
                        .map(|&(id, _, _)| {
                            state
                                .last_known_characteristics(id)
                                .or_else(|| {
                                    state
                                        .object_or_departed(id)
                                        .map(GameObject::characteristics)
                                })
                                .map_or(0, Characteristics::mana_value)
                        })
                        .fold(0_u32, u32::saturating_add)
                }
            } else {
                res.subject.sacrificed.map_or(0, |lki| lki.mana_value)
            }
        }
        Amount::SacrificedDistinctColors => {
            if res.subject.sacrifice_stats.count > 0 {
                u32::from(res.subject.sacrifice_stats.colors.len())
            } else if let Some(p) = state.object(res.on_stack).and_then(|o| o.paid.as_ref()) {
                let mut colors = ColorSet::EMPTY;
                if !p.sacrificed_many.is_empty() {
                    for &(id, _, _) in &p.sacrificed_many {
                        if let Some(c) = state.last_known_characteristics(id).or_else(|| {
                            state
                                .object_or_departed(id)
                                .map(GameObject::characteristics)
                        }) {
                            colors = colors.union(c.colors);
                        }
                    }
                } else if let Some((id, _)) = p.sacrificed
                    && let Some(c) = state.last_known_characteristics(id).or_else(|| {
                        state
                            .object_or_departed(id)
                            .map(GameObject::characteristics)
                    })
                {
                    colors = colors.union(c.colors);
                }
                u32::from(colors.len())
            } else {
                0
            }
        }
        Amount::TappedPower => eval::tapped_power(state, res.on_stack),
        Amount::ThisWay(what) => this_way::count(state, res, *what, None),
        Amount::ThisWayBy { what, who } => players_of(*who, state, you, res)
            .into_iter()
            .map(|player| this_way::count(state, res, *what, Some(player)))
            .fold(0, u32::saturating_add),
        Amount::PlayersThisWay(what) => state
            .players
            .iter()
            .filter(|player| this_way::count(state, res, *what, Some(player.id)) > 0)
            .count()
            .try_into()
            .unwrap_or(u32::MAX),
        Amount::HighestThisWay(what) => players_of(PlayerRel::EachPlayer, state, you, res)
            .into_iter()
            .map(|player| this_way::count(state, res, *what, Some(player)))
            .max()
            .unwrap_or(0),
        // A target is a new object in a graveyard since the resolution began
        // (its snapshot, CR 400.7): what this resolution put there.
        Amount::TargetsPutIntoGraveyard => {
            let Some(then) = res.target_lki.as_ref() else {
                return 0;
            };
            let moved = res.targets.iter().filter(|&&t| {
                let was = then.iter().find(|l| l.id == t).map(|l| l.version);
                state.object(t).is_some_and(|o| {
                    o.zone == crate::zone::Zone::Graveyard && was.is_some_and(|v| v != o.version)
                })
            });
            u32::try_from(moved.count()).unwrap_or(u32::MAX)
        }
        // A wrapper around one of the above has to reach it through this
        // reader and not through `eval::amount`, which has no stack object.
        Amount::Plus { base, offset } => amount2(base, state, you, res).saturating_add(*offset),
        Amount::SaturatingSub { base, subtract } => {
            amount2(base, state, you, res).saturating_sub(*subtract)
        }
        Amount::ConstantMinus { constant, subtract } => {
            constant.saturating_sub(amount2(subtract, state, you, res))
        }
        Amount::Negated(base) => amount2(base, state, you, res),
        Amount::HandSize(who) => players_of(*who, state, you, res).first().map_or(0, |p| {
            u32::try_from(state.zones.list(ZoneLocation::Hand(*p)).len()).unwrap_or(u32::MAX)
        }),
        Amount::LifeTotal(who) => players_of(*who, state, you, res).first().map_or(0, |p| {
            u32::try_from(state.players[usize::from(p.get())].life).unwrap_or(0)
        }),
        Amount::StartingLifeTotal(who) => {
            players_of(*who, state, you, res).first().map_or(0, |p| {
                u32::try_from(state.players[usize::from(p.get())].starting_life).unwrap_or(0)
            })
        }
        Amount::LifeGainedThisTurn(who) => {
            players_of(*who, state, you, res).first().map_or(0, |p| {
                state
                    .per_turn
                    .life_gained_amount
                    .get(usize::from(p.get()))
                    .copied()
                    .unwrap_or(0)
            })
        }
        Amount::ControlledCount { who, filter } => players_of(*who, state, you, res)
            .first()
            .map_or(0, |controller| {
                eval::count_controlled_by(state, *controller, you, filter, res.rule_context())
            }),
        Amount::StartingDeckSize(who) => players_of(*who, state, you, res)
            .first()
            .map_or(0, |p| state.players[usize::from(p.get())].starting_deck),
        Amount::LibrarySize(who) => players_of(*who, state, you, res).first().map_or(0, |p| {
            u32::try_from(state.zones.list(ZoneLocation::Library(*p)).len()).unwrap_or(u32::MAX)
        }),
        Amount::Half { base, round_up } => {
            let n = amount2(base, state, you, res);
            if *round_up { n.div_ceil(2) } else { n / 2 }
        }
        Amount::Divided {
            base,
            divisor,
            round_up,
        } => {
            let n = amount2(base, state, you, res);
            if *round_up {
                n.div_ceil(divisor.get())
            } else {
                n / divisor.get()
            }
        }
        Amount::Times { base, factor } => amount2(base, state, you, res).saturating_mul(*factor),
        Amount::Sum { left, right } => {
            amount2(left, state, you, res).saturating_add(amount2(right, state, you, res))
        }
        Amount::Difference { left, right } => {
            amount2(left, state, you, res).saturating_sub(amount2(right, state, you, res))
        }
        Amount::IfCondition {
            condition,
            then,
            otherwise,
        } => {
            let branch = if immediate::resolution_condition(state, res, **condition) {
                then
            } else {
                otherwise
            };
            amount2(branch, state, you, res)
        }
        Amount::Players(who) => {
            u32::try_from(players_of(*who, state, you, res).len()).unwrap_or(u32::MAX)
        }
        Amount::PlayersWho(who, what) => {
            let context = res.rule_context();
            let they = players_of(*who, state, you, res)
                .into_iter()
                .filter(|&player| eval::player_is(*what, state, player, you, context));
            u32::try_from(they.count()).unwrap_or(u32::MAX)
        }
        Amount::ManaExpendedOnSpellsThisTurn(who) => players_of(*who, state, you, res)
            .into_iter()
            .fold(0u32, |acc, p| {
                acc.saturating_add(state.per_turn.mana_expended_by(p))
            }),
        Amount::Devotion { who, colors } => {
            let seats = players_of(*who, state, you, res);
            eval::devotion_for_players(state, &seats, *colors)
        }
        Amount::PartySize(who) => players_of(*who, state, you, res)
            .into_iter()
            .map(|seat| crate::layers::counts::live_party_size(state, seat))
            .max()
            .unwrap_or(0),
        Amount::Domain(who) => players_of(*who, state, you, res)
            .into_iter()
            .map(|seat| eval::domain_for_player(state, seat))
            .max()
            .unwrap_or(0),
        Amount::TotalCountersOnSubject => {
            let subject_id = res.targets.first().copied().unwrap_or(res.source);
            state
                .object(subject_id)
                .or_else(|| state.damage_source(subject_id, None))
                .map_or(0, |obj| {
                    obj.counters
                        .iter()
                        .map(|(_, n)| u32::from(n))
                        .fold(0_u32, u32::saturating_add)
                })
        }
        Amount::PlayerCounters { player, kind } => {
            eval::player_counter_total(state, &players_of(*player, state, you, res), *kind)
        }
        Amount::RingTemptedCount(who) => players_of(*who, state, you, res)
            .into_iter()
            .map(|seat| {
                state
                    .players
                    .get(usize::from(seat.get()))
                    .map_or(0, |p| u32::from(p.ring_temptations))
            })
            .max()
            .unwrap_or(0),
        Amount::ResolutionAccumulatedNumber => res.subject.accumulated_number,
        Amount::SpellsCastThisTurn(who) => players_of(*who, state, you, res)
            .into_iter()
            .fold(0_u32, |acc, p| {
                acc.saturating_add(state.per_turn.spells_cast_by(p))
            }),
        Amount::CardsDrawnThisTurn(who) => {
            players_of(*who, state, you, res)
                .into_iter()
                .fold(0_u32, |acc, p| {
                    acc.saturating_add(
                        state
                            .per_turn
                            .draws
                            .get(usize::from(p.get()))
                            .copied()
                            .unwrap_or(0),
                    )
                })
        }
        Amount::BeheldOrRevealedPower => {
            let v = eval::beheld_or_revealed_power(state, res.on_stack, None);
            if v > 0 {
                v
            } else {
                eval::beheld_or_revealed_power(state, res.source, None)
            }
        }
        Amount::BeheldOrRevealedManaValue => {
            let v = eval::beheld_or_revealed_mana_value(state, res.on_stack, None);
            if v > 0 {
                v
            } else {
                eval::beheld_or_revealed_mana_value(state, res.source, None)
            }
        }
        Amount::CountOf {
            filter,
            zone: baylee_cards_dsl::ZoneSel::LinkedExile,
        } => u32::try_from(
            eval::linked_exile_cards(
                state,
                you,
                res.rule_context(),
                source_version(state, res),
                filter,
            )
            .len(),
        )
        .unwrap_or(u32::MAX),
        Amount::CountOf {
            filter,
            zone: baylee_cards_dsl::ZoneSel::GraveyardOf(who),
        } => players_of(*who, state, you, res)
            .into_iter()
            .map(|player| target_groups::graveyard_count(state, res, player, filter))
            .fold(0, u32::saturating_add),
        Amount::CountOf {
            filter,
            zone: baylee_cards_dsl::ZoneSel::HandChosen,
        } => {
            let context = res.rule_context();
            players_of(PlayerRel::Chosen, state, you, res)
                .into_iter()
                .flat_map(|p| state.zones.list(ZoneLocation::Hand(p)).iter().copied())
                .filter(|&id| {
                    state
                        .object(id)
                        .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
                })
                .count() as u32
        }
        Amount::CountOf {
            filter,
            zone: baylee_cards_dsl::ZoneSel::HandOf(who),
        } => {
            let context = res.rule_context();
            players_of(*who, state, you, res)
                .into_iter()
                .flat_map(|p| state.zones.list(ZoneLocation::Hand(p)).iter().copied())
                .filter(|&id| {
                    state
                        .object(id)
                        .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
                })
                .count() as u32
        }
        Amount::CountOf {
            filter,
            zone: baylee_cards_dsl::ZoneSel::LibraryOf(who),
        } => {
            let context = res.rule_context();
            players_of(*who, state, you, res)
                .into_iter()
                .flat_map(|p| state.zones.list(ZoneLocation::Library(p)).iter().copied())
                .filter(|&id| {
                    state
                        .object(id)
                        .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
                })
                .count() as u32
        }
        Amount::CountOf { filter, zone } if filter_reads_resolution_player(filter) => {
            let candidates = wave12a::snapshot_zone_candidates(state, res, *zone);
            candidates
                .into_iter()
                .filter(|&id| {
                    state
                        .object(id)
                        .is_some_and(|o| matches_in_resolution(filter, state, o, you, res, None))
                })
                .count() as u32
        }
        Amount::BasicLandTypesAmong(filter) if filter_reads_resolution_player(filter) => {
            let mut seen = baylee_core::types::SubtypeSet::EMPTY;
            for id in state.battlefield_seen() {
                if let Some(obj) = state.object(id)
                    && matches_in_resolution(filter, state, obj, you, res, None)
                {
                    seen.union_with(obj.characteristics().subtypes);
                }
            }
            baylee_core::types::SubtypeSet::BASIC_LANDS
                .iter()
                .filter(|t| seen.contains(*t))
                .count() as u32
        }
        Amount::SubtypesAmong { kind, filter } if filter_reads_resolution_player(filter) => {
            eval::subtypes_of_kind(
                *kind,
                state
                    .battlefield_seen()
                    .filter_map(|id| state.object(id))
                    .filter(|object| matches_in_resolution(filter, state, object, you, res, None)),
            )
        }
        Amount::GreatestPowerAmong(filter) => {
            eval::greatest_among(state, filter, eval::GreatestMetric::Power, |object| {
                matches_in_resolution(filter, state, object, you, res, None)
            })
        }
        Amount::GreatestToughnessAmong(filter) => {
            eval::greatest_among(state, filter, eval::GreatestMetric::Toughness, |object| {
                matches_in_resolution(filter, state, object, you, res, None)
            })
        }
        Amount::GreatestManaValueAmong(filter) => {
            eval::greatest_among(state, filter, eval::GreatestMetric::ManaValue, |object| {
                matches_in_resolution(filter, state, object, you, res, None)
            })
        }
        Amount::TotalCountersAmong {
            filter,
            controller,
            kind,
            exclude_source,
        } => {
            let seats = controller.map(|who| players_of(who, state, you, res));
            let version = source_version(state, res);
            eval::total_counters_among(state, *kind, |obj| {
                !(*exclude_source
                    && obj.id == res.source
                    && version.is_none_or(|version| version == obj.version))
                    && seats
                        .as_ref()
                        .is_none_or(|seats| seats.contains(&obj.controller))
                    && matches_in_resolution(filter, state, obj, you, res, None)
            })
        }
        Amount::EnteredThisTurn {
            filter,
            from,
            to,
            owner_or_ctrl,
            exclude_source,
        } => {
            let seats = players_of(*owner_or_ctrl, state, you, res);
            eval::entered_this_turn_for_seats(
                state,
                you,
                res.rule_context(),
                filter,
                *from,
                *to,
                &seats,
                *exclude_source,
                source_version(state, res),
            )
        }
        Amount::TokensCreatedThisTurn { filter, creator } => {
            let seats = players_of(*creator, state, you, res);
            eval::tokens_created_this_turn_for_seats(state, you, res.rule_context(), filter, &seats)
        }
        Amount::LeftZoneThisTurn {
            filter,
            from,
            owner_or_ctrl,
        } => {
            let seats = players_of(*owner_or_ctrl, state, you, res);
            eval::left_zone_this_turn_for_seats(
                state,
                you,
                res.rule_context(),
                filter,
                *from,
                &seats,
            )
        }
        Amount::LifeLostThisTurn(who) => {
            if let Some(seats) = eval::turn_history_seats(*who, state, you, Some(res.source)) {
                eval::life_lost_for_seats(state, &seats)
            } else {
                let seats = players_of(*who, state, you, res);
                eval::life_lost_for_seats(state, &seats)
            }
        }
        Amount::HighestLifeLostThisTurn(who) => {
            if let Some(seats) = eval::turn_history_seats(*who, state, you, Some(res.source)) {
                eval::highest_life_lost_for_seats(state, &seats)
            } else {
                let seats = players_of(*who, state, you, res);
                eval::highest_life_lost_for_seats(state, &seats)
            }
        }
        Amount::PlayersWhoLostLifeThisTurn(who) => {
            let seats = eval::turn_history_seats(*who, state, you, Some(res.source))
                .unwrap_or_else(|| players_of(*who, state, you, res).into_iter().collect());
            eval::seats_that_lost_life(state, &seats)
        }
        Amount::CardsDiscardedThisTurn(who) => {
            if let Some(seats) = eval::turn_history_seats(*who, state, you, Some(res.source)) {
                eval::cards_discarded_for_seats(state, &seats)
            } else {
                let seats = players_of(*who, state, you, res);
                eval::cards_discarded_for_seats(state, &seats)
            }
        }
        Amount::PermanentsSacrificedThisTurn { who, filter } => {
            if let Some(seats) = eval::turn_history_seats(*who, state, you, Some(res.source)) {
                eval::permanents_sacrificed_for_seats(
                    state,
                    you,
                    res.rule_context(),
                    filter,
                    &seats,
                )
            } else {
                let seats = players_of(*who, state, you, res);
                eval::permanents_sacrificed_for_seats(
                    state,
                    you,
                    res.rule_context(),
                    filter,
                    &seats,
                )
            }
        }
        Amount::SpellsCastMatchingThisTurn { filter, caster } => {
            let seats = players_of(*caster, state, you, res);
            eval::spells_cast_matching_for_seats(state, you, res.rule_context(), filter, &seats)
        }
        Amount::OtherSpellsCastThisTurn { filter, caster } => {
            let seats = players_of(*caster, state, you, res);
            eval::other_spells_cast_for_seats(
                state,
                you,
                res.rule_context(),
                source_version(state, res),
                filter,
                &seats,
            )
        }
        Amount::DistinctCardTypesCastThisTurn(who) => {
            let seats = players_of(*who, state, you, res);
            eval::distinct_card_types_cast_for_seats(state, &seats)
        }
        Amount::CreaturesAttackedThisTurn { filter, controller } => {
            let seats = players_of(*controller, state, you, res);
            eval::creatures_attacked_for_seats(state, you, res.rule_context(), filter, &seats)
        }
        Amount::DistinctManaValuesInZone { zone, filter } => {
            let require_card = !matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield);
            let candidates = wave12a::snapshot_zone_candidates(state, res, *zone);
            let mut values = std::collections::BTreeSet::<u32>::new();
            for id in candidates {
                if let Some(o) = state.object(id)
                    && (!require_card || o.is_card())
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    values.insert(o.characteristics().mana_value());
                }
            }
            u32::try_from(values.len()).unwrap_or(u32::MAX)
        }
        Amount::DistinctNames { zone, filter } => {
            let require_card = !matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield);
            let candidates = wave12a::snapshot_zone_candidates(state, res, *zone);
            let mut names = std::collections::BTreeSet::<baylee_core::ids::NameRef>::new();
            for id in candidates {
                if let Some(o) = state.object(id)
                    && (!require_card || o.is_card())
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    let name = o.characteristics().name;
                    if name != crate::state::NAMELESS {
                        names.insert(name);
                    }
                }
            }
            u32::try_from(names.len()).unwrap_or(u32::MAX)
        }
        Amount::DistinctPowersAmong(filter) => {
            let mut powers = std::collections::BTreeSet::<i32>::new();
            for id in state.battlefield_seen() {
                if let Some(o) = state.object(id)
                    && matches_in_resolution(filter, state, o, you, res, None)
                    && let Some(power) = o.characteristics().power
                {
                    powers.insert(i32::from(power));
                }
            }
            u32::try_from(powers.len()).unwrap_or(u32::MAX)
        }
        Amount::CommanderCasts(who) => {
            players_of(*who, state, you, res)
                .into_iter()
                .fold(0_u32, |acc, p| {
                    acc.saturating_add(
                        state
                            .commander_casts
                            .get(usize::from(p.get()))
                            .copied()
                            .unwrap_or(0),
                    )
                })
        }
        Amount::HighestControlledCount { among, filter } => players_of(*among, state, you, res)
            .into_iter()
            .filter(|p| !state.players[usize::from(p.get())].has_lost())
            .map(|controller| {
                u32::try_from(
                    state
                        .battlefield_seen()
                        .filter(|&id| {
                            state.object(id).is_some_and(|o| {
                                o.controller == controller
                                    && matches_in_resolution(filter, state, o, you, res, None)
                            })
                        })
                        .count(),
                )
                .unwrap_or(u32::MAX)
            })
            .max()
            .unwrap_or(0),
        Amount::HighestCardsDrawnThisTurn(who) => {
            let seats = eval::turn_history_seats(*who, state, you, Some(res.source))
                .unwrap_or_else(|| players_of(*who, state, you, res).into());
            seats
                .into_iter()
                .map(|p| {
                    state
                        .per_turn
                        .draws
                        .get(usize::from(p.get()))
                        .copied()
                        .unwrap_or(0)
                })
                .max()
                .unwrap_or(0)
        }
        Amount::HighestSpellsCastThisTurn(who) => {
            let seats = eval::turn_history_seats(*who, state, you, Some(res.source))
                .unwrap_or_else(|| players_of(*who, state, you, res).into());
            seats
                .into_iter()
                .map(|p| state.per_turn.spells_cast_by(p))
                .max()
                .unwrap_or(0)
        }
        Amount::TotalManaValueInZone { zone, filter } => {
            let require_card = !matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield);
            let candidates = wave12a::snapshot_zone_candidates(state, res, *zone);
            let mut sum = 0_u32;
            for id in candidates {
                if let Some(o) = state.object(id)
                    && (!require_card || o.is_card())
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    sum = sum.saturating_add(o.characteristics().mana_value());
                }
            }
            sum
        }
        Amount::DistinctExactManaCostsInZone { zone, filter } => {
            let require_card = !matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield);
            let candidates = wave12a::snapshot_zone_candidates(state, res, *zone);
            let mut seen: Vec<baylee_core::mana::ManaCost> = Vec::new();
            for id in candidates {
                if let Some(o) = state.object(id)
                    && (!require_card || o.is_card())
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    let cost = o.characteristics().mana_cost;
                    if crate::casting::has_a_printed_cost(&cost) && !seen.contains(&cost) {
                        seen.push(cost);
                    }
                }
            }
            u32::try_from(seen.len()).unwrap_or(u32::MAX)
        }
        Amount::DistinctCardTypesInZone { zone, filter } => {
            let require_card = !matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield);
            let candidates = wave12a::snapshot_zone_candidates(state, res, *zone);
            let mut seen = baylee_core::types::TypeSet::EMPTY;
            for id in candidates {
                if let Some(o) = state.object(id)
                    && (!require_card || o.is_card())
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    seen = seen.union(o.characteristics().types);
                }
            }
            seen.intersection(remembered::PAPER_CARD_TYPES)
                .bits()
                .count_ones()
        }
        Amount::DistinctSacrificedCardTypesThisTurn(who) => {
            let seats = players_of(*who, state, you, res);
            eval::distinct_sacrificed_card_types_for_seats(state, &seats)
        }
        Amount::EnergyRemovedThisTurn(who) => {
            let seats = players_of(*who, state, you, res);
            eval::energy_removed_for_seats(state, &seats)
        }
        Amount::TimesDoneThisTurn(who, deeds) => {
            state.times_done(&players_of(*who, state, you, res), deeds)
        }
        other => eval::amount_with_context(other, state, you, res.rule_context(), res.x),
    }
}

/// [`amount2`] for an instruction applied to each player of a relation in
/// turn (`DrawCardsFor`, `DealDamage` to players, `LoseLife`, …), with
/// `player` the one it is applying to now: [`PlayerRel::Recipient`] inside
/// the amount names `player` ("the number of Islands that player controls",
/// "draws that many cards"), and every other amount reads as [`amount2`]
/// reads it.
#[allow(clippy::too_many_lines)] // One arm per Recipient-bearing Amount variant.
pub(super) fn amount_for_player(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    res: &Resolution,
    player: PlayerId,
) -> u32 {
    let each = |inner: &Amount| amount_for_player(inner, state, you, res, player);
    match amount {
        Amount::CountOf {
            filter,
            zone: baylee_cards_dsl::ZoneSel::GraveyardOf(PlayerRel::Recipient),
        } => target_groups::graveyard_count(state, res, player, filter),
        Amount::ThisWayBy {
            what,
            who: PlayerRel::Recipient,
        } => this_way::count(state, res, *what, Some(player)),
        Amount::ControlledCount {
            who: PlayerRel::Recipient,
            filter,
        } => eval::count_controlled_by(state, player, you, filter, res.rule_context()),
        Amount::HandSize(PlayerRel::Recipient) => {
            u32::try_from(state.zones.list(ZoneLocation::Hand(player)).len()).unwrap_or(u32::MAX)
        }
        Amount::LifeTotal(PlayerRel::Recipient) => {
            u32::try_from(state.players[usize::from(player.get())].life).unwrap_or(0)
        }
        Amount::Domain(PlayerRel::Recipient) => eval::domain_for_player(state, player),
        Amount::PlayerCounters {
            player: PlayerRel::Recipient,
            kind,
        } => eval::player_counter_count(state, player, *kind),
        Amount::RingTemptedCount(PlayerRel::Recipient) => state
            .players
            .get(usize::from(player.get()))
            .map_or(0, |p| u32::from(p.ring_temptations)),
        Amount::StartingLifeTotal(PlayerRel::Recipient) => {
            u32::try_from(state.players[usize::from(player.get())].starting_life).unwrap_or(0)
        }
        Amount::LifeGainedThisTurn(PlayerRel::Recipient) => state
            .per_turn
            .life_gained_amount
            .get(usize::from(player.get()))
            .copied()
            .unwrap_or(0),
        Amount::StartingDeckSize(PlayerRel::Recipient) => {
            state.players[usize::from(player.get())].starting_deck
        }
        Amount::LibrarySize(PlayerRel::Recipient) => {
            u32::try_from(state.zones.list(ZoneLocation::Library(player)).len()).unwrap_or(u32::MAX)
        }
        Amount::ManaExpendedOnSpellsThisTurn(PlayerRel::Recipient) => {
            state.per_turn.mana_expended_by(player)
        }
        Amount::LifeLostThisTurn(PlayerRel::Recipient)
        | Amount::HighestLifeLostThisTurn(PlayerRel::Recipient) => {
            eval::life_lost_for_seats(state, &[player])
        }
        Amount::CardsDiscardedThisTurn(PlayerRel::Recipient) => {
            eval::cards_discarded_for_seats(state, &[player])
        }
        Amount::TokensCreatedThisTurn {
            filter,
            creator: PlayerRel::Recipient,
        } => eval::tokens_created_this_turn_for_seats(
            state,
            you,
            res.rule_context(),
            filter,
            &[player],
        ),
        Amount::LeftZoneThisTurn {
            filter,
            from,
            owner_or_ctrl: PlayerRel::Recipient,
        } => eval::left_zone_this_turn_for_seats(
            state,
            you,
            res.rule_context(),
            filter,
            *from,
            &[player],
        ),
        Amount::PermanentsSacrificedThisTurn {
            who: PlayerRel::Recipient,
            filter,
        } => {
            eval::permanents_sacrificed_for_seats(state, you, res.rule_context(), filter, &[player])
        }
        Amount::EnteredThisTurn {
            filter,
            from,
            to,
            owner_or_ctrl: PlayerRel::Recipient,
            exclude_source,
        } => eval::entered_this_turn_for_seats(
            state,
            you,
            res.rule_context(),
            filter,
            *from,
            *to,
            &[player],
            *exclude_source,
            source_version(state, res),
        ),
        Amount::SpellsCastMatchingThisTurn {
            filter,
            caster: PlayerRel::Recipient,
        } => {
            eval::spells_cast_matching_for_seats(state, you, res.rule_context(), filter, &[player])
        }
        Amount::OtherSpellsCastThisTurn {
            filter,
            caster: PlayerRel::Recipient,
        } => eval::other_spells_cast_for_seats(
            state,
            you,
            res.rule_context(),
            source_version(state, res),
            filter,
            &[player],
        ),
        Amount::DistinctCardTypesCastThisTurn(PlayerRel::Recipient) => {
            eval::distinct_card_types_cast_for_seats(state, &[player])
        }
        Amount::DistinctSacrificedCardTypesThisTurn(PlayerRel::Recipient) => {
            eval::distinct_sacrificed_card_types_for_seats(state, &[player])
        }
        Amount::EnergyRemovedThisTurn(PlayerRel::Recipient) => {
            eval::energy_removed_for_seats(state, &[player])
        }
        Amount::TimesDoneThisTurn(PlayerRel::Recipient, deeds) => {
            state.times_done(&[player], deeds)
        }
        Amount::CreaturesAttackedThisTurn {
            filter,
            controller: PlayerRel::Recipient,
        } => eval::creatures_attacked_for_seats(state, you, res.rule_context(), filter, &[player]),
        Amount::DistinctManaValuesInZone {
            zone:
                zone @ (baylee_cards_dsl::ZoneSel::GraveyardOf(PlayerRel::Recipient)
                | baylee_cards_dsl::ZoneSel::HandOf(PlayerRel::Recipient)
                | baylee_cards_dsl::ZoneSel::LibraryOf(PlayerRel::Recipient)),
            filter,
        } => {
            let loc = match zone {
                baylee_cards_dsl::ZoneSel::GraveyardOf(_) => ZoneLocation::Graveyard(player),
                baylee_cards_dsl::ZoneSel::HandOf(_) => ZoneLocation::Hand(player),
                baylee_cards_dsl::ZoneSel::LibraryOf(_) => ZoneLocation::Library(player),
                _ => unreachable!(),
            };
            let mut values = std::collections::BTreeSet::<u32>::new();
            for &id in state.zones.list(loc) {
                if let Some(o) = state.object(id)
                    && o.is_card()
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    values.insert(o.characteristics().mana_value());
                }
            }
            u32::try_from(values.len()).unwrap_or(u32::MAX)
        }
        Amount::DistinctNames {
            zone:
                zone @ (baylee_cards_dsl::ZoneSel::GraveyardOf(PlayerRel::Recipient)
                | baylee_cards_dsl::ZoneSel::HandOf(PlayerRel::Recipient)
                | baylee_cards_dsl::ZoneSel::LibraryOf(PlayerRel::Recipient)),
            filter,
        } => {
            let loc = match zone {
                baylee_cards_dsl::ZoneSel::GraveyardOf(_) => ZoneLocation::Graveyard(player),
                baylee_cards_dsl::ZoneSel::HandOf(_) => ZoneLocation::Hand(player),
                baylee_cards_dsl::ZoneSel::LibraryOf(_) => ZoneLocation::Library(player),
                _ => unreachable!(),
            };
            let mut names = std::collections::BTreeSet::<baylee_core::ids::NameRef>::new();
            for &id in state.zones.list(loc) {
                if let Some(o) = state.object(id)
                    && o.is_card()
                    && matches_in_resolution(filter, state, o, you, res, None)
                {
                    let name = o.characteristics().name;
                    if name != crate::state::NAMELESS {
                        names.insert(name);
                    }
                }
            }
            u32::try_from(names.len()).unwrap_or(u32::MAX)
        }
        Amount::Plus { base, offset } => each(base).saturating_add(*offset),
        Amount::SaturatingSub { base, subtract } => each(base).saturating_sub(*subtract),
        Amount::ConstantMinus { constant, subtract } => constant.saturating_sub(each(subtract)),
        Amount::Negated(base) => each(base),
        Amount::Half { base, round_up } => {
            let n = each(base);
            if *round_up { n.div_ceil(2) } else { n / 2 }
        }
        Amount::Divided {
            base,
            divisor,
            round_up,
        } => {
            let n = each(base);
            if *round_up {
                n.div_ceil(divisor.get())
            } else {
                n / divisor.get()
            }
        }
        Amount::Times { base, factor } => each(base).saturating_mul(*factor),
        Amount::Sum { left, right } => each(left).saturating_add(each(right)),
        Amount::Difference { left, right } => each(left).saturating_sub(each(right)),
        Amount::IfCondition {
            condition,
            then,
            otherwise,
        } => {
            let branch = if immediate::resolution_condition(state, res, **condition) {
                then
            } else {
                otherwise
            };
            each(branch)
        }
        other => amount2(other, state, you, res),
    }
}

/// The filters a continuous effect created by a **resolution** is registered
/// with (CR 611.2c).
///
/// A static ability's effect is dynamic — an anthem lifts a creature that
/// enters ten turns later, because the ability keeps applying for as long as
/// its source is there. A spell or ability that *resolves* is the opposite:
/// it happens once, and if what it does is modify characteristics or change
/// control, the objects it affects are the ones it found. So the filter is
/// read here, at the moment the effect begins, and the effect is registered
/// against the objects it named rather than against the question.
///
/// Filters that explicitly name another zone enumerate the object arena;
/// ordinary battlefield effects retain the cheaper battlefield-only walk.
///
/// One effect per object rather than one effect naming several, because an
/// [`EffectFilter`](crate::effects::EffectFilter) names exactly one — the
/// same shape `Effect::PumpTarget` already registers for a spell with two
/// targets.
/// `only` narrows the set to the seats it lists, which is the half no
/// `Filter` can do: "creatures **target player** controls" depends on a
/// choice, and a filter is told the ability's controller and its source and
/// nothing else. The seat is known here, so the set is bound here — which is
/// where CR 611.2c wants it bound anyway. A narrowed effect that could not
/// lock would have nowhere to put the seat, and no card asks for one: only
/// `Effect::PumpFilter` passes `only`, and `Modifier::ModifyPT` always
/// locks.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn bound_now(
    state: &GameState,
    filter: &'static baylee_cards_dsl::Filter,
    modifier: &baylee_cards_dsl::Modifier,
    you: PlayerId,
    this: ObjectId,
    only: Option<&[PlayerId]>,
) -> SmallVec<[crate::effects::EffectFilter; 4]> {
    bound_now_with_context(
        state,
        filter,
        modifier,
        you,
        eval::live_context(state, this),
        only,
    )
}

pub(super) fn bound_now_with_context(
    state: &GameState,
    filter: &'static baylee_cards_dsl::Filter,
    modifier: &baylee_cards_dsl::Modifier,
    you: PlayerId,
    context: crate::text_changes::RuleContext,
    only: Option<&[PlayerId]>,
) -> SmallVec<[crate::effects::EffectFilter; 4]> {
    // A filter that names the resolution's reference object (Feint's "that
    // creature and each creature blocking it"): the reference is gone once
    // the resolution is, so an effect that does not lock its set (CR 611.2c)
    // keeps the object it is about, and one that does is bound now.
    // A restriction on blocking is a rule of combat, even where the
    // layers record it in the keyword set. It also governs later arrivals
    // and follows changes of controller (CR 611.2c).
    // COMPAT(rules_revision 9): earlier mass restrictions locked the set.
    use baylee_cards_dsl::{Filter, KeywordSet, Modifier};
    let blocking_rule = state.rules_revision >= 9
        && matches!(modifier, Modifier::AddKeyword(k) if *k == KeywordSet::CANT_BLOCK || *k == KeywordSet::UNBLOCKABLE)
        && [
            Filter::CREATURE,
            Filter::YOUR_CREATURE,
            Filter::OPPONENT_CREATURE,
        ]
        .contains(filter);
    let locks = !blocking_rule && crate::effects::locks_its_set(modifier);
    if !locks && crate::state::filter_reads_reference(filter) {
        debug_assert!(
            only.is_none(),
            "a dynamic effect cannot carry the seat its card named",
        );
        return context
            .reference
            .and_then(|id| state.object(id).map(|o| (id, o.version)))
            .map(|(id, version)| crate::effects::EffectFilter::DslAbout(filter, id, version))
            .into_iter()
            .collect();
    }
    if !locks && !filter_reads_resolution_player(filter) {
        if eval::filter_reads_chosen_subtype(filter)
            && let Some(subtype) = context
                .resolved_subtype
                .or_else(|| state.object(context.source).and_then(|o| o.chosen_subtype))
        {
            let seats = only.map(|s| s.iter().copied().collect());
            return smallvec::smallvec![crate::effects::EffectFilter::DslWithSubtype(
                filter, subtype, seats,
            )];
        }
        return only.map_or_else(
            || smallvec::smallvec![crate::effects::EffectFilter::Dsl(filter)],
            |seats| {
                smallvec::smallvec![crate::effects::EffectFilter::DslControlledBy(
                    filter,
                    seats.iter().copied().collect(),
                )]
            },
        );
    }
    let matches = |o: &crate::object::GameObject| {
        !o.status.contains(crate::object::Status::PHASED_OUT)
            && only.is_none_or(|seats| seats.contains(&o.controller))
            && eval::matches_with_context(filter, state, o, you, context)
    };
    if crate::state::filter_reaches_other_zones(filter) {
        state
            .arena
            .iter()
            .filter(|(_, o)| matches(o))
            .map(|(id, _)| crate::effects::EffectFilter::object(state, id))
            .collect()
    } else {
        state
            .battlefield_seen()
            .filter(|id| state.object(*id).is_some_and(matches))
            .map(|id| crate::effects::EffectFilter::object(state, id))
            .collect()
    }
}

/// Whether `filter` directly or recursively contains [`Filter::ControlledBy`]
/// or [`Filter::ControlledByChooser`].
pub(super) fn filter_reads_resolution_player(filter: &baylee_cards_dsl::Filter) -> bool {
    filter_reads_resolution_player_at(filter, 0)
}

fn filter_reads_resolution_player_at(filter: &baylee_cards_dsl::Filter, depth: u8) -> bool {
    use baylee_cards_dsl::Filter;
    if depth >= 8 {
        return false;
    }
    match filter {
        Filter::ControlledBy(_)
        | Filter::OwnedBy(_)
        | Filter::AttachedToPlayer(_)
        | Filter::ControlledByChooser
        | Filter::CreatedBySource
        | Filter::AttachedHostOfRemembered
        | Filter::BlockedByRemembered
        | Filter::IsRemembered
        | Filter::NotRemembered
        | Filter::SharesCardTypeWithRemembered
        | Filter::SharesNameWithRemembered => true,
        Filter::CmcAtMostAmount(amt)
        | Filter::CmcEqualsAmount(amt)
        | Filter::PowerAtMostAmount(amt)
        | Filter::PowerAtLeastAmount(amt)
        | Filter::PowerEqualsAmount(amt)
        | Filter::ToughnessEqualsAmount(amt)
        | Filter::ToughnessAtMostAmount(amt)
        | Filter::ToughnessAtLeastAmount(amt) => amount_reads_resolution_player_at(amt, depth + 1),
        Filter::And(parts) | Filter::Or(parts) => parts
            .iter()
            .any(|f| filter_reads_resolution_player_at(f, depth)),
        Filter::Not(f)
        | Filter::AttachedTo(f)
        | Filter::HasAttached(f)
        | Filter::BlockedThisTurnBy(f)
        | Filter::LowestManaValueOnBattlefield(f)
        | Filter::GreatestPowerOfItsController(f)
        | Filter::GreatestManaValueOfItsController(f)
        | Filter::SharesAColorWith(f)
        | Filter::SharesColorWithMostCommon(f)
        | Filter::SharesCreatureTypeWith(f)
        | Filter::ControllerControls(f)
        | Filter::SharesNameWithPermanent(f)
        | Filter::SharesNameWithCardInGraveyard(f)
        | Filter::TargetsYouControl(f) => filter_reads_resolution_player_at(f, depth),
        _ => false,
    }
}

#[allow(clippy::too_many_lines)]
fn amount_reads_resolution_player_at(amount: &baylee_cards_dsl::Amount, depth: u8) -> bool {
    use baylee_cards_dsl::{Amount as A, PlayerRel as P};
    if depth >= 8 {
        return false;
    }
    let rel_needs_res = |rel: P| {
        matches!(
            rel,
            P::Chosen
                | P::ControllerOfTarget
                | P::OwnerOfTarget
                | P::TargetPlayerOrController
                | P::FirstTargetPlayerOrController
                | P::SecondTargetPlayerOrController
                | P::ThirdTargetPlayerOrController
                | P::RememberedController
                | P::RememberedOwner
                | P::RememberedPlayer
                | P::RememberedOpponent
                | P::UnrememberedPlayer
                | P::Recipient
                | P::OtherOpponents
        )
    };
    match amount {
        A::RememberedCount
        | A::RememberedManaValue
        | A::RememberedPower
        | A::RememberedToughness
        | A::EventManaSpentToCast
        | A::EventColors
        | A::EventManaSymbols(_)
        | A::ExtraTurnsBegun
        | A::TargetManaSpentToCast => true,
        A::LibrarySize(r)
        | A::StartingDeckSize(r)
        | A::HandSize(r)
        | A::LifeTotal(r)
        | A::StartingLifeTotal(r)
        | A::LifeGainedThisTurn(r)
        | A::LifeLostThisTurn(r)
        | A::HighestLifeLostThisTurn(r)
        | A::PlayersWhoLostLifeThisTurn(r)
        | A::CardsDiscardedThisTurn(r)
        | A::Players(r)
        | A::SpellsWarpedThisTurn(r)
        | A::ManaExpendedOnSpellsThisTurn(r)
        | A::CommanderCasts(r)
        | A::HighestCardsDrawnThisTurn(r)
        | A::HighestSpellsCastThisTurn(r)
        | A::DistinctCardTypesCastThisTurn(r)
        | A::DistinctSacrificedCardTypesThisTurn(r)
        | A::EnergyRemovedThisTurn(r)
        | A::TimesDoneThisTurn(r, _) => rel_needs_res(*r),
        A::ControlledCount { who, filter }
        | A::EnteredThisTurn {
            owner_or_ctrl: who,
            filter,
            ..
        }
        | A::TokensCreatedThisTurn {
            creator: who,
            filter,
        }
        | A::LeftZoneThisTurn {
            owner_or_ctrl: who,
            filter,
            ..
        }
        | A::PermanentsSacrificedThisTurn { who, filter }
        | A::SpellsCastMatchingThisTurn {
            caster: who,
            filter,
        }
        | A::OtherSpellsCastThisTurn {
            caster: who,
            filter,
        }
        | A::CreaturesAttackedThisTurn {
            controller: who,
            filter,
        }
        | A::HighestControlledCount { among: who, filter } => {
            rel_needs_res(*who) || filter_reads_resolution_player_at(filter, depth + 1)
        }
        A::TotalCountersAmong {
            controller, filter, ..
        } => {
            controller.is_some_and(rel_needs_res)
                || filter_reads_resolution_player_at(filter, depth + 1)
        }
        A::DistinctManaValuesInZone { zone, filter }
        | A::DistinctNames { zone, filter }
        | A::TotalManaValueInZone { zone, filter }
        | A::DistinctExactManaCostsInZone { zone, filter }
        | A::DistinctCardTypesInZone { zone, filter } => {
            matches!(
                zone,
                baylee_cards_dsl::ZoneSel::GraveyardOf(r)
                    | baylee_cards_dsl::ZoneSel::HandOf(r)
                    | baylee_cards_dsl::ZoneSel::LibraryOf(r)
                    if rel_needs_res(*r)
            ) || matches!(zone, baylee_cards_dsl::ZoneSel::HandChosen)
                || filter_reads_resolution_player_at(filter, depth + 1)
        }
        A::ThisWayBy { who, .. } => rel_needs_res(*who),
        A::DistinctColorsAmong(f)
        | A::DistinctPowersAmong(f)
        | A::BasicLandTypesAmong(f)
        | A::SubtypesAmong { filter: f, .. }
        | A::CountOf { filter: f, .. }
        | A::DamageThisTurn { by: f, .. }
        | A::GreatestPowerAmong(f)
        | A::GreatestToughnessAmong(f)
        | A::GreatestManaValueAmong(f) => filter_reads_resolution_player_at(f, depth + 1),
        A::Half { base: a, .. }
        | A::Divided { base: a, .. }
        | A::Times { base: a, .. }
        | A::Plus { base: a, .. }
        | A::Negated(a)
        | A::SaturatingSub { base: a, .. }
        | A::ConstantMinus { subtract: a, .. } => amount_reads_resolution_player_at(a, depth + 1),
        A::Sum { left, right } | A::Difference { left, right } => {
            amount_reads_resolution_player_at(left, depth + 1)
                || amount_reads_resolution_player_at(right, depth + 1)
        }
        A::IfCondition {
            then, otherwise, ..
        } => {
            amount_reads_resolution_player_at(then, depth + 1)
                || amount_reads_resolution_player_at(otherwise, depth + 1)
        }
        _ => false,
    }
}

/// Evaluate `filter` inside a resolution, binding [`Filter::ControlledBy`],
/// [`Filter::ControlledByChooser`], and announced `res.x`.
pub(super) fn matches_in_resolution(
    filter: &baylee_cards_dsl::Filter,
    state: &GameState,
    obj: &GameObject,
    you: PlayerId,
    res: &Resolution,
    chooser: Option<PlayerId>,
) -> bool {
    matches_in_resolution_with_chars(filter, state, obj, obj.characteristics(), you, res, chooser)
}

pub(super) fn matches_in_resolution_with_chars(
    filter: &baylee_cards_dsl::Filter,
    state: &GameState,
    obj: &GameObject,
    chars: &Characteristics,
    you: PlayerId,
    res: &Resolution,
    chooser: Option<PlayerId>,
) -> bool {
    use baylee_cards_dsl::Filter;
    if obj.is_merged_component() {
        return false;
    }
    match filter {
        Filter::Another => {
            obj.id != res.source
                || subjects::source(state, res).is_some_and(|source| source.version != obj.version)
        }
        Filter::ControlledBy(rel) => players_of(*rel, state, you, res).contains(&obj.controller),
        Filter::OwnedBy(rel) => players_of(*rel, state, you, res).contains(&obj.owner),
        Filter::AttachedToPlayer(rel) => obj
            .attached_player()
            .is_some_and(|host| players_of(*rel, state, you, res).contains(&host)),
        Filter::ControlledByChooser => chooser == Some(obj.controller),
        Filter::CreatedBySource => subjects::source(state, res).is_some_and(|src_ref| {
            obj.riders
                .contains(&crate::object::Rider::CreatedBy(src_ref))
        }),
        Filter::AttachedHostOfRemembered => res.subject.remembered().is_some_and(|rem| {
            rem.iter().any(|r| {
                state.object(r.reference.object).is_some_and(|att| {
                    att.zone == crate::zone::Zone::Battlefield
                        && att.version == r.reference.version
                        && att.attached_to == Some(obj.id)
                })
            })
        }),
        Filter::BlockedByRemembered => res.subject.remembered().is_some_and(|rem| {
            rem.iter().any(|r| {
                state.combat.is_blocking(r.reference.object, obj.id)
                    || crate::eval::blocked_this_turn(state, r.reference.object, obj.id)
            })
        }),
        Filter::CmcAtMostX => res.x.is_none_or(|x| chars.mana_value() <= x),
        Filter::CmcExactlyX => res.x.is_none_or(|x| chars.mana_value() == x),
        Filter::TwiceCmcExactlyX => res
            .x
            .is_none_or(|x| chars.mana_value().saturating_mul(2) == x),
        Filter::CmcAtMostAmount(amt)
        | Filter::CmcEqualsAmount(amt)
        | Filter::PowerAtMostAmount(amt)
        | Filter::PowerAtLeastAmount(amt)
        | Filter::PowerEqualsAmount(amt)
        | Filter::ToughnessEqualsAmount(amt)
        | Filter::ToughnessAtMostAmount(amt)
        | Filter::ToughnessAtLeastAmount(amt) => {
            let Some(_guard) = eval::DynamicFilterDepthGuard::enter() else {
                return false;
            };
            let (mag, negative) = eval::signed_greatest(state, amt, |among, object| {
                matches_in_resolution(among, state, object, you, res, None)
            })
            .unwrap_or_else(|| (amount2(amt, state, you, res), amt.is_negative()));
            eval::match_dynamic_amount_filter(filter, chars, mag, negative)
        }
        Filter::IsRemembered
        | Filter::NotRemembered
        | Filter::SharesCardTypeWithRemembered
        | Filter::SharesNameWithRemembered => {
            matches_remembered_filter(filter, state, obj, chars, res.subject.remembered())
        }
        Filter::PowerAtMostReference => reference_chars(res, state)
            .is_some_and(|reference| eval::at_most_power(chars, reference)),
        Filter::SharesCardTypeWithReference => {
            reference_chars(res, state).is_some_and(|c| chars.types.intersects(c.types))
        }
        Filter::And(parts) => parts
            .iter()
            .all(|f| matches_in_resolution_with_chars(f, state, obj, chars, you, res, chooser)),
        Filter::Or(parts) => parts
            .iter()
            .any(|f| matches_in_resolution_with_chars(f, state, obj, chars, you, res, chooser)),
        Filter::Not(f) => {
            !matches_in_resolution_with_chars(f, state, obj, chars, you, res, chooser)
        }
        Filter::AttachedTo(inner) => obj
            .attached_to
            .and_then(|host| state.object(host))
            .is_some_and(|host_obj| {
                matches_in_resolution(inner, state, host_obj, you, res, chooser)
            }),
        Filter::HasAttached(inner) => state.battlefield_seen().any(|id| {
            state.object(id).is_some_and(|attached| {
                attached.attached_to == Some(obj.id)
                    && matches_in_resolution(inner, state, attached, you, res, chooser)
            })
        }),
        Filter::ControllerControls(inner) => state.battlefield_seen().any(|id| {
            state.object(id).is_some_and(|perm| {
                perm.controller == obj.controller
                    && matches_in_resolution(inner, state, perm, you, res, chooser)
            })
        }),
        other => {
            eval::matches_projected_with_context(other, state, obj, chars, you, res.rule_context())
        }
    }
}

/// The seats a [`PlayerRel`] names *during a resolution*.
///
/// [`eval::players`] answers the half that the state alone can answer, and
/// deliberately answers `None` for the two relations that need the
/// resolution's own context: `Chosen` is the player this spell or ability
/// targeted, `ControllerOfTarget` is read off its first object target. An
/// effect that reaches for `eval::players` directly therefore does *nothing*
/// on a card that says "target opponent" — which is exactly how Abraded
/// Bluffs shipped as a land that deals no damage. **Every effect inside a
/// resolution asks this function**, whatever relation the card names; the
/// `other` arm below is the only place in the module that may unwrap the
/// state-only half, and its `expect` is unreachable because the two context
/// relations are matched above it.
#[allow(clippy::too_many_lines)] // Exhaustive PlayerRel resolution dispatch table.
pub(super) fn players_of(
    rel: PlayerRel,
    state: &GameState,
    you: PlayerId,
    res: &Resolution,
) -> Vec<PlayerId> {
    let mut recipients = match rel {
        PlayerRel::OwnerOfSource => state
            .damage_source(res.source, source_version(state, res))
            .map(|source| source.owner)
            .filter(|p| !state.has_left(*p))
            .into_iter()
            .collect(),
        PlayerRel::ChosenBySource => state
            .damage_source(res.source, source_version(state, res))
            .and_then(crate::object::GameObject::chosen_opponent_for_rules)
            .or_else(|| {
                state
                    .object_or_departed(res.source)
                    .and_then(crate::object::GameObject::chosen_opponent_for_rules)
            })
            .filter(|p| !state.has_left(*p))
            .into_iter()
            .collect(),
        PlayerRel::SecondChosenBySource => state
            .damage_source(res.source, source_version(state, res))
            .and_then(crate::object::GameObject::second_chosen_player)
            .or_else(|| {
                state
                    .object_or_departed(res.source)
                    .and_then(crate::object::GameObject::second_chosen_player)
            })
            .filter(|p| !state.has_left(*p))
            .into_iter()
            .collect(),
        PlayerRel::YouAndTargetOpponent => {
            let mut out = Vec::with_capacity(2);
            if !state.has_left(you) {
                out.push(you);
            }
            if let Some(opp) = res
                .target_players
                .iter()
                .chain(res.chosen_player.iter().copied())
                .find(|&p| state.is_opponent(p, you) && !state.has_left(p))
                && !out.contains(&opp)
            {
                out.push(opp);
            }
            out
        }
        PlayerRel::Chosen => res
            .chosen_player
            .or_else(|| {
                (res.target_players.len() == 1)
                    .then(|| res.target_players.iter().next())
                    .flatten()
            })
            .map_or_else(|| several_players::targeted(state, res), |p| vec![p]),
        // Only an instruction applying to each player names one, and it
        // reads its amounts through `amount_for_player`.
        PlayerRel::Recipient => Vec::new(),
        PlayerRel::FirstTargetPlayerOrController => target_groups::first_player(state, res)
            .into_iter()
            .collect(),
        PlayerRel::SecondTargetPlayerOrController => target_groups::second_player(state, res)
            .into_iter()
            .collect(),
        PlayerRel::ThirdTargetPlayerOrController => target_groups::third_player(state, res)
            .into_iter()
            .collect(),
        PlayerRel::RememberedController => {
            remembered::remembered_controllers(state, res.subject.remembered())
        }
        PlayerRel::RememberedOwner => {
            remembered::remembered_owners(state, res.subject.remembered())
        }
        PlayerRel::RememberedPlayer => {
            remembered::remembered_players_live(state, res.subject.remembered_players())
        }
        PlayerRel::RememberedOpponent => {
            remembered::remembered_opponents(state, res.subject.remembered_players(), you)
        }
        PlayerRel::UnrememberedPlayer => {
            remembered::unremembered_players(state, res.subject.remembered_players())
        }
        // A card has its owner wherever it is (CR 108.3).
        PlayerRel::OwnerOfEvent => res
            .subject
            .event_identity()
            .and_then(|(r, _)| res.subject.remembered_by_ref(r))
            .map(|rem| rem.lki.owner)
            .or_else(|| {
                res.event_object
                    .and_then(|id| state.object_or_departed(id))
                    .map(|o| o.owner)
            })
            // A token that left is no more by now, and whose it was is known
            // as it last was (CR 111.7, 608.2h).
            // COMPAT(rules_revision 6): below it nobody was found.
            .or_else(|| {
                let (version, _) =
                    event_object_identity(state, res).filter(|_| state.rules_revision >= 6)?;
                state
                    .damage_source(res.event_object?, Some(version))
                    .map(|o| o.owner)
            })
            .filter(|p| !state.has_left(*p))
            .into_iter()
            .collect(),
        PlayerRel::OwnerOfTarget => res
            .targets
            .first()
            .and_then(|t| state.object_or_departed(*t))
            .map(|o| o.owner)
            .filter(|p| !state.has_left(*p))
            .into_iter()
            .collect(),
        // Of the triggering attacker, or the source for a nontriggered instruction (CR 508.5).
        PlayerRel::DefendingPlayer => {
            let named = res.event_object.unwrap_or(res.source);
            // The event of "becomes blocked" is about the blocker, which
            // attacked nobody: the attacker is the source or what it is
            // attached to.
            // COMPAT(rules_revision 6): below it the blocker was asked, and
            // with several opponents the instruction found nobody.
            let attacker = if state.rules_revision < 6 {
                named
            } else {
                [
                    Some(named),
                    Some(res.source),
                    attached_host(state, res).map(|(host, _)| host),
                ]
                .into_iter()
                .flatten()
                .find(|&object| eval::last_defender(state, object).is_some())
                .unwrap_or(named)
            };
            eval::defending_player_of(state, attacker, you)
                .into_iter()
                .collect()
        }
        // Last known first (CR 608.2h), for the same reason as the event's
        // below: "Exile target creature. Its controller gains life …" reads
        // its second sentence after the first has moved the creature, and
        // nothing controls a card in exile.
        PlayerRel::TargetPlayerOrController => res
            .target_players
            .iter()
            .next()
            .or(res.chosen_player)
            .map_or_else(
                || players_of(PlayerRel::ControllerOfTarget, state, you, res),
                |player| vec![player],
            ),
        PlayerRel::ControllerOfTarget => res
            .targets
            .first()
            .and_then(|t| {
                res.target_lki
                    .as_ref()
                    .and_then(|all| {
                        all.iter().find(|lki| {
                            lki.id == *t
                                && state.object(*t).is_none_or(|o| o.version != lki.version)
                        })
                    })
                    .map(|lki| lki.controller)
                    .or_else(|| state.last_known_controller(*t))
            })
            .into_iter()
            .collect(),
        // Last known first (CR 603.10a): the object left the battlefield,
        // and what it is now — a card in a graveyard, or no object at all —
        // is controlled by nobody. An event about a permanent that is still
        // there (an enter trigger) has no look-back entry and answers with
        // the controller it has now, or with the opponent under whom it
        // entered where the trigger is about an opponent's. A player who has since left the game
        // is nobody's "that player" (CR 800.4a).
        PlayerRel::ControllerOfEvent => event_controller_of_resolution(state, res)
            .into_iter()
            .collect(),
        // Off the triggered ability, where stacking it wrote the player the
        // event was about — who drew, who cast, the one it dealt damage to
        // — as `Amount::EventAmount` reads the amount. One seat, never each
        // opponent: an ability with no such event names nobody.
        PlayerRel::EventPlayer | PlayerRel::DamagedPlayer => res
            .subject
            .event_player()
            .or_else(|| {
                state.object(res.on_stack).and_then(|o| {
                    o.riders.iter().find_map(|r| match r {
                        crate::object::Rider::EventPlayer(seat) => Some(*seat),
                        _ => None,
                    })
                })
            })
            .filter(|seat| !state.has_left(*seat))
            .into_iter()
            .collect(),
        // "Enchanted land's controller" (CR 303.4e): whoever controls what
        // the source is attached to now. An Aura that has left, or that
        // enchants nothing, names nobody.
        PlayerRel::ControllerOfAttached => eval::controller_of_attached(state, res.source)
            .into_iter()
            .collect(),
        PlayerRel::EnchantedPlayer => enchanted_player_of_resolution(state, res)
            .into_iter()
            .collect(),
        PlayerRel::GiftRecipient => gift_recipient_of_resolution(state, res)
            .filter(|seat| !state.has_left(*seat))
            .into_iter()
            .collect(),
        PlayerRel::OtherOpponents => {
            let excluded = res.subject.event_player().or_else(|| {
                state.object(res.on_stack).and_then(|o| {
                    o.riders.iter().find_map(|r| match r {
                        crate::object::Rider::EventPlayer(seat) => Some(*seat),
                        _ => None,
                    })
                })
            });
            state
                .players
                .iter()
                .filter(|p| !p.has_lost() && state.is_opponent(p.id, you) && Some(p.id) != excluded)
                .map(|p| p.id)
                .collect()
        }
        other => eval::players(other, state, you)
            .expect("the context relations are matched above this arm"),
    };
    if let Some(scope) = state.scope(res.controller) {
        recipients.retain(|&p| scope.contains(p));
    }
    recipients
}

fn event_controller_of_resolution(state: &GameState, res: &Resolution) -> Option<PlayerId> {
    state
        .object(res.on_stack)
        .and_then(|o| {
            o.riders.iter().find_map(|r| match r {
                crate::object::Rider::EventDeparture(controller, _) => Some(*controller),
                _ => None,
            })
        })
        .or_else(|| {
            res.subject
                .event_identity()
                .and_then(|(r, _)| res.subject.remembered_by_ref(r))
                .map(|rem| rem.lki.controller)
        })
        .or_else(|| {
            res.subject.event_source_version.is_none().then(|| {
                crate::trigger::keeps_entered_under(state, res.on_stack, res.event_object)
            })?
        })
        .or_else(|| {
            res.event_object.and_then(|id| {
                if let Some((version, _)) = event_object_identity(state, res) {
                    state
                        .damage_source(id, Some(version))
                        .map(|object| object.controller)
                } else if let Some(version) = res.subject.event_source_version {
                    state
                        .damage_source(id, Some(version))
                        .map(|object| object.controller)
                } else {
                    state.last_known_controller(id)
                }
            })
        })
        .filter(|seat| !state.has_left(*seat))
}

/// The opponent a resolving Gift spell or permanent ability promised a gift to
/// (`CR 702.174a–b`), read from the resolving spell or the ability's source
/// incarnation (`CR 608.2h`).
pub(crate) fn gift_recipient_of_resolution(
    state: &GameState,
    res: &Resolution,
) -> Option<PlayerId> {
    let from = |object: &crate::object::GameObject| {
        object.riders.iter().find_map(|r| match r {
            crate::object::Rider::GiftPromisedTo(p) => Some(*p),
            _ => None,
        })
    };
    state
        .object(res.on_stack)
        .filter(|object| object.kind == crate::object::ObjectKind::Spell)
        .and_then(from)
        .or_else(|| {
            state
                .damage_source(res.source, source_version(state, res))
                .and_then(from)
        })
        .or_else(|| state.object(res.on_stack).and_then(from))
}

/// "Enchanted player" (CR 303.4b, CR 303.4m): the player `res.source` enchants
/// now, or the last known player it enchanted if the Aura left the battlefield
/// while its ability waited on the stack (CR 608.2h).
fn enchanted_player_of_resolution(state: &GameState, res: &Resolution) -> Option<PlayerId> {
    eval::enchanted_player(state, res.source)
        .or_else(|| {
            state.object(res.on_stack).and_then(|o| {
                o.riders.iter().find_map(|r| match r {
                    crate::object::Rider::SourceAttachmentPlayerLki(seat) => Some(*seat),
                    _ => None,
                })
            })
        })
        .or_else(|| {
            source_version(state, res)
                .and_then(|version| {
                    state.source_object(baylee_core::ids::DamageSourceRef {
                        object: res.source,
                        version,
                    })
                })
                .and_then(super::object::GameObject::attached_player)
        })
        .filter(|seat| !state.has_left(*seat))
}

/// Flattens nested `Sequence`s into one flat op list.
#[must_use]
pub fn flatten(effects: &'static [Effect]) -> Vec<Effect> {
    fn go(e: &Effect, out: &mut Vec<Effect>) {
        match e {
            Effect::Sequence(parts) => {
                for p in *parts {
                    go(p, out);
                }
            }
            other => out.push(*other),
        }
    }
    let mut out = Vec::new();
    for e in effects {
        go(e, &mut out);
    }
    out
}

/// What the resolution machine produced.
#[derive(Debug)]
#[allow(clippy::large_enum_variant)] // The result moves a choice directly into the driver; boxing adds an allocation at every suspension.
pub enum Flow {
    /// All operations are done.
    Complete,
    /// Settle entry modifiers and their following actions without granting priority.
    Enter,
    /// Suspended: a choice is required (pending is set by the caller).
    Wait(Pending),
}

/// Runs a resolution until it completes or suspends on a choice.
#[must_use]
pub fn run(state: &mut GameState, res: &mut Resolution) -> Flow {
    let previous_subject = state.per_turn.other_head.step_subject;
    state.per_turn.other_head.step_subject =
        crate::trigger::shared_step::stack_subject(state, res.on_stack)
            .or_else(|| active::delayed_player(state, res));
    let prev_color = state.resolution_chosen_color;
    let prev_number = state.resolution_chosen_number;
    let prev_remembered = state.resolution_remembered.take();
    let prev_remembered_players = state.resolution_remembered_players.take();
    let prev_exiler = state.active_exiler.replace(res.controller);
    state.resolution_chosen_color = res.subject.chosen_color.map(|c| (res.source, c));
    state.resolution_chosen_number = res.subject.chosen_number.map(|n| (res.source, n));
    state.resolution_remembered = res
        .subject
        .remembered_objects
        .as_ref()
        .map(|r| (res.source, std::sync::Arc::clone(r)));
    state.resolution_remembered_players = if res.subject.remembered_players.is_empty() {
        None
    } else {
        Some((res.source, res.subject.remembered_players.clone()))
    };
    let flow = run_inner(state, res);
    state.per_turn.other_head.step_subject = previous_subject;
    state.resolution_chosen_color = prev_color;
    state.resolution_chosen_number = prev_number;
    state.resolution_remembered = prev_remembered;
    state.resolution_remembered_players = prev_remembered_players;
    state.active_exiler = prev_exiler;
    flow
}

fn init_resolution_lki(state: &GameState, res: &mut Resolution) {
    if !res.mana_ability {
        let index = state
            .object(res.on_stack)
            .and_then(|object| object.ability)
            .map_or(0, |loc| loc.index);
        res.text = state.ability_text(res.on_stack, index);
    }
    res.target_lki = Some(
        res.targets
            .iter()
            .chain(res.second_targets.iter())
            .chain(res.subject.third_targets().iter())
            .chain(res.subject.modal_steps().iter().flat_map(|step| {
                step.targets
                    .iter()
                    .chain(step.second_targets.iter())
                    .chain(step.third_targets.iter())
            }))
            .filter_map(|&id| {
                state.object(id).map(|o| TargetLki {
                    id,
                    version: o.version,
                    controller: o.controller,
                    chars: o.characteristics().clone(),
                })
            })
            .collect(),
    );
}

/// What the instruction before this one changed is told before it begins.
fn bring_up_to_date(state: &mut GameState) {
    // Continuous effects apply at all times (CR 613), so an effect of
    // this resolution sees what the one before it did: Bridgeworks
    // Battle's "gets +2/+2 until end of turn. It fights …" is dealt at
    // the pumped power. The projection used to be refreshed only between
    // engine steps, which made every effect after a pump or a counter in
    // the same resolution read the creature as it had been before it.
    // One generation compare when nothing moved, which is every effect
    // that did not just change a characteristic.
    state.capture_entry_history();
    state.refresh_characteristics();
    state.award_enduring_stories();
    state.award_citys_blessings();
    // Each instruction is an event of its own: a source that left in an
    // earlier one applies none of its rules to this one (#291). Not
    // after `exec`, which may have suspended in the middle of one.
    crate::replacement::expire_departed_rules(state);
    state.note_trigger_rules();
    state.close_departures();
}

fn run_inner(state: &mut GameState, res: &mut Resolution) -> Flow {
    subjects::flush(state, res);
    linked_reanimation::flush(state, res);
    // A payment may have moved several cards just before this resolution
    // began (including a mana ability). Settle that order before any effect
    // can read the graveyard.
    if let Some(pending) = order_before_continuing(state, res, None) {
        return pending;
    }
    // The moment CR 608.2h measures from. `run` is re-entered after every
    // suspended choice, so this has to be the *first* entry and not any
    // entry, which is what the `Option` says.
    if res.target_lki.is_none() {
        init_resolution_lki(state, res);
    }
    loop {
        subjects::follow_entered(state, res);
        if let Some(pending) = crate::replacement::counter_order::pending(state) {
            res.awaiting = Some(AwaitingOp::CounterPlacementChoice);
            return Flow::Wait(pending);
        }
        if let Some(pending) = crate::sba::destruction_choice(state) {
            res.awaiting = Some(match pending {
                Pending::YesNo {
                    prompt: YesNoPrompt::UseShieldCounter { .. },
                    ..
                } => AwaitingOp::ShieldCounterChoice,
                Pending::YesNo {
                    prompt: YesNoPrompt::UseDamageClearingReplacement { .. },
                    ..
                } => AwaitingOp::DamageClearingChoice,
                _ => AwaitingOp::RegenerationChoice,
            });
            return Flow::Wait(pending);
        }
        // A draw Island Sanctuary may replace, queued by the instruction
        // before (or by an answer this resolution just took), is asked
        // about before the next one runs (CR 614.11a).
        if let Some(pending) = ask_offered_draw(state, res) {
            return Flow::Wait(pending);
        }
        if let Some(pending) = ask_offered_life_gain(state, res) {
            return Flow::Wait(pending);
        }
        if res.awaiting.is_none() && !res.mana_ability && state.gains_wait_behind_draws() {
            continue;
        }
        if state.owes_tokens() && !res.mana_ability {
            let since = state.journal.last_seq();
            state.entries.begin_event(since, Some(res.controller));
            let pending = token_offer::ask_owed(state, res);
            if let Some(flow) = order_before_continuing(state, res, pending) {
                return flow;
            }
        }
        if res.pc >= res.effects.len() {
            if let Some(pending) = tapped_mana::settle(state, res) {
                return Flow::Wait(pending);
            }
            break;
        }
        if state.numeric_failure.is_some() {
            return Flow::Complete;
        }
        begin_second_targets(state, res);
        let mut begins_mode = false;
        // Counted with what follows a branch, as a frame is.
        let left = res.effects.len() - res.pc + res.subject.outer_left;
        while let Some(step) = res.subject.take_modal_step(left) {
            res.begin_mode(step, state.journal.len());
            begins_mode = true;
        }
        let op = res.effects[res.pc];
        if state.archenemy().is_some()
            && let Some(pending) = active::choose(state, res, op)
        {
            return Flow::Wait(pending);
        }
        if begins_mode || res.pc == 0 || !counters::same_placement(&res.effects[res.pc - 1], &op) {
            state.journal.begin_counters();
        }
        bring_up_to_date(state);
        let since = state.journal.last_seq();
        state.entries.begin_event(since, Some(res.controller));
        let pending = unless_paid::exec(state, res, op);
        linked_reanimation::flush(state, res);
        crate::graveyard_order::capture(state, since);
        if pending.is_none() {
            advance_program(res);
            if matches!(res.awaiting, Some(AwaitingOp::Entry { .. })) {
                return Flow::Enter;
            }
        }
        if let Some(flow) = order_before_continuing(state, res, pending) {
            if matches!(flow, Flow::Wait(_)) {
                state.refresh_characteristics();
            }
            return flow;
        }
    }
    // The resolving object's own departure is the next event.
    crate::replacement::expire_departed_rules(state);
    Flow::Complete
}

/// At the second targeting mode, "target" means what that mode chose.
fn begin_second_targets(state: &GameState, res: &mut Resolution) {
    if res.retarget_left == Some(res.effects.len() - res.pc) {
        res.retarget_left = None;
        res.target_players = res.subject.second_players();
        res.chosen_player = (res.target_players.len() == 1)
            .then(|| res.target_players.iter().next())
            .flatten();
        res.targets = std::mem::take(&mut res.second_targets)
            .into_iter()
            .collect();
        let asked = state
            .object(res.on_stack)
            .and_then(crate::object::GameObject::second_target_req);
        res.subject.set_asked(Asked([asked, None, None]));
    }
}

/// Preserve an instruction's own choice while CR 404.3 is answered. The
/// program counter already names the next instruction when `next` is absent.
/// The question about the first waiting draw Island Sanctuary could replace
/// (`GameState::draws_to_offer`), once every draw ahead of it is made, or
/// about a drawn miracle card to reveal (`GameState::miracle_draws`, rules
/// revision 1 on).
///
/// Never while another question of this resolution is out, which would be
/// overwritten, and never inside a mana ability, which asks nothing it does
/// not print: the machine asks those (`Engine::offer_queued_draw`).
fn ask_offered_draw(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    if res.awaiting.is_some()
        || res.mana_ability
        || (state.draws_to_offer.is_empty() && state.miracle_draws.is_empty())
    {
        return None;
    }
    let (player, source) = state.next_draw_offer()?;
    res.awaiting = Some(AwaitingOp::SkipDraw { source });
    Some(state.draw_offer_question(player, source))
}

/// Asks about a contested life gain before the resolution's next instruction.
/// Draws produced by Lich are settled first, through `ask_offered_draw`.
fn ask_offered_life_gain(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    if res.awaiting.is_some() || res.mana_ability || state.life_gains_to_offer.is_empty() {
        return None;
    }
    let player = state.next_life_gain_offer()?;
    res.awaiting = Some(AwaitingOp::LifeGainReplacement);
    Some(state.life_gain_question(player))
}

fn order_before_continuing(
    state: &mut GameState,
    res: &mut Resolution,
    next: Option<Pending>,
) -> Option<Flow> {
    // COMPAT(game_type): a departure can settle the objective during an
    // instruction. Stop before asking another question or running the next.
    if state.game_end.is_some() && state.has_variant() {
        return Some(Flow::Complete);
    }
    if matches!(res.awaiting, Some(AwaitingOp::Entry { .. })) {
        return next.map(Flow::Wait);
    }
    let entry_choice = crate::entry::advance(state);
    if entry_choice.is_some() || state.entries.has_after() {
        let next = next.map(|pending| {
            Box::new((
                res.awaiting.take().expect("instruction continuation"),
                pending,
            ))
        });
        res.awaiting = Some(AwaitingOp::Entry { next, after: None });
        return Some(entry_choice.map_or(Flow::Enter, Flow::Wait));
    }
    // A nested program already suspended on this very queue.
    if matches!(res.awaiting, Some(AwaitingOp::GraveyardOrder { .. })) {
        return next.map(Flow::Wait);
    }
    let Some(question) = crate::graveyard_order::pending(state) else {
        return next.map(Flow::Wait);
    };
    let next =
        next.map(|pending| Box::new((res.awaiting.take().expect("choice continuation"), pending)));
    res.awaiting = Some(AwaitingOp::GraveyardOrder { next });
    Some(Flow::Wait(question))
}

/// Continue the original instruction after every entry replacement has finished.
pub(crate) fn resume_entries(state: &mut GameState, res: &mut Resolution) -> Flow {
    let prev_exiler = state.active_exiler.replace(res.controller);
    linked_reanimation::flush(state, res);
    subjects::follow_entered(state, res);
    let Some(AwaitingOp::Entry { next, after }) = res.awaiting.take() else {
        state.active_exiler = prev_exiler;
        unreachable!("entry continuation")
    };
    if let Some(after) = after {
        debug_assert!(next.is_none(), "post-entry work owns its next decision");
        if let Some(pending) = after_entry::resume(state, res, after) {
            state.active_exiler = prev_exiler;
            state.refresh_characteristics();
            return Flow::Wait(pending);
        }
        advance_program(res);
        state.active_exiler = prev_exiler;
        return run(state, res);
    }
    state.active_exiler = prev_exiler;
    if let Some(next) = next {
        let (awaiting, pending) = *next;
        res.awaiting = Some(awaiting);
        state.refresh_characteristics();
        Flow::Wait(pending)
    } else {
        run(state, res)
    }
}

/// Counted copies retain one instruction across every target-choice suspension.
fn advance_program(res: &mut Resolution) {
    if res.loot.is_none()
        && res.coin_stake.is_none()
        && res.draw_watch.is_none()
        && !matches!(res.awaiting, Some(AwaitingOp::Entry { after: Some(_), .. }))
        && !matches!(res.effects.get(res.pc), Some(Effect::CopyThisSpell { amount: Amount::Fixed(n) }) if *n > 0)
    {
        res.pc += 1;
    }
}

fn finish_choice(state: &mut GameState, res: &mut Resolution, since: u64) -> Flow {
    crate::graveyard_order::capture(state, since);
    advance_program(res);
    match order_before_continuing(state, res, None) {
        Some(flow) => flow,
        None => run(state, res),
    }
}

fn next_choice(state: &mut GameState, res: &mut Resolution, since: u64, pending: Pending) -> Flow {
    crate::graveyard_order::capture(state, since);
    order_before_continuing(state, res, Some(pending)).expect("next choice")
}

/// Sylvan Library's second question: which of `cards` go back on top of
/// the library, the rest paid for with `life` each. Everything the life
/// total cannot cover has to go back (CR 119.4), which is the minimum.
fn put_back_question(
    state: &GameState,
    res: &mut Resolution,
    cards: Vec<ObjectId>,
    life: u16,
) -> Option<Pending> {
    if cards.is_empty() {
        return None;
    }
    let you = res.controller;
    let n = u8::try_from(cards.len()).unwrap_or(u8::MAX);
    let payable = if life == 0 {
        u32::from(n)
    } else {
        u32::try_from(state.life_payable(you)).unwrap_or(0) / u32::from(life)
    };
    let must_go_back = u32::from(n).saturating_sub(payable);
    res.awaiting = Some(AwaitingOp::PayOrPutBack {
        cards: cards.clone(),
        life,
    });
    Some(Pending::ChooseCards {
        player: you,
        options: cards,
        min: u8::try_from(must_go_back).unwrap_or(n),
        max: n,
        prompt: ChoicePrompt::PutBackOnTop,
        total: None,
    })
}

/// Whether `owner` stands in `rel` to `you`: "a card an opponent owns".
fn owner_is(state: &GameState, rel: PlayerRel, owner: PlayerId, you: PlayerId) -> bool {
    match rel {
        PlayerRel::You => owner == you,
        PlayerRel::Opponent | PlayerRel::EachOpponent => state.is_opponent(owner, you),
        PlayerRel::EachPlayer => true,
        _ => false,
    }
}

/// Commit a printed damage rider within its damage event (CR 615.5). A life
/// gain, counter placement, token entry or mill can enqueue a replacement
/// choice. The enclosing engine or resolution presents it to the player.
pub(crate) fn commit_damage_rider(
    state: &mut GameState,
    res: &mut Resolution,
    rider: baylee_cards_dsl::DamageRider,
) {
    state.capture_entry_history();
    state.refresh_characteristics();
    let since = state.journal.last_seq();
    state.entries.begin_event(since, Some(res.controller));
    for &op in rider.instruction() {
        // A part of the instruction that deals the damage, not one of its own.
        let choice = exec_once(state, res, op);
        if choice.is_some() {
            if let Some(AwaitingOp::Damage(mut dmg)) = res.awaiting.take() {
                dmg.finish_immediately(state);
            } else {
                panic!("damage riders commit immediate instructions");
            }
        }
    }
    crate::graveyard_order::capture(state, since);
    state.refresh_characteristics();
}

/// Executes one operation; returns `Some(pending)` when it suspends.
fn exec(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    token_offer::carry_out(state, res, op, exec_once)
}

#[allow(clippy::too_many_lines)] // flat dispatch table between choice and immediate ops
fn exec_once(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    let before = subjects::before(state, res);
    let next_effect = state.effects.hashed_parts().2;
    let op = res.text.effect_immediate(op);
    let pending = match op {
        Effect::SearchLibrary { .. }
        | Effect::SearchLibraryBeforeShuffle { .. }
        | Effect::SearchAndReveal { .. }
        | Effect::SearchLibraryEach { .. }
        | Effect::SearchSharedLandType
        | Effect::SearchWithManaDifference { .. }
        | Effect::TargetedGraveyardToTop
        | Effect::EachPlayerSearchBeforeShuffle { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore { .. }
        | Effect::ScryFor { .. }
        | Effect::PutFromHandOnTop { .. }
        | Effect::PutFromHandOntoBattlefield { .. }
        | Effect::MayPutFromHandOntoBattlefieldAttachIfEquipment { .. }
        | Effect::OptionalBasicLandSearchFor { .. }
        | Effect::SearchLibraryOf { .. }
        | Effect::SearchLibraryUpTo { .. }
        | Effect::SearchLibraryDistinctNames { .. }
        | Effect::SearchOpponentSplits { .. }
        | Effect::PlayerMayPayOr { .. }
        | Effect::PlayerMayWaterbendOr { .. }
        | Effect::PlayerMayPayThen { .. }
        | Effect::PlayerMayPayThenElse { .. }
        | Effect::PlayerMayPayManaEachThenElse { .. }
        | Effect::UntapChosenPayingEach { .. }
        | Effect::PlayerMayPayManaOr { .. }
        | Effect::PayManaOrLose { .. }
        | Effect::PlayerMayPayManaThen { .. }
        | Effect::PayAnyNumberOfTimes { .. }
        | Effect::MayPayEnergyOr { .. }
        | Effect::PlayerMayPayLifeOr { .. }
        | Effect::PlayerMayPayLifeThen { .. }
        | Effect::PlayerMayGetPoisonOr { .. }
        | Effect::MayExileFromYourGraveyardThen { .. }
        | Effect::ReturnChosenLinkedToBattlefield { .. }
        | Effect::MayRemoveCountersSelfCreateTokens { .. }
        | Effect::MayExileTokensCreatedWithThisForCounters { .. }
        | Effect::EachPlayerMayPutFromHandOntoBattlefieldRepeatUntilNone { .. }
        | Effect::PlayerMayMillOr { .. }
        | Effect::RaidingParty
        | Effect::ChoosePhaseToSkipThisTurn
        | Effect::ChooseOne { .. }
        | Effect::ChooseOneRestricted { .. }
        | Effect::PlayerMayPayOneOfCostsOr { .. }
        | Effect::PlayerMayPayTogether(_)
        | Effect::PlayersChooseMode(_)
        | Effect::CreepingDread { .. }
        | Effect::PhyrexianGrimoire { .. }
        | Effect::TaintedPact
        | Effect::SearchLibraryAttachedToEvent { .. }
        | Effect::MayBehold { .. }
        | Effect::ChooseCardName { .. }
        | Effect::ChooseCreatureType { .. }
        | Effect::PutCounterChoice { .. }
        | Effect::GuessChosenNameInHand { .. }
        | Effect::RevealHandForGuess
        | Effect::DrawIfGuessWrong
        | Effect::ChooseNumber { .. }
        | Effect::ChooseNumberEx { .. }
        | Effect::ChoosePlayerEx { .. }
        | Effect::SecretChooseNumbers(_)
        | Effect::SecretNumberGuess { .. }
        | Effect::RepeatEachPlayerPayUntilNone { .. }
        | Effect::MoveAttachment { .. }
        | Effect::AttachChosen { .. }
        | Effect::MoveAllAttachments { .. }
        | Effect::AttachChosenThen { .. }
        | Effect::RelocateAttachment { .. }
        | Effect::DestroyWeakest { .. }
        | Effect::ExchangeGreatestManaValue { .. }
        | Effect::PlayerMayPayCostThen { .. }
        | Effect::PlayerMaySacrificeNOr { .. }
        | Effect::PlayerMaySacrificeNThen { .. }
        | Effect::SacrificeAndIf { .. }
        | Effect::PlayerMayPayCostOr { .. }
        | Effect::PayManaToPreventDamage { .. }
        | Effect::SacrificeChosenByOpponent { .. }
        | Effect::ReorderTopLibrary { .. }
        | Effect::TopToBottomInAnyOrder { .. }
        | Effect::ChaosOfRevealedPlanes { .. }
        | Effect::ReorderTopLibraryOf { .. }
        | Effect::AddManaUnlessAnyPlayerPays { .. }
        | Effect::AddMana { .. }
        | Effect::MayDo { .. }
        | Effect::MayDoFor { .. }
        | Effect::MayDoOnceEachTurn { .. }
        | Effect::MayDoElse { .. }
        | Effect::OwnerPutsOnTopOrBottom { .. }
        | Effect::OwnerPutsSecondFromTopOrBottom { .. }
        | Effect::SoulbondPair { .. }
        | Effect::Clash { .. }
        | Effect::ChooseBasicLandType
        | Effect::AnyPlayerMayPayManaAmount { .. }
        | Effect::AnyPlayerMayPayCost { .. }
        | Effect::PayLifeOrEnterTapped { .. } => exec_choice(state, res, op),
        _ => exec_immediate(state, res, op),
    };
    subjects::after(state, res, &before);
    if state.effects.hashed_parts().2 > next_effect {
        let created: smallvec::SmallVec<[baylee_core::ids::EffectId; 4]> = state
            .effects
            .iter()
            .filter(|effect| {
                effect.id.get() >= next_effect
                    && effect.origin == crate::effects::EffectOrigin::Resolution
            })
            .map(|effect| effect.id)
            .collect();
        for id in created {
            if !state
                .effect_text_overrides
                .iter()
                .any(|(known, _)| *known == id)
            {
                state
                    .effect_text_overrides
                    .push((id, crate::text_changes::TextOrigin::Frozen(res.text)));
            }
        }
    }
    pending
}

pub(super) fn soulbond_try_pair(
    state: &mut GameState,
    controller: PlayerId,
    source: ObjectId,
    source_version: Option<u32>,
    partner: ObjectId,
    partner_version: Option<u32>,
) {
    let _ = state.pair_creatures(controller, source, source_version, partner, partner_version);
}

/// The card ability a resolution belongs to.
///
/// This is the handle a seat's standing answer is stored under and the
/// label a client puts on a stack entry, so it has to name the *ability*
/// (Ondu Cleric's rally trigger) rather than only the permanent.
#[must_use]
pub fn resolving_ability(
    state: &GameState,
    res: &Resolution,
) -> Option<baylee_core::ids::AbilityRef> {
    use baylee_core::ids::AbilityRef;
    let obj = state.object(res.on_stack)?;
    if let Some(loc) = obj.ability {
        // No card, no handle: a token's, a token copy's and an emblem's
        // ability is addressed by nothing a standing answer could be filed
        // under, and saying so is the whole point of the `Option`. It used
        // to answer with card index 0, so one "always say yes" would have
        // covered every such ability at once — and a real card besides.
        return state
            .printed_ability_list(obj.id)
            .and_then(|list| list.entry(loc.index as usize))
            .and_then(|entry| entry.provenance.ability_ref())
            .or_else(|| loc.card.map(|card| AbilityRef::new(card, loc.index)));
    }
    // A spell resolving: what it does is its spell ability, which is not
    // an entry in the card's ability list.
    obj.card
        .map(|c| AbilityRef::new(c.index, AbilityRef::SPELL))
}

/// Whether an optional clause can still be done, asked before it is offered.
///
/// CR 608.2d: "The player can't choose an option that's illegal or
/// impossible." "You may sacrifice this land" after the land has gone is
/// that, and so is "you may put that card onto the battlefield" once the
/// card has left the graveyard (CR 400.7). Neither is asked, and the clause
/// does not happen; for "do this only once each turn" that also keeps the
/// turn's one go. Only these two bodies are read, each with the predicate
/// its own effect checks, and any other "may" is asked as before.
fn may_clause_possible(state: &GameState, res: &Resolution, effects: &[Effect]) -> bool {
    // COMPAT(rules_revision 6): below it a player who can't search was asked
    // all the same, and a yes shuffled the library.
    if state.rules_revision >= 6
        && let Some(possible) = search::offer_possible(state, res, effects)
    {
        return possible;
    }
    match effects {
        // The head of the list, not the whole of it: "you may sacrifice
        // this. If you do, …" is the cost and then what it buys (CR 118.12),
        // and a yes that cannot pay must not buy the rest. Safe Haven
        // destroyed in response to its upkeep trigger returned everything
        // exiled with it while the list was matched whole.
        [Effect::SacrificeSelf, ..] => zones::can_sacrifice_self(state, res),
        // COMPAT(rules_revision 9): a death trigger used to offer "you
        // may exile it" even after the card left the graveyard, granting
        // the payoff without its cost (CR 118.12, 400.7e).
        [Effect::ExileSource, ..]
            if state.rules_revision >= 9 && res.event_object == Some(res.source) =>
        {
            subjects::moving_source(state, res).is_some()
        }
        [Effect::SacrificeGrantor, ..] => zones::can_sacrifice_grantor(state, res),
        [
            Effect::RemoveAllCountersSelf { .. } | Effect::ExertSource,
            ..,
        ] => subjects::source(state, res)
            .is_some_and(|source| subjects::on_battlefield(state, source)),
        // "You may remove a time counter from this card" speaks of a card in
        // exile. COMPAT(rules_revision 6): below it that was never asked.
        [Effect::RemoveCounterSelf { kind, n }, ..] => state.object(res.source).is_some_and(|o| {
            (o.zone == crate::zone::Zone::Battlefield
                && !o.status.contains(crate::object::Status::PHASED_OUT)
                || o.zone == crate::zone::Zone::Exile
                    && state.rules_revision >= 6
                    && subjects::source(state, res)
                        .is_some_and(|source| subjects::is_current(state, source)))
                && o.counters.get(*kind) >= *n
        }),
        [
            Effect::ExileEventFromGraveyardWithCounters { .. }
            | Effect::ExileEventCardFromGraveyard
            | Effect::CaptureAffected {
                first: [Effect::ExileEventCardFromGraveyard, ..],
                ..
            },
            ..,
        ] => subjects::event_in_graveyard(state, res).is_some(),
        [Effect::RemoveCountersFromChosenExile { owner, kind, n }, ..] => {
            !exile_counters::candidates(state, res, *owner, *kind, *n).is_empty()
        }
        // COMPAT(rules_revision 6): below it both were offered with nothing
        // there, and a yes bought what follows.
        [Effect::SacrificeEvent, ..] if state.rules_revision >= 6 => {
            crate::aura_bindings::can_sacrifice_event(state, res)
        }
        [
            Effect::RemoveCounters {
                subject,
                kind,
                count: baylee_cards_dsl::RemoveCounterCount::Exact(_),
            },
            ..,
        ] if state.rules_revision >= 6 => counter_removal::possible(state, res, subject, *kind),
        [
            Effect::GraveyardToBattlefield {
                target: TargetSpec::EventObject,
                ..
            }
            | Effect::GraveyardToBattlefieldModified {
                target: TargetSpec::EventObject,
                ..
            },
        ] => res.event_object.is_some_and(|card| {
            state
                .object(card)
                .is_some_and(|o| o.zone == crate::zone::Zone::Graveyard)
        }),
        _ => true,
    }
}

/// Runs a nested branch (If*/kicked-style conditional effects) inline;
/// a suspension inside the branch splices its remaining ops into the
/// parent's program and propagates the choice.
///
/// The splice *replaces* the parent's op and starts at the nested program
/// counter, and both halves of that are load-bearing. Inserting in front of
/// the parent's op instead left the branch itself standing in the program,
/// so resuming ran back into it and asked the same question a second time —
/// Luminarch Ascension offered its quest counter twice and took two. And
/// splicing the whole nested program rather than its tail would re-run the
/// ops the branch had already finished before it suspended. Neither could
/// be seen until an effect that suspends was put inside a branch, which is
/// what [`Effect::MayDo`] did.
#[allow(clippy::too_many_lines)]
fn run_nested_with(
    state: &mut GameState,
    res: &mut Resolution,
    effects: Vec<Effect>,
    targets: SmallVec<[ObjectId; 2]>,
) -> Option<Pending> {
    let frames_before = res.subject.target_restore_frames.len();
    let capture_before = res.subject.capture_frames.len();
    let repeat_before = res.subject.repeat_frames.len();
    let acting_before = res.subject.acting_frames.len();
    // COMPAT(rules_revision 6): below it a branch counted only its own
    // instructions, and an effect that comes back to itself, last in the
    // branch, took the frame of the one around the branch for its own and did
    // nothing; that one then began again. Last Light of Durin's Day never
    // searched for it, once in a resolution. A second time would go on without
    // end (Swift Warkite), and no recorded game has one: from then on an older
    // game counts right as well.
    let whole = state.rules_revision >= 6 || res.subject.frame_taken;
    let outer_left = res.subject.outer_left;
    let outer_after_len = if whole {
        0
    } else {
        res.effects.len().saturating_sub(res.pc + 1)
    };
    // A later mode begins at its place in the outer program. Where a branch
    // counts what follows it, no place inside it is that one; where it does
    // not, the steps wait outside. COMPAT(rules_revision 6): a game that
    // reads modes as it was recorded leaves them in, and a branch with as many
    // instructions left took the next mode's targets for its own.
    let later_modes =
        (!whole && res.subject.mode().is_some()).then(|| res.subject.take_modal_steps());
    let mut nested = Resolution {
        source: res.source,
        on_stack: res.on_stack,
        controller: res.controller,
        effects,
        pc: 0,
        targets,
        second_targets: res.second_targets.clone(),
        event_object: res.event_object,
        x: res.x,
        chosen_player: res.chosen_player,
        target_players: res.target_players,
        targeted: res.targeted,
        awaiting: None,
        mana_ability: false,
        countered_source: res.countered_source,
        target_lki: res.target_lki.clone(),
        subject: res.subject.clone(),
        text: res.text,
        event_mana: res.event_mana,
        retarget_left: None,
        loot: None,
        draw_watch: None,
        this_way_from: res.this_way_from,
        coin_stake: None,
    };
    if whole {
        nested.subject.outer_left = res.instructions_left();
    }
    let flow = run(state, &mut nested);
    res.subject = nested.subject.clone();
    if let Some(steps) = later_modes {
        res.subject.set_modal_steps(steps);
    }
    res.subject.outer_left = outer_left;
    res.subject.frame_taken |= res.subject.target_restore_frames.len() < frames_before
        || res.subject.capture_frames.len() < capture_before
        || res.subject.repeat_frames.len() < repeat_before;
    state.resolution_chosen_color = res.subject.chosen_color.map(|c| (res.source, c));
    state.resolution_chosen_number = res.subject.chosen_number.map(|n| (res.source, n));
    state.resolution_remembered = res
        .subject
        .remembered_objects
        .as_ref()
        .map(|r| (res.source, std::sync::Arc::clone(r)));
    state.resolution_remembered_players = if res.subject.remembered_players.is_empty() {
        None
    } else {
        Some((res.source, res.subject.remembered_players.clone()))
    };
    match flow {
        Flow::Complete => None,
        Flow::Enter => {
            if res.subject.target_restore_frames.len() > frames_before {
                res.targets = nested.targets;
                res.target_players = nested.target_players;
                res.chosen_player = nested.chosen_player;
                res.targeted = nested.targeted;
                for frame in &mut res.subject.target_restore_frames[frames_before..] {
                    frame.tail_from_end += outer_after_len;
                }
            }
            for frame in res.subject.capture_frames.iter_mut().skip(capture_before) {
                frame.tail_from_end += outer_after_len;
            }
            if res.subject.acting_frames.len() > acting_before {
                res.controller = nested.controller;
                for frame in &mut res.subject.acting_frames[acting_before..] {
                    frame.tail_from_end += outer_after_len;
                }
            }
            if res.subject.repeat_frames.len() > repeat_before {
                res.event_object = nested.event_object;
                for frame in &mut res.subject.repeat_frames[repeat_before..] {
                    frame.tail_from_end += outer_after_len;
                }
            }
            res.awaiting = nested.awaiting;
            res.loot = nested.loot;
            res.coin_stake = nested.coin_stake;
            res.draw_watch = nested.draw_watch;
            let tail = nested.effects.split_off(nested.pc);
            // No public question was emitted, so the outer instruction still
            // advances once before this inserted continuation is resumed.
            let insert = res.pc + 1;
            res.effects.splice(insert..insert, tail);
            None
        }
        Flow::Wait(pending) => {
            if res.subject.target_restore_frames.len() > frames_before {
                res.targets = nested.targets;
                res.target_players = nested.target_players;
                res.chosen_player = nested.chosen_player;
                res.targeted = nested.targeted;
                for frame in &mut res.subject.target_restore_frames[frames_before..] {
                    frame.tail_from_end += outer_after_len;
                }
            }
            for frame in res.subject.capture_frames.iter_mut().skip(capture_before) {
                frame.tail_from_end += outer_after_len;
            }
            if res.subject.acting_frames.len() > acting_before {
                res.controller = nested.controller;
                for frame in &mut res.subject.acting_frames[acting_before..] {
                    frame.tail_from_end += outer_after_len;
                }
            }
            if res.subject.repeat_frames.len() > repeat_before {
                res.event_object = nested.event_object;
                for frame in &mut res.subject.repeat_frames[repeat_before..] {
                    frame.tail_from_end += outer_after_len;
                }
            }
            res.awaiting = nested.awaiting;
            res.loot = nested.loot;
            res.coin_stake = nested.coin_stake;
            res.draw_watch = nested.draw_watch;
            let tail = nested.effects.split_off(nested.pc);
            res.effects.splice(res.pc..=res.pc, tail);
            Some(pending)
        }
    }
}

impl Resolution {
    /// How many instructions follow the current one: its own program's, and
    /// those of the programs it runs inside of as a branch.
    ///
    /// An effect that comes back to itself (a capture, a repetition, a change
    /// of target group) knows its frame by this number. It is the same before
    /// and after a question splices the branch into the program around it, and
    /// no two effects open at once share it.
    fn instructions_left(&self) -> usize {
        self.effects.len().saturating_sub(self.pc + 1) + self.subject.outer_left
    }

    /// Object IDs currently bound to an explicit [`TargetSlot`] (`First`,
    /// `Second`, or `Third`).
    pub(super) fn slot_targets(&self, slot: TargetSlot) -> &[ObjectId] {
        match slot {
            TargetSlot::First => self.subject.first_slot_targets(&self.targets),
            TargetSlot::Second => &self.second_targets,
            TargetSlot::Third => self.subject.third_targets(),
            TargetSlot::This | TargetSlot::Attached | TargetSlot::EventObject => &[],
        }
    }
}

/// Runs a nested static branch inline (see [`run_nested_with`]).
fn run_nested(
    state: &mut GameState,
    res: &mut Resolution,
    branch: &'static [Effect],
) -> Option<Pending> {
    let targets = res.targets.clone();
    let ops = program(state, branch);
    run_nested_with(state, res, ops, targets)
}

/// Runs a dynamically constructed nested instruction sequence inline.
pub(super) fn run_nested_ops(
    state: &mut GameState,
    res: &mut Resolution,
    ops: Vec<Effect>,
) -> Option<Pending> {
    let targets = res.targets.clone();
    run_nested_with(state, res, ops, targets)
}

/// Sacrifices `victims` simultaneously during a resolution (`CR 101.4`,
/// `CR 603.10a`, `CR 701.21a`), capturing every pre-departure LKI snapshot
/// before any permanent leaves the battlefield (`CR 608.2h`). Populates
/// `res.subject.found` with the sacrificed objects' post-move identities,
/// records `res.subject.sacrificed`, and accumulates
/// `res.subject.sacrifice_stats`. Returns the victims actually sacrificed.
pub(crate) fn sacrifice_in_resolution(
    state: &mut GameState,
    res: &mut Resolution,
    victims: &[ObjectId],
    cause_controller: Option<PlayerId>,
) -> Vec<ObjectId> {
    let entries: Vec<_> = victims
        .iter()
        .copied()
        .filter(|&id| state.can_be_sacrificed(id, cause_controller))
        .filter_map(|id| {
            let obj = state
                .object(id)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)?;
            let pre_version = obj.version;
            let lki = crate::object::SacrificedLki::of(obj);
            let colors = obj.characteristics().colors;
            let departure = state.departure_snapshot(id);
            Some((id, pre_version, lki, colors, departure))
        })
        .collect();
    res.subject.found.clear();
    let mut actually_sacrificed = Vec::with_capacity(entries.len());
    for (victim, pre_version, lki, colors, departure) in entries {
        if !state
            .object(victim)
            .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield && o.version == pre_version)
        {
            continue;
        }
        if let Some(obj) = state.object_mut(victim) {
            obj.kind = ObjectKind::Card;
        }
        let ok = state
            .sacrifice_object_with_departure(victim, Cause::Effect, departure)
            .is_ok();
        let moved = state
            .object(victim)
            .is_none_or(|o| o.version != pre_version);
        if ok && moved {
            res.subject.sacrificed = Some(lki);
            res.subject.sacrifice_stats.record(lki, colors);
            if let Some(identity) = state.source_identity(victim) {
                res.subject.found.push(identity);
            }
            actually_sacrificed.push(victim);
        }
    }
    actually_sacrificed
}

/// Sacrifices `victims` as one event: every departure is read before any of
/// them leaves, so a creature and the Aura on it go together and each
/// leave trigger sees the board as it was (Lich's rulings).
#[allow(dead_code)] // kept beside `sacrifice_in_resolution` for any resolution-free caller
pub(super) fn sacrifice_together(
    state: &mut GameState,
    victims: &[ObjectId],
    cause_controller: Option<PlayerId>,
) {
    let victims: Vec<ObjectId> = victims
        .iter()
        .copied()
        .filter(|&id| state.can_be_sacrificed(id, cause_controller))
        .collect();
    let departures: Vec<_> = victims
        .iter()
        .map(|&id| state.departure_snapshot(id))
        .collect();
    for (&victim, departure) in victims.iter().zip(departures) {
        let Some(_owner) = state
            .object(victim)
            .filter(|o| o.zone == crate::zone::Zone::Battlefield)
            .map(|o| o.owner)
        else {
            continue;
        };
        if let Some(obj) = state.object_mut(victim) {
            obj.kind = ObjectKind::Card;
        }
        let _ = state.sacrifice_object_with_departure(victim, Cause::Effect, departure);
    }
}

/// "Sacrifice that many … If you can't, you lose the game": `amount`
/// matching permanents are chosen by their controller and sacrificed
/// together. Holding no more than that, there is nothing to choose, and
/// holding fewer, the player loses as well (CR 104.3e).
fn sacrifice_amount_or_lose(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static baylee_cards_dsl::Filter,
    amount: &Amount,
) -> Option<Pending> {
    let you = res.controller;
    let n = amount2(amount, state, you, res) as usize;
    if n == 0 {
        return None;
    }
    let options = chosen::sacrifice_options(state, you, filter, you, res.source);
    if options.len() > n {
        let n = u8::try_from(n).unwrap_or(u8::MAX);
        res.awaiting = Some(AwaitingOp::SacrificeAllChosen);
        return Some(Pending::ChooseCards {
            player: you,
            options,
            min: n,
            max: n,
            prompt: ChoicePrompt::Generic,
            total: None,
        });
    }
    sacrifice_in_resolution(state, res, &options, Some(you));
    if options.len() < n {
        let _ = sba::lose_by_effect(state, you);
    }
    None
}

/// Untaps one permanent and says so.
///
/// One door for both untap **effects**, and it exists because the two used
/// to disagree with the third. The untap step journals
/// `GameEvent::ObjectUntapped` (CR 502.3); `Effect::UntapTarget` wrote the
/// bit and journalled nothing, so an untap from an effect was invisible to
/// anything reading the game's own record of what happened — a replay, a
/// client's log, and any "becomes untapped" trigger the DSL might learn.
///
/// That was latent rather than broken: `AbilityDef::Trigger` has
/// `BecomesTapped` and no untapped twin, so nothing could have been
/// listening. Latent is the state a rule is in just before somebody adds the
/// trigger and cannot work out why it never fires, so the fix comes with the
/// second effect rather than after it, and
/// `card_tests::lands::deserted_temple_says_so_when_it_untaps_a_land` is
/// what holds it — a test on the *older* variant, because that is the one
/// that was wrong.
///
/// A permanent that is already untapped is left alone and journals nothing:
/// untapping an untapped permanent is not an event, and recording one would
/// put a "became untapped" in the log for a permanent that did not.
fn untap(state: &mut GameState, id: ObjectId) {
    if state.set_tapped(id, false) {
        state.record_tap_event(id, false, Cause::Effect);
    }
}

/// How many cards an instruction takes, also where only the resolution knows
/// the number: the power of what died, the mana value of a target.
// COMPAT(rules_revision 10): below it such a number was 0 for cards exiled to be
// played, for surveil and for a scry of somebody else's library.
fn counted(amount: &Amount, state: &GameState, you: PlayerId, res: &Resolution) -> u32 {
    if state.rules_revision >= 10 {
        amount2(amount, state, you, res)
    } else {
        eval::amount_with_context(amount, state, you, res.rule_context(), res.x)
    }
}

/// Counters on the event's object, of one kind or of every kind, as it last
/// was if it has left.
fn event_counters(
    state: &GameState,
    res: &Resolution,
    kind: Option<baylee_cards_dsl::CounterKind>,
) -> u32 {
    let version = event_object_identity(state, res).map(|(version, _)| version);
    res.event_object
        .and_then(|object| state.damage_source(object, version))
        .filter(|object| object.zone == crate::zone::Zone::Battlefield)
        .or_else(|| counters::event_permanent(state, res))
        .map_or(0, |object| object.counters.count(kind))
}

/// Record only an actual tap, and that it is `player`'s; entering tapped is
/// handled by the entry pipeline.
fn tap(state: &mut GameState, player: PlayerId, id: ObjectId) -> bool {
    if !state.set_tapped(id, true) {
        return false;
    }
    state.record_tap_event(id, true, Cause::Effect);
    let tapped = state.source_identity(id);
    state.note_performed(baylee_cards_dsl::KeywordAction::Tap, player, tapped);
    true
}

/// Each `(object, player)`: the player gains control of the object for as
/// long as it stays where it is, all at once.
///
/// A layer-2 effect (CR 613.1b) and not a new default controller. The
/// difference is the whole of CR 800.4: when a player leaves the game the
/// effects giving them control end and the object goes back to whoever
/// controls it without them (a Gilded Drake'd creature to its owner), while
/// what they control by default is exiled (a creature they reanimated out
/// of someone else's graveyard). `base_controller` is that default, so it
/// is never written here. The effects keep their timestamps, so a later
/// taker wins and an earlier one's control comes back when the later one
/// leaves (CR 613.7).
///
/// Nothing is registered for a player who has left the game (CR 800.4b), or
/// for a player who controls the object by default when no effect gives it
/// to anybody: that effect would change nothing, now or later. One that
/// does change nothing *now* is still registered, because it outlives the
/// shorter effect that hides it: a creature stolen back until end of turn
/// is its thief's again after the cleanup step.
///
/// Summoning sickness restarts where control moved (CR 302.6), as the
/// projection moves it; the journal says who has each object now.
#[doc(hidden)]
pub fn gain_control(state: &mut GameState, changes: &[(ObjectId, PlayerId)]) {
    let timestamp = state.next_timestamp();
    for &(id, player) in changes {
        if state.has_left(player) || !crate::permanent_guards::can_gain_control(state, id, player) {
            continue;
        }
        let Some(obj) = state.object(id) else {
            continue;
        };
        let held = state.effects.iter().any(|fx| {
            fx.modifier == baylee_cards_dsl::Modifier::GainControl
                && crate::effects::applies_to(state, fx, obj)
        });
        if !held && obj.base_controller == player {
            continue;
        }
        // COMPAT(rules_revision 6): below it Brooding Saurian added one more
        // of these for every permanent at every end step.
        if state.rules_revision >= 6 && lane_effects::keeps_control(state, obj, player) {
            continue;
        }
        let filter = crate::effects::EffectFilter::object(state, id);
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: None,
            controller: player,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: baylee_cards_dsl::Layer::Control,
            timestamp,
            duration: baylee_cards_dsl::Duration::Indefinitely,
            filter,
            modifier: baylee_cards_dsl::Modifier::GainControl,
        });
    }
    state.refresh_characteristics();
}
