//! The client's one container look (owner, 26.11.2026: "dieses Glas-Ding"
//! of the sign-in card and the dialogs, for every container): a pane of
//! smoked glass lit from its head, framed by a cut-glass rim that catches the
//! light on its upper edge. In the shell it is amber glass over walnut (owner,
//! 23.12.2026: one look with the painted tavern); the front door, the advent
//! calendar and the game table keep the blue one ([`crate::look`]).
//!
//! Every panel, sheet, dialog, menu and window wears it through [`pane`]
//! (or [`ground`] and [`rim`] where a surface keeps a rim of its own), so
//! there is one place it is decided. The Tower keeps its gilded frames:
//! they are the Tower's own, not a container's.

use crate::look::{Look, TAVERN};
use bevy::prelude::*;
use bevy::ui::{ColorStop, InterpolationColorSpace, LinearGradient};

/// How much of what stands behind the glass shows through it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Density {
    /// Where a container is little more than a pane over the lobby's own
    /// picture, and brings plates of its own for its words.
    Clear,
    /// Wherever words are read over the lobby's painting or a dimmed page:
    /// the same glass, denser, so the quietest ink keeps 4.5 : 1 even over
    /// the hearth's fire (`the_reading_glass_keeps_quiet_ink_over_the_fire`).
    Reading,
    /// Where the glass stands over other words with nothing dimming them:
    /// a menu, a popover. All but opaque, so no line shows through a line.
    Solid,
}

/// The glass's three tints, head to foot (its middle at 48 %).
#[must_use]
pub fn tints(density: Density) -> [Color; 3] {
    tints_of(&TAVERN, density)
}

/// [`tints`] in a given family's colours.
#[must_use]
pub fn tints_of(look: &Look, density: Density) -> [Color; 3] {
    let thin = match density {
        Density::Clear => [0.60, 0.54, 0.64],
        Density::Reading => [0.93, 0.90, 0.93],
        Density::Solid => [0.985, 0.98, 0.985],
    };
    std::array::from_fn(|i| look.glass[i].with_alpha(thin[i]))
}

/// The glass itself, as a container's ground. Lay it over
/// `BackgroundColor(Color::NONE)`: the gradient is the whole ground.
#[must_use]
pub fn ground(density: Density) -> BackgroundGradient {
    ground_of(&TAVERN, density)
}

/// [`ground`] in a given family's colours.
#[must_use]
pub fn ground_of(look: &Look, density: Density) -> BackgroundGradient {
    let [head, middle, foot] = tints_of(look, density);
    BackgroundGradient::from(
        LinearGradient::to_bottom(vec![
            ColorStop::percent(head, 0.0),
            ColorStop::percent(middle, 48.0),
            ColorStop::percent(foot, 100.0),
        ])
        .in_color_space(InterpolationColorSpace::Srgba),
    )
}

/// The cut-glass rim: brightest at its head where the light falls, quieter at
/// its sides, a shade darker at its foot.
#[must_use]
pub fn rim() -> BorderColor {
    rim_of(&TAVERN)
}

/// [`rim`] in a given family's colours.
#[must_use]
pub const fn rim_of(look: &Look) -> BorderColor {
    let [top, side, bottom] = look.rim;
    BorderColor {
        top,
        right: side,
        bottom,
        left: side,
    }
}

/// What a container wears: no flat fill under the glass (a second quad
/// would darken it), the glass, its rim and the card's shadow. The node
/// brings its own one-pixel border and its radius.
///
/// Not for a surface whose `BackgroundColor` is animated (a hover's
/// `Feel`): the gradient lies over the fill and would hide it.
#[must_use]
pub fn pane(density: Density) -> impl Bundle {
    pane_of(&TAVERN, density)
}

/// [`pane`] in a given family's colours.
#[must_use]
pub fn pane_of(look: &Look, density: Density) -> impl Bundle + use<> {
    (
        BackgroundColor(Color::NONE),
        ground_of(look, density),
        rim_of(look),
        super::surfaces::elevation_card(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The denser glasses are the clear glass made denser: the same hues
    /// at every stop, only more of them, so all read as one material.
    #[test]
    fn every_density_is_one_glass() {
        for density in [Density::Reading, Density::Solid] {
            for (clear, denser) in tints(Density::Clear).into_iter().zip(tints(density)) {
                let (clear, denser) = (clear.to_srgba(), denser.to_srgba());
                assert_eq!(
                    (clear.red, clear.green, clear.blue),
                    (denser.red, denser.green, denser.blue)
                );
                assert!(denser.alpha > clear.alpha);
            }
        }
    }
}
