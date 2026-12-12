//! One tile per published design. Left: a single corner, reflected on both
//! axes by the field and sleeve. Right: a round end and stretchable rail.
use super::{
    EDGE, GEM, LEAGUES, METAL, Mark, Result, defs, dot, ornament::stone, path, render, stroke,
};
use image::{RgbaImage, imageops};
use std::{fmt::Write, path::Path};

fn shoulder(o: &mut String, m: Mark) {
    let [hi, _, dark, light, _] = m.colors();
    path(
        o,
        "M17 37 L30 13 L119 13 L125 17 L71 21 Q41 20 17 37Z",
        METAL,
    );
    stroke(o, "M31 15 H115", hi, 1.8);
    if m.tier == 0 {
        path(o, "M12 41 L14 16 L41 12 L26 27Z", METAL);
        return;
    }
    let relief = match m.tier {
        1 => "M22 32 Q45 14 86 23 Q54 23 37 34 Q45 20 22 32Z",
        2 => "M20 31 L33 14 L76 14 L62 24 L42 23 L33 31Z",
        3 => "M21 31 Q32 17 60 22 Q47 36 21 31Z",
        4 => "M23 33 Q44 11 80 22 Q47 21 45 38 Q37 31 23 33Z",
        5 => "M19 31 L53 17 L48 24 L89 21 L61 30 L65 37 L38 33Z",
        6 => "M22 32 L38 22 L99 21 L87 27 H66 L58 34 H40 L34 40Z",
        7 => "M14 28 L54 17 L98 24 L63 33 L55 28 L36 42Z",
        _ => "M19 32 Q48 8 118 22 Q75 25 61 39 L63 31 Q48 47 29 44Z",
    };
    path(o, relief, METAL);
    if m.tier >= 2 {
        stroke(o, "M48 9 H88 L98 13", dark, 3.);
        stroke(o, "M48 8 H88 L98 12", hi, 1.4);
    }
    if m.tier >= 5 {
        path(o, "M32 29 Q59 14 95 23 Q74 23 52 33Z", GEM);
    }
    if m.tier >= 8 {
        path(
            o,
            match (m.tier, m.place) {
                (8, _) => "M25 37 Q53 38 87 30 Q62 52 25 37Z",
                (9, _) => "M25 37 Q58 42 100 24 Q76 50 42 43Z",
                (_, 3) => "M27 42 Q44 31 72 38 Q47 54 27 42Z",
                (_, 2) => "M32 44 L72 29 L109 28 L78 36 L88 37 L49 47Z",
                (_, 1) => "M25 44 L56 32 L53 42 L91 30 L73 43 L79 45 L40 51Z",
                _ => "M31 40 L99 28 Q78 42 46 43Z",
            },
            METAL,
        );
        stroke(o, "M45 42 Q68 39 80 34", hi, 1.6);
    }
    if m.place > 0 {
        for i in 0..(5 - i32::from(m.place)) {
            stone(o, 54 + 15 * i, 13, 7, 8, GEM, light);
        }
    }
    for i in 0..i32::from(m.step) {
        dot(o, 52 + 13 * i, 13, 5, GEM);
    }
}

fn tile(m: Mark) -> Result<RgbaImage> {
    let mut body = defs(m);
    let [hi, _, dark, light, _] = m.colors();
    for transform in ["scale(1)", "matrix(0 1 1 0 0 0)"] {
        write!(body, r#"<g transform="{transform}">"#)?;
        shoulder(&mut body, m);
        body.push_str("</g>");
    }
    let size = 9
        + i32::try_from(m.tier)?
        + i32::from(m.step)
        + if m.place > 0 {
            4 - i32::from(m.place)
        } else {
            0
        };
    let c = 20 + size / 2;
    if m.tier > 0 {
        dot(&mut body, c, c, size + 2, EDGE);
        stone(&mut body, c, c, size, size, GEM, light);
    }
    body.push_str(r#"<g transform="translate(128 0)">"#);
    for transform in ["scale(1)", "translate(0 128) scale(1 -1)"] {
        write!(body, r#"<g transform="{transform}">"#)?;
        path(&mut body, "M54 5 H136 V11 H92 L80 24Z", METAL);
        stroke(&mut body, "M84 7 H136", hi, 1.5);
        if m.tier >= 3 {
            stroke(&mut body, "M90 13 H136", dark, 2.);
            path(&mut body, "M69 10 Q101 4 120 25 L105 21 L94 28Z", METAL);
        }
        if m.tier >= 7 {
            path(&mut body, "M84 16 L104 14 L122 33 L109 29 L97 33Z", GEM);
        }
        body.push_str("</g>");
    }
    dot(&mut body, 64, 64, 60, EDGE);
    dot(&mut body, 64, 64, 57, METAL);
    dot(&mut body, 64, 64, 52, "#101a29");
    if m.tier >= 2 {
        stone(&mut body, 115, 64, 4 + size / 4, 11 + size / 2, GEM, light);
    }
    for y in [20, 108] {
        if m.tier >= 5 || m.step > 0 {
            stone(&mut body, 103, y, size / 2 + 2, size / 2 + 2, GEM, light);
        }
    }
    body.push_str("</g>");
    render(&resvg::usvg::Resolvers::default(), 256, 128, &body)
}

fn atlas() -> Result<RgbaImage> {
    let mut pixels = RgbaImage::new(2048, 640);
    let mut index = 1;
    for (tier, (_, steps)) in LEAGUES.into_iter().enumerate() {
        for n in 0..=if tier == 10 { 3 } else { steps } {
            let (step, place) = if tier == 10 && n > 0 {
                (0, 4 - n)
            } else {
                (n, 0)
            };
            let image = tile(Mark {
                tier,
                deck: false,
                step,
                place,
            })?;
            imageops::replace(&mut pixels, &image, index % 8 * 256, index / 8 * 128);
            index += 1;
        }
    }
    assert_eq!(index, 39);
    Ok(pixels)
}

pub(crate) fn write(root: &Path) -> Result<()> {
    atlas()?.save(root.join("art/baylee/ranks/table.png"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_rank_has_a_unique_corner_and_room_for_the_value() {
        let pixels = atlas().unwrap();
        let mut designs = std::collections::BTreeSet::new();
        for n in 1..=38 {
            let (x, y) = (n % 8 * 256, n / 8 * 128);
            assert!(
                designs.insert(
                    imageops::crop_imm(&pixels, x, y, 128, 128)
                        .to_image()
                        .into_raw()
                )
            );
            assert_eq!(pixels.get_pixel(x + 192, y + 64).0, [16, 26, 41, 255]);
            assert_eq!(pixels.get_pixel(x + 124, y + 124)[3], 0);
            // The final column is stretched across the entire name area.
            for dy in 16..=111 {
                assert_eq!(
                    pixels.get_pixel(x + 254, y + dy)[3],
                    0,
                    "tile {n}, row {dy}"
                );
            }
        }
    }
}
