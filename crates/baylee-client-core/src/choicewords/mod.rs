//! Words for the options of a choice that is not a printed list of modes:
//! one made while something resolves ("your choice of flying or haste",
//! CR 608.2d) and one made as a permanent enters (CR 614.12).
//!
//! The engine asks both as it asks for a modal spell's mode, a list of
//! numbers about one object (`Pending::ChooseCastMode`), and a card prints no
//! sentence per number. A chooser with nothing else to say drew "Mode 1" and
//! "Mode 2". What each number does is in the card's definition, so the words
//! come from there, in the player's language and in English alike. The words
//! the card prints for an option are part of a longer sentence and lie
//! without it: Urborg "loses first strike or swampwalk", and "first strike"
//! alone reads as the gift of it.
//!
//! The client's chooser and the language-model seat's menu read this one
//! function, so a player and a model are told the same.

mod asked;
#[cfg(any(test, feature = "test-support"))]
pub mod pool;
mod sides;
mod words;

use baylee_cards::lines::face_modes;
use baylee_cards_dsl::{AbilityDef, Effect};
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId};
use baylee_engine::choice::{CastModeDesc, CastModeKind};
use baylee_engine::engine::DecisionNote;
use baylee_view::{PlayerView, RulesFace, StackItem};

use crate::i18n::Lang;
use asked::Options;

/// The words of every option of the choice `object` asks for, in the order of
/// `options`; `None` where the question is no such choice (a modal spell's
/// mode, a cost) or nothing says which it is.
///
/// `note` is what came with the question ([`DecisionNote`]): it says whether
/// something resolving asks, and which printed ability that is. Without it an
/// object that could as well be announcing a printed mode stays unread,
/// because a wrong word is worse than a number.
#[must_use]
pub fn option_words(
    lang: Lang,
    view: &PlayerView,
    object: ObjectId,
    options: &[CastModeDesc],
    note: Option<&DecisionNote>,
) -> Option<Vec<String>> {
    let offered: Vec<usize> = options
        .iter()
        .map(|option| match option.kind {
            CastModeKind::Mode(i) => Some(i),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let resolving = note.filter(|note| note.done.is_some());
    let holder = holder(view, object);
    let announces = |(card, face)| {
        let modes = printed_modes(card, face);
        offered.iter().all(|i| *i < modes)
    };
    // A permanent spell announces no mode: what it asks on the stack is what it
    // enters as, whatever modes an ability of the permanent prints.
    let enters = |(card, face)| {
        !entering(card, face).is_empty()
            && view
                .stack
                .iter()
                .any(|item| item.id == object && item.stack_item == Some(StackItem::Spell))
    };
    if resolving.is_none() && holder.is_some_and(|it| announces(it) && !enters(it)) {
        return None;
    }
    let one_reading = |choices: Vec<Options>| {
        let mut readings = choices
            .iter()
            .filter_map(|choice| choice.words(lang, &offered, Some(view)));
        let first = readings.next()?;
        readings.all(|other| other == first).then_some(first)
    };
    // An ability that brings its own source back asks what the source enters
    // as, so what enters is read after what resolves. A spell and a card put
    // onto the battlefield by something else have only their own face.
    let asking = resolving
        .filter(|note| note.source == Some(object))
        .and_then(named_ability)
        .or_else(|| topmost_ability(view, object));
    let entering = match asking {
        Some(asked) => {
            if let Some(words) = one_reading(asked) {
                return Some(words);
            }
            let (card, face) = holder?;
            entering(card, face)
        }
        None => holder.map(|(card, face)| whole_face(card, face))?,
    };
    one_reading(entering)
}

/// How many modes the front modal ability of `card`'s face prints.
fn printed_modes(card: CardIndex, face: usize) -> usize {
    baylee_cards::by_index(card).map_or(0, |def| face_modes(def.abilities_for_face(face)).len())
}

/// The card and face whose text `object` has: a copy's is the card it copied.
fn holder(view: &PlayerView, object: ObjectId) -> Option<(CardIndex, usize)> {
    let shown = view.object(object);
    if let Some(rules) = shown.and_then(|object| object.rules) {
        return Some((rules.card, usize::from(rules.face)));
    }
    let card = crate::decision::known_cards(view)
        .find(|card| card.id == object)
        .map(|card| card.card)
        .or_else(|| shown.and_then(|object| object.card))?;
    Some((card.index, usize::from(card.face)))
}

/// What `card`'s face asks for as it enters.
fn entering(card: CardIndex, face: usize) -> Vec<Options> {
    baylee_cards::by_index(card)
        .and_then(|def| def.faces.get(face))
        .map_or_else(Vec::new, asked::as_it_enters)
}

/// Everything `card`'s face asks for, as it enters and as it resolves.
fn whole_face(card: CardIndex, face: usize) -> Vec<Options> {
    let mut choices = entering(card, face);
    if let Some(def) = baylee_cards::by_index(card) {
        for ability in def.abilities_for_face(face) {
            choices.extend(asked::as_it_resolves(ability));
        }
    }
    choices
}

/// The ability at `index` of `token`'s printed list.
fn listed_by_token(token: u16, index: u32) -> Option<&'static AbilityDef> {
    baylee_cards::tokens::by_token_id(token)?
        .abilities
        .get(usize::try_from(index).ok()?)
}

/// What the ability at `index` of `token`'s printed list asks.
fn token_ability(token: u16, index: u32) -> Option<Vec<Options>> {
    listed_by_token(token, index).map(asked::as_it_resolves)
}

/// What the ability `note` names asks: the one that is resolving, by the
/// place it is printed at. A grant is named by the card that grants it.
fn named_ability(note: &DecisionNote) -> Option<Vec<Options>> {
    if let Some(token) = note.token {
        return token_ability(token, note.ability?);
    }
    let (card, face) = note.printed?;
    let face = usize::from(face);
    let Some(index) = note.ability else {
        return Some(whole_face(card, face));
    };
    baylee_cards::by_index(card)?
        .abilities_for_face(face)
        .get(usize::try_from(index).ok()?)
        .map(asked::as_it_resolves)
}

/// The one ability a stack row names by its handle. A grant is read off the
/// face that grants it, which the row names beside the holder's handle, and
/// so is a handle that counts another list than one face's (a Room's,
/// CR 709.5): both are `None`, and only the face is known.
fn exactly(ability: Option<AbilityRef>, printed: RulesFace) -> Option<&'static AbilityDef> {
    let named = ability.filter(|named| named.is_listed_ability() && named.card == printed.card)?;
    baylee_cards::by_index(printed.card)
        .filter(|def| !def.has_shared_type_line())?
        .abilities_for_face(usize::from(printed.face))
        .get(usize::try_from(named.index).ok()?)
}

