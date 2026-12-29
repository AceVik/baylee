use super::*;

/// The whole picture once, for every test that looks at it.
fn painted() -> &'static [u8] {
    static ONCE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    ONCE.get_or_init(|| {
        let rows = (0..SIDE).flat_map(|y| (0..SIDE).flat_map(move |x| texel(x, y)));
        with_levels(rows.collect())
    })
}

/// The channel's value at a texel of the first level, wrapped.
fn at(channel: usize, x: usize, y: usize) -> f32 {
    f32::from(painted()[((y % SIDE) * SIDE + x % SIDE) * 4 + channel]) / 255.0
}

/// The last column meets the first as any two neighbours meet: a seam is a
/// line across the sky.
#[test]
fn the_picture_closes_at_its_edges() {
    for channel in 0..3 {
        let step = |x: usize| {
            let across = |y| (at(channel, x, y) - at(channel, x + 1, y)).abs();
            let down = |y| (at(channel, y, x) - at(channel, y, x + 1)).abs();
            (0..SIDE)
                .map(|y| across(y).max(down(y)))
                .fold(0.0, f32::max)
        };
        let inside = (0..SIDE - 1).step_by(37).map(step).fold(0.0, f32::max);
        let seam = step(SIDE - 1);
        assert!(
            seam <= inside * 1.25,
            "channel {channel} jumps {seam} over its edge, {inside} at most inside"
        );
    }
}

/// Each field uses the byte it is written in, about its middle, and is not
/// cut off: a threshold set in a shader has something on both sides of it.
#[test]
fn every_field_fills_its_channel() {
    for channel in 0..4 {
        let all: Vec<f32> = (0..SIDE * SIDE)
            .map(|i| at(channel, i % SIDE, i / SIDE))
            .collect();
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        let below = all.iter().filter(|v| **v < 0.25).count() as f32 / all.len() as f32;
        let above = all.iter().filter(|v| **v > 0.75).count() as f32 / all.len() as f32;
        let cut = all.iter().filter(|v| **v <= 0.0 || **v >= 1.0).count() as f32 / all.len() as f32;
        assert!(
            (0.40..0.60).contains(&mean),
            "channel {channel}: mean {mean}"
        );
        assert!(
            below > 0.01 && above > 0.01,
            "channel {channel}: {below} {above}"
        );
        assert!(cut < 0.01, "channel {channel}: {cut} of it is cut off");
    }
}

/// The alpha channel is the lattice `noise.wesl` hashes (`feltveins` holds
/// the two to each other), so `tile_vnoise` is its `vnoise`.
#[test]
fn the_lattice_is_the_shaders_own() {
    for (x, y) in [(0, 0), (1, 2), (511, 3), (300, 511)] {
        let cell = |v: usize| i32::try_from(v).expect("a texel's place");
        let off = at(3, x, y) - hash_cell(cell(x), cell(y));
        assert!(off.abs() <= 0.5 / 255.0 + 1e-6, "{x} {y} is off by {off}");
    }
}

/// Every level is there and holds the mean of the one above it.
#[test]
fn the_levels_go_down_to_one_texel() {
    let sizes: usize = (0..LEVELS).map(|level| (SIDE >> level).pow(2) * 4).sum();
    assert_eq!(painted().len(), sizes);
    let last = &painted()[sizes - 4..];
    for (channel, value) in last.iter().enumerate() {
        let mean = (0..SIDE * SIDE)
            .map(|i| at(channel, i % SIDE, i / SIDE))
            .sum::<f32>()
            / (SIDE * SIDE) as f32;
        assert!(
            (f32::from(*value) / 255.0 - mean).abs() < 0.02,
            "channel {channel}"
        );
    }
}
