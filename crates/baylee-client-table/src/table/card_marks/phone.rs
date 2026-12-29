//! A phone's plates and strips, grown until they are read
//! (`client-core::phonemarks`). Off a phone they lie as they were laid.

use super::{Upright, card_px, on_card, reads_upside_down, strip_transform};
use crate::Duel;
use crate::table::{Lens, ShownRig};
use baylee_client_core::tableview::TableFrame;
use baylee_client_core::{cardplate, phonemarks};
use bevy::prelude::*;

/// Where a card's plate was laid: its body, its row step and whether its
/// card is tapped.
#[derive(Component, Clone, Copy, Debug)]
pub struct PlateSize {
    pub(super) body: [f32; 4],
    pub(super) rung: f32,
    pub(super) tapped: bool,
}

impl PlateSize {
    /// Its transform on the card untapped, for a card drawn `card_px` wide on
    /// a phone, or as every other table has it.
    fn laid(self, card_px: Option<f32>) -> Transform {
        let Some(card_px) = card_px else {
            return on_card(self.rung, cardplate::plate_quad(self.body));
        };
        let (quad, grow) = phonemarks::plate(self.body, self.tapped, card_px);
        on_card(self.rung, quad).with_scale(Vec3::new(grow, grow, 1.0))
    }
}

/// Where a card's strip was laid: its body, its row step and how far beside
/// its card.
#[derive(Component, Clone, Copy, Debug)]
pub struct StripSize {
    pub(super) rect: [f32; 4],
    pub(super) rung: f32,
    pub(super) offset: f32,
}

impl StripSize {
    /// As [`PlateSize::laid`]. Grown it lies on its own card's art, and is
    /// turned about its own middle where it would read upside down.
    fn laid(self, seen: Option<(f32, bool)>) -> Transform {
        let Some((card_px, turned)) = seen else {
            return strip_transform(self.rung, self.offset);
        };
        let (quad, grow) = phonemarks::strip(self.rect, card_px, turned);
        let turn = if turned { std::f32::consts::PI } else { 0.0 };
        on_card(self.rung, quad)
            .with_scale(Vec3::new(grow, grow, 1.0))
            .with_rotation(Quat::from_rotation_z(turn))
    }
}

/// Lays every plate and strip for the size its card is drawn at this frame.
/// At rest it writes nothing.
#[allow(clippy::type_complexity)] // three kinds of transform, kept apart
pub fn read_on_a_phone(
    duel: Res<Duel>,
    shown: Res<ShownRig>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    cards: Query<&Transform, (Without<PlateSize>, Without<StripSize>)>,
    mut plates: Query<(&ChildOf, &PlateSize, &mut Upright, &mut Transform), Without<StripSize>>,
    mut strips: Query<(&ChildOf, &StripSize, &mut Transform), Without<PlateSize>>,
) {
    let (Some(rig), Some(window)) = (
        shown.rig(),
        crate::hud::scale::window_space(&windows, ui.as_deref()),
    ) else {
        return;
    };
    let eye = rig.eye();
    let lens = (duel.canvas_frame == Some(TableFrame::Phone)).then(|| Lens::new(rig, window));
    let drawn = |card: &Transform| card_px(lens.as_ref()?, card);
    for (parent, size, mut upright, mut local) in &mut plates {
        let Ok(card) = cards.get(parent.parent()) else {
            continue;
        };
        let want = size.laid(drawn(card));
        if differs(&upright.at, &want) {
            upright.at = want;
            *local = upright.on(card.rotation);
        }
    }
    for (parent, size, mut local) in &mut strips {
        let Ok(card) = cards.get(parent.parent()) else {
            continue;
        };
        let want = size.laid(drawn(card).map(|px| (px, reads_upside_down(card.rotation, &eye))));
        if differs(&local, &want) {
            *local = want;
        }
    }
}

fn differs(at: &Transform, want: &Transform) -> bool {
    !at.translation.abs_diff_eq(want.translation, 1e-4)
        || !at.scale.abs_diff_eq(want.scale, 1e-3)
        || !at.rotation.abs_diff_eq(want.rotation, 1e-3)
}
