// The table the game is played on: midnight mineral cloth inside a machined
// bronze rail, with engraved inlays and a shadowed apron below it.
//
// No picture of the cloth. The slab is about thirty-five units across and a
// card is roughly 114 physical pixels at this camera, so a sharp one would
// want some four thousand texels, and arithmetic has no resolution. What the
// shader reads are tables of numbers, each of them something it would work
// out again for every pixel of every frame otherwise: the slow fields and the
// cut of the channels, which stand still for as long as the table keeps its
// shape (`baylee_client_core::feltwarp` and `feltcut`, worked out beside the
// frame), the points the parts of a vein cell are near (`feltveins`), and one
// tiling picture of noise for all that flows (`tilenoise`). Until the first
// two have arrived the table is drawn without them, from the same formulas.
//
// `baylee_client_core::tabletop::felt` remains the base-cloth reference. The
// shader adds the machined frame and its light; the CPU bounds the cloth's
// texture and brightness. `table::camera_tests` checks the shared palette.
//
// # What is drawn where
//
// One rounded-rectangle field decides all of it. The mesh is already cut to
// that shape, so the boundary here is not a cut-out: it is where the felt
// stops and the rail begins, one rail width inside the mesh's own edge. The
// wall of the slab is the same material, told apart by its normal — the top
// face points up and nothing else does.
//
// The phase lamp that used to run down a channel of resin runs round the
// **rail** instead. It says the same thing it always did — where in the turn
// the game is, entering at the active seat's own shore — and it says it on
// the one part of the table no card ever lies on.
//
// # What it runs on
//
// Desktop, browser (WebGPU) and phones take this one source. `globals.time`
// comes from the view bind group, so the rail runs without the CPU touching a
// material asset per frame. A dressing is a pipeline of its own, so none pays
// for another's work, and effects `Low` (`params.flat`) is the cheap table.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import baylee_client_table::shaders::colour::to_linear;
import baylee_client_table::shaders::noise::{hash_cell, vnoise};
import baylee_client_table::shaders::tile_noise::tile_vnoise;

struct FeltParams {
    /// The phase lamp: `rgb` its colour, `a` how much of it there is.
    wash: vec4<f32>,
    /// Where the light enters the rail — `xy` a point on the active seat's
    /// own edge in table space, `zw` the direction it travels from there.
    source: vec4<f32>,
    /// The light the room is in: `rgb` a multiplier on the table's own
    /// colour, `a` how much of it arrives. `tabletop`'s colours are the
    /// cloth at `a = 0`.
    ///
    /// It reaches the felt, the rail and the apron and stops at the phase
    /// lamp, which is a light the *table* emits and carries a meaning of its
    /// own — a wash that went blue after sunset would be saying something
    /// about the turn that was not true.
    ambient: vec4<f32>,
    /// How hard the first four flames of the firewheel burn, 0 to 1: white,
    /// blue, black, red. `baylee_client_core::firewheel` is normative.
    flames: vec4<f32>,
    /// `x` green's strength; `yz` **screen-up in table space**, the one
    /// direction every flame rises along; `w` spare.
    ///
    /// Screen-up is a uniform and not a per-flame radial direction, which is
    /// the difference between five candles seen from one chair and a sun
    /// glyph. It is the local seat's own inward direction, so it stays right
    /// at four seats and at eight.
    flames_tail: vec4<f32>,
    /// The slab's world size, which is what turns a world position into a
    /// point in the fields below.
    span: vec2<f32>,
    /// The corner radius the mesh was cut with, so the rail follows the same
    /// racetrack the timber does.
    corner: f32,
    /// How wide the padded rail runs, in table units.
    rail: f32,
    /// The clock the lamp runs on: 1 normally, 0 for reduce-motion.
    motion: f32,
    /// How hard the lamp burns at full energy. Above 1 on purpose, so combat
    /// blooms and the cards — which are unlit — do not.
    gain: f32,
    /// How thick the slab is, so the apron can be shaded down its height.
    thickness: f32,
    /// How many seats stand on the dial (0 to 8).
    seats: f32,
    /// 1 where the channels are drawn from straight above and without their
    /// caustics (effects `Low`); 0 is the carved table.
    flat: f32,
    pattern: vec4<f32>,
    /// The texel offset of each cellular field's parts in `vein_points`:
    /// trunk in `xy`, capillary in `zw`.
    veins: vec4<f32>,
    /// The two hands, as table-space vectors (`baylee_client_core::dial`):
    /// the turn hand in `xy`, the priority hand in `zw`.
    hands: vec4<f32>,
    /// `x` the priority hand's length (0 retracted, 1 whole), `y` whether it
    /// points at me, `z` when the turn hand arrived, `w` when the priority
    /// hand did — on `globals.time`'s clock.
    dial: vec4<f32>,
    /// `x` when the hub last pulsed, `y` which light (1 ivory, 2 teal, 0
    /// none), `z` the dial's scale (`baylee_client_core::dial::scale_for`;
    /// 0 reads as 1).
    pulse: vec4<f32>,
    /// Each seat's jewel direction, two per vector: `xy` then `zw`.
    jewels: array<vec4<f32>, 4>,
    /// Each seat's jewel colour (display-referred) in `rgb`; `a` 1 for a seat
    /// at the table, 0.4 for one that has left, plus 2 while it is choosing
    /// its opening hand (the mulligan arc).
    tints: array<vec4<f32>, 8>,
    /// A team's colour round the jewel, `a` 1 where the seat has a team.
    teams: array<vec4<f32>, 8>,
    /// The tear (DESIGN-v8, the owner's of 07.10.2026; `table::pieces`):
    /// `w` what this is — 0 the whole slab, 1 a piece of the tearing table,
    /// 2 the void under it, 3 the dial lifted off it; `x` how far the veins
    /// spill out of the cut (0 to 1), `y` the jagged line's seed, `z` the
    /// weld seam's heat (0 to 1). The whole slab holds zero: `w` is the gate
    /// every bit of this work stands behind.
    rift: vec4<f32>,
    /// Where the baked slow fields lie (`baylee_client_core::feltwarp`):
    /// `xy` the table point at the grid's top-left corner, `zw` one over its
    /// size. All zero until the grid has been computed for this cut, and
    /// then the fields are worked out here instead.
    warp: vec4<f32>,
    /// Where each hand pointed a moment ago in its sweep (`Hand::trail`):
    /// the turn hand's in `xy`, the priority hand's in `zw`; the hand's own
    /// direction (or zero) when it is still, and then no trail is drawn.
    trail: vec4<f32>,
    /// Shared table theme uniform (`ActiveTableTheme` / `TableTheme::to_uniform`).
    /// `0` = Standard, `1` = Advent, `2` = Ranked (`z` = tier `0..=11`),
    /// `3` = Adventure (`z` = town, forest or vault).
    theme: vec4<f32>,
    world: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: FeltParams;

/// Which dressing this pipeline draws (`FeltMaterial::specialize`), the same
/// number as `params.theme.x`. A constant and not that uniform: a table wears
/// one dressing for a whole game, and what the other three would need made
/// every pixel of it a tenth dearer.
const THEME: u32 = constants::TABLE_THEME;
const ADVENT: u32 = 1u;
const RANKED: u32 = 2u;
const ADVENTURE: u32 = 3u;
const PLANE: u32 = 4u;

@group(constants::MATERIAL_BIND_GROUP) @binding(7) var plane_still: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var glass_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var prior_still: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var film_y: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(11) var film_u: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(12) var film_v: texture_2d<f32>;

// The same limited-range BT.709 frames as the vista, or an sRGB texture
// where the decoder supplied a complete picture.
fn film_at(uv: vec2<f32>) -> vec3<f32> {
    let frame = textureSampleLevel(film_y, glass_sampler, uv, 0.0);
    if params.world.z > 0.5 {
        return frame.rgb;
    }
    let y = (frame.r - 16.0 / 255.0) * (255.0 / 219.0);
    let u = (textureSampleLevel(film_u, glass_sampler, uv, 0.0).r - 128.0 / 255.0) * (255.0 / 224.0);
    let v = (textureSampleLevel(film_v, glass_sampler, uv, 0.0).r - 128.0 / 255.0) * (255.0 / 224.0);
    return to_linear(saturate(vec3<f32>(y + 1.5748*v, y - 0.18733*u - 0.46812*v, y + 1.8556*u)));
}

// A single cover scale keeps the artist's horizon under the pivot through
// every arrangement. The picture stays on the slab through camera moves.
fn world_at(table: vec2<f32>) -> vec3<f32> {
    let size = vec2<f32>(16.0, 9.0) * max(params.span.x / 16.0, params.span.y / 9.0);
    let uv = vec2<f32>(0.5) + table * vec2<f32>(1.0, -1.0) / size;
    let off_axis = abs(uv.y - 0.5);
    var paint = textureSampleLevel(plane_still, glass_sampler, uv, 0.0).rgb;
    if params.world.x < 1.0 {
        let radius = length(table) / length(params.span * 0.5);
        let front = params.world.x * 1.14 - 0.07 - radius;
        let old = textureSampleLevel(prior_still, glass_sampler, uv, 0.0).rgb;
        paint = mix(old, paint, smoothstep(-0.035, 0.035, front));
        let edge = 1.0 - smoothstep(0.0, 0.032, abs(front));
        paint += vec3<f32>(0.28, 0.72, 0.95) * edge * edge;
    } else if params.world.y > 0.0 {
        // Fields of Summer has wind in the two quiet thirds.
        let mute = params.world.w * smoothstep(0.095, 0.16667, off_axis);
        paint = mix(paint, film_at(uv), params.world.y * (1.0 - mute));
    }
    let lane = smoothstep(0.055, 0.17, off_axis);
    // A soft shoulder in linear light. For light L the result A*L/(1+B*L)
    // has a positive slope even at white. A single gain preserves the
    // colour ratios and adds no light to black.
    let light = dot(paint, vec3<f32>(0.2126, 0.7152, 0.0722));
    let exposure = mix(0.94, 0.39, lane);
    let shoulder = mix(0.52, 0.77, lane);
    return paint * (exposure / (1.0 + shoulder * light));
}

// The molten seam's colours, display-referred: emitted, never lit — white
// hot at contact, through orange, to a dark red that goes out.
const SEAM_HOT: vec3<f32> = vec3<f32>(1.0, 0.78, 0.42);
const SEAM_ORANGE: vec3<f32> = vec3<f32>(1.0, 0.42, 0.08);
const SEAM_DARK: vec3<f32> = vec3<f32>(0.28, 0.035, 0.01);
// The cut's cross-section: the glass layer on top, the body under it, and
// the veins cut through it as coloured streaks.
const CUT_GLASS: vec3<f32> = vec3<f32>(0.16, 0.22, 0.25);
const CUT_BODY: vec3<f32> = vec3<f32>(0.026, 0.028, 0.032);
const CUT_RIM: vec3<f32> = vec3<f32>(0.62, 0.70, 0.72);
const STREAK_LAVA: vec3<f32> = vec3<f32>(0.55, 0.15, 0.03);
const STREAK_WATER: vec3<f32> = vec3<f32>(0.08, 0.27, 0.34);
// The two rivers as they run out of the cut: lava from white-hot to a dark
// glow, water translucent with a bright rim.
const LAVA_HOT: vec3<f32> = vec3<f32>(1.0, 0.66, 0.20);
const LAVA_COOL: vec3<f32> = vec3<f32>(0.42, 0.05, 0.02);
const WATER: vec3<f32> = vec3<f32>(0.16, 0.48, 0.60);
const WATER_RIM: vec3<f32> = vec3<f32>(0.70, 0.90, 0.95);
// The void under a tearing table.
const VOID_DEEP: vec3<f32> = vec3<f32>(0.006, 0.008, 0.012);
const VOID_MIST: vec3<f32> = vec3<f32>(0.030, 0.040, 0.052);
// The falling ribbons: one to a cell this wide along the cut, this wide at
// the top edge (each side of its middle), table units.
const RIBBON_CELL: f32 = 0.7;
const RIBBON_WIDTH: f32 = 0.15;
// How far below the slab the drips may hang, in slab thicknesses
// (`table::pieces::DRIP_DEPTH`).
const DRIP_DEPTH: f32 = 1.6;
// The floating dial's radius (`table::pieces::DIAL_R`): a piece of the
// tearing table draws the dial's empty bed inside it.
const DIAL_R: f32 = 1.6;

/// A ribbon of a cut river falling from the cut's top edge at `x`, `down`
/// slab thicknesses below it: `x` its strength (0 outside it, 1 at its
/// core), `y` how near its edge it is (1 at the rim, for water's bright
/// edge), `z` the share of lava in it, `w` how far along its fall.
///
/// The ribbons stand along the cut one to a cell of `RIBBON_CELL`, each at
/// its own place in its cell, and a ribbon runs only where the river it
/// would carry is cut at its place: so it is one colour from top to tip,
/// and the streams are as many as the veins the tear crosses, no more. A
/// ribbon falls as long as the spill has run (`rift.x`), thins as a falling
/// stream does — fast under the edge, slowly after, as it speeds up — and
/// breaks into drops at its tip.
fn ribbon(x: f32, down: f32, t: f32) -> vec4<f32> {
    let total = 1.0 + DRIP_DEPTH;
    if (params.rift.x <= 0.0) {
        return vec4<f32>(0.0);
    }
    let cell = floor(x / RIBBON_CELL);
    let key = vec2<i32>(i32(cell), i32(params.rift.y * 7.0));
    let place = hash_cell(key);
    let centre = (cell + 0.25 + 0.5 * place) * RIBBON_CELL;
    let width = RIBBON_WIDTH / sqrt(1.0 + 1.5 * max(down, 0.0));
    let off = abs(x - centre);
    if (off > width) {
        return vec4<f32>(0.0);
    }
    // Each ribbon reaches its own length, all of it only at full spill.
    let reach = params.rift.x * total * (0.5 + 0.5 * hash_cell(key + vec2<i32>(0, 1)));
    if (down > reach) {
        return vec4<f32>(0.0);
    }
    let edge = veins_at(vec2<f32>(centre, tear_line(centre, params.rift.y)));
    if (max(edge.water, edge.lava) < 0.55) {
        return vec4<f32>(0.0);
    }
    let lava_share = clamp(edge.lava / max(edge.lava + edge.water, 1e-3), 0.0, 1.0);
    let core = 1.0 - smoothstep(width * 0.55, width, off);
    let flow = sqrt(max(down, 0.0)) * 3.2 - t * 1.7;
    // Drops: near the tip the ribbon breaks into beads that fall with it.
    let tip = smoothstep(reach * 0.6, reach, down);
    let beads = smoothstep(0.35, 0.5, fract(flow * 1.4 + place * 3.0));
    let strength = core * mix(1.0, beads, tip);
    let rim = smoothstep(width * 0.35, width * 0.8, off);
    return vec4<f32>(strength, rim, lava_share, down / max(reach, 1e-3));
}

/// The colour of a falling ribbon, in linear light.
fn liquid(r: vec4<f32>, x: f32, down: f32, t: f32) -> vec3<f32> {
    let flow = sqrt(max(down, 0.0)) * 3.2 - t * 1.7;
    let pulse = 0.60
        + 0.25 * noise_at(vec2<f32>(x * 7.0, flow * 4.0))
        + 0.15 * noise_at(vec2<f32>(x * 13.5 - flow * 2.3, flow * 7.8 + x * 4.1));
    // Lava cools as it falls: white-hot at the cut, a dark glow at the tip.
    let lava = to_linear(mix(LAVA_HOT, LAVA_COOL, smoothstep(0.0, 1.0, r.w))) * (0.75 + 0.52 * pulse);
    // Water is seen through: dim in its body, bright at its rim.
    let water = to_linear(WATER) * (0.45 + 0.32 * pulse) + to_linear(WATER_RIM) * r.y * 0.58;
    return mix(water, lava, step(0.5, r.z));
}

/// A piece's cut face (`table::pieces::geometry`): `u` (2 to 3) across the
/// table, `v` 0 at the top, 1 at the slab's bottom, past 1 the drips. A
/// solid wall: the glass layer on top with a bright edge, the dark body
/// under it with the veins cut through it as coloured streaks, and over it
/// and on below it, while the table is open, the cut rivers falling.
fn cut_face(uv: vec2<f32>) -> vec4<f32> {
    let t = globals.time * params.motion;
    let x = (uv.x - 2.5) * params.span.x;
    let line = tear_line(x, params.rift.y);
    let v = uv.y;
    let fall = ribbon(x, v, t);
    if (v <= 1.0) {
        // The veins run on into the body below the cut: the field read on
        // into the table across the line, as deep as the face goes.
        let deep = veins_at(vec2<f32>(x, line + v * 1.6));
        let glass = 1.0 - smoothstep(0.13, 0.17, v);
        var lit = under_sky(to_linear(mix(CUT_BODY, CUT_GLASS, glass)));
        // The glass is a little translucent: the veins under it show
        // through, dimmed.
        lit += to_linear(STREAK_LAVA) * deep.lava * glass * 0.35;
        lit += to_linear(STREAK_WATER) * deep.water * glass * 0.35;
        // Its polished top edge catches the light.
        lit += to_linear(CUT_RIM) * (1.0 - smoothstep(0.0, 0.035, v)) * 0.55;
        let body = 1.0 - glass;
        lit = mix(lit, to_linear(STREAK_LAVA), deep.lava * body * 0.85);
        lit = mix(lit, to_linear(STREAK_WATER), deep.water * body * 0.75);
        if (fall.x > 0.0) {
            let liquid_at = liquid(fall, x, v, t);
            // Water lets the wall show through; lava does not.
            let cover = mix(0.6, 0.95, step(0.5, fall.z));
            lit = mix(lit, liquid_at, clamp(fall.x, 0.0, 1.0) * cover);
        }
        return vec4<f32>(lit, 1.0);
    }
    if (fall.x < 0.5) {
        discard;
    }
    return vec4<f32>(liquid(fall, x, v, t), 1.0);
}

/// A piece's share of the rim's wall (`table::pieces::geometry`): `u` (4 to
/// 5) across the table, `v` how far down. Shaded as the slab's apron is,
/// from the mesh rather than from the world: a piece lifted or sunk is the
/// same wall.
fn piece_wall(uv: vec2<f32>, normal: vec3<f32>) -> vec4<f32> {
    let x = (uv.x - 4.5) * params.span.x;
    // Table space's `y` of the wall: its side of the table, from its normal
    // (`to_world` is `(x, height, -y)`).
    let table = vec2<f32>(x, clamp(-normal.z, -1.0, 1.0) * params.span.y * 0.5);
    let faces = clamp(normal.z * 0.5 + 0.5, 0.0, 1.0);
    return vec4<f32>(apron_lit(table, clamp(uv.y, 0.0, 1.0), faces), 1.0);
}

/// The weld seam on my piece (`table::pieces::geometry`): `u` (6 to 7)
/// along the line, `v` across it. A thin line on the jag, emitted: white-hot
/// as the pieces meet, cooling through orange and dark red to nothing
/// (`rift.z`), and nothing at all while it is cold.
fn seam_strip(uv: vec2<f32>) -> vec4<f32> {
    let heat = clamp(params.rift.z, 0.0, 1.0);
    let across = abs(uv.y * 2.0 - 1.0);
    let core = 1.0 - smoothstep(0.15, 1.0, across);
    if (heat * core < 0.03) {
        discard;
    }
    var colour = mix(SEAM_DARK, SEAM_ORANGE, smoothstep(0.0, 0.55, heat));
    colour = mix(colour, SEAM_HOT, smoothstep(0.7, 1.0, heat) * core);
    return vec4<f32>(to_linear(colour) * (0.5 + heat), 1.0);
}

/// The void under a tearing table (`table::pieces::geometry::void_mesh`):
/// dark, a slow mist drifting in it, and under the open cut the glow of the
/// lava spilling into it (`rift.x`). Not lit by the room: it is where no
/// light reaches.
fn void_floor(uv: vec2<f32>) -> vec4<f32> {
    let t = globals.time * params.motion;
    let table = vec2<f32>((uv.x - 0.5) * params.span.x, (0.5 - uv.y) * params.span.y);
    let mist = fbm_rot(table * 0.3 + vec2<f32>(t * 0.04, -t * 0.03), 4);
    var lit = to_linear(mix(VOID_DEEP, VOID_MIST, smoothstep(0.35, 0.75, mist)));
    let off = abs(table.y - tear_line(table.x, params.rift.y));
    let embers = 0.6 + 0.4 * noise_at(table * 1.4 + vec2<f32>(0.0, t * 0.5));
    lit += to_linear(SEAM_ORANGE) * exp(-off * 0.8) * params.rift.x * embers * 0.06;
    return vec4<f32>(lit, 1.0);
}

/// For every part of every vein cell the points it is near
/// (`baylee_client_core::feltveins`, which computes them once per cut with
/// this file's own `vnoise`). Read with `textureLoad`, never filtered.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var vein_points: texture_2d<u32>;

// The baize, and the rail around it. Display-referred, like every colour this
// project writes down, and therefore run through `to_linear` before use.
//
// That conversion is not a detail: an earlier version of this table added its
// numbers straight into a linear render target, and a surface meant to sit at
// 0.22 measured 0.45 on screen.
const FELT_DEEP: vec3<f32> = vec3<f32>(0.043, 0.072, 0.080);
const FELT_CLOTH: vec3<f32> = vec3<f32>(0.120, 0.188, 0.204);
const FELT_WORN: vec3<f32> = vec3<f32>(0.165, 0.245, 0.258);
const RAIL_HIDE: vec3<f32> = vec3<f32>(0.100, 0.084, 0.064);
const RAIL_LIP: vec3<f32> = vec3<f32>(0.300, 0.244, 0.157);
const APRON: vec3<f32> = vec3<f32>(0.040, 0.035, 0.029);

// Fixed locations, not cycling hues: these are ornament, never priority.
const INLAY_WHITE: vec3<f32> = vec3<f32>(0.94, 0.91, 0.80);
const INLAY_BLUE: vec3<f32> = vec3<f32>(0.29, 0.55, 0.83);
const INLAY_BLACK: vec3<f32> = vec3<f32>(0.30, 0.27, 0.34);
const INLAY_RED: vec3<f32> = vec3<f32>(0.83, 0.36, 0.28);
const INLAY_GREEN: vec3<f32> = vec3<f32>(0.36, 0.66, 0.42);
const ENGRAVING: vec3<f32> = vec3<f32>(0.52, 0.44, 0.31);
/// Worn gold, for the firewheel's two rings.
const GILT: vec3<f32> = vec3<f32>(0.62, 0.50, 0.26);
/// The turn hand: ivory, v6's *am Zug*.
const IVORY: vec3<f32> = vec3<f32>(0.95, 0.91, 0.80);
/// The priority hand: teal, v6's *wartet* (`palette::ACCENT`).
const TEAL: vec3<f32> = vec3<f32>(0.33, 0.75, 0.71);
/// The dial (`baylee_client_core::dial`): compass, hub plate, stones' band.
const COMPASS_R: f32 = 1.30;
const HUB_R: f32 = 0.64;
const STONE_R: f32 = 0.875;
const STONE_SCALE: f32 = 0.80;
const TURN_TIP: f32 = 1.22;
const PRIO_TIP: f32 = 1.08;
const OUTLINE: f32 = 0.018;
/// The face's rim and the chapter band inside it, the jewels' radius, the
/// turn hand's counterweight and the priority spark's orbit (dial-v2;
/// `baylee_client_core::dial::DIAL_OUTER` is the rim).
const BEZEL_R: f32 = 1.40;
const BAND_IN: f32 = 1.19;
const JEWEL_R: f32 = 0.066;
const TAIL_END: f32 = 0.80;
const ORBIT: f32 = 0.12;

const TAU: f32 = 6.2831855;

/// The table under whatever sky is behind it.
///
/// A multiply, not a mix towards a colour: light is what a surface reflects,
/// so a warm sky over green cloth has to be able to lift the red end without
/// touching the green, and a mix would drag every channel towards the light's
/// own hue and turn the baize grey at both ends of the day.
fn under_sky(linear: vec3<f32>) -> vec3<f32> {
    return mix(linear, linear * params.ambient.rgb, params.ambient.a);
}

/// The lamp over the table: how far its pool reaches as a fraction of the
/// slab's half-span, and how much light is left outside it.
///
/// A card room is lit from over the table and nowhere else, and this is the
/// whole of that. It **darkens the ends** rather than brightening the middle,
/// which is the only way to have it at all here: the cloth is already as
/// bright as it is allowed to be (`the_felt_is_dark_enough_to_read_cards_
/// against` bounds it from both sides), so a lamp that lifted the centre
/// would be a table competing with the cards on it. Falling away at the edges
/// costs nothing and says the same thing.
///
/// Like [`under_sky`] it is a multiply on the table's own colour, and for the
/// same reason: there is no light in this scene and there cannot be one,
/// because scene lighting on card art makes colour identity unreadable. The
/// table carries its own lamp; the cards standing on it do not.
const SPOT_REACH: f32 = 0.95;
const SPOT_FLOOR: f32 = 0.62;

/// The same surface under the lamp hanging over the table.
///
/// Elliptical rather than round — the slab is a good deal wider than it is
/// deep, and a circular pool on it puts the near and far seats in the light
/// while the two at the ends sit in the dark.
fn under_lamp(linear: vec3<f32>, table: vec2<f32>) -> vec3<f32> {
    let reach = max(params.span * 0.5 * SPOT_REACH, vec2<f32>(1e-3));
    let r = length(table / reach);
    return linear * mix(1.0, SPOT_FLOOR, smoothstep(0.0, 1.0, r));
}

/// Threads per table unit. A card is one unit wide, so this is how many
/// threads cross a card. Fine enough to read as cloth rather than a checker
/// grid; the pixel footprint fades it away before it can alias.
const WEAVE: f32 = 11.0;

/// How far in from the cloth's edge the crest of the roll catches the light,
/// in table units, and how much of a lift it gets there.
///
/// This is the table turned inside out, and the inversion is the point. The
/// cloth used to fall into `FELT_DEEP` over 1.8 units as it reached the rail,
/// which is a *well*: the surface reads as sunk below the frame around it,
/// like a snooker table or a tray. An altar is the other way round — the top
/// is the highest thing there is and its edge is rounded over and away, so
/// the light sits **on** the boundary rather than dying at it. There is no
/// light in this scene to do that, so it is painted, which is the same
/// argument the cards' contact shadows make.
const ROLL: f32 = 0.9;
const ROLL_LIGHT: f32 = 0.030;

/// The light left in the rail when no step is calling for any.
const RESTING: f32 = 0.010;

/// What colour that resting light is — and it is deliberately *not* the
/// step's. The lamp is what says which step it is, and at rest there is
/// barely a lamp, so at rest the leather is lit by little more than the room.
const RAIL_LIGHT: vec3<f32> = vec3<f32>(0.90, 0.82, 0.70);

/// Turns of the travelling pulse around the whole rail, and how fast it goes.
///
/// Slow, and shallow. A player reading a card must never catch the table
/// moving out of the corner of their eye; what this is for is that a table
/// which never moves at all reads as a table that has stopped working.
const PULSE_TURNS: f32 = 3.0;
const PULSE_SPEED: f32 = 0.55;

/// The grain of what is drawn here, read off the client's one picture of
/// noise instead of hashed: `vnoise` to a 256th (`tile_noise.wesl`). What the
/// CPU works out as well, the pattern and the tear, keeps to `vnoise`.
fn noise_at(p: vec2<f32>) -> f32 {
    return tile_vnoise(noise_tile, noise_sampler, p);
}

/// Four octaves, normalised back to 0..1 so callers can centre it on a half.
fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amplitude = 0.5;
    var at = p;
    for (var i = 0; i < 4; i = i + 1) {
        sum = sum + amplitude * vnoise(at);
        at = at * 2.03;
        amplitude = amplitude * 0.5;
    }
    return sum * (1.0 / 0.9375);
}

