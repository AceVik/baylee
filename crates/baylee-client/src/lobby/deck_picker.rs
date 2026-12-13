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

const COLOR_CHIPS: [(u8, char, Color); 6] = [
    (COLOR_W, 'W', Color::srgb(0.95, 0.91, 0.78)),
    (COLOR_U, 'U', Color::srgb(0.28, 0.64, 0.92)),
    (COLOR_B, 'B', Color::srgb(0.68, 0.56, 0.76)),
    (COLOR_R, 'R', Color::srgb(0.90, 0.36, 0.28)),
    (COLOR_G, 'G', Color::srgb(0.28, 0.74, 0.44)),
    (COLOR_C, 'C', Color::srgb(0.70, 0.73, 0.77)),
];

/// Persistent filter/sort state shared by the reusable `DeckPicker` widget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct State {
    pub(crate) sort: shelf::Sort,
    /// Bitmask of required mana colors (`COLOR_*`); `0` matches every identity.
    pub(crate) color_mask: u8,
    /// Hide illegal or gateway-blocked decks when enabled.
    pub(crate) only_legal: bool,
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
        !query.trim().is_empty() || self.color_mask != 0 || self.only_legal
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
    ClearSearch,
    ClearFilters,
}

impl DeckPickerPress {
    pub(super) fn handle(self, state: &mut LobbyState) {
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
                if bit == COLOR_C {
                    state.deck_picker.color_mask = if state.deck_picker.color_mask == COLOR_C {
                        0
                    } else {
                        COLOR_C
                    };
                } else {
                    state.deck_picker.color_mask &= !COLOR_C;
                    state.deck_picker.color_mask ^= bit;
                }
            }
            Self::ToggleLegalOnly => {
                state.deck_picker.only_legal = !state.deck_picker.only_legal;
            }
            Self::ClearSearch => {
                state.lobby.set_field(Field::DeckSearch, "");
            }
            Self::ClearFilters => {
                state.lobby.set_field(Field::DeckSearch, "");
                state.deck_picker.color_mask = 0;
                state.deck_picker.only_legal = false;
            }
        }
        state.deck_picker.bump();
        #[cfg(not(target_arch = "wasm32"))]
        {
            state.ranked.deck_page = 0;
            state.ranked.revision = state.ranked.revision.wrapping_add(1);
        }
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
    for (bit, ch, _) in COLOR_CHIPS {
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
            if picker.only_legal && (d.legality.illegal() || !d.blocked.is_empty()) {
                return false;
            }
            matches_colors(&d.identity, picker.color_mask)
        })
        .collect()
}

/// Compact summary of card and sideboard counts, e.g. `"60 cards · +15 SB"`.
#[must_use]
pub(crate) fn count_summary(deck: &DeckSummary, lang: Lang) -> String {
    let main = if deck.copies > 0 {
        deck.copies
    } else {
        u32::try_from(deck.cards).unwrap_or(0)
    };
    let side = if deck.side_copies > 0 {
        deck.side_copies
    } else {
        u32::try_from(deck.sideboard).unwrap_or(0)
    };
    if main == 0 {
        return String::new();
    }
    let cards = Phrase::DeckPickerCount.text_count(lang, main as usize);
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
pub(crate) struct TileConfig<'a> {
    pub(crate) selected: bool,
    pub(crate) enabled: bool,
    pub(crate) press: Press,
    pub(crate) disabled_hint: Option<String>,
    pub(crate) rank_badge: Option<&'a str>,
    pub(crate) extra_badge: Option<StatusBadge>,
    pub(crate) compact: bool,
}

