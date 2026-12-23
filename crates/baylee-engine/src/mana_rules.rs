//! Shared activation life prices and actual mana-type replacements.
use crate::{effects, object::GameObject, state::GameState};
use baylee_cards_dsl::{Modifier, TappedProduction};
use baylee_core::{ids::ObjectId, mana::ManaColor};
use std::collections::BTreeSet;

pub(crate) fn life_price(state: &GameState, source: ObjectId) -> u32 {
    if !state.effects.may_tax_mana_life() {
        return 0;
    }
    let Some(object) = state.object(source) else {
        return 0;
    };
    state
        .effects
        .iter()
        .filter_map(|effect| {
            if let Modifier::ManaAbilitiesCostLife(amount) = effect.modifier
                && effects::applies_to(state, effect, object)
            {
                Some(amount)
            } else {
                None
            }
        })
        .fold(0, u32::saturating_add)
}

/// Caller establishes that this production is a tap-symbol mana activation.
///
/// `COMPAT(rules_revision 6)`: from it on [`produced`] answers, with every
/// effect once.
pub(crate) fn replace(state: &GameState, object: &GameObject, mut color: ManaColor) -> ManaColor {
    if !state.effects.may_replace_mana() {
        return color;
    }
    for effect in state.effects.iter() {
        if let Modifier::ReplaceTappedMana { from, to } =
            state.effect_text(effect).modifier(effect.modifier)
            && color == from
            && effects::applies_to(state, effect, object)
        {
            color = to;
        }
    }
    color
}

/// An amount of mana of each type, in [`ManaColor::index`]'s order.
pub type Mana = [u32; 6];

/// What one effect makes of a production.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Instead {
    /// Every type its own ("colorless mana instead of white mana").
    Types([ManaColor; 6]),
    Production(TappedProduction),
}

/// What is produced in the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settled {
    /// This, whatever the order of the effects.
    Mana(Mana),
    /// One of these amounts, by the order the player gives the effects.
    Choice(Vec<(ManaColor, u32)>),
}

/// The effects that change what `object` makes when it is tapped for mana.
fn effects_on(state: &GameState, object: &GameObject) -> Vec<Instead> {
    let mut found: Vec<(Option<ObjectId>, Instead)> = Vec::new();
    for effect in state.effects.iter() {
        match state.effect_text(effect).modifier(effect.modifier) {
            // One sentence of a card is an entry for each type it is about.
            Modifier::ReplaceTappedMana { from, to }
                if effects::applies_to(state, effect, object) =>
            {
                let types = found
                    .iter_mut()
                    .find_map(|(source, instead)| match instead {
                        Instead::Types(types) if *source == effect.source => Some(types),
                        _ => None,
                    });
                if let Some(types) = types {
                    types[from.index()] = to;
                } else {
                    let mut types = ManaColor::ALL;
                    types[from.index()] = to;
                    found.push((effect.source, Instead::Types(types)));
                }
            }
            Modifier::TappedManaInstead(production)
                if effects::applies_to(state, effect, object) =>
            {
                found.push((effect.source, Instead::Production(production)));
            }
            _ => {}
        }
    }
    found.into_iter().map(|(_, instead)| instead).collect()
}

/// Whether anything changes what `object` makes when it is tapped for mana.
pub(crate) fn applies(state: &GameState, object: &GameObject) -> bool {
    state.effects.may_replace_mana() && !effects_on(state, object).is_empty()
}

impl Instead {
    /// What it makes of `mana`, or nothing where it is not about it.
    fn of(self, mana: Mana) -> Vec<Mana> {
        let total = mana.iter().copied().fold(0, u32::saturating_add);
        let all = |color: ManaColor, amount: u32| {
            let mut mana = [0; 6];
            mana[color.index()] = amount;
            mana
        };
        if total == 0 {
            return Vec::new();
        }
        match self {
            Self::Types(types) => {
                let mut changed = [0_u32; 6];
                for color in ManaColor::ALL {
                    let of_type = &mut changed[types[color.index()].index()];
                    *of_type = of_type.saturating_add(mana[color.index()]);
                }
                let about = ManaColor::ALL
                    .into_iter()
                    .any(|color| mana[color.index()] > 0 && types[color.index()] != color);
                if about { vec![changed] } else { Vec::new() }
            }
            Self::Production(TappedProduction::One { color, at_least }) => {
                if total >= at_least {
                    vec![all(color, 1)]
                } else {
                    Vec::new()
                }
            }
            Self::Production(TappedProduction::Type(color)) => vec![all(color, total)],
            Self::Production(TappedProduction::ColorOfChoice) => ManaColor::ALL
                .into_iter()
                .filter(|color| *color != ManaColor::Colorless)
                .map(|color| all(color, total))
                .collect(),
            Self::Production(TappedProduction::Times(times)) => {
                vec![mana.map(|amount| amount.saturating_mul(times))]
            }
        }
    }
}

/// Every production `mana` can end as: each effect applies once, in any
/// order, for as long as it is about what is left to produce (CR 616.1e-f).
fn outcomes(effects: &[Instead], mana: Mana) -> Vec<Mana> {
    let effects = &effects[..effects.len().min(64)];
    let mut seen = BTreeSet::new();
    let mut ends = Vec::new();
    let mut open = vec![(0_u64, mana)];
    while let Some((applied, mana)) = open.pop() {
        if !seen.insert((applied, mana)) {
            continue;
        }
        let is_open = |at: usize| applied & (1 << at) == 0;
        let mut ended = true;
        for (at, effect) in effects.iter().enumerate() {
            // Of two alike, the first is as good as the second.
            let twin = (0..at).any(|before| is_open(before) && effects[before] == *effect);
            if !is_open(at) || twin {
                continue;
            }
            for next in effect.of(mana) {
                ended = false;
                open.push((applied | (1 << at), next));
            }
        }
        if ended && !ends.contains(&mana) {
            ends.push(mana);
        }
    }
    ends
}

