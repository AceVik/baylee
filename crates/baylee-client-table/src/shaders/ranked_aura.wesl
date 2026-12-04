// Animated shader surface for Ranked matchmaking search, league-adaptive queue
// CTA, match-found celebration, disabled/recover calm frame, and leaderboard
// podium highlights:
//   mode 0 = Searching / In Queue (rising arcane/ember sparks + scanning light ribbon)
//   mode 1 = Match Found (converging golden/league halo burst + radiant sweep)
//   mode 2 = Leaderboard podium / self-row metallic shimmer
//   mode 3 = Queue CTA ("Gegner suchen"): an enamel plaque in its metal frame,
//            lit by the league's light (`plaque`)
//   mode 4 = the same plaque asleep (disabled / recover): its shade and a
//            trace of its light, nothing that moves
//
// Uniforms only; respects `motion == 0.0` (reduce_motion) by holding a clean
// static composition with zero time animation.

import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client_table::shaders::noise::hash2;

struct RankedAuraParams {
    /// Primary glow colour (linear RGB; alpha unused).
    accent: vec4<f32>,
    /// Secondary rim/flare/gem colour (linear RGB; alpha unused).
    secondary: vec4<f32>,
    /// 0 = search, 1 = found, 2 = podium, 3 = queue CTA, 4 = disabled/recover.
    mode: f32,
    /// Overall intensity multiplier (0.0..1.5).
    intensity: f32,
    /// 1.0 = animated, 0.0 = static (reduce_motion).
    motion: f32,
    /// The hover's warmth (0.0..1.0): it fades light in and never sets a
    /// pace.
    boost: f32,
    /// How far a press has pushed the face in (0.0..1.0).
    press: f32,
    /// A click's flare: 1.0 at the click, falling to 0.0.
    pulse: f32,
    /// Physical pixels per logical pixel, so the plaque's details keep their
    /// size on every screen.
    scale: f32,
    /// Padding to the 16-byte boundary a uniform needs.
    pad: f32,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: RankedAuraParams;

const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;

// Each column has a single spark/ember with its own height, speed and life.
// The two layers use offset columns so their points do not rise in rows.
fn embers(uv: vec2<f32>, size: vec2<f32>, t: f32, layer: f32) -> f32 {
    let columns = 7.0 + layer * 3.0;
    let drift = sin(uv.y * 8.0 + layer * 3.1 + t * 0.32) * 0.035;
    let across = (uv.x + drift) * columns + layer * 0.5;
    let seed = fract((floor(across) + layer * 17.0 + 1.0) * 0.618034);
    let age = fract(seed * 1.71 + t * (0.08 + seed * 0.045));
    let y = 0.92 - age * (0.70 + seed * 0.14);
    let side = across - floor(across) - 0.25 - seed * 0.5;
    let pixel = vec2<f32>(side * size.x / columns, (uv.y - y) * size.y);
    let radius = length(pixel);
    let life = smoothstep(0.0, 0.20, age) * (1.0 - smoothstep(0.55, 1.0, age));
    let core = 1.0 - smoothstep(0.65, 1.65, radius);
    let glow = 1.0 - smoothstep(1.0, 5.2, radius);
    return (core * 0.40 + glow * 0.13) * life;
}

// Mode 0: Searching / In Queue — arcane/ember firelight, rising sparks, weaving
// ribbons, and a smooth horizontal scanning light ribbon.
fn search_aura(uv: vec2<f32>, size: vec2<f32>, t: f32, edge: f32, motion: f32) -> vec2<f32> {
    let breath = 0.5 + 0.5 * sin(t * 0.95);
    let focus = vec2<f32>(0.50 + 0.08 * sin(t * 0.52), 1.03);
    let hearth = 1.0 - smoothstep(0.0, 0.96, length((uv - focus) * vec2<f32>(1.14, 1.02)));
    let envelope = sin(PI * uv.x);
    let sweep = sin(uv.x * PI * 1.55 + t * 0.40);
    let ribbon_y = 0.76 - envelope * 0.24 + sweep * 0.09;
    let sash = 1.0 - smoothstep(0.0, 0.12, abs(uv.y - ribbon_y));
    let thread_y = 0.80 - envelope * 0.18 - sweep * 0.10;
    let thread = 1.0 - smoothstep(0.004, 0.044, abs(uv.y - thread_y));
    let vapor = (sash * 0.10 + thread * 0.07) * envelope;

    // Smooth scanning light ribbon sweeping back and forth across the search frame.
    let scan_x = 0.50 + 0.44 * sin(t * 1.12);
    let scan_band = exp(-pow((uv.x - scan_x) / 0.13, 2.0))
        * (0.13 + 0.06 * breath)
        * (0.35 + 0.65 * motion);
    let scan_core = exp(-pow((uv.x - scan_x) / 0.032, 2.0)) * 0.12 * motion;

    let sparks = embers(uv, size, t * 1.05, 0.0) + embers(uv, size, t * 0.92, 1.0);
    let rim = edge * edge * (0.095 + 0.055 * breath);
    let wash = hearth * hearth * (0.21 + 0.06 * breath);
    let total = wash + vapor + scan_band + scan_core + rim + sparks;
    let mix_t = vapor * 2.8 + sparks * 3.0 + scan_core * 4.0 + scan_band * 1.6;
    return vec2<f32>(total, mix_t);
}

// ---------------------------------------------------------------------------
// The queue's plaque (modes 3 and 4).
//
// Everything on it that moves is a phase of the clock over a constant, read
// in `plaque_clock` and `plaque_motes`, which know nothing of the pointer.
// `plaque` draws from those phases and has no clock of its own: the hover
// (`boost`), the press and the click only fade light in and out. The sheen's
// pace once followed `boost`, and the clock times a factor that was easing
// threw the band to another place on every frame of the ease, in and out:
// the flicker under the pointer (owner, 04.12.2026).
//
// Each period divides the hour `globals.time` wraps at, so no phase jumps
// at the wrap either (`the_plaque_s_clock_wraps_unseen`).

/// The hearth's and the channel's slow breath, in seconds.
const BREATH_PERIOD: f32 = 6.0;
/// The resting sheen: one pass, then a wait off the face.
const SHEEN_PERIOD: f32 = 6.0;
/// The hover's sheen, the same band at a brisker turn.
const SURGE_PERIOD: f32 = 2.4;
/// One lap of the frame for the hover's two glints.
const LAP_PERIOD: f32 = 7.2;
/// Where on its lap the first glint rests while nothing may move: on the
/// head, left of the middle. The other rests half a lap on, on the foot.
const GLINT_REST: f32 = 0.08;
/// The corner jewels wink in turn, one round in this time.
const WINK_PERIOD: f32 = 4.8;
/// The share of its period a sheen spends crossing the face.
const SHEEN_CROSSING: f32 = 0.45;
const SURGE_CROSSING: f32 = 0.5;
/// How far the sheen leans, and how far off the face it starts and ends, in
/// the face's heights: far enough that it is unseen where it turns round.
const SHEEN_SLANT: f32 = 0.42;
const SHEEN_LEAD: f32 = 1.3;
/// Where the two sheens stand while nothing may move, in the face's widths:
/// either side of the words, never on them.
const SHEEN_REST: f32 = 0.22;
const SURGE_REST: f32 = 0.80;
/// A mote's climbs an hour: a whole number for every column, so the clock's
/// wrap moves none of them.
const MOTE_CLIMBS: f32 = 400.0;
const MOTE_CLIMB_STEP: f32 = 80.0;
/// The engraving under the enamel: how many rays to a full turn, and how far
/// below the plaque's middle they meet, in its heights.
const RAYS: f32 = 240.0;
const RAY_FOCUS: f32 = 3.0;
/// The channel between the frame and the inner hairline, in logical pixels
/// (`queue::CTA_HAIRLINE_INSET`), where the rim's light and the glints lie.
const CHANNEL: f32 = 3.5;
/// A corner stud's centre from the plaque's corner, in logical pixels
/// (`queue::cta_stud_centre`).
const STUD: f32 = 9.75;

/// Where everything that moves on the plaque stands.
struct PlaqueClock {
    /// 0..1 and back, slowly.
    breath: f32,
    /// How far the resting sheen has crossed, 0..1; it waits at 1.
    sheen: f32,
    /// The same for the hover's sheen.
    surge: f32,
    /// The glints' lap, 0..1.
    lap: f32,
    /// The jewels' round, 0..1.
    wink: f32,
}

fn plaque_clock(t: f32) -> PlaqueClock {
    var clock: PlaqueClock;
    clock.breath = 0.5 - 0.5 * cos(TAU * t / BREATH_PERIOD);
    clock.sheen = clamp(fract(t / SHEEN_PERIOD) / SHEEN_CROSSING, 0.0, 1.0);
    clock.surge = clamp(fract(t / SURGE_PERIOD + 0.5) / SURGE_CROSSING, 0.0, 1.0);
    clock.lap = fract(t / LAP_PERIOD);
    clock.wink = fract(t / WINK_PERIOD);
    return clock;
}

fn bell(x: f32) -> f32 {
    return exp(-x * x);
}

/// Motes of light climbing the plaque, one to a column and two layers of
/// columns: each with its own pace, sway, girth and place in its climb.
/// `at` and `size` are in logical pixels.
fn plaque_motes(at: vec2<f32>, size: vec2<f32>, t: f32) -> f32 {
    var sum = 0.0;
    for (var layer = 0; layer < 2; layer++) {
        let l = f32(layer);
        let pitch = 27.0 + 12.0 * l;
        let shift = 0.37 * l;
        let column = floor(at.x / pitch + shift);
        // A mote near its column's edge shows in the next column too.
        for (var n = -1; n <= 1; n++) {
            let id = column + f32(n);
            let seed = hash2(vec2<f32>(id, 3.0 + 11.0 * l));
            let turn = hash2(vec2<f32>(id, 57.0 + 5.0 * l));
            let climbs = MOTE_CLIMBS + MOTE_CLIMB_STEP * floor(seed * 5.0);
            let age = fract(turn + t * climbs / 3600.0);
            let sway = sin(TAU * (age + seed)) * 2.6;
            let x = (id + 0.5 - shift + (seed - 0.5) * 0.5) * pitch + sway;
            let y = size.y * (1.05 - 1.10 * age);
            let off = at - vec2<f32>(x, y);
            let girth = 0.75 + 0.85 * turn;
            let life = smoothstep(0.0, 0.24, age) * (1.0 - smoothstep(0.48, 0.96, age));
            let r2 = dot(off, off) / (girth * girth);
            sum += (exp(-r2) * 0.60 + exp(-r2 / 9.0) * 0.20) * life;
        }
    }
    return sum;
}

/// How far round the node's rounded outline the point nearest `p` lies, in
/// the pixels `p` is in: clockwise from the left end of the top edge. True
/// wherever `p` is nearer the outline than the corner radius, which is where
/// anything that runs along the outline is drawn.
fn outline_at(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let a = half.x - r;
    let b = half.y - r;
    let quarter = 0.5 * PI * r;
    let ax = abs(p.x) - a;
    let ay = abs(p.y) - b;
    if ax > 0.0 && ay > 0.0 {
        // A corner: by the angle about its centre, from the edge the
        // outline leaves to the edge it joins.
        if p.y < 0.0 {
            if p.x > 0.0 {
                return 2.0 * a + r * atan2(ax, ay);
            }
            return 4.0 * a + 4.0 * b + 3.0 * quarter + r * atan2(ay, ax);
        }
        if p.x > 0.0 {
            return 2.0 * a + 2.0 * b + quarter + r * atan2(ay, ax);
        }
        return 4.0 * a + 2.0 * b + 2.0 * quarter + r * atan2(ax, ay);
    }
    if ay >= ax {
        if p.y < 0.0 {
            return p.x + a;
        }
        return 2.0 * a + 2.0 * b + 2.0 * quarter + (a - p.x);
    }
    if p.x > 0.0 {
        return 2.0 * a + quarter + (p.y + b);
    }
    return 4.0 * a + 2.0 * b + 3.0 * quarter + (b - p.y);
}

/// The engraving under the enamel, as a jeweller cuts it before the enamel is
/// laid: fine rays fanned from the hearth below the foot. 1 on a ridge, 0 in
/// a groove, and 0.5 (no engraving at all) wherever the rays would stand
/// closer than a screen can draw them, so they never shimmer.
fn engraving(p: vec2<f32>, size: vec2<f32>, px: f32) -> f32 {
    let from_focus = vec2<f32>(p.x, p.y - size.y * RAY_FOCUS);
    let pitch = length(from_focus) * TAU / RAYS * px;
    let wave = 0.5 + 0.5 * cos(atan2(from_focus.x, -from_focus.y) * RAYS);
    return mix(0.5, wave * wave, smoothstep(2.6, 5.0, pitch));
}

/// One layer of light, or of shade, over what is already laid: `under` is
/// premultiplied.
fn over(under: vec4<f32>, colour: vec3<f32>, weight: f32) -> vec4<f32> {
    let w = clamp(weight, 0.0, 1.0);
    return vec4<f32>(under.rgb * (1.0 - w) + colour * w, under.a * (1.0 - w) + w);
}

/// The queue's plaque: enamel lying a little below its metal frame, lit from
/// its foot by the league's hearth and from its head by the room.
///
/// At rest the hearth breathes, a sheen crosses now and then, a few motes
/// climb its flanks and the corner jewels hold a glow. Under the pointer
/// (`boost`) the channel round it fills with light and two glints run the
/// frame, the hearth spreads along the foot, the sheen comes round briskly
/// and the jewels wink in turn. A press pushes the head under the frame's
/// shadow and fans the hearth, and as the click's energy falls one ring
/// goes out from the middle. Asleep (`awake` 0) it keeps its shade and a
/// trace of its light, and nothing moves.
///
/// Lengths are logical pixels; the result is premultiplied.
fn plaque(
    uv: vec2<f32>,
    p: vec2<f32>,
    size: vec2<f32>,
    d: f32,
    r: f32,
    clock: PlaqueClock,
    motes: f32,
    awake: f32,
) -> vec4<f32> {
    let half = size * 0.5;
    let aspect = size.x / size.y;
    let depth = max(-d, 0.0);
    let top = 1.0 - uv.y;
    let hover = params.boost * awake;
    let press = params.press * awake;
    let pulse = params.pulse * awake;
    let moving = params.motion * awake;
    let gain = params.intensity;
    let ember = params.accent.rgb;
    let gem = params.secondary.rgb;
    let hot = mix(gem, vec3<f32>(1.0, 1.0, 1.0), 0.5);

    var lit = vec4<f32>(0.0, 0.0, 0.0, 0.0);

    // Shade first: it gathers along the frame, deepest at the foot. Under
    // the pointer it reaches further in, so the face keeps its depth at the
    // edge while the frame lights; a press pushes the plaque in, and the
    // frame's shadow falls onto its head.
    let recess = exp(-depth / 7.0) * (0.10 + 0.17 * uv.y)
        + hover * exp(-depth / 13.0) * 0.20
        + press * (exp(-uv.y * 7.0) * 0.46 + exp(-depth / 6.0) * 0.14);
    lit = over(lit, vec3<f32>(0.0, 0.0, 0.0), recess);

    // The hearth: the league's light rising from the foot. Under the pointer
    // it spreads along the foot instead of climbing, so the words keep the
    // dark enamel they are read against, and a click fans it.
    let from_hearth = (uv - vec2<f32>(0.5, 1.06)) * vec2<f32>(1.08, 1.36);
    let hearth = exp(-length(from_hearth) * 2.25);
    let from_foot = (uv - vec2<f32>(0.5, 1.10)) * vec2<f32>(0.52, 2.5);
    let footlight = exp(-length(from_foot) * 2.25);
    lit = over(
        lit,
        ember,
        (hearth * (0.19 + 0.05 * clock.breath * moving + 0.05 * hover + 0.08 * pulse)
            + footlight * (0.19 * hover + 0.26 * pulse))
            * gain,
    );

    // A breath of the hearth's light behind the words under the pointer.
    let from_words = vec2<f32>(p.x / (size.x * 0.28), (uv.y - 0.60) / 0.50);
    let bloom = exp(-dot(from_words, from_words));
    lit = over(lit, mix(ember, gem, 0.30), bloom * 0.02 * hover * gain);

    // The room's light on the head.
    lit = over(
        lit,
        gem,
        exp(-uv.y * 5.2) * (0.07 + 0.02 * hover) * (1.0 - 0.7 * press) * gain,
    );

    // The sheen: a leaning band that crosses and then waits off the face,
    // and under the pointer a brisker one with a bright core and a fine
    // line running ahead of it.
    let along = uv.x * aspect + (0.5 - uv.y) * SHEEN_SLANT;
    let run = aspect + 2.0 * SHEEN_LEAD;
    let sheen_at = mix(SHEEN_REST * aspect, clock.sheen * run - SHEEN_LEAD, moving);
    let surge_at = mix(SURGE_REST * aspect, clock.surge * run - SHEEN_LEAD, moving);
    let from_surge = along - surge_at;
    let surge = bell(from_surge / 0.11) * 0.28
        + bell(from_surge / 0.40) * 0.10
        + bell((from_surge - 0.36) / 0.045) * 0.13;
    let calm = bell((along - sheen_at) / 0.36) * mix(0.6, 1.0, moving);
    let sheen = (calm * (0.11 + 0.03 * hover) + surge * hover) * awake;
    lit = over(lit, gem, sheen * gain);

    // The engraving under the enamel: its grooves a shade darker, its ridges
    // a shade lighter, and bright where a sheen is crossing them.
    let on_enamel = smoothstep(CHANNEL + 1.0, CHANNEL + 6.0, depth);
    let ridge = engraving(p, size, max(params.scale, 0.25));
    lit = over(lit, vec3<f32>(0.0, 0.0, 0.0), (1.0 - ridge) * 0.05 * on_enamel);
    lit = over(
        lit,
        gem,
        ridge * (0.022 + 0.02 * hover + (calm * 0.16 + surge * hover * 0.6) * awake)
            * on_enamel
            * gain,
    );

    // The channel between the frame and the hairline holds light, most at
    // the head, and it washes a little way onto the enamel.
    let in_channel = bell((depth - 0.5 * CHANNEL) / (0.42 * CHANNEL));
    let rim = in_channel * (0.07 + 0.15 * top * top + 0.04 * clock.breath * moving)
        * (1.0 + 1.8 * hover + 1.5 * pulse)
        + exp(-depth / 9.0) * (0.03 + 0.07 * hover) * (0.45 + 0.55 * top);
    lit = over(lit, mix(ember, gem, 0.55 + 0.35 * hover), rim * gain);

    // Two glints run the frame under the pointer, half a lap apart, each a
    // bright head with a tail behind it, at one pace round edge and corner.
    // Held still they rest on the head's left and the foot's right.
    let lap = 4.0 * (half.x + half.y) - (8.0 - TAU) * r;
    let here = outline_at(p, half, r);
    let lap_at = mix(GLINT_REST, clock.lap, moving);
    var glints = 0.0;
    for (var k = 0; k < 2; k++) {
        let head_at = fract(lap_at + 0.5 * f32(k)) * lap;
        let behind = fract((head_at - here) / lap) * lap;
        glints += bell(min(behind, lap - behind) / 6.0)
            + exp(-behind / 54.0) * (1.0 - exp(-behind / 5.0)) * 0.62;
    }
    let on_frame = (in_channel * 0.95 + exp(-depth / 5.0) * 0.30)
        * (1.0 - smoothstep(0.7 * r, r, depth));
    lit = over(lit, hot, glints * on_frame * hover * (0.55 + 0.45 * moving) * gain);

    // The corner jewels: a glow each, and under the pointer a wink in turn,
    // a small four-pointed flare.
    let from_stud = abs(p) - (half - vec2<f32>(STUD, STUD));
    let stud2 = dot(from_stud, from_stud);
    let corner = step(0.0, p.x) + 2.0 * step(0.0, p.y);
    let wink = pow(0.5 + 0.5 * sin(TAU * (clock.wink + 0.25 * corner)), 8.0) * moving;
    let arms = exp(-abs(from_stud.x) / 0.8 - abs(from_stud.y) / 3.4)
        + exp(-abs(from_stud.y) / 0.8 - abs(from_stud.x) / 3.4);
    let jewel = exp(-stud2 / 20.0) * (0.13 + 0.15 * hover)
        + (exp(-stud2 / 5.0) * 0.45 + arms * 0.55) * wink * (0.20 + 0.80 * hover);
    lit = over(lit, hot, jewel * gain);

    // Motes climb the flanks, clear of the words.
    let flank = 0.22 + 0.78 * smoothstep(0.20, 0.64, abs(uv.x - 0.5) * 2.0);
    lit = over(lit, mix(gem, hot, 0.5), motes * flank * (0.34 + 0.66 * hover) * moving * gain);

    // A click: one ring out from the middle as its energy falls, gone as it
    // reaches the ends.
    let reach = length(vec2<f32>(0.5 * aspect, 0.5));
    let ring = bell((length(p / size.y) - (1.0 - pulse) * reach) / 0.13)
        * 4.0 * pulse * (1.0 - pulse);
    lit = over(lit, mix(gem, hot, 0.4), ring * 0.30 * gain);

    return lit;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = max(in.size, vec2<f32>(1.0, 1.0));
    let p = (in.uv - vec2<f32>(0.5, 0.5)) * size;
    let r = min(in.border_radius_x.x, min(size.x, size.y) * 0.5);
    let q = abs(p) - size * 0.5 + vec2<f32>(r, r);
    let d = length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
    let inside = clamp(0.5 - d, 0.0, 1.0);
    if inside <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let t = globals.time * params.motion;

    if params.mode >= 2.5 {
        // Modes 3 and 4: the queue's plaque, awake or asleep, in logical
        // pixels.
        let px = max(params.scale, 0.25);
        let lit = plaque(
            in.uv,
            p / px,
            size / px,
            d / px,
            r / px,
            plaque_clock(t),
            plaque_motes(in.uv * size / px, size / px, t),
            select(0.0, 1.0, params.mode < 3.5),
        );
        // A grain of half a level, still on every pixel, so the soft glows
        // do not band on an 8-bit screen.
        let grain = (hash2(in.position.xy) - 0.5) * (1.5 / 255.0);
        let alpha = clamp(lit.a + grain * step(0.004, lit.a), 0.0, 1.0);
        return vec4<f32>(lit.rgb / max(lit.a, 0.0001), alpha * inside);
    }

    let aspect = size.x / size.y;
    let edge = clamp(1.0 - abs(d) / 10.0, 0.0, 1.0);
    let corner_uv = abs(in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let corner_flare = pow(clamp(corner_uv.x * corner_uv.y, 0.0, 1.0), 4.0);

    var rgb = params.accent.rgb;
    var alpha = 0.0;

    if params.mode < 0.5 {
        // Mode 0: Searching / In Queue — rising arcane/ember sparks + scanning light ribbon.
        let light = search_aura(in.uv, size, t, edge, params.motion);
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(light.y, 0.0, 1.0));
        alpha = light.x * params.intensity;
    } else if params.mode < 1.5 {
        // Mode 1: Match Found — converging golden/league halo burst & luminous sheen.
        let centered = vec2<f32>((in.uv.x - 0.5) * aspect, in.uv.y - 0.5);
        let dist = length(centered);
        let pulse = 0.5 + 0.5 * sin(t * 4.2);
        let halo = exp(-dist * 2.15) * (0.24 + 0.11 * pulse);

        let ring_a = fract(-t * 0.68);
        let ring_b = fract(-t * 0.68 + 0.5);
        let wave_a = exp(-pow((dist - ring_a * 0.92) / 0.075, 2.0))
            * (1.0 - ring_a)
            * smoothstep(0.0, 0.14, ring_a);
        let wave_b = exp(-pow((dist - ring_b * 0.92) / 0.085, 2.0))
            * (1.0 - ring_b)
            * smoothstep(0.0, 0.14, ring_b);
        let converge = (wave_a + wave_b * 0.70) * 0.26 * params.motion;

        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.5;
        let scan = fract(t * 0.58) * (aspect + 1.4) - 0.7;
        let band = exp(-pow((u - scan) / 0.26, 2.0)) * (0.16 + 0.09 * params.motion);
        let rim = edge * edge * (0.22 + 0.12 * pulse);

        rgb = mix(
            params.accent.rgb,
            params.secondary.rgb,
            clamp(halo * 1.8 + converge * 2.5 + band * 1.4, 0.0, 1.0),
        );
        alpha = (halo + converge + band + rim + corner_flare * 0.16) * params.intensity;
    } else {
        // Mode 2: Leaderboard podium & self-row metallic shimmer.
        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.35;
        let phase = fract(t * 0.14) * (aspect + 2.2) - 1.1;
        let shimmer = exp(-pow((u - phase) / 0.43, 2.0)) * params.motion;
        let left_glow = exp(-in.uv.x * 5.0) * (0.12 + 0.08 * params.boost);
        let top_glow = (1.0 - in.uv.y) * (1.0 - in.uv.y) * 0.07;
        let rim = edge * edge * (0.08 + 0.12 * params.boost);
        rgb = mix(
            params.accent.rgb,
            params.secondary.rgb,
            clamp(shimmer * 0.8 + params.boost * 0.4, 0.0, 1.0),
        );
        alpha = (left_glow + top_glow + rim + shimmer * (0.09 + 0.07 * params.boost))
            * params.intensity;
    }

    return vec4<f32>(rgb, clamp(alpha * inside, 0.0, 0.68));
}
