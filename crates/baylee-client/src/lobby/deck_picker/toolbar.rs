//! One control bar for picking a personal deck.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::{field::FieldStops, orders};
use crate::shellkit::focus::Stop;

/// Reusable filter/sort toolbar: live search box, optional locked-format indicator,
/// mana color identity filters, sort mode cycle button, the owner's own filter
/// and the legal-only toggle.
#[allow(clippy::too_many_lines)]
pub(crate) fn toolbar(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    lang: Lang,
    locked_format: Option<&str>,
    own: Option<Entity>,
) -> Entity {
    let wrap = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                row_gap: kit.m.px(8.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(10.0)),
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
        Some(FieldStops {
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
    orders::stop(commands, sort_btn, &orders::PICKER, "sort");
    commands.entity(top).add_child(sort_btn);
    commands.entity(wrap).add_child(top);

    let filters = parts::row(commands, kit, true);
    if let Some(fmt) = locked_format {
        let fmt_text = shelf::format_label(lang, fmt);
        let pill = parts::badge_with(commands, kit, glyph::LOCK, &fmt_text, tokens::ACCENT);
        commands.entity(filters).add_child(pill);
    }

    let colors = color_filters(commands, kit, state.deck_picker.color_mask, true, |bit| {
        Press::DeckPicker(DeckPickerPress::ToggleColor(bit))
    });
    commands.entity(filters).add_child(colors);

    if !kit.m.touch() {
        let space = parts::grow(commands);
        commands.entity(filters).add_child(space);
    }
    if let Some(own) = own {
        orders::stop(commands, own, &orders::PICKER, "fitting");
        commands.entity(filters).add_child(own);
    }
    let legal_btn = filter_button(
        commands,
        kit,
        Phrase::BuildVariantLegal.text(lang),
        state.deck_picker.only_legal,
        DeckPickerPress::ToggleLegalOnly,
    );
    orders::stop(commands, legal_btn, &orders::PICKER, "legal");
    commands.entity(filters).add_child(legal_btn);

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
        orders::stop(commands, clear, &orders::PICKER, "clear");
        commands.entity(filters).add_child(clear);
    }

    commands.entity(wrap).add_child(filters);
    wrap
}

/// A filter that is on or off.
pub(crate) fn filter_button(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    on: bool,
    press: DeckPickerPress,
) -> Entity {
    controls::button_compact(
        commands,
        kit,
        Some(glyph::CHECK),
        text,
        if on { Weight::Primary } else { Weight::Ghost },
        Live::Yes,
        Press::DeckPicker(press),
    )
}

pub(crate) fn color_filters(
    commands: &mut Commands,
    kit: Kit,
    mask: u8,
    modal: bool,
    action: impl Fn(u8) -> Press,
) -> Entity {
    let colors = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(2.),
                row_gap: kit.m.px(2.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (index, (bit, color)) in COLOR_BITS
        .into_iter()
        .zip(crate::buildui::COLORS)
        .enumerate()
    {
        let hit = parts::mana_toggle(commands, kit, color, mask & bit != 0, action(bit));
        if modal {
            orders::item(commands, hit, &orders::PICKER, "colors", index);
        }
        commands.entity(colors).add_child(hit);
    }
    colors
}
