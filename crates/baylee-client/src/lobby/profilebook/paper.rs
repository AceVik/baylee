//! The book itself: the painted plate, the bookmarks that come out from
//! behind its pages, the ribbon's end, the page a small window shows, and the
//! paper that hides and turns.

use super::facts::Facts;
use super::pen::{FADED, HAIR, Hand, INK, Pen};
use super::{Ask, Kind, Lead, Mount};
use crate::hud::UiFonts;
use crate::lobby::Press;
use crate::lobby::header::HeaderPress;
use crate::lobby::home::scene::{MASTER_PICTURE, master_shares};
use crate::sizes::Sizes;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::Area;
use baylee_client_core::lobby::profilebook::{
    Chapter, INK_LINE, INK_STEP, Ink, Look, RIBBON_END, RIBBON_END_CUT, Side, tab,
};
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The leather a small page lies on, and the pale ink on a bookmark.
const LEATHER_DARK: Color = Color::srgb(0.305, 0.156, 0.098);
const PALE_INK: Color = Color::srgb(0.918, 0.851, 0.698);
/// The hide a bookmark is cut from, and the waxed thread of its seam.
const HIDE: Color = Color::srgb(0.385, 0.190, 0.118);
const THREAD: Color = Color::srgb(0.800, 0.655, 0.440);

/// What the paper's shader reads (`leaf.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct PaperParams {
    master: Vec4,
    look: Vec4,
    ink: Vec4,
    leaves: [Vec4; 5],
}

/// The painting as paper.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct PaperMaterial {
    #[uniform(0)]
    pub(super) params: PaperParams,
    #[texture(1)]
    #[sampler(2)]
    plate: Handle<Image>,
}

impl UiMaterial for PaperMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/profilebook/leaf.wesl".into()
    }
}

/// What a bookmark's shader reads (`tongue.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct TongueParams {
    colour: Vec4,
    thread: Vec4,
    look: Vec4,
}

/// A bookmark's leather or cloth.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct TongueMaterial {
    #[uniform(0)]
    params: TongueParams,
}

impl UiMaterial for TongueMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/profilebook/tongue.wesl".into()
    }
}

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "leaf.wesl");
    embedded_asset!(app, "tongue.wesl");
    if app.get_sub_app(bevy::render::RenderApp).is_some() {
        app.add_plugins((
            UiMaterialPlugin::<PaperMaterial>::default(),
            UiMaterialPlugin::<TongueMaterial>::default(),
        ));
    }
}

/// The master's place in a mount, as the shader wants it.
fn shares(mount: &Mount) -> Vec4 {
    master_shares(&mount.master, mount.window)
}

impl PaperParams {
    /// The painting itself.
    fn plate(mount: &Mount, pixels: f32) -> Self {
        Self {
            master: shares(mount),
            look: Vec4::new(0.0, f32::from(mount.kind == Kind::Over), pixels, 0.0),
            ..Self::default()
        }
    }

    /// What hides the ink now, and the leaves in the air.
    pub(super) fn over(mount: &Mount, pixels: f32, look: &Look) -> Self {
        let ink = match look.ink {
            Ink::Dry => Vec4::ZERO,
            Ink::Going(left) => Vec4::new(1.0, left, 0.0, 0.0),
            Ink::Blank => Vec4::new(1.0, 0.0, 0.0, 0.0),
            Ink::Coming(seconds) => Vec4::new(2.0, seconds, INK_STEP, INK_LINE),
        };
        // The one closest to standing upright lies on top of the others.
        let mut order: Vec<f32> = look.leaves.iter().map(|leaf| leaf.over).collect();
        order.sort_by(|a, b| (b - 0.5).abs().total_cmp(&(a - 0.5).abs()));
        let mut leaves = [Vec4::ZERO; 5];
        for (slot, over) in leaves.iter_mut().zip(&order) {
            slot.x = *over;
        }
        #[allow(clippy::cast_precision_loss)] // five at most
        let count = order.len().min(5) as f32;
        Self {
            master: shares(mount),
            look: Vec4::new(1.0, 0.0, pixels, count),
            ink,
            leaves,
        }
    }
}

