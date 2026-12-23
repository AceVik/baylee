//! The home's picture and film drawn once more: under a page that is still
//! coming up through the table, and over everything for a clear view of the
//! painting (`lobby/scenery.rs`).
//!
//! Only handles are copied. The pictures are the same, the film runs on the
//! same clock, and the camera stands where the stage's does, so the two
//! drawings lie on each other to the pixel.

use super::Home;
use super::light::Heat;
use super::scene::{HomeMaterial, Picture, Stage, UNDER};
use crate::vista::{Inset, Settled, Vista, VistaMaterial};
use bevy::prelude::*;

/// A second drawing of the home, as a tree of its own, and how much of it is
/// there. Whoever spawns it places it; what it shows is filled in here.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[require(Node, UiTransform, Pickable)]
pub(in crate::lobby) struct Again(pub(in crate::lobby) f32);

/// What a second drawing is made of, back to front.
#[derive(Component, Clone, Copy)]
pub(in crate::lobby) struct Parts(pub(in crate::lobby) [Entity; 2]);

/// One of them.
#[derive(Component)]
pub(super) struct Part;

/// The drawing under a page that is coming up.
#[derive(Component)]
pub(super) struct Below;

/// Lays the painting under a page while the stage itself lies over it.
pub(super) fn lay_below(
    mut commands: Commands,
    home: Res<Home>,
    heat: Res<Heat>,
    standing: Query<Entity, With<Below>>,
) {
    let wanted = home.fit.is_some() && heat.over_the_page().is_some();
    if wanted && standing.is_empty() {
        commands.spawn((
            Below,
            Again(1.0),
            crate::lobby::shell::LobbyScreen,
            full(),
            UNDER,
            Pickable::IGNORE,
        ));
    } else if !wanted {
        for entity in &standing {
            commands.entity(entity).try_despawn();
        }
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
type Still<'a> = (&'a Node, &'a MaterialNode<HomeMaterial>);

/// Fills the second drawings in and keeps them like the first.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // two materials, each read once and written once
pub(super) fn draw(
    mut commands: Commands,
    stage: Query<&UiTransform, (With<Stage>, Without<Again>)>,
    picture: Query<Still, (With<Picture>, Without<Part>)>,
    film: Query<Film, (With<Settled>, Without<Part>)>,
    mut drawings: Query<(Entity, &Again, Option<&Parts>, &mut UiTransform)>,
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
    let (Ok(camera), Ok((picture_node, still))) = (stage.single(), picture.single()) else {
        return;
    };
    let Some((_, film_node, inset, moving)) =
        film.iter().find(|(kind, ..)| **kind == Vista::Interior)
    else {
        return;
    };
    let (Some(still), Some(moving)) = (pictures.get(&still.0), films.get(&moving.0)) else {
        return;
    };
    let (still, moving) = (still.clone(), moving.clone());
    for (entity, shown, parts, mut at) in &mut drawings {
        at.set_if_neq(*camera);
        let mut still = still.clone();
        still.params.look.x = shown.0;
        let mut moving = moving.clone();
        moving.params.inset = Vec4::new(inset.sides, inset.foot, 1.0, shown.0);
        if let Some(Parts([below, above])) = parts {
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
            .insert(Parts([below, above]))
            .add_children(&[below, above]);
    }
}
