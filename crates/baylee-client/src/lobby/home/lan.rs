//! The way to a LAN party from Play's step: an invitation on the close table
//! while the client plays offline, where nobody else's tables lie.

use super::Home;
use super::invitation::Invitation;
use super::light::{Heat, passed};
use super::words::{Face, INK, font_of};
use crate::hud::UiFonts;
use crate::lobby::{LobbyScreen, LobbyState, Press, lan, orders};
use crate::shellkit::focus::Stop;
use crate::shellkit::pointer::Clickable;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::{Area, Fit, Stir, Touch, View};
use baylee_client_kit::motion::ReduceMotion;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::{HoverMap, PickingInteraction};
use bevy::prelude::*;

/// Where the paper lies on the painting: left, top, right and bottom.
const PLACE: (f32, f32, f32, f32) = (36.0, 56.0, 64.0, 70.0);
/// Type size at a master 1080 high, and its least.
const SIZE: f32 = 17.0;
const LEAST: f32 = 13.0;
/// How it lies: a turn in degrees.
const TURN: f32 = -1.4;
/// Laid out twice as large as it is drawn, like every turned word here.
const SHARP: f32 = 2.0;

/// The anchor of the paper: where it lies, what presses it, and what it was
/// written from. It keeps still while the paper moves, so the paper cannot
/// slip out from under the pointer that lifts it.
#[derive(Component, Clone, PartialEq, Debug)]
pub(super) struct Way {
    fit: Fit,
    lang: Lang,
}

/// The paper itself, inside its anchor.
#[derive(Component)]
pub(super) struct Paper;

/// One of its pictures.
#[derive(Component)]
pub(super) struct Painted;

/// One of its lines.
#[derive(Component)]
pub(super) struct Written;

/// The ink round it while the keys are on it.
#[derive(Component)]
pub(super) struct Inked;

/// Lays the paper on the table, and takes it away with the step.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn write(
    mut commands: Commands,
    home: Res<Home>,
    state: Res<LobbyState>,
    fonts: Option<Res<UiFonts>>,
    pictures: Option<Res<Invitation>>,
    standing: Query<(Entity, &Way)>,
) {
    if !(home.is_changed() || state.is_changed()) {
        return;
    }
    let place = home.fit.filter(|_| home.step && lan::offered(&state));
    let next = place.map(|fit| Way {
        fit,
        lang: state.lobby.lang(),
    });
    let old = standing.iter().next();
    if old.map(|(_, way)| way) == next.as_ref() {
        return;
    }
    for (old, _) in &standing {
        commands.entity(old).try_despawn();
    }
    let (Some(fonts), Some(way)) = (fonts, next) else {
        return;
    };
    let area = place_of(&way.fit);
    let size = way.fit.size(SIZE, LEAST) * SHARP;
    let anchor = commands
        .spawn((
            LobbyScreen,
            Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.y1 - area.y0),
                ..default()
            },
            super::scene::OVER_THE_PAINTING,
            Press::Lan(lan::Act::Show),
            Stop::new(orders::STEP.name, "all"),
            Clickable,
            Pickable::default(),
        ))
        .id();
    let paper = commands
        .spawn((
            Paper,
            ChildOf(anchor),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(area.width() * SHARP),
                min_height: px((area.y1 - area.y0) * SHARP),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(size * 0.4),
                padding: UiRect::new(px(size * 1.5), px(size * 4.4), px(size), px(size)),
                ..default()
            },
            UiTransform::default(),
            BoxShadow::default(),
            // Until it is laid out nobody knows how high it is.
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    if let Some(pictures) = pictures {
        paint(&mut commands, paper, &pictures, size);
    }
    ink(&mut commands, paper, &fonts, way.lang, size);
    commands.entity(anchor).insert(way);
}

