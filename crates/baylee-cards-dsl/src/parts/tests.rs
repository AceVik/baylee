//! Every place a filter can stand in, one value for each.

use super::{Part, Parts};
use crate::effect::*;
use crate::static_ability::*;
use crate::{
    AbilityDef, AmountCmp, AttackedTargetKind, Condition, CostPart, CounterKind, EnterModifier,
    FaceDef, FaceRare, Filter, PlayerRel, StaticRule, TargetSourceKind, Trigger, TriggerEventKind,
    ZoneRef, activated, cost, spell, triggered,
};
use baylee_core::color::Color;
use baylee_core::ids::{PlayerId, SubtypeId};
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use core::num::NonZeroU32;

/// The filter that is looked for. It stands once in every value below, itself
/// or in the amount, the condition, the target or the count that is there.
static SEEN: Filter = Filter::PowerAgainstBase(AmountCmp::GreaterThan);
static AMOUNT: Amount = Amount::GreatestPowerAmong(&SEEN);
static CONDITION: Condition = Condition::SourceMatches(&SEEN);
static COUNT: PtCount = PtCount::YouControl(&SEEN);
static TARGET: TargetSpec = TargetSpec::Object(&SEEN);
const ABILITY: AbilityDef = triggered!(Trigger::Dies(&SEEN), &[Effect::draw(1)]);
static MODIFIER: Modifier = Modifier::CantBlock(&SEEN);
static EFFECTS: &[Effect] = &[Effect::MayDo {
    effects: &[Effect::Mill {
        target: PlayerRel::You,
        amount: AMOUNT,
    }],
}];

fn seen(value: &(impl Parts + ?Sized)) -> bool {
    value.any_part(&mut |part| matches!(part, Part::Filter(Filter::PowerAgainstBase(_))))
}

#[track_caller]
fn all_seen<T: Parts + core::fmt::Debug>(values: &[T]) {
    for value in values {
        assert!(seen(value), "not seen in {value:?}");
    }
}

