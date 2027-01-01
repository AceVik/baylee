use super::*;
use image::{DynamicImage, ImageFormat};
use std::io::Cursor;

#[test]
fn the_viewer_accepts_only_the_profile_decoders_formats_and_sizes() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let file = |width| {
            let mut out = Cursor::new(Vec::new());
            DynamicImage::new_rgb8(width, 32)
                .write_to(&mut out, format)
                .unwrap();
            out.into_inner()
        };
        assert_eq!(decode(&file(48)).unwrap().size(), UVec2::new(48, 32));
        assert!(decode(&file(15)).is_none());
    }
    assert!(decode(b"https://example.org/a.png").is_none());
    assert!(decode(b"<svg/>").is_none());
    assert!(decode(b"GIF89a").is_none());
}

#[test]
fn zoom_preserves_proportions_and_drag_stops_at_the_edge() {
    let room = Vec2::new(640.0, 320.0);
    let fitted = fit(room, UVec2::new(400, 800));
    assert_eq!(fitted, Vec2::new(160., 320.));
    let by = Vec2::new(1_000., -2_000.);
    assert_eq!(clamp(by, room, fitted), Vec2::ZERO);
    assert_eq!(clamp(by, room, fitted * 2.), Vec2::new(0., -160.));
    assert_eq!(clamp(by, room, fitted * 8.), Vec2::new(320., -1120.));
}