/// A node filled with the painting's material, once there is a renderer.
pub(super) fn papered(c: &mut Commands, parent: Entity, params: PaperParams, marker: impl Bundle) {
    let node = c
        .spawn((
            ChildOf(parent),
            crate::lobby::home::full(),
            Pickable::IGNORE,
            marker,
        ))
        .id();
    c.queue(move |world: &mut World| {
        let Some(server) = world.get_resource::<AssetServer>().cloned() else {
            return;
        };
        let Some(mut sizes) = world.get_resource_mut::<Sizes>() else {
            return;
        };
        let plate = sizes.colours(&server, MASTER_PICTURE);
        let Some(mut materials) = world.get_resource_mut::<Assets<PaperMaterial>>() else {
            return;
        };
        let material = materials.add(PaperMaterial { params, plate });
        if let Ok(mut node) = world.get_entity_mut(node) {
            node.insert(MaterialNode(material));
        }
    });
}

/// The plate under everything, where the home does not draw it already.
pub(super) fn plate(c: &mut Commands, root: Entity, mount: &Mount, pixels: f32) {
    if mount.kind == Kind::Page {
        // The leather the page lies on.
        c.entity(root).insert(BackgroundColor(LEATHER_DARK));
        return;
    }
    if mount.kind == Kind::Over {
        papered(c, root, PaperParams::plate(mount, pixels), ());
    }
}

/// The paper of one small page, inside its rim, under its own ink.
pub(super) fn page(c: &mut Commands, on: Entity, mount: &Mount, pixels: f32) {
    papered(c, on, PaperParams::plate(mount, pixels), ());
    // The gutter's shade at the left.
    c.spawn((
        ChildOf(on),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(mount.window.0 * 0.05),
            height: percent(100),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_right(vec![
            Color::srgba(0.24, 0.14, 0.06, 0.35).into(),
            Color::srgba(0.24, 0.14, 0.06, 0.0).into(),
        ])),
        Pickable::IGNORE,
    ));
}

/// A slip of lighter paper laid on a page.
const SLIP: Color = Color::srgb(0.925, 0.858, 0.725);

/// The ribbon of the painting itself.
const RIBBON_RED: Color = Color::srgb(0.780, 0.110, 0.120);

/// The ribbon's end under the book's foot, in the league's colour. The
/// ribbon lies between later leaves: no part of it is on a page, where it
/// would cover what is written.
pub(super) fn ribbon(c: &mut Commands, root: Entity, mount: &Mount, metal: Option<Color>, z: i32) {
    if mount.kind == Kind::Page {
        return;
    }
    let area = mount.area(RIBBON_END);
    let node = c
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.height()),
                ..default()
            },
            ZIndex(z),
            Pickable::IGNORE,
        ))
        .id();
    let (x0, y0, x1, y1) = RIBBON_END_CUT;
    super::art::into(
        c,
        node,
        super::art::RIBBON,
        metal.unwrap_or(RIBBON_RED),
        Some(Rect::new(x0, y0, x1, y1)),
    );
}

/// A bookmark: which chapter it opens, and whether it is the open one.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Tab {
    pub chapter: Chapter,
    pub open: bool,
}

/// By how many degrees a bookmark was sewn in askew.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(super) struct Tilt(pub f32);

/// How a bookmark lies: how much of its box is seen before the page covers
/// it, and its tilt.
#[derive(Clone, Copy)]
struct Sewn {
    seen: f32,
    tilt: f32,
}

