//! The shapes an effect must have: divisions, modes, choices, reflexives
//! and mana abilities.

use super::*;

/// How many divisions (`Effect::DealDamageDivided` / `Effect::PutCountersDivided`)
/// a list holds, nested ones included.
pub(super) fn divisions_in(effects: &'static [Effect]) -> usize {
    let (mut found, mut seen) = (0_usize, 0_usize);
    Effect::walk(effects, &mut seen, &mut |effect| {
        found += usize::from(effect.divides());
    });
    found
}

/// The lists inside `effects` that go on the stack as an ability of their own,
/// with targets of their own: reflexive and delayed triggers (CR 603.7, 603.12).
fn later_lists(
    effects: &'static [Effect],
) -> Vec<(&'static [Effect], Option<baylee_cards_dsl::TargetReq>)> {
    let (mut lists, mut seen) = (Vec::new(), 0_usize);
    Effect::walk(effects, &mut seen, &mut |effect| {
        if let Effect::ReflexiveTrigger {
            targets, effects, ..
        }
        | Effect::RegisterDelayedTrigger {
            targets, effects, ..
        } = effect
        {
            lists.push((*effects, *targets));
        }
    });
    lists
}

/// The divisions this list announces itself. Each later list counts its own
/// here, and one inside another is among [`later_lists`] too.
fn own_divisions(effects: &'static [Effect]) -> usize {
    let later: usize = later_lists(effects)
        .iter()
        .map(|(effects, _)| own_divisions(effects))
        .sum();
    divisions_in(effects).saturating_sub(later)
}

/// What the second targets of this list share: `WithSecondTarget`.
fn second_lists(effects: &'static [Effect]) -> impl Iterator<Item = &'static [Effect]> {
    effects.iter().filter_map(|effect| match effect {
        Effect::WithSecondTarget(inner) => Some(*inner),
        _ => None,
    })
}

fn second_divisions(effects: &'static [Effect]) -> usize {
    second_lists(effects).map(own_divisions).sum()
}

/// The faults of a trigger's list, whose second targets may share what the
/// first ones do not (`StackDivision::second`).
fn trigger_division_fault(
    effects: &'static [Effect],
    targets: Option<baylee_cards_dsl::TargetReq>,
    second_targets: Option<baylee_cards_dsl::TargetReq>,
) -> Option<&'static str> {
    let shared = second_divisions(effects);
    if shared > 0 && own_divisions(effects) > shared {
        return Some("divides twice in one ability");
    }
    if shared > 0 && targets.is_none_or(|req| req.max != 1) {
        return Some("divides among second targets beside several first ones");
    }
    division_list_fault(effects, targets, true).or_else(|| {
        second_lists(effects).find_map(|inner| division_list_fault(inner, second_targets, true))
    })
}

fn division_list_fault(
    effects: &'static [Effect],
    targets: Option<baylee_cards_dsl::TargetReq>,
    trigger: bool,
) -> Option<&'static str> {
    let found = own_divisions(effects).saturating_sub(second_divisions(effects));
    if found == 0 {
        return None;
    }
    let (kicked, unkicked) = (announced(effects, true), announced(effects, false));
    if kicked.len() > 1 || unkicked.len() > 1 {
        return Some("divides twice in one ability");
    }
    // One division behind a price or a "you may" is found with and without a
    // kicker, and each branch of a kicker has its own.
    let mut divisions = kicked;
    for one in unkicked {
        if !divisions.iter().any(|&other| std::ptr::eq(one, other)) {
            divisions.push(one);
        }
    }
    if divisions.len() != found {
        return Some("divides inside a carrier, where the division is not read");
    }
    let Some(req) = targets else {
        return Some("divides among no targets");
    };
    if req.max == 0 {
        return Some("asks for zero targets when dividing");
    }
    // Those are asked player by player, and no share is asked for after them.
    if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer)
        || matches!(
            req.spec,
            baylee_cards_dsl::TargetSpec::ObjectOfEachOpponent(_)
        )
    {
        return Some("divides among one target of each player");
    }
    divisions
        .into_iter()
        .find_map(|division| share_fault(division, req, trigger))
}

