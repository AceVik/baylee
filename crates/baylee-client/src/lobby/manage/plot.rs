//! A chart: the one way every section draws numbers over time or beside each
//! other. The picture itself is [`super::paint`]'s; here stand its words, what
//! one points at with the pointer, a finger or the arrows, and the way to the
//! same values as a table.

use super::blocks::{self, Room};
use super::draw::{figures, wide};
use super::paint::{self, Brush, heat, hue};
use super::{Action, Page, stops, table};
use crate::hud::{UiFonts, tf};
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::focus::OwnArrows;
use crate::shellkit::{Frame, InputClass, px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::Act;
use baylee_client_core::manage::desk::plot::{Axis, axis, names as on_axis};
use baylee_client_core::manage::desk::sheet::{Plot, Shape};
use baylee_client_kit::fonts::tf_bold;
use baylee_client_kit::glass;
use bevy::asset::RenderAssetUsages;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerLocation;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Where one points: at which chart, which of its places, and in a field at
/// which row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Pointed {
    chart: Option<&'static str>,
    place: usize,
    row: usize,
}

impl Pointed {
    /// The place of the chart `id` one points at.
    pub(super) fn at(&self, id: &str) -> Option<usize> {
        self.chart
            .is_some_and(|chart| chart == id)
            .then_some(self.place)
    }

    /// Points at the `place`th place of the chart `id`.
    #[cfg(test)]
    pub(super) const fn to(id: &'static str, place: usize) -> Self {
        Self {
            chart: Some(id),
            place,
            row: 0,
        }
    }
}

/// Where the picture of a chart stands.
#[derive(Component)]
pub(super) struct Canvas {
    plot: Plot,
    axis: Axis,
    lang: Lang,
    small: f32,
    /// How large it was painted.
    painted: UVec2,
    cross: Entity,
    tip: Entity,
}

