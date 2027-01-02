//! Reusable rich `DeckPicker` widget shared across Ranked, Play ("Change deck")
//! and Room seat deck selection.
//!
//! Shows deck artwork / commander portrait, color identity pips & subtle
//! identity gradient, format pill, card & sideboard counts, legality / rank
//! badges, search / color filter / sort controls, and smooth hover/sheen
//! animations. In Ranked, automatically filters decks to the active format.
use super::field::{FieldLook, FieldTail};
use super::{Field, LobbyState, Press, SharedPress, parts};
use crate::ambience::{Feel, FeelBorder, FeelShadow};
use crate::hud::{glyph, icon_tf, tf_bold};
use crate::shellkit::{
    Role,
    controls::{self, Kit, Live, Weight},
    px_fixed,
    sheen::Sheen,
    surfaces, tokens,
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::{DeckSummary, shelf};
use bevy::prelude::*;

/// Color filter bitmask constants (W/U/B/R/G/C).
pub(crate) const COLOR_W: u8 = 1 << 0;
pub(crate) const COLOR_U: u8 = 1 << 1;
pub(crate) const COLOR_B: u8 = 1 << 2;
pub(crate) const COLOR_R: u8 = 1 << 3;
pub(crate) const COLOR_G: u8 = 1 << 4;
pub(crate) const COLOR_C: u8 = 1 << 5;

// Same WUBRGC order as the deck builder, including translated hover text.
const COLOR_BITS: [u8; 6] = [COLOR_W, COLOR_U, COLOR_B, COLOR_R, COLOR_G, COLOR_C];

/// Colourless is a separate identity. Combining it with a colour can
/// never match a deck, so switching groups clears the other selection.
pub(super) fn toggle_color(mask: u8, bit: u8) -> u8 {
    if bit == COLOR_C {
        if mask == COLOR_C { 0 } else { COLOR_C }
    } else {
        (mask & !COLOR_C) ^ bit
    }
}

/// Persistent filter/sort state shared by the reusable `DeckPicker` widget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct State {
    pub(crate) sort: shelf::Sort,
    /// Bitmask of required mana colors (`COLOR_*`); `0` matches every identity.
    pub(crate) color_mask: u8,
    /// Hide illegal or gateway-blocked decks when enabled.
    pub(crate) only_legal: bool,
    /// Hide decks of another format than the table's, where a room asks.
    pub(crate) only_fitting: bool,
    /// The page of a list too long for one, counted from 0.
    pub(crate) page: usize,
    /// Bumped whenever filter/sort changes so retained screens (Ranked) repaint.
    pub(crate) revision: u64,
    /// Keep a library search independent from a transient selection dialog.
    pub(crate) previous_search: Option<String>,
}

/// Open a new selection with the caller's filters, preserving the shelf's search.
pub(super) fn begin(state: &mut LobbyState, scroll: &mut super::Scrolled, mut initial: State) {
    initial.previous_search = state
        .deck_picker
        .previous_search
        .take()
        .or_else(|| Some(state.lobby.field(Field::DeckSearch).to_owned()));
    initial.revision = state.deck_picker.revision.wrapping_add(1);
    state.deck_picker = initial;
    state.lobby.park_caret();
    state.lobby.set_field(Field::DeckSearch, "");
    scroll.set(super::List::DeckPicker, 0.0);
}

/// Return to the shelf without carrying modal filters or a live caret over.
pub(super) fn finish(state: &mut LobbyState) {
    if let Some(search) = state.deck_picker.previous_search.take() {
        state.lobby.park_caret();
        state.lobby.set_field(Field::DeckSearch, &search);
    }
    state.deck_picker = State {
        revision: state.deck_picker.revision.wrapping_add(1),
        ..State::default()
    };
}

impl State {
    pub(crate) fn has_filters(&self, query: &str) -> bool {
        !query.trim().is_empty() || self.color_mask != 0 || self.only_legal || self.only_fitting
    }

    fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}

/// Interactive controls emitted by the reusable `DeckPicker` toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeckPickerPress {
    CycleSort,
    ToggleColor(u8),
    ToggleLegalOnly,
    ToggleFitting,
    ClearSearch,
    ClearFilters,
    Page(usize),
}

