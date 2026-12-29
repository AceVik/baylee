// A combat arrow: a bowed stroke with a head on it and a current running
// along it, drawn on one quad.
//
// It replaces a stretched rectangle, and the reason is not prettiness. Two
// creatures and the seat they are pointed at make a *fan* of straight lines
// crossing the middle of the table, and a straight line has no end: which of
// its two ends is the attacker and which is the defender was a thing the
// player had to know already. A curve separates lines that share an end — two
// arcs to the same seat leave it at different angles where two segments lie
// on top of each other — and a head says which way to read it.
//
// Everything below is in **table units**, taken off the uniform rather than
// off the quad, because the quad is a unit `Rectangle` scaled by the renderer
// and a fragment cannot read a scale back out of its own transform. The
// curve is a quadratic Bézier with its ends on the chord and its control
// point lifted off it, so `bulge` is the apex's height above the chord and
// zero is exactly the old straight line.
//
// # The browser's budget
//
// Uniforms only, no textures — the WebGL2 envelope, kept although the browser
// build renders through WebGPU now. See `cardmat`'s header.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

struct ArrowParams {
    /// The arrow's colour, and in `w` its opacity — `STANDING` for a
    /// declaration the engine has accepted, `PROPOSED` for one this seat is
    /// still building.
    color: vec4<f32>,
    /// The quad's size in table units, so every length here is in the same
    /// units and a fragment can rebuild the arrow's own space from `uv`.
    box_size: vec2<f32>,
    /// The straight-line distance between the two ends.
    chord: f32,
    /// How far the curve's apex stands off that chord. Signed: the arrow
    /// always bows to one hand of its own direction, so two arrows between
    /// the same pair of things never lie on top of each other.
    bulge: f32,
    /// Half the width of the shaft.
    width: f32,
    /// Half the width of the head where it is widest, at its base.
    head_width: f32,
    /// How much of the curve the head takes, as a fraction.
    head_frac: f32,
    /// How many dashes the current is cut into over the whole curve.
    dashes: f32,
    /// How many dashes pass a fixed point each second.
    speed: f32,
    /// The clock: `cardmat::MOVING`, or `cardmat::STILL` for a player who has
    /// asked the table to hold still. Zero stops the current where it is and
    /// changes nothing else, which is the shape every animation here takes.
    motion: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: ArrowParams;

/// How often the nearest point is asked for again. A third step moves it by
/// less than a thousandth of a table unit on the most bowed arrow there is.
const STEPS: i32 = 3;

/// The curve, in the arrow's own space: both ends on the x axis and the apex
/// `bulge` above it.
///
/// A quadratic Bézier with its control point straight over its middle: `x`
/// runs evenly with `t`, and `y` is the parabola through the apex.
fn curve_at(t: f32) -> vec2<f32> {
    return vec2<f32>(params.chord * (t - 0.5), 4.0 * params.bulge * t * (1.0 - t));
}

/// The distance from `p` to the curve, and where along it the nearest point
/// lies.
///
/// `x` runs evenly along the curve, so the point straight above or below is a
/// close first guess, and Newton's method closes the rest in [`STEPS`]: no
/// chain of straight pieces, of which the nearest had to be looked for. The
/// bow is far shallower than it is long, so the slope it divides by stays well
/// off nothing; the `max` is for an arrow between two things that all but
/// touch.
fn nearest_on_curve(p: vec2<f32>) -> vec2<f32> {
    let chord = max(params.chord, 1e-4);
    var t = clamp(p.x / chord + 0.5, 0.0, 1.0);
    for (var i = 0; i < STEPS; i++) {
        let away = curve_at(t) - p;
        let rise = 4.0 * params.bulge * (1.0 - 2.0 * t);
        let slope = chord * chord + rise * rise - 8.0 * params.bulge * away.y;
        t = clamp(t - (chord * away.x + rise * away.y) / max(slope, 0.25 * chord * chord), 0.0, 1.0);
    }
    return vec2<f32>(length(curve_at(t) - p), t);
}

/// How far a point is outside the head, less than zero inside it: `u` past
/// the head's base along the arrow, `d` off its middle line, `long` the head's
/// length.
///
/// A real distance and not a stroke that suddenly got wide, so that the glow
/// lies round the head's own outline and the outline is smooth on every side.
fn off_the_head(u: f32, d: f32, long: f32) -> f32 {
    let wide = params.head_width;
    let side = vec2<f32>(long, -wide);
    let corner = vec2<f32>(u, d - wide);
    let to_side = corner - side * clamp(dot(corner, side) / dot(side, side), 0.0, 1.0);
    let to_base = vec2<f32>(u, max(d - wide, 0.0));
    let nearest = sqrt(min(dot(to_side, to_side), dot(to_base, to_base)));
    let inside = u > 0.0 && corner.x * wide + corner.y * long < 0.0;
    return select(nearest, -nearest, inside);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The quad's own space in table units, x along the chord and y across it.
    // The mesh is a `Rectangle` laid flat and yawed, so `uv.y` runs the
    // opposite way to the local axis and is turned round here rather than in
    // the renderer, where it would be a sign nobody could check.
    let p = vec2<f32>(
        (in.uv.x - 0.5) * params.box_size.x,
        (0.5 - in.uv.y) * params.box_size.y,
    );

    // Nearest point on the curve, and where along it that was.
    let nearest = nearest_on_curve(p);
    let d = nearest.x;
    let t = nearest.y;

    // The head is a triangle laid on the curve: as wide as `head_width` where
    // it starts and closing to nothing at the tip. Widening abruptly is what
    // makes it read as a head rather than as a shaft that got fat — an arrow
    // drawn with a smooth taper is a brush stroke. The shaft ends inside it,
    // so the tip is the head's and a point.
    let base = 1.0 - params.head_frac;
    let pace = length(vec2<f32>(params.chord, 4.0 * params.bulge));
    let past = (t - base) * pace;
    let shaft = length(vec2<f32>(max(past, 0.0), d)) - params.width;
    let out = min(shaft, off_the_head(past, d, params.head_frac * pace));

    let aa = max(fwidth(d), 1e-5);
    let coverage = clamp(0.5 - out / aa, 0.0, 1.0);
    let halo = exp(-max(out, 0.0) / max(params.width * 1.8, aa)) * 0.26;
    // Nothing, which the blend leaves as it was: a `discard` would cost a
    // phone more than the pixel.
    if coverage + halo < 0.015 {
        return vec4<f32>(0.0);
    }

    // The current, and it stops at the head. A dashed arrowhead is a broken
    // arrowhead: the head is the part that says which way this is read, so it
    // is the one part that is never allowed to be half there.
    let in_head = clamp(0.5 + past / aa, 0.0, 1.0);
    let phase = fract(t * params.dashes - globals.time * params.motion * params.speed);
    let dash = smoothstep(0.0, 0.18, phase) - smoothstep(0.62, 0.92, phase);
    let lit = mix(mix(0.45, 1.0, dash), 1.0, in_head);

    // The hot middle: half the shaft's width, and in the head what lies well
    // in from its outline, so that it closes towards the tip with it and the
    // head keeps the arrow's colour.
    let core = mix(
        1.0 - smoothstep(0.0, params.width * 0.55, d),
        smoothstep(params.width * 0.5, params.head_width * 0.75, -out),
        in_head,
    );
    let ink = mix(params.color.rgb, vec3<f32>(1.0, 0.91, 0.72), core * 0.55);
    return vec4<f32>(ink, params.color.a * (lit * coverage + halo * (1.0 - coverage)));
}