/// `octaves` of them, up to four, rotated between scales (~36.8 deg
/// Pythagorean step, scale ~2.022) so dynamic fluid currents and molten crust
/// plates show zero grid-axis alignment. Around a half, whatever is left out.
fn fbm_rot(p: vec2<f32>, octaves: i32) -> f32 {
    var sum = 0.5;
    var amplitude = 0.5 / 0.9375;
    var at = p;
    for (var i = 0; i < octaves; i = i + 1) {
        sum = sum + amplitude * (noise_at(at) - 0.5);
        at = vec2<f32>(at.x * 1.62 - at.y * 1.21, at.x * 1.21 + at.y * 1.62) + vec2<f32>(3.17, 7.41);
        amplitude = amplitude * 0.5;
    }
    return sum;
}

/// A rounded rectangle's signed distance: negative inside, positive outside.
fn sd_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn inlay_colour(at: f32) -> vec3<f32> {
    let part = fract(at) * 5.0;
    if part < 1.0 { return INLAY_WHITE; }
    if part < 2.0 { return INLAY_BLUE; }
    if part < 3.0 { return INLAY_BLACK; }
    if part < 4.0 { return INLAY_RED; }
    return INLAY_GREEN;
}

fn hairline(distance: f32, width: f32, pixel: f32) -> f32 {
    return 1.0 - smoothstep(width, width + pixel, abs(distance));
}

// The cloth at a point of table, in display-referred colour, is `glass_at`
// below: bounded noise work, no refraction buffer and no additional
// full-screen pass.
//
// Distance to a cellular seam: half of how much farther the second nearest
// of the cells' points is than the nearest. Two scales form connected trunks
// and finer capillaries; domain warping removes the straight polygon edges.
//
// One read: a cell is parted four by four, and the texel of a part holds the
// points that are nearest or second nearest anywhere in it, at most six, in
// 255ths of a cell from the cell before (`feltveins::pack`).
fn vein_distance(p: vec2<f32>, texel_offset: vec2<f32>, last: vec2<i32>) -> f32 {
    let cell = floor(p);
    let local = p - cell;
    let part = vec2<i32>(cell * 4.0 + floor(local * 4.0) + texel_offset);
    let near = textureLoad(vein_points, clamp(part, vec2<i32>(0), last), 0);
    let shift = vec3<u32>(0u, 10u, 20u);
    let mask = vec3<u32>(1023u);
    let here = local + 1.0;
    let ax = vec3<f32>((near.xxx >> shift) & mask) * (1.0 / 255.0) - here.x;
    let ay = vec3<f32>((near.yyy >> shift) & mask) * (1.0 / 255.0) - here.y;
    let bx = vec3<f32>((near.zzz >> shift) & mask) * (1.0 / 255.0) - here.x;
    let by = vec3<f32>((near.www >> shift) & mask) * (1.0 / 255.0) - here.y;
    let a = ax * ax + ay * ay;
    let b = bx * bx + by * by;
    // The nearest is the least of all; the second is the next of the three
    // lesser ones, or the least of the three they were less than.
    let lesser = min(a, b);
    let other = max(a, b);
    let low = min(lesser.x, lesser.y);
    let high = max(lesser.x, lesser.y);
    let nearest = min(low, lesser.z);
    let second = min(
        max(low, min(high, lesser.z)),
        min(other.x, min(other.y, other.z)),
    );
    return (sqrt(second) - sqrt(nearest)) * 0.5;
}

/// How deep the channels are cut into the slab, in table units: a tenth of
/// a card's width, which is enough for a bank to be seen as a bank from a
/// player's chair and too little for a card's edge to seem to hang over one.
const CUT_DEPTH: f32 = 0.11;
/// Where a channel's flat bed ends, in channel widths from its middle line.
const CUT_BED: f32 = 0.42;
/// Where its bank meets the slab's top.
const CUT_BANK: f32 = 1.30;
/// How far from a channel's middle its light still lies on the stone.
const CUT_SPILL: f32 = CUT_BANK + 1.9;
/// How full a channel stands: the fluid's surface, as a share of the depth.
const CUT_FILL: f32 = 0.64;
/// The painted light every bank is shaded by, in (table x, table y, up):
/// from the far left, the side the sky's own light is drawn on.
const CUT_LIGHT: vec3<f32> = vec3<f32>(-0.42, 0.50, 0.757);

/// Where the channels run at a point of the slab.
struct Veins {
    /// How far the pattern's domain is moved and bent here: with
    /// `domain_step` of the point it is the domain the currents are drawn in.
    bent: vec2<f32>,
    /// How far the point is from the nearest channel's middle line, in
    /// channel widths: the bed ends at `CUT_BED`, the bank at `CUT_BANK`.
    cut: f32,
    /// Which fluid the channel carries: 0 water, 1 molten rock.
    hot: f32,
    /// The stone's own slow variation.
    silt: f32,
    /// How much water, and how much molten rock, a point shows from
    /// straight above, 0 to 1: what the tear's cut faces draw as streaks.
    water: f32,
    lava: f32,
}

/// The slow fields, baked once per cut on the CPU with this file's own
/// arithmetic (`baylee_client_core::feltwarp`): the warp's two noises in
/// `xy`, the heat in `z`, the silt in `w`.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var warp_field: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var warp_sampler: sampler;

/// How far every place of the table is from the nearest channel, baked with
/// them (`baylee_client_core::feltcut`): `Veins.cut`, at most 4, and its
/// smaller copies for a table seen from afar.
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var cut_field: texture_2d<f32>;

/// The client's one picture of noise (`tilenoise.rs`), for [`noise_at`].
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var noise_tile: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var noise_sampler: sampler;

/// Where table point `p` lies on the baked grids, 0 to 1 across them.
fn on_the_grid(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(p.x - params.warp.x, params.warp.y - p.y) * params.warp.zw;
}

/// Whether the baked grids hold place `uv`: not before they arrive, and not
/// past their edge.
fn is_baked(uv: vec2<f32>) -> bool {
    return params.warp.z > 0.0 && all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0));
}

/// The baked slow fields at table point `p`, or a negative `x` where there
/// are none.
fn baked_at(p: vec2<f32>) -> vec4<f32> {
    let uv = on_the_grid(p);
    if (!is_baked(uv)) {
        return vec4<f32>(-1.0);
    }
    // An explicit level: this is read inside branches, where implicit
    // derivatives are undefined.
    return textureSampleLevel(warp_field, warp_sampler, uv, 0.0);
}

/// A step across the table, in the pattern's own domain: turned and scaled
/// as `veins_at` turns and scales a point, without the offset or the warp.
fn domain_step(step: vec2<f32>) -> vec2<f32> {
    let angle = params.pattern.z * (6.2831853 / 256.0);
    let axis = vec2<f32>(cos(angle), sin(angle));
    return vec2<f32>(dot(step, axis), dot(step, vec2<f32>(-axis.y, axis.x)))
        * (0.85 + params.pattern.w * (0.30 / 256.0));
}

/// The channels at place `uv` of the baked grids, with the distance `cut`
/// read off them: two filtered reads, and nothing worked out
/// that stands still.
fn baked_veins(uv: vec2<f32>, cut: f32) -> Veins {
    let slow = textureSampleLevel(warp_field, warp_sampler, uv, 0.0);
    let hot = smoothstep(0.42, 0.58, slow.z);
    let bed = cut_profile(cut);
    return Veins(params.pattern.xy + slow.xy * 3.4, cut, hot, slow.w, bed * (1.0 - hot), bed * hot);
}

