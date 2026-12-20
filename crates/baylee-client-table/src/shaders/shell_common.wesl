// What the shells round a permanent share between the table (`shell.wesl`)
// and the preview (`shell_ui.wesl`): the card they stand round, a keyword's
// border and summoning sickness's wave. `shellmat.rs` says what each shell
// is and why it may stand where it stands; the two shaders say where it is
// seen from, the table's through its real camera and the preview's from
// straight over the card.
//
// Everything here is in a shell's own space, the card's: its middle at the
// origin, `y` up the card, `z` up off its face, in card widths. Where a term
// needs a direction in the world it says so.

/// Which shell a material draws. `shellmat::ShellKind`.
const SHELL_BORDER: u32 = 1u;
const SHELL_RING: u32 = 2u;
const SHELL_WAVE: u32 = 3u;

/// The keywords a border says, as bits (`shellmat::Ward`), and the order
/// its layers are laid in, inside out.
const WARD_INDESTRUCTIBLE: u32 = 1u;
const WARD_DEFENDER: u32 = 2u;
const WARD_HEXPROOF: u32 = 4u;
const WARD_SHROUD: u32 = 8u;
const WARD_PROTECTION: u32 = 16u;
const WARD_TAX: u32 = 32u;
const WARD_COLOUR_SHIFT: u32 = 6u;

/// The card, in its own space: half its width and height, and its corner.
/// `shellmat` holds these to `CARD_WIDTH`, `CARD_HEIGHT` and `CARD_CORNER`.
const CARD_HALF_W: f32 = 0.5;
const CARD_HALF_H: f32 = 0.6985;
const CARD_ROUND: f32 = 0.0476;
/// How far off the print the mask takes to open: outward only.
const MASK_FEATHER: f32 = 0.012;
/// A standing border's top edge over the face, and its foot under it.
const RIM_RISE: f32 = 0.01;
const RIM_DROP: f32 = 0.083;
/// Summoning sickness's wave (`shellmat::WAVE_*`): how far over the face its
/// sheet lies, how high its crest rises over that, where the sheet stops
/// inside the card's edge, and its timing in seconds.
const WAVE_LIFT: f32 = 0.003;
const WAVE_CREST: f32 = 0.009;
const WAVE_INSET: f32 = 0.05;
const WAVE_TRAVEL: f32 = 2.8;
const WAVE_PERIOD: f32 = 4.2;
/// How wide the crest is, in shares of the way from the middle to the edge,
/// and how far in from the sheet's edge it settles to it.
const CREST_WIDTH: f32 = 0.07;
const EDGE_SETTLE: f32 = 0.06;
/// Where the wave is held with motion off: most of the way out.
const WAVE_STILL: f32 = 0.55;
/// The wave's moonlight, linear.
const MOONLIGHT: vec3<f32> = vec3<f32>(0.55, 0.63, 0.92);
/// The light every shell catches, from over the player's shoulder, in the
/// world.
const KEY: vec3<f32> = vec3<f32>(-0.293, 0.838, 0.461);