/// The bookmarks: tongues that come out from behind the pages' upper edge on
/// a spread, and from behind a small page's in a row that scrolls sideways.
pub(super) fn tabs(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    mount: &Mount,
    (all, open): (&[Chapter], Chapter),
    strip: f32,
) {
    if mount.kind != Kind::Page {
        for (at, chapter) in all.iter().copied().enumerate() {
            let Some(tongue) = tab(at, all.len(), chapter == open) else {
                continue;
            };
            let area = mount.area(tongue.area);
            let edge = mount.area(Area::of(0.0, tongue.edge, 0.0, tongue.edge)).y0;
            let node = Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.height()),
                ..default()
            };
            let sewn = Sewn {
                seen: ((edge - area.y0) / area.height()).clamp(0.2, 1.0),
                tilt: tongue.tilt,
            };
            bookmark(
                c,
                pen,
                root,
                (node, sewn, mount.dense),
                (at, chapter, chapter == open),
                0,
            );
        }
        return;
    }
    // The leather the tongues lie on, down to where the paper begins.
    let at = |points: f32| points * mount.point;
    let high = at(super::TABS_HIGH);
    c.spawn((
        ChildOf(root),
        Node {
            position_type: PositionType::Absolute,
            left: px(mount.rim.x0),
            top: px(mount.rim.y0),
            width: px(mount.window.0),
            height: px(high),
            ..default()
        },
        BackgroundColor(LEATHER_DARK),
        ZIndex(-1),
        Pickable::IGNORE,
    ));
    let row = c
        .spawn((
            ChildOf(root),
            super::TabRow::default(),
            crate::lobby::carry::Dock,
            Node {
                position_type: PositionType::Absolute,
                left: px(mount.rim.x0),
                top: px(mount.rim.y0),
                width: px(mount.window.0),
                height: px(high),
                column_gap: px(at(2.0)),
                padding: UiRect::horizontal(px(at(6.0))),
                align_items: AlignItems::End,
                overflow: Overflow::scroll_x(),
                ..default()
            },
            ScrollPosition(Vec2::new(strip, 0.0)),
            baylee_client_kit::scroll::WheelScrolls,
            ZIndex(0),
        ))
        .id();
    for (n, chapter) in all.iter().copied().enumerate() {
        let on = chapter == open;
        let node = Node {
            height: px(at(super::TABS_HIGH - if on { 0.0 } else { 4.0 })),
            min_width: px(at(80.0)),
            padding: UiRect::horizontal(px(at(16.0))),
            flex_shrink: 0.0,
            ..default()
        };
        let sewn = Sewn {
            seen: 1.0,
            tilt: 0.0,
        };
        bookmark(c, pen, row, (node, sewn, mount.dense), (n, chapter, on), 0);
    }
    // The page lies over their ends and throws its shade on them.
    c.spawn((
        ChildOf(root),
        Node {
            position_type: PositionType::Absolute,
            left: px(mount.rim.x0),
            top: px(mount.rim.y0 + high - at(7.0)),
            width: px(mount.window.0),
            height: px(at(7.0)),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            Color::srgba(0.05, 0.02, 0.0, 0.0).into(),
            Color::srgba(0.05, 0.02, 0.0, 0.5).into(),
        ])),
        ZIndex(1),
        Pickable::IGNORE,
    ));
}

/// The pages' own painted edge again, over the bookmarks' ends, so that they
/// come out from behind the paper however the page bows.
pub(super) fn edge(c: &mut Commands, layer: Entity, mount: &Mount) {
    if mount.kind == Kind::Page {
        return;
    }
    let params = PaperParams {
        look: Vec4::new(2.0, 0.0, mount.pixels(), 0.0),
        ..PaperParams::plate(mount, mount.pixels())
    };
    papered(c, layer, params, ());
}

/// One length of a bookmark's making: its seam, its rounding, its rim. It
/// grows with the book and stays workable in a small one.
fn stitch(pen: &Pen) -> f32 {
    stitch_of(pen.s, pen.point)
}

/// The same from a mount's measures, for what is drawn round a tongue.
pub(super) fn stitch_of(s: f32, point: f32) -> f32 {
    s.max(0.72 * point)
}

/// How far inside its node a tongue's leather begins, in stitches: the room
/// its shadow has (`tongue.wesl` knows the same number as `rim`).
pub(super) const TONGUE_RIM: f32 = 5.0;