/// What is produced where `object` is tapped for `mana`. The order that
/// makes more of the same type is taken without a question.
pub(crate) fn produced(state: &GameState, object: &GameObject, mana: Mana) -> Settled {
    settled(&outcomes(&effects_on(state, object), mana), mana)
}

/// [`produced`] for effects somebody else read off the board: a player's own
/// reading of what a tap will make.
#[must_use]
pub fn produced_by(effects: &[TappedProduction], mana: Mana) -> Settled {
    let effects: Vec<_> = effects.iter().copied().map(Instead::Production).collect();
    settled(&outcomes(&effects, mana), mana)
}

fn settled(ends: &[Mana], mana: Mana) -> Settled {
    let of_one_type = |mana: &Mana| {
        let mut types = ManaColor::ALL
            .into_iter()
            .filter(|color| mana[color.index()] > 0);
        let color = types.next()?;
        types.next().is_none().then(|| (color, mana[color.index()]))
    };
    let options: Option<Vec<_>> = ends.iter().map(of_one_type).collect();
    let options = most_of_each(options.unwrap_or_default());
    match (options.as_slice(), ends) {
        ([] | [_], [only]) => Settled::Mana(*only),
        ([(color, amount)], _) => {
            let mut mana = [0; 6];
            mana[color.index()] = *amount;
            Settled::Mana(mana)
        }
        // Several types at once, and more than one way there: only effects
        // about single types leave that, and two of those that disagree.
        ([], _) => Settled::Mana(ends.first().copied().unwrap_or(mana)),
        _ => Settled::Choice(options),
    }
}

/// The largest amount of each type, in the order of the types.
fn most_of_each(all: Vec<(ManaColor, u32)>) -> Vec<(ManaColor, u32)> {
    let mut most = [0; 6];
    for (color, amount) in all {
        let of_type: &mut u32 = &mut most[color.index()];
        *of_type = amount.max(*of_type);
    }
    ManaColor::ALL
        .into_iter()
        .map(|color| (color, most[color.index()]))
        .filter(|(_, amount)| *amount > 0)
        .collect()
}

/// What a land makes that its types let it tap for one mana of `colors`: the
/// types that can come of it and how much of each. The player who taps it
/// chooses among them before the cost, as among the types themselves.
///
/// `COMPAT(rules_revision 6)`: below it `colors`, whatever comes of them.
pub(crate) fn for_one(
    state: &GameState,
    source: ObjectId,
    colors: &[ManaColor],
) -> Vec<(ManaColor, u32)> {
    let effects = match state.object(source) {
        Some(object) if state.rules_revision >= 6 && state.effects.may_replace_mana() => {
            effects_on(state, object)
        }
        _ => Vec::new(),
    };
    if effects.is_empty() {
        return colors.iter().map(|color| (*color, 1)).collect();
    }
    let made = colors.iter().flat_map(|color| {
        let mut mana = [0; 6];
        mana[color.index()] = 1;
        match settled(&outcomes(&effects, mana), mana) {
            Settled::Choice(options) => options,
            Settled::Mana(mana) => ManaColor::ALL
                .into_iter()
                .map(|color| (color, mana[color.index()]))
                .collect(),
        }
    });
    most_of_each(made.collect())
}

/// What is deposited for the mana of `color` a land's types make it tap for,
/// where `color` is one of [`for_one`]'s.
pub(crate) fn of_intrinsic(
    state: &GameState,
    source: ObjectId,
    color: ManaColor,
) -> (ManaColor, u16) {
    let Some(object) = state.object(source) else {
        return (color, 1);
    };
    if state.rules_revision < 6 {
        return (replace(state, object, color), 1);
    }
    let types = crate::casting::intrinsic_mana_colors(state, source);
    let amount = for_one(state, source, &types)
        .into_iter()
        .find(|(made, _)| *made == color)
        .map_or(1, |(_, amount)| amount);
    (color, u16::try_from(amount).unwrap_or(u16::MAX))
}

/// Which types `object` could make when it is tapped for `amount` mana of
/// `types`, by any order of the effects (CR 106.7).
pub(crate) fn replace_types(state: &GameState, object: &GameObject, types: u8, amount: u32) -> u8 {
    if !state.effects.may_replace_mana() {
        return types;
    }
    let effects = if state.rules_revision >= 6 {
        effects_on(state, object)
    } else {
        Vec::new()
    };
    ManaColor::ALL
        .into_iter()
        .filter(|color| types & (1 << color.index()) != 0)
        .fold(0, |types, color| {
            if state.rules_revision < 6 {
                return types | (1 << replace(state, object, color).index());
            }
            let mut mana = [0; 6];
            mana[color.index()] = amount.max(1);
            let ends = outcomes(&effects, mana);
            let made = |color: &ManaColor| ends.iter().any(|mana| mana[color.index()] > 0);
            ManaColor::ALL
                .into_iter()
                .filter(made)
                .fold(types, |types, color| types | (1 << color.index()))
        })
}