/// Every division `effects` announce, with the spell kicked or not
/// (`Effect::announces`).
fn announced(effects: &'static [Effect], kicked: bool) -> Vec<&'static Effect> {
    effects
        .iter()
        .flat_map(|effect| {
            if effect.divides() {
                vec![effect]
            } else {
                announced(effect.announces(kicked), kicked)
            }
        })
        .collect()
}

/// How one division and the targets that share it do not fit.
fn share_fault(
    division: &Effect,
    req: baylee_cards_dsl::TargetReq,
    trigger: bool,
) -> Option<&'static str> {
    match division {
        Effect::DealDamageDivided { amount } | Effect::PreventDamageDivided { amount } => {
            if let baylee_cards_dsl::DivisionAmount::Counted(counted) = amount {
                if !counted.known_when_damage_is_divided() {
                    return Some("divides a total that is unknown when it is announced");
                }
                if req.min > 0 {
                    return Some("asks for a target where the counted damage may be none");
                }
            } else if trigger {
                if !matches!(amount, baylee_cards_dsl::DivisionAmount::Fixed(_)) {
                    return Some("a triggered distribution needs a total without an announced X");
                }
                if amount
                    .total(0)
                    .is_some_and(|total| u32::from(req.max) > total)
                {
                    return Some("asks for more targets than there is damage to give each one");
                }
            }
        }
        Effect::PutCountersDivided { amount, .. } => {
            if !objects_only(req.spec) {
                return Some("divided counter placement requires object targets");
            }
            if let baylee_cards_dsl::Amount::Fixed(n) = amount
                && (*n == 0 || u32::from(req.min) > *n || (trigger && u32::from(req.max) > *n))
            {
                return Some("asks for more targets than there are counters to give each one");
            }
        }
        _ => {}
    }
    None
}

/// Whether an ability that divides damage or counters sits where the engine
/// asks the division (`CR 601.2d`), and how not.
pub(super) fn division_fault(ability: &AbilityDef) -> Option<&'static str> {
    let lists = resolving_lists(ability);
    if let Some(fault) = lists
        .iter()
        .flat_map(|(effects, _, _)| later_lists(effects))
        .find_map(|(effects, targets)| division_list_fault(effects, targets, true))
    {
        return Some(fault);
    }
    let found: usize = lists
        .iter()
        .map(|(effects, _, _)| own_divisions(effects))
        .sum();
    if found == 0 {
        return None;
    }
    match ability {
        AbilityDef::Triggered {
            effects,
            targets,
            second_targets,
            ..
        } => trigger_division_fault(effects, *targets, *second_targets),
        _ if lists
            .iter()
            .any(|(effects, _, _)| second_divisions(effects) > 0) =>
        {
            Some("only a triggered ability divides among its second targets")
        }
        AbilityDef::Spell {
            effects, targets, ..
        }
        | AbilityDef::Activated {
            effects,
            targets,
            mana_ability: false,
            ..
        }
        | AbilityDef::ActivatedConditional {
            effects,
            targets,
            mana_ability: false,
            ..
        }
        | AbilityDef::Loyalty {
            effects, targets, ..
        } => division_list_fault(effects, *targets, false),
        _ => {
            if let Some((modes, choose, false)) = ability.modal_spell()
                && choose.is_one()
            {
                return modes
                    .iter()
                    .find_map(|m| division_list_fault(m.effects, m.targets, false));
            }
            Some("divides damage or counters where no announcement stage asks the division")
        }
    }
}

/// Whether a second instance of the word "target" may ask for this: objects
/// only, because the players a spell targets ride with its first instance
/// alone (`Engine::instance_legality`). Fail-closed: a spec is here once
/// someone has read that it names no player.
pub(super) const fn objects_only(spec: TargetSpec) -> bool {
    matches!(
        spec,
        TargetSpec::Object(_)
            | TargetSpec::Spell(_)
            | TargetSpec::StackOrBattlefield(_)
            | TargetSpec::SpellOrAbility(_)
            | TargetSpec::AbilityOnStack(_)
            | TargetSpec::CardInGraveyard(..)
    )
}

