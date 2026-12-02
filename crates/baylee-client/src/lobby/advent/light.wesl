import bevy_ui_render::ui_vertex_output::UiVertexOutput;

// Dual-mode Winter Sanctum shader:
// - Mode 0 (params.w < 1.5): Lobby Advent entry plaque (carved dark-oak & wrought-brass crest)
//     x: time (s), y: motion (0/1), z: hover (0..1), w: unsolved (0/1)
// - Mode 1 (params.w >= 1.5): Calendar backdrop ambient atmosphere (falling snow + rising
//     warm golden magic motes + subtle antique-brass hairline & edge vignette over winter_sanctum.jpg)
//     x: time (s), y: motion (0/1), z: opening_glow (0..1), w: 2.0
@group(1) @binding(0) var<uniform> params: vec4<f32>;

fn hash_u32(x: u32) -> f32 {
    var v = x * 747796405u + 2891336453u;
    v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    v = (v >> 22u) ^ v;
    return f32(v) * (1.0 / 4294967295.0);
}

fn hash_cell(ix: i32, iy: i32, salt: u32) -> f32 {
    let ux = u32(ix + 8192);
    let uy = u32(iy + 8192);
    return hash_u32(ux * 374761393u + uy * 668265263u + salt * 1442695041u);
}

fn rounded_box_sdf(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let r = min(radius, min(half_size.x, half_size.y));
    let q = abs(p) - half_size + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let line = b - a;
    return length(p - a - line * clamp(dot(p - a, line) / dot(line, line), 0.0, 1.0));
}

// Six engraved arcane winter-star arms with paired filigree branches.
fn winter_star(p: vec2<f32>, radius: f32, aa: f32) -> f32 {
    var d = radius;
    for (var i = 0u; i < 6u; i = i + 1u) {
        let angle = f32(i) * 1.047198 - 1.570796;
        let ray = vec2<f32>(cos(angle), sin(angle));
        let arm = vec2<f32>(dot(p, ray), abs(dot(p, vec2<f32>(-ray.y, ray.x))));
        d = min(d, segment(arm, vec2<f32>(0.0), vec2<f32>(radius, 0.0)));
        d = min(d, segment(arm, radius * vec2<f32>(0.47, 0.0), radius * vec2<f32>(0.75, 0.25)));
        d = min(d, segment(arm, radius * vec2<f32>(0.70, 0.0), radius * vec2<f32>(0.89, 0.16)));
    }
    return 1.0 - smoothstep(0.006, 0.011 + aa, d);
}

// Soft drifting snowflake parallax layer over the Winter Sanctum painting.
fn snow_layer(
    uv: vec2<f32>,
    aspect: f32,
    cols: f32,
    speed_y: f32,
    drift_x: f32,
    sway_amp: f32,
    flake_r: f32,
    density: f32,
    time: f32,
    motion: f32,
    salt: u32,
) -> f32 {
    let t = time * motion;
    let scaled = vec2<f32>(
        uv.x * cols * aspect + t * drift_x + sin(uv.y * 5.0 + t * 0.7) * sway_amp,
        uv.y * cols - t * speed_y,
    );
    let fl = floor(scaled);
    let ix = i32(fl.x);
    let iy = i32(fl.y);
    let f = fract(scaled) - vec2<f32>(0.5);
    let h1 = hash_cell(ix, iy, salt);
    let h2 = hash_cell(ix, iy, salt + 19u);
    let h3 = hash_cell(ix, iy, salt + 47u);
    let jitter = vec2<f32>(
        (h1 - 0.5) * 0.62 + sin(t * (1.2 + h3) + h2 * 6.283185) * 0.11,
        (h2 - 0.5) * 0.62,
    );
    let d = length(f - jitter);
    let r = flake_r * (0.65 + 0.55 * h3);
    let soft = 1.0 - smoothstep(r * 0.35, r, d);
    return soft * step(1.0 - density, h1) * (0.55 + 0.45 * h3);
}

