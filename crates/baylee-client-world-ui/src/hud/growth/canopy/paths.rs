//! A branch describes both a talent and the strands entering it. A bridge
//! only lights up once *both* parents have been learned. Inspecting its
//! route raises the contrast without pretending that ranks have been paid.
use super::{Canvas, diameter, place, point, tint};
use baylee_client_kit::tokens;
use baylee_world_protocol::rpg::{MASTERY_LIMIT, Talent, Talents};
use bevy::{
    prelude::*,
    ui::{ColorStop, InterpolationColorSpace, LinearGradient},
};

#[cfg(test)]
mod tests;

pub(super) const HEART: f32 = 81.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reach {
    Locked,
    Next,
    Learned,
}

#[derive(Clone, Copy)]
pub(super) struct Branch {
    reach: Reach,
    traced: bool,
}

impl Branch {
    pub(super) fn new(talents: &Talents, node: Talent, traced: bool) -> Self {
        // The next choices remain visible between point awards. The actual
        // purchase check still controls the extra glow on a spendable node.
        let reach = if talents.rank(node) > 0 {
            Reach::Learned
        } else if talents.prerequisites_met(node)
            && (node.discounts().is_none() || talents.mastery_count() < MASTERY_LIMIT)
        {
            Reach::Next
        } else {
            Reach::Locked
        };
        Self { reach, traced }
    }

    pub(super) fn reachable(self) -> bool {
        self.reach == Reach::Next
    }

    pub(super) fn rim(self, accent: Color, selected: bool, active: bool) -> Color {
        if selected {
            return Color::WHITE;
        }
        match self.reach {
            Reach::Locked => tokens::SILVER
                .mix(&accent, 0.26)
                .with_alpha(if self.traced { 0.69 } else { 0.36 }),
            Reach::Next => accent.mix(&Color::WHITE, if self.traced { 0.34 } else { 0.06 }),
            Reach::Learned if active => tokens::GAIN,
            Reach::Learned => tokens::GOLD,
        }
    }

    pub(super) fn art_tint(self, available: bool) -> Color {
        match self.reach {
            Reach::Locked if self.traced => Color::srgb(0.71, 0.74, 0.80),
            Reach::Locked => Color::srgb(0.56, 0.60, 0.67),
            Reach::Next if !available => Color::srgb(0.86, 0.89, 0.95),
            Reach::Next | Reach::Learned => Color::WHITE,
        }
    }

    fn stroke(self, accent: Color) -> Stroke {
        let (width, color, alpha) = match self.reach {
            Reach::Locked => (4., tokens::SILVER.mix(&accent, 0.19), 0.30),
            Reach::Next => (5., accent.mix(&tokens::SILVER, 0.18), 0.67),
            Reach::Learned => (6., tokens::GOLD.mix(&Color::WHITE, 0.29), 0.89),
        };
        Stroke {
            width,
            ink: color.with_alpha(if self.traced {
                (alpha + 0.17_f32).min(1.)
            } else {
                alpha
            }),
        }
    }

    pub(super) fn draw(self, ui: &mut Canvas, layer: Entity, node: Talent) {
        let stroke = self.stroke(tint(node.tree()));
        for parent in origins(node) {
            let (start, end) = strand(parent, node);
            let delta = end - start;
            let turn = UiTransform::from_rotation(Rot2::radians(delta.y.atan2(delta.x)));
            let size = Vec2::new(delta.length(), stroke.width);
            let line = ui.node(layer, place((start + end) * 0.5, size));
            ui.cmd.entity(line).insert((turn, stroke.gradient()));
        }
    }
}

/// Roots have one incoming strand from the central seal.
fn origins(node: Talent) -> impl Iterator<Item = Option<Talent>> {
    std::iter::once(node.prerequisite()).chain(node.second_parent().map(Some))
}

fn strand(parent: Option<Talent>, node: Talent) -> (Vec2, Vec2) {
    let (a, size) = parent.map_or((Vec2::ZERO, HEART), |p| (point(p), diameter(p)));
    let b = point(node);
    let axis = (b - a).normalize_or_zero();
    // Hide the ends just under each rim, even when layout rounds a pixel.
    let inset = |side: f32| axis * (side * 0.5 - 3.);
    (a + inset(size), b - inset(diameter(node)))
}

struct Stroke {
    width: f32,
    ink: Color,
}

impl Stroke {
    /// Shade across the strand in local space. One non-pickable node carries
    /// the fine core and both soft edges at every zoom, without a shadow pass.
    fn gradient(&self) -> BackgroundGradient {
        let edge = self.ink.with_alpha(0.);
        let shoulder = self.ink.with_alpha(self.ink.alpha() * 0.22);
        let gradient = LinearGradient::to_bottom(vec![
            ColorStop::percent(edge, 0.),
            ColorStop::percent(shoulder, 30.),
            ColorStop::percent(self.ink, 50.),
            ColorStop::percent(shoulder, 70.),
            ColorStop::percent(edge, 100.),
        ]);
        // All stops share a colour. Only opacity needs interpolation.
        BackgroundGradient::from(gradient.in_color_space(InterpolationColorSpace::LinearRgba))
    }
}
