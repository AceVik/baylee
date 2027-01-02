//! The constructed card face: what a client draws when there is no image.
//!
//! # Why a card needs a second representation
//!
//! A printed card image is one JPEG from a CDN, and it fails in three ordinary
//! ways: the network is gone, the printing has no artwork at that size, or the
//! player simply cannot read the language it was printed in. In all three the
//! game must stay playable, so the client has to be able to *build* a card face
//! out of what it already knows.
//!
//! # What wins over what
//!
//! The face merges two sources that disagree on purpose:
//!
//! - [`baylee_view::PublicObject`] carries the **projected** characteristics —
//!   the answer after the layer system ran. A Mountain animated into a 4/4 is a
//!   creature here, and a clone of Serra Angel is named Serra Angel.
//! - [`CardText`] carries the **printed** text of the card the object came
//!   from, fetched from the gateway catalog in the player's language.
//!
//! Where they disagree the projection wins, because it is the rules answer and
//! the printed card is merely where the object started. The one thing the
//! projection cannot supply is prose: rules text is only ever the printed text.
//!
//! Everything here is pure data, so a test can assert that an animated land
//! reads `Land Creature — Forest Elemental` without starting a renderer.

use baylee_core::color::ColorSet;
use baylee_core::generated::subtypes;
use baylee_core::mana::{ManaCost, ManaSymbol};
use baylee_core::types::{SubtypeKind, SubtypeSet, SupertypeSet, TypeSet};
use baylee_view::PublicObject;
use serde::{Deserialize, Serialize};

/// One printing's text, as the gateway's `/catalog/text` serves it — the
/// wire shape `baylee-cardtext` holds for both ends.
pub use baylee_cardtext::{CardTextEntry, FaceText};

/// Printed card text for one face, resolved to a language.
///
/// The gateway falls back to English field by field, so everything here is
/// already the best text available for the requested language; the client
/// never has to reason about a partial translation.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CardText {
    /// Language actually served (`"en"`, `"de"`, …), after the fallback.
    pub lang: String,
    /// Card name in the served language.
    pub name: String,
    /// Type line in the served language.
    pub type_line: String,
    /// Rules text in the served language, paragraphs separated by newlines.
    pub oracle_text: String,
    /// Mana cost in Scryfall notation (`{1}{W}{W}`); language-independent.
    pub mana_cost: String,
    /// The English name of the same card.
    ///
    /// Needed to answer one question the localized name cannot: is the object
    /// on the table still the card this text describes? A clone carries the
    /// copied name in its view, and printing the original's text over it would
    /// be a lie. Comparing against the English name is what detects that.
    pub english_name: String,
}

impl CardText {
    /// One face of a wire entry, as the model the renderer consumes.
    #[must_use]
    pub fn of(entry: &CardTextEntry, index: usize) -> Option<Self> {
        let face = entry.faces.get(index)?;
        Some(Self {
            lang: entry.lang.clone(),
            name: face.name.clone(),
            type_line: face.type_line.clone(),
            oracle_text: face.oracle_text.clone(),
            mana_cost: face.mana_cost.clone(),
            english_name: face.english_name.clone(),
        })
    }
}

/// One block of rules text.
///
/// Reminder text is separated rather than concatenated because it is rendered
/// differently — italic, dimmer, and the first thing to drop when a card is
/// drawn small enough that only the real rules fit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TextBlock {
    /// Actual rules text.
    Rules(String),
    /// Parenthesised reminder text (CR 207.2).
    Reminder(String),
}

impl TextBlock {
    /// The text without its kind.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Rules(t) | Self::Reminder(t) => t,
        }
    }
}

/// The numbers in a card's bottom-right box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stats {
    /// A creature's power and toughness, with damage already marked.
    PowerToughness {
        /// Projected power.
        power: i16,
        /// Projected toughness.
        toughness: i16,
        /// Damage marked this turn.
        damage: u16,
    },
    /// A planeswalker's loyalty.
    Loyalty(u16),
}

/// A card face ready to be laid out by a renderer.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CardFace {
    /// Name as it should be shown.
    pub name: String,
    /// Mana cost symbols, left to right.
    pub cost: Vec<ManaSymbol>,
    /// Full type line, e.g. `Legendary Creature — Human Cleric`.
    pub type_line: String,
    /// Rules text, split into blocks.
    pub body: Vec<TextBlock>,
    /// Power/toughness or loyalty, when the card has either.
    pub stats: Option<Stats>,
    /// Projected colors, for the frame.
    pub colors: ColorSet,
    /// Projected card types: with the subtypes, what colours a land's text
    /// face (`textface::face_word`).
    pub types: TypeSet,
    /// Projected subtypes.
    pub subtypes: SubtypeSet,
    /// Whether the rules text is still missing.
    ///
    /// True when no catalog text was available — the face is still drawable
    /// (name, cost, type line and stats all come from the view), and a
    /// renderer uses this to show a quiet placeholder instead of a blank box.
    pub text_pending: bool,
    /// The printing a preview credits at its foot, where a caller knows it
    /// (WP6): the catalog's set and artist, which `GET /printings` serves
    /// and a [`baylee_view::PrintEntry`] does not carry. `None` writes no
    /// foot.
    pub credit: Option<Credit>,
}