/// One bookmark of leather, or of cloth in the league's metal while it is
/// open.
fn bookmark(
    c: &mut Commands,
    pen: &Pen,
    parent: Entity,
    (node, sewn, dense): (Node, Sewn, f32),
    (at, chapter, open): (usize, Chapter, bool),
    z: i32,
) {
    let unit = stitch(pen);
    // No two hides are one colour.
    #[allow(clippy::cast_precision_loss)] // six bookmarks
    let seed = at as f32 * 7.31 + 1.7;
    let (colour, ink, thread) = if open {
        let ink = dark_ink(pen.metal);
        (pen.metal, ink, ink.with_alpha(0.5))
    } else {
        let hide = HIDE.mix(&LEATHER_DARK, [0.0, 0.35, 0.15][at % 3]);
        (hide, PALE_INK, THREAD.with_alpha(0.8))
    };
    let node_wide = match node.width {
        Val::Px(wide) => Some(wide),
        _ => None,
    };
    let Val::Px(high) = node.height else {
        return;
    };
    let tab = c
        .spawn((
            ChildOf(parent),
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect {
                    top: px(TONGUE_RIM * unit),
                    bottom: px(high * (1.0 - sewn.seen)),
                    ..node.padding
                },
                ..node
            },
            UiTransform::from_rotation(Rot2::degrees(sewn.tilt)),
            Tilt(sewn.tilt),
            Tab { chapter, open },
            ZIndex(z + i32::from(open)),
        ))
        .id();
    let linear = |colour: Color, a: f32| {
        let l = colour.to_linear();
        Vec4::new(l.red, l.green, l.blue, a)
    };
    let params = TongueParams {
        colour: linear(colour, f32::from(u8::from(open))),
        thread: linear(thread, thread.alpha()),
        look: Vec4::new(seed, unit * dense, sewn.seen, 0.0),
    };
    c.queue(move |world: &mut World| {
        let Some(mut materials) = world.get_resource_mut::<Assets<TongueMaterial>>() else {
            return;
        };
        let material = materials.add(TongueMaterial { params });
        if let Ok(mut tab) = world.get_entity_mut(tab) {
            tab.insert(MaterialNode(material));
        }
    });
    let name = chapter.name().text(pen.lang);
    // A long word is set smaller before it is cut: it has to be read.
    let body = match node_wide {
        Some(wide) => (wide - 2.0 * 9.5 * unit) * 0.92,
        None => f32::MAX,
    };
    let size = pen.fitting(std::iter::once(name), body, if open { 20.0 } else { 18.0 });
    let hold = c
        .spawn((
            ChildOf(tab),
            Node {
                max_width: if pen.touch { Val::Auto } else { percent(86) },
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let hand = if open { Hand::Strong } else { Hand::Serif };
    let words = pen.run(c, hold, (hand, size, ink), name);
    // Pressed into the hide: a dark line under each letter, a light one on
    // the open one's cloth.
    let pressed = if open {
        Color::srgba(1.0, 0.96, 0.84, 0.35)
    } else {
        Color::srgba(0.10, 0.04, 0.02, 0.6)
    };
    c.entity(words).insert(TextShadow {
        offset: Vec2::new(0.0, pen.least(1.0, 0.8)),
        color: pressed,
    });
    pen.mark(c, tab, at, Lead::Go(chapter, None), name, open);
}

/// Ink that can be read on the open bookmark's metal.
fn dark_ink(metal: Color) -> Color {
    if metal.to_linear().luminance() < 0.12 {
        PALE_INK
    } else {
        Color::srgb(0.169, 0.106, 0.043)
    }
}

/// The player's portrait in the round frame of their best rank, which every
/// disc of a known player wears (`ranked_profile::wear_frames`).
pub(super) fn portrait(c: &mut Commands, pen: &Pen, row: Entity, facts: &Facts, side: f32) {
    let known = !facts.handle.is_empty() && !facts.handle.starts_with('@');
    let name = if known {
        facts.handle.as_str()
    } else {
        facts.name.as_str()
    };
    let disc = crate::shellkit::avatar::disc(c, pen.fonts, name, side);
    let hold = c
        .spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(side),
                height: px(side),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(hold).add_child(disc);
    if known && !facts.own() {
        c.entity(hold).insert((
            Pickable::default(),
            crate::shellkit::avatar::PersonLink::named(&facts.handle, false),
        ));
    }
    if super::pen::metal_of(facts).is_none() {
        // Without a rank the portrait lies in a plain brass ring.
        let (band, out) = (side * 0.032, side * 0.012);
        c.spawn((
            ChildOf(hold),
            Node {
                position_type: PositionType::Absolute,
                left: px(-out),
                top: px(-out),
                width: px(side + 2.0 * out),
                height: px(side + 2.0 * out),
                border: UiRect::all(px(band)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            ZIndex(1),
            BorderGradient::from(LinearGradient::new(
                150.0_f32.to_radians(),
                vec![
                    super::pen::BRASS.lighter(0.12).into(),
                    super::pen::BRASS.darker(0.16).into(),
                    super::pen::BRASS.lighter(0.04).into(),
                ],
            )),
            Pickable::IGNORE,
        ));
    }
    if !known && facts.handle.starts_with('@') {
        // Known by the account alone: the frame belongs to that.
        c.entity(disc)
            .insert(super::PortraitKey(facts.handle.clone()));
    }
}

/// The way out of a book that lies over a page: brass words on the dark wood.
pub(super) fn close(c: &mut Commands, pen: &Pen, root: Entity, mount: &Mount, z: i32) {
    if mount.kind != Kind::Over {
        return;
    }
    let node = c
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(pen.px(28.0)),
                top: px(pen.px(18.0)),
                padding: UiRect::axes(px(pen.px(14.0)), px(pen.px(8.0))),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.02, 0.62)),
            ZIndex(z),
        ))
        .id();
    let text = Phrase::BookClose.text(pen.lang);
    pen.run(
        c,
        node,
        (Hand::Bold, 18.0, PALE_INK),
        &format!("\u{2039} {text}"),
    );
    pen.named(c, node, "close", Lead::Ask(Ask::Close), text);
}

