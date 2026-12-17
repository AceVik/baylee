//! Seat identity outlives Bevy entities. Polling, opening a menu or changing
//! languages can replace every node without restarting the entrance.
use crate::lobby::LobbyState;
use bevy::{prelude::*, window::PrimaryWindow};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Status {
    pub(super) open: bool,
    pub(super) ready: bool,
    pub(super) team: Option<u8>,
    pub(super) deck: bool,
}

#[derive(Component)]
pub(super) struct Plate {
    pub(super) at: u8,
    pub(super) edge: Color,
    pub(super) status: Status,
}

#[derive(Default)]
struct Track {
    previous: Option<Status>,
    elapsed: f32,
    highlight: f32,
    hover: f32,
}

impl Track {
    fn sample(
        &mut self,
        plate: &Plate,
        dt: f32,
        over: bool,
        still: bool,
    ) -> (UiTransform, BorderColor) {
        if self
            .previous
            .replace(plate.status)
            .is_some_and(|s| s != plate.status)
        {
            self.highlight = 1.;
        }
        let target = f32::from(over);
        self.elapsed = (self.elapsed + dt).min(1.);
        if still {
            self.elapsed = 1.;
            self.highlight = 0.;
            self.hover = target;
        } else {
            self.highlight = (self.highlight - dt / 0.6).max(0.);
            self.hover += (target - self.hover) * (1. - (-dt * 17.).exp());
            if (self.hover - target).abs() < 0.002 {
                self.hover = target;
            }
        }
        let t = ((self.elapsed - f32::from(plate.at / 2) * 0.033) / 0.32).clamp(0., 1.);
        let rest = (1. - t).powi(3);
        let transform = UiTransform {
            translation: Val2::px(0., rest * 8.),
            scale: Vec2::splat(1. - rest * 0.014),
            ..default()
        };
        let glow = (self.hover * 0.66).max(self.highlight * self.highlight);
        let alpha = plate.edge.alpha() + (1. - plate.edge.alpha()) * glow;
        (transform, BorderColor::all(plate.edge.with_alpha(alpha)))
    }
}

#[derive(Default)]
struct Entrance {
    room: String,
    tracks: [Track; 8],
}

type Cards<'a> = (
    &'a Plate,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    Option<&'a CalculatedClip>,
    &'a mut UiTransform,
    &'a mut BorderColor,
);

fn animate(
    mut cards: Query<Cards>,
    windows: Query<&Window, With<PrimaryWindow>>,
    state: Res<LobbyState>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    time: Res<Time<Real>>,
    mut entrance: Local<Entrance>,
) {
    if cards.is_empty() {
        if !entrance.room.is_empty() {
            *entrance = Entrance::default();
        }
        return;
    }
    let Some(ticket) = state.lobby.awaiting() else {
        return;
    };
    if entrance.room != ticket.game_id {
        *entrance = Entrance {
            room: ticket.game_id.clone(),
            ..default()
        };
    }
    let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position)
        .filter(|_| state.menu.is_none() && !state.mcp_sheet_open() && state.room_detail.is_none());
    for (plate, size, global, clip, mut pose, mut border) in &mut cards {
        let Some(track) = entrance.tracks.get_mut(usize::from(plate.at)) else {
            continue;
        };
        let over = cursor.is_some_and(|p| {
            clip.is_none_or(|clip| clip.contains_point(p)) && size.contains_point(*global, p)
        });
        let (position, color) = track.sample(plate, time.delta_secs(), over, still);
        pose.set_if_neq(position);
        border.set_if_neq(color);
    }
}

pub(in crate::lobby) fn install(app: &mut App) {
    app.add_systems(PostUpdate, animate.before(bevy::ui::UiSystems::Prepare));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refreshes_and_status_changes_do_not_move_a_settled_chair() {
        let mut track = Track::default();
        let mut plate = Plate {
            at: 7,
            edge: Color::WHITE.with_alpha(0.35),
            status: Status {
                open: true,
                ready: false,
                team: None,
                deck: false,
            },
        };
        assert_ne!(
            track.sample(&plate, 0.01, false, false).0,
            UiTransform::default()
        );
        let (rest, normal) = track.sample(&plate, 0.5, false, false);
        assert_eq!(rest, UiTransform::default());
        plate.status.ready = true;
        let (updated, bright) = track.sample(&plate, 0.02, false, false);
        assert_eq!(updated, rest);
        assert_ne!(normal, bright);
        assert_eq!(track.sample(&plate, 0.7, false, false), (rest, normal));
        assert_eq!(
            Track::default().sample(&plate, 0.01, false, true),
            (rest, normal)
        );
    }
}