impl DeckPickerPress {
    pub(super) fn handle(self, state: &mut LobbyState) {
        // What is listed changes, so the list starts again.
        state.deck_picker.page = 0;
        match self {
            Self::CycleSort => {
                let all = shelf::Sort::ALL;
                let idx = all
                    .iter()
                    .position(|s| *s == state.deck_picker.sort)
                    .unwrap_or(0);
                state.deck_picker.sort = all[(idx + 1) % all.len()];
            }
            Self::ToggleColor(bit) => {
                state.deck_picker.color_mask = toggle_color(state.deck_picker.color_mask, bit);
            }
            Self::ToggleLegalOnly => {
                state.deck_picker.only_legal = !state.deck_picker.only_legal;
            }
            Self::ToggleFitting => {
                state.deck_picker.only_fitting = !state.deck_picker.only_fitting;
            }
            Self::Page(page) => state.deck_picker.page = page,
            Self::ClearSearch => {
                state.lobby.set_field(Field::DeckSearch, "");
            }
            Self::ClearFilters => {
                state.lobby.set_field(Field::DeckSearch, "");
                state.deck_picker.color_mask = 0;
                state.deck_picker.only_legal = false;
                state.deck_picker.only_fitting = false;
            }
        }
        state.deck_picker.bump();
        state.ranked.deck_page = 0;
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
    }
}

/// Whether `identity` (e.g. `"WU"`, `""`) satisfies the selected color bitmask.
#[must_use]
pub(crate) fn matches_colors(identity: &str, mask: u8) -> bool {
    if mask == 0 {
        return true;
    }
    if mask & COLOR_C != 0 {
        return identity.trim().is_empty() || identity.eq_ignore_ascii_case("C");
    }
    for (bit, (ch, _)) in COLOR_BITS.into_iter().zip(crate::buildui::COLORS) {
        if bit != COLOR_C
            && (mask & bit) != 0
            && !identity.chars().any(|c| c.eq_ignore_ascii_case(&ch))
        {
            return false;
        }
    }
    true
}

/// Filters and orders `decks` using the picker's format lock, search text,
/// color mask, legality filter and sort mode. Returns indices into `decks`.
#[must_use]
pub(crate) fn filter_and_sort(
    decks: &[DeckSummary],
    staged_delete: Option<&str>,
    required_format: Option<&str>,
    query: &str,
    picker: &State,
) -> Vec<usize> {
    shelf::order(decks, query, picker.sort, staged_delete)
        .into_iter()
        .filter(|&i| {
            let d = &decks[i];
            if let Some(fmt) = required_format
                && !d.format.eq_ignore_ascii_case(fmt)
            {
                return false;
            }
            if picker.only_legal && (d.legality.illegal() || !d.ready()) {
                return false;
            }
            matches_colors(&d.identity, picker.color_mask)
        })
        .collect()
}

/// Compact summary of card and sideboard counts, e.g. `"60 cards · +15 SB"`,
/// or `"99 + 1 commander"` for a deck with one.
#[must_use]
pub(crate) fn count_summary(deck: &DeckSummary, lang: Lang) -> String {
    let led = deck.led();
    let side = deck.side();
    if led.cards == 0 {
        return String::new();
    }
    let cards = led
        .words(lang)
        .unwrap_or_else(|| Phrase::DeckPickerCount.text_count(lang, led.cards as usize));
    if side > 0 {
        format!("{cards} · +{side} SB")
    } else {
        cards
    }
}

/// Legality / status badge to display on a deck card.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StatusBadge {
    pub(crate) icon: Option<char>,
    pub(crate) text: String,
    pub(crate) color: Color,
}

