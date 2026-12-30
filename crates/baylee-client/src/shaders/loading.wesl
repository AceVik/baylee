// Original arithmetic artwork: a suspended brass astrolabe in a deep violet
// passage, elevated with league metallic prestige framing for Ranked matches
// (`p.state.z > 0.5`, `p.state.w` = tier 0..11). One UI pass, zero textures.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

/// Into how many columns and rows `baylee_client_core::passage` parts the
/// picture.
const LANES: u32 = 32u;
struct PassageParams {
    scene: vec4<f32>,
    state: vec4<f32>,
    login: vec4<f32>,
    /// Where each mote is, how bright, and of which colour.
    motes: array<vec4<f32>, 28>,
    /// Which motes a column (`x`) and a row (`y`) may show, a bit for each.
    lanes: array<vec4<u32>, 32>,
}
@group(1) @binding(0) var<uniform> p: PassageParams;
const TAU: f32 = 6.28318530718;
/// How far out the dial's outermost ring and its stones reach.
const DIAL: f32 = 0.216;
fn hash(x: f32) -> f32 { return fract(sin(x * 127.1 + 31.7) * 43758.5453); }
fn line(d: f32, w: f32, aa: f32) -> f32 { return 1.0 - smoothstep(w, w + aa, abs(d)); }
fn ring(r: f32, radius: f32, aa: f32) -> f32 { return line(r - radius, 0.0007, aa); }

fn tier_accent(tier: f32) -> vec3<f32> {
    let idx = i32(floor(tier + 0.5));
    if (idx == 0) { return vec3<f32>(0.78, 0.70, 0.54); }
    if (idx == 1) { return vec3<f32>(0.72, 0.48, 0.28); }
    if (idx == 2) { return vec3<f32>(0.62, 0.72, 0.80); }
    if (idx == 3) { return vec3<f32>(0.78, 0.52, 0.34); }
    if (idx == 4) { return vec3<f32>(0.74, 0.84, 0.94); }
    if (idx == 5) { return vec3<f32>(0.95, 0.74, 0.34); }
    if (idx == 6) { return vec3<f32>(0.42, 0.86, 0.76); }
    if (idx == 7) { return vec3<f32>(0.36, 0.74, 0.98); }
    if (idx == 8) { return vec3<f32>(0.74, 0.48, 0.96); }
    if (idx == 9) { return vec3<f32>(0.92, 0.34, 0.44); }
    if (idx == 10) { return vec3<f32>(0.96, 0.84, 0.54); }
    return vec3<f32>(0.88, 0.69, 0.36);
}