/// What a face says about the printing it stands for: its set and rarity
/// beside the type line, its set and artist at the foot, as a print does.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Credit {
    /// The set's code, `ZEN`.
    pub set: String,
    /// The set's name, `Zendikar`.
    pub set_name: String,
    /// `common`, `uncommon`, `rare`, `mythic`, `special`, `bonus`.
    pub rarity: String,
    /// The illustrator.
    pub artist: String,
}

impl Credit {
    /// The foot's line: `Zendikar · Ryan Pancoast`, the set's code where its
    /// name is unknown, either half alone, or nothing.
    #[must_use]
    pub fn foot(&self) -> Option<String> {
        let set = if self.set_name.is_empty() {
            self.set.to_uppercase()
        } else {
            self.set_name.clone()
        };
        join_dotted([set.as_str(), self.artist.as_str()])
    }

    /// The type line's right end: `ZEN · C`, or the code alone, or nothing.
    #[must_use]
    pub fn mark(&self) -> Option<String> {
        let rarity = self
            .rarity
            .chars()
            .next()
            .map_or_default(|c| c.to_uppercase().to_string());
        join_dotted([self.set.to_uppercase().as_str(), rarity.as_str()])
    }
}

/// The non-empty parts, joined by a middle dot, or `None` with none.
fn join_dotted<'a>(parts: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let parts: Vec<&str> = parts.into_iter().filter(|p| !p.is_empty()).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// The characteristics a face is built from.
///
/// Two sources produce this: the projection of an object on the battlefield,
/// and the printed card for anything the view describes more thinly — a card
/// in hand arrives as a [`baylee_view::HandObject`], which carries no subtypes
/// and no power, because the board never needed them. Both end up here so the
/// face is assembled once.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Characteristics {
    /// Name.
    pub name: String,
    /// Card types.
    pub types: TypeSet,
    /// Supertypes.
    pub supertypes: SupertypeSet,
    /// Subtypes.
    pub subtypes: SubtypeSet,
    /// Colors.
    pub colors: ColorSet,
    /// Power, for creatures.
    pub power: Option<i16>,
    /// Toughness, for creatures.
    pub toughness: Option<i16>,
    /// Loyalty, for planeswalkers.
    pub loyalty: Option<u16>,
    /// Damage marked this turn.
    pub damage: u16,
}

impl Characteristics {
    /// The projected characteristics of an object on the board.
    #[must_use]
    pub fn projected(object: &PublicObject) -> Self {
        Self {
            name: object.name.to_string(),
            types: object.types,
            supertypes: object.supertypes,
            subtypes: object.subtypes,
            colors: object.colors,
            power: object.power,
            toughness: object.toughness,
            loyalty: object.loyalty,
            damage: object.damage,
        }
    }
}

/// Does this printed text still describe an object called `name`?
///
/// The **clone guard**. A copy carries the copied name in its view while its
/// cardboard — and therefore its printing, and therefore this text — is still
/// the Clone's own, so the two disagree and only the name says what a player
/// is looking at. The same is true of a face-down permanent and of anything an
/// effect renamed. Comparing against *both* names is what makes it work in a
/// translated client: `name` is the served language and `english_name` is the
/// one the engine projects, and an ordinary card matches on the second.
#[must_use]
pub fn describes(text: &CardText, name: &str) -> bool {
    text.english_name == name || text.name == name
}

/// The name to write for an object whose projected name is `name`.
///
/// This is the **one** place a card name is translated, and it exists because
/// there were six others. Everything a player reads a name off — the stack's
/// title and its subtitle and its target chips, the combat line's aim and the
/// ends of a combat tally, the rows of the zone browser — reads
/// [`PublicObject::name`], which comes out of the compiled card registry and
/// is therefore always English. The localized name is one lookup away in the
/// catalog and was reached only by whatever happened to be building a whole
/// [`CardFace`], so a German client drew a German sentence under an English
/// title.
///
/// Falling back to the projected name is not a failure case. A token, an
/// emblem, a card whose text has not arrived yet and a card the seat may not
/// identify all have nothing else to be called, and [`describes`] deliberately
/// sends a clone the same way: the printing's name would be a lie about which
/// card is on the table.
#[must_use]
pub fn shown_name<'a>(name: &'a str, text: Option<&'a CardText>) -> &'a str {
    match text {
        Some(text) if describes(text, name) => &text.name,
        _ => name,
    }
}

