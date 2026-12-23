//! Preserves battlefield permanents needed to pay a spell or ability's
//! mandatory non-mana costs (CR 601.2h, 602.2b) when planning mana taps.
//!
//! A seat or client runs a mana plan *before* announcing the cast or
//! activation (`Act::Taps`). If a mana ability sacrifices, exiles, bounces,
//! or taps the last permanent that the spell or ability itself must sacrifice
//! or tap as a cost — e.g. sacrificing a lone Black Lotus for `{2}{U}` before
//! casting Tinker ("As an additional cost to cast this spell, sacrifice an
//! artifact") — the permanent is gone before the cast starts and the cast
//! becomes illegal even when lands could have paid.

use std::collections::VecDeque;

use baylee_cards_dsl::{AbilityDef, CostPart, Effect, Filter, ZoneRef};
use baylee_client_core::decision;
use baylee_client_core::manaplan::{Plan, Source, Tap};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::CastModeKind;
use baylee_view::{ObjectStatus, PlayerView};

use crate::HeuristicAgent;

/// Maximum retry states when backtracking around multi-permanent sacrifice
/// exhaustion (e.g. sacrificing two Lotus Petals when one artifact must stay).
const MAX_RETRY_STATES: usize = 16;

/// Battlefield permanent counts that a mana plan must leave intact so the
/// spell or ability's own non-mana cost remains payable.
#[derive(Clone, Debug)]
pub struct CostGuard {
    origin: ObjectId,
    keep_origin: bool,
    stay_on_board: Vec<(&'static Filter, usize, Vec<ObjectId>)>,
    stay_untapped: Vec<(&'static Filter, usize, Vec<ObjectId>)>,
}

struct TapConsumption {
    removes_self: bool,
    taps_self: bool,
    removes_other: Vec<&'static Filter>,
    taps_other: Vec<(&'static Filter, usize)>,
}

impl CostGuard {
    /// Guard for casting `spell` in `way`, or `None` when the cast has no
    /// mandatory permanent-consuming or permanent-tapping non-mana cost.
    #[must_use]
    pub fn for_spell(view: &PlayerView, spell: ObjectId, way: CastModeKind) -> Option<Self> {
        Self::for_parts(view, spell, &spell_cost_parts(view, spell, way)?)
    }

    /// Guard for activating `(source, ability_index)`, or `None` when the
    /// ability has no permanent-consuming or permanent-tapping non-mana cost
    /// beyond `TapSelf` (which is already guarded via `taps_self`).
    #[must_use]
    pub fn for_ability(view: &PlayerView, source: ObjectId, ability_index: u32) -> Option<Self> {
        let (AbilityDef::Activated { cost, .. }
        | AbilityDef::ActivatedConditional { cost, .. }
        | AbilityDef::ModalActivated { cost, .. }) =
            crate::activate::printed(view, source, ability_index)?
        else {
            return None;
        };
        Self::for_parts(view, source, cost.parts)
    }

    fn for_parts(view: &PlayerView, origin: ObjectId, parts: &[CostPart]) -> Option<Self> {
        let me = decision::resource_player(view);
        let agent = HeuristicAgent::new(crate::AIProfile::default());
        let keep_origin = view.object(origin).is_some()
            && parts.iter().any(|p| {
                matches!(
                    p,
                    CostPart::SacrificeSelf | CostPart::ExileSelf | CostPart::ReturnSelfToHand
                )
            });

        let mut board_needs: Vec<(&'static Filter, usize)> = Vec::new();
        let mut untap_needs: Vec<(&'static Filter, usize)> = Vec::new();
        let add_need =
            |list: &mut Vec<(&'static Filter, usize)>, filter: &'static Filter, count: usize| {
                if count == 0 {
                    return;
                }
                if let Some((_, existing)) = list.iter_mut().find(|(f, _)| *f == filter) {
                    *existing = existing.saturating_add(count);
                } else {
                    list.push((filter, count));
                }
            };

        for part in parts {
            match part {
                CostPart::Sacrifice(filter)
                | CostPart::ExilePermanent(filter)
                | CostPart::ReturnToHand(filter)
                | CostPart::PutCounterOnOther { filter, .. } => {
                    add_need(&mut board_needs, filter, 1);
                }
                CostPart::TapOther(filter) => {
                    add_need(&mut untap_needs, filter, 1);
                }
                CostPart::TapN { filter, count } => {
                    add_need(
                        &mut untap_needs,
                        filter,
                        usize::try_from(*count).unwrap_or(usize::MAX),
                    );
                }
                _ => {}
            }
        }

        if board_needs.is_empty() && untap_needs.is_empty() && !keep_origin {
            return None;
        }

        let matching_permanents = |filter: &'static Filter, untapped_only: bool| -> Vec<ObjectId> {
            view.battlefield
                .iter()
                .filter(|o| o.controller == me)
                .filter(|o| !keep_origin || o.id != origin)
                .filter(|o| !untapped_only || !o.status.contains(ObjectStatus::TAPPED))
                .filter(|o| {
                    agent.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(origin))
                        != Some(false)
                })
                .map(|o| o.id)
                .collect()
        };

        let stay_on_board = board_needs
            .into_iter()
            .map(|(f, need)| (f, need, matching_permanents(f, false)))
            .collect();
        let stay_untapped = untap_needs
            .into_iter()
            .map(|(f, need)| (f, need, matching_permanents(f, true)))
            .collect();

        Some(Self {
            origin,
            keep_origin,
            stay_on_board,
            stay_untapped,
        })
    }

    /// Drops mana sources (or clears a `dear` mode) that cannot be used
    /// without immediately exhausting a required permanent count.
    pub fn prune_sources(&self, view: &PlayerView, sources: &mut Vec<Source>) {
        sources.retain_mut(|source| {
            let primary = tap_consumption(view, source.id, source.tap);
            if self.must_avoid(view, source.id, &primary) {
                return false;
            }
            if let Some(dear) = &source.dear {
                let dear_cons = tap_consumption(view, source.id, dear.tap);
                if self.must_avoid(view, source.id, &dear_cons) {
                    source.dear = None;
                }
            }
            true
        });
    }

    /// Whether `plan` leaves enough battlefield permanents intact (and
    /// untapped, where required) to pay every guarded cost part.
    #[must_use]
    pub fn plan_valid(&self, view: &PlayerView, plan: &Plan) -> bool {
        self.violating_steps(view, plan).is_empty()
    }

    /// Runs `try_plan` on guarded sources, retrying without conflicting
    /// sacrifice/tap steps if a multi-permanent plan exhausts a required pool.
    #[must_use]
    pub fn plan_with(
        &self,
        view: &PlayerView,
        plain: &[Source],
        restricted: &[Source],
        try_plan: impl Fn(&[Source], &[Source]) -> Option<Plan>,
    ) -> Option<Plan> {
        let mut base_plain = plain.to_vec();
        let mut base_restricted = restricted.to_vec();
        self.prune_sources(view, &mut base_plain);
        self.prune_sources(view, &mut base_restricted);

        let initial = try_plan(&base_plain, &base_restricted)?;
        let initial_bad = self.violating_steps(view, &initial);
        if initial_bad.is_empty() {
            return Some(initial);
        }

        let mut seen: Vec<Vec<(ObjectId, Tap)>> = Vec::new();
        let mut queue: VecDeque<Vec<(ObjectId, Tap)>> = VecDeque::new();
        for bad in initial_bad {
            let banned = vec![bad];
            if !seen.contains(&banned) {
                seen.push(banned.clone());
                queue.push_back(banned);
            }
        }

        let mut expanded = 0_usize;
        while let Some(banned) = queue.pop_front() {
            if expanded >= MAX_RETRY_STATES {
                break;
            }
            expanded += 1;
            let p = strip_banned(&base_plain, &banned);
            let r = strip_banned(&base_restricted, &banned);
            let Some(plan) = try_plan(&p, &r) else {
                continue;
            };
            let bad = self.violating_steps(view, &plan);
            if bad.is_empty() {
                return Some(plan);
            }
            for step in bad {
                let mut next = banned.clone();
                if !next.contains(&step) {
                    next.push(step);
                    next.sort_unstable_by_key(|&(id, tap)| (id, tap_sort_key(tap)));
                    if !seen.contains(&next) {
                        seen.push(next.clone());
                        queue.push_back(next);
                    }
                }
            }
        }
        None
    }

    fn must_avoid(&self, view: &PlayerView, source_id: ObjectId, cons: &TapConsumption) -> bool {
        if self.keep_origin && source_id == self.origin && cons.removes_self {
            return true;
        }
        for &(_, need, ref matching) in &self.stay_on_board {
            if matching.len() <= need {
                if cons.removes_self && matching.contains(&source_id) {
                    return true;
                }
                for &mana_filter in &cons.removes_other {
                    if !has_outside_fodder(view, source_id, mana_filter, matching, &[], false) {
                        return true;
                    }
                }
            }
        }
        for &(_, need, ref matching_untapped) in &self.stay_untapped {
            if matching_untapped.len() <= need {
                if (cons.removes_self || cons.taps_self) && matching_untapped.contains(&source_id) {
                    return true;
                }
                for &mana_filter in &cons.removes_other {
                    if !has_outside_fodder(
                        view,
                        source_id,
                        mana_filter,
                        matching_untapped,
                        &[],
                        false,
                    ) {
                        return true;
                    }
                }
                for &(mana_filter, _) in &cons.taps_other {
                    if !has_outside_fodder(
                        view,
                        source_id,
                        mana_filter,
                        matching_untapped,
                        &[],
                        true,
                    ) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Returns the conflicting `(source, tap)` steps in `plan` if `plan`
    /// violates any guarded cost requirement, or an empty vector when valid.
    fn violating_steps(&self, view: &PlayerView, plan: &Plan) -> Vec<(ObjectId, Tap)> {
        let mut removed_ids: Vec<ObjectId> = Vec::new();
        let mut tapped_ids: Vec<ObjectId> = Vec::new();
        let mut step_cons: Vec<(ObjectId, Tap, TapConsumption)> =
            Vec::with_capacity(plan.steps.len());
        for step in &plan.steps {
            let cons = tap_consumption(view, step.source, step.tap);
            if cons.removes_self && !removed_ids.contains(&step.source) {
                removed_ids.push(step.source);
            }
            if (cons.taps_self || cons.removes_self) && !tapped_ids.contains(&step.source) {
                tapped_ids.push(step.source);
            }
            step_cons.push((step.source, step.tap, cons));
        }

        let mut bad: Vec<(ObjectId, Tap)> = Vec::new();
        let mut push_bad = |item: (ObjectId, Tap)| {
            if !bad.contains(&item) {
                bad.push(item);
            }
        };

        if self.keep_origin && removed_ids.contains(&self.origin) {
            for &(src, tap, ref cons) in &step_cons {
                if src == self.origin && cons.removes_self {
                    push_bad((src, tap));
                }
            }
        }

        for &(_, need, ref matching) in &self.stay_on_board {
            let left: Vec<ObjectId> = matching
                .iter()
                .copied()
                .filter(|id| !removed_ids.contains(id))
                .collect();
            let mut forced_losses = 0_usize;
            for &(src, _, ref cons) in &step_cons {
                for &mana_filter in &cons.removes_other {
                    if !has_outside_fodder(view, src, mana_filter, &left, &removed_ids, false) {
                        forced_losses += 1;
                    }
                }
            }
            if left.len().saturating_sub(forced_losses) < need {
                for &(src, tap, ref cons) in &step_cons {
                    let hits_self = cons.removes_self && matching.contains(&src);
                    let hits_other = cons.removes_other.iter().any(|&mana_filter| {
                        !has_outside_fodder(view, src, mana_filter, &left, &removed_ids, false)
                    });
                    if hits_self || hits_other {
                        push_bad((src, tap));
                    }
                }
            }
        }

        for &(_, need, ref matching_untapped) in &self.stay_untapped {
            let left: Vec<ObjectId> = matching_untapped
                .iter()
                .copied()
                .filter(|id| !removed_ids.contains(id) && !tapped_ids.contains(id))
                .collect();
            let mut forced_losses = 0_usize;
            for &(src, _, ref cons) in &step_cons {
                for &mana_filter in &cons.removes_other {
                    if !has_outside_fodder(view, src, mana_filter, &left, &removed_ids, false) {
                        forced_losses += 1;
                    }
                }
                for &(mana_filter, count) in &cons.taps_other {
                    if !has_outside_fodder(view, src, mana_filter, &left, &tapped_ids, true) {
                        forced_losses = forced_losses.saturating_add(count);
                    }
                }
            }
            if left.len().saturating_sub(forced_losses) < need {
                for &(src, tap, ref cons) in &step_cons {
                    let hits_self =
                        (cons.removes_self || cons.taps_self) && matching_untapped.contains(&src);
                    let hits_other = cons.removes_other.iter().any(|&mana_filter| {
                        !has_outside_fodder(view, src, mana_filter, &left, &removed_ids, false)
                    }) || cons.taps_other.iter().any(|&(mana_filter, _)| {
                        !has_outside_fodder(view, src, mana_filter, &left, &tapped_ids, true)
                    });
                    if hits_self || hits_other {
                        push_bad((src, tap));
                    }
                }
            }
        }

        bad
    }
}

/// The non-mana parts of the cost of casting `spell` in `way`, as its card
/// prints them: the face's mandatory additional costs and those of the route
/// (flashback, an optional cost, kicker, an alternative cost, emerge's
/// sacrifice). `None` for a card this seat cannot see.
#[must_use]
pub fn spell_cost_parts(
    view: &PlayerView,
    spell: ObjectId,
    way: CastModeKind,
) -> Option<Vec<CostPart>> {
    let card = decision::known_cards(view)
        .find(|c| c.id == spell)
        .map(|c| c.card)
        .or_else(|| view.object(spell).and_then(|o| o.card))?;
    let def = baylee_cards::by_index(card.index)?;
    let face_idx = match way {
        CastModeKind::Face(face)
        | CastModeKind::EscapeGranted { face, .. }
        | CastModeKind::LibraryTopLife { face, .. } => face,
        _ => usize::from(card.face),
    };
    let face = def.faces.get(face_idx)?;
    let mut parts: Vec<CostPart> = face.mandatory_additional_costs.to_vec();
    match way {
        CastModeKind::Flashback => parts.extend_from_slice(face.flashback_parts),
        CastModeKind::OptionalCost => {
            if let Some(opt) = face.optional_cost {
                parts.extend_from_slice(opt.parts);
            }
        }
        CastModeKind::Kicked
        | CastModeKind::LibraryTopLife { kicked: true, .. }
        | CastModeKind::EscapeGranted { kicked: true, .. } => {
            for extra in face.additional_costs {
                parts.extend_from_slice(extra.parts);
            }
        }
        CastModeKind::Alternative(index) => {
            parts.extend_from_slice(face.alternative_costs.get(index).map_or_else(
                || crate::policy::granted_alternative_parts(view),
                |alt| alt.cost.parts,
            ));
        }
        CastModeKind::Emerge => {
            // One an effect gives (Xeketh) is plain emerge: a creature.
            parts.push(CostPart::Sacrifice(
                face.emerge
                    .map_or(&baylee_cards_dsl::Filter::CREATURE, |emerge| emerge.from),
            ));
        }
        CastModeKind::BeamMeUp => {
            parts.push(CostPart::ReturnToHand(&baylee_cards_dsl::Filter::CREATURE));
        }
        _ => {}
    }
    Some(parts)
}

/// Where one question of a cost stands among the questions like it: Gush's
/// "return two Islands you control" is two questions of one Island each
/// (CR 601.2h; the engine asks every one before anything is paid), and a
/// question that says only "exactly 1" read as Gush returning one Island
/// (report 01a23835).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CostPlace {
    /// Which of them this question is, from 1, where the board says so.
    pub at: Option<usize>,
    /// How many questions the cost asks of this kind, each one permanent.
    pub of: usize,
    /// What each of them takes, as the card prints it.
    pub filter: &'static Filter,
}

/// Where a question that names one permanent for a part of a cost stands
/// ([`CostPlace`]): `parts` the cost's parts, `source` the spell or
/// permanent whose cost it is, `prompt` and `options` the question's.
/// `None` unless at least two parts ask this question of the battlefield
/// with one filter.
///
/// Which one it is is read off the board: nothing is paid until every
/// question is answered, and a permanent named for an earlier part is not
/// offered again, so the permanents that match and are not offered are the
/// ones already named. That holds only where the parts of the cost that
/// name permanents are these parts alone; beside any other `at` is `None`.
#[must_use]
pub fn cost_place(
    view: &PlayerView,
    parts: &[CostPart],
    source: ObjectId,
    prompt: baylee_engine::choice::ChoicePrompt,
    options: &[ObjectId],
) -> Option<CostPlace> {
    use baylee_engine::choice::ChoicePrompt;
    let asked = |part: &CostPart| -> Option<(ChoicePrompt, &'static Filter, usize)> {
        match part {
            CostPart::ReturnToHand(filter) => Some((ChoicePrompt::CostReturn, *filter, 1)),
            CostPart::Sacrifice(filter) => Some((ChoicePrompt::CostSacrifice, *filter, 1)),
            CostPart::ExilePermanent(filter) => Some((ChoicePrompt::CostExile, *filter, 1)),
            CostPart::TapOther(filter) => Some((ChoicePrompt::CostTap, *filter, 1)),
            CostPart::TapN { filter, count } => Some((
                ChoicePrompt::CostTap,
                *filter,
                usize::try_from(*count).unwrap_or(usize::MAX),
            )),
            _ => None,
        }
    };
    let these: Vec<(&'static Filter, usize)> = parts
        .iter()
        .filter_map(&asked)
        .filter(|&(asks, _, _)| asks == prompt)
        .map(|(_, filter, count)| (filter, count))
        .collect();
    let &(filter, _) = these.first()?;
    if these.iter().any(|&(other, _)| *other != *filter) {
        return None;
    }
    let of = these.iter().map(|&(_, count)| count).sum::<usize>();
    if of < 2 {
        return None;
    }
    // Another part that names a permanent (or a card elsewhere) leaves its
    // own answers out of these options too, and the count would read them.
    let alone = parts.iter().all(|part| {
        asked(part).is_some_and(|(asks, _, _)| asks == prompt)
            || !baylee_engine::choice::cost_part_needs_choice(part)
    });
    // The source pays for itself unless the cost already spends it the same
    // way (the engine's `cost_wizard::menu`): Clock of Omens may tap itself
    // for its "Tap two untapped artifacts", Selesnya Evangel's `{T}` keeps
    // it off its creature's menu.
    let spends_itself = parts.iter().any(|part| {
        matches!(
            (prompt, part),
            (ChoicePrompt::CostTap, CostPart::TapSelf)
                | (ChoicePrompt::CostSacrifice, CostPart::SacrificeSelf)
                | (ChoicePrompt::CostReturn, CostPart::ReturnSelfToHand)
                | (ChoicePrompt::CostExile, CostPart::ExileSelf)
        )
    });
    let me = decision::resource_player(view);
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let untapped_only = prompt == ChoicePrompt::CostTap;
    let matching: Vec<ObjectId> = view
        .battlefield
        .iter()
        .filter(|o| o.controller == me && !(spends_itself && o.id == source))
        .filter(|o| !untapped_only || !o.status.contains(ObjectStatus::TAPPED))
        .filter(|o| {
            agent.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(source)) != Some(false)
        })
        .map(|o| o.id)
        .collect();
    let at = (alone && options.iter().all(|option| matching.contains(option)))
        .then(|| matching.len().checked_sub(options.len()))
        .flatten()
        .filter(|&named| named < of)
        .map(|named| named + 1);
    Some(CostPlace { at, of, filter })
}

fn tap_consumption(view: &PlayerView, source: ObjectId, tap: Tap) -> TapConsumption {
    let Tap::Ability(index) = tap else {
        return TapConsumption {
            removes_self: false,
            taps_self: true,
            removes_other: Vec::new(),
            taps_other: Vec::new(),
        };
    };
    let Some(
        AbilityDef::Activated { cost, effects, .. }
        | AbilityDef::ActivatedConditional { cost, effects, .. },
    ) = crate::activate::printed(view, source, index)
    else {
        return TapConsumption {
            removes_self: false,
            taps_self: true,
            removes_other: Vec::new(),
            taps_other: Vec::new(),
        };
    };
    let removes_self = cost.parts.iter().any(|p| {
        matches!(
            p,
            CostPart::SacrificeSelf | CostPart::ExileSelf | CostPart::ReturnSelfToHand
        )
    }) || effects
        .iter()
        .any(|e| matches!(e, Effect::SacrificeSelf | Effect::ExileSource));
    let taps_self = cost.parts.contains(&CostPart::TapSelf);
    let mut removes_other = Vec::new();
    let mut taps_other = Vec::new();
    for part in cost.parts {
        match part {
            CostPart::Sacrifice(f) | CostPart::ExilePermanent(f) | CostPart::ReturnToHand(f) => {
                removes_other.push(*f);
            }
            CostPart::TapOther(f) => taps_other.push((*f, 1)),
            CostPart::TapN { filter, count } => {
                taps_other.push((*filter, usize::try_from(*count).unwrap_or(usize::MAX)));
            }
            _ => {}
        }
    }
    TapConsumption {
        removes_self,
        taps_self,
        removes_other,
        taps_other,
    }
}

/// Whether the controller has at least one permanent matching `mana_filter`
/// outside `reserved` and `excluded` that can pay a mana ability's sacrifice
/// or tap cost without consuming `reserved`.
fn has_outside_fodder(
    view: &PlayerView,
    mana_source: ObjectId,
    mana_filter: &'static Filter,
    reserved: &[ObjectId],
    excluded: &[ObjectId],
    untapped_only: bool,
) -> bool {
    let me = decision::resource_player(view);
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    view.battlefield.iter().any(|o| {
        o.controller == me
            && !reserved.contains(&o.id)
            && !excluded.contains(&o.id)
            && (!untapped_only || !o.status.contains(ObjectStatus::TAPPED))
            && agent.filter_matches(
                mana_filter,
                view,
                o,
                ZoneRef::Battlefield,
                Some(mana_source),
            ) != Some(false)
    })
}

fn strip_banned(sources: &[Source], banned: &[(ObjectId, Tap)]) -> Vec<Source> {
    let mut out = Vec::with_capacity(sources.len());
    for source in sources {
        if banned.contains(&(source.id, source.tap)) {
            continue;
        }
        let mut copy = source.clone();
        if let Some(dear) = &copy.dear
            && banned.contains(&(copy.id, dear.tap))
        {
            copy.dear = None;
        }
        if let Some(converter) = &copy.converter
            && banned.contains(&(copy.id, converter.tap))
        {
            copy.converter = None;
        }
        out.push(copy);
    }
    out
}

const fn tap_sort_key(tap: Tap) -> (u8, u32) {
    match tap {
        Tap::Intrinsic => (0, 0),
        Tap::Ability(i) => (1, i),
    }
}