/// The channels at any point, worked out: for the cut faces of a tearing
/// table, and for the slab until its grids are baked.
fn veins_at(p: vec2<f32>) -> Veins {
    let straight = domain_step(p);
    let domain = straight + params.pattern.xy;
    // The warp, the heat and the silt are smooth and still: read them off
    // the baked grid where there is one, and work them out where not.
    let baked = baked_at(p);
    var warp: vec2<f32>;
    var heat: f32;
    var silt: f32;
    if (baked.x >= 0.0) {
        warp = domain + baked.xy * 3.4;
        heat = baked.z;
        silt = baked.w;
    } else {
        warp = domain + vec2<f32>(fbm(domain * 0.32), fbm(domain * 0.32 + 19.4)) * 3.4;
        heat = vnoise(warp * 0.19 + 42.0);
        silt = fbm(p * 0.34);
    }
    let last_vein = vec2<i32>(textureDimensions(vein_points)) - vec2<i32>(1);
    let trunk = vein_distance(warp * 0.28, params.veins.xy, last_vein);
    let capillary = vein_distance(warp * 0.73 + 8.3, params.veins.zw, last_vein);
    // Fine branches fade between the larger vessels instead of filling every
    // cell with equally deep cuts: away from a trunk a capillary never
    // reaches the bed, so it thins to a dry crack and then to nothing.
    let branch = min(trunk, capillary * 3.2 + 0.012 + smoothstep(0.04, 0.20, trunk) * 0.065);
    let hot = smoothstep(0.42, 0.58, heat);
    // Molten rock runs in a narrower cut than water does.
    let cut = branch * mix(21.0, 27.0, hot);
    let bed = cut_profile(cut);
    return Veins(warp - straight, cut, hot, silt, bed * (1.0 - hot), bed * hot);
}

/// How the table point and the channel distance change from one pixel to the
/// next, across the screen and down it. Taken before the fragment's first
/// return, where derivatives are still defined, and used where a channel is.
struct Pace {
    table_x: vec2<f32>,
    table_y: vec2<f32>,
    cut: vec2<f32>,
}

/// How the channel distance changes per table unit.
fn table_gradient(pace: Pace) -> vec2<f32> {
    let px = pace.table_x;
    let py = pace.table_y;
    let det = px.x * py.y - px.y * py.x;
    if (abs(det) < 1e-12) {
        return vec2<f32>(0.0);
    }
    return vec2<f32>(
        pace.cut.x * py.y - px.y * pace.cut.y,
        px.x * pace.cut.y - pace.cut.x * py.x,
    ) / det;
}

/// How deep the slab is cut `cut` channel widths from a channel's middle,
/// as a share of `CUT_DEPTH`: a flat bed, and a bank that leaves it steeply
/// and rounds over into the top.
fn cut_profile(cut: f32) -> f32 {
    return 1.0 - smoothstep(CUT_BED, CUT_BANK, cut);
}

/// What the eye's ray meets below the glass: how far down (`x`, as a share
/// of `CUT_DEPTH`) and where across the channel (`y`, signed: negative once
/// the ray has passed the middle line).
///
/// The channel is taken as straight where the ray crosses it, so the whole
/// march is arithmetic on one number, the distance from the middle line,
/// and reads no texture: `cut` is that distance where the ray enters the
/// glass and `lean` is how much it changes for a ray gone the full depth.
fn cut_hit(cut: f32, lean: f32) -> vec2<f32> {
    let top = min(cut_profile(cut), CUT_FILL);
    if (top <= 0.0005) {
        return vec2<f32>(0.0, cut);
    }
    var before = -top;
    var s_before = 0.0;
    var s = 0.0;
    for (var i = 1; i <= 6; i += 1) {
        s = f32(i) * (1.0 / 6.0);
        let over = s - min(cut_profile(abs(cut + lean * s)), CUT_FILL);
        if (over >= 0.0) {
            // One step of the secant between the last point above the
            // ground and this one under it.
            s = mix(s_before, s, before / (before - over));
            break;
        }
        before = over;
        s_before = s;
    }
    return vec2<f32>(s, cut + lean * s);
}

/// The stone the slab is made of: midnight mineral, a little lighter where
/// the silt lies.
fn stone_at(silt: f32) -> vec3<f32> {
    return mix(vec3<f32>(0.012, 0.023, 0.029), vec3<f32>(0.035, 0.046, 0.050), silt);
}

/// The water in a channel's bed at warped point `warp`, `mid` of the way in
/// from its shore, `fine` how much of the fine work a pixel can still show
/// (none on the flat table).
fn water_at(warp: vec2<f32>, mid: f32, fine: f32, t: f32) -> vec3<f32> {
    // One speed for the whole bed. A speed that differs across the channel
    // and is multiplied by the time shears the pattern without end: after
    // ten minutes at a table the middle had run 80 cells past the shore and
    // every pixel of water was a different cell (seen as a stipple).
    let flow_base = vec2<f32>(warp.x * 2.4, warp.y * 1.4 - t * 0.31);
    // The flat table's water is the same current in broader strokes: two
    // reads of the noise instead of five.
    var flow = flow_base;
    var octaves = 2;
    if (params.flat < 0.5) {
        let eddy = noise_at(flow_base * 0.55 + vec2<f32>(t * 0.11, -t * 0.08)) - 0.5;
        flow += vec2<f32>(eddy * 0.38, -eddy * 0.24);
        octaves = 4;
    }
    let current = fbm_rot(flow, octaves);
    // The caustics are two more noises and fine work: not worked out where
    // no pixel could show them, which is far away and on the flat table.
    var caustic = 0.0;
    if (fine > 0.0) {
        let c_a = abs(noise_at(flow * 2.1 + vec2<f32>(t * 0.28, -t * 0.19)) - 0.5);
        let c_b = abs(
            noise_at(
                vec2<f32>(flow.x * 1.7 - flow.y * 1.3, flow.x * 1.3 + flow.y * 1.7) * 1.6
                    - vec2<f32>(t * 0.21, t * 0.31),
            ) - 0.5,
        );
        caustic = (1.0 - smoothstep(0.02, 0.24, c_a * 0.6 + c_b * 0.4)) * (0.45 + 0.55 * mid);
    }
    // Deep and dark in the middle, clear over the shallows at the shore.
    var river = mix(vec3<f32>(0.020, 0.135, 0.170), vec3<f32>(0.008, 0.040, 0.072), mid);
    // The current's own light is broad enough to be seen from any chair;
    // the caustics below are fine work and leave with the pixels.
    river += vec3<f32>(0.08, 0.27, 0.31) * current * current * 0.38;
    river += vec3<f32>(0.11, 0.36, 0.42) * caustic * 0.24 * fine;
    let foam = smoothstep(0.52, 0.76, current) * (1.0 - mid) * 0.18;
    return river + vec3<f32>(0.38, 0.49, 0.46) * foam;
}

/// The molten rock in a channel's bed: a bright core under plates of cooled
/// crust that drift with it, and the glowing seams between the plates.
fn molten_at(warp: vec2<f32>, mid: f32, fine: f32, t: f32) -> vec3<f32> {
    // One speed, as the water's and for its reason.
    let molten_base = vec2<f32>(warp.x * 3.1, warp.y * 1.9 - t * 0.21);
    var molten_uv = molten_base;
    if (params.flat < 0.5) {
        let plume = noise_at(molten_base * 0.42 + vec2<f32>(11.3, -t * 0.09)) - 0.5;
        molten_uv += vec2<f32>(plume * 0.42, plume * 0.28);
    }
    // Two octaves and no more. A seam is a thin band cut out of this noise,
    // and every further octave folds that band on itself: with four it was
    // a line one pixel wide that turned every seven, which a screen shows
    // as a stipple over the whole bed and not as plates.
    let turned = vec2<f32>(
        molten_uv.x * 1.62 - molten_uv.y * 1.21,
        molten_uv.x * 1.21 + molten_uv.y * 1.62,
    ) + vec2<f32>(3.17, 7.41);
    let crust = noise_at(molten_uv) * 0.68 + noise_at(turned) * 0.32;
    // The seams: wide enough to be drawn as lines and not as sparks, and
    // let go of where a pixel is too coarse to draw them at all.
    let seam = (1.0 - smoothstep(0.012, 0.11, abs(crust - 0.49))) * fine;
    let plate = smoothstep(0.50, 0.74, crust) * (1.0 - 0.6 * mid);
    var molten = mix(vec3<f32>(0.120, 0.030, 0.006), vec3<f32>(0.034, 0.011, 0.006), plate);
    molten += vec3<f32>(0.30, 0.105, 0.018) * seam * (0.55 + 0.45 * mid);
    molten += vec3<f32>(0.22, 0.068, 0.008) * mid * mid * (1.0 - plate);
    return molten;
}

/// The light a channel's fluid throws on the stone beside it.
fn cut_glow(hot: f32) -> vec3<f32> {
    return mix(vec3<f32>(0.020, 0.105, 0.125), vec3<f32>(0.200, 0.058, 0.010), hot);
}

// Polished smoked glass over a slab of midnight mineral that channels are
// cut into, with water and molten rock standing in their beds.
//
// The depth is real to the eye and costs no second pass: `slope` is how the
// channel distance changes across the table (`table_gradient`) and `slant`
// how far the eye's ray travels across it for each unit it goes down (out of
// `to_eye`, a unit vector), so the ray is marched through the cut's own
// profile (`cut_hit`) in plain arithmetic. A bank facing the eye is seen, one
// facing away is hidden by its own lip, the banks are shaded by one painted
// light and lit from below by what runs in the bed, and the glass over all of
// it reflects more the flatter it is looked along. `pixel` is a pixel's size
// in table units.
fn glass_at(
    table: vec2<f32>,
    field: Veins,
    pace: Pace,
    to_eye: vec3<f32>,
    pixel: f32,
    sheen: f32,
) -> vec3<f32> {
    // The broad reflection belongs to the glass above everything, and so
    // does the sky in it: more of both the flatter the glass is seen.
    let glass = vec3<f32>(0.035, 0.052, 0.06) * sheen;
    let stone = stone_at(field.silt);
    // Most of the table is away from the channels, and there the slab is its
    // polished top and nothing else (`docs/client/perf-client.md`).
    if (field.cut >= CUT_SPILL) {
        return stone + glass;
    }
    let slope = table_gradient(pace);
    let glow = cut_glow(field.hot);
    // The light of a channel lies on the top beside it too: a breath of it,
    // gone within a channel's width.
    let spill = 1.0 - smoothstep(CUT_BANK * 0.7, CUT_SPILL, field.cut);
    var colour = stone + glow * spill * spill * 0.085;
    // How fast the channel distance changes per table unit, and the way
    // out of the channel. A pixel on the middle line has no slope worth
    // the name; it is on the bed, where none is needed.
    let steep = min(length(slope), 60.0);
    let outward = slope / max(steep, 1e-4);
    // The lip, where the polished top rounds over into a bank: it catches
    // the painted light on the side of a channel that faces it and nothing
    // on the other, and that one pale line is what says "cut" from a chair.
    let facing = dot(-outward, normalize(CUT_LIGHT.xy));
    let lip = 1.0 - smoothstep(0.0, 0.34, abs(field.cut - CUT_BANK * 0.96));
    colour += CUT_RIM * (0.085 * lip * max(facing, 0.0));

    // Everything below is drawn only where a cut shows.
    if (field.cut < CUT_BANK) {
        let t = globals.time * params.motion;
        // How far the eye's ray travels across the table for each unit it
        // goes down, held short where the glass is looked along almost flat.
        let slant = vec2<f32>(-to_eye.x, to_eye.z) / max(to_eye.y, 0.35);
        // The flat table (`params.flat`, effects `Low`) is the cut seen
        // from straight above: where a ray that does not lean ends, which
        // needs no march, and without the water's caustics.
        let carved = params.flat < 0.5;
        var hit = vec2<f32>(min(cut_profile(field.cut), CUT_FILL), field.cut);
        if (carved) {
            let lean = clamp(dot(slope, slant) * CUT_DEPTH, -3.0, 3.0);
            hit = cut_hit(field.cut, lean);
        }
        let across = abs(hit.y);
        let down = cut_profile(across);
        // How much fine work a pixel can show: all of it up close, none
        // from across an eight-seat table.
        let fine = 1.0 - smoothstep(0.004, 0.014, pixel);
        // The shoreline is a short blend and not a threshold: a threshold
        // on a marched ray is a jagged dark line round every channel.
        let wet = smoothstep(CUT_FILL - 0.10, CUT_FILL - 0.004, down);
        var fluid_colour = vec3<f32>(0.0);
        var bank_colour = vec3<f32>(0.0);
        if (wet > 0.0) {
            // The fluid's surface, read where the ray meets it and not
            // where it entered the glass.
            let under = domain_step(table + slant * (hit.x * CUT_DEPTH)) + field.bent;
            let mid = 1.0 - smoothstep(0.0, 1.0, across / CUT_BED);
            var fluid = vec3<f32>(0.0);
            if (field.hot < 0.999) {
                fluid = water_at(under, mid, select(0.0, fine, carved), t);
            }
            if (field.hot > 0.001) {
                var molten = molten_at(under, mid, fine, t);
                // Where the two meet the rock cools to black glass.
                let contact = 4.0 * field.hot * (1.0 - field.hot);
                molten = mix(molten, vec3<f32>(0.018, 0.026, 0.031), contact * 0.7);
                fluid = mix(fluid, molten, field.hot);
            }
            // The bank's own shadow lies on the fluid along its shore.
            let shore = smoothstep(CUT_BED * 0.55, CUT_BANK * 0.62, across);
            fluid_colour = fluid * (1.0 - 0.45 * shore);
        }
        if (wet < 1.0) {
            // The bank: stone falling from the top to the fluid, turned
            // towards the channel's middle. Which side of the middle the
            // ray ended on decides which way that is.
            let side = select(-1.0, 1.0, hit.y >= 0.0);
            let ramp = clamp((across - CUT_BED) / (CUT_BANK - CUT_BED), 0.0, 1.0);
            let fall = 6.0 * ramp * (1.0 - ramp) / (CUT_BANK - CUT_BED) * CUT_DEPTH * steep;
            let normal = normalize(vec3<f32>(-outward * side * fall, 1.0));
            let lit = max(dot(normal, CUT_LIGHT), 0.0) / CUT_LIGHT.z;
            // Darker the further down, where the sky no longer reaches, and
            // warmer or cooler there with the light from the bed.
            let deep = down / CUT_FILL;
            let wall = stone * (0.55 + 1.35 * lit) * (1.0 - 0.62 * deep);
            // Polished stone: the lit bank shows the light itself, high up.
            let shine = CUT_RIM * (0.045 * lit * lit * (1.0 - deep) * (1.0 - deep));
            bank_colour = wall + shine + glow * deep * deep * (0.30 + 0.25 * fine);
        }
        colour = mix(bank_colour, fluid_colour, wet);
        // Smoked glass takes a little of whatever lies deeper under it.
        colour *= 1.0 - 0.16 * hit.x;
    }
    return colour + glass;
}

// Five enamel stones set into the compass. Mana still controls their light,
// but their silhouettes belong to the table. No layered noise, flame erosion,
// or screen-facing billboards in this small ornament.
const FLAME_REACH: f32 = 1.6;
/// How far out the dial is cut into the cloth, a league's collar included.
const DIAL_CUT: f32 = FLAME_REACH + 0.25;
const STILL_AT: f32 = 2.3;

fn inlay_stone(i: u32) -> vec3<f32> {
    if i == 0u { return vec3<f32>(0.85, 0.78, 0.58); }
    if i == 1u { return vec3<f32>(0.32, 0.57, 0.72); }
    if i == 2u { return vec3<f32>(0.51, 0.40, 0.59); }
    if i == 3u { return vec3<f32>(0.73, 0.36, 0.25); }
    return vec3<f32>(0.35, 0.62, 0.46);
}

// The one stone nearest `p`, found by its bearing rather than by a loop over
// all five: a stone's light reaches 0.36 and two stones stand 1.03 apart on
// their circle, so no pixel is lit by two. Outside the stones' band nothing
// is done at all. All in the dial's own units (`p` = table ÷ scale).
fn firewheel(start: vec3<f32>, p_dial: vec2<f32>, pixel: f32, t: f32) -> vec3<f32> {
    let r = length(p_dial);
    if r < STONE_R - 0.37 || r > STONE_R + 0.37 {
        return start;
    }
    let k = i32(round((1.5707964 - atan2(p_dial.y, p_dial.x)) * 5.0 / TAU));
    let i = u32(((k % 5) + 5) % 5);
    let angle = 1.5707964 - TAU * f32(k) / 5.0;
    let axis = vec2<f32>(cos(angle), sin(angle));
    let tangent = vec2<f32>(-axis.y, axis.x);
    let p = p_dial - axis * STONE_R;
    // A fifth smaller than at the old feet, so a stone stands between
    // the hub plate (0.72) and the outer gold ring (1.03) and on neither.
    let diamond = (abs(dot(p, tangent)) * 0.85 + abs(dot(p, axis)) * 0.58) / STONE_SCALE;
    var strength = params.flames_tail.x;
    if i < 4u { strength = params.flames[i]; }
    let breath = 0.72 + 0.28 * sin(t * 1.25 + f32(i) * 1.7);
    let body = 1.0 - smoothstep(0.105 - pixel, 0.105 + pixel, diamond);
    let rim = hairline(diamond - 0.12, 0.009, pixel);
    let facet = smoothstep(-0.13, 0.13, dot(p, axis + tangent));
    let tint = to_linear(inlay_stone(i));
    var lit = mix(start, tint * (0.48 + 0.50 * facet + 0.50 * strength) * breath, body);
    lit = mix(lit, to_linear(GILT) * 0.55, rim * 0.7);
    let glow = 1.0 - smoothstep(0.06, 0.36, length(p));
    return lit + tint * glow * glow * (0.12 + 0.30 * strength) * breath;
}

