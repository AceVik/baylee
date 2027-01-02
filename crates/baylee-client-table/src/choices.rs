//! The choices a player answers by *position*, and what to call each row.
//!
//! Four of the engine's pending choices are not a click on the board, because
//! what they name is not on it: a colour, a seat, one of several ways to cast
//! a spell, and a creature type. The interaction model has always been able to
//! answer all four — `Interaction::choose_index` and
//! `Interaction::confirm` — and until now nothing in the client called
//! either, so a tapped Underground Sea asked "Choose a colour" and the prompt
//! bar drew that sentence with no buttons under it. The game stopped there
//! for good, the first time such a land was tapped for its mana.
//!
//! This module is the list. It is a sibling of [`crate::abilities`] and for
//! the same reason: the *label* is what needs to know about mana symbols and
//! card faces, which is knowledge `baylee-client-core` does not carry. A
//! seat's name is the one that came back — every line that talks about
//! another chair wants it, so it is [`baylee_client_core::i18n::seat_name`]
//! and this list asks for it like everybody else.
//!
//! [`Prompt`] is what it reads, not [`baylee_engine::choice::Pending`] — the
//! prompt already carries every option the engine offered, in the engine's
//! order. Each row retains that original index even when subtype labels are sorted.
//!
//! **A creature type is the awkward one.** [`Prompt::ChooseSubtype`] offers all
//! three hundred and fifty of them, and three hundred and fifty buttons is not
//! a chooser — so it is the one choice with a `filter` in front of it, and the
//! only one where a row's position in the returned list is *not* its answer.
//! That is what [`ChoiceOption::index`] is for. Cavern of Souls asks this
//! question as it *enters*, so a client that cannot answer it loses the game
//! on a land drop.
//!
//! **A card name is the same shape, larger.** [`Prompt::ChooseCardName`]
//! carries no list, because any card's name may be chosen (CR 201.4) and the
//! pool is the list: every card the deck builder has, which is what the
//! engine takes, since the two ship as one build (owner, 4.11.2026). So the
//! rows are every face of the pool, in one fixed order ([`card_name_at`]),
//! narrowed by the deck builder's own search ([`NameSearch`]), and a row's
//! index is its place in that order. The card and face go out through
//! [`pick`], which is the door every chooser press goes through.

use baylee_client_core::deckbuilder::PoolCard;
use baylee_client_core::i18n::{Lang, Phrase, seat_name};
use baylee_client_core::interaction::{Interaction, Prompt};
use baylee_client_core::manapip::{self, Pip};
use baylee_core::generated::subtypes;
use baylee_core::ids::{CardIndex, ObjectId, SubtypeId};
use baylee_core::mana::{ManaColor, ManaCost, ManaSymbol};
use baylee_view::GameStatic;

/// Where a row that names a card face looks that name up.
///
/// Two steps, and they live in two places: the object says which card and
/// which printing (the view), and the printing says what the face is called
/// in the player's own language (the catalog's text). Both are optional, and
/// each absence is honest rather than a failure — the view has not arrived
/// yet, the gateway serves no card text, or the caller is one of the two that
/// read only the *shape* of the list and never draw a label at all.
///
/// A face that cannot be named falls back to the phrase the row carried
/// before, which still says what kind of option it is.
#[derive(Clone, Copy, Default)]
pub struct FaceNames<'a> {
    /// The seat's view. Without it nothing can be named.
    pub view: Option<&'a baylee_view::PlayerView>,
    /// The catalog's text. Without it a name is the registry's English.
    pub texts: Option<&'a crate::cardtext::CardTexts>,
}

impl FaceNames<'_> {
    /// What face `face` of `object` is called.
    fn of(self, object: ObjectId, face: usize) -> Option<String> {
        crate::face::face_name(object, face, self.view?, self.texts)
    }
}

/// Which face a cast option is a fact about.
///
/// Zero, always, and it is a fact about `cast_wizard` rather than about
/// this list: the engine enumerates modes out of `abilities_for_face(0)`
/// and alternative costs out of `def.faces[0]`, so `Mode(i)` and
/// `Alternative(i)` count the *front* face's however the card is turned.
/// The two options that name a face carry their own index instead, which
/// is what `FaceNames::of` is given.
const CAST_FACE: usize = 0;

/// Which card `object` is, for a cast chooser.
///
/// It is in **hand** when it is a spell being cast, which is the one zone
/// `PlayerView::object` does not answer for, and on the battlefield (or
/// anywhere else the view shows it) when it is the source of a modal
/// trigger.
pub(crate) fn cast_card(names: FaceNames<'_>, object: ObjectId) -> Option<CardIndex> {
    let view = names.view?;
    if let Some(rules) = view.object(object).and_then(|object| object.rules) {
        return Some(rules.card);
    }
    baylee_client_core::decision::known_cards(view)
        .find(|c| c.id == object)
        .map(|c| c.card)
        .or_else(|| view.object(object).and_then(|o| o.card))
        .map(|card| card.index)
}

/// What a cast costs besides its mana when `cost` is a teamwork cost.
fn teamwork_row(lang: Lang, cost: Option<baylee_cards_dsl::Cost>) -> Option<String> {
    let total = cost?.teamwork()?;
    Some(Phrase::TapWithPower.fill(lang, &[&total.to_string()]))
}

/// One printed sentence of the card `object` is, in the player's own
/// language — the label a row of the cast chooser wants.
///
/// The same steps a stack entry's sentence is drawn through, and two of
/// them may honestly come up empty: the generated table has to know which
/// sentence a mode or an alternative cost is
/// ([`baylee_cards::lines::mode_line`] and its twin), and the card has to be
/// findable — it is in **hand**, which is the one zone `PlayerView::object`
/// does not answer for. A caller then draws the row's cost and no words.
/// The words themselves never come up empty: they
/// are [`crate::cardtext::sentence`]'s, the player's language when its text
/// pairs and the card's English Oracle when it does not or has not arrived.
///
/// Reminder text is dropped. It is the card explaining itself, which is
/// worth a whole line on a card and is not what a button says: evoke's
/// bracketed half alone is longer than the prompt bar.
///
/// `line` is the lookup rather than a flag because the two are the same
/// function twice — a face's modes and its alternative costs are two lists
/// and one shape, exactly as `Mode(i)` and `Alternative(i)` are.
fn printed_sentence(
    names: FaceNames<'_>,
    object: ObjectId,
    line: fn(CardIndex, usize, usize) -> Option<baylee_cards::lines::AbilityLine>,
    at: usize,
) -> Option<String> {
    card_sentence(names.texts, cast_card(names, object)?, line, at)
}

/// [`printed_sentence`] for a card already known: one printed sentence of
/// `card`'s front face, as a row or a log line says it.
fn card_sentence(
    texts: Option<&crate::cardtext::CardTexts>,
    card: CardIndex,
    line: fn(CardIndex, usize, usize) -> Option<baylee_cards::lines::AbilityLine>,
    at: usize,
) -> Option<String> {
    face_sentence(texts, card, CAST_FACE, line, at)
}

/// [`card_sentence`] for the sentences printed on face `face`.
fn face_sentence(
    texts: Option<&crate::cardtext::CardTexts>,
    card: CardIndex,
    face: usize,
    line: fn(CardIndex, usize, usize) -> Option<baylee_cards::lines::AbilityLine>,
    at: usize,
) -> Option<String> {
    let found = line(card, face, at)?;
    let printed = baylee_view::StackText {
        face: u8::try_from(face).ok()?,
        line: found.line,
        of: found.of,
    };
    let blocks = crate::cardtext::sentence(texts, card, printed)?;
    // The bullet a modal card lists its modes under is the list's mark and
    // not the mode's words — the row is already one of several.
    //
    // Four marks, because a printing chooses its own and this is read off
    // the catalog rather than off Scryfall's English: `•` in English,
    // Portuguese and Chinese (which leaves no space after it), `*` in
    // German, French, Spanish and Italian, and `・` in Japanese. The index
    // is computed against the English text and is unaffected; only what the
    // row draws is.
    let said = crate::cardtext::join_rules(&blocks);
    let said = without_pawprints(without_spree_cost(
        said.trim_start_matches(['\u{2022}', '*', '\u{30fb}', ' '])
            .trim(),
    ));
    (!said.is_empty()).then(|| said.to_string())
}

/// A spree mode's words without the plus sign and the mode's own cost in
/// front of them: "+ {1} — Destroy all creatures." is drawn "Destroy all
/// creatures.", because the row draws beside it what the whole set of modes
/// costs, and the mode's share of that is not what the player pays.
///
/// Anything that does not have the whole shape — the sign, one or more
/// symbols, a dash — is returned as it was.
fn without_spree_cost(said: &str) -> &str {
    let Some(rest) = said.strip_prefix('+') else {
        return said;
    };
    let mut rest = rest.trim_start();
    let mut symbols = 0;
    while let Some(after) = rest.strip_prefix('{') {
        let Some(end) = after.find('}') else {
            return said;
        };
        rest = &after[end + 1..];
        symbols += 1;
    }
    let rest = rest.trim_start();
    match rest.strip_prefix(['\u{2014}', '\u{2013}', '-']) {
        Some(words) if symbols > 0 => words.trim_start(),
        _ => said,
    }
}