/// The border's colours, linear, in the blue hour's key: indestructible's
/// gold, deep and lit; defender's slate grey stone, unlike the offer's gold
/// light on the felt and the joints between its blocks;
/// hexproof's blue and the light flowing along it; shroud's violet mist and
/// its pale.
const GOLD_DEEP: vec3<f32> = vec3<f32>(0.26, 0.091, 0.018);
const GOLD: vec3<f32> = vec3<f32>(1.0, 0.59, 0.11);
const GOLD_GLINT: vec3<f32> = vec3<f32>(1.0, 0.90, 0.56);
const STONE: vec3<f32> = vec3<f32>(0.29, 0.35, 0.43);
const JOINT: vec3<f32> = vec3<f32>(0.035, 0.048, 0.066);
const HEX_BLUE: vec3<f32> = vec3<f32>(0.028, 0.29, 0.92);
const HEX_LIGHT: vec3<f32> = vec3<f32>(0.42, 0.91, 1.0);
const MIST: vec3<f32> = vec3<f32>(0.32, 0.085, 0.82);
const MIST_PALE: vec3<f32> = vec3<f32>(0.81, 0.54, 1.0);
/// Protection's chain: how many stones go round the card, the silver and the
/// dark setting they share, and how far from a stone's middle, in cells, its
/// colour is whole and where it has gone: no farther than the cell's edge.
const GEM_CELLS: f32 = 32.0;
const SILVER: vec3<f32> = vec3<f32>(0.64, 0.73, 0.88);
const GEM_SETTING: vec3<f32> = vec3<f32>(0.022, 0.027, 0.04);
const GEM_WHOLE: f32 = 0.27;
const GEM_GONE: f32 = 0.5;
/// The share of the band one pixel takes from which the stones run longer
/// and the silver steps back, and the one at which they have.
const GEM_NEAR: f32 = 0.14;
const GEM_FAR: f32 = 0.34;
/// How long a block of defender's wall is along the card's edge, in card
/// widths, and the share of it its joint takes: a whole number of blocks
/// round the card, so no block is cut where the outline closes.
const BLOCK: f32 = 0.11875;
const BLOCK_JOINT: f32 = 0.09;
/// How far round the card the border's light goes in a second: the gold's
/// one glint a lap every twelve seconds, hexproof's three streaks quicker,
/// shroud's mist slowest of all.
const GLINT_LAP: f32 = 0.083;
const FLOW_LAP: f32 = 0.16;
const MIST_DRIFT: f32 = 0.25;
/// How many cells of mist go round the card.
const MIST_CELLS: f32 = 43.0;
/// The card's outline, in card widths, which the border's patterns are
/// measured along; the mist's cells (43 round it) and the blocks (40) are
/// whole numbers of it, so neither breaks where the outline closes.
const OUTLINE: f32 = 4.75;

/// Signed distance to the card's rounded rectangle, in its own space.
fn card_sdf(p: vec2<f32>) -> f32 {
    let half = vec2<f32>(CARD_HALF_W, CARD_HALF_H);
    let q = abs(p) - (half - vec2<f32>(CARD_ROUND));
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - CARD_ROUND;
}

/// Which way is out from the card at `p`, in its own plane.
fn card_out(p: vec2<f32>) -> vec2<f32> {
    let q = abs(p) - (vec2<f32>(CARD_HALF_W, CARD_HALF_H) - vec2<f32>(CARD_ROUND));
    return sign(p) * normalize(max(q, vec2<f32>(1e-5)));
}


/// Value noise for shroud's mist, smooth across a cell, repeating every
/// `period` cells along `x` so it closes round the card without a seam.
fn mist_noise(p: vec2<f32>, period: f32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x0 = i.x - period * floor(i.x / period);
    let x1 = x0 + 1.0 - period * floor((x0 + 1.0) / period);
    let k = vec2<f32>(127.1, 311.7);
    let h = fract(sin(vec4<f32>(
        dot(vec2<f32>(x0, i.y), k),
        dot(vec2<f32>(x1, i.y), k),
        dot(vec2<f32>(x0, i.y + 1.0), k),
        dot(vec2<f32>(x1, i.y + 1.0), k),
    )) * 43758.5453);
    return mix(mix(h.x, h.y, u.x), mix(h.z, h.w, u.x), u.y);
}

/// Which keyword lies in layer `k` of a border saying `ward`, inside out:
/// indestructible, defender, hexproof or shroud, protection, then ward.
fn ward_style(ward: u32, k: u32) -> u32 {
    var seen = 0u;
    for (var bit = 0u; bit < 6u; bit = bit + 1u) {
        let style = 1u << bit;
        if (ward & style) != 0u {
            if seen == k {
                return style;
            }
            seen = seen + 1u;
        }
    }
    return 0u;
}

/// One small drifting point per cell. The clock moves the cells along the
/// edge while a point rises within its own cell, fading at birth and death.
/// Whole cells round the card and a wrapped seed keep the loop continuous.
/// Broaden the core by the pixel footprint and pay for that in brightness.
/// Distant cards retain the broad band without a flickering pixel trail.
fn ward_motes(s: f32, f: f32, t: f32, aa: f32, aa_s: f32, speed: f32) -> f32 {
    let cells = 32.0;
    let x = fract(s - speed * t) * cells;
    let cell = floor(x) + 1.0;
    let jitter = fract(vec3<f32>(0.618, 0.317, 0.733) * cell + 0.017 * cell * cell);
    let age = fract(jitter.x + t * (0.19 + 0.21 * jitter.y));
    let life = 4.0 * age * (1.0 - age);
    let at = vec2<f32>(0.32 + jitter.z * 0.36, 0.23 + age * 0.54);
    let radial = vec2<f32>(fract(x), f) - at;
    let core = vec2<f32>(0.055, 0.15);
    let radius = core + 0.55 * vec2<f32>(aa_s * cells, aa);
    let uv = radial / radius;
    let r2 = dot(uv, uv);
    let bead = max(0.0, 1.0 - r2);
    let halo = max(0.0, 1.0 - 0.16 * r2);
    let energy = (core.x * core.y) / (radius.x * radius.y);
    let corner = smoothstep(0.0, 0.045, abs(fract(s * 4.0 + 0.5) - 0.5));
    return (bead + 0.30 * halo * halo) * life * life * sqrt(energy) * corner;
}