/// Rich interactive trigger card showing the currently selected deck (artwork,
/// color identity, format, stats, legality/rank badge) with animated chevron.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(crate) fn trigger_card(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    deck: Option<&DeckSummary>,
    fallback_title: &str,
    rank_badge: Option<&str>,
    open: bool,
    press: Press,
) -> Entity {
    let identity = deck.map_or("", |d| d.identity.as_str());
    let rim = if open {
        tokens::ACCENT.with_alpha(0.85)
    } else {
        tokens::BORDER
    };
    let card = commands
        .spawn((
            Role::Button,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(8.0)),
                border: UiRect::all(px_fixed(if open { 1.5 } else { 1.0 })),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(rim),
            parts::identity_gradient(identity),
            surfaces::elevation_control(),
            Feel::rising_to(Color::NONE, tokens::HOVER),
            FeelBorder {
                rest: rim,
                hot: tokens::ACCENT.with_alpha(0.75),
                press: tokens::ACCENT.with_alpha(0.55),
            },
            FeelShadow,
            Sheen,
            press,
        ))
        .id();

    if let Some(deck) = deck {
        let thumb = deck_thumbnail(commands, kit, deck, 52.0);
        commands.entity(card).add_child(thumb);

        let info = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    row_gap: kit.m.px(3.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();

        let title_row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(6.0),
                    min_width: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let name = commands
            .spawn((
                Text::new(&deck.name),
                tf_bold(kit.fonts, kit.m.text),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                crate::buildui::ElideText::new(&deck.name),
                Node {
                    flex_shrink: 1.0,
                    min_width: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(title_row).add_child(name);
        if !deck.identity.is_empty() {
            let discs = parts::identity_discs(commands, kit, &deck.identity);
            commands.entity(title_row).add_child(discs);
        }
        commands.entity(info).add_child(title_row);

        let meta_row = parts::row(commands, kit, true);
        let fmt = shelf::format_label(lang, &deck.format);
        let fmt_pill = parts::badge(commands, kit, &fmt, tokens::ACCENT);
        commands.entity(meta_row).add_child(fmt_pill);

        let counts = count_summary(deck, lang);
        if !counts.is_empty() {
            let stats = parts::line(commands, kit, &counts, kit.m.small, tokens::MUTED);
            commands.entity(meta_row).add_child(stats);
        }
        if let Some(rank_text) = rank_badge {
            let rb = parts::badge_with(commands, kit, glyph::TROPHY, rank_text, tokens::GOLD);
            commands.entity(meta_row).add_child(rb);
        }
        if let Some(status) = default_status_badge(deck, lang) {
            let sb = match status.icon {
                Some(ic) => parts::badge_with(commands, kit, ic, &status.text, status.color),
                None => parts::badge(commands, kit, &status.text, status.color),
            };
            commands.entity(meta_row).add_child(sb);
        }
        commands.entity(info).add_child(meta_row);

        if !deck.commanders.is_empty() {
            let cmd = deck.commanders.join(" · ");
            let cmd_line = parts::marked_line(
                commands,
                kit,
                glyph::CROWN,
                &cmd,
                kit.m.small * 0.92,
                tokens::MUTED,
            );
            commands.entity(info).add_child(cmd_line);
        }

        commands.entity(card).add_child(info);
    } else {
        let placeholder = parts::line(commands, kit, fallback_title, kit.m.text, tokens::MUTED);
        commands.entity(card).add_child(placeholder);
        let grow = parts::grow(commands);
        commands.entity(card).add_child(grow);
    }

    let caret = commands
        .spawn((
            Text::new(
                if open {
                    glyph::CHEVRON_UP
                } else {
                    glyph::CHEVRON_DOWN
                }
                .to_string(),
            ),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(if open { tokens::ACCENT } else { tokens::MUTED }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(caret);
    card
}

/// Reusable filter/sort toolbar: live search box, optional locked-format indicator,
/// mana color identity filters, sort mode cycle button, and legal-only toggle.
#[allow(clippy::too_many_lines)]
pub(crate) fn toolbar(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    lang: Lang,
    locked_format: Option<&str>,
    show_legal_toggle: bool,
) -> Entity {
    let wrap = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.0),
                padding: UiRect::all(kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.55)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();

    let top = parts::row(commands, kit, true);
    let search_wrap = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: kit.m.px(150.0),
                min_width: kit.m.px(110.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let typed = !state.lobby.field(Field::DeckSearch).is_empty();
    let focused = state.lobby.focus() == Field::DeckSearch;
    let field = super::field::text_field_hinted(
        commands,
        kit.fonts,
        super::front::faces::field_metrics(kit),
        "",
        &FieldLook {
            buffer: state.lobby.buffer(Field::DeckSearch),
            focused,
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::DeckSearch)),
            lead: Some(glyph::MAGNIFIER),
            hint: Some(Phrase::DecksSearchHint.text(lang)),
            tail: typed.then_some(FieldTail {
                glyph: glyph::CLOSE,
                press: Press::DeckPicker(DeckPickerPress::ClearSearch),
                lit: false,
            }),
        },
        None,
        Some(Phrase::FilterClear.text(lang)),
    );
    commands.entity(search_wrap).add_child(field);
    commands.entity(top).add_child(search_wrap);

    let sort_label = state.deck_picker.sort.phrase().text(lang);
    let sort_btn = controls::button_compact(
        commands,
        kit,
        Some(glyph::BARS),
        sort_label,
        Weight::Ghost,
        Live::Yes,
        Press::DeckPicker(DeckPickerPress::CycleSort),
    );
    commands.entity(top).add_child(sort_btn);
    commands.entity(wrap).add_child(top);

    let filters = parts::row(commands, kit, true);
    if let Some(fmt) = locked_format {
        let fmt_text = shelf::format_label(lang, fmt);
        let pill = parts::badge_with(commands, kit, glyph::LOCK, &fmt_text, tokens::ACCENT);
        commands.entity(filters).add_child(pill);
    }

    for (bit, ch, tint) in COLOR_CHIPS {
        let on = (state.deck_picker.color_mask & bit) != 0;
        let bg = if on {
            tint.with_alpha(0.32)
        } else {
            tokens::PANEL.with_alpha(0.75)
        };
        let border = if on { tint } else { tokens::BORDER };
        let chip = commands
            .spawn((
                Role::Button,
                Node {
                    width: kit.m.px(24.0),
                    height: kit.m.px(24.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px_fixed(if on { 1.5 } else { 1.0 })),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    ..default()
                },
                BackgroundColor(bg),
                BorderColor::all(border),
                Feel::tinting_to(bg, tint.with_alpha(0.45)),
                FeelBorder {
                    rest: border,
                    hot: tint,
                    press: tint.with_alpha(0.7),
                },
                Press::DeckPicker(DeckPickerPress::ToggleColor(bit)),
            ))
            .with_child((
                Text::new(ch.to_string()),
                tf_bold(kit.fonts, kit.m.small * 0.9),
                TextColor(if on { tokens::INK } else { tint }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(filters).add_child(chip);
    }

    if show_legal_toggle {
        let legal_btn = controls::button_compact(
            commands,
            kit,
            Some(glyph::CHECK),
            Phrase::BuildVariantLegal.text(lang),
            if state.deck_picker.only_legal {
                Weight::Primary
            } else {
                Weight::Ghost
            },
            Live::Yes,
            Press::DeckPicker(DeckPickerPress::ToggleLegalOnly),
        );
        commands.entity(filters).add_child(legal_btn);
    }

    if state
        .deck_picker
        .has_filters(state.lobby.field(Field::DeckSearch))
    {
        let clear = controls::button_compact(
            commands,
            kit,
            Some(glyph::CLOSE),
            Phrase::FilterClear.text(lang),
            Weight::Ghost,
            Live::Yes,
            Press::DeckPicker(DeckPickerPress::ClearFilters),
        );
        commands.entity(filters).add_child(clear);
    }

    commands.entity(wrap).add_child(filters);
    wrap
}

/// Renders one rich animated deck tile: artwork / commander image, identity
/// gradient + color pips, format pill, card/sideboard stats, legality/rank
/// badges, and hover sheen/elevation feedback.
#[allow(clippy::too_many_lines)]
pub(crate) fn deck_tile(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    deck: &DeckSummary,
    cfg: TileConfig<'_>,
) -> Entity {
    let extra = if cfg.selected { 1.0 } else { 0.0 };
    let rest_border = if cfg.selected {
        tokens::ACCENT
    } else if !cfg.enabled {
        tokens::DANGER.with_alpha(0.45)
    } else {
        tokens::BORDER
    };
    let tile = commands
        .spawn((
            Role::Tile,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                align_items: AlignItems::Stretch,
                padding: UiRect::all(px_fixed(
                    (kit.m.scaled(if cfg.compact { 7.0 } else { 9.0 }) - extra).max(2.0),
                )),
                border: UiRect::all(px_fixed(if cfg.selected { 2.0 } else { 1.0 })),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(rest_border),
            parts::identity_gradient(&deck.identity),
            surfaces::elevation_control(),
        ))
        .id();

    if cfg.enabled {
        commands.entity(tile).insert((
            cfg.press,
            Feel::rising_to(Color::NONE, tokens::HOVER),
            FeelBorder {
                rest: rest_border,
                hot: tokens::ACCENT.with_alpha(0.85),
                press: tokens::ACCENT.with_alpha(0.60),
            },
            FeelShadow,
            Sheen,
            crate::shellkit::focus::Current(cfg.selected),
        ));
    } else {
        commands
            .entity(tile)
            .insert(crate::shellkit::controls::Disabled);
        if let Some(hint) = cfg.disabled_hint {
            commands.entity(tile).insert(super::hint::HoverHint(hint));
        }
    }

    let top = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let art_size = if cfg.compact { 54.0 } else { 68.0 };
    let thumb = deck_thumbnail(commands, kit, deck, art_size);
    commands.entity(top).add_child(thumb);

    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(3.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // Line 1: Deck name + color identity pips + selected check
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name_node = commands
        .spawn((
            Text::new(&deck.name),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(if cfg.enabled {
                tokens::INK
            } else {
                tokens::MUTED
            }),
            TextLayout::no_wrap(),
            crate::buildui::ElideText::new(&deck.name),
            Node {
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_child(name_node);
    if !deck.identity.is_empty() {
        let discs = parts::identity_discs(commands, kit, &deck.identity);
        commands.entity(head).add_child(discs);
    }
    if cfg.selected {
        let grow = parts::grow(commands);
        let check = commands
            .spawn((
                Text::new(glyph::CHECK.to_string()),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(tokens::ACCENT),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_children(&[grow, check]);
    }
    commands.entity(words).add_child(head);

    // Line 2: Commander subtitle (when present)
    if !deck.commanders.is_empty() {
        let cmd = deck.commanders.join(" · ");
        let cmd_node = parts::marked_line(
            commands,
            kit,
            glyph::CROWN,
            &cmd,
            kit.m.small * 0.92,
            tokens::MUTED,
        );
        commands.entity(words).add_child(cmd_node);
    }

    // Line 3: Format badge, stats, legality/rank/extra badges
    let meta = parts::row(commands, kit, true);
    let format_label = shelf::format_label(lang, &deck.format);
    let format_pill = parts::badge(commands, kit, &format_label, tokens::ACCENT);
    commands.entity(meta).add_child(format_pill);

    let counts = count_summary(deck, lang);
    if !counts.is_empty() {
        let count_node = parts::line(commands, kit, &counts, kit.m.small, tokens::MUTED);
        commands.entity(meta).add_child(count_node);
    }
    if let Some(rank) = cfg.rank_badge {
        let rb = parts::badge_with(commands, kit, glyph::TROPHY, rank, tokens::GOLD);
        commands.entity(meta).add_child(rb);
    }
    if let Some(status) = default_status_badge(deck, lang) {
        let sb = match status.icon {
            Some(ic) => parts::badge_with(commands, kit, ic, &status.text, status.color),
            None => parts::badge(commands, kit, &status.text, status.color),
        };
        commands.entity(meta).add_child(sb);
    }
    if let Some(extra) = cfg.extra_badge {
        let eb = match extra.icon {
            Some(ic) => parts::badge_with(commands, kit, ic, &extra.text, extra.color),
            None => parts::badge(commands, kit, &extra.text, extra.color),
        };
        commands.entity(meta).add_child(eb);
    }
    commands.entity(words).add_child(meta);

    commands.entity(top).add_child(words);
    commands.entity(tile).add_child(top);

    if let Some(art) = deck.art() {
        let credit = parts::art_credit(commands, kit, lang, &art);
        commands.entity(tile).add_child(credit);
    }
    tile
}

/// Deck artwork picture when an artist-credited art crop is available, or a
/// stylized format/color crest box so every deck keeps a crisp visual silhouette.
fn deck_thumbnail(commands: &mut Commands, kit: Kit, deck: &DeckSummary, width: f32) -> Entity {
    if let Some(art) = deck.art() {
        return parts::art_picture(commands, kit, &art, width);
    }
    let height = (width * 0.74).round();
    let emblem = if !deck.commanders.is_empty() {
        glyph::CROWN
    } else if deck.format.eq_ignore_ascii_case("highlander") {
        glyph::DIAMOND
    } else {
        glyph::LIBRARY
    };
    commands
        .spawn((
            Node {
                width: kit.m.px(width),
                height: kit.m.px(height),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.75)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(emblem.to_string()),
            icon_tf(kit.fonts, kit.m.head * 0.85),
            TextColor(tokens::ACCENT.with_alpha(0.85)),
            Pickable::IGNORE,
        ))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::DeckLegality;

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
            revision: 0,
            previous_search: None,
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
}
