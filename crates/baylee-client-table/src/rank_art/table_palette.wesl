import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct PaletteParams {
    trim: vec4<f32>,
    metal: vec4<f32>,
    signals: vec4<f32>,
    interaction: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: PaletteParams;
@group(1) @binding(1) var engraving: texture_2d<f32>;
@group(1) @binding(2) var linear_sampler: sampler;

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
        // The four-row lineup has no vertical clearance above a long
        // name or below the last statistic. Keep its gems in the wire.
        // Aspect ratio follows the available padding at any UI scale.
        let compression = smoothstep(4.5, 6.8, in.size.x / max(1.0, unit));
        // The large upper corners carry the player's crest. Leave the
        // lower corners slender where the separate deck mount meets them.
        let scale = select(1.0, 0.57, uv.y > 0.5 && in.size.x < 2.4 * unit);
        let span = select(0.158, (0.112 + 0.056 * grade) * scale, is_tile);
        let extent = select(unit * span, min(unit, 90.0) * (0.25 + 0.078 * grade), is_deck);
        let corner = px / max(1.0, extent);
        let sample_at = origin + 0.5 + clamp(corner, vec2<f32>(0.0), vec2<f32>(1.0)) * 127.0;
        let ornament = textureSampleLevel(engraving, linear_sampler, sample_at / vec2<f32>(2048.0, 640.0), 0.0);
        let coverage = select(0.0, ornament.a, max(corner.x, corner.y) < 1.0 && tile > 0.0);
        let radius = select(in.size.x * 0.04, min(in.size.x * 0.06, unit * 0.10), is_tile);
        let q = radius - px;
        let distance = radius - length(max(q, vec2<f32>(0.0))) - min(max(q.x, q.y), 0.0);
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
            let stone = mix(tint, params.interaction.rgb * (1.2 + sheen),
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
            let jewel = params.interaction.rgb * (select(1.18, 0.48, y > 0.0) + sheen)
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
    var color = mix(base, art.rgb * (1.0 + sheen), art.a)
        + vec3<f32>(1.0, 0.70, 0.35) * turn + vec3<f32>(0.18, 0.77, 0.91) * priority;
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
    return vec4<f32>(color, max(art.a, mask * 0.97));
}