/// Derives the default legality/blocked badge for a deck summary.
#[must_use]
pub(crate) fn default_status_badge(deck: &DeckSummary, lang: Lang) -> Option<StatusBadge> {
    if let Some(blocked) = shelf::blocked_badge(lang, &deck.blocked) {
        return Some(StatusBadge {
            icon: Some(glyph::CLOSE),
            text: blocked,
            color: tokens::DANGER,
        });
    }
    if deck.unplayable > 0 {
        return Some(StatusBadge {
            icon: Some(glyph::HOURGLASS),
            text: shelf::unplayable_badge(lang, deck.unplayable),
            color: tokens::DANGER,
        });
    }
    if deck.legality.illegal() {
        return Some(StatusBadge {
            icon: Some(glyph::CLOSE),
            text: Phrase::DeckTileIllegal.text(lang).into(),
            color: tokens::DANGER,
        });
    }
    if deck.legality.standing == "legal" {
        return Some(StatusBadge {
            icon: Some(glyph::CHECK),
            text: Phrase::BuildVariantLegal.text(lang).into(),
            color: tokens::GAIN,
        });
    }
    None
}

/// Configuration for one tile inside a `DeckPicker`.
pub(crate) struct TileConfig<A = Press> {
    pub(crate) selected: bool,
    pub(crate) enabled: bool,
    pub(crate) press: A,
    pub(crate) disabled_hint: Option<String>,
    pub(crate) league: Option<LeagueMark>,
    pub(crate) extra_badge: Option<StatusBadge>,
    pub(crate) compact: bool,
}

mod cover;
pub(super) use cover::cover;
mod league;
pub(crate) use league::LeagueMark;

mod toolbar;
pub(crate) use toolbar::{filter_button, toolbar};

mod tiles;
pub(crate) use tiles::{choice_card, choice_grid, deck_tile};
pub(super) use tiles::{locked_card, trigger_card};