/// A mode's words without the pawprints it is worth ("{P}{P} — Draw a card.",
/// CR 700.2i): a row is a whole choice of modes, and only choices that fit
/// are rows.
fn without_pawprints(said: &str) -> &str {
    let words = said.trim_start_matches("{P}").trim_start();
    match words.strip_prefix(['\u{2014}', '\u{2013}', '-']) {
        Some(words) if said.starts_with("{P}") => words.trim_start(),
        _ => said,
    }
}

/// What one mode of a modal card says: its printed sentence, the card's own
/// words for a choice made inside one sentence, for the mode that declines
/// "choose up to one" that it is none of them, and failing all its number.
pub(crate) fn mode_label(lang: Lang, object: ObjectId, names: FaceNames<'_>, i: usize) -> String {
    face_mode_label(lang, object, names, CAST_FACE, i)
}

/// [`mode_label`] for the modes printed on face `face`: the "choose one or
/// more" sheet's, whose spell may be a back face's (`crate::modesheet`).
pub(crate) fn face_mode_label(
    lang: Lang,
    object: ObjectId,
    names: FaceNames<'_>,
    face: usize,
    i: usize,
) -> String {
    // One-based in the fallback, because the printed card numbers its
    // modes from one and a player reads the card, not the index.
    let card = cast_card(names, object);
    card.and_then(|card| face_mode_words(names.texts, card, face, i))
        .unwrap_or_else(|| {
            baylee_client_core::unprinted_mode::unprinted_mode(
                lang,
                card.map(|card| (card, face)),
                i,
            )
        })
}

/// What mode `i` of `card` says: its printed sentence, else the card's own
/// words for a choice made inside one sentence; `None` where neither is
/// known. The cast chooser's rows and the game log's mode lines (#23) read
/// it alike.
pub fn mode_words(
    texts: Option<&crate::cardtext::CardTexts>,
    card: CardIndex,
    i: usize,
) -> Option<String> {
    face_mode_words(texts, card, CAST_FACE, i)
}

/// [`mode_words`] for the modes printed on face `face`.
fn face_mode_words(
    texts: Option<&crate::cardtext::CardTexts>,
    card: CardIndex,
    face: usize,
    i: usize,
) -> Option<String> {
    face_sentence(texts, card, face, baylee_cards::lines::mode_line, i)
        .or_else(|| baylee_cards::lines::inline_mode_words(card, face, i).map(str::to_string))
}

/// A non-interactive caption before a group of related choice rows.
#[derive(Clone, PartialEq, Debug)]
pub struct ChoiceHeading {
    /// The category and, for a permanent defender, its controller.
    pub label: String,
    /// A Font Awesome mark drawn beside the category.
    pub icon: char,
}

/// A symbol on a chooser row, optionally with a shorter visible label.
#[derive(Clone, PartialEq, Debug)]
pub struct ChoiceGlyph {
    /// Symbol in the UI's icon font.
    pub glyph: char,
    /// Short form set beside the symbol when the full action is a tooltip.
    pub caption: Option<String>,
}

/// One row of an indexed chooser.
#[derive(Clone, PartialEq, Debug)]
pub struct ChoiceOption {
    /// Which of the engine's options this row answers.
    ///
    /// The same as the row's position for every choice but a creature type,
    /// where a filter has hidden most of the list. Carrying it means the
    /// filter can never make a button send the wrong answer.
    pub index: usize,
    /// What the button says. Empty when the pip alone carries it, which is
    /// the colour chooser: a `{U}` disc says "blue" in every language there
    /// is, and the word beside it would only be the same claim twice.
    pub label: String,
    /// A mana symbol drawn before the label.
    pub pip: Option<Pip>,
    /// A cost drawn after the label, for the cast options that have one.
    pub cost: Option<ManaCost>,
    /// A caption attached to the first row of a visible group.
    pub heading: Option<ChoiceHeading>,
    /// What identifies the object or action at a glance.
    pub glyph: Option<ChoiceGlyph>,
    /// Already chosen: a target picked, the defender or attacker the
    /// declaration aims at, the seat a list is filtered to. Drawn taken, as
    /// a picked row is (the candle's wash and edge), never as words in the
    /// label: `[x] ` read as code beside a card's name.
    pub chosen: bool,
    /// Already committed in a combat draft: an attacker assigned to a
    /// defender or a blocker assigned to an attacker. Highlighted with a
    /// check mark and warm border so assigned creatures stand out at a glance.
    pub assigned: bool,
    /// The card a row of the name chooser names, whose preview hovering the
    /// row opens, as a card named in the log does.
    pub card: Option<baylee_view::CardIdentity>,
    /// A battlefield or target thumbnail. The full label remains available
    /// to assistive technology while the pointer opens the actual card.
    pub(crate) picture: Option<ChoicePicture>,
}

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct ChoicePicture {
    pub object: baylee_core::ids::ObjectId,
    pub copies: usize,
    pub detail: String,
    /// What the pick comes to, beside the marks, and whether it kills.
    pub outcome: Option<(String, bool)>,
}

impl ChoiceOption {
    /// A row that is only words.
    pub fn text(index: usize, label: String) -> Self {
        Self {
            index,
            label,
            pip: None,
            cost: None,
            heading: None,
            glyph: None,
            chosen: false,
            assigned: false,
            card: None,
            picture: None,
        }
    }

    /// The row, chosen or not.
    #[must_use]
    pub fn chosen(self, chosen: bool) -> Self {
        Self { chosen, ..self }
    }

    /// The row, assigned in combat or not.
    #[must_use]
    pub fn assigned(self, assigned: bool) -> Self {
        Self { assigned, ..self }
    }

    /// The row, with the caption of the group it opens.
    #[must_use]
    pub fn headed(self, heading: ChoiceHeading) -> Self {
        Self {
            heading: Some(heading),
            ..self
        }
    }

    /// Adds an icon and, optionally, a compact visible caption.
    #[must_use]
    pub fn marked(self, glyph: char, caption: Option<String>) -> Self {
        Self {
            glyph: Some(ChoiceGlyph { glyph, caption }),
            ..self
        }
    }

    /// Show this public object as an inspectable card.
    #[must_use]
    pub(crate) fn pictured(
        self,
        object: baylee_core::ids::ObjectId,
        copies: usize,
        detail: String,
    ) -> Self {
        Self {
            picture: Some(ChoicePicture {
                object,
                copies,
                detail,
                outcome: None,
            }),
            ..self
        }
    }

    /// The pictured card, with what picking it comes to.
    #[must_use]
    pub(crate) fn foretelling(mut self, outcome: Option<(String, bool)>) -> Self {
        if let Some(picture) = &mut self.picture {
            picture.outcome = outcome;
        }
        self
    }
}

/// One page of a list shown `size` rows at a time: the rows it holds and
/// where it stands among the pages. The one reading of a page every paged
/// chooser shares (targets, attack, block, damage), so an asked page past
/// the end clamps to the last one everywhere alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    /// The first row on it.
    pub start: usize,
    /// One past the last row on it.
    pub end: usize,
    /// Which page it is, counted from 0.
    pub index: usize,
    /// How many pages the list has; at least one.
    pub count: usize,
}

impl Page {
    /// Page `asked` of a list of `len` rows, `size` to a page.
    #[must_use]
    pub fn of(len: usize, asked: usize, size: usize) -> Self {
        let count = len.saturating_sub(1) / size + 1;
        let index = asked.min(count - 1);
        let start = index * size;
        Self {
            start,
            end: (start + size).min(len),
            index,
            count,
        }
    }

    /// Whether a page comes before it.
    #[must_use]
    pub const fn earlier(self) -> bool {
        self.index > 0
    }

    /// Whether a page comes after it.
    #[must_use]
    pub const fn later(self) -> bool {
        self.index + 1 < self.count
    }
}

/// The two page arrows under a paged list, each where there is a page to go
/// to, worded alike in every chooser (they were "←", "→" in two and words in
/// two others).
pub fn page_arrows(rows: &mut Vec<ChoiceOption>, lang: Lang, earlier: bool, later: bool) {
    if earlier {
        rows.push(ChoiceOption::text(
            baylee_client_core::targeting::PREVIOUS,
            Phrase::PageBack.text(lang).into(),
        ));
    }
    if later {
        rows.push(ChoiceOption::text(
            baylee_client_core::targeting::NEXT,
            Phrase::PageMore.text(lang).into(),
        ));
    }
}

/// How many creature types the chooser draws at once.
///
/// The engine offers every type there is, which is not a list anybody reads;
/// it is one they filter. Twelve is what the prompt bar holds, and the hint
/// line under the headline is what says so.
pub const SUBTYPE_ROWS: usize = 12;

