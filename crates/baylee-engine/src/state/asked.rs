//! What a card asks about the turn so far.
//!
//! Most games ask nothing of the kind, so a record of the turn's spells, moves
//! and attacks is kept, and hashed, only in a game that holds a card which
//! reads it. Setup finds that out once per card. A card it overlooks reads an
//! empty record, or reads one that the game's hash leaves out.
//!
//! COMPAT(rules_revision 6): below it only the walks in [`super::reads`] decide
//! ([`super::setup`]); each of them knows some places of a definition and passes
//! over the others. From it on the whole definition is searched, through
//! [`Parts`]. When older games no longer matter, those walks can go.

use super::per_turn::PerTurn;
use baylee_cards_dsl::parts::{Part, Parts};
use baylee_cards_dsl::{CardDef, ZoneRef};

/// A record that is kept only in a game that reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Record {
    /// [`PerTurn::activated_abilities_this_turn`].
    AbilitiesActivated,
    /// [`PerTurn::attack_powers`].
    AttackPowers,
    /// [`PerTurn::attacked_players`].
    AttackedPlayers,
    /// [`PerTurn::track_base_pt`].
    BaseSizes,
    /// [`PerTurn::track_cast_origin_zone`].
    CastOrigins,
    /// [`PerTurn::combat_phases`].
    CombatPhases,
    /// `PerTurn::counter_placement_facts`.
    CounterPlacements,
    /// [`PerTurn::counter_placers`].
    CounterPlacers,
    /// [`PerTurn::crimes_committed`].
    Crimes,
    /// [`PerTurn::discard_history`].
    DiscardBatches,
    /// [`PerTurn::cards_discarded`].
    Discards,
    /// [`PerTurn::energy_removed`].
    EnergyRemoved,
    /// [`PerTurn::track_exilers`].
    Exilers,
    /// [`PerTurn::mana_expended_on_spells`].
    Expended,
    /// [`PerTurn::extra_draw_occurred`].
    ExtraDraws,
    /// [`PerTurn::cards_foretold`].
    Foretold,
    /// `GameState::graveyard_order`.
    GraveyardOrder,
    /// [`PerTurn::track_helpers`].
    Helpers,
    /// [`PerTurn::track_last_combat_attacked`].
    LastCombat,
    /// `GameState::last_turn_attacked_players`, which is taken from
    /// [`Self::OpponentsAttacked`] as a turn ends.
    LastTurnAttacks,
    /// `PerTurn::life_lost_last_turn`.
    LifeLostLastTurn,
    /// [`PerTurn::track_mana_types_spent`].
    ManaTypes,
    /// [`PerTurn::zone_changes`].
    Moves,
    /// [`PerTurn::opponents_attacked`].
    OpponentsAttacked,
    /// [`PerTurn::sacrificed_permanents`].
    Sacrifices,
    /// [`PerTurn::cast_spells_this_turn`].
    SpellOrder,
    /// [`PerTurn::spells_cast_log`].
    SpellsCast,
    /// [`PerTurn::surveilled_cards`].
    SurveilledCards,
    /// [`PerTurn::surveilled_seats`].
    SurveilledSeats,
    /// [`PerTurn::targeted_this_turn`].
    Targeted,
}

impl Record {
    /// Every record.
    pub const ALL: [Self; 30] = [
        Self::AbilitiesActivated,
        Self::AttackPowers,
        Self::AttackedPlayers,
        Self::BaseSizes,
        Self::CastOrigins,
        Self::CombatPhases,
        Self::CounterPlacements,
        Self::CounterPlacers,
        Self::Crimes,
        Self::DiscardBatches,
        Self::Discards,
        Self::EnergyRemoved,
        Self::Exilers,
        Self::Expended,
        Self::ExtraDraws,
        Self::Foretold,
        Self::GraveyardOrder,
        Self::Helpers,
        Self::LastCombat,
        Self::LastTurnAttacks,
        Self::LifeLostLastTurn,
        Self::ManaTypes,
        Self::Moves,
        Self::OpponentsAttacked,
        Self::Sacrifices,
        Self::SpellOrder,
        Self::SpellsCast,
        Self::SurveilledCards,
        Self::SurveilledSeats,
        Self::Targeted,
    ];
}