/// Which leaf of how many is open, and what the next one is about.
pub(super) type Where = (usize, usize, Option<Vec<String>>);

/// The foot of a small page: the way back, the one to a table that waits for
/// the reader, which leaf this is, and the next
/// one's groups with a turned-up corner.
pub(super) fn bar(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    mount: &Mount,
    ((leaf, leaves, next), home): (Where, Option<String>),
    z: i32,
) {
    let at = |points: f32| points * mount.point;
    let row = c
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(mount.rim.x0),
                bottom: px(mount.rim.y1),
                width: px(mount.window.0),
                height: px(at(super::BAR_HIGH)),
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(z),
            Pickable::IGNORE,
        ))
        .id();
    let half = mount.window.0 * 0.5;
    let button = |c: &mut Commands, id: &'static str, text: String, wide: Val, lead: Lead| {
        let hold = c
            .spawn((
                ChildOf(row),
                Node {
                    height: px(at(super::BAR_HIGH)),
                    min_width: px(at(44.0)),
                    width: wide,
                    margin: if id == "leaf-next" {
                        UiRect::left(Val::Auto)
                    } else {
                        UiRect::ZERO
                    },
                    padding: UiRect::horizontal(px(at(14.0))),
                    align_items: AlignItems::Center,
                    justify_content: if id == "leaf-next" {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    overflow: Overflow::clip_x(),
                    ..default()
                },
            ))
            .id();
        pen.run(c, hold, (Hand::Bold, 18.0, pen.ink), &text);
        let words = text.trim_matches(['\u{2039}', '\u{203a}', ' ']);
        pen.named(
            c,
            hold,
            id,
            lead,
            if words.is_empty() { &text } else { words },
        );
    };
    let (word, back) = if leaf > 0 {
        ("\u{2039}".to_owned(), Lead::Leaf(-1))
    } else {
        (
            format!("\u{2039} {}", Phrase::BookLobby.text(pen.lang)),
            Lead::Ask(Ask::Close),
        )
    };
    button(c, "leaf-back", word, Val::Auto, back);
    // The lobby's top line lies under a small page, and with it the way back
    // to a table that waits.
    if let Some(home) = home {
        let lead = Lead::Press(Press::Header(HeaderPress::Return));
        button(c, "return", format!("{home} \u{203a}"), Val::Auto, lead);
    }
    // The count stands in the middle whatever is written beside it.
    pen.under(
        c,
        row,
        (Hand::Sans, 17.0, FADED),
        &format!("{} / {leaves}", leaf + 1),
        (0.0, 20.0, mount.window.0),
    );
    let lead = next.is_some();
    if let Some(names) = next {
        let room = half - at(24.0);
        let words = format!("{} \u{203a}", first_of(&names, room - at(28.0), pen));
        button(c, "leaf-next", words, px(room), Lead::Leaf(1));
    }
    if lead {
        corner(c, root, mount, z);
    }
}

