//! Battlefield effects that change the mana a tap makes or a spell costs.

use baylee_cards_dsl::{
    AbilityDef, Effect, Filter, KeywordSet, ManaSource, TargetReq, TargetSpec, ZoneRef,
};
use baylee_client_core::decision::resource_player;
use baylee_client_core::manaplan::Source;
use baylee_core::ids::ObjectId;
use baylee_core::mana::{ManaColor, ManaCost};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeKind, LegalActions};
use baylee_engine::mana_rules::{Settled, produced_by};
use baylee_view::{CardIdentity, PlayerView, PublicObject, StackItem};

use super::{card_as_object, effects_self_harm, face, player_rel_hits_you};
use crate::HeuristicAgent;

/// These readers inspect triggers and rules effects, which stop when their
/// abilities are removed. Phased-out permanents remain in the view for drawing
/// but affect nothing in play (CR 702.26b).
fn active_abilities(object: &baylee_view::PublicObject) -> &'static [AbilityDef] {
    if object.status.is_phased_out()
        || object.status.has_no_abilities()
        || object.status.is_face_down()
    {
        &[]
    } else {
        crate::activate::printed_list(object)
    }
}

fn tappers_filter_matches(
    view: &PlayerView,
    filter: &Filter,
    perm: &baylee_view::PublicObject,
    object: &baylee_view::PublicObject,
) -> bool {
    if matches!(filter, Filter::AttachedToBySource) {
        return perm.attached_to == Some(object.id);
    }
    HeuristicAgent::new(crate::AIProfile::default()).filter_matches(
        filter,
        view,
        object,
        baylee_cards_dsl::ZoneRef::Battlefield,
        Some(perm.id),
    ) == Some(true)
}

pub(super) fn tap_trigger_harm(view: &PlayerView, object: &baylee_view::PublicObject) -> i32 {
    let mut harm = 0_i32;
    let you = resource_player(view);
    for perm in &view.battlefield {
        let perm_is_you = perm.controller == you;
        for ability in active_abilities(perm) {
            match ability {
                AbilityDef::Triggered {
                    trigger:
                        baylee_cards_dsl::Trigger::BecomesTapped(filter)
                        | baylee_cards_dsl::Trigger::BecomesTappedFirstTimeEachTurn(filter),
                    effects,
                    ..
                } if (perm.id == object.id && matches!(filter, Filter::This))
                    || tappers_filter_matches(view, filter, perm, object) =>
                {
                    harm = harm.saturating_add(effects_self_harm(effects, perm_is_you).max(0));
                }
                AbilityDef::Triggered {
                    trigger: baylee_cards_dsl::Trigger::TappedForMana { by, filter },
                    effects,
                    ..
                } if player_rel_hits_you(*by, perm_is_you)
                    && tappers_filter_matches(view, filter, perm, object) =>
                {
                    harm = harm.saturating_add(effects_self_harm(effects, perm_is_you).max(0));
                }
                _ => {}
            }
        }
    }
    harm
}

/// Whether tapping `object` sets off a non-mana trigger (City of Brass,
/// Psychic Venom, Blight, Manabarbs, Lifetap).
pub(crate) fn taps_set_off_a_trigger(
    view: &PlayerView,
    object: &baylee_view::PublicObject,
) -> bool {
    if active_abilities(object).iter().any(|ability| {
        matches!(
            ability,
            AbilityDef::Triggered {
                trigger:
                    baylee_cards_dsl::Trigger::BecomesTapped(filter)
                    | baylee_cards_dsl::Trigger::BecomesTappedFirstTimeEachTurn(filter),
                ..
            } if matches!(filter, Filter::This)
        )
    }) {
        return true;
    }
    for perm in &view.battlefield {
        let same_side = perm.controller == object.controller;
        for ability in active_abilities(perm) {
            match ability {
                AbilityDef::Triggered {
                    trigger:
                        baylee_cards_dsl::Trigger::BecomesTapped(filter)
                        | baylee_cards_dsl::Trigger::BecomesTappedFirstTimeEachTurn(filter),
                    ..
                } if (perm.id == object.id && matches!(filter, Filter::This))
                    || tappers_filter_matches(view, filter, perm, object) =>
                {
                    return true;
                }
                AbilityDef::Triggered {
                    trigger: baylee_cards_dsl::Trigger::TappedForMana { by, filter },
                    effects,
                    ..
                } if player_rel_hits_you(*by, same_side)
                    && tappers_filter_matches(view, filter, perm, object)
                    && !effects.iter().all(|e| {
                        matches!(
                            e,
                            Effect::AddMana { .. }
                                | Effect::AddManaFor { .. }
                                | Effect::AddManaLikeEvent { .. }
                        )
                    }) =>
                {
                    return true;
                }
                _ => {}
            }
        }
    }
    false
}

pub(super) fn tap_destroys_or_locks(view: &PlayerView, object: &baylee_view::PublicObject) -> bool {
    if active_abilities(object).iter().any(|ability| {
        matches!(
            ability,
            AbilityDef::Static(baylee_cards_dsl::StaticAbility {
                modifier: baylee_cards_dsl::Modifier::DoesNotUntap,
                ..
            })
        )
    }) {
        return true;
    }
    for perm in &view.battlefield {
        for ability in active_abilities(perm) {
            if let AbilityDef::Triggered {
                trigger:
                    baylee_cards_dsl::Trigger::BecomesTapped(filter)
                    | baylee_cards_dsl::Trigger::BecomesTappedFirstTimeEachTurn(filter),
                effects,
                ..
            } = ability
                && tappers_filter_matches(view, filter, perm, object)
                && effects.iter().any(|e| {
                    matches!(
                        e,
                        Effect::Destroy { .. }
                            | Effect::DestroyEventThenMayReattach { .. }
                            | Effect::SacrificeObject { .. }
                    )
                })
            {
                return true;
            }
        }
    }
    false
}

