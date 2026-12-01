import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct DoorUniform {
    // x: time (s), y: hover (0..1), z: open_progress (0..1), w: motion (0 or 1)
    anim: vec4<f32>,
    // x: state (0=locked, 1=open, 2=solved, 3=claimed), y: special (0/1), z: press (0..1), w: seed
    flags: vec4<f32>,
}

@group(1) @binding(0) var<uniform> u: DoorUniform;

fn hash_u32(x: u32) -> f32 {
    var v = x * 747796405u + 2891336453u;
    v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    v = (v >> 22u) ^ v;
    return f32(v) * (1.0 / 4294967295.0);
}

fn rounded_box_sdf(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(radius);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - clamp(t, 0.0, 1.0);
    return 1.0 - inv * inv * inv;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let dp = max(fwidth(in.uv), vec2<f32>(0.0004));
    let aspect = clamp(dp.y / dp.x, 0.25, 4.0);
    let aa = max(dp.x, dp.y);

    let time = u.anim.x;
    let hover = clamp(u.anim.y, 0.0, 1.0);
    let open_p = clamp(u.anim.z, 0.0, 1.0);
    let motion = clamp(u.anim.w, 0.0, 1.0);

    let state = u.flags.x;
    let special = clamp(u.flags.y, 0.0, 1.0);
    let press = clamp(u.flags.z, 0.0, 1.0);
    let seed = u.flags.w;

    let is_locked = state < 0.5;
    let is_open = state >= 0.5 && state < 1.5;
    let is_solved = state >= 1.5 && state < 2.5;
    let is_opened = state >= 1.5;

    // Aspect-corrected coordinates centered at (0, 0), height = 1.0, width = aspect.
    let centered = (in.uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let half_ext = vec2<f32>(aspect * 0.5, 0.5);
    // Normalize corner radius & frame thickness for tall Door 24 (aspect < 0.85) so all 24 doors
    // share the exact same crisp architectural border width in screen pixels.
    let tall_scale = select(1.0, 0.40, aspect < 0.85);
    let corner_r = min(0.085 * tall_scale, min(half_ext.x, half_ext.y) * 0.30);
    let outer_d = rounded_box_sdf(centered, half_ext, corner_r);
    let outer_mask = 1.0 - smoothstep(-aa, aa, outer_d);
    if outer_mask <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Palette in linear RGB for crisp sRGB display output.
    let gold_warm = vec3<f32>(0.92, 0.64, 0.22);
    let gold_bright = vec3<f32>(1.0, 0.90, 0.58);
    let starlight = vec3<f32>(1.0, 0.95, 0.78);
    let candle_amber = vec3<f32>(0.96, 0.54, 0.14);
    let frost_rim = vec3<f32>(0.52, 0.49, 0.43);

    // Subtle organic candlelight flicker (frozen cleanly under reduce_motion).
    let flicker = 1.0
        + motion
            * (0.065 * sin(time * 3.7 + seed * 5.3)
                + 0.035 * cos(time * 6.9 + seed * 2.1));

    // Travelling diagonal champagne-gold border shimmer.
    let sweep_phase = select(0.28, fract(time * 0.26 + seed * 0.17), motion > 0.5);
    let diag = in.uv.x * 0.68 + in.uv.y * 0.42;
    let shimmer_wave = pow(0.5 + 0.5 * cos(6.283185 * (diag - sweep_phase)), 6.0);
    let hover_sweep = pow(
        0.5 + 0.5 * cos(6.283185 * (in.uv.x * 1.15 - in.uv.y * 0.55 - time * 0.65 * motion + seed)),
        4.0,
    );

    // Outer architectural frame thickness (narrower on locked doors, gilded on open/special).
    let frame_w = select(0.052, 0.066, special > 0.5 || is_open) * tall_scale;
    let inner_half = max(half_ext - vec2<f32>(frame_w), vec2<f32>(0.05));
    let inner_r = max(corner_r - frame_w * 0.5, 0.015);
    let inner_d = rounded_box_sdf(centered, inner_half, inner_r);
    let inside_mask = 1.0 - smoothstep(-aa, aa, inner_d);
    let frame_mask = clamp(outer_mask - inside_mask, 0.0, 1.0);

    // Normalized inner coordinates inside the doorway jamb [0..1] x [0..1].
    let pad_uv = vec2<f32>(frame_w / aspect, frame_w);
    let span_uv = max(vec2<f32>(1.0) - pad_uv * 2.0, vec2<f32>(0.01));
    let u_in = clamp((in.uv.x - pad_uv.x) / span_uv.x, 0.0, 1.0);
    let v_in = clamp((in.uv.y - pad_uv.y) / span_uv.y, 0.0, 1.0);

    // --- 1. LOCKED DOOR: delicate frosted architectural outline over the painting ---
    if is_locked {
        let base_tint = mix(vec3<f32>(0.025, 0.035, 0.048), vec3<f32>(0.045, 0.032, 0.020), special);
        let seam = 1.0 - smoothstep(0.0, 0.02 + aa * 2.0, abs(inner_d));
        let border_col = mix(frost_rim, gold_warm * 0.72, special * 0.75);
        let col = mix(base_tint, border_col, clamp(frame_mask * 0.78 + seam * 0.35, 0.0, 1.0));
        let alpha = mix(0.22, 0.62, frame_mask) * outer_mask;
        return vec4<f32>(col, alpha);
    }

    // --- 2. RECESSED ILLUMINATED DOORWAY INTERIOR (behind the hinged door panel) ---
    // Sunken architectural shadow around the top/left/right jamb so the niche reads deeply recessed.
    let top_depth = smoothstep(0.0, 0.24, v_in);
    let side_depth = smoothstep(0.0, 0.14, u_in) * smoothstep(0.0, 0.14, 1.0 - u_in);
    let niche_depth = 0.35 + 0.65 * top_depth * side_depth;

    // Warm hearth-lit tavern interior gradient (brighter & star-flooded while opening).
    let light_center = vec2<f32>(0.58, 0.56);
    let q = (vec2<f32>(u_in, v_in) - light_center) * vec2<f32>(max(aspect, 0.7), 1.0);
    let rad = length(q);
    let hearth = exp(-rad * 2.15) * flicker;
    let floor_glow = exp(-length((vec2<f32>(u_in, v_in) - vec2<f32>(0.58, 0.92)) * vec2<f32>(1.1, 2.2)) * 2.4);

    // Starlight shafts & 4-point star sparkle radiating from behind the threshold.
    let ang = atan2(q.y, q.x);
    let shafts = pow(0.5 + 0.5 * cos(ang * 8.0 - time * 0.85 * motion + seed * 3.1), 3.0) * exp(-rad * 2.3);
    let cross_star = (exp(-abs(q.x) * 18.0) * exp(-abs(q.y) * 3.8)
        + exp(-abs(q.y) * 18.0) * exp(-abs(q.x) * 3.8))
        * 0.55;

    // Subtle rising golden stardust motes inside the doorway using integer lattice hash.
    let cell_p = vec2<f32>(u_in * 7.0, v_in * 7.0 + time * 0.55 * motion);
    let cell_id = vec2<u32>(vec2<i32>(floor(cell_p)) + vec2<i32>(32, 32));
    let cell_f = fract(cell_p) - vec2<f32>(0.5);
    let h1 = hash_u32(cell_id.x * 374761393u + cell_id.y * 668265263u + u32(seed * 100.0));
    let h2 = hash_u32(cell_id.x * 1274126177u + cell_id.y * 1911520717u);
    let mote_off = (vec2<f32>(h1, h2) - vec2<f32>(0.5)) * 0.55;
    let mote_d = length(cell_f - mote_off);
    let mote_twinkle = 0.5 + 0.5 * sin(time * 4.5 * motion + h1 * 18.0);
    let motes = (1.0 - smoothstep(0.03, 0.14, mote_d)) * step(0.62, h1) * mote_twinkle;

    // Opening burst intensity peaks dramatically during the door-swing animation.
    let opening_burst = select(0.0, sin(open_p * 3.1415926) * 0.85 + open_p * 0.70, is_open && open_p > 0.001);
    let solved_boost = select(0.0, 0.25, is_solved);
    let hover_boost = hover * 0.28 + press * 0.18;

    let interior_deep = vec3<f32>(0.022, 0.014, 0.012);
    let interior_mid = vec3<f32>(0.11, 0.048, 0.018);
    var interior_col = mix(interior_deep, interior_mid, niche_depth * 0.72);
    interior_col += candle_amber * hearth * (0.48 + solved_boost + hover_boost + opening_burst * 0.85);
    interior_col += gold_warm * floor_glow * (0.28 + hover * 0.18 + opening_burst * 0.45);
    interior_col += gold_bright * shafts * (0.14 + solved_boost * 0.35 + hover * 0.24 + opening_burst * 1.15);
    interior_col += starlight * cross_star * (0.10 + solved_boost * 0.30 + opening_burst * 1.25);
    interior_col += starlight * motes * (0.22 + hover * 0.25 + opening_burst * 0.95);

    // Subtle warm radial flood as open_p approaches 1.0 right before entering the 3D puzzle table.
    let threshold_flood = select(0.0, pow(open_p, 2.2) * 0.58, is_open);
    interior_col = mix(interior_col, starlight, threshold_flood);

    // --- 3. HINGED WOODEN / GILDED DOOR PANEL WITH 2.5D PERSPECTIVE FOLD ---
    // Hover peeks an Open door ajar (~25 deg); clicking swings it wide open (~77 deg).
    // Already-opened (Solved/Claimed) doors rest wide ajar (~74..78 deg) with folded shutter on left!
    let open_ease = ease_out_cubic(open_p);
    let swing = select(
        mix(hover * 0.44, 1.35, open_ease),
        1.28 + hover * 0.08,
        is_opened,
    );
    let sin_s = sin(swing);
    let cos_s = cos(swing);
    // Projected width of the hinged shutter leaf (1.0 when closed -> ~0.22 when folded open).
    let leaf_w = max(0.16, cos_s);
    let t_leaf = clamp(u_in / leaf_w, 0.0, 1.0);
    // Perspective vertical taper on the swinging outer edge.
    let taper = 0.075 * sin_s * t_leaf;
    let v_leaf = clamp((v_in - taper) / max(1.0 - 2.0 * taper, 0.2), 0.0, 1.0);

    let leaf_x_mask = 1.0 - smoothstep(leaf_w - aa * 2.2, leaf_w + aa * 2.2, u_in);
    let leaf_y_mask = smoothstep(taper - aa * 2.0, taper + aa * 2.0, v_in)
        * (1.0 - smoothstep(1.0 - taper - aa * 2.0, 1.0 - taper + aa * 2.0, v_in));
    let leaf_mask = leaf_x_mask * leaf_y_mask;

    // Cast shadow thrown by the open/ajar shutter onto the recessed interior to its right.
    let shadow_span = 0.03 + 0.14 * sin_s;
    let cast_shadow = (1.0 - leaf_mask)
        * smoothstep(leaf_w + shadow_span, leaf_w, u_in)
        * step(leaf_w - 0.01, u_in)
        * sin_s;
    interior_col *= 1.0 - cast_shadow * 0.58;

    // Painted timber & gilded moldings on the shutter face.
    let wood_base = mix(
        vec3<f32>(0.075, 0.042, 0.025),
        vec3<f32>(0.135, 0.040, 0.032),
        special,
    );
    let wood_grain = 0.5 + 0.5 * sin(t_leaf * 28.0 + seed * 4.0) * cos(v_leaf * 6.0 + seed);
    var leaf_col = wood_base * (0.86 + 0.22 * wood_grain);

    // Carved inner recessed wooden panel bevel.
    let inset_box = max(abs(t_leaf - 0.5) - 0.30, abs(v_leaf - 0.5) - 0.33);
    let bevel_line = 1.0 - smoothstep(0.0, 0.035, abs(inset_box));
    let bevel_tint = mix(vec3<f32>(0.24, 0.15, 0.07), gold_warm * 0.72, special * 0.75 + hover * 0.35);
    leaf_col = mix(leaf_col, bevel_tint, bevel_line * 0.70);

    // Two antique brass hinges along the left edge.
    let hinge_x = 1.0 - smoothstep(0.08, 0.13, t_leaf);
    let hinge_y = (1.0 - smoothstep(0.035, 0.06, abs(v_leaf - 0.24)))
        + (1.0 - smoothstep(0.035, 0.06, abs(v_leaf - 0.76)));
    let hinge_mask = clamp(hinge_x * hinge_y, 0.0, 1.0);
    leaf_col = mix(leaf_col, gold_warm * 0.85, hinge_mask * 0.85);

    // Gleaming golden doorknob/ring on the right latch side of the shutter.
    let knob_p = (vec2<f32>(t_leaf, v_leaf) - vec2<f32>(0.83, 0.52)) * vec2<f32>(max(aspect * leaf_w, 0.35), 1.0);
    let knob_mask = 1.0 - smoothstep(0.032, 0.058, length(knob_p));
    let knob_col = mix(gold_warm, gold_bright, 0.45 + hover * 0.55);
    leaf_col = mix(leaf_col, knob_col, knob_mask * (1.0 - step(0.95, sin_s) * 0.45));

    // Perspective shading: as the leaf swings open, its face darkens subtly except the sunlit outer edge.
    let angle_shade = mix(1.0, 0.52 + 0.48 * t_leaf, sin_s);
    leaf_col *= angle_shade;

    // Bright warm golden candlelight rim-light along the swinging outer edge of the door!
    let outer_edge_glow = smoothstep(0.84, 1.0, t_leaf) * (0.28 + 0.65 * hover + 0.95 * sin_s);
    leaf_col += mix(candle_amber, gold_bright, 0.55) * outer_edge_glow;

    // Warm candlelight seeping around the closed right/bottom crack on Open doors at rest!
    let seam_crack = select(
        0.0,
        (smoothstep(0.86, 1.0, u_in) * 0.65 + smoothstep(0.88, 1.0, v_in) * 0.32)
            * (1.0 - open_ease)
            * flicker,
        is_open,
    );
    leaf_col += candle_amber * seam_crack * (0.42 + hover * 0.65);

    // Subtle shimmer wash across the panel when hovered.
    leaf_col += gold_warm * hover * (0.10 + 0.14 * hover_sweep);

    // Composite interior + hinged door leaf.
    // Closed Open door is gently semi-translucent (0.60..0.74) so the tavern artwork breathes through;
    // Opened doorway interior & folded shutter are rich & solid (0.90..0.96) so the niche pops clearly!
    let closed_leaf_alpha = mix(0.58, 0.88, clamp(hover * 0.38 + sin_s * 0.62, 0.0, 1.0));
    let opened_interior_alpha = mix(0.88, 0.95, clamp(hover * 0.35 + opening_burst * 0.55, 0.0, 1.0));
    let body_col = mix(interior_col, leaf_col, leaf_mask);
    let body_alpha = mix(opened_interior_alpha, closed_leaf_alpha, leaf_mask);

    // --- 4. SCULPTED METALLIC GOLD DOOR FRAME & SHIMMER ---
    // Cross-sectional ridge profile across the frame width gives real chamfered gold depth.
    let frame_t = clamp(-outer_d / max(frame_w, 0.001), 0.0, 1.0);
    let ridge = sin(frame_t * 3.1415926);
    let top_light = clamp(0.68 + 0.32 * (1.0 - in.uv.y), 0.0, 1.0);
    let bronze_dark = vec3<f32>(0.28, 0.17, 0.06);
    let base_gold = mix(
        vec3<f32>(0.52, 0.34, 0.13),
        gold_warm,
        clamp(0.42 + special * 0.42 + select(0.0, 0.28, is_open), 0.0, 1.0),
    );
    var frame_col = mix(bronze_dark, base_gold, 0.38 + 0.62 * ridge) * top_light;
    let frame_shimmer = select(
        shimmer_wave * (0.35 + special * 0.35) + hover * (0.45 + 0.42 * hover_sweep),
        shimmer_wave * 0.22 + hover * (0.42 + 0.38 * hover_sweep) + solved_boost * 0.75,
        is_opened,
    );
    frame_col = mix(
        frame_col,
        gold_bright,
        clamp((frame_shimmer + press * 0.30 + opening_burst * 0.60) * (0.55 + 0.45 * ridge), 0.0, 0.92),
    );

    // Inner hairline accent separating jamb from opening.
    let inner_rim = 1.0 - smoothstep(0.0, aa * 2.4, abs(inner_d));
    let rim_col = mix(gold_warm, starlight, clamp(hover * 0.55 + opening_burst * 0.85, 0.0, 1.0));

    // Tiny gilded corner studs on the frame for Open & special doors.
    let corner_dist = length(abs(centered) - (half_ext - vec2<f32>(frame_w * 0.52)));
    let stud = (1.0 - smoothstep(frame_w * 0.18, frame_w * 0.34 + aa, corner_dist))
        * select(0.45, 1.0, special > 0.5 || is_open);
    frame_col = mix(frame_col, starlight, stud * 0.65);

    var final_col = mix(body_col, frame_col, frame_mask);
    final_col = mix(final_col, rim_col, inner_rim * (0.48 + hover * 0.40 + opening_burst * 0.45));
    let frame_alpha = mix(0.86, 0.99, clamp(special * 0.35 + hover * 0.45 + select(0.0, 0.30, is_open), 0.0, 1.0));
    let final_alpha = mix(body_alpha, frame_alpha, frame_mask) * outer_mask;

    return vec4<f32>(final_col, final_alpha);
}