/// What a card's cardboard says it is, out of the compiled registry.
///
/// [`Characteristics`] are what an object **is** right now, after every
/// continuous effect; this is what was **printed** on it. The pair answers
/// the one question the printed type line has to pass before it may be drawn:
/// did anything change this object's types? An animated land, a clone, a
/// changeling and a face-down creature all differ here, and none of them may
/// be described by the line on their own card.
///
/// Three bitsets and not a string, because the string form of that comparison
/// is only ever right in one language — see [`CardFace::build`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrintedTypes {
    /// Supertypes as printed (CR 205.4).
    pub supertypes: SupertypeSet,
    /// Card types as printed (CR 205.2).
    pub types: TypeSet,
    /// Subtypes as printed (CR 205.3).
    pub subtypes: SubtypeSet,
}

impl PrintedTypes {
    /// Whether `object` still has exactly the types it was printed with: if
    /// not, its face reads the line [`CardFace::from_object`] builds of the
    /// engine's English type words, which the caller then puts into the
    /// player's language (`type_names::type_line`, report 01a280a4).
    #[must_use]
    pub fn hold_for(self, object: &PublicObject) -> bool {
        self.still_hold(&Characteristics::projected(object))
    }

    /// Whether the object still has exactly the types it was printed with.
    fn still_hold(self, object: &Characteristics) -> bool {
        self.supertypes == object.supertypes
            && self.types == object.types
            && self.subtypes == object.subtypes
    }
}

impl CardFace {
    /// Builds the face for an object on the board.
    #[must_use]
    pub fn from_object(
        object: &PublicObject,
        printed_cost: Option<&ManaCost>,
        printed_types: Option<PrintedTypes>,
        text: Option<&CardText>,
    ) -> Self {
        Self::build(
            &Characteristics::projected(object),
            printed_cost,
            printed_types,
            text,
        )
    }

    /// Builds the face from characteristics.
    ///
    /// `printed_cost` and `printed_types` come from the compiled card registry
    /// and `text` from the gateway catalog; all three are optional, and the
    /// face degrades one field at a time rather than refusing to render.
    #[must_use]
    pub fn build(
        object: &Characteristics,
        printed_cost: Option<&ManaCost>,
        printed_types: Option<PrintedTypes>,
        text: Option<&CardText>,
    ) -> Self {
        // Is the object still the card the text describes? A clone, a
        // face-down creature, or anything that changed its name is not, and
        // then the printed prose does not belong to it.
        let text = text.filter(|t| describes(t, &object.name));

        let name = shown_name(&object.name, text).to_string();

        let cost = printed_cost.map_or_else(
            || {
                text.and_then(|t| ManaCost::try_parse(&t.mana_cost).ok())
                    .map_or_default(|c| c.symbols().collect())
            },
            |c| c.symbols().collect(),
        );

        // The printed type line is only usable when nothing changed the
        // object's types; otherwise it would contradict the board.
        //
        // Asked of the **types** and not of the two lines. Comparing the
        // strings was right in English and wrong everywhere else: the printed
        // line arrives translated (the catalog serves `printed_type_line`
        // where it has one) and the projected line is built out of the
        // engine's own English type words, so the two word sets can never be
        // equal in a German client and every card fell back — a Nistende
        // Falkentaube read `Creature — Bird` under its own name. The bitsets
        // say the same thing exactly, in no language at all.
        //
        // A card the registry cannot be asked about keeps the fallback: a
        // token has no printed line to be right or wrong about, and an
        // ability on the stack borrows its source's text but not its types.
        let type_line = match (text, printed_types) {
            (Some(t), Some(printed)) if !t.type_line.is_empty() && printed.still_hold(object) => {
                t.type_line.clone()
            }
            _ => projected_type_line(object),
        };

        let (body, text_pending) = if let Some(t) = text {
            (split_blocks(&t.oracle_text), false)
        } else if object.types.contains(TypeSet::DUNGEON)
            && let Some((dungeon, active_room)) =
                baylee_core::dungeon::Dungeon::from_public_name(&object.name)
        {
            (dungeon_blocks(dungeon, active_room), false)
        } else {
            (Vec::new(), true)
        };

        Self {
            name,
            cost,
            type_line,
            body,
            stats: stats(object),
            colors: object.colors,
            types: object.types,
            subtypes: object.subtypes,
            text_pending,
            credit: None,
        }
    }

    /// The rules blocks, without the reminders: what the band's keyword
    /// chips and a small card's one line are read from.
    pub fn rules(&self) -> impl Iterator<Item = &str> {
        self.body.iter().filter_map(|block| match block {
            TextBlock::Rules(text) => Some(text.as_str()),
            TextBlock::Reminder(_) => None,
        })
    }
}

/// Power/toughness for a creature, loyalty for a planeswalker.
fn stats(object: &Characteristics) -> Option<Stats> {
    if let (Some(power), Some(toughness)) = (object.power, object.toughness) {
        return Some(Stats::PowerToughness {
            power,
            toughness,
            damage: object.damage,
        });
    }
    object.loyalty.map(Stats::Loyalty)
}