// The same ink, deep blue and antique gold as the native launch window.
// The orbit is decorative. Only real readiness advances the three marks.
fn login_scene(uv: vec2<f32>, pixel: vec2<f32>) -> vec4<f32> {
    let aspect = max(p.scene.x, 0.1);
    let t = p.scene.y;
    let q = (uv - vec2<f32>(0.5, 0.41)) * vec2<f32>(aspect, 1.0);
    let flight = clamp(p.scene.z, 0.0, 1.0);
    let motion = 1.0 - p.scene.w;
    // The orbit travels with the actual logo. Once it docks, uncover the
    // underlying login in a single outward sweep, all the way to the most
    // distant corner. No colour grading or full-screen light on the scene.
    let center = p.state.zw;
    let scale = vec2<f32>(aspect, 1.0);
    let delta = (uv - center) * scale;
    let r = length(delta);
    let reach = length(max(center, vec2<f32>(1.0) - center) * scale);
    let opening = smoothstep(0.37, 1.0, flight) * motion;
    let feather = 0.062;
    let front = mix(-feather, reach + feather, opening);
    let focus = 1.0 - 0.10 * smoothstep(0.0, 0.4, flight) * motion;
    let radius = max(max(0.02, p.login.w) * focus, front + 0.03);
    let aa = max(fwidth(q.x), 0.00028);
    let gold = vec3<f32>(0.815, 0.565, 0.220);
    let ink = vec3<f32>(0.0021, 0.0040, 0.0116);
    let indigo = vec3<f32>(0.006, 0.0185, 0.0545);
    let teal = vec3<f32>(0.0176, 0.074, 0.102);
    let sky = uv - vec2<f32>(0.5, 0.42);
    let light = exp(-dot(sky, sky) * 6.3);
    var c = mix(ink, indigo, light);
    let spill = q - vec2<f32>(0.02, -0.035);
    c = mix(c, teal, exp(-dot(spill,spill) * 9.0) * 0.85);
    // A very light star field over the same three receding ridges as
    // the launch panel. All details stay fixed with reduced motion.
    if (uv.y < 0.56) {
        let tile = q * 13.0;
        let seed = dot(floor(tile), vec2<f32>(1.0, 71.0));
        let offset = vec2<f32>(hash(seed), hash(seed + 11.0));
        let star = length(fract(tile) - 0.15 - offset * 0.7);
        c += vec3<f32>(0.44, 0.61, 0.72) * (1.0 - smoothstep(0.003, 0.024, star))
            * (0.26 + 0.09 * sin(t * 0.76 + seed));
    }
    if (uv.y > 0.3) {
        let side = abs(uv.x - 0.5);
        let peaks = abs(fract(uv.x * 7.5) - 0.5) + 0.25 * abs(fract(uv.x * 22.0) - 0.5);
        let ridge = 0.60 - 0.39 * side + 0.13 * peaks;
        let shoulder = 0.66 - 1.1 * side * side + 0.08 * (0.6 - peaks);
        let vale = 0.71 - 1.04 * side * side + 0.065 * peaks;
        c = mix(c, vec3<f32>(0.010, 0.028, 0.061), smoothstep(ridge, ridge + aa, uv.y));
        c = mix(c, vec3<f32>(0.005, 0.014, 0.038), smoothstep(shoulder, shoulder + aa, uv.y));
        c = mix(c, ink, smoothstep(vale, vale + aa, uv.y) * 0.7);
        c = mix(c, ink, smoothstep(0.67, 1.0, uv.y));
    }
    let sky_before_orbit = c;
    let normal = delta / max(r, 0.0001);
    let phase = t * 0.76 + opening * 1.15;
    let head = dot(normal, vec2<f32>(cos(phase), sin(phase)));
    let glint = pow(max(0.0, head), 22.0);
    let breath = 0.5 + 0.5 * sin(t * 1.35);
    let arc = r - radius;
    let edge = line(arc, aa * 0.32, aa);
    let echo = line(arc + radius * 0.027, aa * 0.25, aa) + line(arc + radius * 0.125, aa * 0.18, aa) * 0.55;
    c += gold * (edge * (0.13 + glint * 0.58) + echo * (0.07 + 0.09 * breath));
    c += gold * exp(-abs(arc) * 115.0) * (0.009 + glint * 0.12);
    let cut = abs(vec2<f32>(max(abs(delta.x), abs(delta.y)) - radius, min(abs(delta.x), abs(delta.y))));
    let gem = cut.x + cut.y * 1.5;
    c += gold * (0.76 * (1.0 - smoothstep(0.008, 0.008 + aa, gem))
        + 0.26 * line(gem - 0.016, aa * 0.28, aa));
    // Two small cut stones, with quiet light behind the moving one.
    let orbit = radius * vec2<f32>(cos(phase), sin(phase));
    let d = min(length(delta - orbit), length(delta + orbit));
    c += gold * (exp(-d * 125.0) * 0.23 + (1.0 - smoothstep(0.0022, 0.0022 + aa, d)) * 0.83);
    let orbit_fade = mix(smoothstep(0.02, 0.34, flight), smoothstep(0.32, 0.80, flight), motion);
    c = mix(c, sky_before_orbit, orbit_fade);
    let rail_y = uv.y - 0.826;
    if (p.login.z < 0.5 && abs(rail_y) < 0.09 && abs(q.x) < p.login.y * 0.5 + 0.09) {
        let segment = p.login.y / 3.0;
        let half_span = 0.445 * segment;
        let sweep = 0.39 * sin(t * 2.3);
        // Each capsule contributes beyond both tips. Its light can overlap
        // the next one without being clipped to a rectangular segment.
        for (var i = 0; i < 3; i += 1) {
            let id = f32(i);
            let local_x = q.x - (id - 1.0) * segment;
            let nearest = clamp(local_x, -half_span, half_span);
            let dist = length(vec2<f32>(local_x - nearest, rail_y));
            let offset = nearest / max(segment, 0.001) - sweep;
            let shine = exp(-offset * offset * 21.0);
            let active_light = 0.32 + 0.64 * shine;
            let intensity = select(select(0.065, active_light, id == p.state.x), 0.9, id < p.state.x);
            let glow = exp(-dist * 185.0) * 0.115 + exp(-dist * dist * 3700.0) * 0.021;
            c += gold * intensity * (line(dist, 0.0014, aa) + glow) * (1.0 - smoothstep(0.0, 0.3, flight));
        }
    }
    let noise = hash(dot(pixel, vec2<f32>(0.067, 0.113))) - 0.5;
    c += noise * 0.0006;
    // A trace of the orbit remains only on the departing ink. The pixels
    // inside the aperture show the real scene, even during the transition.
    let rim = 1.0 - smoothstep(0.0, 0.035, abs(r - front - 0.01));
    let taper = smoothstep(0.0, 0.14, opening) * (1.0 - smoothstep(0.64, 0.97, opening));
    c += gold * rim * rim * taper * (0.046 + 0.085 * glint);
    // A stationary dissolve starts after the still emblem has faded out.
    let quiet = 1.0 - smoothstep(0.35, 0.95, flight);
    let cover = smoothstep(-feather, feather, r - front);
    return vec4<f32>(c, mix(quiet, cover, motion));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // The derivative before any return: Tint refuses one after a branch's.
    let aspect = max(p.scene.x, 0.1);
    let uv = (in.uv - vec2<f32>(0.5, 0.44)) * vec2<f32>(aspect, 1.0);
    let screen_r = length(uv);
    let aa = max(fwidth(screen_r), 0.0004);
    if (p.state.y < 0.5) {
        return login_scene(in.uv, in.position.xy);
    }
    let flight = p.scene.z;
    let t = p.scene.y + flight * flight * 12.0 * (1.0 - p.scene.w);
    let still = p.scene.w;
    let ranked = smoothstep(0.25, 0.75, p.state.z);
    let max_r = length(vec2<f32>(0.5 * aspect, 0.56)) + 0.04;
    // Begin with the entire aperture outside the picture, then feather
    // both edges continuously. No one-frame hole at the centre.
    let reveal = mix(-0.06, max_r + 0.06, smoothstep(0.40, 1.0, flight));
    let alpha = select(smoothstep(reveal - 0.065, reveal + 0.05, screen_r), 1.0 - smoothstep(0.28, 1.0, flight), still > 0.5);
    if (alpha < 0.002) { return vec4<f32>(0.0); }
    let zoom = 1.0 + pow(flight, 2.7) * 13.0 * (1.0 - still);
    let q = uv / zoom;
    let r = length(q);
    let league_col = tier_accent(p.state.w);
    let gold = mix(vec3<f32>(0.72, 0.48, 0.21), mix(vec3<f32>(0.82, 0.62, 0.28), league_col, 0.35), ranked);
    let light = mix(vec3<f32>(1.0, 0.81, 0.46), mix(vec3<f32>(1.0, 0.88, 0.58), league_col, 0.28), ranked);
    var c = vec3<f32>(0.008, 0.011, 0.026);
    // Broad, quiet nebular light; fine lines remain crisp above it.
    c += mix(vec3<f32>(0.085, 0.034, 0.125), league_col * 0.11, ranked * 0.45) * exp(-r * r * 6.0);
    c += vec3<f32>(0.025, 0.07, 0.105) * exp(-length(q - vec2<f32>(0.32, -0.12)) * 5.0);
    if (r < 0.42) {
        c += gold * exp(-abs(r - 0.155) * 48.0) * (0.075 + 0.035 * ranked);
    }
    // Three arms, turned as they reach out: the sine of three times the
    // bearing and that turn, without asking for the bearing itself.
    let to = q / max(r, 1e-6);
    let turn = r * 25.0 - t * 0.08;
    let arms = to.y * (3.0 - 4.0 * to.y * to.y) * cos(turn) + to.x * (4.0 * to.x * to.x - 3.0) * sin(turn);
    c += vec3<f32>(0.10, 0.052, 0.15) * (0.5 + 0.5 * arms) * exp(-r * 6.0) * 0.35;
    // Pre-table ornamental outer gold border frame (uniform aspect-corrected inset on all 4 sides)
    // plus subtle ranked arena axis connecting the flanking wings through the astrolabe.
    let table_screen = smoothstep(0.25, 0.75, p.state.y);
    let sp = (in.uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
    let half_ext = vec2<f32>(0.5 * aspect, 0.5);
    let frame_inset = 0.022;
    let outer_ext = half_ext - vec2<f32>(frame_inset, frame_inset);
    if (table_screen > 0.01 && any(abs(sp) > outer_ext - vec2<f32>(0.045))) {
        let inner_ext = outer_ext - vec2<f32>(0.0055, 0.0055);
        let outer_q = abs(sp) - outer_ext;
        let inner_q = abs(sp) - inner_ext;
        let outer_d = max(outer_q.x, outer_q.y);
        let inner_d = max(inner_q.x, inner_q.y);
        let frame_strength = mix(0.55, 1.0, ranked) * table_screen * (1.0 - smoothstep(0.0, 0.28, flight));
        let outer_line = line(outer_d, 0.00062, aa * 0.85);
        let inner_line = line(inner_d, 0.00038, aa * 0.85);
        // Subtle corner diamond clasps & gilded L-accents on all four corners.
        let corner_c = outer_ext - vec2<f32>(0.00275, 0.00275);
        let corner_p = abs(sp) - corner_c;
        let corner_dia = abs(corner_p.x) + abs(corner_p.y);
        let corner_gem = (1.0 - smoothstep(0.0044, 0.0044 + aa, corner_dia)) * 0.42;
        let corner_arm = (1.0 - smoothstep(0.026, 0.036, max(abs(corner_p.x), abs(corner_p.y)))) * outer_line * 0.36;
        c += gold * (outer_line * 0.24 + inner_line * 0.11 + corner_arm) * frame_strength;
        c += light * corner_gem * frame_strength;
    }
    if (ranked > 0.01 && abs(q.y) < 0.12) {
        let axis_limit = max(0.5 * aspect - frame_inset - 0.035, 0.25);
        let axis_fade = smoothstep(0.18, 0.34, abs(q.x)) * (1.0 - smoothstep(axis_limit * 0.72, axis_limit, abs(q.x)));
        let axis_line = line(q.y, 0.0005, aa) * axis_fade;
        let axis_glow = exp(-abs(q.y) * 95.0) * axis_fade * 0.045;
        c += gold * axis_line * 0.24 * ranked + league_col * axis_glow * ranked;
    }
    // The dial itself, a twelfth of a wide screen; around it is only the
    // light above.
    if (r < DIAL + aa) {
        let a = atan2(q.y, q.x);
        // Dark inset and a beveled brass carrier give the fine engraving depth.
        let carrier = 1.0 - smoothstep(0.0022, 0.0030, abs(r - 0.154));
        c *= 1.0 - (1.0 - smoothstep(0.141, 0.146, r)) * 0.36;
        let face_light = 0.45 + 0.55 * cos(a - 0.9);
        c += gold * carrier * (0.06 + max(0.0, face_light) * 0.13);
        c += light * ring(r, 0.1517, aa) * pow(max(0.0, cos(a + 0.8)), 8.0) * 0.36;
        let metal = 0.45 + 0.55 * pow(0.5 + 0.5 * cos(a - t * 0.12), 4.0);
        var etch = ring(r, 0.148, aa) * 0.4 + ring(r, 0.154, aa) * metal;
        etch += ring(r, 0.196, aa) * 0.22 + ring(r, 0.201, aa) * 0.09;
        if (ranked > 0.01) {
            etch += ring(r, 0.214, aa) * 0.14 * ranked;
        }
        // Engraved radial ticks, broken inner orbits and travelling highlights.
        let tick = abs(sin((a + 0.015 * t) * 48.0));
        etch += (1.0 - smoothstep(0.025, 0.09, tick)) * smoothstep(0.164, 0.166, r) * (1.0 - smoothstep(0.174, 0.176, r)) * 0.65;
        for (var i = 0; i < 3; i += 1) {
            let fi = f32(i);
            let angle = a + t * (0.045 + fi * 0.013) * select(1.0, -1.0, i == 1);
            let segmented = smoothstep(-0.7, -0.65, sin(angle * 3.0 + fi * 2.1));
            etch += ring(r, 0.100 + fi * 0.012, aa) * segmented * (0.22 + 0.1 * fi);
            let head = pow(max(0.0, cos(angle - fi * 2.1)), 60.0);
            c += light * exp(-abs(r - (0.100 + fi * 0.012)) * 750.0) * head * 0.7;
        }
        // Four mineral points, and a tiny breathing crystal at the aperture.
        let diamond = abs(q.x) + abs(q.y);
        etch += line(diamond - 0.071, 0.0007, aa) * 0.65;
        etch += line(diamond - 0.062, 0.0004, aa) * 0.23;
        let core = exp(-r * 110.0) * (0.7 + 0.12 * sin(t * 1.6));
        c += light * core * 1.3;
        // Four small cut stones hold the outer ring.
        for (var i = 0; i < 4; i += 1) {
            let angle = f32(i) * TAU * 0.25 + TAU * 0.125;
            let stone = q - vec2<f32>(cos(angle), sin(angle)) * 0.196;
            let cut = abs(stone.x) + abs(stone.y);
            let shape = 1.0 - smoothstep(0.006, 0.006 + aa, cut);
            c += mix(gold * 0.18, light * 0.55, step(stone.x, stone.y)) * shape;
            c += light * line(cut - 0.006, 0.0004, aa) * 0.32;
        }
        // A faceted, transparent core catches the inward stream.
        let facet = (1.0 - smoothstep(0.058, 0.061, diamond)) * 0.08;
        c += mix(vec3<f32>(0.07, 0.15, 0.27), gold, step(q.x, -q.y)) * facet;
        c += gold * etch;
    }
    // Each mote travels from the outer darkness into the aperture, then
    // respawns faintly at the edge (`baylee_client_core::passage`, which says
    // where each is, and in which columns and rows it can be seen: most
    // pixels have none).
    let length_of_tail = 0.002 + flight * 0.027;
    let lane = min(vec2<u32>(in.uv * f32(LANES)), vec2<u32>(LANES - 1u));
    var near = p.lanes[lane.x].x & p.lanes[lane.y].y;
    while (near != 0u) {
        let mote = p.motes[firstTrailingBit(near)];
        near &= near - 1u;
        let delta = q - mote.xy;
        let tangent = normalize(mote.xy);
        let along = abs(dot(delta, tangent));
        let across = abs(dot(delta, vec2<f32>(-tangent.y, tangent.x)));
        let tail = exp(-along / length_of_tail - across / 0.0009);
        let mote_alt = mix(vec3<f32>(0.41, 0.52, 0.85), league_col, ranked * 0.65);
        c += mix(gold, mote_alt, mote.w) * tail * mote.z;
    }
    // Three lights correspond to actual preparation milestones, not time.
    let below = q - vec2<f32>(0.0, 0.235);
    if (dot(below, below) < 0.0036) {
        for (var i = 0; i < 3; i += 1) {
            let fi = f32(i);
            let at = vec2<f32>((fi - 1.0) * 0.022, 0.235);
            let d = length(q - at);
            let lit = select(0.16, 1.0, p.state.x > fi);
            c += light * (exp(-d * 450.0) * 0.4 + (1.0 - smoothstep(0.0015, 0.0025, d))) * lit;
        }
    }
    if (flight > 0.42) {
        c += light * exp(-abs(screen_r - reveal) * 85.0) * smoothstep(0.42, 0.56, flight) * 0.45;
    }
    // Dither only the original backdrop, never the table being revealed.
    c += (hash(dot(in.position.xy, vec2<f32>(0.067, 0.113))) - 0.5) / 255.0;
    // Keep a dim impression of the dial on the first frame; no black cut.
    let lit = mix(vec3<f32>(0.004, 0.008, 0.022) + 0.25 * c, c, p.login.y);
    return vec4<f32>(lit, alpha * p.login.x);
}