/// One gemstone chain in WUBRG order. A non-colour quality is sea glass.
/// For a multi-coloured protection each gem keeps its colour as light travels.
fn ward_gem(mask: u32, cell: u32) -> vec3<f32> {
    var skip = cell % max(countOneBits(mask), 1u);
    for (var bit = 0u; bit < 5u; bit = bit + 1u) {
        if (mask & (1u << bit)) != 0u {
            if skip == 0u {
                switch bit {
                    case 0u: { return vec3<f32>(1.0, 0.93, 0.70); }
                    case 1u: { return vec3<f32>(0.055, 0.36, 1.0); }
                    case 2u: { return vec3<f32>(0.19, 0.12, 0.27); }
                    case 3u: { return vec3<f32>(1.0, 0.11, 0.035); }
                    default: { return vec3<f32>(0.035, 0.82, 0.25); }
                }
            }
            skip = skip - 1u;
        }
    }
    return vec3<f32>(0.19, 0.86, 0.76);
}

/// How much of a stone's own colour there is `along` its cell from its
/// middle: whole on the stone, gone at the cell's edge, where the next
/// stone's colour starts from nothing.
fn gem_reach(along: f32) -> f32 {
    return 1.0 - smoothstep(GEM_WHOLE, GEM_GONE, along);
}