/// As many of the next leaf's headings as the room takes; the first always.
fn first_of(names: &[String], room: f32, pen: &Pen) -> String {
    let size = pen.size(18.0);
    let mut line = String::new();
    for name in names {
        let longer = if line.is_empty() {
            name.clone()
        } else {
            format!("{line} \u{b7} {name}")
        };
        if !line.is_empty() && super::pen::breadth(&longer) * size > room {
            break;
        }
        line = longer;
    }
    // One that is too long by itself is cut at its last whole sign.
    while super::pen::breadth(&line) * size > room && line.chars().count() > 4 {
        line.pop();
        if super::pen::breadth(&line) * size <= room {
            line = format!("{}\u{2026}", line.trim_end());
            break;
        }
    }
    line
}

/// A corner of the page turned up where the next leaf waits.
fn corner(c: &mut Commands, root: Entity, mount: &Mount, z: i32) {
    // The fold sits inside the 44-point next button, including its very tip.
    let reach = 40.0 * mount.point;
    let side = 22.0 * mount.point;
    let hit = c
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                right: px(mount.rim.x1),
                bottom: px(mount.rim.y1),
                width: px(reach),
                height: px(reach),
                ..default()
            },
            ZIndex(z),
            crate::ui_button::UiButton,
            Lead::Leaf(1),
        ))
        .id();
    c.spawn((
        ChildOf(hit),
        Node {
            position_type: PositionType::Absolute,
            right: px(0),
            bottom: px(0),
            width: px(side),
            height: px(side),
            ..default()
        },
        BackgroundGradient::from(LinearGradient {
            angle: LinearGradient::TO_BOTTOM_RIGHT,
            stops: vec![
                ColorStop::percent(Color::NONE, 0.0),
                ColorStop::percent(Color::NONE, 42.0),
                ColorStop::percent(Color::srgba(0.24, 0.14, 0.06, 0.45), 48.0),
                ColorStop::percent(Color::srgb(0.96, 0.92, 0.83), 52.0),
                ColorStop::percent(Color::srgb(0.80, 0.71, 0.54), 58.0),
                ColorStop::percent(LEATHER_DARK, 60.0),
                ColorStop::percent(LEATHER_DARK, 100.0),
            ],
            ..default()
        }),
        ZIndex(z),
        Pickable::IGNORE,
    ));
}

/// What stands at the foot of a page.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Foot(pub Side);