/// Why a modal spell could not be cast the way its card prints it, or
/// [`None`] when it can, or when the ability is no modal spell.
///
/// Choosing one mode may replace the card's cost (overload) or add one of its
/// own to it (tiered, `CR 702.183a`), not both. Choosing several (`CR 700.2d`) is `CastModeKind::Modes`
/// (or `CastModeKind::RepeatedModes` when `can_repeat_modes` is `true`), where
/// each chosen mode's additional cost is added to the spell's (`CR 700.2h`) and
/// each target clause across the chosen modes (`targets` and `second_targets`)
/// is asked in printed order (`CR 700.2c`, `CR 608.2c`).
pub(super) fn modes_fault(ability: &AbilityDef) -> Option<&'static str> {
    if let AbilityDef::ModalActivated { modes, .. } = ability {
        if modes.is_empty() || modes.len() > usize::from(u8::MAX) {
            return Some("modal activation has no selectable mode or too many modes");
        }
        return modes
            .iter()
            .any(|mode| mode.cost_override.is_some() || mode.additional_cost.is_some())
            .then_some("modal activation gives a mode an unsupported separate cost");
    }
    let (modes, choose, can_repeat) = ability.modal_spell()?;
    if modes.is_empty() {
        return Some("prints no modes");
    }
    if choose.max == 0 || choose.min > choose.max {
        return Some("chooses a count of modes that no cast can meet");
    }
    if !can_repeat && usize::from(choose.min) > modes.len() {
        return Some("chooses more modes than it prints");
    }
    if can_repeat && choose.max > 8 {
        return Some("repeats more modes than bounded selection allows");
    }
    let worth = modes.iter().filter(|m| m.pawprints != 0).count();
    if worth != 0
        && (!can_repeat || worth != modes.len() || modes.iter().any(|m| m.pawprints > choose.max))
    {
        return Some("counts pawprints and cannot choose by them");
    }
    if choose.is_one() && !can_repeat {
        return modes
            .iter()
            .any(|m| m.additional_cost.is_some() && m.cost_override.is_some())
            .then_some("replaces the card's cost in a mode that also adds one of its own");
    }
    if modes.len() > 8 {
        return Some("prints more modes than a set of them can hold");
    }
    if modes.iter().any(|m| m.cost_override.is_some()) {
        return Some("replaces the card's cost in one of several modes");
    }
    let max_clauses = if can_repeat {
        let per_mode = modes
            .iter()
            .map(|m| usize::from(m.targets.is_some()) + usize::from(m.second_targets.is_some()))
            .max()
            .unwrap_or(0);
        usize::from(choose.max).saturating_mul(per_mode)
    } else {
        modes
            .iter()
            .map(|m| usize::from(m.targets.is_some()) + usize::from(m.second_targets.is_some()))
            .sum()
    };
    if max_clauses > 16 {
        return Some("prints more than sixteen target clauses across its modes");
    }
    None
}

/// Whether an effect can happen to a chosen permanent without stopping to
/// ask anything. Fail-closed, like [`cannot_move_the_source`]: an effect
/// is here once someone has read that it resolves without a question.
pub(super) const fn asks_nothing(effect: &Effect) -> bool {
    matches!(effect, Effect::CreateContinuousEffect { .. })
}