mod dialog;
pub(super) use dialog::{Dialog, dialog};
mod pager;
pub(super) use pager::pager;

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::DeckLegality;

    #[test]
    fn mana_keys_agree_with_the_picker_and_never_combine_colourless_with_a_colour() {
        for (bit, symbol) in COLOR_BITS.into_iter().zip(["W", "U", "B", "R", "G", "C"]) {
            assert!(matches_colors(symbol, toggle_color(0, bit)));
            assert_eq!(toggle_color(bit, bit), 0);
        }
        let pair = toggle_color(COLOR_W, COLOR_U);
        assert!(matches_colors("WUBRG", pair));
        assert!(!matches_colors("W", pair));
        let clear = toggle_color(pair, COLOR_C);
        assert_eq!(clear, COLOR_C);
        assert!(matches_colors("", clear));
        assert_eq!(toggle_color(clear, COLOR_G), COLOR_G);
    }

    fn sample(id: &str, name: &str, format: &str, identity: &str, copies: u32) -> DeckSummary {
        DeckSummary {
            id: id.into(),
            name: name.into(),
            format: format.into(),
            identity: identity.into(),
            copies,
            updated_at: 10,
            ..Default::default()
        }
    }

    #[test]
    fn picker_config_is_scoped_to_one_dialog_and_reset_preserves_the_library() {
        let mut state = LobbyState::new();
        let mut scrolled = crate::lobby::Scrolled::default();
        state.lobby.set_field(Field::DeckSearch, "Shelf query");
        scrolled.set(crate::lobby::List::DeckPicker, 180.0);
        begin(
            &mut state,
            &mut scrolled,
            State {
                sort: shelf::Sort::Name,
                color_mask: COLOR_G,
                only_legal: true,
                ..default()
            },
        );
        assert!(state.deck_picker.only_legal);
        assert_eq!(state.deck_picker.color_mask, COLOR_G);
        assert_eq!(state.deck_picker.sort, shelf::Sort::Name);
        assert_eq!(state.lobby.field(Field::DeckSearch), "");
        assert!(scrolled.get(crate::lobby::List::DeckPicker).abs() < f32::EPSILON);
        state.lobby.set_field(Field::DeckSearch, "Ramp");
        begin(&mut state, &mut scrolled, State::default());
        assert!(
            !state
                .deck_picker
                .has_filters(state.lobby.field(Field::DeckSearch))
        );
        finish(&mut state);
        assert_eq!(state.lobby.field(Field::DeckSearch), "Shelf query");
        assert!(!state.lobby.typing_here());
    }

    #[test]
    fn ranked_format_filter_and_color_filter_work_together() {
        let decks = vec![
            sample("1", "Mono Red", "standard", "R", 60),
            sample("2", "Azorius Control", "standard", "WU", 60),
            sample("3", "Atraxa Superfriends", "commander", "WUBG", 100),
            sample("4", "Colorless Eldrazi", "standard", "", 60),
        ];
        let mut picker = State::default();
        // Locked to Standard -> excludes Commander
        let std_only = filter_and_sort(&decks, None, Some("standard"), "", &picker);
        assert_eq!(std_only.len(), 3);
        assert!(!std_only.contains(&2));

        // Color filter: U -> only Azorius in Standard
        picker.color_mask = COLOR_U;
        let blue = filter_and_sort(&decks, None, Some("standard"), "", &picker);
        assert_eq!(blue, vec![1]);

        // Colorless filter: C -> only Colorless Eldrazi
        picker.color_mask = COLOR_C;
        let colorless = filter_and_sort(&decks, None, Some("standard"), "", &picker);
        assert_eq!(colorless, vec![3]);

        // Search query filters by name
        picker.color_mask = 0;
        let searched = filter_and_sort(&decks, None, Some("standard"), "mono", &picker);
        assert_eq!(searched, vec![0]);
    }

    #[test]
    fn legal_only_filter_hides_illegal_decks_and_sort_orders_by_name() {
        let mut illegal = sample("1", "Alpha Broken", "standard", "G", 40);
        illegal.legality = DeckLegality {
            standing: "illegal".into(),
            problems: Vec::new(),
        };
        let legal_z = sample("2", "Zebra Ramp", "standard", "G", 60);
        let legal_b = sample("3", "Boros Burn", "standard", "WR", 60);
        let decks = vec![illegal, legal_z, legal_b];

        let picker = State {
            sort: shelf::Sort::Name,
            color_mask: 0,
            only_legal: true,
            ..default()
        };
        let shown = filter_and_sort(&decks, None, Some("standard"), "", &picker);
        assert_eq!(shown, vec![2, 1]);
    }

    #[test]
    fn count_summary_formats_main_and_sideboard() {
        let mut deck = sample("1", "Burn", "standard", "R", 60);
        deck.side_copies = 15;
        assert_eq!(count_summary(&deck, Lang::De), "60 K. · +15 SB");
        assert_eq!(count_summary(&deck, Lang::En), "60 cards · +15 SB");
        assert_eq!(count_summary(&deck, Lang::Ja), "60枚 · +15 SB");
        assert_eq!(count_summary(&deck, Lang::Ko), "카드 60장 · +15 SB");
        deck.side_copies = 0;
        for (copies, expected) in [(1, "1 карта"), (22, "22 карты"), (60, "60 карт")]
        {
            deck.copies = copies;
            assert_eq!(count_summary(&deck, Lang::Ru), expected);
        }
        deck.copies = 1;
        assert_eq!(count_summary(&deck, Lang::En), "1 card");
    }

    /// A deck's hundred cards are ninety-nine and the one that leads them.
    #[test]
    fn count_summary_sets_the_commanders_beside_the_rest() {
        let mut deck = sample("1", "Atraxa", "commander", "WUBG", 100);
        deck.commanders = vec!["Atraxa".into()];
        assert_eq!(count_summary(&deck, Lang::En), "99 + 1 commander");
        assert_eq!(count_summary(&deck, Lang::De), "99 + 1 Commander");
        assert_eq!(count_summary(&deck, Lang::Ru), "99 + 1 командир");
        deck.commanders.push("Another".into());
        assert_eq!(count_summary(&deck, Lang::En), "98 + 2 commanders");
        assert_eq!(count_summary(&deck, Lang::Ru), "98 + 2 командира");
        // Two copies too many stay in the number, as they stay in the list.
        deck.copies = 102;
        deck.side_copies = 5;
        assert_eq!(count_summary(&deck, Lang::En), "100 + 2 commanders · +5 SB");
    }
}
