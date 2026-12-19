import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct PaletteParams {
    trim: vec4<f32>,
    metal: vec4<f32>,
    gem: vec4<f32>,
    signals: vec4<f32>,
    interaction: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: PaletteParams;
@group(1) @binding(1) var engraving: texture_2d<f32>;
@group(1) @binding(2) var linear_sampler: sampler;

// One faceted centre and a pair of flanking stones per earned division
// step. The loading cover and both in-game nameplates use the same cut.
fn division_clasp(center: vec2<f32>, r: f32, k: f32, sheen: f32) -> vec4<f32> {
    let division = params.trim.z;
    let axis = abs(center.y - r);
    let main_cut = 0.56 * center.x + axis;
    let index = clamp(floor(center.x / r - 1.25), 1.0, max(1.0, division));
    let echo = abs(center.x - (1.75 + index) * r) + axis;
    let cut = select(main_cut, min(main_cut, echo + 0.52 * r), division > 0.5);
    let setting = 1.0 - smoothstep(r - 0.65, r + 0.65, cut);
    let face = 1.0 - smoothstep(0.72 * r - 0.45, 0.72 * r + 0.45, cut);
    let facet = select(1.20, 0.52, center.y > r);
    let jewel = params.gem.rgb * (facet + sheen) + vec3<f32>(0.31) * max(0.0, 1.0 - cut / r);
    let fillet = 1.0 - smoothstep(0.12 * k, 1.1 * k, abs(axis - 0.22 * r));
    let wing = fillet * (1.0 - smoothstep(3.0 + division, 11.0 + 2.0 * params.trim.w, center.x / r));
    return vec4<f32>(mix(params.metal.rgb * (1.15 + sheen), jewel, face), max(setting, 0.7 * wing));
}

// On the loading cover we know the actual padding above the player name
// and below the deck record. Cut a stone into that strip, with a matching
// pair of smaller facets for each division step. All dimensions follow
// the plate's size, including while the two columns are flying in.
fn lineup_rail(size: vec2<f32>, uv: vec2<f32>, distance: f32,
               ornament: vec4<f32>, sheen: f32, deck: bool) -> vec4<f32> {
    let height = max(1.0, size.y);
    let grade = params.trim.w;
    let center = vec2<f32>(abs(uv.x - 0.5) * size.x,
        select(uv.y, 1.0 - uv.y, deck) * height);
    let metal = params.metal.rgb;
    let gem = params.gem.rgb;
    let inside = smoothstep(-0.75, 0.75, distance);
    let k = max(0.7, height * 0.011);
    let bevel = 1.0 - smoothstep(0.58 * k, 1.45 * k, abs(distance - 1.45 * k));
    let hairline = 1.0 - smoothstep(0.15 * k, 0.92 * k, abs(distance - 4.25 * k));
    let rail = max(bevel, hairline * 0.44);
    let edge_light = exp(-max(0.0, distance) / (7.0 * k));
    let reflected = mix(metal, gem, 0.16 + 0.4 * sheen);
    let light = reflected * (0.66 + 0.38 * bevel + sheen);
    let aura = edge_light * (0.13 + 0.10 * grade + 0.11 * sheen);
    let alpha = inside * max(rail * 0.81, aura);

    // At very tight heights the text has priority. The mirrored corner
    // engravings still carry the real number of jewels from the atlas.
    let room = params.signals.x * height;
    let r = max(1.0, room * min(0.46, 0.32 + 0.10 * grade));
    let stone = division_clasp(center, r, k, sheen);
    let clasp = stone.a * smoothstep(0.025, 0.075, params.signals.x);
    let base = mix(light, stone.rgb, clasp);
    let engraved = mix(base, ornament.rgb * (1.1 + sheen), ornament.a);
    return vec4<f32>(engraved, max(ornament.a, max(alpha, clasp)));
}

// The two portrait mounts leave a narrow metal bridge between them. The
// seat colour occupies the middle fifth of the lower edge. Use only its
// shoulders for the clasps, leaving both priority and turn lines intact.
fn plate_rail(size: vec2<f32>, px: vec2<f32>, lower: bool, sheen: f32) -> vec4<f32> {
    let h = max(1.0, size.y);
    let grade = params.trim.w;
    let k = max(0.62, h * 0.017);
    let bevel = 1.0 - smoothstep(0.50 * k, 1.36 * k, abs(px.y - h * 0.047));
    let fillet = 1.0 - smoothstep(0.08 * k, 0.91 * k, abs(px.y - h * 0.087));
    let rim = max(0.85 * bevel, (0.25 + 0.18 * grade) * fillet);
    let metal = params.metal.rgb * (0.78 + 0.35 * bevel + sheen);
    let rail = vec4<f32>(metal, rim * smoothstep(0.60, 0.96, px.x / h));
    let start = 0.94 * h;
    let end = 0.38 * size.x;
    if !lower || px.x <= start || px.x >= end {
        return rail;
    }
    let r = min(h * (0.037 + 0.012 * grade), (end - start) / (5.0 + 2.0 * params.trim.z));
    let offset = abs(px.x - 0.5 * (start + end));
    let clasp = division_clasp(vec2<f32>(offset, px.y), max(1.0, r), k, sheen);
    let weight = clasp.a * smoothstep(0.80, 1.65, r);
    return vec4<f32>(mix(rail.rgb, clasp.rgb, weight), max(rail.a, weight));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let px = min(uv, 1.0 - uv) * in.size;
    let local = px / max(in.size.y, 1.0);
    let medallion = length(local - vec2<f32>(0.5));
    let bridge = min(local.x - 0.5, local.y - 0.05);
    let edge = max(0.467 - medallion, bridge);
    let aa = max(fwidth(edge), 0.002);
    let mask = smoothstep(-aa, aa, edge);
    let tile = params.trim.x;
    let origin = vec2<f32>(tile % 8.0, floor(tile / 8.0)) * vec2<f32>(256.0, 128.0);
    // Only the straight wire at the inner edge of the mounting stretches.
    let point = vec2<f32>(128.5, 0.5) + min(local * 127.0, vec2<f32>(126.0, 64.0));
    let art = textureSample(engraving, linear_sampler, (origin + point) / vec2<f32>(2048.0, 640.0));
    let clock = globals.time * params.signals.z;
    let period = params.trim.y;
    let glint = pow(max(0.0, cos(6.2831853 * (clock / max(period, 1.0) - uv.x))), 14.0);
    let sheen = select(0.0, glint * (0.30 + params.trim.w * 0.38), period > 0.0);
    if params.signals.w > 0.5 {
        // Reflect a single engraving around all four corners. The edge
        // lights use physical distances so a taller panel keeps its trim.
        let unit = min(in.size.x, in.size.y);
        let is_tile = params.signals.w > 1.5;
        let grade = params.trim.w;
        let is_deck = params.signals.w > 2.5;
        // Regular tiles infer room for the clasp from their aspect ratio.
        // The lineup passes its reserved strip in signals.x instead.
        let compression = smoothstep(4.5, 6.8, in.size.x / max(1.0, unit));
        // The large upper corners carry the player's crest. Leave the
        // lower corners slender where the separate deck mount meets them.
        let scale = select(1.0, 0.57, uv.y > 0.5 && in.size.x < 2.4 * unit);
        let span = select(0.158, (0.112 + 0.056 * grade) * scale, is_tile);
        let is_lineup = is_tile && params.signals.x > 0.0;
        let regular_extent = select(unit * span, min(unit, 90.0) * (0.25 + 0.078 * grade), is_deck);
        let extent = select(regular_extent, unit * (0.30 + 0.083 * grade), is_lineup);
        let corner = px / max(1.0, extent);
        let sample_at = origin + 0.5 + clamp(corner, vec2<f32>(0.0), vec2<f32>(1.0)) * 127.0;
        let ornament = textureSampleLevel(engraving, linear_sampler, sample_at / vec2<f32>(2048.0, 640.0), 0.0);
        let coverage = select(0.0, ornament.a, max(corner.x, corner.y) < 1.0 && tile > 0.0);
        let radius = select(in.size.x * 0.04, min(in.size.x * 0.06, unit * 0.10), is_tile);
        let q = radius - px;
        let distance = radius - length(max(q, vec2<f32>(0.0))) - min(max(q.x, q.y), 0.0);
        if is_lineup {
            return lineup_rail(in.size, uv, distance, vec4<f32>(ornament.rgb, coverage), sheen, is_deck);
        }
        let wire = 1.0 - smoothstep(0.5, 1.5, abs(distance - 1.6));
        let inner = 1.0 - smoothstep(0.25, 1.15, abs(distance - unit * 0.016));
        let tint = params.metal.rgb * (0.9 + sheen) + vec3<f32>(0.045, 0.055, 0.073);
        let edge_alpha = 0.96 * wire + 0.44 * inner + 0.12 * exp(-abs(distance) * 32.0 / unit);
        let inside = smoothstep(-0.75, 0.75, distance);
        let relief = mix(tint, ornament.rgb * (1.0 + sheen), coverage);
        if is_deck {
            // Folded corners keep the compact deck recognizable below
            // its owner. Only a recorded rank earns metal and a clasp.
            let k = clamp(unit * 0.016, 1.0, 2.0);
            let fold = (1.0 - smoothstep(0.2, 1.5, abs(px.x + px.y - 10.0 * k)))
                * smoothstep(1.0, 3.0, min(px.x, px.y));
            let rim = inside * (0.68 * wire + 0.11 * inner) * (1.0 - 0.35 * compression);
            if tile < 0.5 {
                return vec4<f32>(tint, max(0.40 * fold, 0.28 * rim));
            }
            let rail = vec2<f32>(abs(uv.x - 0.5) * in.size.x, (1.0 - uv.y) * in.size.y) / k;
            let r = mix(1.7 + 1.55 * grade, 1.1, compression);
            let facet = abs(rail.y - r) + 0.55 * rail.x;
            let socket = 1.0 - smoothstep(r - 0.4, r + 0.7, facet);
            let fillet = 1.0 - smoothstep(0.4, 1.4, abs(rail.y - 2.2));
            let tail = fillet * (1.0 - smoothstep(2.0, 12.0, rail.x / r));
            let stone = mix(tint, params.gem.rgb * (1.2 + sheen),
                1.0 - smoothstep(r - 1.7, r - 0.6, facet));
            let alpha = max(max(rim, coverage * 0.93), max(socket, tail * 0.7));
            return vec4<f32>(mix(relief, stone, socket), alpha);
        }
        if is_tile {
            // Inset the gem into the top rail. The two shorter flanking
            // stones grow with the division without moving the player UI.
            let k = max(1.0, unit * 0.0048);
            let rail = vec2<f32>(abs(uv.x - 0.5) * in.size.x, uv.y * in.size.y) / k;
            let cut = mix(2.4 + 2.8 * grade + 0.23 * params.trim.z, 1.15, compression);
            let y = rail.y - cut;
            let stone = rail.x * 0.64 + abs(y);
            let facets = min(stone, abs(rail.x - cut * 2.25) + abs(y) + cut * 0.50);
            let mount = 1.0 - smoothstep(cut - 0.6, cut + 0.5, facets);
            let face = 1.0 - smoothstep(cut - 2.2, cut - 1.3, facets);
            let jewel = params.gem.rgb * (select(1.18, 0.48, y > 0.0) + sheen)
                + vec3<f32>(0.28) * max(0.0, 1.0 - stone / cut);
            let wings = smoothstep(0.15, 0.95, grade) *
                (1.0 - smoothstep(0.15, 1.0, abs(y + rail.x * 0.12))) *
                (1.0 - smoothstep(2.0, 7.0, rail.x / cut));
            let bevel = min(1.0, edge_alpha * min(0.90, 0.39 + 0.41 * grade));
            let alpha = max(coverage, inside * bevel * (1.0 - 0.5 * compression));
            return vec4<f32>(mix(relief, mix(tint, jewel, face), mount), max(alpha, max(mount, wings)));
        }
        return vec4<f32>(relief, max(coverage, inside * min(1.0, edge_alpha)));
    }
    let frame = 1.0 - smoothstep(0.005, 0.04, abs(edge));
    let plane = mix(vec3<f32>(0.023, 0.043, 0.070), vec3<f32>(0.005, 0.010, 0.023), uv.y);
    let base = plane + params.metal.rgb * (0.011 * params.trim.w + 0.38 * frame);
    let ray = pow(max(0.0, cos(6.2831853 * (uv.x - clock / 6.0))), 5.0);
    let pulse = 0.66 + 0.34 * cos(6.2831853 * clock / 2.4);
    let turn = params.signals.x * (0.18 + ray * 0.46) * exp(-abs(uv.y - 0.06) * 20.0);
    let priority = params.signals.y * pulse * exp(-abs(medallion - 0.42) * 19.0) * 0.60;
    var color = mix(base, art.rgb * (1.0 + sheen), art.a);
    var opacity = max(art.a, mask * 0.97);
    if tile > 0.0 && local.y < 0.14 && local.x > 0.60 {
        let rail = plate_rail(in.size, px, uv.y > 0.5, sheen);
        color = mix(color, rail.rgb, rail.a);
        opacity = max(opacity, rail.a);
    }
    color += vec3<f32>(1.0, 0.70, 0.35) * turn + vec3<f32>(0.18, 0.77, 0.91) * priority;
    let input_light = params.interaction;
    if any(input_light > vec4<f32>(0.0)) {
        // A pale reflection travels along the glass on hover. A press
        // releases a single expanding highlight, independent of turn light.
        let hover = max(input_light.x, input_light.w);
        let reflected = pow(max(0.0, cos(6.2831853 * (uv.x + 0.06 * uv.y - clock / 2.1))), 10.0);
        let flash = input_light.y;
        let reach = abs(uv.x - 0.5) * 2.0;
        let ripple = 1.0 - smoothstep(0.0, 0.25, abs(reach - (1.0 - flash)));
        let silver = hover * (0.021 + 0.032 * reflected + frame * (0.20 + reflected * 0.40));
        let press = flash * (0.035 + 0.11 * ripple + 0.50 * frame);
        let chosen = input_light.z * (0.04 + 0.64 * frame + 0.18 * exp(-abs(uv.y - 0.91) * 20.0));
        color += vec3<f32>(0.53, 0.85, 1.0) * (silver + press)
            + vec3<f32>(1.0, 0.64, 0.22) * chosen;
    }
    return vec4<f32>(color, opacity);
}
