//! The seal pressed where a dungeon's name stood, once its player has
//! completed the dungeon (CR 309.7; docs/client.md §"Dungeons").
//!
//! The card and its badge leave the table in the very view that says so, so
//! the badge's place is remembered while it stands. Whoever did not see the
//! badge there sees no seal.

use super::RoomBadge;
use super::art::{self, MapArt};
use super::draw::{boxed, full, picture};
use crate::hud::ringmark;
use baylee_core::ids::PlayerId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

/// How long it comes down, until when it stands, and how long it goes.
const PRESS: f32 = 0.22;
const STAND: f32 = 1.4;
const GO: f32 = 0.2;
/// How large it starts, of its size, and how far it is turned.
const HIGH: f32 = 1.6;
const TURNED: f32 = 9.0;
/// Its size, and on a phone.
const SIZE: f32 = 64.0;
const SMALL: f32 = 48.0;
/// The wax, the lines pressed into it and the light round it.
const WAX: Color = Color::srgb(0.59, 0.12, 0.09);
const LINE: Color = Color::srgb(1.0, 0.76, 0.38);
const LIGHT: Color = Color::srgba(1.0, 0.69, 0.29, 0.6);

/// A completed dungeon's seal, by its age.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Seal {
    /// Who completed it.
    pub player: PlayerId,
    age: f32,
}

/// What a seal is made of, in its full colour.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Pressed(Color);

impl Seal {
    /// How large and how solid it is now. Where nothing may move it stands
    /// and goes.
    fn pose(self, still: bool) -> (f32, f32) {
        if still {
            return (1.0, 1.0);
        }
        let down = (self.age / PRESS).min(1.0).powi(2);
        let gone = ((self.age - STAND) / GO).clamp(0.0, 1.0);
        ((1.0 - HIGH).mul_add(down, HIGH), down * (1.0 - gone))
    }

    fn over(self, still: bool) -> bool {
        self.age >= if still { STAND } else { STAND + GO }
    }
}

/// The table a seal is pressed on.
#[derive(SystemParam)]
pub struct Table<'w, 's> {
    time: Res<'w, Time>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    art: Option<Res<'w, MapArt>>,
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
}

type Badges<'w, 's> = Query<
    'w,
    's,
    (
        &'static RoomBadge,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static InheritedVisibility,
    ),
>;

/// Presses a seal for everybody who has just completed a dungeon and takes it
/// away again.
pub fn press_the_seal(
    mut commands: Commands,
    mut duel: ResMut<crate::Duel>,
    table: Table,
    badges: Badges,
    mut seals: Query<(Entity, &mut Seal, &mut UiTransform, &Children)>,
    mut parts: Query<(
        &Pressed,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
    )>,
    mut places: Local<Vec<(PlayerId, Vec2)>>,
) {
    let still = table.prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    for (entity, mut seal, mut at, children) in &mut seals {
        seal.age += table.time.delta_secs();
        if seal.over(still) {
            commands.entity(entity).despawn();
            continue;
        }
        let (large, solid) = seal.pose(still);
        at.scale = Vec2::splat(large);
        for child in children {
            let Ok((Pressed(full), image, ground)) = parts.get_mut(*child) else {
                continue;
            };
            let color = full.with_alpha(full.alpha() * solid);
            // A picture has a ground too, which stays clear.
            if let Some(mut image) = image {
                image.color = color;
            } else if let Some(mut ground) = ground {
                ground.set_if_neq(BackgroundColor(color));
            }
        }
    }
    if !duel.dungeons.sealed.is_empty() {
        // Said to this system alone.
        let sealed = std::mem::take(&mut duel.bypass_change_detection().dungeons.sealed);
        let window = crate::hud::scale::window_space(&table.windows, table.ui.as_deref())
            .unwrap_or(Vec2::new(1280.0, 720.0));
        for player in sealed {
            let place = places.iter().find(|(who, _)| *who == player);
            if let Some(((_, at), art)) = place.zip(table.art.as_deref()) {
                spawn(&mut commands, art, player, *at, window, still);
            }
        }
    }
    if duel.view.is_none() {
        places.clear();
    }
    for (badge, node, at, shown) in &badges {
        if !shown.get() || node.size().cmple(Vec2::ZERO).any() {
            continue;
        }
        let at = at.translation * node.inverse_scale_factor;
        match places.iter_mut().find(|(who, _)| *who == badge.0) {
            Some((_, last)) => *last = at,
            None => places.push((badge.0, at)),
        }
    }
}