#[test]
#[rustfmt::skip]
fn in_every_trigger() {
    static PLACES: &[Trigger] = &[
        Trigger::EntersBattlefield(&SEEN),
        Trigger::LeavesBattlefield(&SEEN),
        Trigger::Dies(&SEEN),
        Trigger::DiesNotSacrificed(&SEEN),
        Trigger::DiesAfterDamageByThis(&SEEN),
        Trigger::SpellCast(&SEEN),
        Trigger::SpellCastUsingSourceMana(&SEEN),
        Trigger::SpellCastOrCopied(&SEEN),
        Trigger::ExiledFromBattlefield(&SEEN),
        Trigger::DealsCombatDamageToPlayer(&SEEN),
        Trigger::DealsCombatDamageToYou(&SEEN),
        Trigger::OneOrMoreDealCombatDamageToPlayer(&SEEN),
        Trigger::DealsCombatDamageToOpponent(&SEEN),
        Trigger::DealsDamageToOpponent(&SEEN),
        Trigger::DealsDamage(&SEEN),
        Trigger::DealtDamage(&SEEN),
        Trigger::DealtCombatDamage(&SEEN),
        Trigger::BecomesTapped(&SEEN),
        Trigger::BecomesUntapped(&SEEN),
        Trigger::DealsCombatDamageToCreature(&SEEN),
        Trigger::Attacks(&SEEN),
        Trigger::OneOrMoreAttack(&SEEN),
        Trigger::BlocksOrBecomesBlockedBy(&SEEN),
        Trigger::BlocksOrBecomesBlockedByOneOrMore(&SEEN),
        Trigger::AttachedBlocksOrBecomesBlockedBy(&SEEN),
        Trigger::BecomesBlockedBy(&SEEN),
        Trigger::ControlledBecomesBlocked(&SEEN),
        Trigger::Blocks(&SEEN),
        Trigger::BlocksCreature(&SEEN),
        Trigger::AttacksAndIsntBlocked(&SEEN),
        Trigger::AttacksAlone(&SEEN),
        Trigger::DealsCombatDamageToPlayerOrPlaneswalker(&SEEN),
        Trigger::DealsCombatDamage(&SEEN),
        Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(&SEEN),
        Trigger::EntersBattlefieldFromGraveyardOrCast(&SEEN),
        Trigger::PhasesIn(&SEEN),
        Trigger::PhasesOut(&SEEN),
        Trigger::PhasesOutOrLeavesBattlefield(&SEEN),
        Trigger::Exerted(&SEEN),
        Trigger::Enlisted(&SEEN),
        Trigger::TurnedFaceUpMatching(&SEEN),
        Trigger::LeavesGraveyard(&SEEN),
        Trigger::DiesOrExiled(&SEEN),
        Trigger::DrawRevealed(&SEEN),
        Trigger::DealsCombatDamageToPlayerOrBattle(&SEEN),
        Trigger::SpellCastWithHelp(&SEEN),
        Trigger::TappedForTeamwork(&SEEN),
        Trigger::Discarded { who: PlayerRel::You, filter: &SEEN },
        Trigger::TargetedByOpponent { filter: &SEEN, you: false },
        Trigger::DealsDamageToPlayer { source: &SEEN, player: PlayerRel::You },
        Trigger::AbilityActivated { filter: &SEEN, who: PlayerRel::You, tap_cost: None, mana_ability: None },
        Trigger::CountersPlaced { filter: &SEEN, kind: CounterKind::P1P1, by: PlayerRel::You, first_this_turn: false },
        Trigger::NthSpellCast { n: 1, filter: &SEEN },
        Trigger::TappedForMana { by: PlayerRel::You, filter: &SEEN },
        Trigger::AttackWithAtLeastMatching { n: 1, filter: &SEEN },
        Trigger::State(&CONDITION),
        Trigger::DealsDamageToObject { source: &SEEN, recipient: &Filter::Any },
        Trigger::DealsDamageToObject { source: &Filter::Any, recipient: &SEEN },
        Trigger::Cycled { by: PlayerRel::You, filter: &SEEN },
        Trigger::ChangesZoneAll { origin: None, destination: None, filter: &SEEN, exclude_self: false },
        Trigger::Sacrificed { who: PlayerRel::You, filter: &SEEN },
        Trigger::SpellCastTargeting { who: PlayerRel::You, spell: &SEEN, target: None, targets_you: false, only: false },
        Trigger::SpellCastTargeting { who: PlayerRel::You, spell: &Filter::Any, target: Some(&SEEN), targets_you: false, only: false },
        Trigger::Plotted { who: PlayerRel::You, filter: &SEEN },
        Trigger::Exploited { exploiter: &SEEN, exploited: &Filter::Any },
        Trigger::Exploited { exploiter: &Filter::Any, exploited: &SEEN },
        Trigger::SpellWarped { who: PlayerRel::You, filter: &SEEN },
        Trigger::AttackersDeclaredAtTarget { attackers: &SEEN, attacked: AttackedTargetKind::Any, exact_count: None },
        Trigger::OneOrMoreCardsDiscarded { who: PlayerRel::You, filter: &SEEN, first_this_turn: false, per_player: false },
        Trigger::LoyaltyAbilityActivated { filter: &SEEN, who: PlayerRel::You },
        Trigger::BecomesTargetEx { target: Some(&SEEN), you: false, any_player: false, source: TargetSourceKind::Spell, source_controller: None, first_time_each_turn: false },
        Trigger::BecomesTargetEx { target: None, you: false, any_player: false, source: TargetSourceKind::SpellMatching(&SEEN), source_controller: None, first_time_each_turn: false },
        Trigger::DealsNoncombatDamageToPlayer { source: &SEEN, player: PlayerRel::You },
        Trigger::PutIntoGraveyard { origin: None, filter: &SEEN },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
#[allow(clippy::too_many_lines)] // One line per variant.
fn in_every_modifier() {
    static PLACES: &[Modifier] = &[
        Modifier::SpellsCostMorePerControlled(&SEEN),
        Modifier::BandsWithOther(&SEEN),
        Modifier::OpponentsCantCast(&SEEN),
        Modifier::PlayersCantPlay(&SEEN),
        Modifier::PreventDamageFrom(&SEEN),
        Modifier::PreventCombatDamageFrom(&SEEN),
        Modifier::CantBeBlockedBy(&SEEN),
        Modifier::CantBlock(&SEEN),
        Modifier::CantAttackUnlessDefenderControls(&SEEN),
        Modifier::LandwalkMatching(&SEEN),
        Modifier::MustBeBlockedByAllAbleMatching(&SEEN),
        Modifier::RedirectDamageToYou(&SEEN),
        Modifier::ProtectionFrom(&SEEN),
        Modifier::CantBeTargetedBy(&SEEN),
        Modifier::CantBeTargetedByAbilitiesFrom(&SEEN),
        Modifier::GrantActivatedFromLinkedExile(&SEEN),
        Modifier::PreventDamageToYouFrom(&SEEN),
        Modifier::CantEnterBattlefield(&SEEN),
        Modifier::CantAttackIfDefenderControls(&SEEN),
        Modifier::PreventNoncombatDamageFrom(&SEEN),
        Modifier::GrantAffinity(&SEEN),
        Modifier::CantBeAttackedBy(&SEEN),
        Modifier::EnterUnderYourControl(&SEEN),
        Modifier::PermanentsEnterTapped(&SEEN),
        Modifier::HexproofFrom(&SEEN),
        Modifier::ReplacePlayerDamage { sources: &SEEN, recipients: PlayerRel::You, combat: None, replacement: DamageAmountReplacement::HalfDown },
        Modifier::AdditionalCounterOnEntryByCount { kind: CounterKind::P1P1, count: COUNT },
        Modifier::PlayersCantCast { who: PlayerRel::You, filter: &SEEN },
        Modifier::PlayerProtectionFrom { who: PlayerRel::You, from: &SEEN },
        Modifier::CantBeAttackedExceptBy { who: PlayerRel::You, by: &SEEN },
        Modifier::LandwalkOfSubtype { subtype: SubtypeId(0), lands: &SEEN },
        Modifier::UntapAtMost { who: PlayerRel::You, of: &SEEN, count: 1 },
        Modifier::GrantActivated { cost: crate::cost!("{1}"), effects: EFFECTS, mana_ability: false },
        Modifier::GrantStatic { filter: &SEEN, modifier: &Modifier::ModifyPT(1, 1) },
        Modifier::GrantStatic { filter: &Filter::Any, modifier: &MODIFIER },
        Modifier::GrantTriggered { trigger: Trigger::Dies(&SEEN), effects: &[], target: None },
        Modifier::GrantTriggered { trigger: Trigger::ETB, effects: EFFECTS, target: None },
        Modifier::GrantTriggered { trigger: Trigger::ETB, effects: &[], target: Some(TARGET) },
        Modifier::CharacteristicPT { count: COUNT, toughness_plus: 1 },
        Modifier::CharacteristicPTSeparate { power: COUNT, toughness: PtCount::Fixed(1) },
        Modifier::CharacteristicPTSeparate { power: PtCount::Fixed(1), toughness: COUNT },
        Modifier::ModifyPTPerCount { filter: &SEEN, p: 1, t: 1 },
        Modifier::ModifyPTPerGraveyardCard { filter: &SEEN, p: 1, t: 1 },
        Modifier::ModifyPTHalfCount(COUNT),
        Modifier::ReducePTByCount { count: COUNT, minimum_toughness: None },
        Modifier::ModifyPTByCount(COUNT),
        Modifier::ModifyPTByAmount { power: AMOUNT, toughness: Amount::X },
        Modifier::ModifyPTByAmount { power: Amount::X, toughness: AMOUNT },
        Modifier::SetPTToCount(COUNT),
        Modifier::GrantTriggeredUpToOne { trigger: Trigger::Dies(&SEEN), effects: &[], target: TargetSpec::AnyPlayer },
        Modifier::GrantTriggeredUpToOne { trigger: Trigger::ETB, effects: EFFECTS, target: TargetSpec::AnyPlayer },
        Modifier::GrantTriggeredUpToOne { trigger: Trigger::ETB, effects: &[], target: TARGET },
        Modifier::CantAttackUnlessYouSacrifice { count: 1, filter: &SEEN },
        Modifier::SpellsCostSacrificePerManaSymbol { color: Color::White, sacrifice: &SEEN },
        Modifier::AbilitiesCostSacrificePerManaSymbol { color: Color::White, sacrifice: &SEEN },
        Modifier::CantBlockMatchingUnlessPayMana { attacker: &SEEN, mana: 1 },
        Modifier::SpellsCostLessByAmount(AMOUNT),
        Modifier::PreventDamagePerSource { sources: &SEEN, include_you: false, combat_only: false, amount: Amount::X },
        Modifier::PreventDamagePerSource { sources: &Filter::Any, include_you: false, combat_only: false, amount: AMOUNT },
        Modifier::PreventDamageToAffectedPerSource { sources: &SEEN, combat_only: false, amount: Amount::X },
        Modifier::PreventDamageToAffectedPerSource { sources: &Filter::Any, combat_only: false, amount: AMOUNT },
        Modifier::MatchingSpellCastLimitPerTurn { who: PlayerRel::You, filter: &SEEN, limit: 1 },
        Modifier::PreventNoncombatDamageToPlayers { who: PlayerRel::You, from: &SEEN },
        Modifier::MultiplyDamageFrom { sources: &SEEN, factor: 1, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Any },
        Modifier::MultiplyDamageFrom { sources: &Filter::Any, factor: 1, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Permanents(&SEEN) },
        Modifier::AddDamageFrom { sources: &SEEN, extra: 1, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Any },
        Modifier::AddDamageFrom { sources: &Filter::Any, extra: 1, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Permanents(&SEEN) },
        Modifier::SetPTSeparateToCount { power: COUNT, toughness: PtCount::Fixed(1) },
        Modifier::SetPTSeparateToCount { power: PtCount::Fixed(1), toughness: COUNT },
        Modifier::SetPowerToCount(COUNT),
        Modifier::SetToughnessToCount(COUNT),
        Modifier::GainActivatedAbilitiesOf { filter: &SEEN, zone: AbilityDonorZone::Battlefield },
        Modifier::MayCastWithAltCost { who: PlayerRel::You, zones: AltCastZones::AnyPermitted, grant_zone_permission: false, allow_lands: false, with_flash: false, max_mana_value: Some(AMOUNT), once_per_turn: false, price: AltCastPrice::Normal },
        Modifier::AdjustSpellCostByCast { who: PlayerRel::You, filter: &SEEN, delta_per_unit: 1, metric: SpellCastMetric::XPaid },
        Modifier::AdjustSpellCostByCast { who: PlayerRel::You, filter: &Filter::Any, delta_per_unit: 1, metric: SpellCastMetric::DistinctTargetsMatching(&SEEN) },
        Modifier::GrantFlash { who: PlayerRel::You, filter: &SEEN },
        Modifier::ReduceCostIfTargets { who: PlayerRel::You, spell_filter: &SEEN, target_filter: &Filter::Any, reduction: ManaCost::ZERO, abilities: false },
        Modifier::ReduceCostIfTargets { who: PlayerRel::You, spell_filter: &Filter::Any, target_filter: &SEEN, reduction: ManaCost::ZERO, abilities: false },
        Modifier::AdjustSpellCostByAmount { who: PlayerRel::You, filter: &SEEN, increase: false, amount: &Amount::X },
        Modifier::AdjustSpellCostByAmount { who: PlayerRel::You, filter: &Filter::Any, increase: false, amount: &AMOUNT },
        Modifier::PlayerCantCast { who: PlayerRel::You, filter: &SEEN },
        Modifier::SpellsCantBeCountered { who: PlayerRel::You, filter: &SEEN },
        Modifier::ReplaceDamage { sources: &SEEN, recipients: DamageRecipients::Any, combat: None, replacement: DamageAmountReplacement::HalfDown },
        Modifier::ReplaceDamage { sources: &Filter::Any, recipients: DamageRecipients::Permanents(&SEEN), combat: None, replacement: DamageAmountReplacement::HalfDown },
        Modifier::ReplaceOrPreventDamageWithThen { sources: &SEEN, recipients: DamageRecipients::Any, combat: None, is_replacement: false, then: DamageRider::new(&[Effect::GainLife { amount: Amount::Fixed(1) }]) },
        Modifier::ReplaceOrPreventDamageWithThen { sources: &Filter::Any, recipients: DamageRecipients::Any, combat: None, is_replacement: false, then: DamageRider::new(&[Effect::GainLife { amount: AMOUNT }]) },
        Modifier::ReplaceOrPreventDamageWithThen { sources: &Filter::Any, recipients: DamageRecipients::Permanents(&SEEN), combat: None, is_replacement: false, then: DamageRider::new(&[Effect::GainLife { amount: Amount::Fixed(1) }]) },
        Modifier::ActivatedAbilitiesCostLess { filter: &SEEN, amount: Amount::X, min_mana: 1, exhaust_only: false },
        Modifier::ActivatedAbilitiesCostLess { filter: &Filter::Any, amount: AMOUNT, min_mana: 1, exhaust_only: false },
        Modifier::FirstSpellEachTurnCostAdjust { who: PlayerRel::You, filter: &SEEN, cost: ManaCost::ZERO, increase: false, colored_only: false },
        Modifier::SpellsCostLessManaByAmount { who: PlayerRel::You, filter: &SEEN, unit: ManaCost::ZERO, colored_only: false, amount: &Amount::X },
        Modifier::SpellsCostLessManaByAmount { who: PlayerRel::You, filter: &Filter::Any, unit: ManaCost::ZERO, colored_only: false, amount: &AMOUNT },
        Modifier::RaiseCostIfTargets { who: PlayerRel::You, spell_filter: &SEEN, target_filter: &Filter::Any, extra_mana: ManaCost::ZERO, extra_life: 1, abilities: false },
        Modifier::RaiseCostIfTargets { who: PlayerRel::You, spell_filter: &Filter::Any, target_filter: &SEEN, extra_mana: ManaCost::ZERO, extra_life: 1, abilities: false },
        Modifier::NonManaAbilitiesCostMore { who: PlayerRel::You, filter: &SEEN, amount: 1 },
        Modifier::LoyaltyAbilitiesCostMore { who: PlayerRel::You, filter: &SEEN, amount: 1 },
        Modifier::AdjustLoyaltyCost { who: PlayerRel::You, filter: &SEEN, delta: 1 },
        Modifier::EquipCostsLessIfTargets { who: PlayerRel::You, target_filter: &SEEN, amount: 1 },
        Modifier::CastCostIncreaseUnlessTargets { filter: &SEEN, generic: 1 },
        Modifier::ReplaceBattlefieldEntry { filter: &SEEN, predicate: EntryPredicate::NotCast, destination: EntryInsteadZone::Exile },
        Modifier::ExileMatchingInsteadOfGraveyard { filter: &SEEN, origin: None, controller_lki: None, rider: None },
        Modifier::AddDamageDynamic { sources: &SEEN, extra: Amount::X, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Any },
        Modifier::AddDamageDynamic { sources: &Filter::Any, extra: AMOUNT, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Any },
        Modifier::AddDamageDynamic { sources: &Filter::Any, extra: Amount::X, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Permanents(&SEEN) },
        Modifier::RedirectDamageToAffected { sources: &SEEN, recipients: DamageRecipients::Any, combat: None },
        Modifier::RedirectDamageToAffected { sources: &Filter::Any, recipients: DamageRecipients::Permanents(&SEEN), combat: None },
        Modifier::PreventAllButOneDamage { sources: &SEEN, recipients: DamageRecipients::Any, combat: None },
        Modifier::PreventAllButOneDamage { sources: &Filter::Any, recipients: DamageRecipients::Permanents(&SEEN), combat: None },
        Modifier::ReplaceOrPreventDamageScopedWithThen { sources: &SEEN, recipients: DamageRecipients::Any, combat: None, is_replacement: false, only_if_prevented: false, scope: DamageRiderScope::PerBatch, then: DamageRider::new(&[Effect::GainLife { amount: Amount::Fixed(1) }]) },
        Modifier::ReplaceOrPreventDamageScopedWithThen { sources: &Filter::Any, recipients: DamageRecipients::Permanents(&SEEN), combat: None, is_replacement: false, only_if_prevented: false, scope: DamageRiderScope::PerBatch, then: DamageRider::new(&[Effect::GainLife { amount: Amount::Fixed(1) }]) },
        Modifier::GrantEnchant(TARGET),
        Modifier::AttackManaTax { target: AttackTaxTarget::You, amount: AMOUNT },
        Modifier::CantAttackUnlessYouReturn { count: 1, filter: &SEEN },
        Modifier::CantAttackUnlessYouTap { count: 1, filter: &SEEN },
        Modifier::BlockManaTax { amount: AMOUNT },
        Modifier::CantBlockUnlessYouTap { count: 1, filter: &SEEN },
        Modifier::PlayerHexproofFrom { who: PlayerRel::You, from: &SEEN },
        Modifier::IgnoreOpponentsHexproofMatching { permanent_filter: &SEEN, players: false },
        Modifier::ActivatedAbilitiesCostAdditional { who: PlayerRel::You, filter: &SEEN, cost: CostPart::SacrificeSelf },
        Modifier::ActivatedAbilitiesCostAdditional { who: PlayerRel::You, filter: &Filter::Any, cost: CostPart::Sacrifice(&SEEN) },
        Modifier::FirstSpellEachTurnCostAdjustByAmount { who: PlayerRel::You, filter: &SEEN, amount: Amount::X, increase: false },
        Modifier::FirstSpellEachTurnCostAdjustByAmount { who: PlayerRel::You, filter: &Filter::Any, amount: AMOUNT, increase: false },
        Modifier::FirstActivatedAbilityEachTurnCostLess { who: PlayerRel::You, source_filter: &SEEN, target_filter: &Filter::Any, amount: 1, your_turn_only: false },
        Modifier::FirstActivatedAbilityEachTurnCostLess { who: PlayerRel::You, source_filter: &Filter::Any, target_filter: &SEEN, amount: 1, your_turn_only: false },
        Modifier::ActivatedAbilitiesWithKeywordCostLess { who: PlayerRel::You, keyword: ActivatedAbilityKind::Boast, amount: AMOUNT },
        Modifier::RaiseCostIfTargetsYouOrPermanent { who: PlayerRel::You, spell_filter: &SEEN, permanent_filter: &Filter::Any, extra_mana: ManaCost::ZERO, extra_life: 1 },
        Modifier::RaiseCostIfTargetsYouOrPermanent { who: PlayerRel::You, spell_filter: &Filter::Any, permanent_filter: &SEEN, extra_mana: ManaCost::ZERO, extra_life: 1 },
        Modifier::AdjustSpellCostBeyondFirstTarget { who: PlayerRel::You, spell_filter: &SEEN, mana_per_extra_target: ManaCost::ZERO },
        Modifier::ReduceCostIfTargetsCheck { who: PlayerRel::You, spell_filter: &SEEN, reduction: ManaCost::ZERO, check: TargetCostCheck::TargetControllerGraveyardAtLeast(1) },
        Modifier::ReduceCostIfTargetsCheck { who: PlayerRel::You, spell_filter: &Filter::Any, reduction: ManaCost::ZERO, check: TargetCostCheck::TargetedStackTargetsYouControl(&SEEN) },
        Modifier::CantAttackUnlessCoAttackers { min_others: 1, filter: &SEEN },
        Modifier::CantBlockUnlessCoBlockers { min_others: 1, filter: &SEEN },
        Modifier::Rule(StaticRule::CantBeAttachedTo(&SEEN)),
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_condition() {
    static PLACES: &[Condition] = &[
        Condition::DiscardedForCost(&SEEN),
        Condition::SomeDefendingPlayerControlsNone(&SEEN),
        Condition::OpponentControlsMore(&SEEN),
        Condition::ChosenOpponentControls(&SEEN),
        Condition::ChosenColorIsUniqueMostCommon(&SEEN),
        Condition::TargetSpellWouldDestroy(&SEEN),
        Condition::SourceMatches(&SEEN),
        Condition::AttachedMatches(&SEEN),
        Condition::CanSacrifice(&SEEN),
        Condition::SacrificedForCost(&SEEN),
        Condition::ControlMoreThanEachOtherPlayer(&SEEN),
        Condition::FirstMatchingSpellThisTurn(&SEEN),
        Condition::CapturedMatches(&SEEN),
        Condition::RememberedMatches(&SEEN),
        Condition::AllMatchShareColor(&SEEN),
        Condition::AmountAtLeast(AMOUNT, 1),
        Condition::AmountIsEven(AMOUNT),
        Condition::OpponentControlCountAtMost(&SEEN, 1),
        Condition::OpponentControlsMoreBy(&SEEN, 1),
        Condition::ControlCount(&SEEN, 1),
        Condition::ControlCountExceptEvent(&SEEN, 1),
        Condition::EventBlockedByOthers { some: &SEEN, none: &Filter::Any },
        Condition::EventBlockedByOthers { some: &Filter::Any, none: &SEEN },
        Condition::ControlCountAtMost(&SEEN, 1),
        Condition::BattlefieldCount(&SEEN, 1),
        Condition::BattlefieldCountAtMost(&SEEN, 1),
        Condition::ControlDistinctNames(&SEEN, 1),
        Condition::OpponentControlCount(&SEEN, 1),
        Condition::GraveyardCardsAbove(&SEEN, 1),
        Condition::Any(&[CONDITION]),
        Condition::All(&[CONDITION]),
        Condition::Not(&CONDITION),
        Condition::ObjectMatches { what: &TARGET, filter: &Filter::Any },
        Condition::ObjectMatches { what: &TargetSpec::AnyPlayer, filter: &SEEN },
        Condition::AmountCompare { left: &AMOUNT, op: AmountCmp::Equal, right: &Amount::X },
        Condition::AmountCompare { left: &Amount::X, op: AmountCmp::Equal, right: &AMOUNT },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_amount() {
    static PLACES: &[Amount] = &[
        Amount::DistinctColorsAmong(&SEEN),
        Amount::BasicLandTypesAmong(&SEEN),
        Amount::GreatestPowerAmong(&SEEN),
        Amount::GreatestManaValueAmong(&SEEN),
        Amount::TotalPowerAmong(&SEEN),
        Amount::TotalToughnessAmong(&SEEN),
        Amount::DistinctPowersAmong(&SEEN),
        Amount::GreatestToughnessAmong(&SEEN),
        Amount::CountOf { filter: &SEEN, zone: ZoneSel::Battlefield },
        Amount::ControlledCount { who: PlayerRel::You, filter: &SEEN },
        Amount::Half { base: &AMOUNT, round_up: false },
        Amount::Divided { base: &AMOUNT, divisor: NonZeroU32::MIN, round_up: false },
        Amount::Times { base: &AMOUNT, factor: 1 },
        Amount::Sum { left: &AMOUNT, right: &Amount::X },
        Amount::Sum { left: &Amount::X, right: &AMOUNT },
        Amount::Difference { left: &AMOUNT, right: &Amount::X },
        Amount::Difference { left: &Amount::X, right: &AMOUNT },
        Amount::Plus { base: &AMOUNT, offset: 1 },
        Amount::Negated(&AMOUNT),
        Amount::SaturatingSub { base: &AMOUNT, subtract: 1 },
        Amount::ConstantMinus { constant: 1, subtract: &AMOUNT },
        Amount::DamageThisTurn { to: DamageTo::You, by: &SEEN, combat: None },
        Amount::IfCondition { condition: &CONDITION, then: &Amount::X, otherwise: &Amount::X },
        Amount::IfCondition { condition: &Condition::YourTurn, then: &AMOUNT, otherwise: &Amount::X },
        Amount::IfCondition { condition: &Condition::YourTurn, then: &Amount::X, otherwise: &AMOUNT },
        Amount::EnteredThisTurn { filter: &SEEN, from: None, to: ZoneRef::Battlefield, owner_or_ctrl: PlayerRel::You, exclude_source: false },
        Amount::SpellsCastMatchingThisTurn { filter: &SEEN, caster: PlayerRel::You },
        Amount::CreaturesAttackedThisTurn { filter: &SEEN, controller: PlayerRel::You },
        Amount::DistinctManaValuesInZone { zone: ZoneSel::Battlefield, filter: &SEEN },
        Amount::TokensCreatedThisTurn { filter: &SEEN, creator: PlayerRel::You },
        Amount::LeftZoneThisTurn { filter: &SEEN, from: ZoneRef::Battlefield, owner_or_ctrl: PlayerRel::You },
        Amount::PermanentsSacrificedThisTurn { who: PlayerRel::You, filter: &SEEN },
        Amount::HighestControlledCount { among: PlayerRel::You, filter: &SEEN },
        Amount::TotalManaValueInZone { zone: ZoneSel::Battlefield, filter: &SEEN },
        Amount::DistinctExactManaCostsInZone { zone: ZoneSel::Battlefield, filter: &SEEN },
        Amount::DistinctNames { zone: ZoneSel::Battlefield, filter: &SEEN },
        Amount::DistinctCardTypesInZone { zone: ZoneSel::Battlefield, filter: &SEEN },
        Amount::TotalCountersAmong { filter: &SEEN, controller: None, kind: None, exclude_source: false },
        Amount::SubtypesAmong { kind: SubtypeKind::Creature, filter: &SEEN },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_pt_count() {
    static PLACES: &[PtCount] = &[
        PtCount::DistinctColorsAmong(&SEEN),
        PtCount::YouControl(&SEEN),
        PtCount::OnBattlefield(&SEEN),
        PtCount::InAllGraveyards(&SEEN),
        PtCount::ChosenPlayerControls(&SEEN),
        PtCount::DefendingPlayerControls(&SEEN),
        PtCount::ControllerOrDefenderControls(&SEEN),
        PtCount::DistinctNamesAmong(&SEEN),
        PtCount::GreatestManaValueAmong(&SEEN),
        PtCount::Complement { from: 1, count: &COUNT },
        PtCount::Plus { base: &COUNT, offset: 1 },
        PtCount::InGraveyards { who: PlayerRel::You, filter: &SEEN },
        PtCount::Twice(&COUNT),
        PtCount::TotalCountersAmong { filter: &SEEN, kind: None },
        PtCount::Of(&AMOUNT),
        PtCount::Sum(&COUNT, &PtCount::Fixed(1)),
        PtCount::Sum(&PtCount::Fixed(1), &COUNT),
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_filter() {
    static PLACES: &[Filter] = &[
        Filter::Not(&SEEN),
        Filter::ActivatedAbilityFrom(&SEEN),
        Filter::SharesAColorWith(&SEEN),
        Filter::BlockedThisTurnBy(&SEEN),
        Filter::AttachedTo(&SEEN),
        Filter::ControllerControls(&SEEN),
        Filter::LowestManaValueOnBattlefield(&SEEN),
        Filter::SharesCreatureTypeWith(&SEEN),
        Filter::SharesColorWithMostCommon(&SEEN),
        Filter::TargetsYouControl(&SEEN),
        Filter::FirstMatchingSpellThisTurn(&SEEN),
        Filter::AbilityFrom(&SEEN),
        Filter::TriggeredAbilityFrom(&SEEN),
        Filter::And(&[Filter::Any, SEEN]),
        Filter::Or(&[Filter::Any, SEEN]),
        Filter::CmcAtMostAmount(&AMOUNT),
        Filter::CmcEqualsAmount(&AMOUNT),
        Filter::PowerAtMostAmount(&AMOUNT),
        Filter::PowerAtLeastAmount(&AMOUNT),
        Filter::PowerEqualsAmount(&AMOUNT),
        Filter::ToughnessEqualsAmount(&AMOUNT),
        Filter::ByGift { ordinary: &SEEN, promised: &Filter::Any },
        Filter::ByGift { ordinary: &Filter::Any, promised: &SEEN },
        Filter::ToughnessAtMostAmount(&AMOUNT),
        Filter::ToughnessAtLeastAmount(&AMOUNT),
        Filter::ByOptionalCost { ordinary: &SEEN, paid: &Filter::Any },
        Filter::ByOptionalCost { ordinary: &Filter::Any, paid: &SEEN },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_target_spec() {
    static PLACES: &[TargetSpec] = &[
        TargetSpec::Object(&SEEN),
        TargetSpec::ObjectOfEachOpponent(&SEEN),
        TargetSpec::OpponentOrObject(&SEEN),
        TargetSpec::ObjectOfFirstTargetsPlayer(&SEEN),
        TargetSpec::ObjectOfEventPlayer(&SEEN),
        TargetSpec::Spell(&SEEN),
        TargetSpec::StackOrBattlefield(&SEEN),
        TargetSpec::ObjectOrCardInAnyGraveyard(&SEEN),
        TargetSpec::PermanentOrSuspended(&SEEN),
        TargetSpec::CardInFirstTargetsGraveyard(&SEEN),
        TargetSpec::AbilityOnStack(&SEEN),
        TargetSpec::SpellOrAbility(&SEEN),
        TargetSpec::OpponentWithMoreThanActivePlayer(&SEEN),
        TargetSpec::PlayerOrObject(&SEEN),
        TargetSpec::ObjectControlledBy(&SEEN, PlayerId(0)),
        TargetSpec::CardInGraveyard(&SEEN, PlayerRel::You),
        TargetSpec::CardInPlayersGraveyard(&SEEN, PlayerId(0)),
        TargetSpec::CardInGraveyardBelowEvent(&SEEN, PlayerRel::You),
        TargetSpec::CardInGraveyardBelowValue(&SEEN, PlayerRel::You, 1),
        TargetSpec::OpponentWithMoreThanPlayer(&SEEN, PlayerId(0)),
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_cost_part() {
    static PLACES: &[CostPart] = &[
        CostPart::Sacrifice(&SEEN),
        CostPart::SacrificeX(&SEEN),
        CostPart::SacrificeAll(&SEEN),
        CostPart::Discard(&SEEN),
        CostPart::TapOther(&SEEN),
        CostPart::TapX(&SEEN),
        CostPart::ReturnToHand(&SEEN),
        CostPart::ExileFromGraveyard(&SEEN),
        CostPart::ExileFromHand(&SEEN),
        CostPart::ExilePermanent(&SEEN),
        CostPart::DiscardX(&SEEN),
        CostPart::ExileFromGraveyardX(&SEEN),
        CostPart::Behold(&SEEN),
        CostPart::RevealFromHand(&SEEN),
        CostPart::RevealFromHandX(&SEEN),
        CostPart::BeholdAndExile(&SEEN),
        CostPart::TapN { filter: &SEEN, count: 1 },
        CostPart::PutCounterOnOther { filter: &SEEN, kind: CounterKind::P1P1, n: 1 },
        CostPart::ExileFromSingleGraveyard { filter: &SEEN, count: 1 },
        CostPart::CraftMaterials { filter: &SEEN, min: 1, max: 1 },
        CostPart::RemoveAnyCounter { count: 1, kind: None, filter: &SEEN },
        CostPart::RemoveAnyCounterX { kind: None, filter: &SEEN },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_enter_modifier() {
    static PLACES: &[EnterModifier] = &[
        EnterModifier::DiscardOrGraveyard(&SEEN),
        EnterModifier::SacrificeForPowerToughness(&SEEN),
        EnterModifier::SacrificeOthers(&SEEN),
        EnterModifier::TappedUnless(&SEEN),
        EnterModifier::TappedUnlessReveal(&SEEN),
        EnterModifier::TappedUnlessRevealOrControl(&SEEN),
        EnterModifier::ExileFromGraveyardXOrGraveyard(&SEEN),
        EnterModifier::TurnMatchingFaceDown(&SEEN),
        EnterModifier::SacrificeOrGraveyard { filter: &SEEN, count: 1 },
        EnterModifier::TappedUnlessCondition(CONDITION),
        EnterModifier::TappedUnlessCount { filter: &SEEN, at_least: 1 },
        EnterModifier::TappedUnlessAtMost { filter: &SEEN, at_most: 1 },
        EnterModifier::WithCounters { kind: CounterKind::P1P1, amount: AMOUNT },
        EnterModifier::PayLifeUpTo(AMOUNT),
        EnterModifier::IfKicked { index: None, counters: 1, modifiers: &[MODIFIER] },
        EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: AMOUNT, condition: Condition::YourTurn },
        EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::X, condition: CONDITION },
        EnterModifier::Bloodthirst(AMOUNT),
        EnterModifier::Devour { filter: &SEEN, factor: 1 },
        EnterModifier::WithDiceRollCounters { kind: CounterKind::P1P1, count: AMOUNT, sides: 1 },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_replacement_rule() {
    static PLACES: &[ReplacementRule] = &[
        ReplacementRule::RevealDrawPutMatchingInGraveyard(&SEEN),
        ReplacementRule::EnterTapped(&SEEN),
        ReplacementRule::EnterUntapped(&SEEN),
        ReplacementRule::EntryTriggerSuppress(&SEEN),
        ReplacementRule::MultiplyTypedTokens { controller_filter: &SEEN, types: TypeSet::CREATURE, factor: 1 },
        ReplacementRule::DoubleTokenCreation { controller_filter: &SEEN },
        ReplacementRule::DoubleCounterPlacement { object_filter: &SEEN },
        ReplacementRule::TriggerMultiplier { source_filter: &SEEN, event: TriggerEventKind::Any },
        ReplacementRule::TriggerSuppress { source_filter: &SEEN, event: TriggerEventKind::Any },
        ReplacementRule::OpeningHandRevealAtFirstUpkeep(EFFECTS),
        ReplacementRule::ModifyCounterPlacement { object_filter: &SEEN, kind: None, placer: None, effect_only: false, op: CounterReplaceOp::Add(1) },
        ReplacementRule::AdditionalTokenCreation { controller_filter: &SEEN, token_filter: &Filter::Any, bonus_token: &TokenDef::DEFAULT, match_count: false, condition: None },
        ReplacementRule::AdditionalTokenCreation { controller_filter: &Filter::Any, token_filter: &SEEN, bonus_token: &TokenDef::DEFAULT, match_count: false, condition: None },
        ReplacementRule::AdditionalTokenCreation { controller_filter: &Filter::Any, token_filter: &Filter::Any, bonus_token: &TokenDef::DEFAULT, match_count: false, condition: Some(CONDITION) },
        ReplacementRule::SubstituteTokenCreation { controller_filter: &SEEN, token_filter: &Filter::Any, replacement: &TokenDef::DEFAULT, condition: None },
        ReplacementRule::SubstituteTokenCreation { controller_filter: &Filter::Any, token_filter: &SEEN, replacement: &TokenDef::DEFAULT, condition: None },
        ReplacementRule::SubstituteTokenCreation { controller_filter: &Filter::Any, token_filter: &Filter::Any, replacement: &TokenDef::DEFAULT, condition: Some(CONDITION) },
        ReplacementRule::ManufactorTokenCreation { controller_filter: &SEEN, clue: &TokenDef::DEFAULT, food: &TokenDef::DEFAULT, treasure: &TokenDef::DEFAULT },
        ReplacementRule::ReplaceDrawWithDraws { who: PlayerRel::You, skip_first_in_draw_step: false, condition: Some(CONDITION), count: 1 },
        ReplacementRule::ExileInsteadOfGraveyard { filter: &SEEN, origin: None, owner: None, controller_lki: None, damaged_by: DamagedByScope::Any, link_to_source: false, counter: None },
        ReplacementRule::ShuffleIntoLibraryInsteadOfGraveyard { filter: &SEEN, reveal: false },
        ReplacementRule::EnterWithCountersFromSource { filter: &SEEN },
        ReplacementRule::EnterTappedIf { filter: &SEEN, condition: Condition::YourTurn },
        ReplacementRule::EnterTappedIf { filter: &Filter::Any, condition: CONDITION },
        ReplacementRule::EnterUntappedIf { filter: &SEEN, condition: Condition::YourTurn },
        ReplacementRule::EnterUntappedIf { filter: &Filter::Any, condition: CONDITION },
        ReplacementRule::TriggerMultiplierMatching { source_filter: &SEEN, cause: TriggerCause::Dies(&Filter::Any), condition: None },
        ReplacementRule::TriggerMultiplierMatching { source_filter: &Filter::Any, cause: TriggerCause::Dies(&SEEN), condition: None },
        ReplacementRule::TriggerMultiplierMatching { source_filter: &Filter::Any, cause: TriggerCause::Dies(&Filter::Any), condition: Some(CONDITION) },
        ReplacementRule::ReplaceDrawRevealAllMatching { count: 1, filter: &SEEN },
        ReplacementRule::ReplaceDrawWithDrawsThen { who: PlayerRel::You, skip_first_in_draw_step: false, first_extra_this_turn: false, condition: Some(CONDITION), count: 1, lose_life: 1 },
        ReplacementRule::ReplaceDrawEmptyLibraryReanimateOrLose { filter: &SEEN },
        ReplacementRule::ReplaceDrawMaySearchToHand { condition: Some(CONDITION) },
        ReplacementRule::ReplaceMultiDraw { who: PlayerRel::You, min_cards: 1, condition: Some(CONDITION), kind: MultiDrawReplacementKind::EachDrawsOne },
        ReplacementRule::RedirectGraveyard { filter: &SEEN, origin: None, owner: None, controller_lki: None, destination: GraveyardRedirectDest::Hand, reveal: false },
        ReplacementRule::ExileInsteadOfGraveyardWithRider { filter: &SEEN, origin: None, owner: None, controller_lki: None, damaged_by: DamagedByScope::Any, link_to_source: false, rider: GraveyardExileRider::CountersOnExiled { kind: CounterKind::P1P1, count: 1 } },
        ReplacementRule::EnterAsAdditionalTypesAndPt { filter: &SEEN, add_types: TypeSet::CREATURE, add_subtypes: &[], power: 1, toughness: 1 },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_trigger_cause() {
    static PLACES: &[TriggerCause] = &[
        TriggerCause::EntersBattlefield(&SEEN),
        TriggerCause::Dies(&SEEN),
        TriggerCause::LeavesBattlefield(&SEEN),
        TriggerCause::Attack(&SEEN),
        TriggerCause::DealsCombatDamageToPlayer(&SEEN),
        TriggerCause::DealtDamage(&SEEN),
        TriggerCause::TurnedFaceUp(&SEEN),
        TriggerCause::BecomesTarget(&SEEN),
        TriggerCause::Sacrificed { filter: &SEEN, who: PlayerRel::You },
        TriggerCause::SpellCastOrCopy { filter: &SEEN, who: PlayerRel::You, allow_copy: false },
    ];
    all_seen(PLACES);
}

#[test]
#[rustfmt::skip]
fn in_every_effect() {
    static PLACES: &[Effect] = &[
        Effect::ManaForColorsAmong(&SEEN),
        Effect::ChooseDamageSourcePreventAllThisTurnMatching(&SEEN),
        Effect::PhaseOutFilter(&SEEN),
        Effect::ExileChosenFromHandWithSource(&SEEN),
        Effect::ExileChosenFromHandWithSourceAndCast(&SEEN),
    ];
    all_seen(PLACES);
}

/// Around the rules text: costs, targets and modes of an ability, what a token
/// brings with it, and what a face says beside its abilities.
#[test]
fn in_abilities_tokens_and_faces() {
    static SACRIFICE: &[CostPart] = &[CostPart::Sacrifice(&SEEN)];
    static TOKEN: TokenDef = TokenDef {
        abilities: &[ABILITY],
        ..TokenDef::DEFAULT
    };
    static ABILITIES: &[AbilityDef] = &[
        ABILITY,
        triggered!(Trigger::ETB, EFFECTS),
        spell!(&[Effect::draw(1)], targets = Some(TargetReq::one(TARGET))),
        activated!(cost!(Sacrifice(&SEEN)), &[Effect::draw(1)]),
        spell!(&[Effect::CreateToken { token: &TOKEN }]),
        spell!(&[Effect::CreateTokenCopyOfSource {
            mods: &[crate::CopyMod::GrantAbility(&ABILITY)],
        }]),
    ];
    static FACES: &[FaceDef] = &[
        FaceDef {
            rare: &FaceRare {
                optional_cost: Some(crate::Cost {
                    parts: SACRIFICE,
                    ..cost!("{1}")
                }),
                ..FaceRare::NONE
            },
            ..FaceDef::DEFAULT
        },
        FaceDef {
            rare: &FaceRare {
                kicked_targets: Some(TargetReq::one(TARGET)),
                ..FaceRare::NONE
            },
            ..FaceDef::DEFAULT
        },
        FaceDef {
            mandatory_additional_costs: SACRIFICE,
            ..FaceDef::DEFAULT
        },
        FaceDef {
            flashback_parts: SACRIFICE,
            ..FaceDef::DEFAULT
        },
        FaceDef {
            enter_modifiers: &[EnterModifier::TappedUnless(&SEEN)],
            ..FaceDef::DEFAULT
        },
        FaceDef {
            rare: &FaceRare {
                cost_reduction: Some(crate::CostReduction::IfTargetsMatch {
                    filter: &SEEN,
                    min_count: 1,
                    amount: 1,
                }),
                ..FaceRare::NONE
            },
            ..FaceDef::DEFAULT
        },
        FaceDef {
            abilities: &[ABILITY],
            ..FaceDef::DEFAULT
        },
    ];
    all_seen(ABILITIES);
    all_seen(FACES);
    assert!(!seen(&FaceDef::DEFAULT));
}

/// A definition that names itself is searched to its end, once.
#[test]
fn a_definition_that_names_itself_ends() {
    static ROUND: Filter = Filter::And(&[
        Filter::PowerAtMostAmount(&OF_ROUND),
        Filter::Not(&Filter::Any),
    ]);
    static OF_ROUND: Amount = Amount::GreatestPowerAmong(&ROUND);
    static WITH: Filter = Filter::And(&[Filter::PowerAtMostAmount(&OF_WITH), Filter::Not(&SEEN)]);
    static OF_WITH: Amount = Amount::GreatestPowerAmong(&WITH);
    let mut met = 0;
    assert!(!ROUND.any_part(&mut |part| {
        met += usize::from(matches!(part, Part::Filter(Filter::Any)));
        false
    }));
    assert_eq!(met, 1);
    assert!(seen(&WITH));
    assert!(seen(&OF_WITH));
}

/// Each field of each form of a type is asked, and nothing twice.
#[test]
fn every_field_of_every_variant() {
    #[derive(crate::Parts)]
    enum Form {
        Unit,
        Tuple(u8, &'static Filter, Option<&'static Filter>),
        Named {
            first: &'static Filter,
            rest: &'static [Filter],
        },
    }
    let any = |form: &Form| {
        let mut met = 0;
        let found = form.any_part(&mut |part| {
            met += usize::from(matches!(part, Part::Filter(Filter::Any)));
            false
        });
        assert!(!found);
        met
    };
    assert_eq!(any(&Form::Unit), 0);
    assert_eq!(any(&Form::Tuple(1, &Filter::This, None)), 0);
    assert_eq!(any(&Form::Tuple(1, &Filter::Any, Some(&Filter::Any))), 2);
    let named = Form::Named {
        first: &Filter::Any,
        rest: &[Filter::This, Filter::Any, Filter::Not(&Filter::Any)],
    };
    assert_eq!(any(&named), 3);
}