/// One layer of a keyword's border: its colour and how much of it there is,
/// `f` across the layer (0 on the card's side, 1 on the far one), `s` round
/// the card (0..1, `card_common::perimeter`), `t` the clock (stopped for
/// reduce-motion, where every pattern holds where it stands), `aa` how far
/// `f` moves across a pixel and `aa_s` how far `s` does, taken where every
/// pixel still runs. Each keyword is its pattern and its motion as
/// much as its colour, so one that cannot tell the hues apart still can.
fn ward_layer(style: u32, palette: u32, f: f32, s: f32, t: f32, aa: f32, aa_s: f32) -> vec4<f32> {
    // Every layer but the mist is cut off from the next by a dark hairline.
    let edge = smoothstep(0.0, 0.14 + min(aa, 0.33), min(f, 1.0 - f));
    let ridge = 1.0 - abs(2.0 * f - 1.0);
    if style == WARD_INDESTRUCTIBLE {
        // A raised golden rim with an engraved gold thread and orbiting sparks.
        let lap = 1.0 - 2.0 * abs(fract(s - GLINT_LAP * t) - 0.5);
        let glint = pow(lap, 28.0) * ridge;
        let bevel = 1.0 - smoothstep(0.025, 0.085 + aa, abs(f - 0.31));
        let sparks = ward_motes(s, f, t, aa, aa_s, 0.028);
        let colour = mix(GOLD_DEEP, GOLD, ridge * 0.58) + GOLD_GLINT * (0.39 * bevel + 0.70 * glint + sparks);
        return vec4<f32>(colour, 0.91 * edge);
    }
    if style == WARD_DEFENDER {
        // A wall of stone blocks round the card, each a shade of its own,
        // their joints dark. Flecks of mica catch light in place.
        let x = s * OUTLINE / BLOCK;
        let cell = floor(x);
        let joint = min(fract(x), 1.0 - fract(x));
        let aa_x = max(aa_s * OUTLINE / BLOCK, 0.001);
        let block = smoothstep(BLOCK_JOINT * 0.5 - aa_x, BLOCK_JOINT * 0.5 + aa_x, joint);
        let shade = 0.7 + 0.5 * fract(cell * (0.017 * cell + 0.618));
        let lip = 1.0 - smoothstep(0.04, 0.095 + aa_x, fract(x));
        let lit = 0.34 + 0.56 * (1.0 - f) + 0.54 * (1.0 - smoothstep(0.17, 0.35 + aa, f)) + 0.56 * lip;
        let mica = ward_motes(s, f, t, aa, aa_s, 0.0);
        let colour = mix(JOINT, STONE * shade * lit + vec3<f32>(0.45, 0.59, 0.74) * mica, block);
        return vec4<f32>(colour, 0.91 * edge);
    }
    if style == WARD_HEXPROOF {
        // A thin line of blue light, three streaks flowing round it.
        let d = (f - 0.5) / (0.16 + 0.21 * aa);
        let core = exp(-d * d);
        let head = fract(s * 3.0 - FLOW_LAP * t);
        let flow = pow(head, 6.0) * smoothstep(0.0, 0.047 + aa_s, 1.0 - head);
        let sparks = ward_motes(s, f, t, aa, aa_s, 0.044);
        let colour = HEX_BLUE * (0.36 + 0.61 * core) + HEX_LIGHT * ((0.24 + flow) * core + sparks);
        return vec4<f32>(colour, min(0.97, 0.31 + 0.65 * core + sparks) * edge);
    }
    if style == WARD_SHROUD {
        // A soft violet mist with no edge, drifting.
        let body = smoothstep(0.0, 0.5, f) * smoothstep(0.0, 0.5, 1.0 - f);
        let fog = mist_noise(vec2<f32>(s * MIST_CELLS - MIST_DRIFT * t, f * 2.0 + 0.3 * MIST_DRIFT * t), MIST_CELLS);
        let wisps = ward_motes(s, f, t, aa, aa_s, -0.014);
        let filament = 1.0 - smoothstep(0.02, 0.12 + aa, abs(f - 0.26 - 0.48 * fog));
        let colour = mix(MIST, MIST_PALE, fog * fog * 0.86) + MIST_PALE * (wisps + 0.25 * filament);
        return vec4<f32>(colour, body * min(0.94, 0.55 + 0.39 * fog + wisps));
    }
    if style == WARD_PROTECTION {
        // A chain of cut stones on a silver wire over one dark setting. Only
        // the stone's light carries its colour, and `gem_reach` has spent it
        // by the edge of the stone's cell, so two colours never meet there.
        let x = fract(s) * GEM_CELLS;
        let along = abs(fract(x) - 0.5);
        let gem = mix(SILVER, ward_gem(palette, u32(floor(x))), gem_reach(along));
        // A ring on the felt is three pixels wide. There the stones run
        // longer and the silver steps back, so the colours are what is left.
        let far = smoothstep(GEM_NEAR, GEM_FAR, aa);
        let facet = along * (1.0 - 0.34 * far) + 0.72 * (1.0 - 0.6 * far) * abs(f - 0.5);
        let cut = 1.0 - smoothstep(0.23, 0.36 + min(aa_s * GEM_CELLS, 0.18), facet);
        let glow = 1.0 - smoothstep(0.06, 0.5, length(vec2<f32>(along, 0.46 * (f - 0.5))));
        let sparks = ward_motes(s, f, t, aa, aa_s, -0.021) * (1.0 - 0.5 * far);
        let wire = (1.0 - smoothstep(0.015, 0.09 + aa, abs(f - 0.5))) * (1.0 - cut) * (1.0 - 0.55 * far);
        let bevel = (1.0 - smoothstep(0.025, 0.085 + aa, abs(facet - 0.26))) * (1.0 - f) * (1.0 - far);
        let colour = GEM_SETTING + gem * (0.34 * glow + cut * (0.87 - 0.50 * f * (1.0 - far)))
            + SILVER * (0.42 * wire + 0.24 * bevel)
            + mix(gem, vec3<f32>(1.0), 0.56) * sparks;
        return vec4<f32>(colour, edge * min(0.95, 0.36 + 0.20 * glow + 0.45 * cut + sparks + 0.30 * wire));
    }
    if style == WARD_TAX {
        // Ward is a targeting tax, not a prohibition. Two turquoise strands
        // cross in bright knots while mint sparks drift against the braid.
        let wave = sin(6.2831853 * (s * 12.0 - t * 0.17));
        let strand = abs(f - 0.5) - 0.25 * abs(wave);
        let ribbon = 1.0 - smoothstep(0.022, 0.11 + min(0.20, aa * 0.55), abs(strand));
        let knot = ribbon * (1.0 - smoothstep(0.0, 0.36 + min(aa_s * 12.0, 0.1), abs(wave)));
        let sparks = ward_motes(s, f, t, aa, aa_s, -0.014);
        let colour = vec3<f32>(0.018, 0.62, 0.46) * (0.27 + 0.73 * ribbon)
            + vec3<f32>(0.47, 1.0, 0.88) * (0.50 * knot + sparks);
        return vec4<f32>(colour, edge * min(0.95, 0.39 + 0.52 * ribbon + sparks));
    }
    return vec4<f32>(0.0);
}

