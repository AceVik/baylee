//! The slips of paper: a sentence about a thing, while it is hot.

use super::light::Heat;
use super::paper::Papers;
use super::{Home, Said};
use crate::hud::UiFonts;
use crate::lobby::LobbyState;
use baylee_client_core::lobby::home::{Fit, Thing};
use bevy::prelude::*;

/// Type size at a master 1080 high, and its least.
const SIZE: f32 = 15.0;
const LEAST: f32 = 12.0;
/// How far a slip rises as it comes, at a master 1080 high.
const RISE: f32 = 6.0;
/// Its margins and its line's height, in shares of the type size.
const SIDES: f32 = 0.75;
const ENDS: f32 = 0.22;
const LINE: f32 = 1.2;
/// How it lies: a turn in degrees.
const TURN: f32 = -2.0;
/// Laid out twice as large as it is drawn, like every turned word here.
const SHARP: f32 = 2.0;

/// A slip of paper, and what it was written from.
#[derive(Component, PartialEq, Clone, Debug)]
pub(super) struct Slip {
    pub(super) thing: Thing,
    text: String,
    fit: Fit,
}

/// The paper itself, inside the slip's anchor.
#[derive(Component)]
pub(super) struct Paper(Thing);

/// What one sees of the paper.
#[derive(Component)]
pub(super) struct Ground(Thing);

/// Its words.
#[derive(Component)]
pub(super) struct Sentence(Thing);

/// The room a slip takes, to each side of its middle: its words this wide
/// per pixel of type size, its margins, and its rise from below.
#[cfg(test)]
pub(super) fn reach(fit: &Fit, wide: f32) -> (f32, f32) {
    let size = fit.size(SIZE, LEAST);
    let half = (
        wide * size * 0.5 + size * SIDES,
        size * LINE * 0.5 + size * ENDS,
    );
    let (sin, cos) = TURN.to_radians().abs().sin_cos();
    (
        half.0 * cos + half.1 * sin,
        half.0 * sin + half.1 * cos + RISE * fit.u,
    )
}

/// Where a slip's middle lies in the window: where the design has it, and in
/// the smallest windows, whose letters do not shrink with the picture, far
/// enough from the lower edge to be whole.
pub(super) fn middle(fit: &Fit, at: (f32, f32)) -> (f32, f32) {
    let (x, y) = fit.point(at);
    // Half its line, its margin, and what the turn adds at its longest.
    let below = fit.size(SIZE, LEAST) * (LINE * 0.5 + ENDS + 0.25) + RISE * fit.u;
    (x, y.min(fit.window.1 - below))
}

/// How far a slip this wide goes to the side to be whole: a narrow window
/// ends right beside the hourglass.
pub(super) fn aside(fit: &Fit, x: f32, wide: f32) -> f32 {
    let room = wide * 0.5 + 8.0 * fit.u;
    x.max(room).min(fit.window.0 - room) - x
}

/// Writes the slips whose sentence or window changed.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn write(
    mut commands: Commands,
    home: Res<Home>,
    said: Res<Said>,
    state: Res<LobbyState>,
    fonts: Option<Res<UiFonts>>,
    stages: Query<Entity, With<super::scene::Stage>>,
    slips: Query<(Entity, &Slip)>,
    papers: Option<Res<Papers>>,
) {
    if !(home.is_changed() || said.is_changed() || state.is_changed()) {
        return;
    }
    let (Some(fonts), Ok(stage)) = (fonts, stages.single()) else {
        return;
    };
    for thing in Thing::ALL {
        let old = slips.iter().find(|(_, s)| s.thing == thing);
        let next = home.fit.zip(thing.slip()).and_then(|(fit, at)| {
            let text = said.0.note(thing, state.lobby.lang())?;
            Some((Slip { thing, text, fit }, at))
        });
        if old.map(|(_, s)| s) == next.as_ref().map(|(s, _)| s) {
            continue;
        }
        if let Some((old, _)) = old {
            commands.entity(old).try_despawn();
        }
        let Some((slip, at)) = next else {
            continue;
        };
        let (x, y) = middle(&slip.fit, at);
        let size = slip.fit.size(SIZE, LEAST) * SHARP;
        // A point with nothing in it but its middle: the paper is as wide as
        // its words, to both sides of it.
        let anchor = commands
            .spawn((
                ChildOf(stage),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(y),
                    width: px(0),
                    height: px(0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                ZIndex(3),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .id();
        let paper = commands
            .spawn((
                Paper(thing),
                ChildOf(anchor),
                Node {
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(size * SIDES), px(size * ENDS)),
                    ..default()
                },
                UiTransform {
                    rotation: Rot2::degrees(TURN),
                    scale: Vec2::splat(1.0 / SHARP),
                    ..default()
                },
                BoxShadow::default(),
                Pickable::IGNORE,
            ))
            .id();
        if let Some(papers) = &papers {
            commands.spawn((Ground(thing), ChildOf(paper), papers.ground(SHARP)));
        }
        commands.spawn((
            Sentence(thing),
            ChildOf(paper),
            Text::new(slip.text.clone()),
            super::words::font_of(&fonts, super::words::Face::Slant, &slip.text, size),
            bevy::text::LineHeight::RelativeToFont(LINE),
            TextLayout::no_wrap(),
            TextColor(super::words::INK.with_alpha(0.0)),
            Pickable::IGNORE,
        ));
        commands.entity(anchor).insert(slip);
    }
}

/// Lifts the slips of what is hot, and lets the others sink.
#[allow(clippy::type_complexity)] // three disjoint queries over one tree
pub(super) fn lift(
    heat: Res<Heat>,
    mut slips: Query<(&Slip, &mut Visibility)>,
    mut papers: Query<(
        &Paper,
        &ChildOf,
        &ComputedNode,
        &mut UiTransform,
        &mut BoxShadow,
    )>,
    mut grounds: Query<(&Ground, &mut ImageNode)>,
    mut words: Query<(&Sentence, &mut TextColor)>,
    mut drawn: Local<[f32; Thing::ALL.len()]>,
) {
    for (slip, mut shown) in &mut slips {
        shown.set_if_neq(if heat.slip(slip.thing) > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (paper, anchor, size, mut at, mut shadow) in &mut papers {
        let up = heat.slip(paper.0);
        let fit = slips.get(anchor.parent()).map(|(s, _)| s.fit).ok();
        let u = fit.map_or(1.0, |fit| fit.u);
        if up <= 0.0 && drawn[paper.0.index()] <= 0.0 {
            continue;
        }
        let wide = size.size().x * size.inverse_scale_factor() / SHARP;
        let aside = fit
            .zip(paper.0.slip())
            .map_or(0.0, |(fit, to)| aside(&fit, middle(&fit, to).0, wide));
        at.translation = Val2::px(aside, RISE * u * (1.0 - up));
        *shadow = BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.5 * up),
            px(0),
            px(3.0 * u * SHARP),
            px(0),
            px(8.0 * u * SHARP),
        );
    }
    for (ground, mut image) in &mut grounds {
        let next = Color::WHITE.with_alpha(heat.slip(ground.0));
        if image.color != next {
            image.color = next;
        }
    }
    for (said, mut ink) in &mut words {
        let next = super::words::INK.with_alpha(heat.slip(said.0));
        if ink.0 != next {
            ink.0 = next;
        }
    }
    *drawn = Thing::ALL.map(|t| heat.slip(t));
}