/// Why an effect list's "choose a permanent you control, then …" could lose
/// its choice, or [`None`] when it cannot.
///
/// `Effect::ChooseYoursThen` runs `then` as a nested list with the chosen
/// permanent as its object. A nested list that stops for a question hands
/// the rest of itself back to the list around it, which never knew what
/// was chosen, so `then` holds only effects that ask nothing
/// ([`asks_nothing`]) — and at least one, or nothing happens to what was
/// chosen.
pub(super) fn chosen_then_fault(effects: &'static [Effect]) -> Option<&'static str> {
    let (mut fault, mut seen) = (None, 0_usize);
    Effect::walk(effects, &mut seen, &mut |effect| {
        if let Effect::ChooseYoursThen { then, .. } = effect {
            if then.is_empty() {
                fault = Some("chooses a permanent and does nothing to it");
            } else if !then.iter().all(asks_nothing) {
                fault = Some("does something to the chosen permanent that could stop to ask");
            }
        }
    });
    fault
}

/// Why the answers to an effect list's "each player may …" could be lost, or
/// [`None`] when they cannot.
///
/// `Effect::AskPlayers` hands who said yes to the `Effect::CaptureAffected`
/// around it. Outside one nobody is remembered, and the yes of every player
/// does nothing.
pub(super) fn asked_players_fault(effects: &'static [Effect]) -> Option<&'static str> {
    let asks = |effect: &Effect| matches!(effect, Effect::AskPlayers { .. });
    let (mut asked, mut kept, mut seen) = (0_usize, 0_usize, 0_usize);
    Effect::walk(effects, &mut seen, &mut |effect| {
        asked += usize::from(asks(effect));
        if let Effect::CaptureAffected { first, then } = effect
            && !then.is_empty()
        {
            kept += first.iter().filter(|effect| asks(effect)).count();
        }
    });
    (asked != kept).then_some("asks each player and forgets who said yes")
}

/// How many reflexive triggers an effect list writes, at any depth.
pub(super) fn reflexives_in(effects: &'static [Effect]) -> usize {
    let (mut found, mut seen) = (0_usize, 0_usize);
    Effect::walk(effects, &mut seen, &mut |effect| {
        if matches!(effect, Effect::Reflexive { .. }) {
            found += 1;
        }
    });
    found
}

/// Whether an op before the action could move the reflexive ability's
/// source.
///
/// The engine counts **any** departure of the source by effect after the
/// resolution's marker as the action (`resolve::reflexive`). That count is
/// exact only while nothing else in the list can move the source, so this
/// list is fail-closed: an op is allowed only after someone has read it and
/// named it. A card that needs another op here extends the list on purpose.
pub(super) const fn cannot_move_the_source(effect: &Effect) -> bool {
    matches!(effect, Effect::Mill { .. })
}

/// Why an effect list's reflexive trigger could not fire the way its card
/// prints it, or [`None`] when the list writes none or writes it correctly.
///
/// "When you do" names the action printed directly before it, and the
/// engine reads that action back out of what the resolution has done. The
/// shape is therefore one shape: an allowed prefix, the action, and the
/// reflexive trigger as the last op of a list that resolves off the stack.
/// Every other placement is an ability the engine would read wrongly.
/// - Anything after the reflexive would run while the reflexive is still
///   held in the state, which is supposed to be empty whenever a question
///   is out.
/// - An op between the action and the reflexive could move the source a
///   second way.
/// - A reflexive nested in a carrier or in another reflexive is
///   one the placement rule no longer describes.
/// - A mana ability has no resolution to read back through (CR 605.3b).
pub(super) fn reflexive_fault_in(
    effects: &'static [Effect],
    on_the_stack: bool,
) -> Option<&'static str> {
    let found = reflexives_in(effects);
    if found == 0 {
        return None;
    }
    if !on_the_stack {
        return Some(
            "writes a reflexive trigger in a mana ability, which never resolves off the stack",
        );
    }
    let Some((Effect::Reflexive { when, .. }, before)) = effects.split_last() else {
        return Some("writes a reflexive trigger that is not the last op of its ability");
    };
    if found > 1 {
        return Some("writes a reflexive trigger inside another one or inside a carrier");
    }
    let Some((action, prefix)) = before.split_last() else {
        return Some("writes a reflexive trigger with no action before it");
    };
    match when {
        ReflexiveEvent::SacrificedThis => {
            if !matches!(
                action,
                Effect::SacrificeSelf
                    | Effect::MayDo {
                        effects: [Effect::SacrificeSelf]
                    }
            ) {
                return Some("waits for a sacrifice that is not the op directly before it");
            }
        }
        ReflexiveEvent::Sacrificed(_) => {
            if !matches!(
                action,
                Effect::SacrificeFilter { .. }
                    | Effect::MayDo {
                        effects: [Effect::SacrificeFilter { .. }]
                    }
            ) {
                return Some("waits for a sacrifice that is not the op directly before it");
            }
        }
        ReflexiveEvent::SacrificedGrantor => {
            if !matches!(
                action,
                Effect::SacrificeGrantor
                    | Effect::MayDo {
                        effects: [Effect::SacrificeGrantor]
                    }
            ) {
                return Some("waits for a grantor sacrifice that is not the op directly before it");
            }
        }
        ReflexiveEvent::Exiled(_) => {
            if !matches!(action, Effect::ExileTargetsWithSource) {
                return Some("waits for an exile that is not the op directly before it");
            }
        }
        ReflexiveEvent::ExiledThis => {
            if !matches!(
                action,
                Effect::ExileSource
                    | Effect::MayDo {
                        effects: [Effect::ExileSource]
                    }
            ) {
                return Some("waits for an exile that is not the op directly before it");
            }
        }
        ReflexiveEvent::ExertedThis => {
            if !matches!(
                action,
                Effect::ExertSource
                    | Effect::MayDo {
                        effects: [Effect::ExertSource]
                    }
                    // "If this creature hasn't been exerted this turn, you may
                    // exert it": the other branch does nothing at all.
                    | Effect::IfCondition {
                        then: [],
                        otherwise: [Effect::MayDo {
                            effects: [Effect::ExertSource]
                        }],
                        ..
                    }
            ) {
                return Some("waits for an exert that is not the op directly before it");
            }
        }
    }
    if !prefix.iter().all(cannot_move_the_source) {
        return Some("lets an op that could move the source stand before the action");
    }
    None
}

/// The `(flag, cost, effects)` of an activated ability a modifier **grants**.
///
/// [`None`] for every other modifier, so a caller may hand it whatever a
/// walk turned up without asking twice.
pub(super) fn as_granted_activated(
    modifier: &Modifier,
) -> Option<(bool, crate::dsl::Cost, &'static [Effect])> {
    match modifier {
        Modifier::GrantActivated {
            cost,
            effects,
            mana_ability,
            ..
        } => Some((*mana_ability, *cost, effects)),
        _ => None,
    }
}

/// Whether an activated ability's `mana_ability` flag disagrees with what
/// the ability actually does (CR 605.1), and how.
///
/// `None` for an ability that is honest, and for every ability the rule has
/// nothing to say about — a spell, a trigger, a loyalty ability, which
/// CR 605.1a excludes by name and which never reaches the match below.
///
/// The rule is read the way it is written: an activated ability is a mana
/// ability if it **could** add mana, does not require a target, and is not
/// a loyalty ability, and its own cost/effect cannot move library cards.
/// Damage/life riders are permitted; Chromatic Sphere's draw is not.
pub(super) fn mana_ability_fault(ability: &AbilityDef) -> Option<&'static str> {
    match ability {
        AbilityDef::ModalActivated {
            cost,
            modes,
            mana_ability,
            ..
        } => {
            let actual = crate::dsl::mana_rule::modal_activated_mana_ability(cost, modes);
            (*mana_ability != actual)
                .then_some("modal activation's mana flag disagrees with its modes (CR 605.1a)")
        }
        AbilityDef::Activated {
            cost,
            mana_ability,
            effects,
            targets,
            second_targets,
            ..
        }
        | AbilityDef::ActivatedConditional {
            cost,
            mana_ability,
            effects,
            targets,
            second_targets,
            ..
        } => mana_ability_fault_of(
            *mana_ability,
            cost,
            effects,
            targets
                .map(|req| req.spec)
                .or(second_targets.map(|req| req.spec)),
        ),
        _ => None,
    }
}