/// A keyword's border at `across` (0 at the card's side of the whole band, 1
/// at its far side), `s` round the card: the layer that lies there, of
/// `layers`, in the order [`ward_style`] lays them.
fn ward_border(ward: u32, layers: u32, across: f32, s: f32, t: f32, aa: f32, aa_s: f32) -> vec4<f32> {
    // The preview quad covers the whole print. Only shade its thin band.
    if across <= 0.0 || across >= 1.0 {
        return vec4<f32>(0.0);
    }
    let n = f32(max(layers, 1u));
    let x = clamp(across, 0.0, 0.9999) * n;
    let k = u32(floor(x));
    return ward_layer(ward_style(ward, k), ward >> WARD_COLOUR_SHIFT, fract(x), s, t, aa * n, aa_s);
}

/// A wave's crest at `p`, its front `along` its way out: 1 on the front,
/// falling away either side, swelling in as it starts and out as it reaches
/// the edge, and settled at the sheet's own edge.
fn crest_at(p: vec2<f32>, along: f32) -> f32 {
    // 0 on the card's middle line, 1 at its edge.
    let s = 1.0 + card_sdf(p) / CARD_HALF_W;
    let reach = 1.0 - WAVE_INSET / CARD_HALF_W;
    let out = clamp(along, 0.0, 1.0);
    let front = (1.0 - (1.0 - out) * (1.0 - out)) * reach;
    let across = (s - front) / CREST_WIDTH;
    let swell = sin(3.14159265 * out);
    let settle = smoothstep(0.0, EDGE_SETTLE, -card_sdf(p) - WAVE_INSET);
    return exp(-across * across) * swell * settle;
}

/// How a wave's sheet leans at `p`: its crest's rise per unit across the
/// card, each way.
fn crest_lean(p: vec2<f32>, along: f32) -> vec2<f32> {
    let e = 0.004;
    return WAVE_CREST / (2.0 * e) * vec2<f32>(
        crest_at(p + vec2<f32>(e, 0.0), along) - crest_at(p - vec2<f32>(e, 0.0), along),
        crest_at(p + vec2<f32>(0.0, e), along) - crest_at(p - vec2<f32>(0.0, e), along),
    );
}

/// How far out a wave's front is at `clock` (in periods, any phase added),
/// 0 at the card's middle line, 1 at its sheet's edge and past 1 while it
/// rests before the next; held still most of the way out with motion off.
fn wave_along(clock: f32, motion: f32) -> f32 {
    return select(WAVE_STILL, fract(clock) * WAVE_PERIOD / WAVE_TRAVEL, motion > 0.5);
}

/// How much moonlight a wave gives back at `p`, its front `along` its way
/// out, seen from `v` and lit by `key` (both in the card's space): on the
/// crest's slopes, more where they turn from the eye, a breath of it on its
/// top and the key mirrored along it; nothing where there is no crest, so
/// the wave passes and leaves the print as it was.
fn wave_glow(p: vec2<f32>, along: f32, v: vec3<f32>, key: vec3<f32>) -> f32 {
    let c = crest_at(p, along);
    let lean = crest_lean(p, along);
    let ln = normalize(vec3<f32>(-lean, 1.0));
    let away = 1.0 - abs(dot(ln, v));
    let mirrored = max(dot(reflect(-v, ln), key), 0.0);
    let glint = smoothstep(0.97, 0.995, mirrored) * c;
    return min(0.14 * c + length(lean) * (1.0 + 1.8 * away) + 0.6 * glint, 0.6);
}