/// The sheet, and the seal in its lower corner.
fn paint(commands: &mut Commands, paper: Entity, pictures: &Invitation, size: f32) {
    let all = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let side = size * 3.9;
    let corner = Node {
        position_type: PositionType::Absolute,
        right: px(size * 0.45),
        bottom: px(size * 0.35),
        width: px(side),
        height: px(side),
        ..default()
    };
    for (picture, node) in [
        (pictures.sheet.clone(), all),
        (pictures.seal.clone(), corner),
    ] {
        commands.spawn((
            Painted,
            ChildOf(paper),
            node,
            ImageNode {
                image: picture,
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
}

/// The words, and the line round them for the keys.
fn ink(commands: &mut Commands, paper: Entity, fonts: &UiFonts, lang: Lang, size: f32) {
    commands.spawn((
        Inked,
        ChildOf(paper),
        Node {
            position_type: PositionType::Absolute,
            left: px(size * 0.5),
            top: px(size * 0.5),
            right: px(size * 0.5),
            bottom: px(size * 0.5),
            border: UiRect::all(px(1.5 * SHARP)),
            border_radius: BorderRadius::all(px(size * 0.2)),
            ..default()
        },
        BorderColor::all(Color::NONE),
        Pickable::IGNORE,
    ));
    let mut ways = format!("{} \u{203a}", Phrase::LanJoinCaption.text(lang));
    if lan::hosts() {
        ways = format!("{}  \u{b7}  {ways}", Phrase::LanOpenCaption.text(lang));
    }
    let lines = [
        (Face::Name, Phrase::LanTitle.text(lang), 1.3),
        (Face::Slant, Phrase::LanLead.text(lang), 1.0),
        (Face::Slant, ways.as_str(), 1.0),
    ];
    for (face, text, scale) in lines {
        commands.spawn((
            Written,
            ChildOf(paper),
            Text::new(text),
            font_of(fonts, face, text, size * scale),
            TextColor(INK),
            Pickable::IGNORE,
        ));
    }
}

/// Where the paper lies in the window.
fn place_of(fit: &Fit) -> Area {
    let (x0, y0, x1, y1) = PLACE;
    fit.area(Area::of(x0, y0, x1, y1))
}

/// How the paper lies: how far it has moved, how large it is and how far it
/// is turned, with this much of the pointer on it and this much of a press.
fn lies(u: f32, up: f32, down: f32) -> (f32, f32, f32) {
    (
        u * (3.0 * down - 5.0 * up),
        1.0 + 0.018 * up - 0.014 * down,
        TURN * (1.0 - 0.45 * up),
    )
}

/// What the pointer and the keys have to do with it.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Reach<'w> {
    hover: Option<Res<'w, HoverMap>>,
    focus: Option<Res<'w, InputFocus>>,
    visible: Option<Res<'w, InputFocusVisible>>,
}

impl Reach<'_> {
    /// Where on it the pointer is, from its middle, in halves of its size.
    fn pointed(&self, at: Entity) -> Option<(f32, f32)> {
        let map = self.hover.as_deref()?;
        let hit = map.values().find_map(|hits| hits.get(&at))?;
        let from = hit.position.unwrap_or_default();
        Some((from.x * 2.0, from.y * 2.0))
    }

    fn keyed(&self, at: Entity) -> bool {
        self.visible.as_ref().is_some_and(|v| v.0)
            && self.focus.as_ref().is_some_and(|f| f.get() == Some(at))
    }
}

/// Lifts the paper under the pointer and presses it down, on the springs of
/// the things on the home's table; its words come up with the table's own.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system: disjoint queries over one tree
pub(super) fn lift(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    reach: Reach,
    heat: Res<Heat>,
    mut ways: Query<(Entity, &Way, &mut Node, Option<&PickingInteraction>)>,
    mut papers: Query<
        (
            &ComputedNode,
            &mut UiTransform,
            &mut BoxShadow,
            &mut Visibility,
        ),
        With<Paper>,
    >,
    mut pictures: Query<&mut ImageNode, With<Painted>>,
    mut words: Query<&mut TextColor, With<Written>>,
    mut inks: Query<&mut BorderColor, With<Inked>>,
    mut stir: Local<Stir>,
) {
    let Ok((anchor, way, mut node, held)) = ways.single_mut() else {
        *stir = Stir::default();
        return;
    };
    let still = ReduceMotion::on(reduce.as_deref());
    let pointed = reach.pointed(anchor);
    let touch = Touch {
        pointed,
        keyed: reach.keyed(anchor),
        down: pointed.is_some() && held == Some(&PickingInteraction::Pressed),
        ..Touch::NONE
    };
    stir.pass(&touch, still, passed(&time));
    let there = heat.words(View::Close);
    let (light, u) = (stir.attention(), way.fit.u);
    let (up, down) = if still {
        (0.0, 0.0)
    } else {
        (light, stir.press())
    };
    let (sinks, scale, turn) = lies(u, up, down);
    for (size, mut at, mut shadow, mut shown) in &mut papers {
        let size = size.size() * size.inverse_scale_factor() / SHARP;
        if size.y <= 0.0 {
            continue;
        }
        shown.set_if_neq(Visibility::Inherited);
        // It is turned and drawn smaller about its own middle.
        let back = (1.0 - SHARP) * 0.5 * size;
        at.set_if_neq(UiTransform {
            translation: Val2::px(back.x, back.y + sinks),
            scale: Vec2::splat(scale / SHARP),
            rotation: Rot2::degrees(turn),
        });
        // Whoever presses it may press all of it, however many lines it has.
        if node.height != px(size.y) {
            node.height = px(size.y);
        }
        let high = 1.0 + 0.9 * light - 0.8 * down;
        shadow.set_if_neq(BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.6 * there),
            px(0),
            px(4.5 * high * u * SHARP),
            // The worn edge has nothing behind it here and there.
            px(-3.0 * u * SHARP),
            px(9.0 * high * u * SHARP),
        ));
    }
    let warm = 1.0 + 0.07 * light;
    for mut picture in &mut pictures {
        let next = Color::linear_rgba(warm, warm, warm, there);
        if picture.color != next {
            picture.color = next;
        }
    }
    for mut ink in &mut words {
        ink.set_if_neq(TextColor(INK.with_alpha(there)));
    }
    for mut edge in &mut inks {
        edge.set_if_neq(BorderColor::all(
            INK.with_alpha(0.75 * stir.outline() * there),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It lies a little turned and no more, and comes up towards the pointer.
    #[test]
    fn the_paper_is_never_turned_far() {
        for (up, down) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let (_, scale, turn) = lies(1.0, up, down);
            assert!(turn.abs() <= 2.0, "{turn}");
            assert!((scale - 1.0).abs() < 0.03, "{scale}");
        }
        assert!(lies(1.0, 1.0, 0.0).0 < 0.0);
        assert!(lies(1.0, 1.0, 1.0).0 > lies(1.0, 1.0, 0.0).0);
    }
}