// Rising warm golden arcane magic motes floating around the Winter Sanctum eaves & hearth.
fn golden_mote_layer(
    uv: vec2<f32>,
    aspect: f32,
    cols: f32,
    rise_speed: f32,
    density: f32,
    time: f32,
    motion: f32,
    salt: u32,
) -> f32 {
    let t = time * motion;
    let scaled = vec2<f32>(
        uv.x * cols * aspect + sin(uv.y * 4.2 - t * 0.55) * 0.22,
        uv.y * cols + t * rise_speed,
    );
    let fl = floor(scaled);
    let ix = i32(fl.x);
    let iy = i32(fl.y);
    let f = fract(scaled) - vec2<f32>(0.5);
    let h1 = hash_cell(ix, iy, salt);
    let h2 = hash_cell(ix, iy, salt + 29u);
    let h3 = hash_cell(ix, iy, salt + 61u);
    let pos = vec2<f32>(
        (h1 - 0.5) * 0.64 + cos(t * (1.1 + h3 * 0.9) + h1 * 6.283185) * 0.14,
        (h2 - 0.5) * 0.64,
    );
    let d = length(f - pos);
    let twinkle = 0.35 + 0.65 * pow(0.5 + 0.5 * sin(t * (2.6 + h3 * 2.8) + h2 * 17.0), 2.0);
    let core = 1.0 - smoothstep(0.02, 0.085, d);
    let halo = exp(-d * 5.2) * 0.52;
    return (core + halo) * step(1.0 - density, h1) * twinkle;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = max(in.size, vec2<f32>(1.0, 1.0));
    let p_px = (in.uv - vec2<f32>(0.5)) * size;
    let half_ext = size * 0.5;
    let aa_px = max(0.85, max(fwidth(p_px.x), fwidth(p_px.y)));
    let r_px = min(in.border_radius_x.x, min(half_ext.x, half_ext.y));
    let clip_d = rounded_box_sdf(p_px, half_ext, r_px);
    let clip_mask = 1.0 - smoothstep(-aa_px, aa_px, clip_d);
    if clip_mask <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // --- MODE 1: CALENDAR BACKDROP AMBIENT SNOW & WARM GOLDEN MAGIC MOTES ---
    if params.w >= 1.5 {
        let time = params.x;
        let motion = clamp(params.y, 0.0, 1.0);
        let boost = clamp(params.z, 0.0, 1.0);
        let aspect = clamp(size.x / size.y, 0.5, 3.0);

        // Three parallax snow layers drifting softly across the Winter Sanctum night.
        let snow_far = snow_layer(in.uv, aspect, 18.0, 0.24, 0.09, 0.18, 0.075, 0.32, time, motion, 101u);
        let snow_mid = snow_layer(in.uv, aspect, 11.0, 0.42, 0.16, 0.25, 0.095, 0.24, time, motion, 211u);
        let snow_near = snow_layer(in.uv, aspect, 6.5, 0.64, 0.24, 0.32, 0.115, 0.14, time, motion, 307u);
        let snow = clamp(snow_far * 0.45 + snow_mid * 0.72 + snow_near * 0.90, 0.0, 1.0);

        // Warm golden magic motes drifting gently upward around the eaves, lanterns, and sky.
        let motes_a = golden_mote_layer(in.uv, aspect, 11.5, 0.22, 0.22, time, motion, 409u);
        let motes_b = golden_mote_layer(in.uv, aspect, 7.2, 0.34, 0.15, time, motion, 521u);
        let sanctum_warmth = exp(-length((in.uv - vec2<f32>(0.50, 0.46)) * vec2<f32>(1.15, 1.35)) * 1.15);
        let motes = clamp((motes_a * 0.72 + motes_b * 0.92) * (0.45 + 0.85 * sanctum_warmth), 0.0, 1.2);

        // Subtle warm tavern vignette at the extreme frame edges + antique-brass inner hairline.
        let edge_dist = -clip_d;
        let rim_vig = (1.0 - smoothstep(0.0, min(size.x, size.y) * 0.085, edge_dist)) * 0.36;
        let brass_line = (1.0 - smoothstep(0.0, 1.6 + aa_px, abs(edge_dist - 2.0))) * 0.42;

        let snow_col = vec3<f32>(0.92, 0.96, 1.0);
        let mote_col = vec3<f32>(1.0, 0.84, 0.42);
        let brass_col = vec3<f32>(0.88, 0.62, 0.22);
        let shadow_col = vec3<f32>(0.02, 0.012, 0.008);

        // Premultiplied-style clean alpha blend: keeps the painted sanctuary bright and crisp!
        let glow_alpha = clamp(snow * 0.56 + motes * (0.58 + boost * 0.22) + brass_line * 0.70, 0.0, 0.92);
        let total_alpha = clamp(rim_vig + glow_alpha * (1.0 - rim_vig * 0.5), 0.0, 0.94);
        var col = shadow_col * rim_vig;
        col += snow_col * snow * 0.58;
        col += mote_col * motes * (0.72 + boost * 0.28);
        col += brass_col * brass_line * 0.78;
        let out_col = col / max(total_alpha, 0.001);
        return vec4<f32>(clamp(out_col, vec3<f32>(0.0), vec3<f32>(1.0)), total_alpha * clip_mask);
    }

    // --- MODE 0: LOBBY WINTER SANCTUM ENTRY PLAQUE ---
    let dp = max(fwidth(in.uv), vec2<f32>(0.00001));
    let aspect = dp.y / dp.x;
    let p = vec2<f32>(in.uv.x * aspect, in.uv.y);
    let aa = dp.y;

    let brass = vec3<f32>(0.86, 0.58, 0.20);
    let gold_hi = vec3<f32>(1.0, 0.88, 0.54);
    let starlight = vec3<f32>(1.0, 0.94, 0.76);
    let hearth = smoothstep(0.0, 0.92, 1.0 - length((in.uv - vec2<f32>(0.5)) * vec2<f32>(1.28, 0.86)));
    // Carved dark-oak & warm midnight-hearth palette (replaces cold teal/cyan sci-fi box).
    var color = mix(vec3<f32>(0.048, 0.026, 0.016), vec3<f32>(0.155, 0.078, 0.032), hearth);

    let edges = vec2<f32>(min(p.x, aspect - p.x), min(p.y, 1.0 - p.y));
    let edge = min(edges.x, edges.y);
    let rail = 1.0 - smoothstep(0.004, 0.009 + aa, abs(edge - 0.068));
    let outer_rail = 1.0 - smoothstep(0.003, 0.007 + aa, abs(edge - 0.028));

    let end = min(p.x, aspect - p.x);
    let medallion = vec2<f32>(end - 0.53, p.y - 0.5);
    let ring = 1.0 - smoothstep(0.004, 0.009 + aa, abs(length(medallion) - 0.30));
    let inner_ring = 1.0 - smoothstep(0.003, 0.007 + aa, abs(length(medallion) - 0.24));
    let rays = winter_star(medallion, 0.215, aa);
    let diamond = 1.0 - smoothstep(
        0.005,
        0.012 + aa,
        abs(abs(end - 0.115) + abs(p.y - 0.5) - 0.052),
    );

    let glint = pow(0.5 + 0.5 * cos(6.283185 * (in.uv.x * 1.4 - params.x / 5.2)), 2.5);
    let shine = params.y * glint;
    let breath = 0.5 + 0.5 * sin(params.x * 2.2 * params.y);

    // Warm candlelight lift when an unsolved door awaits or on hover/press.
    color += vec3<f32>(0.16, 0.082, 0.022) * (0.38 * params.w * (0.72 + 0.28 * breath) + params.z * 0.95) * (0.45 + 0.55 * hearth);
    color = mix(
        color,
        mix(brass, gold_hi, shine * 0.55 + params.z * 0.35),
        clamp(0.65 * rail + 0.35 * outer_rail + 0.52 * ring + 0.26 * inner_ring + 0.92 * diamond, 0.0, 1.0),
    );
    color = mix(color, mix(gold_hi, starlight, 0.45 + shine * 0.45), rays * (0.78 + 0.20 * params.z));

    return vec4<f32>(color, clip_mask);
}
