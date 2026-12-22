//! Words for the options of a choice that is not a printed list of modes:
//! one made while something resolves ("your choice of flying or haste",
//! CR 608.2d) and one made as a permanent enters (CR 614.12).
//!
//! The engine asks both as it asks for a modal spell's mode, a list of
//! numbers about one object (`Pending::ChooseCastMode`), and a card prints no
//! sentence per number. A chooser with nothing else to say drew "Mode 1" and
//! "Mode 2". What each number does is in the card's definition, so the words
//! come from there, in the player's language; where the card's own words are
//! known (`baylee_cards::lines`), English reads those.
//!
//! The client's chooser and the language-model seat's menu read this one
//! function, so a player and a model are told the same.

mod asked;
mod words;

use baylee_cards::lines::{face_modes, inline_mode_words};
use baylee_core::ids::{CardIndex, ObjectId};
use baylee_engine::choice::{CastModeDesc, CastModeKind};
use baylee_view::{PlayerView, StackItem};

use crate::i18n::Lang;
use asked::Options;

/// What one card's face or one ability asks, and which printed face that is.
struct Asking {
    face: Option<(CardIndex, usize)>,
    choices: Vec<Options>,
}

/// The words of every option of the choice `object` asks for, in the order of
/// `options`; `None` where the question is no such choice (a modal spell's
/// mode, a cost) or the view does not say which.
///
/// `resolving` is what the asker knows of the moment beyond the view: that
/// something resolving asks (`DecisionNote::done`). Without it an object that
/// could as well be announcing a printed mode stays unread, because a wrong
/// word is worse than a number.
#[must_use]
pub fn option_words(
    lang: Lang,
    view: &PlayerView,
    object: ObjectId,
    options: &[CastModeDesc],
    resolving: bool,
) -> Option<Vec<String>> {
    let offered: Vec<usize> = options
        .iter()
        .map(|option| match option.kind {
            CastModeKind::Mode(i) => Some(i),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let holder = holder(view, object);
    let announces = |(card, face)| {
        let modes = printed_modes(card, face);
        offered.iter().all(|i| *i < modes)
    };
    if !resolving && holder.is_some_and(announces) {
        return None;
    }
    // An ability that brings its own source back asks what the source enters
    // as, so what enters is read after what resolves. A spell and a card put
    // onto the battlefield by something else have only their own face.
    let (resolves, enters) = match resolving_ability(view, object) {
        Some(ability) => (
            ability.words(lang, &offered),
            holder.map(|(card, face)| entering(card, face)),
        ),
        None => (None, holder.map(|(card, face)| whole_face(card, face))),
    };
    resolves.or_else(|| enters?.words(lang, &offered))
}

impl Asking {
    /// The options in words, when exactly one reading of `offered` is left.
    fn words(&self, lang: Lang, offered: &[usize]) -> Option<Vec<String>> {
        let mut readings = self
            .choices
            .iter()
            .filter_map(|choice| choice.words(lang, offered));
        let first = readings.next()?;
        if !readings.all(|other| other == first) {
            return None;
        }
        Some(self.printed(lang, offered).unwrap_or(first))
    }

    /// The card's own words, which are English and checked against its
    /// sentence. Another language is better served by its own words for the
    /// effect than by an English fragment.
    fn printed(&self, lang: Lang, offered: &[usize]) -> Option<Vec<String>> {
        let (card, face) = self.face.filter(|_| lang == Lang::En)?;
        offered
            .iter()
            .map(|i| inline_mode_words(card, face, *i).map(str::to_owned))
            .collect()
    }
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
fn entering(card: CardIndex, face: usize) -> Asking {
    Asking {
        face: Some((card, face)),
        choices: baylee_cards::by_index(card)
            .and_then(|def| def.faces.get(face))
            .map_or_else(Vec::new, asked::as_it_enters),
    }
}

/// Everything `card`'s face asks for, as it enters and as it resolves.
fn whole_face(card: CardIndex, face: usize) -> Asking {
    let mut asking = entering(card, face);
    if let Some(def) = baylee_cards::by_index(card) {
        for ability in def.abilities_for_face(face) {
            asking.choices.extend(asked::as_it_resolves(ability));
        }
    }
    asking
}

/// What the ability on top of the stack asks, when `object` is its source:
/// an ability stays on the stack while it resolves (CR 608.2n), and nothing
/// resolves but the topmost (CR 608.1).
///
/// A grant is read off the face that grants it, which the row names beside
/// the holder's handle, and so is a handle that counts another list than one
/// face's (a Room's, CR 709.5).
fn resolving_ability(view: &PlayerView, object: ObjectId) -> Option<Asking> {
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
        let ability = baylee_cards::tokens::by_token_id(named.token)?
            .abilities
            .get(usize::try_from(named.index).ok()?)?;
        return Some(Asking {
            face: None,
            choices: asked::as_it_resolves(ability),
        });
    }
    let printed = (*rules)?;
    let (card, face) = (printed.card, usize::from(printed.face));
    let exact = ability
        .filter(|named| named.is_listed_ability() && named.card == card)
        .and_then(|named| {
            let def = baylee_cards::by_index(card).filter(|def| !def.has_shared_type_line())?;
            def.abilities_for_face(face)
                .get(usize::try_from(named.index).ok()?)
        });
    Some(match exact {
        Some(ability) => Asking {
            face: Some((card, face)),
            choices: asked::as_it_resolves(ability),
        },
        None => whole_face(card, face),
    })
}

#[cfg(test)]
mod tests;