/// What tapping `object` makes where something is produced instead
/// (CR 106.12b: Contamination, Mana Reflection), as the engine works it out.
/// A trigger's extra mana comes after it and stays what it is.
fn tapped_instead(view: &PlayerView, object: &PublicObject, source: &mut Source) {
    // Built only where such a permanent is on the battlefield: this is asked
    // of every source of every assessment.
    let agent = std::cell::LazyCell::new(|| HeuristicAgent::new(crate::AIProfile::default()));
    let mut instead = Vec::new();
    for perm in &view.battlefield {
        for ability in active_abilities(perm) {
            if let AbilityDef::Static(baylee_cards_dsl::StaticAbility {
                filter,
                modifier: baylee_cards_dsl::Modifier::TappedManaInstead(production),
                ..
            }) = ability
                && agent.filter_matches(filter, view, object, ZoneRef::Battlefield, Some(perm.id))
                    == Some(true)
            {
                instead.push(*production);
            }
        }
    }
    if instead.is_empty() {
        return;
    }
    if source.bundle {
        let mut mana = [0_u32; 6];
        for color in &source.colors {
            mana[color.index()] += 1;
        }
        match produced_by(&instead, mana) {
            Settled::Mana(mana) => {
                source.colors = ManaColor::ALL
                    .into_iter()
                    .flat_map(|color| {
                        let amount = usize::try_from(mana[color.index()]).unwrap_or(0);
                        std::iter::repeat_n(color, amount.min(usize::from(u8::MAX)))
                    })
                    .collect();
                source.amount = u8::try_from(source.colors.len()).unwrap_or(u8::MAX);
            }
            Settled::Choice(options) => {
                source.bundle = false;
                (source.colors, source.amount) = as_choice(options);
            }
        }
    } else {
        (source.colors, source.amount) = chosen_instead(&instead, &source.colors, source.amount);
    }
    if let Some(dear) = &mut source.dear {
        (dear.colors, dear.amount) = chosen_instead(&instead, &dear.colors, dear.amount);
    }
}

/// A tap for `amount` mana of one of `colors`, once something is produced
/// instead.
pub(super) fn chosen_instead(
    instead: &[baylee_cards_dsl::TappedProduction],
    colors: &[ManaColor],
    amount: u8,
) -> (Vec<ManaColor>, u8) {
    let mut made: Vec<(ManaColor, u32)> = Vec::new();
    for color in colors {
        let mut mana = [0_u32; 6];
        mana[color.index()] = u32::from(amount);
        let options = match produced_by(instead, mana) {
            Settled::Choice(options) => options,
            Settled::Mana(mana) => ManaColor::ALL
                .into_iter()
                .map(|color| (color, mana[color.index()]))
                .filter(|(_, amount)| *amount > 0)
                .collect(),
        };
        for option in options {
            if !made.iter().any(|(color, _)| *color == option.0) {
                made.push(option);
            }
        }
    }
    as_choice(made)
}

/// One of these: the least amount of them, which no plan can over-count.
fn as_choice(options: Vec<(ManaColor, u32)>) -> (Vec<ManaColor>, u8) {
    let least = options.iter().map(|(_, amount)| *amount).min().unwrap_or(0);
    let colors = options.into_iter().map(|(color, _)| color).collect();
    (colors, u8::try_from(least).unwrap_or(u8::MAX))
}

