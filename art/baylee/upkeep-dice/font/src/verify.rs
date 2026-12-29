use crate::{ASCENT, EM, Result, Sheet, TILE};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::Tree,
};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    zeno::Format,
};

/// Compare all alpha values at the same origin and baseline used by the game.
/// A shifted glyph, inverted winding or a lost hole must fail before writing.
pub fn compare(sheet: &Sheet, bytes: &[u8], svg: &Tree) -> Result<()> {
    let size = svg.size().to_int_size();
    let mut reference = Pixmap::new(size.width(), size.height()).ok_or("an empty drawing")?;
    let across = size.width() as usize;
    resvg::render(svg, Transform::identity(), &mut reference.as_mut());
    let font = FontRef::from_index(bytes, 0).ok_or("invalid font")?;
    let mut context = ScaleContext::new();
    let mut scaler = context.builder(font).size(TILE as f32).hint(false).build();
    let metrics = font.glyph_metrics(&[]);
    let mut render = Render::new(&[Source::Outline]);
    for (i, name) in sheet.names.iter().enumerate() {
        let glyph = font.charmap().map(sheet.first + i as u16);
        assert_eq!(metrics.advance_width(glyph), f32::from(EM));
        let mask = render
            .format(Format::Alpha)
            .render(&mut scaler, glyph)
            .ok_or("missing glyph")?;
        let p = mask.placement;
        let x0 = usize::try_from(p.left)?;
        let y0 = usize::try_from(i32::from(ASCENT) * TILE as i32 / i32::from(EM) - p.top)?;
        let (w, h) = (p.width as usize, p.height as usize);
        assert!(x0 >= 16 && y0 >= 16 && x0 + w + 16 <= TILE && y0 + h + 16 <= TILE);
        let mut common = 0_u64;
        let mut total = 0_u64;
        for y in 0..TILE {
            for x in 0..TILE {
                let a =
                    reference.pixels()[((i / 4) * TILE + y) * across + (i % 4) * TILE + x].alpha();
                let b = if (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y) {
                    mask.data[(y - y0) * w + x - x0]
                } else {
                    0
                };
                common += u64::from(a.min(b));
                total += u64::from(a.max(b));
            }
        }
        let score = common as f64 / total as f64;
        println!("{name:10} alpha IoU {score:.5} at {x0},{y0} ({w}x{h})");
        assert!(score >= 0.99, "{name} differs from its SVG tile");
    }
    Ok(())
}
