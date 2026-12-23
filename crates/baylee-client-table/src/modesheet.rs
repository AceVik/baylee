//! The cast chooser of a spell that chooses more than one mode: one row per
//! mode with a box to tick, and one row that casts what is ticked.
//!
//! [`baylee_client_core::modepick`] is the arithmetic and says why. This is
//! where it meets the two ways the question arrives, the same two the cast
//! sheet already reads (`hud::sheet`'s `cast_opening`): this client's own
//! [`crate::CastMenu`], asked before any mana is floated, and the engine's
//! own `Prompt::CastMode`, asked when nothing here got there first (a spell
//! cast for free, or from a pile). Both are read here, so the sheet, the
//! keys and the click take one shape whichever it was.

use baylee_client_core::interaction::Prompt;
use baylee_client_core::modepick::{ModeSets, Ticks};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{CastModeDesc, CastModeKind};

use crate::Duel;

/// One row of the sheet, in the order it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastRow {
    /// Mode `i`, ticked or not.
    Tick(usize),
    /// Another way to cast or act on the card (a suspend row, an alternative
    /// cost): the option it answers, by its index in the prompt.
    Way(usize),
    /// Cast what is ticked.
    Cast,
}

impl CastRow {
    /// Whether a digit names this row: every row but the one that casts,
    /// which carries the confirm key instead.
    #[must_use]
    pub const fn numbered(self) -> bool {
        !matches!(self, Self::Cast)
    }
}

/// The standing "choose one or more" chooser, read fresh.
#[derive(Clone, Debug)]
pub struct ModeSheet {
    /// The card being cast.
    pub card: ObjectId,
    /// Whether the engine asked it rather than this client.
    pub engine: bool,
    /// The prompt's options, as the sheet draws them.
    pub options: Vec<CastModeDesc>,
    /// The sets of modes among them.
    pub sets: ModeSets,
    /// How many modes the card prints.
    pub modes: usize,
    /// The face whose modes these are, and the modes as it prints them,
    /// where the card is known ([`spell_face`]).
    pub printed: Option<(usize, &'static [baylee_cards_dsl::SpellMode])>,
    /// Whether they are a triggered ability's modes: nothing is cast.
    pub trigger: bool,
    /// The rows, in the order they are drawn.
    pub rows: Vec<CastRow>,
    /// What is ticked and where the cursor stands.
    pub ticks: Ticks,
}

impl ModeSheet {
    /// The words of the row that takes what is ticked. A triggered ability's
    /// modes are not cast: its row confirms them, or chooses none. A spell
    /// cast with nothing ticked says so, where the card allows that: it is
    /// spent and does nothing.
    #[must_use]
    pub fn take_words(&self) -> baylee_client_core::i18n::Phrase {
        use baylee_client_core::i18n::Phrase;
        let none = self.ticks.set == 0 && self.answer().is_some();
        match (self.trigger, none) {
            (false, false) => Phrase::CastNormally,
            (false, true) => Phrase::CastWithoutModes,
            (true, true) => Phrase::BrowseNone,
            (true, false) => Phrase::BrowseConfirm,
        }
    }

    /// The option the ticks are, if they are one the engine offered.
    #[must_use]
    pub fn answer(&self) -> Option<usize> {
        self.sets.answer(self.ticks.set)
    }

    /// Whether mode `mode` is ticked.
    #[must_use]
    pub const fn ticked(&self, mode: usize) -> bool {
        mode < u8::BITS as usize && self.ticks.set & (1 << mode) != 0
    }

    /// Whether mode `mode` may be ticked or unticked now.
    #[must_use]
    pub fn open(&self, mode: usize) -> bool {
        self.ticked(mode) || self.sets.may_tick(self.ticks.set, mode)
    }

    /// The face whose modes the tick rows are: the front where the card is
    /// not known.
    #[must_use]
    pub fn face(&self) -> usize {
        self.printed.map_or(0, |(face, _)| face)
    }

    /// What mode `mode` adds to the price, as its row draws it. The first
    /// mode of an escalate spell adds nothing (CR 702.120a), so its cost
    /// stands on a row only beside another ticked one.
    #[must_use]
    pub fn extra(&self, mode: usize) -> Option<String> {
        let modes = self.printed?.1;
        let alone = u8::try_from(mode)
            .ok()
            .and_then(|m| 1_u8.checked_shl(u32::from(m)))
            .is_none_or(|bit| self.ticks.set & !bit == 0);
        if alone && modes.get(mode)?.escalate {
            return None;
        }
        mode_extra(modes, mode)
    }