/// A set of [`Record`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked(u32);

impl Asked {
    /// Whether `record` is among them.
    #[must_use]
    pub const fn has(self, record: Record) -> bool {
        self.0 & (1 << record as u8) != 0
    }

    /// Everything `card` asks for, wherever in its definition it does.
    #[must_use]
    pub fn by(card: &CardDef) -> Self {
        let mut asked = Self::default();
        card.any_part(&mut |part| {
            if let Some(record) = record_of(part) {
                asked.0 |= 1 << record as u8;
            }
            false
        });
        if asked.has(Record::LastTurnAttacks) {
            asked.0 |= 1 << Record::OpponentsAttacked as u8;
        }
        asked
    }
}

/// The record one part of a definition reads by itself, whatever is in it.
fn record_of(part: Part<'_>) -> Option<Record> {
    match part {
        Part::Ability(ability) => ability_record(ability),
        Part::Amount(amount) => amount_record(amount),
        Part::CastZones(zones) => {
            matches!(zones, baylee_cards_dsl::AltCastZones::ExiledByYou).then_some(Record::Exilers)
        }
        Part::Condition(condition) => condition_record(condition),
        Part::Effect(effect) => effect_record(effect),
        Part::Filter(filter) => filter_record(filter),
        Part::Metric(metric) => metric_record(*metric),
        Part::Modifier(modifier) => modifier_record(modifier),
        Part::Trigger(trigger) => trigger_record(trigger),
    }
}

/// A cast from a hand or a graveyard is told by the spell itself.
fn origin_record(zone: ZoneRef) -> Option<Record> {
    matches!(zone, ZoneRef::Exile | ZoneRef::Library | ZoneRef::Command)
        .then_some(Record::CastOrigins)
}

fn ability_record(ability: &baylee_cards_dsl::AbilityDef) -> Option<Record> {
    use baylee_cards_dsl::{AbilityDef, ReplacementRule};
    matches!(
        ability,
        AbilityDef::Replacement(ReplacementRule::ReplaceDrawWithDrawsThen {
            first_extra_this_turn: true,
            ..
        })
    )
    .then_some(Record::ExtraDraws)
}

fn amount_record(amount: &baylee_cards_dsl::Amount) -> Option<Record> {
    use baylee_cards_dsl::Amount;
    Some(match amount {
        Amount::CardsDiscardedThisTurn(_) => Record::Discards,
        Amount::EnergyRemovedThisTurn(_) => Record::EnergyRemoved,
        Amount::ManaExpendedOnSpellsThisTurn(_) => Record::Expended,
        Amount::ManaColorSpentToCast(_)
        | Amount::ColorsOfManaSpentToCast
        | Amount::EventManaSpentToCast => Record::ManaTypes,
        Amount::EnteredThisTurn { .. }
        | Amount::TokensCreatedThisTurn { .. }
        | Amount::LeftZoneThisTurn { .. } => Record::Moves,
        Amount::OpponentsAttackedThisTurn => Record::OpponentsAttacked,
        Amount::PermanentsSacrificedThisTurn { .. }
        | Amount::DistinctSacrificedCardTypesThisTurn(_) => Record::Sacrifices,
        Amount::SpellsCastMatchingThisTurn { .. } | Amount::DistinctCardTypesCastThisTurn(_) => {
            Record::SpellsCast
        }
        _ => return None,
    })
}