/// Printed and granted abilities obey the same current CR 605.1a criteria.
pub(super) fn mana_ability_fault_of(
    claimed: bool,
    cost: &crate::dsl::Cost,
    effects: &'static [Effect],
    target: Option<TargetSpec>,
) -> Option<&'static str> {
    let makes_any = crate::dsl::mana_rule::could_add_mana(effects);
    if claimed && !makes_any {
        return Some("claims a mana ability that makes no mana");
    }
    if claimed && target.is_some() {
        return Some("claims a mana ability that targets (CR 605.1a)");
    }
    let actual = crate::dsl::mana_rule::activated_mana_ability(cost, effects, target.is_some());
    if claimed && !actual {
        return Some("claims a mana ability whose cost or effect moves a library card (CR 605.1a)");
    }
    if !claimed && actual {
        return Some("meets CR 605.1a but is not marked a mana ability");
    }
    None
}

/// What a triggered ability that chooses several modes may not be: the
/// engine asks for at most three instances of "target" as it goes on the
/// stack (`baylee_engine::trigger_modes`), each mode for one, so a set of
/// modes with more would go on without the rest.
pub(super) fn several_modes_fault(ability: &AbilityDef) -> Option<&'static str> {
    let (modes, choose) = ability.several_trigger_modes()?;
    if modes.iter().any(|mode| mode.second_targets.is_some()) {
        return Some("a mode with two instances of \"target\"");
    }
    let most = match choose.max {
        crate::dsl::Amount::Fixed(most) => usize::try_from(most).unwrap_or(usize::MAX),
        _ => usize::MAX,
    };
    let targeting = modes.iter().filter(|mode| mode.targets.is_some()).count();
    (targeting.min(most) > 3).then_some("more than three targeting modes at once")
}

/// Whether every ability that only another one makes trigger stands after
/// that one, and `Effect::ReflexiveAbility` before such an ability: the
/// place in the list is all that connects them.
pub(super) fn reflexive_ability_fault(abilities: &'static [AbilityDef]) -> Option<&'static str> {
    let mut made = false;
    for ability in abilities {
        if ability.is_reflexive() != made {
            return Some(if made {
                "a reflexive ability that is not there"
            } else {
                "a reflexive ability nothing makes trigger"
            });
        }
        made = false;
        for (body, ..) in resolving_lists(ability) {
            Effect::walk(body, &mut 0, &mut |effect| {
                made |= matches!(effect, Effect::ReflexiveAbility { .. });
            });
        }
    }
    made.then_some("a reflexive ability that is not there")
}
