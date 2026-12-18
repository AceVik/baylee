//! How far a control stands off its surface: the shadow a control casts,
//! warmed by the pointer. `shellkit::surfaces` re-exports it.

use bevy::prelude::*;

use crate::metrics::px_fixed;

/// Dynamic Tier-1/2 control shadow interpolated by pointer `warmth`
/// (`-1.0` pressed .. `0.0` resting .. `+1.0` hovered): lifts subtly on hover
/// and settles closer to the surface on press.
#[must_use]
pub fn elevation_control_at(warmth: f32) -> BoxShadow {
    BoxShadow(control_layers(warmth).into())
}

/// Keep the shadow buffer across frames. Press and release may add or remove
/// the first layer, but a stationary control needs no allocation or ECS write.
pub fn set_control_shadow(
    shadow: &mut Mut<BoxShadow>,
    warmth: f32,
    raised: bool,
    halo: Option<ShadowStyle>,
) {
    let elevation = raised.then(|| control_layers(warmth));
    let layers = halo.into_iter().chain(elevation.into_iter().flatten());
    if !shadow.0.iter().copied().eq(layers.clone()) {
        shadow.0.clear();
        shadow.0.extend(layers);
    }
}

fn control_layers(warmth: f32) -> [ShadowStyle; 2] {
    let w = warmth.clamp(-1.0, 1.0);
    let hot = w.max(0.0);
    let cold = (-w).max(0.0);
    let contact_alpha = 0.38 + 0.07 * hot - 0.08 * cold;
    let contact_y = 2.0 + 1.0 * hot - 1.0 * cold;
    let contact_blur = 5.0 + 2.0 * hot - 2.0 * cold;
    let key_alpha = 0.48 + 0.11 * hot - 0.14 * cold;
    let key_y = 6.0 + 3.0 * hot - 3.5 * cold;
    let key_blur = 14.0 + 6.0 * hot - 7.0 * cold;
    let key_spread = -1.0 + 0.5 * hot;
    [
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, contact_alpha),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(contact_y),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(contact_blur),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, key_alpha),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(key_y),
            spread_radius: px_fixed(key_spread),
            blur_radius: px_fixed(key_blur),
        },
    ]
}
