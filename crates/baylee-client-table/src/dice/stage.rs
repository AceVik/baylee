//! What of the window is free for a throw, and the table under a point of it.

use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use super::flight::Place;
use crate::{
    Duel,
    hud::{self, seatbar::attached},
    table,
};

/// What a throw has to be told of the screen.
#[derive(SystemParam)]
pub(crate) struct Stage<'w, 's> {
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    ui: Option<Res<'w, UiScale>>,
    duel: Res<'w, Duel>,
    shown: Res<'w, table::ShownRig>,
    panels: Query<
        'w,
        's,
        (
            &'static attached::Panel,
            &'static Node,
            &'static UiTransform,
        ),
    >,
}

/// The screen as it stands this frame, in the HUD's own units.
pub(crate) struct Seen {
    pub size: Vec2,
    pub lens: table::Lens,
    /// Where the hand begins.
    pub hand: f32,
    /// The seats' plates and phase tracks.
    pub panels: Vec<(attached::Panel, [Vec2; 4])>,
    /// How far the camera has gone round the table.
    pub yaw: f32,
}

impl Stage<'_, '_> {
    /// How the table is seen this frame.
    pub(crate) fn lens(&self) -> Option<table::Lens> {
        let size = hud::scale::space(&self.window, self.ui.as_deref());
        Some(table::Lens::new(self.shown.rig()?, size))
    }

    pub(crate) fn seen(&self) -> Option<Seen> {
        let rig = self.shown.rig()?;
        let size = hud::scale::space(&self.window, self.ui.as_deref());
        let lens = table::Lens::new(rig, size);
        let hand = attached::hand_top(&self.duel, &lens);
        // Read the same layout that place_seat_bars just wrote, including the
        // text-size step and the actual rotation of the phase tracks.
        let panels = self
            .panels
            .iter()
            .filter_map(|(panel, node, turn)| {
                let (Val::Px(x), Val::Px(y)) = (node.left, node.top) else {
                    return None;
                };
                (node.display != Display::None).then(|| {
                    let quad = attached::drawn_quad(
                        Vec2::new(x, y),
                        panel.size(),
                        turn.rotation.as_radians(),
                        turn.scale.x,
                    );
                    (*panel, quad)
                })
            })
            .collect();
        Some(Seen {
            size,
            lens,
            hand,
            panels,
            yaw: rig.yaw,
        })
    }
}

impl Seen {
    /// The table under `at`, for dice `pixels` in radius that face the
    /// reader.
    pub(crate) fn under(&self, at: Vec2, pixels: f32) -> Option<Place> {
        let plane = table::CARD_LIFT + 0.035;
        let origin = self.lens.on_plane(at, plane)?;
        let radius = origin.distance(self.lens.on_plane(at + Vec2::X * pixels, plane)?);
        Some(Place {
            origin,
            radius,
            heading: Quat::from_rotation_y(self.yaw),
        })
    }
}