/// Formats all rooms of a [`baylee_core::dungeon::Dungeon`], highlighting
/// `active_room` as a [`TextBlock::Rules`] block (`▶ [N/M] ...`) and placing
/// other rooms in [`TextBlock::Reminder`] blocks so the active room stands out
/// in full previews and is selected by [`CardFace::rules`] on compact plates.
fn dungeon_blocks(dungeon: baylee_core::dungeon::Dungeon, active_room: usize) -> Vec<TextBlock> {
    let rooms = dungeon.rooms();
    let effects = dungeon.room_effects();
    let total = rooms.len();
    rooms
        .iter()
        .zip(effects.iter())
        .enumerate()
        .map(|(idx, (&room_name, &effect_text))| {
            let next = dungeon.next(u8::try_from(idx).unwrap_or(u8::MAX));
            let arrows = if next.is_empty() {
                String::new()
            } else {
                let targets: Vec<&str> = next
                    .iter()
                    .filter_map(|&n| rooms.get(usize::from(n)).copied())
                    .collect();
                format!(" (→ {})", targets.join(" / "))
            };
            if idx == active_room {
                TextBlock::Rules(format!(
                    "▶ [{}/{}] {room_name} — {effect_text}{arrows}",
                    idx + 1,
                    total
                ))
            } else {
                TextBlock::Reminder(format!(
                    "[{}/{}] {room_name} — {effect_text}{arrows}",
                    idx + 1,
                    total
                ))
            }
        })
        .collect()
}

/// Builds a type line out of an object's projected characteristics.
///
/// Subtypes are grouped behind the type they belong to and in the same order,
/// which is what makes Dryad Arbor read `Land Creature — Forest Dryad` and not
/// `Land Creature — Dryad Forest`.
/// The English type line a permanent has **now**, where an effect changed
/// its card types from `printed`, and `None` where it did not: what its
/// label says about a creature card returned as a Treasure artifact
/// (report 01a27b3afa14, Vraska, the Silencer), a crewed Vehicle or an
/// animated land, none of which its print can say. Card types alone: a
/// subtype gained (a changeling, Maskwood Nexus) changes no row and is not
/// worth a label. A face-down permanent says nothing of what it was.
#[must_use]
pub fn changed_type_line(object: &PublicObject, printed: TypeSet) -> Option<String> {
    (object.types != printed && !object.status.is_face_down())
        .then(|| projected_type_line(&Characteristics::projected(object)))
}

pub(crate) fn projected_type_line(object: &Characteristics) -> String {
    let mut line = String::with_capacity(48);
    for word in object.supertypes.words() {
        line.push_str(word);
        line.push(' ');
    }
    let types: Vec<&str> = object.types.words().collect();
    line.push_str(&types.join(" "));

    let subs = subtype_words(object.types, object.subtypes);
    if !subs.is_empty() {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str("— ");
        line.push_str(&subs.join(" "));
    }
    line.trim().to_string()
}