/// `player`'s seal over `at`, whole inside the window.
fn spawn(
    commands: &mut Commands,
    art: &MapArt,
    player: PlayerId,
    at: Vec2,
    window: Vec2,
    still: bool,
) {
    let phone = baylee_client_core::tableview::TableFrame::of(window.x, window.y)
        == baylee_client_core::tableview::TableFrame::Phone;
    let size = if phone { SMALL } else { SIZE };
    let edge = Vec2::splat(size * 0.5 + 4.0).min(window * 0.5);
    let at = at.clamp(edge, window - edge);
    let seal = Seal { player, age: 0.0 };
    let (large, solid) = seal.pose(still);
    let part = |color: Color| (Pressed(color), color.with_alpha(color.alpha() * solid));
    let wide = Vec2::splat(size * 2.0);
    let (light, seen) = part(LIGHT);
    let light = (
        light,
        boxed(Vec2::splat(-0.5 * size), wide),
        picture(&ringmark::PICTURE, ringmark::LIGHT, seen),
        Pickable::IGNORE,
    );
    // The wax fills the round face of the picture, whose ribbons hang below.
    let (wax, seen) = part(WAX);
    let mut face = boxed(Vec2::new(0.21, 0.115) * size, Vec2::splat(0.59 * size));
    face.border_radius = BorderRadius::MAX;
    let wax = (wax, face, BackgroundColor(seen), Pickable::IGNORE);
    let (line, seen) = part(LINE);
    let line = (
        line,
        full(),
        picture(&art.ink, art::SEAL, seen),
        Pickable::IGNORE,
    );
    commands.spawn((
        seal,
        crate::table::DuelStage,
        boxed(at - Vec2::splat(size * 0.5), Vec2::splat(size)),
        UiTransform {
            scale: Vec2::splat(large),
            rotation: Rot2::degrees(TURNED),
            ..default()
        },
        Pickable::IGNORE,
        // The badge's own rung: under every panel.
        GlobalZIndex(-1),
        children![light, wax, line],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn seals(app: &mut App) -> Vec<(PlayerId, Vec2, f32)> {
        let mut seals = app
            .world_mut()
            .query::<(&Seal, &ComputedNode, &UiGlobalTransform, &UiTransform)>();
        seals
            .iter(app.world())
            .map(|(seal, node, at, how)| {
                let at = at.translation * node.inverse_scale_factor;
                (seal.player, at, how.scale.x)
            })
            .collect()
    }

    /// Whoever completes a dungeon gets a seal where its name stood, also
    /// when the badge has gone with the view that says so; a badge that was
    /// not to be seen leaves none.
    #[test]
    fn a_completed_dungeon_is_sealed_where_its_name_stood() {
        for still in [false, true] {
            let (mut app, _) = crate::face::testing::layout_app();
            let mut prefs = crate::prefs::Prefs::default();
            prefs.edit().reduce_motion = still;
            app.init_resource::<MapArt>()
                .insert_resource(prefs)
                .init_resource::<crate::Duel>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    50,
                )))
                .add_systems(Update, press_the_seal);
            let place = boxed(Vec2::new(300.0, 200.0), Vec2::new(100.0, 20.0));
            let badge = app
                .world_mut()
                .spawn((
                    RoomBadge(PlayerId::new(2)),
                    place.clone(),
                    InheritedVisibility::VISIBLE,
                ))
                .id();
            app.world_mut().spawn((
                RoomBadge(PlayerId::new(1)),
                place,
                InheritedVisibility::HIDDEN,
            ));
            for _ in 0..3 {
                app.update();
            }
            app.world_mut().despawn(badge);
            let done = [1, 2].map(PlayerId::new);
            app.world_mut()
                .resource_mut::<crate::Duel>()
                .dungeons
                .sealed
                .extend(done);
            app.update();
            let [(who, at, large)] = seals(&mut app)[..] else {
                panic!("one seal, for the badge that was seen");
            };
            assert_eq!(who, PlayerId::new(2));
            assert!(at.distance(Vec2::new(350.0, 210.0)) < 1.0, "{at}");
            assert_eq!(large > 1.2, !still, "it comes down from above");
            for _ in 0..10 {
                app.update();
            }
            let [(_, there, large)] = seals(&mut app)[..] else {
                panic!("it stands for a while");
            };
            assert!(there.distance(at) < 0.5 && (large - 1.0).abs() < 1e-3);
            // The wax alone has a ground: a picture's would be a square.
            let mut parts = app.world_mut().query::<(&Pressed, &BackgroundColor)>();
            let filled = parts.iter(app.world());
            assert_eq!(filled.filter(|(_, at)| at.0.alpha() > 0.0).count(), 1);
            for _ in 0..24 {
                app.update();
            }
            assert!(seals(&mut app).is_empty(), "and goes");
        }
    }
}
