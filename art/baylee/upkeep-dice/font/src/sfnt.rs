use crate::{ASCENT, DESCENT, EM, Face, Result};
use write_fonts::{
    FontBuilder,
    tables::{
        cmap::Cmap,
        glyf::{GlyfLocaBuilder, Glyph, SimpleGlyph},
        head::Head,
        hhea::Hhea,
        hmtx::{Hmtx, LongMetric},
        maxp::Maxp,
        name::{Name, NameRecord},
        os2::{Os2, SelectionFlags},
        post::Post,
    },
    types::{Fixed, GlyphId, LongDateTime, NameId, Tag},
};

pub fn compile(face: &Face, glyphs: &[SimpleGlyph]) -> Result<Vec<u8>> {
    let mut builder = GlyfLocaBuilder::new();
    builder.add_glyph(&Glyph::Empty)?;
    let mut metrics = vec![LongMetric::new(EM, 0)];
    let mut max_points = 0;
    let mut max_contours = 0;
    for g in glyphs {
        builder.add_glyph(g)?;
        metrics.push(LongMetric::new(EM, g.bbox.x_min));
        max_points = max_points.max(g.contours.iter().map(|c| c.len()).sum::<usize>());
        max_contours = max_contours.max(g.contours.len());
    }
    let (glyf, loca, format) = builder.build();
    let bounds = glyphs
        .iter()
        .map(|g| g.bbox)
        .reduce(|a, b| a.union(b))
        .ok_or("no glyphs")?;
    let count = u16::try_from(metrics.len())?;
    let codes = || face.codes().map(|(code, _)| code);
    let cmap = Cmap::from_mappings(codes().zip(1..).map(|(code, glyph)| {
        (
            char::from_u32(u32::from(code)).unwrap(),
            GlyphId::new(glyph),
        )
    }))?;
    let head = Head {
        font_revision: Fixed::ONE,
        units_per_em: EM,
        created: LongDateTime::new(3_880_224_000),
        modified: LongDateTime::new(3_880_224_000),
        lowest_rec_ppem: 16,
        index_to_loc_format: format as i16,
        x_min: bounds.x_min,
        y_min: bounds.y_min,
        x_max: bounds.x_max,
        y_max: bounds.y_max,
        ..Default::default()
    };
    let hhea = Hhea {
        ascender: ASCENT.into(),
        descender: DESCENT.into(),
        number_of_h_metrics: count,
        advance_width_max: EM.into(),
        min_left_side_bearing: bounds.x_min.into(),
        min_right_side_bearing: (EM as i16 - bounds.x_max).into(),
        x_max_extent: bounds.x_max.into(),
        caret_slope_rise: 1,
        ..Default::default()
    };
    let maxp = Maxp {
        num_glyphs: count,
        max_points: Some(max_points.try_into()?),
        max_contours: Some(max_contours.try_into()?),
        max_composite_points: Some(0),
        max_composite_contours: Some(0),
        max_zones: Some(1),
        max_twilight_points: Some(0),
        max_storage: Some(0),
        max_function_defs: Some(0),
        max_instruction_defs: Some(0),
        max_stack_elements: Some(0),
        max_size_of_instructions: Some(0),
        max_component_elements: Some(0),
        max_component_depth: Some(0),
    };
    let os2 = Os2 {
        x_avg_char_width: EM as i16,
        ach_vend_id: Tag::new(b"BAYL"),
        ul_unicode_range_2: 1 << (60 - 32), // Private Use Area
        fs_selection: SelectionFlags::REGULAR,
        us_first_char_index: codes().min().ok_or("no glyphs")?,
        us_last_char_index: codes().max().ok_or("no glyphs")?,
        s_typo_ascender: ASCENT,
        s_typo_descender: DESCENT,
        us_win_ascent: ASCENT as u16,
        us_win_descent: DESCENT.unsigned_abs(),
        ..Default::default()
    };
    let family = format!("Baylee {}", face.family);
    let ps = format!("{}-Regular", family.replace(' ', ""));
    let name = Name::new(
        [
            (1, family.clone()),
            (2, "Regular".into()),
            (3, format!("{ps}-1.0")),
            (4, format!("{family} Regular")),
            (5, "Version 1.0".into()),
            (6, ps),
        ]
        .map(|(id, text)| NameRecord::new(3, 1, 0x409, NameId::new(id), text.into()))
        .to_vec(),
    );
    let mut post = Post::new_v2(
        [".notdef"]
            .into_iter()
            .chain(face.codes().map(|(_, name)| name)),
    );
    post.is_fixed_pitch = 1;
    Ok(FontBuilder::new()
        .add_table(&head)?
        .add_table(&maxp)?
        .add_table(&cmap)?
        .add_table(&hhea)?
        .add_table(&Hmtx::new(metrics, vec![]))?
        .add_table(&os2)?
        .add_table(&name)?
        .add_table(&post)?
        .add_table(&glyf)?
        .add_table(&loca)?
        .build())
}