/// Every instruction that what is on top of the stack may carry out. That is
/// what is resolving, and what a question asked now is about: a spell and an
/// ability stay on the stack while they resolve (CR 608.2n), and nothing
/// resolves but the topmost (CR 608.1).
pub(crate) fn topmost_instructions(view: &PlayerView) -> Vec<&'static Effect> {
    topmost(view)
        .into_iter()
        .flat_map(asked::each_instruction)
        .collect()
}

/// The ability on top of the stack, or the spell as the ability it is; more
/// than one where the row does not say which of its card it is.
fn topmost(view: &PlayerView) -> Vec<&'static AbilityDef> {
    let of_face = |(card, face): (CardIndex, usize)| {
        baylee_cards::by_index(card)
            .into_iter()
            .flat_map(move |def| def.abilities_for_face(face))
    };
    let Some(row) = view.stack.last() else {
        return Vec::new();
    };
    match &row.stack_item {
        Some(StackItem::Ability {
            token: Some(named), ..
        }) => listed_by_token(named.token, named.index)
            .into_iter()
            .collect(),
        Some(StackItem::Ability {
            ability,
            rules: Some(printed),
            ..
        }) => exactly(*ability, *printed).map_or_else(
            || of_face((printed.card, usize::from(printed.face))).collect(),
            |ability| vec![ability],
        ),
        Some(StackItem::Spell) => holder(view, row.id)
            .into_iter()
            .flat_map(of_face)
            .filter(|ability| {
                matches!(
                    ability,
                    AbilityDef::Spell { .. } | AbilityDef::ModalSpell { .. }
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// What the ability on top of the stack asks, when `object` is its source
/// ([`topmost_instructions`] says why that one).
fn topmost_ability(view: &PlayerView, object: ObjectId) -> Option<Vec<Options>> {
    let Some(StackItem::Ability {
        source,
        ability,
        rules,
        token,
        ..
    }) = &view.stack.last()?.stack_item
    else {
        return None;
    };
    if *source != object {
        return None;
    }
    if let Some(named) = token {
        return token_ability(named.token, named.index);
    }
    let printed = (*rules)?;
    Some(exactly(*ability, printed).map_or_else(
        || whole_face(printed.card, usize::from(printed.face)),
        asked::as_it_resolves,
    ))
}

#[cfg(test)]
mod tests;