// The bezel the jewels stand in, cut into the cloth before the room's light
// reaches it (so it is lit like the table it is part of): the whole face a
// shade of smoked glass deeper than the cloth, a darker chapter band from
// `BAND_IN` to the rim with sixty engraved ticks on its inner edge, the
// compass hairline the jewels sit on, and a fine gilt rim.
fn bezel(cloth: vec3<f32>, p: vec2<f32>, r: f32, pixel: f32) -> vec3<f32> {
    let inside = 1.0 - smoothstep(BEZEL_R - pixel, BEZEL_R + pixel, r);
    let band = smoothstep(BAND_IN - pixel, BAND_IN + pixel, r) * inside;
    var colour = cloth * mix(1.0, 0.62, inside) * mix(1.0, 0.72, band);
    // Sixty ticks, every fifth longer: ornament, never a seat.
    if r > BAND_IN && r < BAND_IN + 0.06 {
        let turns = atan2(p.y, p.x) / TAU * 60.0;
        let across = abs(fract(turns + 0.5) - 0.5) * TAU * r / 60.0;
        let nearest = i32(round(turns));
        let fifth = select(0.0, 1.0, ((nearest % 5) + 5) % 5 == 0);
        let reach = mix(0.028, 0.050, fifth);
        let tick = (1.0 - smoothstep(0.0045, 0.0045 + pixel, across))
            * (1.0 - smoothstep(BAND_IN + reach - pixel, BAND_IN + reach + pixel, r));
        colour = mix(colour, ENGRAVING, tick * mix(0.30, 0.55, fifth));
    }
    colour = mix(colour, ENGRAVING, hairline(r - BAND_IN, 0.006, pixel) * 0.45);
    colour = mix(colour, ENGRAVING, hairline(r - COMPASS_R, 0.008, pixel) * 0.30);
    colour = mix(colour, GILT, hairline(r - BEZEL_R, 0.010, pixel) * 0.70);
    return colour;
}

// How far `p` lies outside a hand pointing along `dir` from the middle,
// `tip` long, `root` half-wide at the pivot and `end` half-wide at the tip;
// negative inside. A capsule-free taper: two hands per pixel, no loop.
fn hand_distance(p: vec2<f32>, dir: vec2<f32>, tip: f32, root: f32, end: f32) -> f32 {
    let along = dot(p, dir);
    let across = abs(p.x * dir.y - p.y * dir.x);
    let half = mix(root, end, clamp(along / max(tip, 1e-3), 0.0, 1.0));
    return max(max(across - half, along - tip), -along);
}

// The turn hand in its own frame (`along` from the pivot toward the seat,
// `across` either side), negative inside: a leaf-shaped blade that swells
// past the plate and narrows to a neck, an ivory lozenge at its tip, and
// on the far side of the pivot a counterweight — a short tail ending in a
// ring, long enough to show past the hub plate.
fn turn_shape(along: f32, across: f32, tip: f32) -> f32 {
    let neck = tip - 0.15;
    let belly = mix(HUB_R, neck, 0.30);
    var half = mix(0.068, 0.092, smoothstep(HUB_R - 0.2, belly, along));
    half = mix(half, 0.020, smoothstep(belly, neck, along));
    let blade = max(max(across - half, along - neck - 0.01), -along);
    let gem_at = tip - 0.078;
    let gem = (abs(along - gem_at) / 0.082 + across / 0.056 - 1.0) * 0.045;
    let bar = max(max(across - 0.024, along + 0.01), -along - TAIL_END + 0.05);
    let ring = abs(length(vec2<f32>(along + TAIL_END, across)) - 0.050) - 0.017;
    return min(min(blade, gem), min(bar, ring));
}

// The priority hand: a straight bar and an arrowhead at its tip.
fn prio_shape(along: f32, across: f32, tip: f32) -> f32 {
    let base = tip - 0.20;
    let bar = max(max(across - 0.030, along - base - 0.02), -along);
    let head = max(across - 0.080 * (tip - along) / 0.20, base - along);
    return min(bar, head);
}

// A light that rose at `at` and fades over 0.6 s, or the resting 0.35 when
// the table holds still.
fn arrival(at: f32) -> f32 {
    if params.motion < 0.5 {
        return 0.35;
    }
    let age = globals.time - at;
    if age < 0.0 || age > 0.6 {
        return 0.35;
    }
    return mix(1.0, 0.35, smoothstep(0.0, 0.6, age));
}

// The flare an arrival throws: a ring opening from the tip and going out
// over the same 0.6 s, nothing at all when the table holds still.
fn flare(p: vec2<f32>, centre: vec2<f32>, at: f32, pixel: f32) -> f32 {
    if params.motion < 0.5 {
        return 0.0;
    }
    let age = globals.time - at;
    if age < 0.0 || age > 0.6 {
        return 0.0;
    }
    let u = age / 0.6;
    let reach = 0.05 + 0.32 * (1.0 - (1.0 - u) * (1.0 - u));
    let ring = 1.0 - smoothstep(0.012, 0.012 + 2.0 * pixel, abs(length(p - centre) - reach));
    return ring * (1.0 - u) * (1.0 - u);
}

// The faint fan a sweeping hand leaves behind it: the arc between where it
// points and where it pointed a moment ago (`back`, `Hand::trail`), fading
// toward the old end; nothing while the two agree.
fn trail(p: vec2<f32>, r: f32, dir: vec2<f32>, back: vec2<f32>, tip: f32) -> f32 {
    let span = atan2(dir.x * back.y - dir.y * back.x, dot(dir, back));
    if abs(span) < 0.01 || r < HUB_R || r > tip {
        return 0.0;
    }
    let f = atan2(dir.x * p.y - dir.y * p.x, dot(dir, p)) / span;
    if f <= 0.0 || f >= 1.0 {
        return 0.0;
    }
    let reach = 1.0 - smoothstep(tip - 0.10, tip, r);
    return (1.0 - f) * (1.0 - f) * reach;
}

// One hand drawn: its shadow on the cloth, the dark outline that keeps it
// legible over a stone, its body bevelled along its spine (the half facing
// screen-up lit), and — while the table moves — a highlight travelling out
// along it every few seconds. Only what lies outside the hub plate.
fn paint_hand(
    lit_in: vec3<f32>,
    d: f32,
    d_shade: f32,
    side: f32,
    tone: vec3<f32>,
    shimmer: f32,
    outside: f32,
    pixel: f32,
) -> vec3<f32> {
    var lit = lit_in;
    let shade = (1.0 - smoothstep(-0.01, 0.035, d_shade)) * outside;
    lit = lit * (1.0 - 0.45 * shade);
    let edge = (1.0 - smoothstep(OUTLINE - pixel, OUTLINE + pixel, d)) * outside;
    let body = (1.0 - smoothstep(-pixel, pixel, d)) * outside;
    lit = mix(lit, to_linear(ENGRAVING) * 0.22, edge);
    let bevel = 0.86 + 0.16 * side;
    lit = mix(lit, tone * bevel + tone * shimmer * 0.55, body);
    return lit;
}

// The dial (DESIGN-v7 §3, dial-v2): one jewel per seat on the compass, the
// hub plate the turn number stands on, and two hands — the turn hand (ivory,
// a leaf blade with a lozenge at its tip and a counterweight) at the active
// seat and the priority hand (teal, a bar with an arrowhead) at the seat the
// table waits for. Drawn in the dial's own units — `p` is the table point
// over the dial's scale, `pixel` likewise — so the face is one drawing at
// every size. `t` is the still-able clock (`STILL_AT` when the table holds
// still), and every continuous light is also multiplied by `live`, so a
// still table draws the same frame twice. Only inside the face's reach, so
// the rest of the slab pays nothing; uniforms only.
fn clock_face(start: vec3<f32>, p: vec2<f32>, radius: f32, pixel: f32, t: f32) -> vec3<f32> {
    var lit = start;
    let live = step(0.5, params.motion);
    let up = params.flames_tail.yz;
    let ink = to_linear(ENGRAVING) * 0.30;
    let turn_len = length(params.hands.xy);
    let turn_dir = params.hands.xy / max(turn_len, 1e-4);
    let prio_len = params.dial.x;
    let prio_dir = normalize(params.hands.zw + vec2<f32>(0.0, 1e-6));
    let breath = mix(1.0, 0.82 + 0.18 * sin(t * 1.9), live);

    // The jewels, out on the band: a cut stone in the seat's colour, a dark
    // setting, a team's ring, and a halo in a hand's colour while that hand
    // rests on it. A seat choosing its opening hand wears a teal arc.
    if radius > 1.08 {
        for (var i = 0u; i < 8u; i = i + 1u) {
            if f32(i) >= params.seats {
                break;
            }
            let pair = params.jewels[i / 2u];
            var dir = pair.xy;
            if (i % 2u) == 1u {
                dir = pair.zw;
            }
            let tint = params.tints[i];
            let state = tint.a;
            if state >= 2.0 {
                let off = abs(atan2(dir.x * p.y - dir.y * p.x, dot(dir, p)));
                let arc = (1.0 - smoothstep(0.17, 0.18 + pixel, off))
                    * (1.0 - smoothstep(0.03 - pixel, 0.03 + pixel, abs(radius - 1.13)));
                lit = mix(lit, to_linear(TEAL), arc * 0.9);
            }
            let rel = p - dir * COMPASS_R;
            let d = length(rel);
            if d > 0.13 {
                continue;
            }
            var colour = to_linear(tint.rgb);
            if fract(state) > 0.01 {
                colour = mix(to_linear(ENGRAVING), colour, 0.25) * 0.5;
            }
            let on_turn = smoothstep(0.990, 0.9995, dot(dir, turn_dir)) * min(turn_len, 1.0);
            let on_prio = smoothstep(0.990, 0.9995, dot(dir, prio_dir)) * prio_len;
            let halo = exp(-pow((d - 0.092) / 0.018, 2.0)) * breath;
            lit += to_linear(IVORY) * halo * on_turn * 0.55 * arrival(params.dial.z) * 2.0;
            lit += to_linear(TEAL) * halo * on_prio * 0.55 * arrival(params.dial.w) * 2.0;
            let team = params.teams[i];
            let ring = 1.0 - smoothstep(0.007 - pixel, 0.007 + pixel, abs(d - 0.086));
            lit = mix(lit, to_linear(team.rgb), ring * team.a);
            let setting = 1.0 - smoothstep(JEWEL_R + 0.012 - pixel, JEWEL_R + 0.012 + pixel, d);
            lit = mix(lit, ink, setting);
            let body = 1.0 - smoothstep(JEWEL_R - pixel, JEWEL_R + pixel, d);
            let cut = 0.62 + 0.40 * (1.0 - d / JEWEL_R) + 0.22 * dot(rel / max(d, 1e-4), up);
            let glint = exp(-dot(rel - up * 0.024, rel - up * 0.024) / 0.00018);
            lit = mix(lit, colour * cut + vec3<f32>(glint * 0.55), body);
        }
    }

    // The hands, drawn beneath the hub plate: only what lies outside it
    // shows, so the number on the plate is never crossed. The priority hand
    // is drawn over the turn hand, its teal bar inside the wider blade when
    // both point at one seat.
    let outside = smoothstep(HUB_R - pixel, HUB_R + pixel, radius);
    let drop = up * 0.032;
    if turn_len > 0.01 {
        let tip = HUB_R + (TURN_TIP - HUB_R) * min(turn_len, 1.0);
        let back = select(turn_dir, normalize(params.trail.xy), length(params.trail.xy) > 0.5);
        lit = mix(lit, to_linear(IVORY) * 0.85, trail(p, radius, turn_dir, back, tip) * 0.40);
        let along = dot(p, turn_dir);
        let cross = p.x * turn_dir.y - p.y * turn_dir.x;
        let d = turn_shape(along, abs(cross), tip);
        let q = p + drop;
        let d_shade = turn_shape(dot(q, turn_dir), abs(q.x * turn_dir.y - q.y * turn_dir.x), tip);
        let side = sign(cross) * (turn_dir.y * up.x - turn_dir.x * up.y);
        let run = fract(t * 0.19);
        let shine = exp(-pow((along - mix(HUB_R, tip, run)) / 0.05, 2.0))
            * sin(run * 3.1415927) * live;
        // The counterweight is mechanism, not a pointer: gilt, so it never
        // reads as a hand on the seat across.
        let tone = mix(to_linear(IVORY), to_linear(GILT) * 0.75, step(along, 0.0));
        lit = paint_hand(lit, d, d_shade, side, tone, shine, outside, pixel);
        let gem = turn_dir * (tip - 0.078);
        let pool = 1.0 - smoothstep(0.0, 0.17, length(p - gem));
        lit += to_linear(IVORY) * pool * pool * 0.40 * arrival(params.dial.z) * breath;
        lit += to_linear(IVORY) * flare(p, gem, params.dial.z, pixel) * 0.9 * outside;
    }
    if prio_len > 0.01 {
        let tip = HUB_R + (PRIO_TIP - HUB_R) * prio_len;
        let back = select(prio_dir, normalize(params.trail.zw), length(params.trail.zw) > 0.5);
        lit = mix(lit, to_linear(TEAL) * 0.85, trail(p, radius, prio_dir, back, tip) * 0.40);
        let along = dot(p, prio_dir);
        let cross = p.x * prio_dir.y - p.y * prio_dir.x;
        let d = prio_shape(along, abs(cross), tip);
        let q = p + drop;
        let d_shade = prio_shape(dot(q, prio_dir), abs(q.x * prio_dir.y - q.y * prio_dir.x), tip);
        let side = sign(cross) * (prio_dir.y * up.x - prio_dir.x * up.y);
        let run = fract(t * 0.19 + 0.5);
        let shine = exp(-pow((along - mix(HUB_R, tip, run)) / 0.05, 2.0))
            * sin(run * 3.1415927) * live;
        lit = paint_hand(lit, d, d_shade, side, to_linear(TEAL), shine, outside, pixel);
        let head = prio_dir * (tip - 0.10);
        let pool = 1.0 - smoothstep(0.0, 0.17, length(p - head));
        lit += to_linear(TEAL) * pool * pool * 0.40 * arrival(params.dial.w) * prio_len * breath;
        lit += to_linear(TEAL) * flare(p, head, params.dial.w, pixel) * 0.9 * prio_len * outside;
        // A spark circling the arrowhead, a short tail of light behind it.
        let around = p - head;
        let off = length(around);
        if live > 0.5 && off < 0.16 {
            let spin = t * 2.4;
            let at = vec2<f32>(cos(spin), sin(spin)) * ORBIT;
            let spark = exp(-dot(around - at, around - at) / 0.00016);
            let behind = fract((spin - atan2(around.y, around.x)) / TAU);
            let band = exp(-pow((off - ORBIT) / 0.010, 2.0));
            let tail = exp(-behind * 9.0) * band * 0.5;
            lit += mix(to_linear(TEAL), vec3<f32>(1.0), 0.45) * (spark + tail) * prio_len;
        }
    }

    // The hub plate: the cloth darkened the way the black body is, a little
    // lighter toward its screen-up rim as a domed cap would be, an engraved
    // inner ring, and a gilt hairline at its edge that pulses once — and
    // throws a ripple out over the face — when a hand arrives at me.
    let plate = 1.0 - smoothstep(HUB_R - pixel, HUB_R + pixel, radius);
    let dome = smoothstep(HUB_R * 0.6, HUB_R, radius)
        * (0.5 + 0.5 * dot(p / max(radius, 1e-4), up));
    lit = mix(lit, lit * 0.22 + to_linear(GILT) * dome * 0.035, plate);
    lit = mix(lit, ink, hairline(radius - HUB_R * 0.925, 0.004, pixel) * 0.6);
    var rim_colour = to_linear(GILT) * 0.8;
    var rim_gain = 0.75;
    if params.pulse.y > 0.5 && params.motion > 0.5 {
        let age = globals.time - params.pulse.x;
        if age >= 0.0 && age <= 0.6 {
            let swell = sin(age / 0.6 * 3.1415927) * 0.8;
            var light = to_linear(IVORY);
            if params.pulse.y > 1.5 {
                light = to_linear(TEAL);
            }
            rim_colour = mix(rim_colour, light, swell);
            rim_gain = rim_gain + swell * 0.25;
            lit += light * plate * swell * 0.03;
            let u = age / 0.6;
            let wave = hairline(radius - (HUB_R + 0.45 * u), 0.012, pixel) * (1.0 - u) * (1.0 - u);
            lit += light * wave * 0.7;
        }
    }
    lit = mix(lit, rim_colour, hairline(radius - HUB_R, 0.011, pixel) * rim_gain);
    return lit;
}

/// The tear's line at `x` (`transition::tear_line`, the same arithmetic on
/// the same value noise): slow chunks, a middle swing, sharp creases at
/// uneven spacing, a grain. The pieces are cut along it on the CPU; here it only
/// says where the cut meets the veins.
fn tear_line(x: f32, seed: f32) -> f32 {
    let chunk = (vnoise(vec2<f32>(x * 0.11, seed * 1.3)) - 0.5) * 1.0;
    let swing = (vnoise(vec2<f32>(x * 0.47, seed + 3.3)) - 0.5) * 0.5;
    let crease = (abs(vnoise(vec2<f32>(x * 1.6, seed + 4.1)) * 2.0 - 1.0) - 0.5) * 0.36;
    let grain = (vnoise(vec2<f32>(x * 5.3, seed + 2.3)) - 0.5) * 0.08;
    return chunk + swing + crease + grain;
}

/// The apron, lit: the wall of the slab at `table`, `drop` of the way down
/// it, `faces` how much it turns toward the near edge.
// ---- Ranked arena prestige decorations (`params.theme.x` in 1.5..2.5) ----
// Palette matches `rank_art::catalog::STYLES` (0=Paper..10=Champion, 11=Unranked
// placement). Visual richness scales monotonically from humble Paper (0) up
// through imperial Champion (10); Unranked (11) wears clean placement trim.
fn ranked_idx(tier: f32) -> i32 {
    return clamp(i32(floor(tier + 0.5)), 0, 11);
}

fn ranked_metal(tier: f32) -> vec3<f32> {
    let idx = ranked_idx(tier);
    if (idx == 0) { return vec3<f32>(0.765, 0.695, 0.555); } // Paper: warm cream parchment
    if (idx == 1) { return vec3<f32>(0.580, 0.365, 0.200); } // Wood: carved walnut/oak
    if (idx == 2) { return vec3<f32>(0.485, 0.535, 0.590); } // Iron: forged dark iron
    if (idx == 3) { return vec3<f32>(0.755, 0.475, 0.275); } // Bronze: sculpted burnished bronze
    if (idx == 4) { return vec3<f32>(0.775, 0.835, 0.905); } // Silver: gleaming brushed silver
    if (idx == 5) { return vec3<f32>(0.945, 0.700, 0.265); } // Gold: gleaming burnished gold
    if (idx == 6) { return vec3<f32>(0.785, 0.900, 0.890); } // Platinum: lustrous teal-platinum
    if (idx == 7) { return vec3<f32>(0.645, 0.850, 0.985); } // Diamond: crystalline silver-azure
    if (idx == 8) { return vec3<f32>(0.870, 0.680, 0.410); } // Master: gilded royal alloy
    if (idx == 9) { return vec3<f32>(0.905, 0.610, 0.480); } // Grandmaster: imperial rose-gold
    if (idx == 10) { return vec3<f32>(0.985, 0.825, 0.470); } // Champion: sovereign crown gold
    return vec3<f32>(0.525, 0.575, 0.625);                   // Unranked: placement slate
}

