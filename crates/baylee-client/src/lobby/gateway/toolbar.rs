//! The search and the two buttons over the list.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;

fn sort_phrase(sort: gateway_list::GatewaySort) -> Phrase {
    match sort {
        gateway_list::GatewaySort::LastUsed => Phrase::GatewaySortLastUsed,
        gateway_list::GatewaySort::Name => Phrase::GatewaySortName,
        gateway_list::GatewaySort::Address => Phrase::GatewaySortAddress,
        gateway_list::GatewaySort::Version => Phrase::GatewaySortVersion,
    }
}

fn sort_glyph(sort: gateway_list::GatewaySort) -> char {
    match sort {
        gateway_list::GatewaySort::LastUsed => '\u{f017}',
        gateway_list::GatewaySort::Name => '\u{f15d}',
        gateway_list::GatewaySort::Address => '\u{f1eb}',
        gateway_list::GatewaySort::Version => '\u{f162}',
    }
}

fn toolbar_icon_btn(
    commands: &mut Commands,
    kit: crate::shellkit::controls::Kit,
    glyph: char,
    enabled: bool,
    hint: String,
    action: impl Bundle,
) -> Entity {
    use crate::shellkit::metrics::px_fixed;
    use crate::shellkit::tokens;

    let side = kit.m.control;
    let rest_bg = kit.look().control;
    let hot_bg = kit.look().control_hot;
    let rest_border = kit.look().control_rim;
    let btn = commands
        .spawn((
            Node {
                width: px_fixed(side),
                height: px_fixed(side),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(rest_bg),
            crate::shellkit::controls::button_surface_gradient(
                kit.look(),
                crate::shellkit::controls::Weight::Secondary,
                !enabled,
            ),
            BorderColor::all(if enabled {
                rest_border
            } else {
                kit.look().border.with_alpha(0.36)
            }),
            super::hint::HoverHint(hint),
        ))
        .id();
    if enabled {
        commands.entity(btn).insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::shellkit::surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(rest_bg, hot_bg),
            crate::ambience::FeelBorder {
                rest: rest_border,
                hot: kit.look().accent.with_alpha(0.82),
                press: kit.look().primary_edge,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::secondary(kit.look()),
            action,
        ));
    } else {
        commands.entity(btn).insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::shellkit::surfaces::elevation_control_disabled(),
            crate::shellkit::controls::Disabled,
        ));
    }
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(if enabled {
                kit.look().ink
            } else {
                kit.look().disabled
            }),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(btn).add_child(icon);
    btn
}

/// Search box, compact icon-only sort selector, and refresh button above the
/// gateway list.
pub(in crate::lobby) fn toolbar(
    commands: &mut Commands,
    state: &LobbyState,
    kit: crate::shellkit::controls::Kit,
) -> Entity {
    use super::field::{FieldStops, text_field_with};
    use super::front::keys;
    use crate::shellkit::metrics::px_fixed;

    let lang = state.lobby.lang();
    let metrics = super::front::faces::field_metrics(kit);
    let query = state.lobby.field(Field::GatewaySearch);

    let top_row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let look = FieldLook {
        buffer: state.lobby.buffer(Field::GatewaySearch),
        focused: state.lobby.caret_in(Field::GatewaySearch),
        mask: None,
        press: Press::Shared(SharedPress::Focus(Field::GatewaySearch)),
        lead: Some('\u{f002}'),
        hint: Some(Phrase::GatewaySearchPlaceholder.text(lang)),
        tail: None,
    };
    let stops = keys::field_stop(state, Field::GatewaySearch).map(|field| FieldStops {
        field,
        typed: Some(Field::GatewaySearch),
        eye: None,
    });
    let search_box = text_field_with(commands, kit.fonts, metrics, "", &look, stops);
    commands
        .entity(search_box)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px_fixed(0.0);
            node.min_width = px_fixed(120.0);
        });
    commands.entity(top_row).add_child(search_box);

    if !query.is_empty() {
        let clear = toolbar_icon_btn(
            commands,
            kit,
            '\u{f00d}',
            true,
            Phrase::GatewayClearSearch.text(lang).to_string(),
            (
                Press::Front(FrontPress::ClearGatewaySearch),
                keys::stop(state, "gateway-clear"),
            ),
        );
        commands.entity(top_row).add_child(clear);
    }

    let sort_btn = toolbar_icon_btn(
        commands,
        kit,
        sort_glyph(state.gateway_sort),
        true,
        sort_phrase(state.gateway_sort).text(lang).to_string(),
        (
            Press::Front(FrontPress::CycleGatewaySort),
            keys::stop(state, "gateway-sort"),
        ),
    );
    let can_refresh = picker_ready(state);
    let refresh_btn = toolbar_icon_btn(
        commands,
        kit,
        '\u{f2f1}',
        can_refresh,
        if can_refresh {
            Phrase::GatewayRefresh.text(lang).to_string()
        } else {
            Phrase::VeilTalking.text(lang).to_string()
        },
        (
            Press::Front(FrontPress::RefreshGateways),
            keys::stop(state, "gateway-refresh"),
        ),
    );
    commands
        .entity(top_row)
        .add_children(&[sort_btn, refresh_btn]);
    top_row
}