    /// The row the cursor stands on, kept inside the list.
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.ticks.cursor.min(self.rows.len().saturating_sub(1))
    }

    /// The row a digit names: the `n`th numbered row, from one.
    #[must_use]
    pub fn row_of_digit(&self, digit: u32) -> Option<usize> {
        let nth = usize::try_from(digit.checked_sub(1)?).ok()?;
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.numbered())
            .nth(nth)
            .map(|(at, _)| at)
    }

    /// The price the cast row names: the ticked set's, else the cheapest
    /// offered set's, so the row says what casting it costs before anything
    /// is ticked and never jumps to nothing.
    #[must_use]
    pub fn cost(&self) -> Option<baylee_core::mana::ManaCost> {
        self.answer()
            .and_then(|at| self.options.get(at))
            .or_else(|| {
                self.options
                    .iter()
                    .filter(|o| matches!(o.kind, CastModeKind::Modes(_)))
                    .min_by_key(|o| o.cost.cmc())
            })
            .map(|o| o.cost)
    }
}

/// The cast question standing for this seat, from whichever end asked it:
/// this client's own menu first, as everywhere (`input::pick_choice`), then
/// the engine's own while it is this seat's to answer.
#[must_use]
pub fn standing_cast(duel: &Duel) -> Option<(Prompt, bool)> {
    duel.cast_menu
        .as_ref()
        .map(|menu| (menu.prompt(), false))
        .or_else(|| {
            let interaction = duel
                .interaction
                .as_ref()
                .filter(|_| duel.is_my_turn_to_act())?;
            let prompt = interaction.prompt();
            crate::hud::casts_beside_card(&prompt).then_some((prompt, true))
        })
}

/// The standing chooser, when its question offers sets of modes.
#[must_use]
pub fn standing(duel: &Duel) -> Option<ModeSheet> {
    let (prompt, engine) = standing_cast(duel)?;
    let Prompt::CastMode { object, options } = prompt else {
        return None;
    };
    let sets = ModeSets::of_options(&options)?;
    let shown = shown_face(duel, object);
    let spell = shown.and_then(|(def, face)| spell_face(def, face));
    let ability = shown.and_then(|(def, face)| trigger_face(def, face, &options));
    let trigger = engine
        && spell.is_none()
        && shown.is_some_and(|(def, _)| {
            (0..def.faces.len().max(1))
                .flat_map(|face| def.abilities_for_face(face))
                .any(|ability| ability.several_trigger_modes().is_some())
        });
    let printed = spell.or(ability);
    let modes = printed.map_or_else(
        || sets.reach().bit_width() as usize,
        |(_, modes)| modes.len().min(u8::BITS as usize),
    );
    let mut rows: Vec<CastRow> = (0..modes).map(CastRow::Tick).collect();
    rows.extend(
        options
            .iter()
            .enumerate()
            // A mode on its own is a tick too, where the kicker allows more.
            .filter(|(_, o)| !matches!(o.kind, CastModeKind::Modes(_) | CastModeKind::Mode(_)))
            .map(|(at, _)| CastRow::Way(at)),
    );
    // This client's own suspend row stands after its casting rows, at the
    // index the cast sheet gives it (`CastMenu::row_count`).
    if !engine
        && let Some(menu) = duel.cast_menu.as_ref()
        && menu.suspend_cost.is_some()
    {
        rows.push(CastRow::Way(menu.modes.len()));
    }
    rows.push(CastRow::Cast);
    let ticks = duel.mode_ticks.for_card(object, &sets);
    Some(ModeSheet {
        card: object,
        engine,
        options,
        sets,
        modes,
        printed,
        trigger,
        rows,
        ticks,
    })
}

/// The card whose modes the sheet ticks, and the face it shows.
fn shown_face(
    duel: &Duel,
    object: ObjectId,
) -> Option<(&'static baylee_cards_dsl::CardDef, usize)> {
    // The card and the face it shows from one reading, in the order
    // `choices::cast_card` reads the card: the rules the object answers to,
    // else what is known of it.
    let view = duel.view.as_ref()?;
    let (card, shown) = match view.object(object).and_then(|o| o.rules) {
        Some(rules) => (rules.card, rules.face),
        None => baylee_client_core::decision::known_cards(view)
            .find(|c| c.id == object)
            .map(|c| c.card)
            .or_else(|| view.object(object).and_then(|o| o.card))
            .map(|card| (card.index, card.face))?,
    };
    Some((baylee_cards::by_index(card)?, usize::from(shown)))
}