fn ranked_gem(tier: f32) -> vec3<f32> {
    let idx = ranked_idx(tier);
    if (idx == 0) { return vec3<f32>(0.925, 0.865, 0.720); } // Paper: stitched ivory twine
    if (idx == 1) { return vec3<f32>(0.855, 0.635, 0.320); } // Wood: warm brass pins
    if (idx == 2) { return vec3<f32>(0.745, 0.820, 0.875); } // Iron: brushed steel rivets
    if (idx == 3) { return vec3<f32>(0.340, 0.640, 0.560); } // Bronze: verdigris teal accent
    if (idx == 4) { return vec3<f32>(0.565, 0.805, 0.955); } // Silver: ice sapphire accent
    if (idx == 5) { return vec3<f32>(1.000, 0.890, 0.520); } // Gold: sunlit amber gold
    if (idx == 6) { return vec3<f32>(0.320, 0.900, 0.780); } // Platinum: radiant aqua-emerald
    if (idx == 7) { return vec3<f32>(0.300, 0.780, 1.000); } // Diamond: prism ice-diamond
    if (idx == 8) { return vec3<f32>(0.740, 0.420, 0.990); } // Master: arcane amethyst
    if (idx == 9) { return vec3<f32>(0.970, 0.240, 0.360); } // Grandmaster: imperial ruby
    if (idx == 10) { return vec3<f32>(0.900, 0.960, 1.000); } // Champion: pearlescent nacre
    return vec3<f32>(0.760, 0.675, 0.495);                   // Unranked: antique brass
}

/// Escalating Ranked arena rail material (`inset <= 0.0`):
/// Paper parchment -> carved Wood -> forged Iron -> Bronze/Silver metalwork ->
/// Gold/Platinum braided filigree -> Diamond/Master animated prism/rune sheen ->
/// Grandmaster/Champion imperial multi-tier gilded rail.
fn ranked_rail(
    base: vec3<f32>,
    table: vec2<f32>,
    half: vec2<f32>,
    outer: f32,
    inset: f32,
    across: f32,
    turn: f32,
    pixel: f32,
    tier: f32,
    t: f32,
) -> vec3<f32> {
    let idx = ranked_idx(tier);
    let metal = ranked_metal(tier);
    let gem = ranked_gem(tier);
    let around = atan2(table.y / max(half.y, 1.0), table.x / max(half.x, 1.0)) / TAU + 0.5;
    let perim = around * (half.x + half.y) * 4.0;

    // Placement / Unranked (11): understated cool slate rail with quiet antique brass seam.
    if (idx == 11) {
        let slate = noise_at(table * vec2<f32>(3.0, 28.0) + 11.7);
        var col = mix(base, metal * (0.18 + 0.20 * turn) * (0.90 + 0.20 * slate), 0.44);
        let inner_trim = hairline(inset + 0.06, 0.014, pixel);
        let outer_trim = hairline(-outer - 0.08, 0.014, pixel);
        col = mix(col, gem * 0.65, inner_trim * 0.52);
        col = mix(col, metal * 0.68, outer_trim * 0.42);
        return col;
    }

    // Tier 0 (Paper): warm matte cream-parchment edge binding & stitched linen thread.
    if (idx == 0) {
        let fiber = noise_at(table * 14.0 + 3.7) * 0.65 + noise_at(table * 46.0 + 19.1) * 0.35;
        let parchment_dark = vec3<f32>(0.24, 0.20, 0.145);
        let parchment_lit = vec3<f32>(0.48, 0.42, 0.32);
        var col = mix(base, mix(parchment_dark, parchment_lit, turn * 0.82) * (0.90 + 0.20 * fiber), 0.62);
        let seam = hairline(across - 0.46, 0.045, pixel * 1.4);
        let stitch = smoothstep(0.18, 0.28, fract(perim * 1.45)) * (1.0 - smoothstep(0.68, 0.78, fract(perim * 1.45)));
        let inner_bind = hairline(inset + 0.055, 0.015, pixel);
        let outer_bind = hairline(-outer - 0.075, 0.015, pixel);
        col = mix(col, gem * 0.88, seam * stitch * 0.58);
        col = mix(col, gem * 0.78, inner_bind * 0.55);
        col = mix(col, metal * 0.72, outer_bind * 0.42);
        return col;
    }

    // Tier 1 (Wood): warm carved oak/walnut timber rail grain & brass corner pins.
    if (idx == 1) {
        let along = perim * 0.35;
        let grain_warp = noise_at(vec2<f32>(along * 0.8, across * 5.0) + 7.2) * 0.35;
        let ring = sin((across * 16.0 + grain_warp * 12.0) * 1.35) * 0.5 + 0.5;
        let streak = noise_at(vec2<f32>(along * 3.2, across * 24.0) + 21.4);
        let walnut_dark = vec3<f32>(0.175, 0.095, 0.046);
        let oak_warm = vec3<f32>(0.440, 0.265, 0.132);
        let timber = mix(walnut_dark, oak_warm, clamp(turn * 0.68 + ring * 0.26 + streak * 0.18, 0.0, 1.0));
        var col = mix(base, timber, 0.74);
        // Carved timber routing groove + subtle brass pin nails along rail.
        let route = 1.0 - smoothstep(0.03, 0.08, abs(across - 0.50));
        col *= 1.0 - route * 0.28;
        let inner_edge = hairline(inset + 0.06, 0.016, pixel);
        let outer_edge = hairline(-outer - 0.08, 0.016, pixel);
        col = mix(col, gem * 0.76, inner_edge * 0.56);
        col = mix(col, metal * 0.82, outer_edge * 0.48);
        let pin_u = (fract(around * 16.0) - 0.5) * 2.0;
        let pin_v = (across - 0.50) * 10.0;
        let pin = 1.0 - smoothstep(0.22, 0.34, length(vec2<f32>(pin_u, pin_v)));
        col = mix(col, gem * 0.96, pin * 0.72);
        return col;
    }

    // Tier 2 (Iron): forged dark iron bevels, subtle steel rivets, brushed cool-slate rim.
    if (idx == 2) {
        let hammer = noise_at(table * 8.5 + 13.1) * 0.55 + noise_at(table * 26.0 + 31.7) * 0.45;
        let iron_dark = vec3<f32>(0.115, 0.130, 0.148);
        let steel_lit = vec3<f32>(0.305, 0.345, 0.385);
        var col = mix(base, mix(iron_dark, steel_lit, turn * 0.78) * (0.86 + 0.28 * hammer), 0.76);
        let groove = 1.0 - smoothstep(0.04, 0.09, abs(across - 0.48));
        col *= 1.0 - groove * 0.32;
        let inner_bevel = hairline(inset + 0.055, 0.020, pixel);
        let outer_bevel = hairline(-outer - 0.075, 0.022, pixel);
        col = mix(col, gem * 0.88, inner_bevel * 0.74);
        col = mix(col, gem * 0.76, outer_bevel * 0.66);
        // Forged steel rivets evenly bolted along the iron channel.
        let riv_u = (fract(around * 20.0) - 0.5) * 2.0;
        let riv_v = (across - 0.48) * 10.5;
        let riv_d = length(vec2<f32>(riv_u, riv_v));
        let riv = 1.0 - smoothstep(0.24, 0.36, riv_d);
        let riv_hi = 1.0 - smoothstep(0.06, 0.20, length(vec2<f32>(riv_u - 0.08, riv_v - 0.08)));
        col = mix(col, metal * 0.95, riv * 0.75);
        col += gem * riv_hi * 0.28;
        return col;
    }

    // Tiers 3..=10: escalating sculpted metalwork -> filigree -> prism/rune -> imperial crown!
    let brushed = noise_at(table * vec2<f32>(4.5, 42.0) + 17.3);
    let tier_f = f32(idx);
    let sheen_speed = select(0.24, 0.44, idx >= 7);
    let sheen_freq = select(4.0, 6.0, idx >= 7);
    let sheen = 0.76 + 0.28 * sin(around * TAU * sheen_freq - t * sheen_speed);

    let metal_mix = clamp(0.56 + (tier_f - 3.0) * 0.045, 0.56, 0.86);
    var col = mix(base, metal * (0.20 + 0.28 * turn) * (0.86 + 0.28 * brushed), metal_mix);

    // Sculpted chamfered metallic lips (inner, outer, and stepped crown bevel).
    let outer_trim = hairline(-outer - 0.075, 0.024, pixel);
    let inner_trim = hairline(inset + 0.055, 0.022, pixel);
    let crown_lip = hairline(inset + 0.145, 0.012, pixel);
    let boost = 0.84 + (tier_f - 3.0) * 0.045;
    col = mix(col, metal * (0.86 * boost * sheen), outer_trim * 0.74);
    col = mix(col, metal * (0.98 * boost * sheen), inner_trim * 0.86);
    col = mix(col, metal * (0.72 * boost), crown_lip * 0.52);

    // Recessed jewel/engraving groove along rail center.
    let groove_d = abs(across - 0.48);
    let groove_bed = 1.0 - smoothstep(0.055, 0.115, groove_d);
    col *= 1.0 - groove_bed * 0.38;
    let groove_wire = 1.0 - smoothstep(0.013, 0.036, groove_d);

    // Engraved chevron / braided laurel pattern grows richer from Bronze (3) to Champion (10).
    let braid_freq = select(72.0, 108.0, idx >= 5);
    let chevron = abs(fract(around * braid_freq + across * 0.65) - 0.5);
    let laurel = (1.0 - smoothstep(0.13, 0.25, chevron)) * groove_bed * (1.0 - groove_wire);
    let laurel_w = select(0.32, select(0.50, 0.66, idx >= 7), idx >= 5);
    col = mix(col, metal * (0.72 * sheen), laurel * laurel_w);

    // Animated prism / arcane rune pulse along rail for Diamond (7) .. Champion (10).
    var rune_pulse = 0.0;
    if (idx >= 7) {
        let wave_a = pow(0.5 + 0.5 * sin(around * TAU * 8.0 - t * 0.95), 4.0);
        let wave_b = pow(0.5 + 0.5 * sin(around * TAU * 16.0 + t * 0.55), 3.0);
        rune_pulse = (wave_a * 0.72 + wave_b * 0.28) * select(0.45, 0.75, idx >= 9);
    }
    let wire_w = select(0.36, select(0.60, 0.84, idx >= 7), idx >= 5);
    col = mix(col, gem * (0.74 + 0.30 * sheen + rune_pulse * 0.55), groove_wire * wire_w);

    // Extra imperial secondary gilded lip & twin filigree channel on Grandmaster (9) / Champion (10).
    if (idx >= 9) {
        let outer_crown = hairline(-outer - 0.145, 0.013, pixel);
        col = mix(col, metal * (1.14 * sheen), outer_crown * 0.68);
        let dual_wire = hairline(abs(across - 0.48) - 0.105, 0.010, pixel);
        col = mix(col, metal * (1.08 * sheen), dual_wire * 0.58);
    }

    // Faceted inlaid rivets / diamond gems along rail (density & brilliance scale with tier).
    let stud_count = select(20.0, select(24.0, select(28.0, 32.0, idx >= 9), idx >= 7), idx >= 5);
    let stud_u = (fract(around * stud_count) - 0.5) * 2.0;
    let stud_v = (across - 0.48) * 11.0;
    let stud_d = abs(stud_u) * 0.82 + abs(stud_v);
    let stud_fill = 1.0 - smoothstep(0.27, 0.41, stud_d);
    let stud_rim = hairline(stud_d - 0.44, 0.08, pixel * 4.5);
    let stud_hi = mix(metal * 0.92, gem * (1.08 + rune_pulse * 0.45), step(stud_u, stud_v));
    let stud_w = select(0.56, select(0.76, 0.92, idx >= 7), idx >= 5);
    col = mix(col, stud_hi * sheen, stud_fill * stud_w);
    if (idx >= 5) {
        col = mix(col, metal * 1.24, stud_rim * 0.62);
    }
    return col;
}