/// How high a chart's picture is.
fn height(kit: Kit, plot: &Plot) -> f32 {
    let phone = kit.m.frame == Frame::Phone;
    if plot.shape == Shape::Field {
        return plot.series.len() as f32 * kit.m.scaled(if phone { 21.0 } else { 22.0 });
    }
    if phone {
        kit.m.scaled(136.0)
    } else {
        kit.m.scaled(188.0)
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one card, from its title to its axis"
)]
pub(super) fn draw(
    commands: &mut Commands,
    room: Room,
    plot: &Plot,
    names: stops::Names,
) -> Entity {
    let kit = room.kit;
    let plate = blocks::card(commands, kit);
    let empty = plot.is_empty();
    let other = (!empty).then_some((Act::AsTable(plot.id), Phrase::ManageAsTable, '\u{f0ce}'));
    let title = Some(plot.title.as_str());
    let top = table::top(commands, room, title, plot.note.as_deref(), other, names);
    commands.entity(plate).add_child(top);
    let high = height(kit, plot);
    if empty {
        let text = Phrase::ManageNothingYet.text(room.lang);
        let words = controls::label(commands, kit, text, kit.m.small * 1.04, kit.look().muted);
        let blank = commands
            .spawn((
                Node {
                    width: percent(100),
                    min_height: px_fixed(high * 0.5),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(words)
            .id();
        commands.entity(plate).add_child(blank);
        return plate;
    }
    let axis = axis(plot);
    let field = plot.shape == Shape::Field;
    let more = !plot.before.is_empty() || axis.limit(plot).is_some();
    if plot.series.len() > 1 || field || more {
        let legend = legend(commands, kit, room.lang, plot, &axis);
        commands.entity(plate).add_child(legend);
    }
    let small = kit.m.small * if kit.m.touch() { 1.0 } else { 0.94 };
    // What stands at the side: the height's values, or a field's rows.
    let side: Vec<(String, f32)> = if field {
        let rows = plot.series.len() as f32;
        plot.series
            .iter()
            .enumerate()
            .map(|(n, series)| (series.name.clone(), 1.0 - (n as f32 + 0.5) / rows))
            .collect()
    } else {
        axis.lines
            .iter()
            .map(|value| (plot.scale.say(room.lang, *value), axis.share(*value) as f32))
            .collect()
    };
    let gutter = side
        .iter()
        .map(|(text, _)| wide(text, small))
        .fold(0.0_f32, f32::max)
        + kit.m.scaled(8.0);
    let line = (small * baylee_client_kit::fonts::UI_SCALE * 1.25).ceil();
    let beside = commands
        .spawn((
            Node {
                width: px_fixed(gutter),
                height: px_fixed(high),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|beside| {
            let mut last = None::<f32>;
            for (text, share) in &side {
                let center = share * high;
                if last.is_some_and(|y| (y - center).abs() < line + 1.0) {
                    continue;
                }
                last = Some(center);
                beside
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: kit.m.px(8.0),
                            bottom: px_fixed(share * high - line * 0.5),
                            height: px_fixed(line),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Text::new(text),
                        figures(tf(kit.fonts, small)),
                        TextColor(kit.look().muted),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
            }
        })
        .id();
    // The last name under it is centred at its place and may reach over it.
    let count = plot.places.len();
    let widest = plot
        .places
        .iter()
        .map(|(_, short)| wide(short, small))
        .fold(0.0_f32, f32::max)
        * 1.12
        + 4.0;
    let across = room.wide - blocks::rim(kit) - gutter;
    let over = (widest * 0.5 - across / count.max(1) as f32 * 0.5)
        .max(0.0)
        .ceil();
    let across = across - over;
    let canvas = canvas(commands, room, plot, axis, names, high);
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                // Beside a chart with a longer head the feet are level.
                margin: UiRect::top(Val::Auto),
                padding: UiRect {
                    right: px_fixed(over),
                    // The highest value's name stands half over the picture.
                    top: px_fixed(if field { 0.0 } else { line * 0.5 }),
                    bottom: px_fixed(if field { 0.0 } else { line * 0.5 }),
                    ..default()
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[beside, canvas])
        .id();
    let under = commands
        .spawn((
            Node {
                width: percent(100),
                height: px_fixed(line),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|under| {
            for (place, name) in on_axis(plot, across, widest) {
                let middle = gutter + (place as f32 + 0.5) / count as f32 * across;
                under
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px_fixed(middle - widest * 0.5 - 2.0),
                            width: px_fixed(widest + 4.0),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Text::new(name),
                        figures(tf(kit.fonts, small)),
                        TextColor(kit.look().muted),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
            }
        })
        .id();
    commands.entity(plate).add_children(&[row, under]);
    plate
}

fn canvas(
    commands: &mut Commands,
    room: Room,
    plot: &Plot,
    axis: Axis,
    names: stops::Names,
    high: f32,
) -> Entity {
    let kit = room.kit;
    let field = plot.shape == Shape::Field;
    let cross = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                border: UiRect::all(px_fixed(if field { 2.0 } else { 0.0 })),
                border_radius: BorderRadius::all(px_fixed(if field { 3.0 } else { 0.0 })),
                ..default()
            },
            BackgroundColor(match plot.shape {
                Shape::Lines => kit.look().ink.with_alpha(0.55),
                Shape::Bars | Shape::Beside => kit.look().ink.with_alpha(0.08),
                Shape::Field => Color::NONE,
            }),
            BorderColor::all(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    let tip = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(7.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            glass::pane_of(kit.look(), glass::Density::Solid),
            ZIndex(3),
            Pickable::IGNORE,
        ))
        .id();
    let does = if plot.opens.is_empty() {
        Action::Nothing
    } else {
        Action::Pointed(plot.id)
    };
    commands
        .spawn((
            Canvas {
                plot: plot.clone(),
                axis,
                lang: room.lang,
                small: kit.m.small,
                painted: UVec2::ZERO,
                cross,
                tip,
            },
            does,
            stops::nth(names.rows, 0),
            OwnArrows,
            ImageNode::default(),
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                height: px_fixed(high),
                ..default()
            },
        ))
        .add_children(&[cross, tip])
        .id()
}

/// Which colour is which series; for a field, how full stands for how much.
fn legend(commands: &mut Commands, kit: Kit, lang: Lang, plot: &Plot, axis: &Axis) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(14.0),
                row_gap: kit.m.px(2.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = |text: &str| {
        (
            Text::new(text),
            figures(tf(kit.fonts, kit.m.small)),
            TextColor(kit.look().muted),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        )
    };
    if plot.shape == Shape::Field {
        commands.entity(row).with_children(|row| {
            row.spawn(words(&plot.scale.say(lang, axis.least)));
            row.spawn((
                Node {
                    column_gap: px_fixed(2.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|steps| {
                for step in 0..6_u8 {
                    steps.spawn((
                        Node {
                            width: kit.m.px(16.0),
                            height: kit.m.px(10.0),
                            border_radius: BorderRadius::all(px_fixed(2.0)),
                            ..default()
                        },
                        BackgroundColor(heat(f32::from(step) / 5.0)),
                        Pickable::IGNORE,
                    ));
                }
            });
            row.spawn(words(&plot.scale.say(lang, axis.most)));
        });
        return row;
    }
    for (name, colour) in coloured(plot) {
        let mark = swatch(kit, plot.shape, colour);
        commands.entity(row).with_children(|row| {
            row.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|entry| {
                entry.spawn(mark);
                entry.spawn(words(name));
            });
        });
    }
    if let Some(limit) = axis.limit(plot) {
        let said = Phrase::ManageNoticeFrom.fill(lang, &[&plot.scale.say(lang, limit)]);
        let dash = || {
            (
                Node {
                    width: kit.m.px(5.0),
                    height: kit.m.px(2.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(kit.look().ink.with_alpha(0.5)),
                Pickable::IGNORE,
            )
        };
        commands.entity(row).with_children(|row| {
            row.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(3.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|entry| {
                entry.spawn(dash());
                entry.spawn(dash());
                entry.spawn(words(&said));
            });
        });
    }
    row
}

/// Every line's name and colour, those of the time before last.
fn coloured(plot: &Plot) -> impl Iterator<Item = (&str, Color)> {
    let now = plot.series.iter().map(|of| (&*of.name, hue(of.hue)));
    let before = plot.before.iter().enumerate();
    now.chain(before.map(|(n, of)| (&*of.name, paint::before(plot, n))))
}

/// A series' colour in the form its marks have.
fn swatch(kit: Kit, shape: Shape, colour: Color) -> impl Bundle + use<> {
    let (width, height) = if shape == Shape::Lines {
        (14.0, 3.0)
    } else {
        (10.0, 10.0)
    };
    (
        Node {
            width: kit.m.px(width),
            height: kit.m.px(height),
            border_radius: BorderRadius::all(px_fixed(2.0)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(colour),
        Pickable::IGNORE,
    )
}

/// Paints every chart that has a size it was not painted in.
pub(super) fn paint(
    mut canvases: Query<(&mut Canvas, &ComputedNode, &mut ImageNode)>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let Some(mut images) = images else { return };
    for (mut canvas, node, mut shown) in &mut canvases {
        let size = node.size().round().as_uvec2().min(UVec2::splat(8192));
        if size.min_element() == 0 || canvas.painted == size {
            continue;
        }
        let brush = Brush {
            size,
            unit: node.inverse_scale_factor().max(f32::EPSILON).recip(),
            ink: tokens::INK,
        };
        let pixels = paint::paint(&canvas.plot, &canvas.axis, brush);
        let extent = Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        };
        shown.image = images.add(Image::new(
            extent,
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
        canvas.painted = size;
    }
}

/// Follows the pointer, the finger and the arrows over the charts, and shows
/// what stands there.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
#[expect(
    clippy::too_many_lines,
    reason = "one pointer, from where it is to what it says"
)]
pub(super) fn point(
    mut commands: Commands,
    mut page: ResMut<Page>,
    fonts: Option<Res<UiFonts>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    input: Option<Res<InputClass>>,
    focus: Option<Res<InputFocus>>,
    walked: Option<Res<InputFocusVisible>>,
    pointers: Query<&PointerLocation>,
    canvases: Query<(
        Entity,
        Ref<Canvas>,
        &ComputedNode,
        &UiGlobalTransform,
        &Hovered,
    )>,
    mut nodes: Query<&mut Node>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    mut last: Local<Option<(Entity, Pointed)>>,
) {
    if canvases.is_empty() {
        *last = None;
        return;
    }
    let class = input.as_deref().copied();
    let touch = class == Some(InputClass::Touch);
    let mut pointed = page.pointed;
    let mut found = false;
    for (entity, canvas, node, at, over) in &canvases {
        let (places, rows) = (canvas.plot.places.len(), canvas.plot.series.len());
        if places == 0 || rows == 0 {
            continue;
        }
        if over.get() {
            let dots = windows.iter().next().map_or(1.0, Window::scale_factor);
            let size = node.size();
            let corner = at.translation - size * 0.5;
            let here = pointers
                .iter()
                .filter_map(|pointer| Some(pointer.location()?.position * dots - corner))
                .find(|here| here.cmpge(Vec2::ZERO).all() && here.cmplt(size.max(Vec2::ONE)).all());
            if let Some(here) = here {
                let part = here / size.max(Vec2::ONE);
                pointed = Pointed {
                    chart: Some(canvas.plot.id),
                    place: ((part.x * places as f32) as usize).min(places - 1),
                    row: ((part.y * rows as f32) as usize).min(rows - 1),
                };
                found = true;
            }
        } else if canvas.is_added() && pointed.chart == Some(canvas.plot.id) {
            // Drawn again with a new answer: one still points at it.
            found = true;
        }
        let walks = walked.as_ref().is_some_and(|walked| walked.0)
            && focus.as_ref().and_then(|focus| focus.get()) == Some(entity);
        if walks {
            found = true;
            if pointed.chart != Some(canvas.plot.id) {
                pointed = Pointed {
                    chart: Some(canvas.plot.id),
                    place: places - 1,
                    row: 0,
                };
            }
            if let Some(keys) = &keys {
                let hit = |key| keys.just_pressed(key);
                if hit(KeyCode::ArrowLeft) {
                    pointed.place = pointed.place.saturating_sub(1);
                } else if hit(KeyCode::ArrowRight) {
                    pointed.place += 1;
                } else if hit(KeyCode::Home) {
                    pointed.place = 0;
                } else if hit(KeyCode::End) {
                    pointed.place = places - 1;
                } else if hit(KeyCode::ArrowUp) {
                    pointed.row = pointed.row.saturating_sub(1);
                } else if hit(KeyCode::ArrowDown) {
                    pointed.row += 1;
                }
            }
        }
        if pointed.chart == Some(canvas.plot.id) {
            pointed.place = pointed.place.min(places - 1);
            pointed.row = pointed.row.min(rows - 1);
        }
    }
    // A finger that is lifted leaves what it showed, until it taps elsewhere.
    let rests = touch && pointers.iter().all(|pointer| pointer.location().is_none());
    if !found && !rests {
        pointed = Pointed::default();
    }
    if page.pointed != pointed {
        page.bypass_change_detection().pointed = pointed;
    }
    let shown = canvases
        .iter()
        .find(|(_, canvas, ..)| pointed.chart == Some(canvas.plot.id))
        .map(|(entity, ..)| (entity, pointed));
    if *last == shown {
        return;
    }
    if let Some((was, _)) = *last
        && shown.is_none_or(|(now, _)| now != was)
        && let Ok((_, canvas, ..)) = canvases.get(was)
    {
        for part in [canvas.cross, canvas.tip] {
            if let Ok(mut node) = nodes.get_mut(part) {
                node.display = Display::None;
            }
        }
    }
    *last = shown;
    let (Some((entity, _)), Some(fonts)) = (shown, fonts) else {
        return;
    };
    let Ok((_, canvas, node, ..)) = canvases.get(entity) else {
        return;
    };
    let (metrics, _) = super::draw::metrics_of(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        class.as_ref(),
    );
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: canvas.lang,
    };
    let size = node.size() * node.inverse_scale_factor();
    mark(&mut nodes, &canvas, pointed, size);
    tell(&mut commands, &mut nodes, kit, &canvas, pointed, size);
}

/// Puts the mark at the place one points at.
fn mark(nodes: &mut Query<&mut Node>, canvas: &Canvas, pointed: Pointed, size: Vec2) {
    let Ok(mut cross) = nodes.get_mut(canvas.cross) else {
        return;
    };
    let each = size.x / canvas.plot.places.len() as f32;
    let left = pointed.place as f32 * each;
    cross.display = Display::Flex;
    match canvas.plot.shape {
        Shape::Lines => {
            cross.left = px_fixed(left + each * 0.5 - 0.5);
            cross.width = px_fixed(1.0);
            cross.top = px_fixed(0.0);
            cross.height = percent(100);
        }
        Shape::Bars | Shape::Beside => {
            cross.left = px_fixed(left);
            cross.width = px_fixed(each);
            cross.top = px_fixed(0.0);
            cross.height = percent(100);
        }
        Shape::Field => {
            let down = size.y / canvas.plot.series.len() as f32;
            cross.left = px_fixed(left);
            cross.width = px_fixed(each);
            cross.top = px_fixed(pointed.row as f32 * down);
            cross.height = px_fixed(down);
        }
    }
}

/// Says beside the mark which place it is and what the values are.
fn tell(
    commands: &mut Commands,
    nodes: &mut Query<&mut Node>,
    kit: Kit,
    canvas: &Canvas,
    pointed: Pointed,
    size: Vec2,
) {
    let plot = &canvas.plot;
    let say = |value: Option<f64>| {
        value.map_or_else(
            || "\u{2013}".to_owned(),
            |value| plot.scale.say(canvas.lang, value),
        )
    };
    let field = plot.shape == Shape::Field;
    let several = plot.series.len() + plot.before.len() > 1 && !field;
    let lines: Vec<(Option<Color>, String, String)> = plot
        .series
        .iter()
        .chain(&plot.before)
        .zip(coloured(plot))
        .enumerate()
        .filter(|(row, _)| !field || *row == pointed.row)
        .map(|(_, (series, (name, colour)))| {
            let value = series.values.get(pointed.place).copied().flatten();
            (several.then_some(colour), name.to_owned(), say(value))
        })
        .collect();
    let name = &plot.places[pointed.place].0;
    let broad = lines
        .iter()
        .map(|(_, name, value)| wide(name, canvas.small) + wide(value, canvas.small))
        .fold(wide(name, canvas.small), f32::max)
        + kit.m.scaled(64.0);
    if let Ok(mut tip) = nodes.get_mut(canvas.tip) {
        let each = size.x / plot.places.len() as f32;
        let middle = (pointed.place as f32 + 0.5) * each;
        let apart = kit.m.scaled(10.0) + if field { each * 0.5 } else { 0.0 };
        let left = if middle + apart + broad <= size.x {
            middle + apart
        } else {
            (middle - apart - broad).max(size.x.min(broad) - broad)
        };
        tip.display = Display::Flex;
        tip.left = px_fixed(left.floor());
        tip.width = px_fixed(broad.ceil());
        tip.top = px_fixed(if field {
            // Over the row, or under it at the top.
            let down = size.y / plot.series.len() as f32;
            if pointed.row > 2 {
                (pointed.row as f32 - 2.4) * down
            } else {
                (pointed.row as f32 + 1.2) * down
            }
        } else {
            4.0
        });
    }
    let ink = kit.look().ink;
    let muted = kit.look().muted;
    let shape = plot.shape;
    commands
        .entity(canvas.tip)
        .despawn_children()
        .with_children(|tip| {
            tip.spawn((
                Text::new(name),
                figures(tf_bold(kit.fonts, canvas.small)),
                TextColor(ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            for (colour, name, value) in lines {
                tip.spawn((
                    Node {
                        width: percent(100),
                        align_items: AlignItems::Center,
                        column_gap: kit.m.px(6.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|line| {
                    if let Some(colour) = colour {
                        line.spawn(swatch(kit, shape, colour));
                    }
                    line.spawn((
                        Text::new(name),
                        tf(kit.fonts, canvas.small),
                        TextColor(muted),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
                    line.spawn((
                        Text::new(value),
                        figures(tf_bold(kit.fonts, canvas.small)),
                        TextColor(ink),
                        TextLayout::no_wrap(),
                        Node {
                            margin: UiRect::left(Val::Auto),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                });
            }
        });
}
