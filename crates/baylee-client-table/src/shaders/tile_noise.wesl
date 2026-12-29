// Noise that was painted once (`tilenoise.rs`) and is read, not summed.
//
// A material that reads it binds `TileNoise`'s picture and its sampler. The
// red, green and blue channels are ready sums at one fetch: any uv, any
// level. This module is for the fourth, the bare lattice.

/// The picture's side in texels, and so the lattice's in cells.
const TILE: f32 = 512.0;

/// `noise.wesl`'s `vnoise` in one fetch instead of four hashes.
///
/// The sampler mixes the four corners, and the easing is in where it is
/// asked to. The same field to a 256th, repeating every 512 cells. The
/// sampler also counts 256 steps between two corners, so a cell drawn wider
/// than that, at a strong contrast, wants the hashed one.
fn tile_vnoise(tile: texture_2d<f32>, tile_sampler: sampler, p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    return textureSampleLevel(tile, tile_sampler, (i + u + 0.5) / TILE, 0.0).a;
}