/// Escalating Ranked periphery filigree, corner crests, midfield escutcheons, and
/// arena meridian on the outer felt edge (strictly outside cards and playmats).
fn ranked_filigree(
    base: vec3<f32>,
    table: vec2<f32>,
    half: vec2<f32>,
    inset: f32,
    pixel: f32,
    tier: f32,
    t: f32,
) -> vec3<f32> {
    if (inset <= 0.0) {
        return base;
    }
    let idx = ranked_idx(tier);
    // Past the border only the high tiers have anything left to draw: the
    // meridian from Gold on, the aura round the dial for the last two.
    let on_spine = idx >= 5 && idx <= 10 && abs(table.y) < 0.18;
    let in_aura = (idx == 9 || idx == 10) && dot(table, table) < 5.4 * 5.4;
    if (inset > 1.30 && !on_spine && !in_aura) {
        return base;
    }
    let metal = ranked_metal(tier);
    let gem = ranked_gem(tier);
    let around = atan2(table.y / max(half.y, 1.0), table.x / max(half.x, 1.0)) / TAU + 0.5;
    let perim = around * (half.x + half.y) * 4.0;
    let sheen = 0.80 + 0.24 * sin(around * TAU * 2.0 - t * 0.22);
    var col = base;

    // Placement / Unranked (11): single modest inner rule.
    if (idx == 11) {
        if (inset < 0.45) {
            let line_a = hairline(inset - 0.16, 0.013, pixel);
            col = mix(col, gem * 0.72, line_a * 0.50);
        }
        return col;
    }

    // Tier 0 (Paper): clean cream-parchment inner binding & light stitched corner tabs.
    if (idx == 0) {
        if (inset < 0.75) {
            let bind = hairline(inset - 0.15, 0.014, pixel);
            let stitch_dash = smoothstep(0.15, 0.25, fract(perim * 1.8)) * (1.0 - smoothstep(0.62, 0.72, fract(perim * 1.8)));
            let stitch = hairline(inset - 0.25, 0.009, pixel) * stitch_dash;
            col = mix(col, metal * 0.92, bind * 0.56);
            col = mix(col, gem * 0.88, stitch * 0.48);
            // Light stitched corner fold accents in the 4 corners.
            let corner_anchor = max(half - vec2<f32>(params.corner + params.rail * 0.65), vec2<f32>(0.5));
            let from_corner = abs(table) - corner_anchor;
            let in_corner = smoothstep(-0.35, 0.25, min(from_corner.x, from_corner.y));
            let fold = hairline(inset - 0.38, 0.011, pixel);
            col = mix(col, gem * 0.90, fold * in_corner * 0.52);
        }
        return col;
    }

    // Tier 1 (Wood): carved oak/walnut single border trim, corner joinery notches & brass pins.
    if (idx == 1) {
        if (inset < 0.85) {
            let line_a = hairline(inset - 0.15, 0.017, pixel);
            let groove = hairline(inset - 0.23, 0.010, pixel);
            col = mix(col, metal * 0.95, line_a * 0.66);
            col = mix(col, gem * 0.86, groove * 0.48);
            let corner_anchor = max(half - vec2<f32>(params.corner + params.rail * 0.65), vec2<f32>(0.5));
            let from_corner = abs(table) - corner_anchor;
            let in_corner = smoothstep(-0.40, 0.25, min(from_corner.x, from_corner.y));
            if (in_corner > 0.001) {
                let bracket = hairline(inset - 0.36, 0.014, pixel);
                let diag = abs(from_corner.x - from_corner.y);
                let pin_d = length(vec2<f32>(diag * 1.8, (inset - 0.36) * 4.5));
                let brass_pin = 1.0 - smoothstep(0.24, 0.38, pin_d);
                col = mix(col, metal * 1.02, bracket * in_corner * 0.62);
                col = mix(col, gem * 1.08, brass_pin * in_corner * 0.80);
            }
        }
        return col;
    }

    // Tier 2 (Iron): crisp double forged-iron rim & riveted angular corner plates.
    if (idx == 2) {
        if (inset < 0.95) {
            let line_a = hairline(inset - 0.14, 0.018, pixel);
            let line_b = hairline(inset - 0.27, 0.012, pixel);
            col = mix(col, metal * 1.02 * sheen, line_a * 0.72);
            col = mix(col, gem * 0.84 * sheen, line_b * 0.58);
            let corner_anchor = max(half - vec2<f32>(params.corner + params.rail * 0.65), vec2<f32>(0.5));
            let from_corner = abs(table) - corner_anchor;
            let in_corner = smoothstep(-0.45, 0.25, min(from_corner.x, from_corner.y));
            if (in_corner > 0.001) {
                let plate = hairline(inset - 0.44, 0.016, pixel);
                let diag = abs(from_corner.x - from_corner.y);
                let rivet_d = length(vec2<f32>(diag * 1.8, (inset - 0.36) * 4.2));
                let rivet = 1.0 - smoothstep(0.22, 0.34, rivet_d);
                col = mix(col, metal * 1.08, plate * in_corner * 0.72);
                col = mix(col, gem * 1.04, rivet * in_corner * 0.80);
            }
        }
        return col;
    }

    // Tiers 5..=10: luminous tournament meridian along empty central spine (`table.y == 0`).
    let dist_from_center = length(table);
    if (idx >= 5) {
        let meridian_span = smoothstep(2.05, 2.85, dist_from_center)
            * smoothstep(0.65, 1.45, inset);
        if (abs(table.y) < 0.18 && meridian_span > 0.001) {
            let rune_flow = select(1.0, 0.78 + 0.36 * sin(abs(table.x) * 2.2 - t * 1.25), idx >= 7);
            let axis_core = hairline(table.y, select(0.011, 0.014, idx >= 9), pixel);
            let axis_echo = hairline(abs(table.y) - 0.058, 0.0065, pixel);
            let core_w = select(0.32, select(0.46, 0.62, idx >= 9), idx >= 7);
            let echo_w = select(0.18, select(0.30, 0.42, idx >= 9), idx >= 7);
            col = mix(col, metal * (0.98 * sheen * rune_flow), axis_core * meridian_span * core_w);
            col = mix(col, gem * (0.90 * sheen * rune_flow), axis_echo * meridian_span * echo_w);
            if (idx >= 9) {
                let dart = hairline(abs(table.y) - 0.105, 0.0045, pixel)
                    * (0.5 + 0.5 * sin(abs(table.x) * 4.0));
                col = mix(col, metal * 1.05, dart * meridian_span * 0.24);
            }
        }
    }

    // Regal subtle radial arena aura behind the central dial for Grandmaster (9) / Champion (10).
    if (idx >= 9 && dist_from_center > 1.60 && dist_from_center < 5.4) {
        let radial = exp(-(dist_from_center - 1.65) * 0.92) * smoothstep(1.58, 1.85, dist_from_center);
        let rays = 0.72 + 0.28 * pow(abs(cos(atan2(table.y, table.x) * 8.0 + t * 0.08)), 3.0);
        let aura_col = mix(metal, gem, select(0.42, 0.28, idx == 10));
        col += aura_col * radial * rays * select(0.055, 0.075, idx == 10);
    }

    if (inset > 1.30) {
        return col;
    }

    // Tiers 3..=4 (Bronze / Silver): double border pinstripes, angular corner brackets, modest midfield marks.
    if (idx <= 4) {
        let line_a = hairline(inset - 0.13, 0.019, pixel);
        let line_b = hairline(inset - 0.29, 0.015, pixel);
        col = mix(col, metal * 1.08 * sheen, line_a * 0.80);
        col = mix(col, metal * 0.92 * sheen, line_b * 0.70);
        // Fine engraved beads between the two pinstripes.
        let band_mask = smoothstep(0.15, 0.18, inset) * (1.0 - smoothstep(0.25, 0.28, inset));
        let bead = 1.0 - smoothstep(0.18, 0.34, abs(fract(around * 48.0) - 0.5) * 2.0);
        col = mix(col, gem * 0.92 * sheen, bead * band_mask * 0.38);

        // Angular corner brackets + recessed corner diamond.
        let corner_anchor = max(half - vec2<f32>(params.corner + params.rail * 0.65), vec2<f32>(0.5));
        let from_corner = abs(table) - corner_anchor;
        let in_corner = smoothstep(-0.50, 0.25, min(from_corner.x, from_corner.y));
        if (in_corner > 0.001) {
            let bracket = hairline(inset - 0.48, 0.016, pixel);
            col = mix(col, metal * 1.14 * sheen, bracket * in_corner * 0.78);
            let diag = abs(from_corner.x - from_corner.y);
            let c_diam = diag * 1.85 + abs(inset - 0.42) * 3.8;
            let c_gem = 1.0 - smoothstep(0.28, 0.42, c_diam);
            let c_rim = hairline(c_diam - 0.46, 0.08, pixel * 4.0);
            col = mix(col, mix(metal, gem * 1.15, step(from_corner.x, from_corner.y)) * sheen, c_gem * in_corner * 0.78);
            col = mix(col, metal * 1.20, c_rim * in_corner * 0.74);
        }
        // Modest midfield side clasps.
        let mid_side = smoothstep(0.58, 0.84, abs(table.x) / max(half.x, 1.0))
            * (1.0 - smoothstep(0.55, 1.05, abs(table.y)));
        if (mid_side > 0.001) {
            let crest_d = abs(table.y) * 1.4 + abs(inset - 0.38) * 3.2;
            let crest_frame = hairline(crest_d - 0.45, 0.075, pixel * 3.8);
            col = mix(col, metal * 1.16 * sheen, crest_frame * mid_side * 0.74);
        }
        return col;
    }

    // Tiers 5..=10 (Gold -> Champion): triple/quadruple braided filigree, articulated medallions,
    // animated crystal/rune sheen, and imperial heraldic corner flourishes.
    let line_a = hairline(inset - 0.12, 0.020, pixel);
    let line_b = hairline(inset - 0.26, 0.014, pixel);
    let line_c = hairline(inset - 0.42, 0.018, pixel);
    col = mix(col, metal * 1.14 * sheen, line_a * 0.86);
    col = mix(col, gem * 1.08 * sheen, line_b * 0.72);
    col = mix(col, metal * 1.00 * sheen, line_c * 0.80);

    // Braided diamond lace (Gold/Plat) -> crystalline/rune lattice (Diamond/Master) -> imperial double lace (GM/Champ).
    let band_mask = smoothstep(0.12, 0.16, inset) * (1.0 - smoothstep(0.38, 0.42, inset));
    if (band_mask > 0.001) {
        let lace_freq = select(64.0, 80.0, idx >= 7);
        let cell_x = (fract(around * lace_freq) - 0.5) * 2.0;
        let cell_y = (inset - 0.27) / 0.125;
        let diamond = abs(cell_x) + abs(cell_y);
        let lace = hairline(diamond - 0.74, 0.12, pixel * 7.5);
        let pip = 1.0 - smoothstep(0.18, 0.34, diamond);
        let pulse = select(1.0, 0.82 + 0.36 * sin(around * TAU * 12.0 - t * 1.1), idx >= 7);
        col = mix(col, metal * 1.08 * sheen, lace * band_mask * 0.66);
        col = mix(col, gem * (1.22 * sheen * pulse), pip * band_mask * 0.76);
    }

    // Extra imperial outer scroll band for Grandmaster (9) / Champion (10).
    if (idx >= 9) {
        let line_d = hairline(inset - 0.54, 0.013, pixel);
        let scroll_mask = smoothstep(0.42, 0.45, inset) * (1.0 - smoothstep(0.51, 0.54, inset));
        let wave_lace = 1.0 - smoothstep(0.12, 0.28, abs(sin(around * TAU * 48.0) * 0.45 - (inset - 0.48) * 14.0));
        col = mix(col, metal * 1.18 * sheen, line_d * 0.76);
        col = mix(col, gem * 1.15 * sheen, wave_lace * scroll_mask * 0.52);
    }

    // Articulated corner medallions (5..6) -> twin-gem crystal escutcheons (7..8) -> imperial triple-gem crowns (9..10).
    let corner_anchor = max(half - vec2<f32>(params.corner + params.rail * 0.65), vec2<f32>(0.5));
    let from_corner = abs(table) - corner_anchor;
    let in_corner = smoothstep(-0.55, 0.25, min(from_corner.x, from_corner.y));
    if (in_corner > 0.001) {
        let arc_band = hairline(inset - 0.58, 0.019, pixel);
        let scroll = hairline(inset - 0.73, 0.014, pixel);
        col = mix(col, metal * 1.20 * sheen, arc_band * in_corner * 0.84);
        col = mix(col, metal * 0.94 * sheen, scroll * in_corner * 0.68);
        if (idx >= 9) {
            let imperial_arc = hairline(inset - 0.88, 0.013, pixel);
            col = mix(col, gem * 1.15 * sheen, imperial_arc * in_corner * 0.62);
        }
        let diag = abs(from_corner.x - from_corner.y);
        let c_diam = diag * 1.55 + abs(inset - 0.54) * 3.4;
        let c_gem = 1.0 - smoothstep(0.34, 0.48, c_diam);
        let c_rim = hairline(c_diam - 0.54, 0.08, pixel * 4.0);
        let c_facet = mix(metal * 1.08, gem * 1.38, step(from_corner.x, from_corner.y));
        col = mix(col, c_facet * sheen, c_gem * in_corner * 0.92);
        col = mix(col, metal * 1.30, c_rim * in_corner * 0.88);
        // Twin flanking satellite gems for Diamond (7) .. Champion (10).
        if (idx >= 7) {
            let flank_d = abs(diag - 0.52) * 2.4 + abs(inset - 0.60) * 4.6;
            let flank_gem = 1.0 - smoothstep(0.24, 0.36, flank_d);
            let flank_rim = hairline(flank_d - 0.40, 0.08, pixel * 4.0);
            col = mix(col, gem * 1.34 * sheen, flank_gem * in_corner * 0.86);
            col = mix(col, metal * 1.25, flank_rim * in_corner * 0.78);
        }
    }

    // Left & right midfield prestige escutcheons marking the arena centerline.
    let mid_side = smoothstep(0.55, 0.82, abs(table.x) / max(half.x, 1.0))
        * (1.0 - smoothstep(0.85, 1.65, abs(table.y)));
    if (mid_side > 0.001) {
        let crest_d = abs(table.y) * 1.12 + abs(inset - 0.54) * 2.7;
        let crest_gem = 1.0 - smoothstep(0.28, 0.42, crest_d);
        let crest_frame = hairline(crest_d - 0.54, 0.075, pixel * 3.8);
        let crest_outer = hairline(crest_d - 0.78, 0.055, pixel * 3.8);
        let crest_wings = hairline(abs(table.y) - 0.82, 0.018, pixel)
            * smoothstep(0.14, 0.22, inset)
            * (1.0 - smoothstep(0.78, 0.90, inset));
        let crest_facet = mix(metal * 1.10, gem * 1.36, step(0.0, table.y));
        col = mix(col, crest_facet * sheen, crest_gem * mid_side * 0.92);
        col = mix(
            col,
            metal * 1.26 * sheen,
            clamp(crest_frame + crest_outer * 0.76 + crest_wings * 0.84, 0.0, 1.0) * mid_side * 0.88,
        );
    }

    return col;
}

/// Escalating Ranked central dial collar (`BEZEL_R .. FLAME_REACH + 0.22`):
/// Paper single ink ring -> Wood brass studs -> Iron notches -> Bronze/Silver double ring ->
/// Gold/Platinum laurel collar -> Diamond/Master ornate halo -> GM/Champion imperial jewelled crown.
fn ranked_dial_collar(
    base: vec3<f32>,
    dial_p: vec2<f32>,
    dial_r: f32,
    dial_px: f32,
    tier: f32,
    t: f32,
) -> vec3<f32> {
    if (dial_r < BEZEL_R - 0.04 || dial_r > FLAME_REACH + 0.24) {
        return base;
    }
    let idx = ranked_idx(tier);
    let metal = ranked_metal(tier);
    let gem = ranked_gem(tier);
    let angle = atan2(dial_p.y, dial_p.x);
    var col = base;

    // Placement / Unranked (11) & Paper (0): single modest ring around the bezel.
    if (idx == 11 || idx == 0) {
        let ring = hairline(dial_r - 1.465, 0.014, dial_px);
        let col_ink = select(metal * 0.94, gem * 0.82, idx == 11);
        col = mix(col, col_ink, ring * 0.62);
        return col;
    }

    // Wood (1): carved ring with 8 tiny brass studs.
    if (idx == 1) {
        let ring = hairline(dial_r - 1.47, 0.016, dial_px);
        col = mix(col, metal * 0.98, ring * 0.68);
        let stud_a = abs(sin(angle * 4.0));
        let stud_d = stud_a * 4.6 + abs(dial_r - 1.525) * 14.0;
        let stud = 1.0 - smoothstep(0.28, 0.44, stud_d);
        col = mix(col, gem * 1.08, stud * 0.78);
        return col;
    }

    // Iron (2): brushed iron ring with 12 forged steel notches.
    if (idx == 2) {
        let ring = hairline(dial_r - 1.465, 0.017, dial_px);
        let outer_r = hairline(dial_r - 1.545, 0.011, dial_px);
        col = mix(col, metal * 1.04, ring * 0.76);
        col = mix(col, gem * 0.84, outer_r * 0.56);
        let band = smoothstep(1.47, 1.49, dial_r) * (1.0 - smoothstep(1.525, 1.545, dial_r));
        let notches = 1.0 - smoothstep(0.09, 0.22, abs(sin(angle * 6.0)));
        col = mix(col, gem * 0.96, notches * band * 0.58);
        return col;
    }

    // Bronze (3) / Silver (4): modest engraved double metallic ring + 16 ticks + 4 cardinal pips.
    if (idx <= 4) {
        let collar_a = hairline(dial_r - 1.465, 0.016, dial_px);
        let collar_b = hairline(dial_r - 1.565, 0.013, dial_px);
        col = mix(col, metal * 1.16, collar_a * 0.80);
        col = mix(col, metal * 0.98, collar_b * 0.68);
        let band = smoothstep(1.47, 1.49, dial_r) * (1.0 - smoothstep(1.545, 1.565, dial_r));
        let ticks = 1.0 - smoothstep(0.08, 0.20, abs(sin(angle * 8.0)));
        col = mix(col, metal * 1.06, ticks * band * 0.56);
        let card_a = abs(sin(angle * 2.0));
        let pip_d = card_a * 4.2 + abs(dial_r - 1.515) * 12.0;
        let pip = 1.0 - smoothstep(0.32, 0.48, pip_d);
        col = mix(col, gem * 1.18, pip * 0.80);
        return col;
    }

    // Gold (5) .. Champion (10): ornate laurel collar, jewelled compass, and luminous high-tier halo!
    let halo_w = select(0.11, select(0.19, 0.28, idx >= 9), idx >= 7);
    let breathe = select(1.0, 0.86 + 0.14 * sin(t * 1.35), idx >= 7);
    let halo = exp(-abs(dial_r - 1.54) * select(10.0, 6.5, idx >= 7))
        * smoothstep(BEZEL_R - 0.02, BEZEL_R + 0.04, dial_r);
    col += mix(metal, gem, select(0.20, 0.45, idx >= 7)) * halo * halo_w * breathe;

    let collar_a = hairline(dial_r - 1.460, 0.017, dial_px);
    let collar_b = hairline(dial_r - 1.590, 0.015, dial_px);
    col = mix(col, metal * 1.24, collar_a * 0.86);
    col = mix(col, metal * 1.06, collar_b * 0.78);

    // 24 engraved laurel ticks circling the bezel between the two league rings.
    let tick_band = smoothstep(1.468, 1.488, dial_r) * (1.0 - smoothstep(1.568, 1.588, dial_r));
    let ticks = 1.0 - smoothstep(0.08, 0.20, abs(sin(angle * 12.0)));
    col = mix(col, metal * 1.16, ticks * tick_band * 0.66);

    // Triple outer crown ring + laurel tips for Diamond (7) .. Champion (10).
    if (idx >= 7) {
        let collar_c = hairline(dial_r - 1.695, 0.013, dial_px);
        let crown_band = smoothstep(1.595, 1.615, dial_r) * (1.0 - smoothstep(1.675, 1.695, dial_r));
        let wreath = 1.0 - smoothstep(0.10, 0.24, abs(sin(angle * 16.0 + dial_r * 5.0)));
        col = mix(col, metal * 1.20, collar_c * 0.76);
        col = mix(col, mix(metal, gem, 0.35) * 1.18, wreath * crown_band * 0.56);
    }

    // 4 gleaming cardinal league-gem diamonds (N, E, S, W) framed in league alloy.
    let card_a = abs(sin(angle * 2.0));
    let pip_d = card_a * 3.8 + abs(dial_r - 1.53) * 10.5;
    let pip = 1.0 - smoothstep(0.36, 0.52, pip_d);
    let pip_rim = hairline(pip_d - 0.54, 0.09, dial_px * 6.0);
    col = mix(col, gem * 1.42, pip * 0.92);
    col = mix(col, metal * 1.32, pip_rim * 0.86);

    // 4 intercardinal compass gems (NE, NW, SE, SW) for Diamond (7) .. Champion (10).
    if (idx >= 7) {
        let inter_a = abs(cos(angle * 2.0));
        let ipip_d = inter_a * 4.4 + abs(dial_r - 1.64) * 12.0;
        let ipip = 1.0 - smoothstep(0.30, 0.44, ipip_d);
        let ipip_rim = hairline(ipip_d - 0.48, 0.09, dial_px * 6.0);
        col = mix(col, gem * 1.36, ipip * 0.88);
        col = mix(col, metal * 1.28, ipip_rim * 0.82);
    }
    return col;
}

/// Subtle emitted luminous prestige accents for high Ranked tiers (Gold 5 .. Champion 10)
/// along the rail prism/rune vein, corner crests, and ornate dial halo.
fn ranked_atmosphere(
    table: vec2<f32>,
    half: vec2<f32>,
    inset: f32,
    dial_r: f32,
    tier: f32,
    t: f32,
) -> vec3<f32> {
    let idx = ranked_idx(tier);
    if (idx < 5 || idx == 11) {
        return vec3<f32>(0.0);
    }
    let metal = to_linear(ranked_metal(tier));
    let gem = to_linear(ranked_gem(tier));
    var emit = vec3<f32>(0.0);

    // Animated prism / arcane / sovereign shimmer along the rail & inner filigree band.
    // Two units in nothing is left of it (a millionth).
    if (inset < 2.0) {
        let around = atan2(table.y / max(half.y, 1.0), table.x / max(half.x, 1.0)) / TAU + 0.5;
        let rail_band = exp(-abs(inset + 0.10) * 5.2);
        let wave = 0.5 + 0.5 * sin(around * TAU * select(4.0, 6.0, idx >= 7) - t * select(0.45, 0.90, idx >= 7));
        let sweep = wave * wave * wave;
        let rail_strength = select(0.018, select(0.036, 0.056, idx >= 9), idx >= 7);
        emit += mix(metal, gem, 0.58) * rail_band * (0.35 + 0.65 * sweep) * rail_strength;
    }

    // Corner crest soft radiance.
    let corner_anchor = max(half - vec2<f32>(params.corner + params.rail * 0.65), vec2<f32>(0.5));
    let corner_d = length(abs(table) - corner_anchor);
    let corner_glow = exp(-corner_d * 1.15);
    let corner_strength = select(0.014, select(0.032, 0.052, idx >= 9), idx >= 7);
    emit += gem * corner_glow * corner_strength;

    // Ornate dial halo glow for Diamond (7) .. Champion (10).
    if (idx >= 7 && dial_r > BEZEL_R - 0.1 && dial_r < 3.6) {
        let ring_glow = exp(-abs(dial_r - 1.58) * 3.8);
        let pulse = 0.85 + 0.15 * sin(t * 1.4);
        let dial_strength = select(0.028, 0.050, idx >= 9);
        emit += mix(metal, gem, 0.52) * ring_glow * pulse * dial_strength;
    }
    return emit;
}