/// The subtype words, grouped by kind in printed type order.
fn subtype_words(types: TypeSet, subtypes: SubtypeSet) -> Vec<String> {
    if subtypes.is_empty() {
        return Vec::new();
    }
    // Changeling (CR 702.73) sets every creature type at once. Printing three
    // hundred of them is useless to a player and would blow up the layout, so
    // the whole block collapses to the phrase the rules themselves use.
    let all_creature_types = subtypes.contains_all(SubtypeSet::EVERY_CREATURE_TYPE);

    let mut out = Vec::new();
    for (mask, kind) in type_kind_order() {
        if !types.contains(mask) {
            continue;
        }
        if kind == SubtypeKind::Creature && all_creature_types {
            out.push("All creature types".to_string());
            continue;
        }
        for id in subtypes.iter() {
            // `Some(kind)`, because an id this build has no name for has no
            // kind either (#43): a host written later assigns numbers past
            // this table, and the old `kind()` answered those with the last
            // kind in the list rather than with nothing.
            if subtypes::kind(id) == Some(kind)
                && let Some(name) = subtypes::name(id)
            {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// Which subtype kind belongs to which card type, in printed order.
fn type_kind_order() -> [(TypeSet, SubtypeKind); 7] {
    [
        (TypeSet::ARTIFACT, SubtypeKind::Artifact),
        (TypeSet::ENCHANTMENT, SubtypeKind::Enchantment),
        (TypeSet::LAND, SubtypeKind::Land),
        (TypeSet::CREATURE, SubtypeKind::Creature),
        (TypeSet::PLANESWALKER, SubtypeKind::Planeswalker),
        (
            TypeSet::INSTANT
                .union(TypeSet::SORCERY)
                .union(TypeSet::KINDRED),
            SubtypeKind::Spell,
        ),
        (TypeSet::BATTLE, SubtypeKind::Battle),
    ]
}

/// Splits oracle text into rules and reminder blocks.
///
/// Paragraphs are newline-separated on Scryfall; within a paragraph, anything
/// in parentheses is reminder text. Nesting does not occur in printed text, so
/// a depth counter is enough and an unbalanced parenthesis degrades to rules
/// text rather than swallowing the rest of the card.
///
/// Public for the client's two draws that have no [`CardFace`] to take a
/// body off: the slip under the hover preview, which draws what a *spell* on
/// the stack is about to do from the printing it already holds, and
/// `cardtext::sentence`, which splits one sentence of it for an **ability**
/// — the same split, so a row and its card agree where reminder text starts.
#[must_use]
pub fn split_blocks(oracle: &str) -> Vec<TextBlock> {
    let mut blocks = Vec::new();
    for paragraph in oracle.split('\n') {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            continue;
        }
        let mut buffer = String::new();
        let mut depth = 0usize;
        for ch in paragraph.chars() {
            match ch {
                '(' if depth == 0 => {
                    push_block(&mut blocks, &mut buffer, false);
                    depth = 1;
                }
                '(' => depth += 1,
                ')' if depth == 1 => {
                    push_block(&mut blocks, &mut buffer, true);
                    depth = 0;
                }
                ')' if depth > 1 => depth -= 1,
                _ => buffer.push(ch),
            }
        }
        // An unclosed parenthesis leaves depth > 0; the tail is still text the
        // player needs to read, so it is kept rather than dropped.
        push_block(&mut blocks, &mut buffer, depth > 0);
    }
    blocks
}

/// Flushes the buffer into a block, dropping it when it holds only spacing.
fn push_block(blocks: &mut Vec<TextBlock>, buffer: &mut String, reminder: bool) {
    let text = buffer.trim().to_string();
    buffer.clear();
    if text.is_empty() {
        return;
    }
    blocks.push(if reminder {
        TextBlock::Reminder(text)
    } else {
        TextBlock::Rules(text)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::token;
    use baylee_core::types::SupertypeSet;

    fn text(name: &str, type_line: &str, oracle: &str) -> CardText {
        CardText {
            lang: "en".to_string(),
            name: name.to_string(),
            type_line: type_line.to_string(),
            oracle_text: oracle.to_string(),
            mana_cost: "{1}{W}".to_string(),
            english_name: name.to_string(),
        }
    }

    /// The registry's answer for a fixture nothing has changed: the types it
    /// is standing there with are the types it was printed with.
    fn as_printed(obj: &PublicObject) -> PrintedTypes {
        PrintedTypes {
            supertypes: obj.supertypes,
            types: obj.types,
            subtypes: obj.subtypes,
        }
    }

    /// The fixture names a real card, so it has to name it as the printing
    /// does: Ondu Cleric is a **Kor** Cleric Ally, and said Human here for as
    /// long as the card's own file did. Nothing failed — the fixture supplies
    /// both halves of its own comparison — which is exactly why a wrong word
    /// could sit in it. `xtask validate` now asks the printing.
    /// A bare set of characteristics with the three fields a type line is
    /// made of.
    fn typed(
        supertypes: SupertypeSet,
        types: TypeSet,
        subtypes: &[baylee_core::ids::SubtypeId],
    ) -> Characteristics {
        let mut set = SubtypeSet::EMPTY;
        for id in subtypes {
            set.insert(*id);
        }
        Characteristics {
            supertypes,
            types,
            subtypes: set,
            ..Characteristics::default()
        }
    }

    /// **A supertype is printed in front of the types and the em dash only
    /// appears when something is behind it.** That the subtypes group behind
    /// their own type is [`subtypes_follow_the_type_they_belong_to`]; this is
    /// the rest of the line, which nothing named.
    ///
    /// The dash half is the one worth pinning: `projected_type_line` decides
    /// it from the words it produced rather than from the subtype *set*, so a
    /// permanent carrying a subtype it no longer has a type for still reads
    /// `Land` and never `Land —`.
    #[test]
    fn a_supertype_leads_the_line_and_an_empty_tail_prints_no_dash() {
        use baylee_core::generated::subtypes::land;

        assert_eq!(
            projected_type_line(&typed(
                SupertypeSet::LEGENDARY,
                TypeSet::LAND,
                &[land::FOREST],
            )),
            "Legendary Land — Forest",
            "a supertype is printed before the types and never behind the dash"
        );
        assert_eq!(
            projected_type_line(&typed(SupertypeSet::EMPTY, TypeSet::ARTIFACT, &[])),
            "Artifact",
            "and nothing behind the dash means no dash"
        );
        assert_eq!(
            projected_type_line(&typed(
                SupertypeSet::BASIC,
                TypeSet::LAND,
                &[land::MOUNTAIN]
            )),
            "Basic Land — Mountain"
        );
    }

    /// A subtype whose own type is no longer there is **not printed**, which
    /// is the case an animated land makes: the creature types a Dryad Arbor
    /// carries have nothing over them the moment it stops being a creature,
    /// and a line reading `Land — Dryad` is a permanent no player can parse.
    ///
    /// Pinned as what the renderer does rather than as a rules claim — the
    /// grouping is by the types present, and this is the same walk seen from
    /// the other side.
    #[test]
    fn a_subtype_with_no_type_over_it_is_left_off_the_line() {
        use baylee_core::generated::subtypes::{creature, land};

        assert_eq!(
            projected_type_line(&typed(
                SupertypeSet::EMPTY,
                TypeSet::LAND,
                &[creature::DRYAD, land::FOREST],
            )),
            "Land — Forest",
            "the creature half of Dryad Arbor, with the creature type gone"
        );
        assert_eq!(
            projected_type_line(&typed(
                SupertypeSet::EMPTY,
                TypeSet::LAND,
                &[creature::DRYAD]
            )),
            "Land",
            "and with nothing left to print behind the dash, no dash"
        );
    }

    /// The changeling phrase (CR 702.73) is **one kind's worth of the line
    /// and not the whole of it**, and it is printed only when the set really
    /// holds every creature type.
    ///
    /// That a plain changeling collapses is
    /// [`changeling_collapses_instead_of_printing_three_hundred_types`]; what
    /// is left unsaid there is the pair of cases on either side of it. A
    /// changeling that is also a land keeps its land subtype in front of the
    /// phrase, because the collapse replaces the creature block alone — and
    /// one Shapeshifter is one word, which is the assertion that tells
    /// `contains_all` apart from "has any creature type at all".
    #[test]
    fn the_changeling_phrase_replaces_one_block_and_only_when_it_is_earned() {
        use baylee_core::generated::subtypes::{creature, land};

        let mut all = Characteristics {
            types: TypeSet::LAND.union(TypeSet::CREATURE),
            subtypes: SubtypeSet::ALL_CREATURE,
            ..Characteristics::default()
        };
        all.subtypes.insert(land::FOREST);
        assert_eq!(
            projected_type_line(&all),
            "Land Creature — Forest All creature types"
        );

        assert_eq!(
            projected_type_line(&typed(
                SupertypeSet::EMPTY,
                TypeSet::CREATURE,
                &[creature::SHAPESHIFTER]
            )),
            "Creature — Shapeshifter",
            "one creature type is one word, not the phrase"
        );
    }

    #[test]
    fn a_plain_creature_reads_like_its_printed_card() {
        let mut obj = token(1, 0, "Ondu Cleric", 1, 1);
        obj.supertypes = SupertypeSet::EMPTY;
        obj.subtypes = SubtypeSet::from_slice(&[
            subtypes::creature::KOR,
            subtypes::creature::CLERIC,
            subtypes::creature::ALLY,
        ]);
        let t = text("Ondu Cleric", "Creature — Kor Cleric Ally", "Whenever...");
        let face = CardFace::from_object(
            &obj,
            Some(&baylee_core::mana!("{1}{W}")),
            Some(as_printed(&obj)),
            Some(&t),
        );

        assert_eq!(face.name, "Ondu Cleric");
        assert_eq!(face.type_line, "Creature — Kor Cleric Ally");
        assert_eq!(face.cost.len(), 2);
        assert!(!face.text_pending);
        assert_eq!(
            face.stats,
            Some(Stats::PowerToughness {
                power: 1,
                toughness: 1,
                damage: 0
            })
        );
    }

    /// The whole point of the projection: an animated land is a creature on
    /// the board, and its face has to say so even though the printed card is
    /// a land with no power at all.
    #[test]
    fn an_animated_land_reads_as_the_creature_it_became() {
        let mut obj = token(2, 0, "Forest", 4, 4);
        obj.types = TypeSet::LAND.union(TypeSet::CREATURE);
        obj.subtypes =
            SubtypeSet::from_slice(&[subtypes::land::FOREST, subtypes::creature::ELEMENTAL]);
        // The catalog still describes the printed land, and so does the
        // registry: `Basic Land — Forest` is what the cardboard says, and the
        // types no longer match it.
        let t = text("Forest", "Basic Land — Forest", "({T}: Add {G}.)");
        let printed = PrintedTypes {
            supertypes: SupertypeSet::BASIC,
            types: TypeSet::LAND,
            subtypes: SubtypeSet::from_slice(&[subtypes::land::FOREST]),
        };
        let face = CardFace::from_object(&obj, None, Some(printed), Some(&t));

        assert_eq!(face.type_line, "Land Creature — Forest Elemental");
    }

    /// The same refusal in a language where it is the only thing standing
    /// between a player and a lie.
    ///
    /// The guard used to compare the two *strings*, which meant a German
    /// client refused every printed line and this animated Wald read like an
    /// animated Wald by accident. Now the German line is taken whenever the
    /// types still hold, so the refusal here has to come from the types.
    #[test]
    fn a_localized_line_is_refused_when_something_changed_the_types() {
        let mut obj = token(11, 0, "Wald", 4, 4);
        obj.types = TypeSet::LAND.union(TypeSet::CREATURE);
        obj.supertypes = SupertypeSet::BASIC;
        obj.subtypes =
            SubtypeSet::from_slice(&[subtypes::land::FOREST, subtypes::creature::ELEMENTAL]);
        let mut t = text("Wald", "Basisland — Wald", "({T}: Erzeuge {G}.)");
        t.lang = "de".to_string();
        t.english_name = "Forest".to_string();
        let printed = PrintedTypes {
            supertypes: SupertypeSet::BASIC,
            types: TypeSet::LAND,
            subtypes: SubtypeSet::from_slice(&[subtypes::land::FOREST]),
        };
        let face = CardFace::from_object(&obj, None, Some(printed), Some(&t));

        assert_eq!(face.name, "Wald", "the name is the card@ own either way");
        assert_eq!(face.type_line, "Basic Land Creature — Forest Elemental");
    }

    /// Subtypes group behind their own type, in the type's printed order —
    /// Dryad Arbor is `Land Creature — Forest Dryad`, never the reverse.
    #[test]
    fn subtypes_follow_the_type_they_belong_to() {
        let mut obj = token(3, 0, "Dryad Arbor", 1, 1);
        obj.types = TypeSet::LAND.union(TypeSet::CREATURE);
        obj.subtypes = SubtypeSet::from_slice(&[subtypes::creature::DRYAD, subtypes::land::FOREST]);
        let face = CardFace::from_object(&obj, None, None, None);
        assert_eq!(face.type_line, "Land Creature — Forest Dryad");
    }

    /// Changeling sets every creature type; printing them would be unreadable
    /// and would wreck any layout.
    #[test]
    fn changeling_collapses_instead_of_printing_three_hundred_types() {
        let mut obj = token(4, 0, "Woodland Changeling", 2, 2);
        obj.subtypes = SubtypeSet::ALL_CREATURE;
        let face = CardFace::from_object(&obj, None, None, None);
        assert_eq!(face.type_line, "Creature — All creature types");
    }

    /// A clone carries the copied name; the original's rules text must not be
    /// printed over it.
    #[test]
    fn text_is_dropped_when_the_object_is_no_longer_that_card() {
        let obj = token(5, 0, "Serra Angel", 4, 4);
        let t = text(
            "Clone",
            "Creature — Shapeshifter",
            "You may have Clone enter...",
        );
        let face = CardFace::from_object(&obj, None, Some(as_printed(&obj)), Some(&t));

        assert_eq!(face.name, "Serra Angel");
        assert!(face.body.is_empty());
        assert!(face.text_pending);
    }

    #[test]
    fn reminder_text_is_separated_from_rules_text() {
        let obj = token(6, 0, "Flier", 2, 2);
        let t = text(
            "Flier",
            "Creature — Bird",
            "Flying (This creature can't be blocked except by creatures with flying or reach.)\nVigilance",
        );
        let face = CardFace::from_object(&obj, None, Some(as_printed(&obj)), Some(&t));

        assert_eq!(
            face.body,
            vec![
                TextBlock::Rules("Flying".to_string()),
                TextBlock::Reminder(
                    "This creature can't be blocked except by creatures with flying or reach."
                        .to_string()
                ),
                TextBlock::Rules("Vigilance".to_string()),
            ]
        );
    }

    /// An unbalanced parenthesis is a data bug, but losing the rest of a
    /// card's text over it would be a gameplay bug.
    #[test]
    fn an_unclosed_parenthesis_keeps_its_text() {
        let obj = token(7, 0, "Broken", 1, 1);
        let t = text("Broken", "Creature — Ox", "Trample (this never closes");
        let face = CardFace::from_object(&obj, None, Some(as_printed(&obj)), Some(&t));
        assert_eq!(face.body.len(), 2);
        assert_eq!(face.body[0], TextBlock::Rules("Trample".to_string()));
        assert_eq!(face.body[1].text(), "this never closes");
    }

    /// Without catalog text the face still has to be drawable — that is the
    /// offline and first-launch case, not an error state.
    #[test]
    fn a_face_without_catalog_text_still_carries_everything_the_view_knows() {
        let mut obj = token(8, 0, "Grizzly Bears", 2, 2);
        obj.subtypes = SubtypeSet::from_slice(&[subtypes::creature::BEAR]);
        let face = CardFace::from_object(&obj, Some(&baylee_core::mana!("{1}{G}")), None, None);

        assert_eq!(face.name, "Grizzly Bears");
        assert_eq!(face.type_line, "Creature — Bear");
        assert_eq!(face.cost.len(), 2);
        assert!(face.text_pending);
        assert!(face.body.is_empty());
    }

    #[test]
    fn a_planeswalker_shows_loyalty_instead_of_power() {
        let mut obj = token(9, 0, "Teferi", 0, 0);
        obj.types = TypeSet::PLANESWALKER;
        obj.power = None;
        obj.toughness = None;
        obj.loyalty = Some(4);
        obj.subtypes = SubtypeSet::from_slice(&[subtypes::planeswalker::TEFERI]);
        let face = CardFace::from_object(&obj, None, None, None);

        assert_eq!(face.type_line, "Planeswalker — Teferi");
        assert_eq!(face.stats, Some(Stats::Loyalty(4)));
    }

    #[test]
    fn a_wire_entry_becomes_the_model_the_renderer_uses() {
        let entry = CardTextEntry {
            oracle_id: String::new(),
            layout: String::new(),
            scryfall_id: "id".to_string(),
            lang: "en".to_string(),
            faces: vec![FaceText {
                printed: None,
                name: "Forest".to_string(),
                english_name: "Forest".to_string(),
                type_line: "Basic Land — Forest".to_string(),
                oracle_text: "({T}: Add {G}.)".to_string(),
                mana_cost: String::new(),
            }],
            candidates: Vec::new(),
        };
        let text = CardText::of(&entry, 0).expect("face 0 exists");
        assert_eq!(text.name, "Forest");
        assert_eq!(text.lang, "en");
        assert!(CardText::of(&entry, 1).is_none());
    }

    /// The localized line is kept only while it still describes the object.
    #[test]
    fn a_localized_type_line_survives_when_nothing_changed_the_types() {
        let mut obj = token(10, 0, "Wald", 0, 0);
        obj.types = TypeSet::LAND;
        obj.power = None;
        obj.toughness = None;
        obj.supertypes = SupertypeSet::BASIC;
        obj.subtypes = SubtypeSet::from_slice(&[subtypes::land::FOREST]);
        let mut t = text("Wald", "Basisland — Wald", "({T}: Erzeuge {G}.)");
        t.lang = "de".to_string();
        t.english_name = "Forest".to_string();
        // The object shows the localized name, which is how the client knows
        // it is still that card.
        let face = CardFace::from_object(&obj, None, Some(as_printed(&obj)), Some(&t));
        assert_eq!(face.name, "Wald");
        // What the test was named for and never asked. It could not have
        // asked it: the guard compared the German line against an English one
        // built from the engine's own type words, so this read
        // `Basic Land — Forest` under a card called Wald — which is the whole
        // of V7, and it was sitting inside a test whose title claims the
        // opposite.
        assert_eq!(face.type_line, "Basisland — Wald");
    }

    /// The whole of V1 in one assertion: a translated client showed a German
    /// sentence under an English title, because six places read the
    /// projection and only [`CardFace`] ever reached the catalog.
    #[test]
    fn a_card_is_named_in_the_language_it_was_printed_in() {
        let mut german = text("Gefluteter Strand", "Land", "");
        german.lang = "de".to_string();
        german.english_name = "Flooded Strand".to_string();

        assert_eq!(
            shown_name("Flooded Strand", Some(&german)),
            "Gefluteter Strand"
        );
        // Already translated — a client asking twice must not lose the name.
        assert_eq!(
            shown_name("Gefluteter Strand", Some(&german)),
            "Gefluteter Strand"
        );
        // Nothing arrived yet, and a token that has no printing at all.
        assert_eq!(shown_name("Flooded Strand", None), "Flooded Strand");
    }

    /// The clone guard, which is the reason the lookup cannot simply be
    /// "whatever the printing says": a Clone carries its own cardboard into
    /// every zone, so the printing beside it is the *Clone's* and naming the
    /// object after it would be a lie about what is on the table.
    #[test]
    fn a_copy_keeps_the_name_it_copied() {
        let mut german = text("Klon", "Kreatur — Gestaltwandler", "");
        german.lang = "de".to_string();
        german.english_name = "Clone".to_string();

        assert!(describes(&german, "Clone"));
        assert!(describes(&german, "Klon"));
        assert!(!describes(&german, "Snapcaster Mage"));
        assert_eq!(
            shown_name("Snapcaster Mage", Some(&german)),
            "Snapcaster Mage"
        );
    }

    #[test]
    fn a_dungeon_face_lists_every_room_and_highlights_the_active_one() {
        let mut obj = token(20, 0, "Lost Mine of Phandelver — Goblin Lair", 0, 0);
        obj.types = TypeSet::DUNGEON;
        obj.power = None;
        obj.toughness = None;
        let face = CardFace::from_object(&obj, None, None, None);

        assert!(!face.text_pending);
        assert_eq!(face.type_line, "Dungeon");
        assert_eq!(face.body.len(), 7);
        // Active room (room 1, Goblin Lair) is the sole Rules block and prefixed with ▶.
        let rules: Vec<&str> = face.rules().collect();
        assert_eq!(
            rules,
            vec![
                "▶ [2/7] Goblin Lair — Create a 1/1 red Goblin creature token. (→ Storeroom / Dark Pool)"
            ]
        );
        // Other rooms are Reminder blocks so they render dimmed/italic in full preview.
        assert_eq!(
            face.body[0],
            TextBlock::Reminder(
                "[1/7] Cave Entrance — Scry 1. (→ Goblin Lair / Mine Tunnels)".to_string()
            )
        );
    }
}