/// The face whose triggered ability chooses several modes, and its modes,
/// read as [`spell_face`] reads a spell's.
///
/// The question names the permanent and not which of its abilities asks (the
/// wire is frozen), so the ability is the one that can have made these
/// `options`. Where two can and their modes are not the same, neither is
/// named, and neither is one behind another modal ability of the face, whose
/// sentences are the ones the card data holds
/// ([`baylee_cards::lines::face_modes`]): a row without words is better than
/// another ability's words.
pub(crate) fn trigger_face(
    def: &baylee_cards_dsl::CardDef,
    shown: usize,
    options: &[CastModeDesc],
) -> Option<(usize, &'static [baylee_cards_dsl::SpellMode])> {
    let modal = |face: usize| {
        let mut asking = def
            .abilities_for_face(face)
            .iter()
            .filter_map(baylee_cards_dsl::AbilityDef::several_trigger_modes)
            .filter(|(modes, choose)| offers(modes, choose, options))
            .map(|(modes, _)| modes);
        let first = asking.next()?;
        let named = baylee_cards::lines::face_modes(def.abilities_for_face(face)) == first;
        (named && asking.all(|other| other == first)).then_some((face, first))
    };
    modal(shown).or_else(|| (0..def.faces.len().max(1)).find_map(modal))
}

/// Whether an ability with these modes can have offered `options`.
fn offers(
    modes: &[baylee_cards_dsl::SpellMode],
    choose: &baylee_cards_dsl::TriggerModes,
    options: &[CastModeDesc],
) -> bool {
    let printed = u32::try_from(modes.len()).unwrap_or(u32::MAX);
    // A counted number ("up to X") is not known here.
    let counted = match choose.max {
        baylee_cards_dsl::Amount::Fixed(most) => Some(most.min(printed)),
        _ => None,
    };
    let least = choose.min.map_or(counted.unwrap_or(0), u32::from);
    options.iter().all(|option| match option.kind {
        CastModeKind::Modes(0) => choose.optional || choose.min == Some(0),
        CastModeKind::Modes(set) => {
            set.bit_width() <= printed
                && (least..=counted.unwrap_or(printed)).contains(&set.count_ones())
        }
        _ => false,
    })
}

/// The face whose modal spell a sheet's sets of modes are, and its modes:
/// the face the card shows if that face prints one, else the first face
/// that does.
///
/// A `CastModeKind::Modes` option names no face (and the wire is frozen),
/// so the face is read off the card. Most such spells are a front face's,
/// but this client's own chooser offers the sets of the face a card in hand
/// shows (`castmodes::reachable_modes`), and the engine offers those of a
/// transforming back face it casts from exile (`cast_wizard::transformed`),
/// whose front shows. Reading the front whatever was cast drew the front's
/// row count and spree prices for the back's spell (review of 16.12.2026).
/// A card with a modal spell on both faces cast by its back from exile
/// would still read the front: nothing on the wire says which it is.
#[must_use]
pub fn spell_face(
    def: &baylee_cards_dsl::CardDef,
    shown: usize,
) -> Option<(usize, &'static [baylee_cards_dsl::SpellMode])> {
    let modal = |face: usize| {
        def.abilities_for_face(face)
            .iter()
            .find_map(baylee_cards_dsl::AbilityDef::modal_spell)
            .map(|(modes, _, _)| (face, modes))
    };
    modal(shown).or_else(|| (0..def.faces.len().max(1)).find_map(modal))
}

/// What mode `mode` of `modes` adds to the price, as its row draws it
/// (spree's "+ {1}", CR 702.172a), or nothing for a mode that adds nothing.
#[must_use]
pub fn mode_extra(modes: &[baylee_cards_dsl::SpellMode], mode: usize) -> Option<String> {
    let extra = modes.get(mode)?.additional_cost?;
    (extra != baylee_core::mana::ManaCost::ZERO).then(|| format!("+ {extra}"))
}