fn apron_lit(table: vec2<f32>, drop: f32, faces: f32) -> vec3<f32> {
    // Down the height, darker as it goes: the underside of a table is in
    // its own shadow, and nothing here lights it.
    let grain = fbm_rot(vec2<f32>(table.x + table.y, -drop * params.thickness * 6.0) * 2.0, 4);
    let shade = mix(1.15, 0.42, drop) * mix(0.78, 1.0, faces);
    let trim = 1.0 - smoothstep(0.025, 0.09, abs(drop - 0.28));
    var surface = APRON * shade + vec3<f32>((grain - 0.5) * 0.012) + ENGRAVING * trim * 0.22;
    if (THEME == RANKED) {
        let idx = ranked_idx(params.theme.z);
        let metal = ranked_metal(params.theme.z);
        let gem = ranked_gem(params.theme.z);
        let upper_molding = 1.0 - smoothstep(0.018, 0.055, abs(drop - 0.16));
        let lower_molding = 1.0 - smoothstep(0.018, 0.055, abs(drop - 0.78));
        let center_wire = 1.0 - smoothstep(0.010, 0.032, abs(drop - 0.46));
        if (idx == 0) {
            surface = mix(surface, metal * (0.48 * shade), upper_molding * 0.44);
        } else if (idx == 1 || idx == 2 || idx == 11) {
            surface = mix(surface, metal * (0.54 * shade), (upper_molding + lower_molding * 0.5) * 0.48);
        } else {
            let mold_w = select(0.55, 0.72, idx >= 7);
            surface = mix(surface, metal * (0.64 * shade), (upper_molding + lower_molding * 0.75) * mold_w);
            surface = mix(surface, gem * (0.58 * shade), center_wire * select(0.28, 0.46, idx >= 7));
        }
    }
    let apron = to_linear(surface);
    return under_sky(under_lamp(apron, table));
}


// Adventure. Dark honey oak in Sonnenhain, green malachite in the wood,
// violet cut basalt in the vault. Material, seam and inlay share the same
// world coordinates, so rotating the view or splitting a slab preserves
// their alignment. Keep the centre free for cards and the priority dial.
fn adventure_felt(
    glass: vec3<f32>, field: Veins, p: vec2<f32>, pixel: f32, region: f32,
) -> vec3<f32> {
    let light = dot(glass, vec3<f32>(0.33, 0.53, 0.14));
    let bank = 1.0 - smoothstep(0.35, 1.75, field.cut);
    let grain = noise_at(p * 4.7);
    var stone = vec3<f32>(0.0);
    var stream = vec3<f32>(0.0);
    if (region < 0.5) {
        let oak = noise_at(p * vec2<f32>(0.61, 8.3) + field.silt * 0.8);
        let board = fract(p.y * 0.72 + 0.5);
        let joint = hairline(min(board, 1.0 - board), 0.005, pixel * 0.65);
        let lip = hairline(board - 0.022, 0.006, pixel * 0.65);
        stone = vec3<f32>(0.32, 0.178, 0.105) * (0.57 + 0.31 * oak + 0.11 * grain
            + 0.33 * field.silt - 0.42 * joint + 0.17 * lip);
        stream = mix(vec3<f32>(0.81, 0.38, 0.14), vec3<f32>(1.0, 0.74, 0.32), field.hot);
    } else if (region < 1.5) {
        let moss = smoothstep(0.3, 0.75, field.silt * 0.72 + 0.28 * grain);
        let rings = 0.5 + 0.5 * sin(field.silt * 45.0 + grain * 1.7);
        stone = mix(vec3<f32>(0.029, 0.125, 0.142), vec3<f32>(0.086, 0.237, 0.157), moss);
        stone *= 0.85 + 0.14 * rings + 0.17 * grain;
        stream = mix(vec3<f32>(0.14, 0.83, 0.80), vec3<f32>(0.70, 0.91, 0.40), field.hot);
    } else {
        let wall = p * vec2<f32>(0.47, 0.85);
        let brick = wall + vec2<f32>(floor(wall.y) * 0.5, 0.0);
        let tile = fract(brick);
        let joints = min(tile, 1.0 - tile);
        let edge = min(joints.x, joints.y);
        let relief = smoothstep(0.006, 0.019 + 0.52 * pixel, edge);
        let lip = hairline(min(tile.x, 1.0 - tile.y) - 0.025, 0.005, pixel * 0.49);
        let basalt = hash_cell(vec2<i32>(floor(brick)));
        stone = vec3<f32>(0.17, 0.156, 0.25) * (0.31 + 0.21 * grain + 0.21 * basalt
            + 0.42 * relief + 0.21 * lip + 0.12 * field.silt);
        stream = mix(vec3<f32>(0.32, 0.64, 1.0), vec3<f32>(0.84, 0.39, 1.0), field.hot);
    }
    return stone * (0.8 + light * 0.84) + stream * (bank * (0.06 + 0.65 * light));
}

// A brass double track joins the six real ornaments. The intervening
// marquetry uses round sun studs, twining stems or angular diamond cuts.
fn adventure_border(
    base: vec3<f32>, p: vec2<f32>, half: vec2<f32>, inset: f32, pixel: f32, region: f32,
) -> vec3<f32> {
    if (inset > 0.80) { return base; }
    let uv = p / max(half, vec2<f32>(1.0));
    let around = atan2(uv.y, uv.x) / TAU;
    let repeats = round(half.x + half.y) * 2.0;
    let arc = fract(around * repeats + 0.5) - 0.5;
    let c = inset - 0.335;
    let brass = vec3<f32>(0.91, 0.65, 0.32);
    let track = hairline(abs(c) - 0.244, 0.013, pixel);
    let gleam = 0.86 + 0.14 * sin(around * TAU * 8.0);
    var wood = vec3<f32>(0.30, 0.145, 0.092);
    var jewel = vec3<f32>(1.0, 0.55, 0.16);
    var motif = hairline(length(vec2<f32>(arc * 1.6, c)) - 0.145, 0.021, pixel);
    if (region > 0.5 && region < 1.5) {
        wood = vec3<f32>(0.07, 0.205, 0.151);
        jewel = vec3<f32>(0.32, 0.93, 0.71);
        motif = hairline(abs(c) - 0.147 * abs(cos(arc * TAU)), 0.013, pixel);
    } else if (region >= 1.5) {
        wood = vec3<f32>(0.148, 0.13, 0.24);
        jewel = vec3<f32>(0.76, 0.56, 1.0);
        motif = hairline(abs(arc) * 0.80 + abs(c) - 0.173, 0.014, pixel);
    }
    let gem = 1.0 - smoothstep(0.045, 0.068 + pixel, length(vec2<f32>(arc * 1.6, c)));
    let roll = clamp(1.0 + inset / max(params.rail, 0.01), 0.0, 1.0);
    var colour = mix(base, wood * (0.53 + 0.67 * roll), 0.50);
    colour = mix(colour, brass * gleam, track * 0.89 + motif * 0.48);
    colour = mix(colour, brass, hairline(inset + 0.155, 0.024, pixel) * 0.64);
    return mix(colour, jewel, gem);
}

// ---- Advent festive Christmas table (active only when theme.x == 1) ----
// Rich midnight-spruce velvet baize, crimson-mahogany & burnished-gold rail,
// delicate frost/snowflake corner filigree, and warm synced candlelight pools
// (ZERO Voronoi swamp veins).
const ADVENT_VELVET_DEEP: vec3<f32> = vec3<f32>(0.014, 0.058, 0.044);
const ADVENT_VELVET_MID: vec3<f32> = vec3<f32>(0.028, 0.108, 0.074);
const ADVENT_VELVET_WARM: vec3<f32> = vec3<f32>(0.044, 0.145, 0.098);
const ADVENT_CRIMSON_DARK: vec3<f32> = vec3<f32>(0.215, 0.022, 0.032);
const ADVENT_CRIMSON_LIP: vec3<f32> = vec3<f32>(0.425, 0.048, 0.060);
const ADVENT_GOLD: vec3<f32> = vec3<f32>(0.96, 0.78, 0.36);
const ADVENT_CANDLE: vec3<f32> = vec3<f32>(1.00, 0.66, 0.24);
const ADVENT_SNOW: vec3<f32> = vec3<f32>(0.93, 0.97, 1.00);
const ADVENT_FROST: vec3<f32> = vec3<f32>(0.68, 0.84, 0.90);

fn advent_strength() -> f32 {
    if (THEME == ADVENT) {
        return clamp(params.theme.y, 0.0, 1.0);
    }
    return 0.0;
}

/// Delicate 6-point winter snowflake motif centered at `local` (table units).
fn snowflake_motif(local: vec2<f32>, radius: f32, pixel: f32) -> f32 {
    let r = length(local);
    if (r > radius + pixel * 2.0) {
        return 0.0;
    }
    let a = atan2(local.y, local.x);
    let sector = abs(fract(a / (TAU / 6.0) + 0.5) - 0.5) * (TAU / 6.0);
    let q = vec2<f32>(cos(sector), sin(sector)) * r;
    // Main 6 spokes.
    let spoke = (1.0 - smoothstep(0.010, 0.022 + pixel * 0.5, q.y)) * (1.0 - smoothstep(radius * 0.88, radius, q.x));
    // Two pairs of V-shaped crystal barbs along each spoke.
    let b1 = abs((q.x - radius * 0.42) * 0.72 - q.y * 0.69);
    let barb1 = (1.0 - smoothstep(0.008, 0.018 + pixel * 0.45, b1))
        * smoothstep(radius * 0.36, radius * 0.42, q.x)
        * (1.0 - smoothstep(radius * 0.68, radius * 0.76, q.x));
    let b2 = abs((q.x - radius * 0.68) * 0.72 - q.y * 0.69);
    let barb2 = (1.0 - smoothstep(0.007, 0.016 + pixel * 0.45, b2))
        * smoothstep(radius * 0.62, radius * 0.68, q.x)
        * (1.0 - smoothstep(radius * 0.88, radius * 0.94, q.x));
    let core = 1.0 - smoothstep(radius * 0.12, radius * 0.20, r);
    return clamp(max(max(spoke, max(barb1, barb2)), core), 0.0, 1.0);
}

/// Lush plush winter-spruce velvet baize tabletop with crimson-velvet inner ribbon,
/// warm burnished-gold double stitched borders, and frost snowflake corner rosettes.
fn advent_felt_colour(
    base: vec3<f32>,
    table: vec2<f32>,
    half: vec2<f32>,
    inset: f32,
    pixel: f32,
    strength: f32,
) -> vec3<f32> {
    // Soft radial velvet sheen: slightly warmer evergreen velvet across the center,
    // plush dark spruce toward the outer edges (zero toxic veins!).
    let norm = table / max(half, vec2<f32>(1.0, 1.0));
    let radial = clamp(1.0 - dot(norm, norm) * 0.55, 0.0, 1.0);
    // Fine woven baize / velvet nap at two crisp textile scales.
    let weave_a = noise_at(table * 4.8 + vec2<f32>(5.3, 2.7));
    let weave_b = noise_at(table * 22.0 + vec2<f32>(17.1, 11.9));
    let twill = 0.5 + 0.5 * sin((table.x + table.y) * 28.0);
    let nap = 0.90 + 0.10 * weave_a + 0.045 * (weave_b - 0.5) + 0.018 * (twill - 0.5);

    var velvet = mix(ADVENT_VELVET_DEEP, ADVENT_VELVET_MID, smoothstep(0.0, 0.65, radial));
    velvet = mix(velvet, ADVENT_VELVET_WARM, smoothstep(0.55, 1.0, radial) * 0.45);
    velvet *= nap;

    // Gentle soft satin roll highlight right where the felt meets the crimson ribbon.
    let roll_sheen = (1.0 - smoothstep(0.0, 1.05, inset)) * 0.022;
    velvet += vec3<f32>(0.018, 0.042, 0.032) * roll_sheen * 12.0;

    // The border lies within two thirds of a unit of the rail.
    if (inset < 0.62 + pixel) {
        // Rich crimson velvet inner border ribbon hugging the burnished-gold rail.
        let ribbon = smoothstep(0.0, 0.06, inset) * (1.0 - smoothstep(0.40, 0.54, inset));
        let ribbon_nap = 0.92 + 0.12 * weave_b;
        velvet = mix(velvet, ADVENT_CRIMSON_LIP * 0.86 * ribbon_nap, ribbon * 0.82);

        // Warm burnished-gold stitched double borders framing the crimson velvet ribbon.
        let around = atan2(table.y / max(half.y, 1.0), table.x / max(half.x, 1.0)) / TAU + 0.5;
        let perim = around * (half.x + half.y) * 4.0;
        let outer_gold = hairline(inset - 0.08, 0.016, pixel);
        let inner_gold = hairline(inset - 0.50, 0.018, pixel);
        let stitch_dash = smoothstep(0.16, 0.28, fract(perim * 2.2)) * (1.0 - smoothstep(0.68, 0.80, fract(perim * 2.2)));
        let stitch_line = hairline(inset - 0.60, 0.010, pixel) * stitch_dash;
        velvet = mix(velvet, ADVENT_GOLD * 0.96, outer_gold * 0.72);
        velvet = mix(velvet, ADVENT_GOLD * 1.04, inner_gold * 0.80);
        velvet = mix(velvet, ADVENT_GOLD * 0.88, stitch_line * 0.58);

        // Delicate holly-gold herringbone weave running quietly inside the crimson ribbon.
        let rib_mid = smoothstep(0.16, 0.22, inset) * (1.0 - smoothstep(0.36, 0.42, inset));
        if (rib_mid > 0.001) {
            let holly_x = (fract(around * 64.0) - 0.5) * 2.0;
            let holly_y = (inset - 0.29) / 0.11;
            let sprig = 1.0 - smoothstep(0.12, 0.26, abs(abs(holly_x) + abs(holly_y) - 0.68));
            velvet = mix(velvet, ADVENT_GOLD * 0.92, sprig * rib_mid * 0.42);
        }
    }

    // Delicate frost-and-gold 6-point snowflake rosettes in the 4 outer corners (outside cards).
    let corner_anchor = max(half - vec2<f32>(params.corner + params.rail + 0.55), vec2<f32>(1.0));
    let corner_local = abs(table) - corner_anchor;
    if (length(corner_local) < 1.1 && inset > 0.54) {
        let flake = snowflake_motif(corner_local, 0.54, pixel);
        let flake_col = mix(ADVENT_FROST * 0.78, ADVENT_GOLD * 0.95, 1.0 - smoothstep(0.0, 0.24, length(corner_local)));
        velvet = mix(velvet, flake_col, flake * 0.54);
    }

    return mix(base, velvet, strength);
}

/// Shifts the padded rail into cozy mulled-wine crimson-mahogany with burnished gold trim.
fn advent_rail_colour(
    base: vec3<f32>,
    table: vec2<f32>,
    half: vec2<f32>,
    turn: f32,
    outer: f32,
    inset: f32,
    across: f32,
    pixel: f32,
    strength: f32,
) -> vec3<f32> {
    let hide = noise_at(table * vec2<f32>(2.4, 58.0) + 41.3);
    var rail = mix(ADVENT_CRIMSON_DARK, ADVENT_CRIMSON_LIP, turn * 0.84)
        + vec3<f32>((hide - 0.5) * 0.014);
    let bevel = hairline(-outer - 0.085, 0.022, pixel);
    let inner_bevel = hairline(inset + 0.065, 0.018, pixel);
    rail = mix(rail, ADVENT_GOLD * 0.95, bevel * 0.68);
    rail = mix(rail, ADVENT_GOLD * 1.04, inner_bevel * 0.74);
    // Subtle burnished gold studs along the rail center.
    let around = atan2(table.y / max(half.y, 1.0), table.x / max(half.x, 1.0)) / TAU + 0.5;
    let stud_u = (fract(around * 24.0) - 0.5) * 2.0;
    let stud_v = (across - 0.50) * 10.5;
    let stud = 1.0 - smoothstep(0.20, 0.34, length(vec2<f32>(stud_u, stud_v)));
    rail = mix(rail, ADVENT_GOLD * 1.06, stud * 0.55);
    return mix(base, rail, strength);
}

/// Festive golden winter-wreath collar around the central dial (strictly inside dial clearance).
fn advent_dial_collar(
    base: vec3<f32>,
    dial_p: vec2<f32>,
    dial_r: f32,
    dial_px: f32,
    strength: f32,
) -> vec3<f32> {
    if (dial_r < BEZEL_R - 0.04 || dial_r > FLAME_REACH + 0.16) {
        return base;
    }
    var col = base;
    let angle = atan2(dial_p.y, dial_p.x);
    let ring_a = hairline(dial_r - 1.465, 0.016, dial_px);
    let ring_b = hairline(dial_r - 1.585, 0.013, dial_px);
    col = mix(col, ADVENT_GOLD * 1.04, ring_a * 0.78 * strength);
    col = mix(col, ADVENT_GOLD * 0.88, ring_b * 0.64 * strength);
    // Subtle golden pine-wreath notches + 8 festive crimson holly berries.
    let band = smoothstep(1.47, 1.49, dial_r) * (1.0 - smoothstep(1.56, 1.58, dial_r));
    let leaves = 1.0 - smoothstep(0.10, 0.24, abs(sin(angle * 16.0)));
    col = mix(col, ADVENT_GOLD * 0.92, leaves * band * 0.42 * strength);
    let berry_a = abs(sin(angle * 4.0));
    let berry_d = berry_a * 4.2 + abs(dial_r - 1.525) * 12.0;
    let berry = 1.0 - smoothstep(0.30, 0.44, berry_d);
    col = mix(col, vec3<f32>(0.88, 0.16, 0.20), berry * 0.86 * strength);
    return col;
}