/// The creature types matching `filter`, alphabetized in the client language.
///
/// A prefix match and not a substring one, because typing `el` to be offered
/// "Elf" and "Elemental" is the behaviour a player predicts; `Rebel` turning
/// up as well is not. A type the generated table has no name for still gets a
/// row — by its number, the same rule as a seat the statics do not describe —
/// because the alternative is an option the engine offered and nobody can
/// pick.
fn subtype_rows(options: &[SubtypeId], filter: &str, lang: Lang) -> Vec<ChoiceOption> {
    let needle = filter.trim().to_lowercase();
    let mut rows: Vec<_> = options
        .iter()
        .enumerate()
        .filter_map(|(i, id)| match subtypes::name(*id) {
            Some(name) => {
                let translated = baylee_client_core::type_names::name(name, lang);
                (translated.to_lowercase().starts_with(&needle)
                    || name.to_lowercase().starts_with(&needle))
                .then(|| ChoiceOption::text(i, translated.to_string()))
            }
            None => needle
                .is_empty()
                .then(|| ChoiceOption::text(i, format!("#{}", id.get()))),
        })
        .collect();
    rows.sort_by_cached_key(|row| (row.label.starts_with('#'), row.label.to_lowercase()));
    rows.truncate(SUBTYPE_ROWS);
    rows
}

/// The creature-type chooser's two lists (the owner, 08.10.2026, item 8):
/// the quick list — the offered types this seat's deck's creatures carry
/// most, each with its count ("Elf · 14") — and the full list under it,
/// alphabetical in the player's language, filtered by what is typed or, with
/// nothing typed, by the letter group `group` (`typechooser::GROUPS`).
///
/// The deck is the seat's own decklist where this client knows it
/// (`Duel::own_deck`), and otherwise the seat's own
/// cards the view has shown it — the hand, its permanents, its graveyard and
/// exile, its command zone: what a networked seat has seen of its deck. Only
/// offered types appear in either list, and every row answers with the
/// offer's own index.
#[must_use]
pub fn type_lists(
    options: &[SubtypeId],
    filter: &str,
    group: usize,
    lang: Lang,
    deck: &[CardIndex],
) -> (Vec<ChoiceOption>, Vec<ChoiceOption>) {
    use baylee_client_core::typechooser::{self, DeckCard};
    let shown = |id: SubtypeId| {
        subtypes::name(id).map(|english| {
            (
                baylee_client_core::type_names::name(english, lang).to_string(),
                english.to_string(),
            )
        })
    };
    let mut counted: Vec<(CardIndex, u32)> = Vec::new();
    for card in deck {
        match counted.iter_mut().find(|(c, _)| c == card) {
            Some((_, n)) => *n += 1,
            None => counted.push((*card, 1)),
        }
    }
    let cards: Vec<DeckCard<'static>> = counted
        .iter()
        .filter_map(|(index, copies)| {
            let def = baylee_cards::by_index(*index)?;
            let face = def.faces.first()?;
            Some(DeckCard {
                copies: *copies,
                creature: face.types.contains(baylee_core::types::TypeSet::CREATURE),
                changeling: def
                    .keywords
                    .contains(baylee_cards_dsl::KeywordSet::CHANGELING)
                    || face
                        .keywords
                        .contains(baylee_cards_dsl::KeywordSet::CHANGELING),
                subtypes: face.subtypes,
            })
        })
        .collect();
    // What is typed narrows the quick list too: the highlight then starts
    // on a type the player is spelling, not on the deck's favourite.
    let needle = filter.trim().to_lowercase();
    let quick = typechooser::quick(options, cards, |id| shown(id).map(|(name, _)| name))
        .into_iter()
        .filter(|row| {
            needle.is_empty()
                || row.name.to_lowercase().starts_with(&needle)
                || subtypes::name(options[row.index])
                    .is_some_and(|english| english.to_lowercase().starts_with(&needle))
        })
        .map(|row| ChoiceOption::text(row.index, format!("{} · {}", row.name, row.count)))
        .collect();
    let typed = !filter.trim().is_empty();
    let full = typechooser::full(options, filter, shown)
        .into_iter()
        .filter(|row| typed || typechooser::group_of(&row.name) == group)
        .take(TYPE_ROWS)
        .map(|row| ChoiceOption::text(row.index, row.name))
        .collect();
    (quick, full)
}

/// The most rows the full type list draws at once: a letter group's types
/// fit, and a filter narrows the rest.
pub const TYPE_ROWS: usize = 60;

/// The seat's own cards this client knows of, for the type chooser's quick
/// list: its decklist where it hosts the game, else what the view has shown
/// it of its own.
#[must_use]
pub fn own_cards(duel: &crate::Duel) -> Vec<CardIndex> {
    if !duel.own_deck.is_empty() {
        return duel.own_deck.clone();
    }
    let Some(view) = duel.view.as_ref() else {
        return Vec::new();
    };
    let me = view.seat;
    let mine = |o: &&baylee_view::PublicObject| o.owner == me;
    let at = me.get() as usize;
    view.hand
        .iter()
        .map(|h| h.card.index)
        .chain(
            view.battlefield
                .iter()
                .filter(mine)
                .chain(view.graveyards.get(at).into_iter().flatten())
                .chain(view.exile.get(at).into_iter().flatten().filter(mine))
                .chain(view.command.get(at).into_iter().flatten())
                .filter(|o| o.token.is_none())
                .filter_map(|o| o.card.map(|c| c.index)),
        )
        .collect()
}

/// The symbol for one colour of mana.
///
/// [`manapip::of_color`] takes a [`baylee_core::color::Color`], which has no
/// colourless arm; the engine's choice list is [`ManaColor`], which does. So
/// the mapping is spelled out here rather than half-converted.
fn colour_pip(color: ManaColor) -> Pip {
    manapip::pip(match color {
        ManaColor::White => ManaSymbol::White,
        ManaColor::Blue => ManaSymbol::Blue,
        ManaColor::Black => ManaSymbol::Black,
        ManaColor::Red => ManaSymbol::Red,
        ManaColor::Green => ManaSymbol::Green,
        ManaColor::Colorless => ManaSymbol::Colorless,
    })
}

/// Localizes only the exact entitled source snapshot, never a newer object.
fn source_label(
    lang: Lang,
    source: baylee_core::ids::DamageSourceRef,
    names: FaceNames<'_>,
    statics: Option<&GameStatic>,
) -> String {
    let Some(projected) = names
        .view
        .and_then(|view| view.damage_sources.iter().find(|s| s.source == source))
    else {
        return Phrase::SourceUnknown.text(lang).to_string();
    };
    let text = projected
        .rules
        .or_else(|| projected.card.map(Into::into))
        .zip(names.texts)
        .and_then(|(face, texts)| texts.face(face.card, face.face));
    let name = baylee_client_core::card_face::shown_name(&projected.name, text.as_ref());
    let localized;
    let name = if text.is_none() && projected.token.is_some() {
        localized = baylee_client_core::type_names::token_name(name, lang);
        localized.as_str()
    } else if text.is_none()
        && projected.card.is_none()
        && projected.rules.is_none()
        && let Some((index, face)) = crate::cardart::wearing(name)
        && let Some(card_text) = names.texts.and_then(|t| t.face(index, face))
        && !card_text.name.is_empty()
    {
        localized = card_text.name;
        localized.as_str()
    } else {
        name
    };
    let mut label = compact_source_label(lang, projected, name, statics);
    let context = source_stack_context(lang, projected, names, statics);
    if !context.is_empty() {
        label.push('\n');
        label.push_str(&context);
    }
    label
}

/// The chooser gives identity and incarnation; concrete stack targets follow below.
fn compact_source_label(
    lang: Lang,
    source: &baylee_view::DamageSourceView,
    name: &str,
    statics: Option<&GameStatic>,
) -> String {
    let name = if source.card.is_none() && source.rules.is_none() && source.token.is_none() {
        match name {
            "Unknown source" => Phrase::SourceUnknown.text(lang),
            "Face-down" => Phrase::SourceFaceDown.text(lang),
            other => other,
        }
    } else {
        name
    };
    let identity = match (source.power, source.toughness) {
        (Some(power), Some(toughness)) => format!("{name} ({power}/{toughness})"),
        _ => name.to_string(),
    };
    let age = if source.is_current {
        Phrase::SourceCurrent.text(lang).to_string()
    } else {
        format!(
            "{} {}",
            Phrase::SourceHistorical.text(lang),
            source.source.version
        )
    };
    format!(
        "{identity} · {} · {age}",
        seat_name(lang, statics, source.controller)
    )
}