/// The foot's own box.
pub(super) fn foot(c: &mut Commands, on: Entity, side: Side, area: &Area, small: bool) {
    let foot = c
        .spawn((
            ChildOf(on),
            Foot(side),
            Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.height()),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if small {
        // On a small page a note lies over the foot's own words.
        c.entity(foot)
            .insert(GlobalZIndex(crate::social::window::G_PANEL + 88));
    } else if side == Side::Left {
        c.entity(foot).insert(crate::lobby::carry::Dock);
    }
}

/// Writes a page's foot: what is pointed at, or the page's number.
pub(super) fn write_foot(
    c: &mut Commands,
    (fonts, lang, mount): (&UiFonts, Lang, &Mount),
    (foot, width): (Entity, f32),
    says: Result<&super::Note, usize>,
) {
    let pen = Pen::on(fonts, lang, mount);
    c.entity(foot)
        .despawn_related::<Children>()
        .insert(Pickable::IGNORE);
    match says {
        Ok(note) => {
            if pen.touch {
                // A slip of paper over the foot's own words.
                let over = 14.0 * pen.point;
                c.spawn((
                    ChildOf(foot),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-over),
                        top: px(-over * 0.5),
                        width: px(width + 2.0 * over),
                        height: px(mount.feet[0].height()),
                        border_radius: BorderRadius::all(px(4.0 * pen.point)),
                        ..default()
                    },
                    BackgroundColor(SLIP),
                    BoxShadow::new(
                        Color::srgba(0.16, 0.09, 0.04, 0.45),
                        px(0),
                        px(pen.point),
                        px(0),
                        px(7.0 * pen.point),
                    ),
                    Pickable::IGNORE,
                ));
                c.entity(foot).insert(Pickable::default());
            } else {
                pen.ink(c, foot, (0.0, 0.0, width * 0.2, pen.point), HAIR);
            }
            let words = c
                .spawn((
                    ChildOf(foot),
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(pen.px(5.0)),
                        width: px(width),
                        ..default()
                    },
                    Text::new(format!("{}  ", note.title)),
                    pen.face(Hand::Strong, &note.title, 16.0),
                    TextColor(INK),
                    Pickable::IGNORE,
                ))
                .id();
            let mut span = |hand, text: &str, ink| {
                c.spawn((
                    ChildOf(words),
                    TextSpan::new(text),
                    pen.face(hand, text, 15.0),
                    TextColor(ink),
                ));
            };
            span(Hand::Sans, &note.text, INK);
            if let Some(step) = &note.step {
                span(Hand::Slant, &format!(" {step}"), FADED);
            }
        }
        Err(number) if number > 0 => {
            pen.under(
                c,
                foot,
                (Hand::Serif, 15.0, FADED),
                &format!("\u{2014} {number} \u{2014}"),
                (0.0, 24.0, width),
            );
        }
        Err(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shellkit::focus::{Current, Stop};
    use baylee_client_core::lobby::home::Fit;
    use baylee_client_core::lobby::profilebook::{LEFT, RIGHT, page_top};
    use bevy::a11y::AccessibilityNode;
    use bevy::ecs::world::CommandQueue;

    fn spread(w: f32, h: f32) -> Mount {
        let fit = Fit::of((w, h), (w, h)).expect("the home covers this window");
        Mount::spread(Kind::Home, &fit, 1.0)
    }

    /// Draws a book's furniture into a world of its own.
    fn drawn(mount: &Mount, open: Chapter, draw: impl Fn(&mut Commands, &Pen, Entity)) -> World {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let fonts = UiFonts::default();
        let pen = Pen::on(&fonts, Lang::De, mount);
        let mut queue = CommandQueue::default();
        let mut c = Commands::new(&mut queue, &world);
        let _ = open;
        draw(&mut c, &pen, root);
        queue.apply(&mut world);
        world
    }

    fn pixels(value: Val) -> f32 {
        match value {
            Val::Px(px) => px,
            other => panic!("{other:?} is no length"),
        }
    }

    /// The bookmark's shader is WGSL once its import is taken in.
    #[test]
    fn the_bookmark_shader_compiles() {
        let prelude = "struct UiVertexOutput { @location(0) uv: vec2<f32>, \
            @location(4) @interpolate(flat) size: vec2<f32>, \
            @builtin(position) position: vec4<f32> };\n";
        crate::cardmat::testing::check_wgsl(include_str!("tongue.wesl"), prelude);
    }

    /// Every bookmark begins on the leather above the page and ends behind
    /// the paper, wherever the bowed edge runs: none is cut off in sight. The
    /// open one stands straight and comes out furthest; the others keep the
    /// tilt they were sewn in with.
    #[test]
    fn bookmarks_come_out_from_behind_the_pages() {
        for (w, h) in [
            (1366.0, 768.0),
            (1600.0, 960.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
        ] {
            let mount = spread(w, h);
            let all = Chapter::tabs(true);
            let mut world = drawn(&mount, Chapter::Ranked, |c, pen, root| {
                tabs(c, pen, root, &mount, (all, Chapter::Ranked), 0.0);
            });
            let mut found =
                world.query::<(&Tab, &Tilt, &Node, &Stop, &Current, &AccessibilityNode)>();
            let marks: Vec<_> = found.iter(&world).collect();
            assert_eq!(marks.len(), 6, "{w} x {h}");
            let plate = mount.area(Area::of(0.0, 0.0, 100.0, 100.0));
            let mut shortest = f32::MAX;
            for (tab, tilt, node, _, current, spoken) in &marks {
                assert_eq!(spoken.role(), accesskit::Role::Tab);
                assert_eq!(current.0, tab.open);
                let (left, top) = (pixels(node.left), pixels(node.top));
                let (wide, high) = (pixels(node.width), pixels(node.height));
                // The page's edge crosses it everywhere between its sides.
                for step in 0..=8_u8 {
                    let x = left + wide * f32::from(step) / 8.0;
                    let share = (x - plate.x0) / plate.width() * 100.0;
                    let edge = plate.y0 + page_top(share) / 100.0 * plate.height();
                    assert!(
                        top < edge - 20.0 * mount.s,
                        "{w} x {h}: nothing of it is seen"
                    );
                    assert!(
                        top + high > edge + 5.0 * mount.s,
                        "{w} x {h}: its end is in sight"
                    );
                }
                // Its word stands in the part that is seen.
                let hidden = pixels(node.padding.bottom);
                assert!(hidden > 0.0 && high - hidden >= 30.0 * mount.s);
                assert!(top + high < mount.columns[0].y0, "it reaches the writing");
                if tab.open {
                    assert!(tilt.0.abs() < f32::EPSILON);
                    // Its head stands above every other, though the edge bows.
                    assert!(marks.iter().all(|other| top <= pixels(other.2.top)));
                } else {
                    assert!((0.3..=1.5).contains(&tilt.0.abs()), "{tilt:?}");
                    shortest = shortest.min(high - hidden);
                }
            }
            // A word of the least size has room on the shortest of them.
            assert!(shortest >= 12.5 * 1.6, "{w} x {h}: {shortest}");
        }
    }

    /// A small page keeps its row of bookmarks: a finger's 44 points each,
    /// upright, and the open one tallest.
    #[test]
    fn a_small_pages_bookmarks_are_a_fingers_height() {
        let mount = Mount::page((390.0, 844.0), Vec2::ZERO, 3.0);
        let all = Chapter::tabs(true);
        let mut world = drawn(&mount, Chapter::Overview, |c, pen, root| {
            tabs(c, pen, root, &mount, (all, Chapter::Overview), 0.0);
        });
        let mut rows = world.query::<(&super::super::TabRow, &Node)>();
        let (_, row) = rows.single(&world).expect("one row");
        assert_eq!(row.overflow, Overflow::scroll_x());
        let mut found = world.query::<(&Tab, &Tilt, &Node)>();
        let marks: Vec<_> = found.iter(&world).collect();
        assert_eq!(marks.len(), 6);
        for (tab, tilt, node) in marks {
            let high = pixels(node.height);
            assert!(high >= 44.0 * mount.point, "{high}");
            assert!(tilt.0.abs() < f32::EPSILON);
            assert_eq!(high >= super::super::TABS_HIGH * mount.point, tab.open);
        }
    }

    /// The ribbon lies on no page and under no line: it is drawn below both
    /// pages' writing and their feet, and a small page has none.
    #[test]
    fn the_ribbon_covers_nothing_that_is_written() {
        for (w, h) in [(1366.0, 768.0), (1920.0, 1080.0), (3840.0, 2160.0)] {
            let mount = spread(w, h);
            let mut world = drawn(&mount, Chapter::Overview, |c, _, root| {
                ribbon(c, root, &mount, None, 0);
            });
            let mut nodes = world.query::<&Node>();
            let node = nodes.single(&world).expect("the ribbon's end");
            let top = pixels(node.top);
            for written in mount.columns.iter().chain(&mount.feet) {
                assert!(top >= written.y1, "{w} x {h}: {top} over {written:?}");
            }
        }
        let small = Mount::page((390.0, 844.0), Vec2::ZERO, 3.0);
        let mut world = drawn(&small, Chapter::Overview, |c, _, root| {
            ribbon(c, root, &small, None, 0);
        });
        assert_eq!(world.query::<&Node>().iter(&world).count(), 0);
        const { assert!(RIBBON_END.y0 > LEFT.y1 && RIBBON_END.y0 > RIGHT.y1) };
    }
}
