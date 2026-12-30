// One seat's ground: a rounded rectangle with three lanes on it, the seat's
// own colour round its edge, and a light running that edge while it is that
// seat's turn.
//
// It was a 512 × 256 RGBA image stretched over a mat about thirteen units
// wide. At this camera a card is roughly 114 physical pixels, so the mat
// wanted some two thousand texels and had five hundred — every edge on it,
// the rim included, was a soft ramp four or five pixels across. That is what
// "the battlefield lines are unsharp" was, and no amount of filtering fixes
// it: a stretched image has no idea how large it is being drawn.
//
// A distance field does. `fwidth` gives an edge exactly one pixel wide at any
// size and any camera distance, the corner radius is a length in table units
// rather than a fraction of an image, and the seat whose turn it is gets a
// light travelling round its rim — which a baked texture could not have had
// at all without a second image per frame.
//
// `baylee_client_core::tabletop::seat_mat` is the base-layout reference:
// only the rim carries seat colour, and seams sit between the same lanes.
// The shader adds recessed tooling and the tray's shade (`TRAY_*`), which
// darkens the cloth under the field, and resolves grain to the pixel
// footprint.
// `table::camera_tests` checks the shared `tabletop::MAT_*` constants.
//
// # The browser's budget
//
// Uniforms only, no textures, no loops — the WebGL2 envelope, kept although
// the browser build renders through WebGPU now. See `cardmat`'s header.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;
import baylee_client_table::shaders::card_common::{varnish, rank_corner};

