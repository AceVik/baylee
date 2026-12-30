//! Offline art preview. No rules, host messages, random draws or automatic
//! upkeep triggers. This module (including the assets) is absent from shipping.
mod lanes;
mod ribbon;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use baylee_dice::{
    Look, Marks, Shape,
    atlas::Sheet,
    throw::{Ask, Body, Path},
};
use bevy::prelude::*;

use crate::{
    Duel, DuelPhase, DuelSet, InstalledHost,
    dice::{
        flight::{self, Die, Flight, Piece, Pieces},
        kit::{Kit, Workshop},
        stage::Stage,
    },
    host::LinkState,
    prefs::Prefs,
    sound::Effects,
    table,
    ui_button::Clicks,
};

const HOLD: f32 = 4.;
const LOOKS: [Look; 2] = [Look::Ivory, Look::Onyx];
const FONT: &[u8] = include_bytes!("upkeep_dice/UpkeepDice.ttf");

/// The eight faces, in the order of the marks in `baylee-dice`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Face {
    Scry,
    Beast,
    Warrior,
    Eye,
    Life,
    Cage,
    Bolt,
    Grave,
}

pub(super) fn install(app: &mut App) {
    if !std::env::var("BAYLEE_PREVIEW_DICE").is_ok_and(|s| s == "1") {
        return;
    }
    app.add_systems(PostStartup, prepare)
        .add_systems(OnEnter(DuelPhase::Playing), open)
        .add_systems(OnExit(DuelPhase::Playing), |mut commands: Commands| {
            commands.remove_resource::<Preview>();
        })
        .add_systems(
            Update,
            (advance, ribbon::sync, sync_scene, flight::settle)
                .chain()
                .in_set(DuelSet::Present)
                .after(table::apply_camera_rig)
                .after(table::sync_scene)
                .after(crate::hud::place_seat_bars)
                .run_if(in_state(DuelPhase::Playing))
                .run_if(resource_exists::<Preview>),
        );
}

/// The drawings' font, for the ribbon.
#[derive(Resource)]
struct Drawings(Handle<Font>);

fn prepare(
    mut commands: Commands,
    mut kit: ResMut<Kit>,
    images: Res<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    commands.insert_resource(Drawings(fonts.add(Font::from_bytes(FONT.to_vec()))));
    kit.press(&images, Sheet::Upkeep, FONT);
}

#[derive(Resource, Default)]
struct Preview {
    variant: u32,
    roll: Option<Roll>,
}

struct Roll {
    faces: [Face; 2],
    flight: Flight,
}

/// All eight faces per finish in eight button presses. The future mode
/// supplies these two values from a validated game event instead.
fn demo(variant: u32) -> [Face; 2] {
    const PAIRS: [[Face; 2]; 8] = {
        use Face::{Beast, Bolt, Cage, Eye, Grave, Life, Scry, Warrior};
        [
            [Scry, Bolt],
            [Grave, Life],
            [Eye, Cage],
            [Warrior, Beast],
            [Bolt, Scry],
            [Life, Grave],
            [Cage, Eye],
            [Beast, Warrior],
        ]
    };
    PAIRS[variant as usize % 8]
}

/// The way of the die on `side` to `face`. The pair is staggered, and takes
/// turns in who lands first.
fn way(body: &Body, side: usize, face: Face, variant: u32) -> Path {
    let sign = if side == 0 { -1. } else { 1. };
    let shown = Marks::Upkeep.shown(body.solid(), face as u8 + 1);
    let first = (variant & 1 == 0) == (side == 0);
    Path::new(
        body,
        &Ask {
            target: Quat::from_rotation_y(sign * 0.095) * shown,
            side: sign,
            variant,
            late: if first { 0. } else { 0.078 },
        },
    )
}

fn open(mut commands: Commands, duel: Res<Duel>, host: Option<Res<InstalledHost>>) {
    if duel.replay.is_none()
        && !duel.watching
        && host.is_some_and(|h| matches!(h.0.link(), LinkState::Local))
    {
        commands.insert_resource(Preview::default());
    }
}

fn throw(workshop: &mut Workshop, variant: u32) -> Option<Roll> {
    let faces = demo(variant);
    let mut dice = Vec::new();
    for (side, (look, face)) in LOOKS.into_iter().zip(faces).enumerate() {
        let model = workshop.model(Shape::D8, Marks::Upkeep, look.paint())?;
        dice.push(Die {
            path: way(&Arc::clone(&model.body), side, face, variant),
            foot: Vec2::X * lanes::LANE * if side == 0 { -1. } else { 1. },
            model,
        });
    }
    Some(Roll {
        faces,
        flight: Flight::new(flight::PREVIEW + u64::from(variant), dice, HOLD),
    })
}

#[allow(clippy::too_many_arguments)] // a Bevy system
fn advance(
    mut commands: Commands,
    mut state: ResMut<Preview>,
    mut workshop: Workshop,
    time: Res<Time>,
    prefs: Res<Prefs>,
    mut clicks: Clicks<ribbon::Throw>,
    mut effects: Effects,
    pieces: Query<(Entity, &Piece)>,
) {
    let rolling = state.roll.as_ref().is_some_and(|r| r.flight.rolling());
    if !clicks.read().is_empty() && !rolling {
        let roll = throw(&mut workshop, state.variant);
        flight::clear(&mut commands, &pieces, |number| number >= flight::PREVIEW);
        if let Some(roll) = &roll {
            let Workshop { kit, materials, .. } = &mut workshop;
            roll.flight.spawn(&mut commands, kit, materials);
        }
        state.roll = roll;
        state.variant = state.variant.wrapping_add(1);
    }
    if state.roll.is_none() {
        return;
    }
    if let Some(roll) = &mut state.roll {
        let speed = if roll.flight.rolling() {
            prefs.all().motion_speed.factor()
        } else {
            1.
        };
        roll.flight.step(
            time.delta_secs() * speed,
            prefs.all().reduce_motion,
            |side, _, contact| {
                let at = if side == 1 { 0.68 } else { 0.32 };
                effects.die_contact(contact, false, (side, 1), at);
            },
        );
        if roll.flight.over() {
            flight::clear(&mut commands, &pieces, |number| number >= flight::PREVIEW);
            state.roll = None;
        }
    }
}

fn sync_scene(
    state: Res<Preview>,
    stage: Stage,
    prefs: Res<Prefs>,
    mut materials: ResMut<Assets<baylee_dice::render::DiceMaterial>>,
    mut pieces: Pieces,
) {
    let Some(roll) = &state.roll else {
        return;
    };
    let Some(place) = stage.seen().and_then(|seen| {
        let panels: Vec<[Vec2; 4]> = seen.panels.iter().map(|(_, quad)| *quad).collect();
        let (at, pixels) = lanes::fit(seen.size, seen.hand, &panels);
        seen.under(at, pixels)
    }) else {
        return;
    };
    let reduced = prefs.all().reduce_motion;
    roll.flight
        .stand(&place, reduced, &mut materials, &mut pieces);
}