/// Warm flickering candlelight pools synchronized with the 6 real 3D candle clusters
/// (`table/deco.rs`: 4 corner rail shoulders + 2 midfield rail ledges) plus subtle
/// champagne-gold fairy sparkles along the outer evergreen border.
fn advent_atmosphere(
    table: vec2<f32>,
    half: vec2<f32>,
    inset: f32,
    t: f32,
    door: f32,
    strength: f32,
) -> vec3<f32> {
    let r_mid = max(params.corner - params.rail * 0.5, 0.25);
    // Match `table/deco.rs` candle cluster anchors (corner arcs at ~22 deg + midfield shoulders).
    let cx = max(half.x - params.corner + r_mid * 0.927, 1.0);
    let cy = max(half.y - params.corner + r_mid * 0.375, 1.0);
    let mx = max(half.x - params.rail * 0.5, 1.0);

    let c0 = distance(table, vec2<f32>(cx, cy));
    let c1 = distance(table, vec2<f32>(-cx, cy));
    let c2 = distance(table, vec2<f32>(cx, -cy));
    let c3 = distance(table, vec2<f32>(-cx, -cy));
    let m0 = distance(table, vec2<f32>(mx, 0.0));
    let m1 = distance(table, vec2<f32>(-mx, 0.0));

    let f0 = 0.86 + 0.14 * sin(t * 3.1 + 0.4) * cos(t * 1.9 + 1.1);
    let f1 = 0.86 + 0.14 * sin(t * 2.7 + 2.1) * cos(t * 2.1 + 0.3);
    let f2 = 0.86 + 0.14 * sin(t * 3.3 + 4.0) * cos(t * 1.7 + 2.7);
    let f3 = 0.86 + 0.14 * sin(t * 2.9 + 5.3) * cos(t * 2.2 + 3.9);
    let fm0 = 0.88 + 0.12 * sin(t * 2.6 + 1.3) * cos(t * 1.8 + 4.4);
    let fm1 = 0.88 + 0.12 * sin(t * 2.8 + 3.7) * cos(t * 2.0 + 0.9);

    let candles = exp(-c0 * 0.52) * f0
        + exp(-c1 * 0.52) * f1
        + exp(-c2 * 0.52) * f2
        + exp(-c3 * 0.52) * f3
        + (exp(-m0 * 0.56) * fm0 + exp(-m1 * 0.56) * fm1) * 0.85;

    let finale_boost = 1.0 + 0.25 * smoothstep(18.0, 24.0, door);
    let rim_glow = exp(-max(inset, 0.0) * 1.85) * (0.92 + 0.08 * sin(t * 1.3));
    var emit = to_linear(ADVENT_CANDLE) * (candles * 0.105 * finale_boost + rim_glow * 0.018);

    if (inset > 0.05) {
        // Gentle champagne-gold & snow-frost fairy twinkles along the outer border only.
        let border_band = 1.0 - smoothstep(0.45, 3.8, inset);
        let fairy_uv = table * 0.92;
        let f_cell = vec2<i32>(floor(fairy_uv));
        let f_seed = hash_cell(f_cell);
        if (f_seed > 0.76 && border_band > 0.01) {
            let f_pos = vec2<f32>(
                hash_cell(f_cell + vec2<i32>(17, 31)),
                hash_cell(f_cell + vec2<i32>(43, 11)),
            );
            let d = distance(fract(fairy_uv), f_pos);
            let twinkle = 0.35 + 0.65 * pow(0.5 + 0.5 * sin(t * (1.4 + f_seed * 1.6) + f_seed * TAU), 2.0);
            let spark = (1.0 - smoothstep(0.008, 0.064, d)) * twinkle * border_band;
            let warm_or_frost = mix(to_linear(ADVENT_GOLD), to_linear(ADVENT_SNOW), step(0.87, f_seed));
            emit += warm_or_frost * spark * 0.20 * finale_boost;
        }
    }
    return emit * strength;
}

/// The lamp at a point of the rail. It enters at the active seat's own edge
/// and runs round the rail, so combat begins on the attacker's side of the
/// table and reaches the defender — the seam between the two is the moment
/// itself, not an ornament that is always there.
fn lamp_at(table: vec2<f32>) -> vec3<f32> {
    let along = dot(table - params.source.xy, params.source.zw) / max(params.span.y, 1.0);
    let near_bank = 1.0 - smoothstep(-0.15, 0.85, along);
    let reach = mix(0.40, 1.0, near_bank);

    // Energy to the fourth, and that is what lets combat bloom while a main
    // phase stays a quiet amber line. `phase_light` grades its lamps the way
    // a colour is graded — by eye, on a screen — so the step from a main
    // phase (0.16) to combat damage (1.0) is a factor of six in a
    // display-referred number and nearer forty in light. Squaring alone was
    // tried and does the loud end but not the quiet one: untap grades at 0.45,
    // which squares to 0.20, and at 0.20 the table was the brightest thing on
    // itself in the step where nothing whatever happens.
    let e2 = params.wash.a * params.wash.a;
    let energy = max(e2 * e2, RESTING);
    let tint = smoothstep(0.02, 0.30, energy);
    let lamp = to_linear(mix(RAIL_LIGHT, params.wash.rgb, tint));

    // A slow pulse travelling round the rail, so the table is alive without
    // ever being a thing that moves while a card is being read.
    let turn = atan2(table.y, table.x) / TAU;
    let pulse = 0.5 + 0.5 * sin(
        turn * TAU * PULSE_TURNS - globals.time * params.motion * PULSE_SPEED
    );

    return lamp * energy * params.gain * reach * (0.62 + 0.38 * pulse);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Table space out of the world position, rather than the mesh's own uv.
    // The uv origin is a convention of whichever builder made the mesh, and a
    // wrong guess about it mirrors the whole field — invisible at two seats,
    // because a duel is symmetric about both axes, and wrong at three.
    // `to_world` is `(x, height, -y)`, so this is exactly its inverse.
    // The tear's parts (`rift.w`, `table::pieces`): a piece's cut face, its
    // rim's wall and its seam each by their own branch, told apart by the
    // uv (a slab's never leaves 0 to 1), and the void by its own. The whole
    // slab (`w = 0`) takes none of them.
    var table = vec2<f32>(in.world_position.x, -in.world_position.z);
    // A piece of a tearing table, or the dial lifted off it, is drawn in its
    // own frame, out of the mesh's uv: the same table coordinates as the
    // world's while it stands where the slab does, and carried with it as it
    // slides, turns and lifts.
    if (params.rift.w > 0.5) {
        table = vec2<f32>((in.uv.x - 0.5) * params.span.x, (0.5 - in.uv.y) * params.span.y);
    }
    // Derivatives precede every return: a return under a per-pixel condition
    // (the piece's uv below) leaves the rest in non-uniform control flow,
    // where WebGPU refuses `fwidth` and the whole pipeline with it.
    let table_x = dpdx(table);
    let table_y = dpdy(table);
    let footprint = abs(table_x) + abs(table_y);
    // The channels' field and how it changes from pixel to pixel, here for
    // the same reason: the banks are shaded by its slope. A table all in
    // Advent's velvet has none.
    let advent = advent_strength();
    let grid = on_the_grid(table);
    var veins = Veins(vec2<f32>(0.0), 1e3, 0.0, 0.0, 0.0, 0.0);
    if (THEME != PLANE && advent < 1.0) {
        let baked_cut = textureSample(cut_field, warp_sampler, grid).x;
        if (is_baked(grid)) {
            veins = baked_veins(grid, baked_cut);
        } else {
            veins = veins_at(table);
        }
    }
    let pace = Pace(table_x, table_y, vec2<f32>(dpdx(veins.cut), dpdy(veins.cut)));
    let piece = params.rift.w > 0.5 && params.rift.w < 1.5;
    if (piece && in.uv.x > 1.5) {
        if (in.uv.x > 5.5) {
            return seam_strip(in.uv);
        }
        if (in.uv.x > 3.5) {
            return piece_wall(in.uv, in.world_normal);
        }
        return cut_face(in.uv);
    }
    if (params.rift.w > 1.5 && params.rift.w < 2.5) {
        return void_floor(in.uv);
    }
    let pixel = max(length(footprint), 0.001);
    let half = params.span * 0.5;

    // The apron: the wall of the slab. Told apart by its normal, which is the
    // only face that does not point up.
    if (in.world_normal.y < 0.5) {
        let drop = clamp(-in.world_position.y / max(params.thickness, 1e-3), 0.0, 1.0);
        // A little brighter on the near side, which is the one edge of a
        // table anybody ever sees at this camera.
        let faces = clamp(in.world_normal.z * 0.5 + 0.5, 0.0, 1.0);
        var wall_lit = apron_lit(table, drop, faces);
        if (advent > 0.001) {
            let warm_wall = to_linear(ADVENT_CRIMSON_DARK * (0.45 + 0.35 * faces) * (1.0 - drop * 0.55));
            wall_lit = mix(wall_lit, warm_wall, advent * 0.72);
        }
        return vec4<f32>(wall_lit, 1.0);
    }

    // One field decides the whole top. `outer` is the mesh's own boundary
    // (zero at its edge); the felt is that shape inset by one rail.
    let outer = sd_round_box(table, half, params.corner);
    let edge = outer + params.rail;
    // How far inside the cloth a point is, in table units. Positive on felt.
    let inset = -edge;

    var colour: vec3<f32>;
    var lamp_here = 0.0;

    if (inset > 0.0) {
        // The cloth, and the crest of the roll it runs over at the edge:
        // brighter towards the boundary, not darker. `FELT_DEEP` is still the
        // shadow the middle of a big table falls into — that is the lamp
        // below — and no longer a ring painted round the play area.
        let crest = 1.0 - smoothstep(0.0, ROLL, inset);
        if (THEME == PLANE) {
            // The common rim, engravings and bezel take display colours.
            colour = sqrt(world_at(table)) + vec3<f32>(crest * ROLL_LIGHT);
        } else if (advent < 1.0) {
            let to_eye = normalize(view.world_position - in.world_position.xyz);
            // The glass's own reflection: one broad band, and more of the sky
            // the flatter the glass is seen, which is the far side of the
            // table (the power of one and a half).
            let band = (table.y + table.x * 0.28 + 2.5) * 0.23;
            let flat_on = 1.0 - clamp(to_eye.y, 0.0, 1.0);
            let sheen = exp(-band * band) + 0.9 * flat_on * sqrt(flat_on);
            colour = glass_at(table, veins, pace, to_eye, pixel, sheen) + vec3<f32>(crest * ROLL_LIGHT);
        }
        if (THEME == ADVENTURE) {
            colour = adventure_felt(colour, veins, table, pixel, params.theme.z);
        } else if (advent > 0.001) {
            colour = advent_felt_colour(colour, table, half, inset, pixel, advent);
        }
        // A hair of the lamp spills off the rail onto the cloth beside it,
        // and no further. Without it the rail reads as a sticker.
        lamp_here = crest * 0.35;
    } else {
        // The roll: it leaves the cloth at the cloth's own height and turns
        // down and outward to meet the apron, so the light on it sits at the
        // **inner** edge and everything after that is falling away. A rail
        // crowned in its own middle draws a bead all the way round, which is
        // a picture frame with the felt inside it; a roll that only ever
        // falls is an edge the felt runs over.
        let across = clamp(-inset / max(params.rail, 1e-3), 0.0, 1.0);
        // A quarter circle's cosine rather than a straight ramp: the surface
        // is turning away from the eye, and a linear fall reads as a chamfer
        // cut at forty-five degrees.
        let turn = sqrt(max(1.0 - across * across, 0.0));
        let hide = noise_at(table * vec2<f32>(1.8, 72.0) + 41.3);
        colour = mix(RAIL_HIDE, RAIL_LIP, turn * 0.75) + vec3<f32>((hide - 0.5) * 0.018);
        let bevel = hairline(-outer - 0.09, 0.018, pixel);
        let inner_bevel = hairline(inset + 0.07, 0.012, pixel);
        colour += ENGRAVING * (bevel * 0.45 + inner_bevel * 0.25);
        if (THEME == RANKED) {
            colour = ranked_rail(
                colour,
                table,
                half,
                outer,
                inset,
                across,
                turn,
                pixel,
                params.theme.z,
                globals.time * params.motion,
            );
        } else if (advent > 0.001) {
            colour = advent_rail_colour(colour, table, half, turn, outer, inset, across, pixel, advent);
        }
        lamp_here = 0.20 + 0.45 * turn;
    }

    // Twin engraved circuits frame the playfield, outside the cards. Their
    // colour stays in place while a slow change in luminosity reveals depth.
    // Ranked games replace these with machined league filigree, corner brackets
    // and midfield escutcheons; Advent gilds them in winter gold & crimson;
    // Standard (`theme.x <= 0.5`) stays untouched.
    if (THEME == ADVENTURE) {
        colour = adventure_border(colour, table, half, inset, pixel, params.theme.z);
    } else if (THEME == RANKED) {
        colour = ranked_filigree(
            colour,
            table,
            half,
            inset,
            pixel,
            params.theme.z,
            globals.time * params.motion,
        );
    } else if (advent <= 0.001 && abs(inset - 0.255) < 0.085 + pixel) {
        // Only the band the two circuits and the etching between them lie
        // in; the rest of the table has no bearing to work out.
        let circuit = hairline(inset - 0.19, 0.012, pixel);
        let outer_circuit = hairline(inset - 0.32, 0.008, pixel);
        let around = atan2(table.y / half.y, table.x / half.x) / TAU + 0.5;
        let jewel = inlay_colour(around);
        let glint = 0.70 + 0.30 * sin(around * TAU * 2.0 - globals.time * params.motion * 0.22);
        let section = fract(around * 60.0);
        let etch = smoothstep(0.10, 0.20, section) * (1.0 - smoothstep(0.65, 0.75, section));
        colour = mix(colour, ENGRAVING, outer_circuit * 0.28);
        colour = mix(colour, jewel, circuit * glint * 0.55);
        colour += ENGRAVING * etch * hairline(inset - 0.255, 0.035, pixel) * 0.13;
    }

    // The dial is drawn in its own units: the table point over its scale
    // (`baylee_client_core::dial::scale_for`), so it grows with the free
    // middle of the table and every part of it with it.
    let radius = length(table);
    let scale = max(params.pulse.z, 1.0);
    // A phone's table has no dial (`dial::stands`): its scale is negative
    // there, and every point lies outside it.
    let dial_r = select(1000.0, radius / scale, params.pulse.z >= 0.0);
    let dial_p = table / scale;
    let dial_px = pixel / scale;
    if (dial_r < DIAL_CUT && inset > 0.0) {
        // The bezel, cut into the cloth: low contrast and static — a spinning
        // bezel under two hands is a clock with a loose dial (DESIGN-v7 §3.2).
        if dial_r < BEZEL_R + 0.05 {
            colour = bezel(colour, dial_p, dial_r, dial_px);
        }
        if (THEME == RANKED) {
            colour = ranked_dial_collar(colour, dial_p, dial_r, dial_px, params.theme.z, globals.time * params.motion);
        } else if (advent > 0.001) {
            colour = advent_dial_collar(colour, dial_p, dial_r, dial_px, advent);
        }
        // The wheel's ring, in worn gold: a hairline in the cloth, sharper
        // than the quad it once was and **underneath** the stones, because a
        // ring blended over one etches it. Its wear is only worked out where
        // the ring is.
        let ring = hairline(dial_r - 1.03, 0.017, dial_px);
        if (ring > 0.0) {
            colour = mix(colour, GILT * (0.80 + 0.20 * noise_at(dial_p * 6.0)), ring * 0.85);
        }
    }

    // The lamp reaches the table's own colour and stops there: the phase
    // light is something the table *emits*, and a step that dimmed towards
    // the ends of the slab would be saying something untrue about the turn.
    var lit = vec3<f32>(0.0);
    if (THEME == PLANE && inset > 0.0) {
        lit = colour * colour;
    } else {
        lit = under_sky(under_lamp(to_linear(colour), table));
    }

    // The firewheel, inside its own reach and nowhere else. The branch is
    // the budget as well as the shape: five flames cost nothing at all over
    // the other 99% of a thirty-five-unit slab.
    //
    // It is applied to *lit* cloth rather than to `colour`, which is not a
    // detail — a flame is something the table emits, so a white one would go
    // blue at night if it were graded by the sky like the cloth under it.
    if dial_r < FLAME_REACH && !piece {
        let t = mix(STILL_AT, globals.time, params.motion);
        lit = firewheel(lit, dial_p, dial_px, t);
        lit = clock_face(lit, dial_p, dial_r, dial_px, t);
    }
    // A piece of a tearing table: the dial has been lifted off it whole, and
    // what is left is its bed — the cloth sunk in shadow inside a gilt
    // hairline.
    if (piece && dial_r < DIAL_R + dial_px) {
        let bed = 1.0 - smoothstep(DIAL_R - dial_px, DIAL_R + dial_px, dial_r);
        lit = mix(lit, lit * 0.18, bed);
        lit = mix(lit, to_linear(GILT) * 0.5, hairline(dial_r - DIAL_R, 0.012, dial_px));
    }
    var festive = vec3<f32>(0.0);
    if (advent > 0.001) {
        let t_adv = mix(STILL_AT, globals.time, params.motion);
        festive = advent_atmosphere(table, half, inset, t_adv, params.theme.z, advent);
    } else if (THEME == RANKED) {
        let t_rk = mix(STILL_AT, globals.time, params.motion);
        festive = ranked_atmosphere(table, half, inset, dial_r, params.theme.z, t_rk);
    }
    // The lamp burns on the rail and the cloth's rolled edge; the slab inside
    // them has none of it.
    if (lamp_here > 0.0) {
        lit += lamp_at(table) * lamp_here;
    }
    return vec4<f32>(lit + festive, 1.0);
}