/// Applies bonus mana from triggered mana abilities (CR 605.1b: Wild Growth,
/// Mana Flare, Vernal Bloom, Gauntlet of Might) when tapping `object`.
#[allow(clippy::too_many_lines)]
pub(crate) fn apply_triggered_mana_bonus(
    view: &PlayerView,
    object: &baylee_view::PublicObject,
    source: &mut Source,
) {
    if source.colors.is_empty() && source.dear.is_none() {
        return;
    }
    tapped_instead(view, object, source);
    let add_fixed_color = |source: &mut Source, color: ManaColor, count: u8| {
        if count == 0 {
            return;
        }
        if !source.bundle && source.colors.len() == 1 && source.dear.is_none() {
            if source.colors[0] == color {
                source.amount = source.amount.saturating_add(count);
            } else {
                let mut expanded = vec![source.colors[0]; usize::from(source.amount)];
                expanded.extend(std::iter::repeat_n(color, usize::from(count)));
                source.colors = expanded;
                source.bundle = true;
                source.amount = source.amount.saturating_add(count);
            }
        } else if source.bundle && source.dear.is_none() {
            source
                .colors
                .extend(std::iter::repeat_n(color, usize::from(count)));
            source.amount = source.amount.saturating_add(count);
        } else {
            source
                .bonus
                .extend(std::iter::repeat_n(color, usize::from(count)));
        }
    };
    for perm in &view.battlefield {
        let same_side = perm.controller == object.controller;
        for ability in active_abilities(perm) {
            let AbilityDef::Triggered {
                trigger, effects, ..
            } = ability
            else {
                continue;
            };
            let (by, filter) = match trigger {
                baylee_cards_dsl::Trigger::TappedForMana { by, filter } => (by, filter),
                baylee_cards_dsl::Trigger::TappedForManaOf { by, filter, mana }
                    if gives_only(source, wanted_mana(*mana, perm)) =>
                {
                    (by, filter)
                }
                _ => continue,
            };
            if !player_rel_hits_you(*by, same_side)
                || !tappers_filter_matches(view, filter, perm, object)
            {
                continue;
            }
            for effect in *effects {
                match effect {
                    Effect::AddManaLikeEvent { amount } => {
                        let count = u8::try_from(*amount).unwrap_or(u8::MAX);
                        if source.bundle {
                            if let Some(&first) = source.colors.first() {
                                source
                                    .colors
                                    .extend(std::iter::repeat_n(first, usize::from(count)));
                                source.amount = source.amount.saturating_add(count);
                            }
                        } else if !source.colors.is_empty() {
                            source.amount = source.amount.saturating_add(count);
                        }
                        if let Some(dear) = &mut source.dear {
                            dear.amount = dear.amount.saturating_add(count);
                        }
                    }
                    Effect::AddManaFor {
                        who,
                        color,
                        amount: n,
                    } if player_rel_hits_you(*who, same_side) => {
                        let count = u8::try_from(*n).unwrap_or(0);
                        add_fixed_color(source, *color, count);
                    }
                    Effect::AddMana {
                        source: ManaSource::Fixed(color),
                        amount: baylee_cards_dsl::Amount::Fixed(n),
                        restriction: None,
                        ..
                    } if same_side => {
                        let count = u8::try_from(*n).unwrap_or(0);
                        add_fixed_color(source, *color, count);
                    }
                    Effect::AddMana {
                        source: ManaSource::Chosen,
                        amount: baylee_cards_dsl::Amount::Fixed(n),
                        restriction: None,
                        ..
                    } if same_side => {
                        if let Some(color) = perm.chosen_color {
                            let count = u8::try_from(*n).unwrap_or(0);
                            add_fixed_color(source, color, count);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

/// The type of mana a `TappedForManaOf` trigger of `perm` waits for.
fn wanted_mana(
    mana: baylee_cards_dsl::TappedMana,
    perm: &baylee_view::PublicObject,
) -> Option<ManaColor> {
    match mana {
        baylee_cards_dsl::TappedMana::Of(color) => Some(color),
        baylee_cards_dsl::TappedMana::Chosen => perm.chosen_color,
    }
}

/// Whether tapping `source` is sure to produce this mana: a source with a
/// choice of colours is not counted on.
fn gives_only(source: &Source, wanted: Option<ManaColor>) -> bool {
    wanted.is_some_and(|wanted| {
        if source.bundle {
            source.colors.contains(&wanted)
        } else {
            source.colors.as_slice() == [wanted]
        }
    })
}

pub(crate) fn spell_mana_increase(
    view: &PlayerView,
    id: ObjectId,
    mut card: CardIdentity,
    legal: &LegalActions,
    mode: baylee_engine::choice::CastModeKind,
) -> ManaCost {
    let total = legal.spell_increase(id, mode);
    if total == 0 {
        return ManaCost::ZERO;
    }
    if let baylee_engine::choice::CastModeKind::Face(index) = mode {
        let Ok(index) = u8::try_from(index) else {
            return ManaCost::from_symbol_generic(total);
        };
        card.face = index;
    }
    let mut colored = ManaCost::ZERO;
    if mode != baylee_engine::choice::CastModeKind::Disguise
        && let Some(f) = face(card)
    {
        let mut obj = card_as_object(view, Some(id), card, f);
        if mode == baylee_engine::choice::CastModeKind::Prototype
            && let Some(prototype) = f.prototype
        {
            // CR 719.3a-b: cast restrictions and taxes see the prototype's
            // alternative characteristics, including its colored mana cost.
            obj.colors = prototype.cost.colors();
            obj.mana_value = prototype.cost.cmc();
            obj.power = Some(prototype.power);
            obj.toughness = Some(prototype.toughness);
        } else if mode == baylee_engine::choice::CastModeKind::Bestow {
            apply_bestow_projection(&mut obj);
        }
        let agent = HeuristicAgent::new(crate::AIProfile::default());
        for perm in &view.battlefield {
            for ability in active_abilities(perm) {
                let AbilityDef::Static(baylee_cards_dsl::StaticAbility {
                    filter,
                    modifier: baylee_cards_dsl::Modifier::SpellsCostMoreMana(extra),
                    ..
                }) = ability
                else {
                    continue;
                };
                if agent.filter_matches(
                    filter,
                    view,
                    &obj,
                    baylee_cards_dsl::ZoneRef::Stack,
                    Some(perm.id),
                ) == Some(true)
                    && colored.cmc().saturating_add(extra.cmc()) <= total
                {
                    colored = colored.combine(extra);
                }
            }
        }
    }
    let rest = total.saturating_sub(colored.cmc());
    colored.with_more_generic(rest)
}

fn push_face_target_clauses(
    def: &baylee_cards_dsl::CardDef,
    face_idx: usize,
    kicked: bool,
    mode_mask: Option<u32>,
    out: &mut Vec<TargetReq>,
) {
    let Some(face_def) = def.faces.get(face_idx) else {
        return;
    };
    let abilities = def.abilities_for_face(face_idx);
    if let Some((first, second, third)) = abilities.iter().find_map(|a| match a {
        AbilityDef::Spell {
            targets,
            second_targets,
            third_targets,
            ..
        } => Some((*targets, *second_targets, *third_targets)),
        _ => None,
    }) {
        let eff_first = if kicked {
            face_def.kicked_targets.or(first)
        } else {
            first
        };
        out.extend(eff_first);
        out.extend(second);
        out.extend(third);
        return;
    }
    if let Some((modes, ..)) = abilities.iter().find_map(AbilityDef::modal_spell) {
        for (i, m) in modes.iter().enumerate() {
            if mode_mask.is_some_and(|mask| i >= 32 || (mask & (1_u32 << i)) == 0) {
                continue;
            }
            out.extend(m.targets);
            out.extend(m.second_targets);
        }
        return;
    }
    if kicked && let Some(req) = face_def.kicked_targets {
        out.push(req);
    }
}

/// Target clauses a spell cast under `mode` can choose targets for (CR 601.2c).
fn spell_target_clauses(
    def: &baylee_cards_dsl::CardDef,
    face_idx: usize,
    mode: CastModeKind,
) -> Vec<TargetReq> {
    let mut out = Vec::new();
    match mode {
        CastModeKind::Disguise => {}
        CastModeKind::Bestow => {
            out.push(baylee_engine::casting::BESTOW_TARGET_REQ);
        }
        CastModeKind::Mutate => {
            out.push(baylee_engine::casting::MUTATE_TARGET_REQ);
        }
        CastModeKind::Fused => {
            push_face_target_clauses(def, 0, false, None, &mut out);
            if def.faces.len() > 1 {
                push_face_target_clauses(def, 1, false, None, &mut out);
            }
        }
        CastModeKind::Mode(m) => {
            let mask = (m < 32).then_some(1_u32 << m);
            push_face_target_clauses(def, face_idx, false, mask, &mut out);
        }
        CastModeKind::Modes(bits) => {
            push_face_target_clauses(def, face_idx, false, Some(u32::from(bits)), &mut out);
        }
        CastModeKind::RepeatedModes(packed) => {
            let mut mask = 0_u32;
            for i in 0..8_u32 {
                if ((packed >> (4 * i)) & 0xF) > 0 {
                    mask |= 1_u32 << i;
                }
            }
            push_face_target_clauses(def, face_idx, false, Some(mask), &mut out);
        }
        CastModeKind::EscapeGranted {
            face,
            modes,
            kicked,
            ..
        }
        | CastModeKind::LibraryTopLife {
            face,
            modes,
            kicked,
            ..
        } => {
            let mask = (modes != 0).then_some(u32::from(modes));
            push_face_target_clauses(def, face, kicked, mask, &mut out);
        }
        CastModeKind::Kicked => {
            push_face_target_clauses(def, face_idx, true, None, &mut out);
        }
        CastModeKind::Awaken => {
            push_face_target_clauses(def, face_idx, false, None, &mut out);
            out.push(TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND)));
        }
        _ => {
            push_face_target_clauses(def, face_idx, false, None, &mut out);
        }
    }
    out
}

/// Target clauses an activated ability can choose targets for (CR 602.2b, 601.2c).
fn ability_target_clauses(def: &AbilityDef) -> Vec<TargetReq> {
    let mut out = Vec::new();
    match def {
        AbilityDef::Activated {
            targets,
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::ActivatedConditional {
            targets,
            second_targets,
            third_targets,
            ..
        }
        | AbilityDef::Loyalty {
            targets,
            second_targets,
            third_targets,
            ..
        } => {
            out.extend(*targets);
            out.extend(*second_targets);
            out.extend(*third_targets);
        }
        AbilityDef::ModalActivated { modes, .. } => {
            for mode in *modes {
                out.extend(mode.targets);
                out.extend(mode.second_targets);
            }
        }
        _ => {}
    }
    out
}

struct TargetMatchCtx<'a> {
    agent: &'a HeuristicAgent,
    view: &'a PlayerView,
    you: baylee_core::ids::PlayerId,
    caster_source: ObjectId,
    exclude_self: bool,
    target_filter: &'a Filter,
    rule_source: Option<ObjectId>,
    allow_unknown: bool,
}

impl TargetMatchCtx<'_> {
    fn filter_ok(
        &self,
        filter: &Filter,
        obj: &PublicObject,
        zone: ZoneRef,
        src: Option<ObjectId>,
    ) -> bool {
        match self.agent.filter_matches(filter, self.view, obj, zone, src) {
            Some(true) => true,
            None => self.allow_unknown,
            Some(false) => false,
        }
    }

    // CR 702.26b (phased out), CR 115.5 (spell cannot target itself),
    // CR 702.18a (shroud), CR 702.11b (opponent's hexproof).
    fn targetable(&self, o: &PublicObject) -> bool {
        !o.status.is_phased_out()
            && !self.is_the_spell_itself(o)
            && (o.keywords & KeywordSet::SHROUD.bits() == 0)
            && !self.hexproof_against_you(o)
    }

    /// The spell being priced, which cannot target itself (CR 115.5).
    fn is_the_spell_itself(&self, o: &PublicObject) -> bool {
        self.exclude_self && o.id == self.caster_source
    }

    /// An opponent's object with hexproof (CR 702.11b).
    fn hexproof_against_you(&self, o: &PublicObject) -> bool {
        self.agent.hostile(o.controller, self.you) && o.keywords & KeywordSet::HEXPROOF.bits() != 0
    }

    fn bf_matches(&self, spec_filter: &Filter, extra: impl Fn(&PublicObject) -> bool) -> bool {
        self.view.battlefield.iter().any(|o| {
            self.targetable(o)
                && extra(o)
                && self.filter_ok(
                    spec_filter,
                    o,
                    ZoneRef::Battlefield,
                    Some(self.caster_source),
                )
                && self.filter_ok(
                    self.target_filter,
                    o,
                    ZoneRef::Battlefield,
                    self.rule_source,
                )
        })
    }

    fn gy_matches(
        &self,
        spec_filter: &Filter,
        owners: Option<&[baylee_core::ids::PlayerId]>,
    ) -> bool {
        self.view.graveyards.iter().flatten().any(|o| {
            owners.is_none_or(|ps| ps.contains(&o.owner))
                && self.filter_ok(spec_filter, o, ZoneRef::Graveyard, Some(self.caster_source))
                && self.filter_ok(self.target_filter, o, ZoneRef::Graveyard, self.rule_source)
        })
    }

    fn stack_spell_matches(&self, spec_filter: &Filter) -> bool {
        self.view.stack.iter().any(|o| {
            !self.is_the_spell_itself(o)
                && !matches!(o.stack_item, Some(StackItem::Ability { .. }))
                && self.filter_ok(spec_filter, o, ZoneRef::Stack, Some(self.caster_source))
                && self.filter_ok(self.target_filter, o, ZoneRef::Stack, self.rule_source)
        })
    }

    fn suspended_matches(&self, spec_filter: &Filter) -> bool {
        self.view.exile.iter().flatten().any(|o| {
            o.suspended
                && self.filter_ok(spec_filter, o, ZoneRef::Exile, Some(self.caster_source))
                && self.filter_ok(self.target_filter, o, ZoneRef::Exile, self.rule_source)
        })
    }

    fn clause_matches(&self, req: &TargetReq) -> bool {
        if !req.count_is_x && !req.count_is_times_kicked && req.max == 0 {
            return false;
        }
        match req.spec {
            TargetSpec::Object(f)
            | TargetSpec::OpponentOrObject(f)
            | TargetSpec::PlayerOrObject(f)
            | TargetSpec::ObjectOfFirstTargetsPlayer(f)
            | TargetSpec::ObjectOfEventPlayer(f) => self.bf_matches(f, |_| true),
            TargetSpec::ObjectOfEachOpponent(f) => {
                self.bf_matches(f, |o| self.agent.hostile(o.controller, self.you))
            }
            TargetSpec::ObjectControlledBy(f, controller) => {
                self.bf_matches(f, |o| o.controller == controller)
            }
            TargetSpec::AnyTarget => self.view.battlefield.iter().any(|o| {
                self.targetable(o)
                    && o.types.intersects(
                        TypeSet::CREATURE
                            .union(TypeSet::PLANESWALKER)
                            .union(TypeSet::BATTLE),
                    )
                    && self.filter_ok(
                        self.target_filter,
                        o,
                        ZoneRef::Battlefield,
                        self.rule_source,
                    )
            }),
            TargetSpec::Spell(f) => self.stack_spell_matches(f),
            TargetSpec::AbilityOnStack(f) => self.view.stack.iter().any(|o| {
                matches!(o.stack_item, Some(StackItem::Ability { .. }))
                    && self.filter_ok(f, o, ZoneRef::Stack, Some(self.caster_source))
                    && self.filter_ok(self.target_filter, o, ZoneRef::Stack, self.rule_source)
            }),
            TargetSpec::SpellOrAbility(f) => self.view.stack.iter().any(|o| {
                !(self.exclude_self && o.id == self.caster_source)
                    && self.filter_ok(f, o, ZoneRef::Stack, Some(self.caster_source))
                    && self.filter_ok(self.target_filter, o, ZoneRef::Stack, self.rule_source)
            }),
            TargetSpec::StackOrBattlefield(f) => {
                self.stack_spell_matches(f) || self.bf_matches(f, |_| true)
            }
            TargetSpec::CardInGraveyard(f, rel)
            | TargetSpec::CardInGraveyardBelowEvent(f, rel)
            | TargetSpec::CardInGraveyardBelowValue(f, rel, _) => {
                if let Some(owners) = self.agent.seats(rel, self.view) {
                    self.gy_matches(f, Some(&owners))
                } else {
                    self.allow_unknown && self.gy_matches(f, None)
                }
            }
            TargetSpec::CardInFirstTargetsGraveyard(f) => self.gy_matches(f, None),
            TargetSpec::CardInPlayersGraveyard(f, owner) => self.gy_matches(f, Some(&[owner])),
            TargetSpec::ObjectOrCardInAnyGraveyard(f) => {
                self.bf_matches(f, |_| true) || self.gy_matches(f, None)
            }
            TargetSpec::PermanentOrSuspended(f) => {
                self.bf_matches(f, |_| true) || self.suspended_matches(f)
            }
            TargetSpec::ThisObject => {
                self.view
                    .battlefield
                    .iter()
                    .find(|o| o.id == self.caster_source && !o.status.is_phased_out())
                    .is_some_and(|o| {
                        self.filter_ok(
                            self.target_filter,
                            o,
                            ZoneRef::Battlefield,
                            self.rule_source,
                        )
                    })
                    || self
                        .view
                        .stack
                        .iter()
                        .find(|o| o.id == self.caster_source)
                        .is_some_and(|o| {
                            self.filter_ok(self.target_filter, o, ZoneRef::Stack, self.rule_source)
                        })
            }
            TargetSpec::EventObject
            | TargetSpec::Player(_)
            | TargetSpec::AnyPlayer
            | TargetSpec::AnyOpponent
            | TargetSpec::PlayerWhoAttackedThisTurn
            | TargetSpec::ActiveOpponent
            | TargetSpec::AnyTeammate
            | TargetSpec::PlayerWho(_)
            | TargetSpec::OpponentWithMoreThanActivePlayer(_)
            | TargetSpec::OpponentWithMoreThanPlayer(..) => false,
        }
    }
}

/// Whether at least one legal target of `clauses` in `view` also satisfies
/// `target_filter` (CR 601.2c, CR 601.2f).
///
/// A `ReduceCostIfTargets` reduction applies only if one of the spell's or
/// ability's *own* legal targets matches `target_filter`: e.g. Ride's End
/// ("targets a tapped permanent" / "Exile target creature or Vehicle") must not
/// count a tapped land as unlocking `{3}` less.
#[allow(clippy::too_many_arguments)]
fn any_legal_target_matches_in_view(
    agent: &HeuristicAgent,
    view: &PlayerView,
    clauses: &[TargetReq],
    caster_source: ObjectId,
    exclude_self: bool,
    target_filter: &Filter,
    rule_source: Option<ObjectId>,
    allow_unknown: bool,
) -> bool {
    let ctx = TargetMatchCtx {
        agent,
        view,
        you: resource_player(view),
        caster_source,
        exclude_self,
        target_filter,
        rule_source,
        allow_unknown,
    };
    clauses.iter().any(|req| ctx.clause_matches(req))
}

/// Evaluates a simple battlefield-observable `Amount` on `perm` (used for
/// `Modifier::ActivatedAbilitiesCostLess` such as *Agatha of the Vile Cauldron*).
fn view_modifier_amount(amount: baylee_cards_dsl::Amount, perm: &baylee_view::PublicObject) -> u32 {
    match amount {
        baylee_cards_dsl::Amount::Fixed(n) => n,
        baylee_cards_dsl::Amount::SourcePower => perm
            .power
            .and_then(|p| u32::try_from(p.max(0)).ok())
            .unwrap_or(0),
        baylee_cards_dsl::Amount::TotalCountersOnSource => perm
            .counters
            .iter()
            .map(|counter| u32::from(counter.count))
            .sum(),
        baylee_cards_dsl::Amount::CountersOnSource(kind) => {
            let kind = crate::worth::counter_view(kind);
            perm.counters
                .iter()
                .filter(|c| c.kind == kind)
                .map(|c| u32::from(c.count))
                .sum()
        }
        _ => 0,
    }
}

fn ability_def_is_exhaust(def: &AbilityDef) -> bool {
    matches!(
        def,
        AbilityDef::Activated {
            limit: baylee_cards_dsl::ActivationLimit::Exhaust,
            ..
        } | AbilityDef::ActivatedConditional {
            limit: baylee_cards_dsl::ActivationLimit::Exhaust,
            ..
        } | AbilityDef::ModalActivated {
            limit: baylee_cards_dsl::ActivationLimit::Exhaust,
            ..
        }
    )
}

fn activation_reduction_matches_perm(
    agent: &HeuristicAgent,
    view: &PlayerView,
    source_obj: &baylee_view::PublicObject,
    perm: &baylee_view::PublicObject,
    outer: &Filter,
    inner: Option<&Filter>,
) -> bool {
    let outer_ok = if let Some(inner_f) = inner
        && *inner_f != Filter::Any
    {
        matches!(outer, Filter::Any | Filter::This)
            || agent.filter_matches(
                outer,
                view,
                source_obj,
                baylee_cards_dsl::ZoneRef::Battlefield,
                Some(perm.id),
            ) == Some(true)
    } else {
        agent.filter_matches(
            outer,
            view,
            source_obj,
            baylee_cards_dsl::ZoneRef::Battlefield,
            Some(perm.id),
        ) == Some(true)
    };
    outer_ok
        && inner.is_none_or(|inner_f| {
            *inner_f == Filter::Any
                || agent.filter_matches(
                    inner_f,
                    view,
                    source_obj,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    Some(perm.id),
                ) == Some(true)
        })
}

/// Effective mana cost of activating `def` on `source` after battlefield
/// generic activation reductions (`AbilitiesCostLess`, `ActivatedAbilitiesCostLess`,
/// CR 118.7a: floored reductions before unfloored reductions).
pub(crate) fn effective_activation_mana(
    view: &PlayerView,
    source: ObjectId,
    def: &AbilityDef,
    base: ManaCost,
) -> ManaCost {
    if base.generic_total() == 0 {
        return base;
    }
    let Some(source_obj) = view.object(source) else {
        return base;
    };
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let is_exhaust = ability_def_is_exhaust(def);
    let mut mana = base;
    for floored in [true, false] {
        for perm in &view.battlefield {
            for ability in active_abilities(perm) {
                let AbilityDef::Static(sa) = ability else {
                    continue;
                };
                match sa.modifier {
                    baylee_cards_dsl::Modifier::AbilitiesCostLess { amount, minimum }
                        if (minimum > 0) == floored
                            && activation_reduction_matches_perm(
                                &agent, view, source_obj, perm, &sa.filter, None,
                            ) =>
                    {
                        let reduction = amount.min(mana.cmc().saturating_sub(minimum));
                        mana = mana.with_less_generic(reduction);
                    }
                    baylee_cards_dsl::Modifier::ActivatedAbilitiesCostLess {
                        filter,
                        amount,
                        min_mana,
                        exhaust_only,
                    } if (min_mana > 0) == floored
                        && (!exhaust_only || is_exhaust)
                        && activation_reduction_matches_perm(
                            &agent,
                            view,
                            source_obj,
                            perm,
                            &sa.filter,
                            Some(filter),
                        ) =>
                    {
                        let amt = view_modifier_amount(amount, perm);
                        let reduction = amt.min(mana.cmc().saturating_sub(u32::from(min_mana)));
                        mana = mana.with_less_generic(reduction);
                    }
                    _ => {}
                }
            }
        }
    }
    mana
}

/// Full mana price of activating `def` on `source` (increases, generic
/// ability reductions, and target-conditional reductions).
pub(crate) fn ability_mana_price(
    view: &PlayerView,
    legal: &LegalActions,
    source: ObjectId,
    def: &AbilityDef,
    base: ManaCost,
) -> ManaCost {
    let increased = base.with_more_generic(legal.activation_increase(source));
    let reduced = effective_activation_mana(view, source, def, increased);
    let target_reduction = ability_target_mana_reduction(view, source, def);
    let price = reduced.with_less_mana(&target_reduction, false);
    if may_pay_nothing_instead(view, def) && !in_reach(view, source, &price) {
        return ManaCost::ZERO.with_more_generic(legal.activation_increase(source));
    }
    price
}

/// Whether a permanent of the acting seat lets it pay {0} for an ability of this
/// keyword (`StaticRule::AlternativeActivationCost`), its condition and "the
/// first each turn" left open: no view says either. The engine offered the
/// ability, though, so where its own price is out of reach this one is meant.
fn may_pay_nothing_instead(view: &PlayerView, def: &AbilityDef) -> bool {
    view.battlefield_of(resource_player(view)).any(|perm| {
        active_abilities(perm).iter().any(|ability| {
            matches!(ability, AbilityDef::Static(sa) if matches!(
                sa.modifier,
                baylee_cards_dsl::Modifier::Rule(
                    baylee_cards_dsl::StaticRule::AlternativeActivationCost { kind, cost, .. },
                ) if cost.mana == ManaCost::ZERO && kind.names(def)
            ))
        })
    })
}

fn in_reach(view: &PlayerView, source: ObjectId, price: &ManaCost) -> bool {
    let (sources, _) = crate::mana_sources_in_view_for(view, source);
    view.seat(resource_player(view)).is_some_and(|seat| {
        baylee_client_core::manaplan::plan_frozen(price, &seat.mana_pool, &sources).is_some()
    })
}

/// Optimistic colored+generic mana reduction from battlefield
/// `Modifier::ReduceCostIfTargets { abilities: true, .. }` statics matching
/// `source` for the seat currently acting in `view`.
pub(crate) fn ability_target_mana_reduction(
    view: &PlayerView,
    source: ObjectId,
    def: &AbilityDef,
) -> ManaCost {
    let Some(source_obj) = view.object(source) else {
        return ManaCost::ZERO;
    };
    let clauses = ability_target_clauses(def);
    if clauses.is_empty() {
        return ManaCost::ZERO;
    }
    let you = resource_player(view);
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let mut total = ManaCost::ZERO;
    for perm in &view.battlefield {
        for ability in active_abilities(perm) {
            let AbilityDef::Static(baylee_cards_dsl::StaticAbility {
                filter,
                modifier:
                    baylee_cards_dsl::Modifier::ReduceCostIfTargets {
                        who,
                        spell_filter,
                        target_filter,
                        reduction,
                        abilities: true,
                    },
                ..
            }) = ability
            else {
                continue;
            };
            if *reduction == ManaCost::ZERO || !player_rel_hits_you(*who, perm.controller == you) {
                continue;
            }
            let outer_ok = matches!(filter, Filter::Any | Filter::This)
                || agent.filter_matches(
                    filter,
                    view,
                    source_obj,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    Some(perm.id),
                ) == Some(true);
            let inner_ok = matches!(spell_filter, Filter::Any)
                || (matches!(spell_filter, Filter::This) && perm.id == source_obj.id)
                || agent.filter_matches(
                    spell_filter,
                    view,
                    source_obj,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    Some(perm.id),
                ) == Some(true);
            if outer_ok
                && inner_ok
                && any_legal_target_matches_in_view(
                    &agent,
                    view,
                    &clauses,
                    source,
                    false,
                    target_filter,
                    Some(perm.id),
                    true,
                )
            {
                total = total.combine(reduction);
            }
        }
    }
    total
}

#[derive(Default)]
struct SpellManaReductions {
    colored_only: ManaCost,
    mana: ManaCost,
    target_only: ManaCost,
}

#[allow(clippy::too_many_arguments)]
fn collect_board_spell_reductions(
    agent: &HeuristicAgent,
    view: &PlayerView,
    spell_id: ObjectId,
    obj: &baylee_view::PublicObject,
    target_clauses: &[TargetReq],
    allow_unknown_target: bool,
    out: &mut SpellManaReductions,
) {
    let you = resource_player(view);
    for perm in &view.battlefield {
        for ability in active_abilities(perm) {
            let AbilityDef::Static(sa) = ability else {
                continue;
            };
            match sa.modifier {
                baylee_cards_dsl::Modifier::SpellsCostLessMana {
                    cost: less,
                    colored_only,
                } => {
                    if agent.filter_matches(
                        &sa.filter,
                        view,
                        obj,
                        baylee_cards_dsl::ZoneRef::Stack,
                        Some(perm.id),
                    ) == Some(true)
                    {
                        if colored_only {
                            out.colored_only = out.colored_only.combine(&less);
                        } else {
                            out.mana = out.mana.combine(&less);
                        }
                    }
                }
                baylee_cards_dsl::Modifier::ReduceCostIfTargets {
                    who,
                    spell_filter,
                    target_filter,
                    reduction,
                    abilities: false,
                } if reduction != ManaCost::ZERO
                    && player_rel_hits_you(who, perm.controller == you) =>
                {
                    let outer_ok = matches!(sa.filter, Filter::Any | Filter::This)
                        || agent.filter_matches(
                            &sa.filter,
                            view,
                            obj,
                            baylee_cards_dsl::ZoneRef::Stack,
                            Some(perm.id),
                        ) == Some(true);
                    let inner_ok = matches!(spell_filter, Filter::Any)
                        || agent.filter_matches(
                            spell_filter,
                            view,
                            obj,
                            baylee_cards_dsl::ZoneRef::Stack,
                            Some(perm.id),
                        ) == Some(true);
                    if outer_ok
                        && inner_ok
                        && any_legal_target_matches_in_view(
                            agent,
                            view,
                            target_clauses,
                            spell_id,
                            true,
                            target_filter,
                            Some(perm.id),
                            allow_unknown_target,
                        )
                    {
                        out.mana = out.mana.combine(&reduction);
                        out.target_only = out.target_only.combine(&reduction);
                    }
                }
                _ => {}
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_self_spell_reductions(
    agent: &HeuristicAgent,
    view: &PlayerView,
    id: ObjectId,
    card: CardIdentity,
    obj: &baylee_view::PublicObject,
    target_clauses: &[TargetReq],
    allow_unknown_target: bool,
    out: &mut SpellManaReductions,
) {
    let Some(def) = baylee_cards::by_index(card.index) else {
        return;
    };
    for ability in def.abilities_for_face(usize::from(card.face)) {
        let AbilityDef::Static(sa) = ability else {
            continue;
        };
        if sa.source_zone != baylee_cards_dsl::ZoneRef::Stack {
            continue;
        }
        match sa.modifier {
            baylee_cards_dsl::Modifier::SpellsCostLessMana {
                cost: less,
                colored_only,
            } if matches!(sa.filter, Filter::This | Filter::Any) => {
                if colored_only {
                    out.colored_only = out.colored_only.combine(&less);
                } else {
                    out.mana = out.mana.combine(&less);
                }
            }
            baylee_cards_dsl::Modifier::ReduceCostIfTargets {
                who,
                spell_filter,
                target_filter,
                reduction,
                abilities: false,
            } if reduction != ManaCost::ZERO
                && player_rel_hits_you(who, true)
                && (matches!(sa.filter, Filter::This | Filter::Any)
                    || agent.filter_matches(
                        &sa.filter,
                        view,
                        obj,
                        baylee_cards_dsl::ZoneRef::Stack,
                        Some(id),
                    ) == Some(true))
                && (matches!(spell_filter, Filter::This | Filter::Any)
                    || agent.filter_matches(
                        spell_filter,
                        view,
                        obj,
                        baylee_cards_dsl::ZoneRef::Stack,
                        Some(id),
                    ) == Some(true))
                && any_legal_target_matches_in_view(
                    agent,
                    view,
                    target_clauses,
                    id,
                    true,
                    target_filter,
                    Some(id),
                    allow_unknown_target,
                ) =>
            {
                out.mana = out.mana.combine(&reduction);
                out.target_only = out.target_only.combine(&reduction);
            }
            _ => {}
        }
    }
}

fn spell_mana_reduction(
    view: &PlayerView,
    id: ObjectId,
    mut card: CardIdentity,
    legal: &LegalActions,
    mode: baylee_engine::choice::CastModeKind,
    increased: ManaCost,
) -> ManaCost {
    let total = legal.spell_reduction(id, mode);
    let offered = legal.castable_once_paid(id);
    if total == 0 && !offered {
        return increased;
    }
    if let baylee_engine::choice::CastModeKind::Face(index) = mode {
        let Ok(index) = u8::try_from(index) else {
            return increased.with_less_generic(total);
        };
        card.face = index;
    }
    let mut reductions = SpellManaReductions::default();
    if mode != baylee_engine::choice::CastModeKind::Disguise
        && let Some(f) = face(card)
    {
        let mut obj = card_as_object(view, Some(id), card, f);
        if mode == baylee_engine::choice::CastModeKind::Prototype
            && let Some(prototype) = f.prototype
        {
            obj.colors = prototype.cost.colors();
            obj.mana_value = prototype.cost.cmc();
            obj.power = Some(prototype.power);
            obj.toughness = Some(prototype.toughness);
        } else if mode == baylee_engine::choice::CastModeKind::Bestow {
            apply_bestow_projection(&mut obj);
        }
        let target_clauses = baylee_cards::by_index(card.index).map_or_else(Vec::new, |def| {
            spell_target_clauses(def, usize::from(card.face), mode)
        });
        let agent = HeuristicAgent::new(crate::AIProfile::default());
        let allow_unknown_target = total > 0 || offered;
        collect_board_spell_reductions(
            &agent,
            view,
            id,
            &obj,
            &target_clauses,
            allow_unknown_target,
            &mut reductions,
        );
        collect_self_spell_reductions(
            &agent,
            view,
            id,
            card,
            &obj,
            &target_clauses,
            allow_unknown_target,
            &mut reductions,
        );
    }
    let colored_only_saved = increased.cmc().saturating_sub(
        increased
            .with_less_mana(&reductions.colored_only, true)
            .cmc(),
    );
    let effective_total = if offered
        && reductions.target_only != ManaCost::ZERO
        && colored_only_saved.saturating_add(reductions.mana.cmc()) > total
    {
        total.saturating_add(reductions.target_only.cmc())
    } else {
        total
    };
    if effective_total == 0 {
        return increased;
    }
    apply_colored_spell_reductions(
        increased,
        effective_total,
        &reductions.colored_only,
        &reductions.mana,
    )
}

pub(crate) fn apply_colored_spell_reductions(
    increased: ManaCost,
    total: u32,
    colored_only_red: &ManaCost,
    mana_red: &ManaCost,
) -> ManaCost {
    let after_colored_only = increased.with_less_mana(colored_only_red, true);
    let colored_only_saved = increased.cmc().saturating_sub(after_colored_only.cmc());
    if colored_only_saved > total {
        return increased.with_less_generic(total);
    }
    let remaining_budget = total - colored_only_saved;
    if mana_red.cmc() <= remaining_budget {
        let after_mana = after_colored_only.with_less_mana(mana_red, false);
        let rest = remaining_budget.saturating_sub(mana_red.cmc());
        after_mana.with_less_generic(rest)
    } else {
        after_colored_only.with_less_generic(remaining_budget)
    }
}

/// `cost` less what the graveyard pays for a delve spell (CR 702.66a): a card
/// each from the caster's graveyard, the card being cast aside, off the generic
/// part only. The subtraction `casting::can_cast` makes: a planner without it
/// never taps for a spell the engine would cast.
pub(crate) fn less_delve(view: &PlayerView, id: ObjectId, cost: ManaCost) -> ManaCost {
    let you = resource_player(view);
    let cards = view
        .graveyards
        .get(usize::from(you.get()))
        .map_or(0, |grave| grave.iter().filter(|card| card.id != id).count());
    cost.with_less_generic(u32::try_from(cards).unwrap_or(u32::MAX))
}

/// What casting `id` under `mode` costs: `cost` — the printed, flashback or
/// alternative cost the caller read, a commander's tax included, `{X}` as the
/// caller left it — with the engine's published increases added (coloured
/// ones kept as pips, [`spell_mana_increase`]) and then its published
/// reductions taken off: CR 601.2f determines the total cost increases first,
/// reductions after, colored reductions via [`spell_mana_reduction`] (CR
/// 118.7b–d), and generic reductions stopping at `{0}` (CR 118.7a).
///
/// The one place a planner applies `LegalActions`' price adjustments. Every
/// planner used to add the increases itself and none subtracted anything, so
/// under Goblin Warchief a Goblin two Mountains pay for was not offered and
/// the one offered tapped three (NEW-03, 3.11.2026). `card` is `None` where
/// the caller cannot name the card, which loses only the colour of a
/// coloured increase or reduction.
pub(crate) fn spell_price(
    view: &PlayerView,
    id: ObjectId,
    card: Option<CardIdentity>,
    legal: &LegalActions,
    mode: baylee_engine::choice::CastModeKind,
    cost: ManaCost,
) -> ManaCost {
    let increase = card.map_or_else(
        || ManaCost::from_symbol_generic(legal.spell_increase(id, mode)),
        |card| spell_mana_increase(view, id, card, legal, mode),
    );
    let increased = cost.combine(&increase);
    card.map_or_else(
        || increased.with_less_generic(legal.spell_reduction(id, mode)),
        |card| spell_mana_reduction(view, id, card, legal, mode, increased),
    )
}

fn apply_bestow_projection(obj: &mut baylee_view::PublicObject) {
    use baylee_core::generated::subtypes;
    use baylee_core::types::{SubtypeSet, TypeSet};
    obj.types = obj
        .types
        .difference(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT);
    if !obj.types.contains(TypeSet::KINDRED) {
        obj.subtypes = obj.subtypes.difference(SubtypeSet::ALL_CREATURE);
    }
    obj.subtypes.insert(subtypes::enchantment::AURA);
    obj.power = None;
    obj.toughness = None;
}