fn condition_record(condition: &baylee_cards_dsl::Condition) -> Option<Record> {
    use baylee_cards_dsl::Condition;
    Some(match condition {
        Condition::PlayerAttackedYouThisTurn(_) => Record::AttackedPlayers,
        Condition::SourceCastFromZone(zone) => return origin_record(*zone),
        Condition::FirstCombatPhaseOfTurn => Record::CombatPhases,
        Condition::CountersPlacedThisTurn { .. } => Record::CounterPlacements,
        Condition::CountersPlacedOnSourceThisTurn { by_you: true, .. } => Record::CounterPlacers,
        Condition::CommittedCrimeThisTurn(_) => Record::Crimes,
        Condition::ExpendedThisTurn(_) => Record::Expended,
        Condition::GraveyardCardsAbove(..) => Record::GraveyardOrder,
        Condition::PlayerAttackedYouLastTurn => Record::LastTurnAttacks,
        Condition::LifeLostLastTurn { .. } => Record::LifeLostLastTurn,
        Condition::FirstMatchingSpellThisTurn(_) => Record::SpellOrder,
        _ => return None,
    })
}

fn effect_record(effect: &baylee_cards_dsl::Effect) -> Option<Record> {
    use baylee_cards_dsl::{Effect, PlayerFilter};
    Some(match effect {
        Effect::TopOfYourGraveyard { .. } => Record::GraveyardOrder,
        Effect::ChoosePlayerEx {
            filter: PlayerFilter::OpponentNotAttackedBySourceLastCombat,
            ..
        } => Record::LastCombat,
        _ => return None,
    })
}

fn filter_record(filter: &baylee_cards_dsl::Filter) -> Option<Record> {
    use baylee_cards_dsl::Filter;
    Some(match filter {
        Filter::BasePower(..) | Filter::BaseToughness(..) | Filter::PowerAgainstBase(_) => {
            Record::BaseSizes
        }
        Filter::CastFromZone(zone) => return origin_record(*zone),
        Filter::YouPutCounterOnThisTurn(_) => Record::CounterPlacers,
        Filter::ExiledByYou => Record::Exilers,
        Filter::EnteredCurrentZoneThisTurn(_) => Record::Moves,
        Filter::FirstMatchingSpellThisTurn(_) => Record::SpellOrder,
        Filter::SurveilledByYouThisTurn => Record::SurveilledCards,
        _ => return None,
    })
}

const fn metric_record(metric: baylee_cards_dsl::SpellCastMetric) -> Option<Record> {
    use baylee_cards_dsl::SpellCastMetric;
    match metric {
        SpellCastMetric::CardsDiscardedThisTurn => Some(Record::Discards),
        SpellCastMetric::PermanentsSacrificedThisTurn(_) => Some(Record::Sacrifices),
        _ => None,
    }
}

const fn modifier_record(modifier: &baylee_cards_dsl::Modifier) -> Option<Record> {
    use baylee_cards_dsl::Modifier;
    Some(match modifier {
        Modifier::FirstActivatedAbilityEachTurnCostLess { .. } => Record::AbilitiesActivated,
        Modifier::ForetellActionCostsLess {
            first_each_turn_only: true,
            ..
        } => Record::Foretold,
        Modifier::FirstSpellEachTurnCostAdjust { .. }
        | Modifier::FirstSpellEachTurnCostAdjustByAmount { .. } => Record::SpellOrder,
        _ => return None,
    })
}

const fn trigger_record(trigger: &baylee_cards_dsl::Trigger) -> Option<Record> {
    use baylee_cards_dsl::Trigger;
    Some(match trigger {
        Trigger::FirstAttackWithTotalPower(_) => Record::AttackPowers,
        Trigger::CommittedCrime { .. } => Record::Crimes,
        Trigger::OneOrMoreCardsDiscarded {
            first_this_turn: true,
            ..
        } => Record::DiscardBatches,
        Trigger::Expended { .. } => Record::Expended,
        Trigger::SpellCastWithHelp(_) => Record::Helpers,
        Trigger::Surveilled {
            first_this_turn: true,
            ..
        } => Record::SurveilledSeats,
        Trigger::BecomesTargetEx {
            first_time_each_turn: true,
            ..
        } => Record::Targeted,
        _ => return None,
    })
}

