//! One control bar for picking a personal deck.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::{field::FieldStops, orders};
use crate::shellkit::focus::Stop;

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
                flex_shrink: 0.0,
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
    let modal = state.room_deck_seat.is_none();
    let focused = state.lobby.focus() == Field::DeckSearch && state.lobby.typing_here();
    let field = crate::lobby::field::text_field_hinted(
        commands,
        kit.fonts,
        crate::lobby::front::faces::field_metrics(kit),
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
        modal.then_some(FieldStops {
            field: Stop::new(orders::PICKER.name, "query"),
            typed: Some(Field::DeckSearch),
            eye: None,
        }),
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
    if modal {
        orders::stop(commands, sort_btn, &orders::PICKER, "sort");
    }
    commands.entity(top).add_child(sort_btn);
    commands.entity(wrap).add_child(top);

    let filters = parts::row(commands, kit, true);
    if let Some(fmt) = locked_format {
        let fmt_text = shelf::format_label(lang, fmt);
        let pill = parts::badge_with(commands, kit, glyph::LOCK, &fmt_text, tokens::ACCENT);
        commands.entity(filters).add_child(pill);
    }

    for (index, (bit, ch, tint)) in COLOR_CHIPS.into_iter().enumerate() {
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
            ))
            .with_child((
                Text::new(ch.to_string()),
                tf_bold(kit.fonts, kit.m.small * 0.9),
                TextColor(if on { tokens::INK } else { tint }),
                Pickable::IGNORE,
            ))
            .id();
        let hit = controls::hit(
            commands,
            kit,
            chip,
            Press::DeckPicker(DeckPickerPress::ToggleColor(bit)),
        );
        if modal {
            orders::item(commands, hit, &orders::PICKER, "colors", index);
        }
        commands.entity(filters).add_child(hit);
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
        if modal {
            orders::stop(commands, legal_btn, &orders::PICKER, "legal");
        }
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
        if modal {
            orders::stop(commands, clear, &orders::PICKER, "clear");
        }
        commands.entity(filters).add_child(clear);
    }

    commands.entity(wrap).add_child(filters);
    wrap
}
