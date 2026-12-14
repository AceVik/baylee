// The final light plays once under the sheet. The engraved crown or
// split shield stays within its top margin. All coordinates use the
// surface height so the motif keeps its proportions on narrow windows.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0) var<uniform> cue: vec4<f32>;

fn emblem(p: vec2<f32>, pixel: f32, won: bool) -> vec4<f32> {
    let x = abs(p.x);
    let y = p.y;
    let aa = max(pixel, 0.0005);
    // Paired tapering rules, a diamond stop and a hollow lozenge.
    let rail = 1.0 - smoothstep(0.010, 0.010 + aa, abs(y));
    let reveal = smoothstep(0.0, 0.42, cue.x);
    let reach = 0.90 + reveal * 4.1;
    let line = rail * smoothstep(0.96, 1.08, x) * (1.0 - smoothstep(1.09, reach + 0.25, x));
    let diamond = abs(x - 0.83) + abs(y);
    let stop = 1.0 - smoothstep(0.064, 0.064 + aa, diamond);
    let lozenge = abs(x - 0.57) * 0.77 + abs(y);
    let bead = 1.0 - smoothstep(0.013, 0.013 + aa, abs(lozenge - 0.090));
    var figure = 0.0;
    if won {
        let edge = 0.305 - y * 0.19;
        let cut = min(-0.355 + x * 1.64, 0.106 - x * 1.10);
        let crown = max(x - edge, max(cut - y, y - 0.139));
        let foot = max(x - 0.285, abs(y - 0.233) - 0.033);
        let jewel = x + abs(y + 0.015) - 0.071;
        figure = 1.0 - smoothstep(0.0, aa, max(min(crown, foot), -jewel));
    } else {
        let shoulder = max(x - 0.306, -y - 0.33 + x * 0.22);
        let base = max(y - 0.36 + x * 0.8, x + max(y, 0.0) * 0.44 - 0.31);
        let split = 0.054 - abs(p.x + y * 0.29 - select(-0.043, 0.043, y > 0.0));
        figure = 1.0 - smoothstep(0.0, aa, max(shoulder, max(base, split)));
    }
    let fleck = 1.0 - smoothstep(0.0, 0.15, abs(x - cue.x * 6.5 + 0.75));
    let bronze = select(vec3<f32>(0.204, 0.027, 0.021), vec3<f32>(0.253, 0.088, 0.009), won);
    let ink = mix(bronze, vec3<f32>(0.88, 0.50, 0.13), clamp(0.09 - y * 0.37 + fleck, 0.0, 1.0));
    let mark = max(max(stop, bead), max(figure, line));
    return vec4<f32>(ink, mark * cue.w);
}

// A pair of bright rims with a softer fan of light behind them.
fn corona(p: vec2<f32>, radius: f32, phase: f32) -> f32 {
    let angle = atan2(p.y, max(abs(p.x), 0.0001)) - phase * 0.12;
    let beam = 0.5 + 0.5 * cos(angle * 16.0 + 1.87 * sin(angle * 8.0));
    let shafts = (0.33 + 0.67 * beam * beam) * (1.0 - smoothstep(0.25, 0.96, radius));
    let edge = radius - (0.24 + 0.88 * phase * (2.0 - phase));
    let wash = 1.0 - smoothstep(0.0, 0.103, abs(edge));
    let ring = 1.0 - smoothstep(0.0, 0.009, min(abs(edge), abs(edge + 0.025)));
    return shafts * 0.23 + wash * 0.074 + ring * (0.065 + 0.17 * beam);
}

// Defeat drops the last light through a curtain of settling embers.
fn dusk(p: vec2<f32>, phase: f32) -> f32 {
    let side = abs(p.x);
    let edge = p.y + 0.62 - phase * 1.40 + 0.46 * side * side;
    let fold = cos(p.x * 32.0 + 2.8 * sin(p.x * 11.0) + p.y * 1.33);
    let curtain = (0.72 + 0.28 * fold) * (1.0 - smoothstep(-0.29, 0.63, edge));
    let wake = 1.0 - smoothstep(0.0, 0.27, abs(edge));
    let seam = 1.0 - smoothstep(0.0, 0.017, abs(edge));
    return curtain * 0.14 + wake * 0.16 + seam * 0.09;
}

fn fan(p: vec2<f32>, won: bool) -> vec4<f32> {
    let phase = cue.x;
    let strength = smoothstep(0.0, 0.14, phase) * (1.0 - smoothstep(0.47, 1.0, phase));
    let radius = length(p);
    let direction = select(1.0, -1.0, won);
    let tint = select(vec3<f32>(0.56, 0.081, 0.046), vec3<f32>(1.0, 0.58, 0.12), won);
    var radiance = 0.0;
    if won {
        radiance = corona(p, radius, phase);
    } else {
        radiance = dusk(p, phase);
    }
    // Tiny, isolated sparks rise on a win and settle on a loss.
    let q = (p - vec2<f32>(0.055, direction * 0.32) * phase) * 10.0;
    let cell = fract(floor(q).xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    let hash = cell + vec3<f32>(dot(cell, cell.yzx + vec3<f32>(33.33)));
    let seed = fract((hash.x + hash.y) * hash.z);
    let d = abs(fract(q) - vec2<f32>(0.23 + seed * 0.54, 0.2 + fract(seed * 7.0) * 0.60));
    let prism = 1.0 - smoothstep(0.0, 0.068, d.x + d.y * 0.52);
    let flash = prism * smoothstep(0.37, 0.9, seed) * (0.63 + 0.37 * cos(phase * 9.0 + seed * 24.0));
    let rim = smoothstep(0.24, 0.75, radius);
    let glow = min(0.91, radiance + flash);
    let rgb = mix(vec3<f32>(0.009, 0.011, 0.017), tint, glow / max(0.001, glow + rim * 0.28));
    return vec4<f32>(rgb, min(0.94, glow + rim * 0.28) * strength * cue.w);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let h = max(1.0, in.size.y);
    let p = (in.uv - vec2<f32>(0.5)) * in.size / h;
    if cue.z > 0.5 {
        return emblem(p, 1.0 / h, cue.y > 0.5);
    }
    return fan(p, cue.y > 0.5);
}