/// Names an exact public target without falling back to a newer object identity.
pub fn target_label(
    lang: Lang,
    target: baylee_view::TargetRef,
    names: FaceNames<'_>,
    statics: Option<&GameStatic>,
) -> String {
    let source = match target {
        baylee_view::TargetRef::Object(source) => source,
        baylee_view::TargetRef::Player(player) => return seat_name(lang, statics, player),
    };
    let Some(projected) = names.view.and_then(|view| view.target_object(source)) else {
        return Phrase::PreviousTarget.text(lang).to_string();
    };
    let text = projected
        .rules
        .or_else(|| projected.card.map(Into::into))
        .zip(names.texts)
        .and_then(|(face, texts)| texts.face(face.card, face.face));
    let name = baylee_client_core::card_face::shown_name(&projected.name, text.as_ref());
    let localized;
    let name = if text.is_none() && projected.token.is_some() {
        localized = baylee_client_core::type_names::token_name(name, lang);
        localized.as_str()
    } else if projected.card.is_none() && projected.rules.is_none() && projected.token.is_none() {
        match name {
            "Unknown source" => Phrase::SourceUnknown.text(lang),
            "Face-down" => Phrase::SourceFaceDown.text(lang),
            other => {
                if let Some((index, face)) = crate::cardart::wearing(other)
                    && let Some(card_text) = names.texts.and_then(|t| t.face(index, face))
                    && !card_text.name.is_empty()
                {
                    localized = card_text.name;
                    localized.as_str()
                } else {
                    other
                }
            }
        }
    } else {
        name
    };
    if projected.is_current {
        name.to_string()
    } else {
        format!("{name} ({})", Phrase::TargetBeforeZoneChange.text(lang))
    }
}

/// References come from the exact snapshot; only their public targets are named.
fn source_stack_context(
    lang: Lang,
    source: &baylee_view::DamageSourceView,
    names: FaceNames<'_>,
    statics: Option<&GameStatic>,
) -> String {
    let Some(view) = names.view else {
        return String::new();
    };
    source
        .referenced_by
        .iter()
        .filter_map(|id| {
            let entry = view.stack.iter().find(|entry| entry.id == *id)?;
            let targets: Vec<_> = entry
                .targets
                .iter()
                .map(|target| target_label(lang, *target, names, statics))
                .collect();
            (!targets.is_empty())
                .then(|| format!("{} → {}", Phrase::StackTitle.text(lang), targets.join(", ")))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn source_options(
    options: &[baylee_core::ids::DamageSourceRef],
    lang: Lang,
    statics: Option<&GameStatic>,
    names: FaceNames<'_>,
) -> Vec<ChoiceOption> {
    options
        .iter()
        .enumerate()
        .map(|(index, &source)| {
            ChoiceOption::text(
                index,
                format!(
                    "{}. {}",
                    index + 1,
                    source_label(lang, source, names, statics)
                ),
            )
        })
        .collect()
}

fn color_options(options: &[baylee_core::mana::ManaColor]) -> Vec<ChoiceOption> {
    options
        .iter()
        .enumerate()
        .map(|(i, c)| ChoiceOption {
            pip: Some(colour_pip(*c)),
            ..ChoiceOption::text(i, String::new())
        })
        .collect()
}

fn mana_options(
    options: &[baylee_engine::choice::ManaAbilityChoice],
    lang: Lang,
    names: FaceNames<'_>,
) -> Vec<ChoiceOption> {
    options
        .iter()
        .enumerate()
        .map(|(index, option)| {
            let name = names
                .of(option.source.object, 0)
                .unwrap_or_else(|| Phrase::SourceUnknown.text(lang).to_string());
            let cost = names
                .view
                .map_or_default(|view| crate::abilities::required_mana_label(lang, view, *option));
            ChoiceOption::text(index, format!("{name} — {cost}"))
        })
        .collect()
}

fn text_options(draft: &baylee_client_core::text_choice::Draft, lang: Lang) -> Vec<ChoiceOption> {
    let words = baylee_client_core::text_choice::words(draft.kind, lang);
    (0..10)
        .map(|index| {
            let (phrase, chosen) = if index < 5 {
                (Phrase::TextOldWord, draft.from)
            } else {
                (Phrase::TextNewWord, draft.to)
            };
            let mark = if chosen.map(usize::from) == Some(index % 5) {
                "✓ "
            } else {
                ""
            };
            ChoiceOption::text(
                index,
                format!("{mark}{}: {}", phrase.text(lang), words[index % 5]),
            )
        })
        .collect()
}

/// The rows of an indexed choice, or `None` when this prompt is not one.
///
/// [`ChoiceOption::index`] is the answer, and a caller passes *that* to
/// `Interaction::choose_index` — not the row's position, which stops being
/// the same thing as soon as `filter` hides part of the list. `filter` is
/// read for a creature type and ignored by every other choice.
///
/// The overlay and the click handler call this same function, so a button can
/// only ever send an answer the current prompt is still offering.
#[must_use]
#[allow(clippy::too_many_lines)] // one arm per indexed Prompt chooser kind
pub fn options<'a>(
    prompt: &Prompt,
    lang: Lang,
    statics: Option<&GameStatic>,
    search: impl Into<Search<'a>>,
    names: FaceNames<'_>,
) -> Option<Vec<ChoiceOption>> {
    let search = search.into();
    let filter = search.text;
    match prompt {
        Prompt::TextReplacement { draft } => Some(text_options(draft, lang)),
        Prompt::ChooseManaAbility { options, .. } => Some(mana_options(options, lang, names)),
        Prompt::ChooseDamageSource { options } => {
            Some(source_options(options, lang, statics, names))
        }
        Prompt::ChooseDamageEffect { damage, options } => Some(
            options
                .iter()
                .enumerate()
                .map(|(index, effect)| {
                    ChoiceOption::text(
                        index,
                        damage_effect_label(effect, damage, lang, statics, names),
                    )
                })
                .collect(),
        ),
        Prompt::AllocatePrevention {
            effect,
            damage,
            amounts,
            ..
        } => Some(prevention_options(
            effect, damage, amounts, lang, statics, names,
        )),
        Prompt::ChooseColor { options } => Some(color_options(options)),
        Prompt::ChoosePlayer { options } => Some(
            options
                .iter()
                .enumerate()
                // A seat with no identity is still a seat that has to be
                // pickable, so `seat_name` numbers it rather than dropping
                // the row — in the words a player is shown everywhere else,
                // which this list used to spell `#7`.
                .map(|(i, p)| {
                    let label = names.view.map_or_else(
                        || seat_name(lang, statics, *p),
                        |view| {
                            let role = statics
                                .and_then(|s| s.seats.iter().find(|seat| seat.player == *p))
                                .map_or(
                                    baylee_client_core::board::SeatRole::Present,
                                    baylee_client_core::board::SeatRole::of,
                                );
                            crate::hud::seatbar::called(lang, Some(view.seat), statics, *p, role)
                        },
                    );
                    ChoiceOption::text(i, label).marked(crate::hud::glyph::PERSON, None)
                })
                .collect(),
        ),
        Prompt::CastMode { object, options } => {
            // A choice made while something resolves or enters is asked as
            // modes are, and no sentence is printed per option.
            let words = names.view.and_then(|view| {
                baylee_client_core::choicewords::option_words(
                    lang,
                    view,
                    *object,
                    options,
                    search.asks,
                )
            });
            Some(
                options
                    .iter()
                    .enumerate()
                    .map(|(i, desc)| ChoiceOption {
                        // The cost is the part that actually distinguishes two
                        // alternative costs from each other; the words above it
                        // only say which kind of thing it is. It is *also* what
                        // fails for a pathway, whose two options cost nothing and
                        // differ only in the name they print — which is why the
                        // label names the face rather than the kind.
                        //
                        // The normal way has no words at all, so its cost is the
                        // whole row, and a spell cast for nothing says `{0}`
                        // rather than drawing an empty row.
                        cost: if desc.cost.is_empty() {
                            matches!(desc.kind, baylee_engine::choice::CastModeKind::Normal)
                                .then(|| ManaCost::try_parse("{0}").ok())
                                .flatten()
                        } else {
                            Some(desc.cost)
                        },
                        ..ChoiceOption::text(
                            i,
                            words
                                .as_ref()
                                .and_then(|words| words.get(i).cloned())
                                .unwrap_or_else(|| cast_label(desc.kind, lang, *object, names)),
                        )
                    })
                    .collect(),
            )
        }
        Prompt::ChooseSubtype { options } => Some(subtype_rows(options, filter, lang)),
        Prompt::ChooseCardType { options } => Some(card_type_rows(options, lang)),
        Prompt::ChooseCounterKind { choices } => Some(
            choices
                .iter()
                .enumerate()
                .map(|(index, kind)| {
                    ChoiceOption::text(
                        index,
                        baylee_client_core::interaction::counter_label(*kind, lang),
                    )
                })
                .collect(),
        ),
        Prompt::ChoosePile { piles, label } => Some(pile_rows(lang, names, piles, label.is_some())),
        Prompt::ChooseCardName {
            types,
            excluded_types,
            excluded_supertypes,
        } => Some(card_name_rows(
            search,
            *types,
            *excluded_types,
            *excluded_supertypes,
        )),
        _ => None,
    }
}

/// Picks row `index` of the chooser [`options`] draws for `interaction`'s
/// prompt: by position for an indexed choice, and for a card name by the
/// card and face that row stands for.
///
/// One door for every press, key and click alike, so a row can only ever
/// answer what it says. Returns `false` when the row answers nothing.
pub fn pick(interaction: &mut Interaction, index: usize) -> bool {
    if matches!(interaction.prompt(), Prompt::ChooseCardName { .. }) {
        return card_name_at(index)
            .is_some_and(|(card, face)| interaction.choose_card_name(card, face));
    }
    interaction.choose_index(index)
}

/// The row that is picked, in the numbering [`options`] gives its rows.
#[must_use]
pub fn picked(interaction: &Interaction) -> Option<usize> {
    interaction
        .chosen_card_name()
        .and_then(|(card, face)| card_name_row(card, face))
        .or_else(|| interaction.chosen_index())
}

/// What a chooser's box holds, and the pool the name chooser reads it against.
#[derive(Clone, Copy, Default)]
pub struct Search<'a> {
    /// The line in the box.
    pub text: &'a str,
    /// The pool in the client's language, once the gateway has served it.
    /// Without it a name is the registry's English.
    pub pool: Option<&'a [PoolCard]>,
    /// The gateway's table, which `r:`, `s:` and `f:` read.
    pub facts: Option<&'a baylee_client_core::cardquery::PoolFacts>,
    /// The ban lists the client holds, which `list:` reads.
    pub lists: Option<&'a baylee_client_core::cardquery::ListShelf>,
    /// What the host says the question is about, which tells whose options a
    /// choice made while something resolves lists.
    pub asks: Option<&'a baylee_engine::engine::DecisionNote>,
}

impl<'a> From<&'a str> for Search<'a> {
    fn from(text: &'a str) -> Self {
        Self {
            text,
            pool: None,
            facts: None,
            lists: None,
            asks: None,
        }
    }
}

