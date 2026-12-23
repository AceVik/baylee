//! A painting drawn once more: under a page that is still coming up through
//! the table, over the home while it comes back from the close table, and
//! over everything for a clear view of the painting (`lobby/scenery.rs`).
//!
//! Only handles are copied. The pictures are the same, the film runs on the
//! same clock, and the camera stands where the stage's does, so two drawings
//! of one painting lie on each other to the pixel.

use super::{Home, View};
use super::light::Heat;
use super::scene::{HomeMaterial, Picture, Stage, UNDER};
use crate::vista::{Inset, Settled, Vista, VistaMaterial};
use bevy::prelude::*;

/// A second drawing, as a tree of its own. Whoever spawns it places it; what
/// it shows is filled in here.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[require(Node, UiTransform, Pickable)]
pub(in crate::lobby) struct Again {
    /// How much of it is there.
    pub(in crate::lobby) shown: f32,
    /// Which painting, or the one the stage shows.
    pub(super) view: Option<View>,
    /// Whether the camera stays out of it, as Play's step has it.
    pub(super) still: bool,
}

impl Again {
    /// This much of what the stage shows.
    pub(in crate::lobby) const fn of(shown: f32) -> Self {
        Self {
            shown,
            view: None,
            still: false,
        }
    }
}

/// What a second drawing is made of, back to front.
#[derive(Component, Clone, Copy)]
pub(in crate::lobby) struct Parts(pub(in crate::lobby) [Entity; 2]);

/// One of them.
#[derive(Component)]
pub(super) struct Part;

/// The drawing under a page that is coming up.
#[derive(Component)]
pub(super) struct Below;

/// The close table over the home that comes back.
#[derive(Component)]
pub(super) struct Over;

/// Lays the painting under a page while the stage itself lies over it.
pub(super) fn lay_below(
    mut commands: Commands,
    home: Res<Home>,
    heat: Res<Heat>,
    mut standing: Query<(Entity, &mut Again), With<Below>>,
) {
    let wanted = home.fit.is_some() && heat.over_the_page().is_some();
    let next = Again {
        shown: 1.0,
        view: Some(home.view),
        still: home.step,
    };
    for (_, mut again) in &mut standing {
        again.set_if_neq(next);
    }
    if wanted && standing.is_empty() {
        commands.spawn((
            Below,
            next,
            crate::lobby::shell::LobbyScreen,
            full(),
            UNDER,
            Pickable::IGNORE,
        ));
    } else if !wanted {
        for (entity, _) in &standing {
            commands.entity(entity).try_despawn();
        }
    }
}

/// Lets the close table go from over the home. It lies over the home's words
/// too, which come up with it.
pub(super) fn lay_over(
    mut commands: Commands,
    home: Res<Home>,
    heat: Res<Heat>,
    mut standing: Query<(Entity, &mut Again), With<Over>>,
) {
    let Some(shown) = heat.step_over_home().filter(|_| home.fit.is_some()) else {
        for (entity, _) in &standing {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let next = Again {
        shown,
        view: Some(View::Close),
        still: false,
    };
    if standing.is_empty() {
        commands.spawn((
            Over,
            next,
            crate::lobby::shell::LobbyScreen,
            full(),
            super::scene::OVER_THE_PAINTING,
            Pickable::IGNORE,
        ));
    }
    for (_, mut again) in &mut standing {
        again.set_if_neq(next);
    }
}

/// A node over the whole window.
pub(in crate::lobby) fn full() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

type Film<'a> = (
    &'a Vista,
    &'a Node,
    &'a Inset,
    &'a MaterialNode<VistaMaterial>,
);
type Still<'a> = (&'a Picture, &'a Node, &'a MaterialNode<HomeMaterial>);

/// Which painting a drawing was filled with: another one is drawn anew.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) struct Drawn(View);

/// Fills the second drawings in and keeps them like the first.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // two materials, each read once and written once
pub(super) fn draw(
    mut commands: Commands,
    heat: Res<Heat>,
    stage: Query<&UiTransform, (With<Stage>, Without<Again>)>,
    picture: Query<Still, Without<Part>>,
    film: Query<Film, (With<Settled>, Without<Part>)>,
    mut drawings: Query<(
        Entity,
        &Again,
        Option<(&Parts, &Drawn)>,
        &mut UiTransform,
    )>,
    mut nodes: Query<
        (
            &mut Node,
            Option<&MaterialNode<HomeMaterial>>,
            Option<&MaterialNode<VistaMaterial>>,
        ),
        With<Part>,
    >,
    pictures: Option<ResMut<Assets<HomeMaterial>>>,
    films: Option<ResMut<Assets<VistaMaterial>>>,
) {
    if drawings.is_empty() {
        return;
    }
    let (Some(mut pictures), Some(mut films)) = (pictures, films) else {
        return;
    };
    let Ok(camera) = stage.single() else {
        return;
    };
    let Some((_, film_node, inset, moving)) =
        film.iter().find(|(kind, ..)| **kind == Vista::Interior)
    else {
        return;
    };
    let Some(moving) = films.get(&moving.0).cloned() else {
        return;
    };
    for (entity, again, parts, mut at) in &mut drawings {
        let view = again.view.unwrap_or_else(|| heat.drawn());
        let Some((_, picture_node, still)) = picture.iter().find(|(p, ..)| p.0 == view) else {
            continue;
        };
        let Some(mut still) = pictures.get(&still.0).cloned() else {
            continue;
        };
        at.set_if_neq(if again.still {
            UiTransform::IDENTITY
        } else {
            *camera
        });
        still.params.look.x = again.shown;
        let mut moving = moving.clone();
        // The film belongs to the home's painting alone.
        let reel = if view == View::Home { again.shown } else { 0.0 };
        moving.params.inset = Vec4::new(inset.sides, inset.foot, 1.0, reel);
        if let Some((Parts(parts), drawn)) = parts
            && drawn.0 != view
        {
            for part in parts {
                commands.entity(*part).try_despawn();
            }
        } else if let Some((Parts([below, above]), _)) = parts {
            if let Ok((_, Some(handle), _)) = nodes.get(*below)
                && pictures
                    .get(&handle.0)
                    .is_some_and(|m| m.params != still.params)
                && let Some(mut material) = pictures.get_mut(&handle.0)
            {
                material.params = still.params;
            }
            if let Ok((mut node, _, Some(handle))) = nodes.get_mut(*above) {
                if *node != *film_node {
                    node.clone_from(film_node);
                }
                if films
                    .get(&handle.0)
                    .is_some_and(|m| m.params != moving.params)
                    && let Some(mut material) = films.get_mut(&handle.0)
                {
                    material.params = moving.params;
                }
            }
            continue;
        }
        let below = commands
            .spawn((
                Part,
                picture_node.clone(),
                MaterialNode(pictures.add(still)),
                Pickable::IGNORE,
            ))
            .id();
        // Without `Settled` the scene's own painter leaves it alone.
        let above = commands
            .spawn((
                Part,
                film_node.clone(),
                MaterialNode(films.add(moving)),
                Pickable::IGNORE,
            ))
            .id();
        commands
            .entity(entity)
            .insert((Parts([below, above]), Drawn(view)))
            .add_children(&[below, above]);
    }
}