impl super::GameState {
    /// Keeps, from now on, every record `card` reads. Below rules revision 6
    /// only what the older walks have found is kept.
    pub(super) fn keep_what_is_asked(&mut self, card: &CardDef) {
        if self.rules_revision < 6 {
            return;
        }
        let asked = Asked::by(card);
        self.per_turn.keep(asked);
        self.graveyard_order.enabled |= asked.has(Record::GraveyardOrder);
        self.last_turn_attacked_players.tracked |= asked.has(Record::LastTurnAttacks);
    }

    /// Whether `card` asks how a graveyard is ordered (CR 404.3), for a game
    /// that is searched ahead and learns of a card on the way.
    #[cfg(any(test, feature = "fork"))]
    pub(super) fn card_reads_graveyard_order(&self, card: &CardDef) -> bool {
        crate::graveyard_order::card_reads_order(card)
            || (self.rules_revision >= 6 && Asked::by(card).has(Record::GraveyardOrder))
    }

    /// Whether this game keeps, and hashes, `record`.
    #[must_use]
    pub fn keeps(&self, record: Record) -> bool {
        match record {
            Record::GraveyardOrder => self.graveyard_order.enabled,
            Record::LastTurnAttacks => self.last_turn_attacked_players.tracked,
            of_this_turn => self
                .per_turn
                .clone()
                .kept(of_this_turn)
                .is_some_and(|kept| *kept),
        }
    }
}

impl PerTurn {
    fn keep(&mut self, asked: Asked) {
        for record in Record::ALL {
            if asked.has(record)
                && let Some(kept) = self.kept(record)
            {
                *kept = true;
            }
        }
    }

    /// The switch of `record`; `None` for one that outlives the turn.
    const fn kept(&mut self, record: Record) -> Option<&mut bool> {
        Some(match record {
            Record::GraveyardOrder | Record::LastTurnAttacks => return None,
            Record::AbilitiesActivated => &mut self.activated_abilities_this_turn.tracked,
            Record::AttackPowers => &mut self.attack_powers.tracked,
            Record::AttackedPlayers => &mut self.attacked_players.tracked,
            Record::BaseSizes => &mut self.track_base_pt.0,
            Record::CastOrigins => &mut self.track_cast_origin_zone.0,
            Record::CombatPhases => &mut self.combat_phases.tracked,
            Record::CounterPlacements => &mut self.counter_placement_facts.tracked,
            Record::CounterPlacers => &mut self.counter_placers.tracked,
            Record::Crimes => &mut self.crimes_committed.tracked,
            Record::DiscardBatches => &mut self.discard_history.tracked,
            Record::Discards => &mut self.cards_discarded.tracked,
            Record::EnergyRemoved => &mut self.energy_removed.tracked,
            Record::Exilers => &mut self.track_exilers.0,
            Record::Expended => &mut self.mana_expended_on_spells.tracked,
            Record::ExtraDraws => &mut self.extra_draw_occurred.tracked,
            Record::Foretold => &mut self.cards_foretold.tracked,
            Record::Helpers => &mut self.track_helpers.0,
            Record::LastCombat => &mut self.track_last_combat_attacked.0,
            Record::LifeLostLastTurn => &mut self.life_lost_last_turn.tracked,
            Record::ManaTypes => &mut self.track_mana_types_spent.0,
            Record::Moves => &mut self.zone_changes.tracked,
            Record::OpponentsAttacked => &mut self.opponents_attacked.tracked,
            Record::Sacrifices => &mut self.sacrificed_permanents.tracked,
            Record::SpellOrder => &mut self.cast_spells_this_turn.tracked,
            Record::SpellsCast => &mut self.spells_cast_log.tracked,
            Record::SurveilledCards => &mut self.surveilled_cards.tracked,
            Record::SurveilledSeats => &mut self.surveilled_seats.tracked,
            Record::Targeted => &mut self.targeted_this_turn.tracked,
        })
    }
}