/// The name chooser's search: the deck builder's box and builder over the
/// deck builder's pool (`cardsearch`), held on the [`crate::Duel`] for the
/// reason `subtype_filter` is, and empty until a name is asked.
#[derive(Clone, Debug, Default)]
pub struct NameSearch {
    /// The box and its builder.
    pub search: baylee_client_core::cardsearch::SearchBox,
    /// The pool in the client's language, lent by the lobby.
    pub pool: Option<std::sync::Arc<Vec<PoolCard>>>,
}

/// One face of the pool, as the card-name chooser lists it.
struct NamedRow {
    card: CardIndex,
    face: u8,
    name: &'static str,
    types: baylee_core::types::TypeSet,
    supertypes: baylee_core::types::SupertypeSet,
    /// The name as it is matched, lower-cased once.
    lower: String,
}

/// The pool as the deck builder reads it offline: the rows a query is asked
/// of until the gateway's, in the client's language, arrive.
fn registry_pool() -> &'static std::collections::BTreeMap<u32, PoolCard> {
    static POOL: std::sync::LazyLock<std::collections::BTreeMap<u32, PoolCard>> =
        std::sync::LazyLock::new(|| {
            baylee_cards::pool::rows()
                .iter()
                .map(|row| {
                    (
                        row.index,
                        baylee_client_core::deckbuilder::PoolCard::from_registry(row),
                    )
                })
                .collect()
        });
    &POOL
}

/// Every name the pool prints, one row per face, alphabetized, a name two
/// faces share listed once.
///
/// Built once: the pool is compiled in, and a chooser that rebuilt three
/// thousand rows would do it every frame the box is open.
fn card_names() -> &'static [NamedRow] {
    static NAMES: std::sync::LazyLock<Vec<NamedRow>> = std::sync::LazyLock::new(|| {
        let mut rows: Vec<NamedRow> = baylee_cards::all()
            .flat_map(|def| {
                def.faces
                    .iter()
                    .enumerate()
                    .filter_map(move |(face, printed)| {
                        Some(NamedRow {
                            card: def.index,
                            face: u8::try_from(face).ok()?,
                            name: printed.name,
                            types: printed.types,
                            supertypes: printed.supertypes,
                            lower: printed.name.to_lowercase(),
                        })
                    })
            })
            .collect();
        rows.sort_by(|a, b| {
            (&a.lower, a.name, a.card, a.face).cmp(&(&b.lower, b.name, b.card, b.face))
        });
        rows.dedup_by(|a, b| a.name == b.name);
        rows
    });
    &NAMES
}

/// The card and face row `index` of the card-name chooser names.
#[must_use]
pub fn card_name_at(index: usize) -> Option<(CardIndex, u8)> {
    card_names().get(index).map(|row| (row.card, row.face))
}

/// What the name chooser says under its box: which name is chosen and how
/// it is sent, or how to choose one. A name the box had picked stood in
/// the list with nothing saying that Enter, or a press on it, names it (QA
/// 06.12.2026, #16: Demonic Consultation, "Forest" typed and clicked, and
/// the chooser looked as if it had not heard).
#[must_use]
pub fn naming_hint(interaction: &Interaction, lang: Lang) -> String {
    interaction
        .chosen_card_name()
        .and_then(|(card, face)| card_name_row(card, face))
        .and_then(|row| card_names().get(row))
        .map_or_else(
            || Phrase::NameChooserHint.text(lang).to_string(),
            |row| Phrase::NameChosenHint.fill(lang, &[row.name]),
        )
}

/// The row that names face `face` of `card`.
fn card_name_row(card: CardIndex, face: u8) -> Option<usize> {
    card_names()
        .iter()
        .position(|row| row.card == card && row.face == face)
}

/// "Choose a card type" (Serra's Emissary): one row per offered type, in the
/// engine's order, named in the interface's language.
fn card_type_rows(options: &[baylee_core::types::TypeSet], lang: Lang) -> Vec<ChoiceOption> {
    options
        .iter()
        .enumerate()
        .map(|(index, card_type)| {
            let label = card_type
                .words()
                .map(|word| baylee_client_core::type_names::name(word, lang))
                .collect::<Vec<_>>()
                .join(" ");
            ChoiceOption::text(index, label)
        })
        .collect()
}

/// The question's own restriction in words, which no filter can take away:
/// `None` for a question that has none (`docs/client.md`, naming a card).
#[must_use]
pub fn name_restriction(
    types: baylee_core::types::TypeSet,
    excluded_types: baylee_core::types::TypeSet,
    excluded_supertypes: baylee_core::types::SupertypeSet,
    lang: Lang,
) -> Option<String> {
    let translate = |word| baylee_client_core::type_names::name(word, lang);
    let words = |set: baylee_core::types::TypeSet| {
        set.words().map(translate).collect::<Vec<_>>().join(", ")
    };
    let excluded = excluded_types
        .words()
        .chain(excluded_supertypes.words())
        .map(translate)
        .collect::<Vec<_>>()
        .join(", ");
    match (types.is_empty(), excluded.is_empty()) {
        (true, true) => None,
        (false, true) => Some(Phrase::NameOnlyTypes.fill(lang, &[&words(types)])),
        (true, false) => Some(Phrase::NameNoTypes.fill(lang, &[&excluded])),
        (false, false) => Some(format!(
            "{} {}",
            Phrase::NameOnlyTypes.fill(lang, &[&words(types)]),
            Phrase::NameNoTypes.fill(lang, &[&excluded])
        )),
    }
}

/// How well a name answers what was typed, lower being better: it begins
/// with it, a word of it does, or it was found some other way.
fn name_rank(lower: &str, typed: &str) -> u8 {
    if lower.starts_with(typed) {
        0
    } else if lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(typed))
    {
        1
    } else {
        2
    }
}

/// What was last asked of [`card_name_rows`], and its answer. The drawer, the
/// keys and the pointer all ask every frame the chooser is open, and the
/// answer walks the whole pool, so it is walked when the question changes.
struct LastNames {
    text: String,
    types: baylee_core::types::TypeSet,
    excluded_types: baylee_core::types::TypeSet,
    excluded_supertypes: baylee_core::types::SupertypeSet,
    /// The pool it was read against: its place and its length.
    pool: (usize, usize),
    /// The table it was read against: its place, or nothing.
    facts: usize,
    /// The lists it was read against, likewise.
    lists: usize,
    rows: Vec<ChoiceOption>,
}

/// The rows of a choice of two piles.
///
/// A pile is its cards: the row names them, in the order the separation gave
/// them, and an empty pile says so rather than drawing a blank row, because it
/// is a pile that may be taken.
///
/// A Raging River label (`river`) is the same question about the defender's
/// two piles, and the headline calls them "left" and "right": rows numbered 1
/// and 2 left the player to work out which was which.
///
/// A pile that lies face down holds no card this client could name: its row
/// says how many there are (CR 700.3).
fn pile_rows(
    lang: Lang,
    names: FaceNames<'_>,
    piles: &[Vec<ObjectId>],
    river: bool,
) -> Vec<ChoiceOption> {
    let face_down = !river
        && names
            .view
            .is_some_and(baylee_client_core::interaction::first_pile_lies_face_down);
    piles
        .iter()
        .enumerate()
        .map(|(i, pile)| ChoiceOption::text(i, pile_row(lang, names, pile, i, river, face_down)))
        .collect()
}

