//! Language choices on the front door and inside the lobby.
use super::{Lang, LobbyState, Phrase, Press, SharedPress};
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::focus::{Current, Stop};
use crate::shellkit::role::Role;
use crate::shellkit::{Frame, px_fixed, surfaces, tokens};
use bevy::prelude::*;

mod marks;
pub(super) use marks::install;

// Six rows, with space above for the header and below for the home indicator.
// A native phone's canvas is scaled down and needs this at every text size,
// which makes it Wide or Narrow. A browser draws a phone at its own size, a
// landscape one as Phone and a portrait one as Compact, and has no 720 units to
// spend on it.
fn reading_size(mut kit: Kit) -> Kit {
    if kit.m.touch() && !matches!(kit.m.frame, Frame::Phone | Frame::Compact) {
        kit.m.hit = kit.m.hit.max(76.);
        kit.m.control = kit.m.control.max(82.);
        kit.m.small = kit.m.small.max(22.);
    }
    kit
}

/// Central's compact two-letter chip. The mark distinguishes both ZH entries.
pub(super) fn badge(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let mark = marks::mark(commands, kit, lang);
    let text = commands
        .spawn((
            Text::new(lang.code()[..2].to_ascii_uppercase()),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.76),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let chip = commands
        .spawn((
            Node {
                width: px_fixed(kit.m.small * 1.78),
                height: px_fixed(kit.m.small * 1.18),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(4.0)),
                ..default()
            },
            BackgroundColor(kit.look().accent.with_alpha(0.13)),
            BorderColor::all(kit.look().accent.with_alpha(0.36)),
            Pickable::IGNORE,
        ))
        .add_child(text)
        .id();
    commands
        .spawn((
            Node {
                column_gap: kit.m.px(5.0),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[mark, chip])
        .id()
}

pub(super) fn front(
    commands: &mut Commands,
    kit: Kit,
    table: &'static str,
    lang: Lang,
    open: bool,
) -> Entity {
    let offset = kit.m.hit + 4.;
    let kit = reading_size(kit);
    // A phone's button stands at the left edge: the list hangs to its right.
    let (left, right) = if kit.m.frame == Frame::Phone {
        (px_fixed(0.0), Val::Auto)
    } else {
        (Val::Auto, px_fixed(0.0))
    };
    let mut menu_cmd = commands.spawn((
        Role::Opaque,
        Node {
            display: if open { Display::Flex } else { Display::None },
            position_type: PositionType::Absolute,
            top: px_fixed(offset),
            left,
            right,
            width: menu_width(kit),
            max_width: menu_most(kit),
            flex_direction: FlexDirection::Column,
            row_gap: px_fixed(3.0),
            padding: UiRect::all(px_fixed(6.0)),
            border: UiRect::all(px_fixed(1.0)),
            border_radius: BorderRadius::all(px_fixed(12.0)),
            ..default()
        },
        if open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        BackgroundColor(kit.look().opaque),
        BorderColor::all(kit.look().primary_edge.with_alpha(0.65)),
        surfaces::popover_shadow(),
        GlobalZIndex(tokens::z::POPOVER),
        Press::Shared(SharedPress::PickerNothing),
    ));
    if open {
        menu_cmd.insert((
            crate::lobby::menus::Opening::default(),
            UiTransform::from_translation(Val2::new(px_fixed(0.0), px_fixed(-5.0))),
        ));
    }
    let menu = menu_cmd.id();

    contents(commands, kit, menu, lang, Some(table));
    menu
}

/// The same choices on the sign-in form and under the lobby header. Only
/// the sign-in form participates in the front door's radio tab order.
fn contents(
    commands: &mut Commands,
    kit: Kit,
    menu: Entity,
    lang: Lang,
    table: Option<&'static str>,
) {
    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px_fixed(8.0), px_fixed(4.0)),
                column_gap: px_fixed(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let header_icon = commands
        .spawn((
            Text::new("\u{f0ac}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.78),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ))
        .id();
    let header_text = commands
        .spawn((
            Text::new(Phrase::Language.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.84),
            TextColor(kit.look().muted),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(header)
        .add_children(&[header_icon, header_text]);
    commands.entity(menu).add_child(header);

    let columns = 2;
    for (row_index, row) in Lang::ALL.chunks(columns).enumerate() {
        let line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    column_gap: px_fixed(4.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (column, &offered) in row.iter().enumerate() {
            let item = lang_menu_item(
                commands,
                kit,
                table,
                row_index * columns + column,
                offered,
                offered == lang,
            );
            commands
                .entity(item)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.width = Val::Auto;
                    node.flex_grow = 1.0;
                    node.flex_basis = Val::Percent(0.0);
                });
            commands.entity(line).add_child(item);
        }
        commands.entity(menu).add_child(line);
    }
}

fn lang_menu_item(
    commands: &mut Commands,
    kit: Kit,
    table: Option<&'static str>,
    i: usize,
    offered: Lang,
    on: bool,
) -> Entity {
    let row_bg = if on {
        kit.look().selected
    } else {
        kit.look().hover.with_alpha(0.02)
    };
    let row_border = if on {
        kit.look().accent.with_alpha(0.45)
    } else {
        Color::NONE
    };
    let item_face = commands
        .spawn((
            Role::MenuItem,
            Node {
                width: Val::Percent(100.0),
                min_height: px_fixed(kit.m.control * 0.82),
                padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(row_bg),
            BorderColor::all(row_border),
            BoxShadow::default(),
            crate::ambience::Feel::tinting_to(row_bg, kit.look().hover),
            crate::ambience::FeelBorder {
                rest: row_border,
                hot: kit.look().accent.with_alpha(0.60),
                press: kit.look().accent,
            },
            crate::ambience::ClickPulse::ghost(kit.look()),
        ))
        .id();
    let item_words = commands
        .spawn((
            Text::new(offered.name()),
            if on {
                crate::hud::tf_bold(kit.fonts, kit.m.small)
            } else {
                crate::hud::tf(kit.fonts, kit.m.small)
            },
            TextColor(if on { kit.look().ink } else { kit.look().muted }),
            // At a large text size a phone has no room for the longest name
            // on one line.
            if narrow(kit) {
                TextLayout::default()
            } else {
                TextLayout::no_wrap()
            },
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The flag alone where two columns leave no room for the code beside it.
    let symbol = if narrow(kit) {
        marks::mark(commands, kit, offered)
    } else {
        badge(commands, kit, offered)
    };
    commands
        .entity(item_face)
        .add_children(&[symbol, item_words]);
    if on {
        let mark = commands
            .spawn((
                Text::new(crate::hud::glyph::CHECK.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
                TextColor(kit.look().accent),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(item_face).add_child(mark);
    }
    let item = controls::hit(
        commands,
        kit,
        item_face,
        Press::Shared(SharedPress::PickLang(offered)),
    );
    if let Some(table) = table {
        commands.entity(item).insert((
            Stop::item(table, "lang", u8::try_from(i).unwrap_or(u8::MAX)),
            Current(on),
        ));
    }
    item
}

// The cell must fit “Português (Brasil)” plus mark, code and check at the selected
// text size. A fixed world-pixel width clips the code on a Retina screen.
fn menu_width(kit: Kit) -> Val {
    let floor = if kit.m.touch() { 35. } else { 32. };
    px_fixed(kit.m.scaled(482.0).max(kit.m.small * floor))
}

/// A portrait phone in a browser: the window is narrower than the menu is.
fn narrow(kit: Kit) -> bool {
    kit.m.frame == Frame::Compact
}

/// How much of the window the menu may take: on a phone or a tablet held
/// upright it ends short of the left edge, whatever the text size. A native
/// canvas has more than it needs.
fn menu_most(kit: Kit) -> Val {
    if matches!(kit.m.frame, Frame::Compact | Frame::Narrow) {
        vw(88)
    } else {
        Val::Auto
    }
}

/// Builds the language popover card for the Lobby header.
pub(super) fn header(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let kit = reading_size(kit);
    let lang = state.lobby.lang();
    let card = commands
        .spawn((
            Role::Opaque,
            Node {
                width: menu_width(kit),
                max_width: menu_most(kit),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                padding: UiRect::all(kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground_of(kit.look(), crate::shellkit::glass::Density::Solid),
            crate::shellkit::glass::rim_of(kit.look()),
            surfaces::popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
            Press::Shared(SharedPress::PickerNothing),
        ))
        .id();
    contents(commands, kit, card, lang, None);
    card
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shellkit::{InputClass, Platform, ShellMetrics, TextSize, Viewport};
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};

    #[test]
    fn both_menus_fit_the_longest_name_and_code_at_large_scales() {
        for (width, height, step) in [
            (1280.0, 720.0, TextSize::M),
            (3008.0, 1541.0, TextSize::M),
            (3840.0, 2160.0, TextSize::Xl),
        ] {
            let (mut app, fonts) = crate::face::testing::layout_app();
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(Viewport::desktop(width, height), step),
                language: Lang::En,
            };
            let mut commands = app.world_mut().commands();
            let sign_in = front(&mut commands, kit, "test", Lang::PtBr, true);
            let lobby = header(&mut commands, &LobbyState::default(), kit);
            commands
                .spawn(Node {
                    width: px_fixed(width),
                    height: px_fixed(height),
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .add_children(&[sign_in, lobby]);
            app.world_mut().flush();
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            let mut text = world.query::<(&Text, &ChildOf)>();
            let cells = text
                .iter(world)
                .filter(|(label, _)| label.0 == Lang::PtBr.name())
                .map(|(_, parent)| world.get::<ComputedNode>(parent.parent()).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(cells.len(), 2);
            for cell in cells {
                assert!(cell.size().x > 0.0);
                assert!(
                    cell.content_size.x <= cell.size().x + 1.0,
                    "Portuguese label and code use {} of {} px at {width}",
                    cell.content_size.x,
                    cell.size().x,
                );
            }
        }
    }

    /// The Android app draws on 1280 units at least, scaled down to the phone's
    /// screen: its menu stays enlarged at every text size.
    #[test]
    fn a_native_phone_keeps_its_larger_languages() {
        let (_app, fonts) = crate::face::testing::layout_app();
        for step in [
            TextSize::Xs,
            TextSize::S,
            TextSize::M,
            TextSize::L,
            TextSize::Xl,
        ] {
            let view = Viewport {
                width: 1280.0,
                height: 720.0,
                platform: Platform::Mobile,
                input: InputClass::Touch,
            };
            let kit = reading_size(Kit {
                fonts: &fonts,
                m: ShellMetrics::of(view, step),
                language: Lang::En,
            });
            assert!(kit.m.small >= 22.0 && kit.m.hit >= 76.0, "{step:?}");
            assert!(!narrow(kit), "{step:?}");
        }
    }

    /// 20.12.2026: in a browser on a phone held upright the menu was built
    /// for a canvas twice as wide and hung from the language button, so its
    /// left column, English with it, stood outside the window.
    #[test]
    fn every_language_is_on_the_screen_of_an_upright_phone() {
        for (width, height, step) in [
            (360.0, 780.0, TextSize::M),
            (390.0, 780.0, TextSize::M),
            (390.0, 780.0, TextSize::Xl),
            (768.0, 1024.0, TextSize::M),
            (820.0, 1180.0, TextSize::M),
        ] {
            let (mut app, fonts) = crate::face::testing::layout_app();
            // The window a share of the screen is measured by.
            app.world_mut().spawn((
                Camera {
                    computed: ComputedCameraValues {
                        target_info: Some(RenderTargetInfo {
                            physical_size: Vec2::new(width, height).as_uvec2(),
                            scale_factor: 1.0,
                        }),
                        ..default()
                    },
                    ..default()
                },
                IsDefaultUiCamera,
            ));
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(
                    Viewport {
                        width,
                        height,
                        platform: Platform::Web,
                        input: InputClass::Touch,
                    },
                    step,
                ),
                language: Lang::En,
            };
            let state = LobbyState {
                front_menu: true,
                ..LobbyState::default()
            };
            let mut commands = app.world_mut().commands();
            let cluster =
                super::super::front::door::header_controls(&mut commands, &state, kit, false);
            commands
                .spawn(Node {
                    width: px_fixed(width),
                    height: px_fixed(height),
                    padding: UiRect::all(px_fixed(20.0)),
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .add_child(cluster);
            app.world_mut().flush();
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            let mut text = world.query::<(&Text, &ComputedNode, &UiGlobalTransform)>();
            for lang in Lang::ALL {
                let (_, name, at) = text
                    .iter(world)
                    .find(|(label, ..)| label.0 == lang.name())
                    .unwrap_or_else(|| panic!("no {}", lang.name()));
                let half = name.size() * 0.5;
                let (left, right) = (at.translation.x - half.x, at.translation.x + half.x);
                let bottom = at.translation.y + half.y;
                assert!(
                    half.x > 0.0 && left >= 0.0 && right <= width && bottom <= height,
                    "{} stands from {left} to {right}, down to {bottom}, of {width}",
                    lang.name(),
                );
            }
        }
    }
}