struct MatParams {
    /// The seat's colour, and `w` how brightly the mat is drawn at all — the
    /// `Mood` in one number, from `zone_brightness`.
    accent: vec4<f32>,
    /// The mat's world size, so every length below is in table units.
    size: vec2<f32>,
    /// The corner radius, in table units: `tabletop::MAT_CORNER`.
    corner: f32,
    /// How far in from the edge the coloured rim runs: `tabletop::MAT_RIM`.
    rim: f32,
    /// 1 while this is the seat whose turn it is, 0 otherwise.
    on_turn: f32,
    /// 1 while this is the seat the engine is waiting on an answer from.
    awaited: f32,
    /// 1 while nobody is sitting in this chair — the house is answering for a
    /// player who has gone. `board::SeatRole::Away`.
    held: f32,
    /// Ambient time multiplier. Zero keeps a stationary light and no dust.
    motion: f32,
    /// 1 when this seat's shelf is on the mat's *outer* edge, 0 when it is on
    /// the centre-facing one: `layout::LEDGE_IS_OUTER`.
    ///
    /// A seat drawn across the table has its board upside-down from here, so
    /// its shelf goes at the far end of the mat and its bar is still above
    /// its creatures on the screen somebody is looking at. The lanes do not
    /// turn round with it — where a card stands is the seat's own business —
    /// which is why this cannot be a flipped uv and has to be a flag.
    ledge_outer: f32,
    phase_offset: f32,
    fade: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: MatParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var artwork: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var art_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> decoration: vec4<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<uniform> viewport: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var engravings: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var engraving_sampler: sampler;

const TAU: f32 = 6.2831855;

/// How much of white each of the three lanes is veiled with, from the lane
/// nearest the middle of the table outwards. `tabletop::MAT_LANES`.
///
/// An alpha over the felt, and therefore linear light: the note in
/// `tabletop::seat_mat` is where the quarter these were cut to is argued.
const LANE_NEAR: f32 = 0.0135;
const LANE_MID: f32 = 0.0105;
const LANE_FAR: f32 = 0.0080;

/// The shelf at the mat's centre-facing edge that the seat's bar is written
/// on: how much white it carries. The next three constants are table units,
/// so the shelf and the row seams follow the geometry on wider duels too.
///
/// Dimmer than the quietest lane, because the ink on it is meant to be the
/// brightest thing on a seat's ground.
const LANE_LEDGE: f32 = 0.0060;
const SHELF_DEPTH: f32 = 1.55;
const BAND_MARGIN: f32 = 0.55;
const STAGE_DEPTH: f32 = 0.30;

const SEAM: f32 = 0.036;
const SEAM_W: f32 = 0.0075;

/// How much brighter the ledge's own seam is than a seam between two lanes.
/// `tabletop::MAT_LEDGE_SEAM`.
const LEDGE_SEAM: f32 = 1.5;

/// How much of white the rim carries at its brightest.
/// `tabletop::MAT_RIM_LIGHT`.
const RIM_LIGHT: f32 = 0.62;

/// How hard the rim's opacity falls off, and how hard its hue does.
/// `tabletop::MAT_RIM_FALL`, `tabletop::MAT_HUE_FALL`.
///
/// Two different exponents on purpose. Reusing the opacity's curve for the
/// colour is the tidy version and renders a washed-out rim — 1.3 is steep, so
/// the accent only approaches full strength in the last fraction of the rim,
/// where the edge is feathering it away as well. A shallower exponent spreads
/// the hue across the whole rim while the opacity keeps its own edge, and the
/// seat colours separate.
const RIM_FALL: f32 = 1.3;
const HUE_FALL: f32 = 0.55;

/// How many dashes a held chair's rim is broken into, and how far the gain
/// swings either side of 1. `tabletop::MAT_DASH_COUNT`,
/// `tabletop::MAT_DASH_DEPTH`; `tabletop::rim_dash` is this arithmetic in
/// Rust, where its mean is measured.
///
/// A whole number, so the pattern closes across the seam `atan2` leaves at
/// the mat's right-hand edge.
const DASH_COUNT: f32 = 24.0;
const DASH_DEPTH: f32 = 0.55;

/// The light that says whose turn it is: how bright it burns, how long a
/// swell takes to travel once round the mat, and how much of the rim that
/// swell covers as a fraction of the way round.
///
/// It was a short comet at 3.6 seconds a lap, and the owner's word on it was
/// that it is too fast and should read as a breath rather than a chase. So
/// there are two clocks now and they are deliberately not in step: a swell
/// that travels the rim once every eleven seconds, and a breath the whole rim
/// takes together every seven. Two periods with no common multiple worth
/// noticing means the rim never repeats a pose, which is what makes slow
/// movement read as alive rather than as a loop.
///
/// The arc is more than half the way round now. A comet is a chase and asks
/// to be followed; a swell this wide is a tide, and a player reading a card
/// never catches it happening.
const TURN_LIGHT: f32 = 0.72;
const TURN_SECONDS: f32 = 11.0;
const TURN_ARC: f32 = 0.55;
const BREATH_SECONDS: f32 = 7.0;

/// How much light the rim holds when the swell is elsewhere, and how far the
/// breath takes it down at the bottom of one.
///
/// Neither is zero, and that is the difference between a light that *travels*
/// and one that **glows**: the whole rim of the seat on turn is lit the whole
/// time, and the swell and the breath move over a light that is already
/// there. A rim that went dark between passes would be blinking.
const TURN_BASE: f32 = 0.38;
const BREATH_LOW: f32 = 0.55;

/// How far in from the edge that light is worked out: it falls off as a glow
/// does, and here less of it is left than a dark screen has a step for.
const RUNNING_REACH: f32 = 1.4;

/// The field as a shallow tray of smoked glass let into the table.
///
/// The mat was a veil of light and nothing else, so it lay on the cloth like
/// a drawing of a mat: the carved channels ran under it as bright as beside
/// it, and under a card they were the loudest thing on the board. A tray
/// takes light instead. `TRAY_SMOKE` is how much of the cloth's light the
/// glass keeps back over the whole field; `TRAY_WALL` is the shadow the
/// table's edge throws into it on the side the light comes from, `TRAY_AO`
/// the little every wall holds back, and `TRAY_REACH` how far in either
/// runs, in table units.
///
/// `TRAY_LIGHT` is where the light stands **on the screen** (up and to the
/// left, as the cloth's `CUT_LIGHT` has it), not in the mat's own space: a
/// seat across the table is drawn turned round, and its shadow must still
/// fall the way every other shadow on the board does.
const TRAY_SMOKE: f32 = 0.30;
const TRAY_WALL: f32 = 0.30;
const TRAY_AO: f32 = 0.10;
const TRAY_REACH: f32 = 0.50;
const TRAY_LIGHT: vec2<f32> = vec2<f32>(-0.5, -0.866);

// Brushed champagne in the frame, not in the playing lanes. Linear colour.
const FRAME_INK: vec3<f32> = vec3<f32>(0.31, 0.245, 0.15);

/// A rounded rectangle's signed distance: negative inside, positive outside.
fn mat_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

/// How far round the mat a point of it lies, 0 to 1.
fn turn_at(p: vec2<f32>, half: vec2<f32>) -> f32 {
    return atan2(p.y * half.x, p.x * half.y) / TAU + 0.5;
}

// One soft light per patch of cloth. A mote fades before reaching the
// edge of its cell and the next one starts elsewhere. No texture read or
// particle entity; a printed mat supplies the colour at this very pixel.
fn drifting_light(p: vec2<f32>, inset: f32, pixel: f32, time: f32) -> f32 {
    if params.motion <= 0.0 || inset < 0.18 || pixel > 0.067 {
        return 0.0;
    }
    let cell = p * vec2<f32>(0.62, 0.51) + params.accent.rg;
    let hash = fract(floor(cell).xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    let key = hash + vec3<f32>(dot(hash, hash.yzx + vec3<f32>(33.33)));
    let seed = fract((key.xx + key.yz) * key.zy);
    let phase = fract(seed.x + time * (0.084 + seed.y * 0.036));
    let direction = select(1.0, -1.0, params.ledge_outer > 0.5);
    let place = fract(cell);
    // A mote reaches a tenth of a unit, so four fifths of its cell are done
    // here, before the wind is worked out.
    let down = (place.y - 0.5 - direction * (phase - 0.5) * 0.69) * 1.96;
    if abs(down) >= 0.1 {
        return 0.0;
    }
    let wind = 0.065 * sin(phase * TAU + seed.x * TAU);
    let across = (place.x - 0.23 - seed.y * 0.54 - wind) * 1.61;
    let r2 = across * across + down * down;
    if r2 >= 0.01 {
        return 0.0;
    }
    let glow = 4.0 * phase * (1.0 - phase);
    let radius = 0.010 + seed.y * 0.012;
    let core = 1.0 - smoothstep(0.0, radius * radius + pixel * pixel, r2);
    let halo = 1.0 - smoothstep(0.0, 0.010, r2);
    return (core + 0.12 * halo * halo) * glow * glow * smoothstep(0.18, 0.46, inset)
        * (1.0 - smoothstep(0.033, 0.067, pixel)) * params.accent.w;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = globals.time * params.motion + params.phase_offset;
    let half = params.size * 0.5;
    // The mesh is a `Rectangle` and its uv runs corner to corner, so this is
    // the mat's own space in table units. Deliberately *not* the world
    // position: that would have to be un-rotated by the seat's facing first,
    // and a seat's facing is a matrix this shader is not given.
    let p = (in.uv - vec2<f32>(0.5)) * params.size;
    // The information band is outside the battlefield. Crop it before
    // constructing the rim so no outline encloses names, life or phases.
    // Lane coordinates remain unchanged: cards keep all three existing rows.
    let band = SHELF_DEPTH;
    let sign = select(1.0, -1.0, params.ledge_outer > 0.5);
    let field_half = vec2<f32>(half.x, half.y - band * 0.5);
    let field_p = p - vec2<f32>(0.0, band * sign * 0.5);
    let d = mat_round_box(field_p, field_half, min(params.corner, min(field_half.x, field_half.y)));

    // One pixel of edge, whatever the mat's size and wherever the camera is.
    let aa = max(fwidth(d), 1e-5);
    let footprint = fwidth(p);
    let slope = vec2<f32>(dpdx(d), dpdy(d));
    let coverage = clamp(0.5 - d / aa, 0.0, 1.0);
    // Nothing, which the blend leaves as it was, and not a `discard`: a phone
    // that meets one gives up drawing only what is seen.
    if coverage <= 0.0 {
        return vec4<f32>(0.0);
    }

    // The seat's ledge and three lanes, brightest at the front where the
    // creatures stand, and a hairline between them so the rows separate
    // without a border drawn round each one. `uv.y = 0` is the edge nearest
    // the middle of the table, which is the same end `seat_mat` measures
    // from.
    //
    // The lanes always run from that end outwards; only the shelf moves. So
    // the block of three starts at `first` — one border in, and one shelf
    // further when the shelf is standing at this end — while `from_shelf` is
    // the depth read from whichever end the shelf took, which answers both
    // "is this the shelf" and "how far is the fence" without a second case.
    //
    // The printed border is not a band of its own: at the shelf's end it is
    // the shelf, and past the last lane it is that lane running out to the
    // rim, which is what `LANE_FAR` being the default leaves it as.
    let v = in.uv.y * params.size.y;
    let outer = params.ledge_outer > 0.5;
    let first = select(SHELF_DEPTH, BAND_MARGIN, outer);
    let from_shelf = select(v, params.size.y - v, outer);
    let lane_depth = (params.size.y - SHELF_DEPTH - BAND_MARGIN - STAGE_DEPTH) / 3.0;
    let a = first + STAGE_DEPTH + lane_depth;
    let b = first + STAGE_DEPTH + lane_depth * 2.0;
    var lane = LANE_FAR;
    if from_shelf < SHELF_DEPTH {
        lane = LANE_LEDGE;
    } else if v < a {
        lane = LANE_NEAR;
    } else if v < b {
        lane = LANE_MID;
    }
    let to_seam = min(abs(v - a), abs(v - b));
    var seam = clamp(1.0 - to_seam / (SEAM_W * params.size.y), 0.0, 1.0) * SEAM;
    // The ledge's own boundary is a seam too, and a brighter one: it is where
    // a seat's ground stops being a place cards stand on and becomes a shelf
    // they are described on.
    // Dividers end in engraved shoulders rather than crossing the whole
    // field like spreadsheet rules. The lane boundaries do not move.
    if seam > 0.0 {
        seam *= smoothstep(0.015, 0.065, in.uv.x) * (1.0 - smoothstep(0.935, 0.985, in.uv.x));
    }

    // The rim: the one part meant to be read from across the table, since it
    // is what carries the seat's colour.
    let inset = -d;
    let falloff = clamp(1.0 - inset / max(params.rim, 1e-4), 0.0, 1.0);
    // The rim is a tenth of a unit wide, and inside it there is no power of
    // nothing to work out.
    var border = 0.0;
    var hue = 0.0;
    if falloff > 0.0 {
        border = pow(falloff, RIM_FALL);
        hue = pow(falloff, HUE_FALL);
    }

    // And the light that says whose turn it is, on the rim and nowhere else.
    // It is *added* to the rim rather than replacing it, so a seat's own
    // colour still says which seat this is while it runs.
    //
    // Three terms, and each answers a different half of "wie ein Atemfluss":
    // `swell` is the flow, a wide soft tide going round once every eleven
    // seconds; `breath` is the whole rim rising and falling together on its
    // own seven-second clock; and `TURN_BASE` is the light both of them move
    // over, which is what makes it a glow rather than a signal.
    //
    // One seat in two to eight is on turn, and no other has any of it.
    var running = 0.0;
    if params.on_turn + params.awaited > 0.0 && inset < RUNNING_REACH {
        let lead = fract(time / TURN_SECONDS);
        // A circular distance gives the swell a soft front as well as a tail:
        // no jump from zero to full light when the travelling phase wraps.
        let distance = abs(fract(turn_at(field_p, field_half) - lead + 0.5) - 0.5);
        let swell = 1.0 - smoothstep(0.0, TURN_ARC * 0.5, distance);
        let breath = mix(
            BREATH_LOW,
            1.0,
            0.5 + 0.5 * sin(time * TAU / BREATH_SECONDS)
        );
        let flow = TURN_BASE + (1.0 - TURN_BASE) * swell;
        running = exp(-inset * 7.5) * (params.on_turn * (0.58 + 0.42 * flow * breath) * 0.95
            + params.awaited * (0.30 + 0.10 * breath));
    }

    // And the mark for a chair nobody is sitting in: the rim broken into
    // dashes. A gain of mean 1, so a held chair is not a *dimmer* chair —
    // `zone_brightness` already spends the whole range 0.22..1.0 on standing,
    // and a mark that borrowed brightness would be read as one of those.
    //
    // It takes the running light down with the seat's own rim, and that is
    // deliberate twice over. It says the right thing: a held chair's turn and
    // a held chair's question are the house's, so the whole rim is
    // provisional, while the *hue* is untouched and still says which seat
    // this is. And it is the only application that survives: `value` is
    // clamped at 1, and an on-turn seat being asked runs the rim past 1
    // through its whole width, so a gain on `border` alone would flatten
    // against the clamp and draw nothing at all on exactly the chairs the
    // house most often holds.
    var dash = 1.0;
    if params.held > 0.0 {
        let around = turn_at(field_p, field_half) * DASH_COUNT * TAU;
        dash = mix(1.0, 1.0 + DASH_DEPTH * cos(around), params.held);
    }

    // Brightness scales the alpha, not the colour, which is the one thing
    // that changed meaning when the mat stopped being a white texture under a
    // tinted material. It is the reading `zone_brightness` already describes:
    // a seat that has lost fades *into* the felt, rather than drawing a dark
    // grey rim over it and staying just as visible as everyone else.
    // A recessed double frame, with short corner shoulders. This detail
    // belongs to the object, while the outer light still belongs to the seat.
    var tooling = 1.0 - smoothstep(0.010, 0.010 + aa, abs(inset - 0.14));
    if tooling > 0.0 {
        let shoulder = smoothstep(0.64, 0.87, abs(p.x) / half.x);
        tooling *= 0.12 + shoulder * 0.55;
    }
    var surface = lane * (0.86 + 0.14 * cos(p.y * 1.4));
    // The grain is a 95th of a unit: only a camera close to the mat has
    // pixels small enough for it.
    let resolved = 1.0 - smoothstep(0.2, 0.6, max(footprint.x, footprint.y) * 95.0);
    if resolved > 0.0 {
        let grain = fract(sin(dot(floor(p * 95.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
        surface += (grain - 0.5) * 0.002 * resolved;
    }
    let value = (surface + seam + (border * RIM_LIGHT + running) * dash + tooling * 0.085)
        * params.accent.w;
    var ink = mix(vec3<f32>(1.0), params.accent.rgb, hue);
    if running > 0.0 {
        let signal = mix(params.accent.rgb, vec3<f32>(0.25, 0.72, 0.82), params.awaited * 0.20);
        ink = mix(ink, signal, clamp(running * 12.0, 0.0, 1.0));
    }
    let design = vec4<f32>(bitcast<f32>(decoration.y), bitcast<f32>(decoration.z), 0.0, bitcast<f32>(decoration.w));
    let ranked = rank_corner(engravings, engraving_sampler, (field_half - abs(field_p)) / min(1.65, field_half.y * 0.62), design, time);
    let colour = mix(mix(ink, FRAME_INK, tooling * 0.5), ranked.rgb, ranked.a);
    // The tray's shade lies under the mat's light: the cloth is darkened
    // first and the veil, the seams and the rim are laid over what is left,
    // which is one straight-alpha colour again once the two are folded.
    // It fades with the seat, as everything else of the mat does.
    var smoke = TRAY_SMOKE;
    if inset < TRAY_REACH {
        let wall = 1.0 - smoothstep(0.0, TRAY_REACH, inset);
        // Which way the nearest edge faces on the screen.
        let facing = dot(slope / max(length(slope), 1e-6), TRAY_LIGHT);
        smoke += wall * wall * (TRAY_AO + TRAY_WALL * max(facing, 0.0));
    }
    let shade = clamp(smoke * params.accent.w, 0.0, 0.9);
    let light = clamp(value + ranked.a * params.accent.w, 0.0, 1.0);
    let alpha = 1.0 - (1.0 - shade) * (1.0 - light);
    let dust = drifting_light(field_p, inset, max(footprint.x, footprint.y), time) * (1.0 - ranked.a);
    if decoration.x > 0u {
        let surface_uv = field_p / (field_half * 2.0) + vec2<f32>(0.5);
        let uv = viewport.xy + surface_uv * viewport.zw;
        var art = textureSampleLevel(artwork, art_sampler, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        // An authored safe rectangle can forbid a full crop. Extend only
        // the exposed edges with a softer, darker cover of this same frame.
        // Both projections use one uniform scale in the seat's own plane.
        let overflow = max(-viewport.xy, viewport.xy + viewport.zw - vec2<f32>(1.0));
        if max(overflow.x, overflow.y) > 0.00001 {
            let edge = min(uv, vec2<f32>(1.0) - uv);
            let weight = min(select(1.0, smoothstep(0.0, 0.05, edge.x), overflow.x > 0.00001),
                             select(1.0, smoothstep(0.0, 0.05, edge.y), overflow.y > 0.00001));
            if weight < 1.0 {
                let span = viewport.zw / max(viewport.z, viewport.w);
                let pos = vec2<f32>(0.5) + (surface_uv - vec2<f32>(0.5)) * span;
                let step_uv = vec2<f32>(4.0) / vec2<f32>(textureDimensions(artwork));
                let soft = textureSampleLevel(artwork, art_sampler, pos - step_uv, 0.0)
                    + textureSampleLevel(artwork, art_sampler, pos + step_uv, 0.0)
                    + textureSampleLevel(artwork, art_sampler, pos + step_uv * vec2<f32>(1.0, -1.0), 0.0)
                    + textureSampleLevel(artwork, art_sampler, pos + step_uv * vec2<f32>(-1.0, 1.0), 0.0);
                art = mix(soft * vec4<f32>(0.14, 0.14, 0.14, 0.25), art, weight);
            }
        }
        let pigment = varnish(art.rgb, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), time, decoration.x - 1u);
        let paint = 0.86 * art.a * sqrt(params.accent.w) * (1.0 - params.fade);
        let opacity = alpha + (1.0 - alpha) * paint;
        // Warm fireflies on amber prints, cool crystals on blue prints.
        let tint = mix(vec3<f32>(0.46, 0.84, 1.0), vec3<f32>(1.0, 0.68, 0.24), smoothstep(-0.08, 0.08, pigment.r - pigment.b));
        let rgb = colour * light + (1.0 - alpha) * paint * (pigment + dust * tint * 0.43);
        return vec4<f32>(rgb / max(opacity, 1e-4), opacity * coverage);
    }
    let sparkle = dust * 0.20;
    let lit_alpha = alpha + (1.0 - alpha) * sparkle;
    let fleck = mix(params.accent.rgb, vec3<f32>(1.0, 0.85, 0.61), 0.68);
    return vec4<f32>((colour * light + sparkle * fleck) / max(lit_alpha, 1e-4), lit_alpha * coverage);
}