/// What a card or permanent of a pile is called. A token has no printed card,
/// and creatures are separated with their tokens (Do or Die, CR 700.3).
fn in_pile(lang: Lang, names: FaceNames<'_>, object: ObjectId) -> Option<String> {
    names.of(object, 0).or_else(|| {
        let seen = names.view?.object(object)?;
        let named = baylee_client_core::type_names::name(&seen.name, lang);
        (!named.is_empty()).then(|| named.to_owned())
    })
}

fn pile_row(
    lang: Lang,
    names: FaceNames<'_>,
    pile: &[ObjectId],
    i: usize,
    river: bool,
    face_down: bool,
) -> String {
    if face_down && i == 0 {
        return Phrase::FaceDownPileRow.fill_count(lang, pile.len(), &[]);
    }
    let cards = if pile.is_empty() {
        Phrase::EmptyPile.text(lang).to_string()
    } else {
        pile.iter()
            .map(|id| in_pile(lang, names, *id).unwrap_or_else(|| "?".to_string()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match i {
        0 if river => Phrase::RiverLeftRow.fill(lang, &[&cards]),
        1 if river => Phrase::RiverRightRow.fill(lang, &[&cards]),
        _ if face_down => Phrase::FaceUpPileRow.fill(lang, &[&cards]),
        _ => Phrase::PileRow.fill(lang, &[&(i + 1).to_string(), &cards]),
    }
}

/// The card names the search answers, cut to what the bar holds.
///
/// The rows are the pool's, through the deck builder's own search
/// ([`baylee_client_core::cardsearch::pool_card_matches`]), so every criterion
/// it has is here, and the names it speaks: the client's language and English.
/// The question's restriction stands apart from the search, and a name is
/// listed only where its face passes it. What begins with the words typed
/// comes first, then what has a word that does, each alphabetized: typing
/// `needle` is how a player looks for Pithing Needle.
fn card_name_rows<'a>(
    search: impl Into<Search<'a>>,
    types: baylee_core::types::TypeSet,
    excluded_types: baylee_core::types::TypeSet,
    excluded_supertypes: baylee_core::types::SupertypeSet,
) -> Vec<ChoiceOption> {
    static LAST: std::sync::Mutex<Option<LastNames>> = std::sync::Mutex::new(None);
    let search = search.into();
    let pool = search
        .pool
        .map_or((0, 0), |p| (p.as_ptr() as usize, p.len()));
    let facts = search.facts.map_or(0, |f| std::ptr::from_ref(f) as usize);
    let lists = search.lists.map_or(0, |l| std::ptr::from_ref(l) as usize);
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(kept) = last.as_ref().filter(|kept| {
        kept.text == search.text
            && kept.types == types
            && kept.excluded_types == excluded_types
            && kept.excluded_supertypes == excluded_supertypes
            && kept.pool == pool
            && kept.facts == facts
            && kept.lists == lists
    }) {
        return kept.rows.clone();
    }
    let rows = walk_the_names(search, types, excluded_types, excluded_supertypes);
    *last = Some(LastNames {
        text: search.text.to_string(),
        types,
        excluded_types,
        excluded_supertypes,
        pool,
        facts,
        lists,
        rows: rows.clone(),
    });
    rows
}

/// The walk [`card_name_rows`] keeps the answer of.
fn walk_the_names(
    search: Search<'_>,
    types: baylee_core::types::TypeSet,
    excluded_types: baylee_core::types::TypeSet,
    excluded_supertypes: baylee_core::types::SupertypeSet,
) -> Vec<ChoiceOption> {
    let query = baylee_client_core::cardquery::parse(search.text);
    let surface = baylee_client_core::cardquery::Surface::POOL
        .with_pool_facts(search.facts)
        .with_lists(search.lists);
    let typed = search.text.trim().to_lowercase();
    let served: std::collections::BTreeMap<u32, &PoolCard> = search
        .pool
        .unwrap_or_default()
        .iter()
        .map(|card| (card.index, card))
        .collect();
    let mut rows: Vec<(u8, ChoiceOption)> = card_names()
        .iter()
        .enumerate()
        .filter_map(|(i, row)| {
            if (!types.is_empty() && !row.types.intersects(types))
                || row.types.intersects(excluded_types)
                || row.supertypes.intersects(excluded_supertypes)
            {
                return None;
            }
            let at = row.card.get();
            let card = served
                .get(&at)
                .copied()
                .or_else(|| registry_pool().get(&at))?;
            if !baylee_client_core::cardsearch::pool_card_matches(&query, card, surface) {
                return None;
            }
            // The name the client shows beside the one the rules read: a
            // row's own language is a front face's, which is what a pool
            // row is named for.
            let shown = (row.face == 0 && card.name != row.name).then_some(card.name.as_str());
            let rank = name_rank(&row.lower, &typed)
                .min(shown.map_or(2, |name| name_rank(&name.to_lowercase(), &typed)));
            let label = shown.map_or_else(
                || row.name.to_string(),
                |name| format!("{name} ({})", row.name),
            );
            Some((
                rank,
                ChoiceOption {
                    card: Some(baylee_view::CardIdentity {
                        index: row.card,
                        print: baylee_core::ids::PrintRef::new(0),
                        face: row.face,
                    }),
                    ..ChoiceOption::text(i, label)
                },
            ))
        })
        .collect();
    rows.sort_by_key(|(rank, _)| *rank);
    rows.truncate(SUBTYPE_ROWS);
    rows.into_iter().map(|(_, row)| row).collect()
}

/// What one cast option is called.
///
/// Two of the six kinds name a **face**, and they say the face's own name
/// where it can be found, because that is the only thing that tells them
/// apart: a pathway's two land faces are the same kind at the same empty cost
/// and differ in nothing else a row draws.
///
/// Two more are a **sentence the card prints**, and they are the reason this
/// function is not a table of six phrases. `Mode(i)` and `Alternative(i)` are
/// the whole of what the engine says about a mode and an alternative cost —
/// there is no label in the protocol, and there could not be, because the
/// engine carries no card text at all. So the row read "Mode 2", which asks a
/// player to pick between two numbers on a card they may never have seen, and
/// the ability sheet beside it had been drawing the printed sentence since
/// it existed. The generated line table is what closes that: it says which
/// sentence a mode is, the catalog says what that sentence is in the player's
/// own language, and the two together make a row that reads like the card.
///
/// The **normal** way is no sentence at all: the card's printed mana cost,
/// which the row draws as pips beside an empty label. It said "Printed
/// cost", which is this client's sentence and not the card's.
///
/// An alternative cost's sentence is missing only where the card itself
/// cannot be named (the generated table knows every one,
/// `lines::every_mode_and_alternative_cost_knows_its_printed_sentence`), and
/// the row then draws its cost and nothing invented beside it: it said
/// "Alternative cost" before.
///
/// A mode that has no sentence of its own is one of two modal triggers
/// that state their choice **inside** one sentence (Inspirit, Tireless
/// Provisioner): "put your choice of a +1/+1 counter or two charge
/// counters". Its row says the card's own words for it, "a +1/+1 counter",
/// which [`baylee_cards::lines::inline_mode_words`] holds as a verbatim
/// slice of the English Oracle sentence. English, because nothing can say
/// where inside a translated sentence the choice sits; the player's language
/// falls back to English everywhere the card's text cannot be paired. These
/// rows read "Mode 1" and "Mode 2" until #319.
///
/// A choice made while something resolves or enters ("your choice of flying
/// or haste") never comes here with words to find: its rows are written by
/// [`baylee_client_core::choicewords::option_words`], from what each option
/// does.
///
/// The effect-less mode a player declines "choose up to one" with is printed
/// nowhere and says that it is none of them
/// ([`baylee_client_core::unprinted_mode`]).
///
/// Only a mode that is none of these keeps its number: one whose card cannot
/// be found. A trigger's mode costs nothing, so without the number those rows
/// would be blank and identical.
#[allow(clippy::too_many_lines)] // exhaustive flat match over every CastModeKind variant
pub(crate) fn cast_label(
    kind: baylee_engine::choice::CastModeKind,
    lang: Lang,
    object: ObjectId,
    names: FaceNames<'_>,
) -> String {
    use baylee_engine::choice::CastModeKind as K;
    match kind {
        // A card that opens its own graveyard to itself names the keyword.
        K::Permission(Some(source))
            if source == object
                && cast_card(names, object)
                    .and_then(baylee_cards::by_index)
                    .is_some_and(|def| {
                        baylee_cards_dsl::harmonize_cost(def.abilities).is_some()
                    }) =>
        {
            Phrase::CastHarmonize.text(lang).to_string()
        }
        K::Permission(source) => source.and_then(|source| names.of(source, 0)).map_or_else(
            || Phrase::CastPermissionUnlimited.text(lang).to_string(),
            |name| format!("{}: {name}", Phrase::CastPermission.text(lang)),
        ),
        K::Counter(kind) => baylee_client_core::interaction::counter_label(kind, lang),
        K::Colors(colors) => colors_label(colors, lang),
        K::Dungeon(dungeon) => dungeon.name().to_string(),
        // The room is the host's to name, so one this dungeon lacks is no crash.
        K::DungeonRoom { dungeon, room } => dungeon.room_name(room).unwrap_or("?").to_string(),
        K::MutatePosition(top) => if top {
            Phrase::MutateOnTop
        } else {
            Phrase::MutateUnderneath
        }
        .text(lang)
        .to_string(),
        K::SpellEnding(ending) => {
            use baylee_engine::choice::SpellEnding;
            match ending {
                SpellEnding::Hand => Phrase::SpellEndingHand,
                SpellEnding::Rebound => Phrase::SpellEndingRebound,
                SpellEnding::Adventure => Phrase::SpellEndingAdventure,
                SpellEnding::Omen => Phrase::SpellEndingOmen,
                SpellEnding::Exile => Phrase::SpellEndingExile,
            }
            .text(lang)
            .to_string()
        }
        K::VoteOption(idx) => cast_card(names, object)
            .and_then(baylee_cards::by_index)
            .and_then(|def| def.vote_option_name(0, idx))
            .map_or_else(
                || Phrase::CastModeNumber.fill(lang, &[&(u16::from(idx) + 1).to_string()]),
                ToString::to_string,
            ),
        K::Normal => String::new(),
        K::Kicked => Phrase::CastKicked.text(lang).to_string(),
        K::OptionalCost => {
            let face = cast_card(names, object)
                .and_then(baylee_cards::by_index)
                .map(|def| &def.faces[0]);
            if let Some(row) = teamwork_row(lang, face.and_then(|face| face.optional_cost)) {
                return row;
            }
            let grants_flash = face.is_some_and(|face| face.optional_cost_grants_flash);
            if grants_flash {
                Phrase::CastOptionalFlash
            } else {
                Phrase::CastOptionalCost
            }
            .text(lang)
            .to_string()
        }
        K::Alternative(i) => {
            printed_sentence(names, object, baylee_cards::lines::alternative_line, i)
                .unwrap_or_default()
        }
        K::Mode(i) => mode_label(lang, object, names, i),
        // Several modes at once (Farewell, a spree card): each one's own
        // words, in the order the card prints them, which is the order they
        // happen in (CR 608.2c), joined by the plus a spree card lists them
        // under.
        K::Modes(set) => {
            let modes = (0..u8::BITS as usize)
                .filter(|i| set & (1 << i) != 0)
                .map(|i| mode_label(lang, object, names, i))
                .collect::<Vec<_>>()
                .join(" + ");
            // "Choose both instead" for a price that is no mana: the row says
            // it, since the mana it draws beside the words is unchanged.
            let entwine = cast_card(names, object)
                .and_then(baylee_cards::by_index)
                .and_then(|def| def.faces[0].entwine);
            match teamwork_row(lang, entwine) {
                Some(price) => format!("{price}: {modes}"),
                None => modes,
            }
        }
        K::RepeatedModes(packed) => {
            let parts: Vec<String> = (0..8usize)
                .filter_map(|i| {
                    let count = baylee_engine::casting::mode_multiplicity(packed, i);
                    if count == 0 {
                        return None;
                    }
                    let label = mode_label(lang, object, names, i);
                    Some(if count > 1 {
                        format!("{count}\u{00d7} {label}")
                    } else {
                        label
                    })
                })
                .collect();
            if parts.is_empty() {
                "\u{2014}".to_string()
            } else {
                parts.join(" + ")
            }
        }
        K::Face(i) => names
            .of(object, i)
            .unwrap_or_else(|| Phrase::CastBackFace.text(lang).to_string()),
        K::PlayLandFace(i) => names
            .of(object, i)
            .unwrap_or_else(|| Phrase::CastLandFace.text(lang).to_string()),
        K::Disguise => if is_morph_card(names, object) {
            Phrase::CastMorph
        } else {
            Phrase::CastDisguise
        }
        .text(lang)
        .to_string(),
        K::Prototype => Phrase::CastPrototype.text(lang).to_string(),
        K::Miracle => Phrase::CastMiracle.text(lang).to_string(),
        K::Madness => Phrase::CastMadness.text(lang).to_string(),
        K::Flashback => Phrase::CastFlashback.text(lang).to_string(),
        K::Foretell => Phrase::CastForetell.text(lang).to_string(),
        K::Plot => Phrase::CastPlot.text(lang).to_string(),
        K::Impending => Phrase::CastImpending.text(lang).to_string(),
        K::Awaken => Phrase::CastAwaken.text(lang).to_string(),
        K::BeamMeUp => Phrase::CastBeamMeUp.text(lang).to_string(),
        K::Mayhem => Phrase::CastMayhem.text(lang).to_string(),
        K::Dash => Phrase::CastDash.text(lang).to_string(),
        K::Blitz => Phrase::CastBlitz.text(lang).to_string(),
        K::Warp => Phrase::CastWarp.text(lang).to_string(),
        K::Sneak => Phrase::CastSneak.text(lang).to_string(),
        K::Emerge => Phrase::CastEmerge.text(lang).to_string(),
        K::Fused => Phrase::CastFused.text(lang).to_string(),
        K::Mutate => Phrase::CastMutate.text(lang).to_string(),
        K::Bestow => Phrase::CastBestow.text(lang).to_string(),
        K::JumpStart => Phrase::CastJumpStart.text(lang).to_string(),
        K::Retrace => Phrase::CastRetrace.text(lang).to_string(),
        K::Escape => Phrase::CastEscape.text(lang).to_string(),
        K::EscapeGranted {
            face,
            modes,
            kicked,
            prototype,
            ..
        } => cast_label_with_details(
            Phrase::CastEscape.text(lang).to_string(),
            lang,
            object,
            names,
            CastDetails {
                face,
                modes,
                kicked,
                prototype,
            },
        ),
        K::LibraryTopLife {
            life,
            face,
            modes,
            kicked,
        } => cast_label_with_details(
            Phrase::CastLibraryTopLife.fill(lang, &[&life.to_string()]),
            lang,
            object,
            names,
            CastDetails {
                face,
                modes,
                kicked,
                prototype: false,
            },
        ),
    }
}

struct CastDetails {
    face: usize,
    modes: u8,
    kicked: bool,
    prototype: bool,
}

fn cast_label_with_details(
    mut label: String,
    lang: Lang,
    object: ObjectId,
    names: FaceNames<'_>,
    details: CastDetails,
) -> String {
    if details.prototype {
        append_cast_detail(&mut label, Phrase::CastPrototype.text(lang));
    }
    if details.kicked {
        append_cast_detail(&mut label, Phrase::CastKicked.text(lang));
    }
    if details.face != 0
        && let Some(name) = names.of(object, details.face)
    {
        append_cast_detail(&mut label, &name);
    }
    for mode in 0..8 {
        if details.modes & (1 << mode) != 0 {
            append_cast_detail(&mut label, &mode_label(lang, object, names, mode));
        }
    }
    label
}

fn colors_label(colors: baylee_core::color::ColorSet, lang: Lang) -> String {
    use baylee_core::color::Color;
    [
        (Color::White, Phrase::ColorWhite),
        (Color::Blue, Phrase::ColorBlue),
        (Color::Black, Phrase::ColorBlack),
        (Color::Red, Phrase::ColorRed),
        (Color::Green, Phrase::ColorGreen),
    ]
    .into_iter()
    .filter(|(color, _)| colors.contains(*color))
    .map(|(_, phrase)| phrase.text(lang))
    .collect::<Vec<_>>()
    .join(" + ")
}

fn is_morph_card(names: FaceNames<'_>, object: ObjectId) -> bool {
    cast_card(names, object)
        .and_then(baylee_cards::by_index)
        .and_then(|def| def.faces.first())
        .is_some_and(|face| {
            (face.morph.is_some() || face.megamorph.is_some()) && face.disguise.is_none()
        })
}

fn append_cast_detail(label: &mut String, detail: &str) {
    label.push_str(" · ");
    label.push_str(detail);
}

/// The same source and effect explanation on the table and in a zone chooser.
pub fn target_question(
    interaction: &baylee_client_core::Interaction,
    view: &baylee_view::PlayerView,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    statics: Option<&GameStatic>,
) -> Vec<String> {
    let mut lines = base_target_question(interaction, view, lang, texts, statics);
    // A controlled player's question (CR 724.5) is named for them: "For
    // Mia: choose a target", as the shelf names it.
    let subject = baylee_client_core::decision::resource_player(view);
    if subject != view.seat {
        let who = seat_name(lang, statics, subject);
        match lines.first_mut() {
            Some(first) => *first = Phrase::ForPlayer.fill(lang, &[&who, first]),
            None => lines.push(Phrase::DecidingFor.fill(lang, &[&who])),
        }
    }
    lines
}

fn base_target_question(
    interaction: &baylee_client_core::Interaction,
    view: &baylee_view::PlayerView,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    statics: Option<&GameStatic>,
) -> Vec<String> {
    if let baylee_engine::choice::Pending::ChooseCards {
        prompt:
            baylee_engine::choice::ChoicePrompt::CastFaceDown {
                paid, fixed_cost, ..
            },
        ..
    } = interaction.pending()
    {
        let symbols = ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"];
        let receipt = paid
            .iter()
            .zip(symbols)
            .filter(|(n, _)| **n > 0)
            .map(|(n, symbol)| format!("{n} × {symbol}"))
            .collect::<Vec<_>>()
            .join(", ");
        return vec![Phrase::MaskReceipt.fill(
            lang,
            &[
                if receipt.is_empty() { "0" } else { &receipt },
                &fixed_cost.to_string(),
            ],
        )];
    }
    if let baylee_engine::choice::Pending::ChooseNumber {
        reason: baylee_engine::choice::NumberPrompt::TextReplacement { target, .. },
        ..
    } = interaction.pending()
    {
        let label = target_label(
            lang,
            baylee_view::TargetRef::Object(*target),
            FaceNames {
                view: Some(view),
                texts: Some(texts),
            },
            statics,
        );
        let mut lines = vec![label];
        if let Some(rules) = view.target_object(*target).and_then(|o| o.rules)
            && let Some(text) = crate::cardtext::english(rules.card, usize::from(rules.face))
        {
            lines.push(text.oracle_text);
        }
        return lines;
    }
    if let baylee_engine::choice::Pending::ChooseTargets {
        reason: baylee_engine::choice::TargetPrompt::Retarget { current, index, of },
        ..
    } = interaction.pending()
    {
        let name = target_label(
            lang,
            *current,
            FaceNames {
                view: Some(view),
                texts: Some(texts),
            },
            statics,
        );
        let mut lines = vec![Phrase::RetargetOriginal.fill(
            lang,
            &[&(u64::from(*index) + 1).to_string(), &of.to_string(), &name],
        )];
        if let baylee_view::TargetRef::Object(source) = current
            && view
                .target_object(*source)
                .is_some_and(|object| !object.is_current)
        {
            lines.push(Phrase::TargetReturnedHint.text(lang).to_string());
        }
        return lines;
    }
    let mut lines = target_explanation(view, lang, texts);
    if let baylee_engine::choice::Pending::ChooseTargets {
        reason: baylee_engine::choice::TargetPrompt::Targets,
        ..
    } = interaction.pending()
        && view.targeting.as_ref().is_some_and(limits_total)
    {
        lines.push(Phrase::TargetingTotal.text(lang).to_string());
    }
    // Where no target is needed, naming none already says no.
    if let baylee_engine::choice::Pending::ChooseTargets {
        reason: baylee_engine::choice::TargetPrompt::Targets,
        min: 1..,
        ..
    } = interaction.pending()
        && view
            .targeting
            .as_ref()
            .is_some_and(baylee_client_core::targeting::decided_as_it_resolves)
    {
        lines.push(Phrase::TargetingDecideLater.text(lang).to_string());
    }
    lines
}

/// Whether the printed sentence a target question comes from limits what the
/// targets add up to, which the engine asks one target at a time.
fn limits_total(context: &baylee_view::TargetingContext) -> bool {
    use baylee_cards::oracle;
    let rules = context.source.rules.or(context.source.card.map(Into::into));
    rules
        .and_then(|rules| match context.text {
            Some(text) => oracle::sentence(rules.card, usize::from(text.face), text.line),
            None => {
                oracle::face(rules.card, usize::from(rules.face)).filter(|_| context.whole_spell)
            }
        })
        .is_some_and(oracle::limits_target_total)
}

/// Explains in lines of text what the spell or ability being targeted is and what it needs, empty when no targeting is under way.
pub fn target_explanation(
    view: &baylee_view::PlayerView,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
) -> Vec<String> {
    let Some(context) = &view.targeting else {
        return Vec::new();
    };
    let mut lines = vec![
        Phrase::TargetingFor.fill(lang, &[&crate::face::name_of(&context.source, view, texts)]),
    ];
    let blocks = context.source.rules.and_then(|rules| {
        if context.whole_spell {
            texts
                .face(rules.card, rules.face)
                .map(|text| baylee_client_core::card_face::split_blocks(&text.oracle_text))
        } else {
            context
                .text
                .and_then(|sentence| crate::cardtext::sentence(Some(texts), rules.card, sentence))
        }
    });
    if let Some(blocks) = blocks {
        let text = crate::cardtext::join_rules(&blocks);
        if !text.is_empty() {
            lines.push(text);
        }
    }
    lines
}

/// Resolve only card-bearing choices; navigation and filters have no preview.
pub fn preview_object(duel: &crate::Duel, index: usize) -> Option<baylee_core::ids::ObjectId> {
    use baylee_client_core::{
        interaction::AttackOption,
        targeting::{self, Target},
    };
    if duel.cast_menu.is_some() {
        return None;
    }
    let interaction = duel.interaction.as_ref()?;
    if let baylee_engine::choice::Pending::ChooseNumber {
        reason: baylee_engine::choice::NumberPrompt::TextReplacement { target, .. },
        ..
    } = interaction.pending()
    {
        return duel
            .view
            .as_ref()?
            .target_object(*target)
            .filter(|o| o.is_current)
            .map(|o| o.source.object);
    }
    if let baylee_engine::choice::Pending::ChooseManaAbility { options, .. } = interaction.pending()
    {
        return options.get(index).map(|o| o.source.object);
    }
    match targeting::options(interaction.pending()).get(index) {
        Some(Target::Object(id)) => return Some(*id),
        Some(Target::Player(_)) => return None,
        None => {}
    }
    if let Some(
        baylee_client_core::interaction::BlockRow::Aim(id)
        | baylee_client_core::interaction::BlockRow::Toggle(id),
    ) = interaction.block_rows().get(index)
    {
        return Some(*id);
    }
    match interaction.attack_options().get(index) {
        Some(
            AttackOption::Toggle(id)
            | AttackOption::Aim(
                baylee_core::ids::Defender::Planeswalker(id)
                | baylee_core::ids::Defender::Battle(id),
            ),
        ) => Some(*id),
        _ => None,
    }
}

fn prevention_options(
    effect: &baylee_engine::choice::DamageEffectOption,
    damage: &[baylee_engine::choice::DamagePartView],
    amounts: &[u32],
    lang: Lang,
    statics: Option<&GameStatic>,
    names: FaceNames<'_>,
) -> Vec<ChoiceOption> {
    damage
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let label = baylee_client_core::damage::part_label(lang, part, &|target| {
                damage_target(target, lang, statics, names)
            });
            let phrase = match effect.kind {
                baylee_engine::choice::DamageEffectKind::RemoveCounter { .. } => {
                    Phrase::DamageCounterShare
                }
                baylee_engine::choice::DamageEffectKind::RedirectNext { .. } => {
                    Phrase::RedirectionShare
                }
                _ => Phrase::PreventionShare,
            };
            ChoiceOption::text(
                index,
                phrase.fill(
                    lang,
                    &[
                        &label,
                        &amounts.get(index).copied().unwrap_or(0).to_string(),
                        &part.amount.to_string(),
                    ],
                ),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod naming_tests;

fn damage_target(
    target: baylee_engine::event::DamageTarget,
    lang: Lang,
    statics: Option<&GameStatic>,
    names: FaceNames<'_>,
) -> String {
    match target {
        baylee_engine::event::DamageTarget::Object(id) => {
            names.of(id, 0).unwrap_or_else(|| format!("#{id}"))
        }
        baylee_engine::event::DamageTarget::Player(id) => seat_name(lang, statics, id),
    }
}

fn damage_origin(
    effect: &baylee_engine::choice::DamageEffectOption,
    lang: Lang,
    names: FaceNames<'_>,
) -> String {
    effect
        .source
        .and_then(|id| names.of(id, 0))
        .or_else(|| {
            effect.ability.and_then(|ability| {
                baylee_cards::by_index(ability.card).map(|card| card.faces[0].name.to_string())
            })
        })
        .unwrap_or_else(|| Phrase::DamageRule.text(lang).to_string())
}

/// Structured provenance and mechanics for an offered damage effect.
pub fn damage_effect_label(
    effect: &baylee_engine::choice::DamageEffectOption,
    damage: &[baylee_engine::choice::DamagePartView],
    lang: Lang,
    statics: Option<&GameStatic>,
    names: FaceNames<'_>,
) -> String {
    let origin = damage_origin(effect, lang, names);
    baylee_client_core::damage::effect_label(lang, effect, damage, &origin, &|target| {
        damage_target(target, lang, statics, names)
    })
}

/// Damage rows remain bounded by page size, independent of damage amount.
pub const DAMAGE_PAGE_SIZE: usize = 4;

/// Limits a damage chooser and adds explicit page controls.
pub fn damage_page(rows: &mut Vec<ChoiceOption>, page: usize, lang: Lang) {
    let page = Page::of(rows.len(), page, DAMAGE_PAGE_SIZE);
    *rows = rows[page.start..page.end].to_vec();
    page_arrows(rows, lang, page.earlier(), page.later());
}

#[cfg(test)]
mod decision_id_tests;

#[cfg(test)]
mod source_choice_tests;

#[cfg(test)]
mod exact_target_tests;

#[cfg(test)]
mod color_choice_tests;
