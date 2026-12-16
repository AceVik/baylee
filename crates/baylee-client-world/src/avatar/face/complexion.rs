//! Broad skin colour and relief in landmark space. These gradients sit
//! underneath the fine surface texture and move with the face controls.

use super::{Paint, Palette, People, soft};

/// Lift the columns of the philtrum and tuck in the groove between them.
/// The nasolabial folds start below the nose wings and run outside the
/// mouth, following the same arc as the fine expression lines.
pub(super) fn folds(p: &Palette, u: f32, y: f32) -> (f32, f32) {
    if p.feline || !(-16.0..-6.0).contains(&y) || u > 12. {
        return (0., 0.);
    }
    let length = p.sculpt.nose_length + 0.53 * p.age;
    let t = ((-y - 8.13 - length) / (6.12 - length)).clamp(0., 1.);
    let wing = 4.13 + p.sculpt.nose_width * 0.94;
    let corner = 7.68 + p.sculpt.mouth_width * 1.14;
    let arc = corner + (wing - corner) * (1. - t).powi(2);
    let fold = soft((u - arc) / 2.45, (y + 10.77 + 0.52 * length) / 4.04);
    let crease = fold * (0.54 + 0.46 * p.age);
    let mid = (y + 10.08 + 0.46 * length) / (2.18 - 0.52 * length);
    let ridge = soft((u - 1.39 - t) / 1.28, mid);
    let groove = soft(u / 1.27, mid);
    (
        0.111 * ridge - 0.088 * groove - 0.178 * crease,
        0.036 * ridge - 0.104 * groove - 0.154 * crease,
    )
}

pub(super) fn pigment(p: &Palette, x: f32, y: f32) -> Paint {
    let u = x.abs();
    if p.feline {
        let flush = soft((u - 11.) / 8., (y + 6.5) / 5.8) + 0.62 * soft(x / 4., (y + 7.4) / 2.9);
        let shade = p.skin.flush(if p.face == 7 { 0.55 } else { 0.31 });
        return p.skin.mix(shade, flush * (1. - 0.37 * p.age));
    }
    let eye = u - p.sculpt.eye_offset();
    let size = p.sculpt.eye_scale();
    let lip = u / (1. + 0.19 * p.sculpt.mouth_width);
    let nose = u / (1. + 0.21 * p.sculpt.nose_width);
    // Let colour rise outwards over the zygoma. Use small asymmetries in
    // the flush so that the two sides don't form identical painted spots.
    let cheek = soft(
        (u - 11.6) / 9.1,
        (y + 7.2 - 0.22 * (u - 11.) + 0.032 * x) / 6.5,
    );
    let tip = soft(nose / 5.7, (y + 6.8 + p.sculpt.nose_length) / 3.35);
    let lower_lid = soft(
        (eye - 7.67) / (6.1 * size),
        (y + 2.65 * size) / (2.43 * size),
    );
    let inner = soft((eye - 4.83) / 3.26, (y + 0.81) / 3.58);
    let mouth = soft(lip / 8.1, (y + 12.62) / 3.75);
    let corners = soft((lip - 6.31) / 1.93, (y + 11.92) / 1.87);
    let warmth = match p.people {
        People::Stoneborn | People::Riverfolk => 0.36,
        People::Vampire => 0.55,
        _ if p.face == 7 => 1.12,
        _ => 1.,
    };
    let blush = (0.49 * cheek + 0.32 * tip) * (1. - 0.33 * p.age);
    let flush = warmth * (blush + 0.16 * inner + 0.12 * lower_lid + 0.18 * mouth);
    // Recesses have a soft falloff. Keep the albedo of the selected
    // complexion even at the darkest end of the palette.
    let temple = soft((u - 16.) / 6.8, (y - 3.1) / 10.6);
    let hairline = ((y + 0.031 * x * x - 5.5) / 11.).clamp(0., 1.);
    let buccal = soft((u - 13.) / 7.6, (y + 11.9 - 0.29 * (u - 13.)) / 5.58);
    let chin = soft(u / 8.6, (y + 18.31) / 3.3);
    let value = 1.
        - 0.12 * lower_lid
        - 0.112 * inner
        - 0.16 * corners
        - 0.106 * temple
        - 0.15 * hairline
        - 0.12 * buccal
        + 0.046 * chin;
    p.skin.flush(flush).tone(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::Appearance;

    #[test]
    fn colour_stays_relative_to_the_ancestry_and_selected_swatch() {
        for people in People::ALL {
            for skin in 0..6 {
                let p = Palette::new(Appearance {
                    people,
                    skin,
                    ..Default::default()
                });
                let [r, g, _, _] = p.skin.linear();
                let [red, green, _, _] = pigment(&p, 11., -7.).linear();
                assert!(red * g > green * r);
                for (x, y) in [(7., -3.), (11., -7.), (6., -12.), (0., 16.)] {
                    for (tint, base) in pigment(&p, x, y).linear().into_iter().zip(p.skin.linear())
                    {
                        assert!((0.55..1.15).contains(&(tint / base)), "{people:?} {skin}");
                    }
                }
            }
        }
    }
}
