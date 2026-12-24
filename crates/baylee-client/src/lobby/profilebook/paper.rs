//! The book itself: the painted plate, its bookmarks, the ribbon, the page a
//! small window shows, and the paper that hides and turns.

use super::facts::Facts;
use super::pen::{FADED, HAIR, Hand, INK, Pen};
use super::{Ask, Kind, Lead, Mount};
use crate::hud::UiFonts;
use crate::lobby::home::scene::{MASTER_PICTURE, master_shares};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::Area;
use baylee_client_core::lobby::profilebook::{
    Chapter, INK_LINE, INK_STEP, Ink, Look, RIBBON, Side, tab,
};
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The ribbon, grey satin that takes the league's colour.
const RIBBON_PICTURE: &str = "scenes/lobby/book-ribbon.webp";
/// The leather of a bookmark that is not open, and the ink on it.
const LEATHER: Color = Color::srgb(0.420, 0.227, 0.149);
const LEATHER_DARK: Color = Color::srgb(0.305, 0.156, 0.098);
const PALE_INK: Color = Color::srgb(0.918, 0.851, 0.698);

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

pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "leaf.wesl");
    if app.get_sub_app(bevy::render::RenderApp).is_some() {
        app.add_plugins(UiMaterialPlugin::<PaperMaterial>::default());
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
        let Some(server) = world.get_resource::<AssetServer>() else {
            return;
        };
        let plate = server.load(MASTER_PICTURE);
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

/// The ribbon over the right page and everything on it.
pub(super) fn ribbon(c: &mut Commands, root: Entity, mount: &Mount, metal: Option<Color>, z: i32) {
    if mount.kind == Kind::Page {
        return;
    }
    let area = mount.area(RIBBON);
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
    c.queue(move |world: &mut World| {
        let image = world
            .get_resource::<AssetServer>()
            .map(|server| server.load::<Image>(RIBBON_PICTURE));
        if let (Some(image), Ok(mut node)) = (image, world.get_entity_mut(node)) {
            node.insert(ImageNode {
                image,
                color: metal.unwrap_or(RIBBON_RED),
                ..default()
            });
        }
    });
}

/// A bookmark: which chapter it opens, and whether it is the open one.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Tab {
    pub chapter: Chapter,
    pub open: bool,
}

/// The bookmarks, over the pages on a spread and in a row that scrolls
/// sideways over a small page.
pub(super) fn tabs(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    mount: &Mount,
    (all, open): (&[Chapter], Chapter),
    z: i32,
) {
    if mount.kind != Kind::Page {
        let owner = all.len() > 4;
        for (at, chapter) in all.iter().copied().enumerate() {
            let Some(area) = tab(chapter, owner, chapter == open) else {
                continue;
            };
            let area = mount.area(area);
            let node = Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.height()),
                ..default()
            };
            bookmark(c, pen, root, node, (at, chapter, chapter == open), z);
        }
        return;
    }
    let at = |points: f32| points * mount.point;
    let row = c
        .spawn((
            ChildOf(root),
            super::TabRow,
            Node {
                position_type: PositionType::Absolute,
                left: px(mount.rim.x0),
                top: px(mount.rim.y0),
                width: px(mount.window.0),
                height: px(at(super::TABS_HIGH)),
                column_gap: px(at(4.0)),
                padding: UiRect::horizontal(px(at(8.0))),
                align_items: AlignItems::End,
                overflow: Overflow::scroll_x(),
                ..default()
            },
            ScrollPosition::default(),
            baylee_client_kit::scroll::WheelScrolls,
            ZIndex(z),
        ))
        .id();
    for (n, chapter) in all.iter().copied().enumerate() {
        let on = chapter == open;
        let node = Node {
            height: px(at(super::TABS_HIGH - if on { 0.0 } else { 4.0 })),
            min_width: px(at(76.0)),
            padding: UiRect::horizontal(px(at(14.0))),
            flex_shrink: 0.0,
            ..default()
        };
        bookmark(c, pen, row, node, (n, chapter, on), 0);
    }
}

/// One bookmark of leather, or of the league's metal while it is open.
fn bookmark(
    c: &mut Commands,
    pen: &Pen,
    parent: Entity,
    node: Node,
    (at, chapter, open): (usize, Chapter, bool),
    z: i32,
) {
    let round = pen.least(8.0, 5.0);
    let (light, dark, ink) = if open {
        let metal = pen.metal.to_srgba();
        let shade = |by: f32| Color::srgb(metal.red * by, metal.green * by, metal.blue * by);
        (shade(1.0), shade(0.86), dark_ink(pen.metal))
    } else {
        (LEATHER, LEATHER_DARK.mix(&LEATHER, 0.45), PALE_INK)
    };
    let tab = c
        .spawn((
            ChildOf(parent),
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::top(px(round)),
                ..node
            },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![light.into(), dark.into()])),
            BoxShadow::new(
                Color::srgba(0.05, 0.02, 0.0, 0.5),
                px(0),
                px(pen.px(1.0)),
                px(0),
                px(pen.px(4.0)),
            ),
            UiTransform::IDENTITY,
            Tab { chapter, open },
            ZIndex(z + i32::from(open)),
        ))
        .id();
    stitches(c, pen, tab, ink.with_alpha(0.42), round);
    let name = chapter.name().text(pen.lang);
    let size = if open { 20.0 } else { 18.0 };
    let hold = c
        .spawn((
            ChildOf(tab),
            Node {
                max_width: if pen.touch { Val::Auto } else { percent(94) },
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    pen.run(c, hold, (Hand::Serif, size, ink), name);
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

/// The seam round a bookmark, dash after dash.
fn stitches(c: &mut Commands, pen: &Pen, tab: Entity, ink: Color, round: f32) {
    let inset = pen.least(5.0, 3.0);
    let mut stops = Vec::with_capacity(4 * 16);
    #[allow(clippy::cast_precision_loss)] // sixteen dashes
    for dash in 0..16 {
        let (from, to) = (dash as f32 * 6.25, dash as f32 * 6.25 + 3.75);
        for (at, colour) in [
            (from, ink),
            (to, ink),
            (to, Color::NONE),
            (from + 6.25, Color::NONE),
        ] {
            stops.push(ColorStop::percent(colour, at));
        }
    }
    c.spawn((
        ChildOf(tab),
        Node {
            position_type: PositionType::Absolute,
            left: px(round),
            right: px(round),
            top: px(inset),
            height: px(pen.point),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_right(stops)),
        Pickable::IGNORE,
    ));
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

/// The foot of a small page: the way back, which leaf this is, and the next
/// one's groups with a turned-up corner.
pub(super) fn bar(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    mount: &Mount,
    (leaf, leaves, next): (usize, usize, Option<Vec<String>>),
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
                justify_content: JustifyContent::SpaceBetween,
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
                    padding: UiRect::horizontal(px(at(14.0))),
                    align_items: AlignItems::Center,
                    justify_content: if id == "next" {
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
    button(c, "back", word, Val::Auto, back);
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
        button(c, "next", words, px(room), Lead::Leaf(1));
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
    let side = 22.0 * mount.point;
    c.spawn((
        ChildOf(root),
        Node {
            position_type: PositionType::Absolute,
            right: px(mount.rim.x1),
            bottom: px(mount.rim.y1),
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
