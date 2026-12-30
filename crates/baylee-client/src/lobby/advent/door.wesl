import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client::lobby::advent::common::{cell_hash, rounded_box_sdf};

struct DoorUniform {
    // x: time (s), y: hover (0..1), z: open_progress (0..1), w: motion (0 or 1)
    anim: vec4<f32>,
    // x: state (0=locked, 1=open, 2=solved, 3=claimed), y: special (0/1), z: press (0..1), w: seed
    flags: vec4<f32>,
}

@group(1) @binding(0) var<uniform> u: DoorUniform;

fn hash_cell(ix: i32, iy: i32, salt: u32) -> f32 {
    return cell_hash(ix, iy, salt, 4096);
}

fn vnoise(p: vec2<f32>, salt: u32) -> f32 {
    let fl = floor(p);
    let f = fract(p);
    let s = f * f * (vec2<f32>(3.0) - 2.0 * f);
    let ix = i32(fl.x);
    let iy = i32(fl.y);
    let a = hash_cell(ix, iy, salt);
    let b = hash_cell(ix + 1, iy, salt);
    let c = hash_cell(ix, iy + 1, salt);
    let d = hash_cell(ix + 1, iy + 1, salt);
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - clamp(t, 0.0, 1.0);
    return 1.0 - inv * inv * inv;
}

// Engraved arcane corner bracket & scrolled diamond filigree inside a rectangle.
fn corner_filigree(p: vec2<f32>, half_ext: vec2<f32>, span: f32, thickness: f32, aa: f32) -> f32 {
    let q = half_ext - abs(p);
    let in_x = step(q.x, span);
    let in_y = step(q.y, span);
    let arm_h = (1.0 - smoothstep(thickness * 0.5, thickness * 0.5 + aa, abs(q.y - thickness * 1.45))) * in_x;
    let arm_v = (1.0 - smoothstep(thickness * 0.5, thickness * 0.5 + aa, abs(q.x - thickness * 1.45))) * in_y;
    let diag_c = q - vec2<f32>(thickness * 2.75);
    let fleur_d = abs(diag_c.x) + abs(diag_c.y) - thickness * 1.15;
    let fleur = 1.0 - smoothstep(-aa, aa, fleur_d);
    let scroll_ring = 1.0 - smoothstep(thickness * 0.35, thickness * 0.35 + aa, abs(length(q - vec2<f32>(span * 0.56)) - span * 0.16));
    let scroll_clip = step(q.x, span * 0.92) * step(q.y, span * 0.92);
    return clamp(max(max(arm_h, arm_v), max(fleur, scroll_ring * scroll_clip * 0.72)), 0.0, 1.0);
}

// Delicate engraved arcane rune-ring & compass sigil in pixel space that illuminates on hover / opening.
fn arcane_rune_sigil(p_px: vec2<f32>, radius_px: f32, stroke_px: f32, time: f32, motion: f32, aa: f32) -> f32 {
    let dist = length(p_px);
    let ang = atan2(p_px.y, p_px.x);
    let spin = time * 0.45 * motion;

    let outer_ring = 1.0 - smoothstep(stroke_px, stroke_px + aa, abs(dist - radius_px));
    let inner_ring = 1.0 - smoothstep(stroke_px * 0.75, stroke_px * 0.75 + aa, abs(dist - radius_px * 0.72));

    // Rotating 8-point arcane notch ticks between the twin rune rings.
    let notch_ang = abs(fract((ang + spin) * (4.0 / 3.1415926)) - 0.5);
    let in_band = smoothstep(radius_px * 0.70, radius_px * 0.76, dist)
        * (1.0 - smoothstep(radius_px * 0.96, radius_px * 1.02, dist));
    let notches = (1.0 - smoothstep(0.06, 0.14, notch_ang)) * in_band;

    // Subtle 4-point compass diamond inscribed inside the inner ring.
    let rot_c = cos(-spin * 0.6);
    let rot_s = sin(-spin * 0.6);
    let rp = vec2<f32>(
        p_px.x * rot_c - p_px.y * rot_s,
        p_px.x * rot_s + p_px.y * rot_c,
    );
    let diamond = abs(abs(rp.x) + abs(rp.y) - radius_px * 0.68);
    let diamond_line = 1.0 - smoothstep(stroke_px * 0.75, stroke_px * 0.75 + aa, diamond);

    return clamp(outer_ring * 0.85 + inner_ring * 0.65 + notches * 0.70 + diamond_line * 0.55, 0.0, 1.0);
}

// Integer-hashed rising golden magic sparks / motes layer.
fn magic_mote_layer(
    uv: vec2<f32>,
    density: vec2<f32>,
    drift: vec2<f32>,
    time: f32,
    motion: f32,
    seed_salt: u32,
    threshold: f32,
) -> f32 {
    let cell_p = uv * density + drift * time * motion;
    let fl = floor(cell_p);
    let ix = i32(fl.x);
    let iy = i32(fl.y);
    let f = fract(cell_p) - vec2<f32>(0.5);
    let h1 = hash_cell(ix, iy, seed_salt);
    // About half the cells hold no mote.
    if h1 < threshold {
        return 0.0;
    }
    let h2 = hash_cell(ix, iy, seed_salt + 17u);
    let h3 = hash_cell(ix, iy, seed_salt + 41u);
    let sway = vec2<f32>(sin(time * 2.4 * motion + h3 * 6.283185) * 0.14, 0.0);
    let off = (vec2<f32>(h1, h2) - vec2<f32>(0.5)) * 0.58 + sway;
    let d = length(f - off);
    let twinkle = 0.45 + 0.55 * sin(time * (3.6 + h3 * 3.2) * motion + h2 * 19.0);
    let core = 1.0 - smoothstep(0.025, 0.11, d);
    let halo = exp(-d * 6.5) * 0.45;
    return (core + halo) * twinkle;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = max(in.size, vec2<f32>(1.0, 1.0));
    let aspect = clamp(size.x / size.y, 0.25, 4.0);
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let half_ext = size * 0.5;
    let min_dim = min(size.x, size.y);
    let aa = max(0.85, max(fwidth(p.x), fwidth(p.y)));

    let time = u.anim.x;
    let hover = clamp(u.anim.y, 0.0, 1.0);
    let open_p = clamp(u.anim.z, 0.0, 1.0);
    let motion = clamp(u.anim.w, 0.0, 1.0);

    let state = u.flags.x;
    let special = clamp(u.flags.y, 0.0, 1.0);
    let press = clamp(u.flags.z, 0.0, 1.0);
    let seed = u.flags.w;
    let seed_u = u32(seed * 97.0) + 11u;

    let is_locked = state < 0.5;
    let is_open = state >= 0.5 && state < 1.5;
    let is_solved = state >= 1.5 && state < 2.5;
    let is_opened = state >= 1.5;

    // Exact pixel-matched outer radius & DPR-consistent architectural wrought-brass border.
    // All 24 doors (including tall Door 24) share the exact same physical border thickness
    // and exact concentric inner radius: R_inner = max(R_outer - frame_w, 0.0).
    let dpr = clamp(
        select(min_dim / 96.0, in.border_radius_x.x / 8.0, in.border_radius_x.x > 0.5),
        0.72,
        3.0,
    );
    let r_outer = min(
        select(8.0 * dpr, in.border_radius_x.x, in.border_radius_x.x > 0.5),
        min(half_ext.x, half_ext.y),
    );
    let outer_d = rounded_box_sdf(p, half_ext, r_outer);
    let outer_mask = 1.0 - smoothstep(-aa, aa, outer_d);
    if outer_mask <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Warm dark-fantasy & MTG artifact palette (linear RGB).
    let oak_deep = vec3<f32>(0.042, 0.021, 0.011);
    let oak_warm = vec3<f32>(0.105, 0.052, 0.024);
    let mahogany_deep = vec3<f32>(0.082, 0.019, 0.014);
    let mahogany_warm = vec3<f32>(0.168, 0.044, 0.025);
    let bronze_shadow = vec3<f32>(0.125, 0.072, 0.025);
    let brass_antique = vec3<f32>(0.54, 0.34, 0.11);
    let gold_warm = vec3<f32>(0.88, 0.60, 0.19);
    let gold_bright = vec3<f32>(1.0, 0.88, 0.54);
    let starlight = vec3<f32>(1.0, 0.95, 0.78);
    let candle_ember = vec3<f32>(0.90, 0.38, 0.08);
    let candle_amber = vec3<f32>(0.98, 0.58, 0.15);
    let arcane_rune = vec3<f32>(1.0, 0.84, 0.44);

    // Organic hearth candlelight flicker (cleanly frozen under reduce_motion).
    let flicker = 1.0
        + motion
            * (0.060 * sin(time * 3.4 + seed * 5.3)
                + 0.032 * cos(time * 6.7 + seed * 2.1));

    // Noble diagonal brass sheen & enchanted hover arcane shimmer wave.
    let sweep_phase = select(0.28, fract(time * 0.22 + seed * 0.17), motion > 0.5);
    let diag = in.uv.x * 0.66 + in.uv.y * 0.44;
    let shimmer_wave = pow(0.5 + 0.5 * cos(6.283185 * (diag - sweep_phase)), 6.0);
    let hover_sweep = pow(
        0.5 + 0.5 * cos(6.283185 * (in.uv.x * 1.10 - in.uv.y * 0.55 - time * 0.75 * motion + seed)),
        4.0,
    );

    // Concentric wrought-brass frame geometry.
    let frame_w = select(
        select(4.2, 5.2, special > 0.5 || is_open),
        3.2,
        is_locked,
    ) * dpr;
    let inner_half = max(half_ext - vec2<f32>(frame_w), vec2<f32>(2.0));
    let r_inner = max(r_outer - frame_w, 0.0);
    let inner_d = rounded_box_sdf(p, inner_half, r_inner);
    let inside_mask = 1.0 - smoothstep(-aa, aa, inner_d);
    let frame_mask = clamp(outer_mask - inside_mask, 0.0, 1.0);

    // Normalized inner coordinates inside the doorway jamb [0..1] x [0..1].
    let inner_size = max(inner_half * 2.0, vec2<f32>(1.0));
    let u_in = clamp((p.x + inner_half.x) / inner_size.x, 0.0, 1.0);
    let v_in = clamp((p.y + inner_half.y) / inner_size.y, 0.0, 1.0);

    // --- 1. LOCKED DOOR: veiled carved-oak & antique-brass shutter outline ---
    if is_locked {
        let grain = vnoise(vec2<f32>(u_in * 14.0, v_in * 3.5) + vec2<f32>(seed), seed_u);
        let veil = mix(oak_deep * 0.92, mahogany_deep * 0.92, special) * (0.85 + 0.30 * grain);
        let frame_t = clamp(-outer_d / max(frame_w, 0.001), 0.0, 1.0);
        let ridge = sin(frame_t * 3.1415926);
        let top_light = clamp(0.72 + 0.28 * (1.0 - in.uv.y), 0.0, 1.0);
        let rim_base = mix(brass_antique * 0.62, gold_warm * 0.82, special * 0.80);
        let frame_col = mix(bronze_shadow * 0.85, rim_base, 0.34 + 0.66 * ridge) * top_light;

        // Subtle wrought-brass corner clasps framing each locked shutter on the painting.
        let clasp_span = min(min_dim * 0.22, 16.0 * dpr);
        let clasp = corner_filigree(p, inner_half, clasp_span, 1.45 * dpr, aa) * inside_mask;
        let inner_hair = 1.0 - smoothstep(0.0, aa * 1.8, abs(inner_d));
        let filigree_col = mix(brass_antique * 0.72, gold_warm * 0.88, special);

        var col = mix(veil, filigree_col, clamp(clasp * 0.62 + inner_hair * 0.38, 0.0, 1.0));
        col = mix(col, frame_col, frame_mask);
        let alpha = clamp(
            mix(0.24 + clasp * 0.34 + inner_hair * 0.16, 0.76, frame_mask),
            0.0,
            0.90,
        ) * outer_mask;
        return vec4<f32>(col, alpha);
    }

    // Swirling golden magic spiral & expanding shockwave during door opening!
    let open_ease = ease_out_cubic(open_p);
    let opening_burst = select(
        0.0,
        sin(open_p * 3.1415926) * 0.92 + open_p * 0.78,
        is_open && open_p > 0.001,
    );
    let solved_boost = select(0.0, 0.28, is_solved);

    // --- 2. WHERE THE HINGED SHUTTER LEAF HANGS ---
    // Hover peeks an Open shutter ajar (~27 deg); clicking swings it wide open (~80 deg).
    // Already-opened (Solved/Claimed) shutters rest folded back along the left jamb (~75 deg).
    let swing = select(
        mix(hover * 0.47, 1.38, open_ease),
        1.30 + hover * 0.08,
        is_opened,
    );
    let sin_s = sin(swing);
    let cos_s = cos(swing);
    let leaf_w = max(0.15, cos_s);
    let t_leaf = clamp(u_in / leaf_w, 0.0, 1.0);
    let taper = 0.072 * sin_s * t_leaf;
    let v_leaf = clamp((v_in - taper) / max(1.0 - 2.0 * taper, 0.2), 0.0, 1.0);

    let aa_u = aa / max(inner_size.x, 1.0);
    let aa_v = aa / max(inner_size.y, 1.0);
    let leaf_x_mask = 1.0 - smoothstep(leaf_w - aa_u * 1.8, leaf_w + aa_u * 1.8, u_in);
    let leaf_y_mask = smoothstep(taper - aa_v * 1.8, taper + aa_v * 1.8, v_in)
        * (1.0 - smoothstep(1.0 - taper - aa_v * 1.8, 1.0 - taper + aa_v * 1.8, v_in));
    let leaf_mask = leaf_x_mask * leaf_y_mask;

    // The room and the leaf before it are each worked out only where they are
    // seen: a door at rest is all leaf, and an opened one mostly room.
    var interior_col = vec3<f32>(0.0);
    if leaf_mask < 1.0 {
        // --- 3. RECESSED HEARTH-LIT DOORWAY & SWIRLING GOLDEN MAGIC OPENING ---
        let top_depth = smoothstep(0.0, 0.24, v_in);
        let side_depth = smoothstep(0.0, 0.14, u_in) * smoothstep(0.0, 0.14, 1.0 - u_in);
        let niche_depth = 0.32 + 0.68 * top_depth * side_depth;

        let light_center = vec2<f32>(0.58, 0.54);
        let q = (vec2<f32>(u_in, v_in) - light_center) * vec2<f32>(max(aspect, 0.65), 1.0);
        let rad = length(q);
        let ang = atan2(q.y, q.x);

        let hearth = exp(-rad * 2.05) * flicker;
        let floor_glow = exp(-length((vec2<f32>(u_in, v_in) - vec2<f32>(0.58, 0.90)) * vec2<f32>(1.05, 2.15)) * 2.35);

        let swirl_spin = time * 1.4 * motion + open_p * 5.2;
        let swirl_arms = pow(
            0.5 + 0.5 * cos(ang * 5.0 - rad * 9.5 - swirl_spin + seed * 2.7),
            2.6,
        ) * exp(-rad * 1.9);
        let warm_rays = pow(
            0.5 + 0.5 * cos(ang * 6.0 + time * 0.65 * motion + seed * 3.1),
            3.2,
        ) * exp(-rad * 2.2);
        let shock_radius = open_ease * 0.82;
        let shock_ring = select(
            0.0,
            exp(-pow((rad - shock_radius) * 11.5, 2.0)) * sin(open_p * 3.1415926),
            is_open && open_p > 0.001,
        );

        // Rising golden embers & swirling spark-burst motes inside the doorway.
        let motes_slow = magic_mote_layer(
            vec2<f32>(u_in, v_in),
            vec2<f32>(6.5, 6.5),
            vec2<f32>(0.15, 0.65),
            time,
            motion,
            seed_u + 3u,
            0.58,
        );
        let spark_uv = vec2<f32>(u_in, v_in) - (vec2<f32>(u_in, v_in) - light_center) * open_ease * 0.35;
        let motes_burst = magic_mote_layer(
            spark_uv,
            vec2<f32>(11.0, 11.0),
            vec2<f32>(-0.25, 1.35),
            time + open_p * 1.8,
            motion,
            seed_u + 71u,
            0.52,
        );

        let hover_boost = hover * 0.28 + press * 0.16;

        let interior_deep = vec3<f32>(0.024, 0.013, 0.008);
        let interior_mid = vec3<f32>(0.125, 0.052, 0.017);
        interior_col = mix(interior_deep, interior_mid, niche_depth * 0.76);
        interior_col += candle_ember * hearth * (0.42 + solved_boost * 0.65 + hover_boost * 0.70 + opening_burst * 0.72);
        interior_col += candle_amber * hearth * (0.34 + solved_boost + hover_boost + opening_burst * 0.85);
        interior_col += gold_warm * floor_glow * (0.30 + hover * 0.18 + opening_burst * 0.45);
        interior_col += gold_bright * warm_rays * (0.14 + solved_boost * 0.32 + hover * 0.22 + opening_burst * 0.78);
        interior_col += arcane_rune * swirl_arms * (0.08 + hover * 0.18 + opening_burst * 1.25);
        interior_col += starlight * shock_ring * 1.15;
        interior_col += starlight * motes_slow * (0.26 + hover * 0.28 + opening_burst * 0.75);
        interior_col += gold_bright * motes_burst * (0.06 + hover * 0.14 + opening_burst * 1.10);

        // Warm radiant golden threshold flood right before stepping into the 3D puzzle table.
        let threshold_flood = select(0.0, pow(open_p, 2.3) * 0.56, is_open);
        interior_col = mix(interior_col, starlight, threshold_flood);

        // Cast shadow thrown by the ajar/open shutter onto the recessed interior to its right.
        let shadow_span = 0.035 + 0.15 * sin_s;
        let cast_shadow = (1.0 - leaf_mask)
            * smoothstep(leaf_w + shadow_span, leaf_w, u_in)
            * step(leaf_w - 0.01, u_in)
            * sin_s;
        interior_col *= 1.0 - cast_shadow * 0.62;
    }

    var leaf_col = vec3<f32>(0.0);
    if leaf_mask > 0.0 {
        // --- 4. CARVED DARK-OAK & ANTIQUE WROUGHT-BRASS SHUTTER LEAF ---
        // Organic carved dark-oak plank grain using smooth integer-hashed value noise.
        let grain_warp = vnoise(vec2<f32>(t_leaf * 5.0 + seed, v_leaf * 3.0), seed_u + 5u);
        let grain_fine = vnoise(
            vec2<f32>(t_leaf * 22.0 + grain_warp * 1.9, v_leaf * 4.5 + seed * 2.0),
            seed_u + 19u,
        );
        let grain_ring = 0.5 + 0.5 * sin((t_leaf * 18.0 + grain_warp * 3.4) * 3.1415926);
        let oak_pattern = clamp(grain_fine * 0.68 + grain_ring * 0.32, 0.0, 1.0);
        let wood_lo = mix(oak_deep, mahogany_deep, special);
        let wood_hi = mix(oak_warm, mahogany_warm, special);
        leaf_col = mix(wood_lo, wood_hi, oak_pattern);

        // Subtle vertical medieval oak plank joinery grooves.
        let planks = select(3.0, 2.0, aspect < 0.85);
        let plank_f = abs(fract(t_leaf * planks) - 0.5);
        let plank_seam = (1.0 - smoothstep(0.45, 0.50, plank_f)) * step(0.08, t_leaf) * step(t_leaf, 0.92);
        leaf_col *= 1.0 - plank_seam * 0.34;

        // Carved sunken gothic/oak rail-and-stile inner panel bevel with chamfer shading.
        let leaf_p = (vec2<f32>(t_leaf, v_leaf) - vec2<f32>(0.5)) * inner_size;
        let bevel_inset = min(min_dim * 0.14, 11.5 * dpr);
        let panel_half = max(inner_half - vec2<f32>(bevel_inset), vec2<f32>(4.0));
        let panel_r = max(r_inner - bevel_inset * 0.55, 1.5 * dpr);
        let panel_d = rounded_box_sdf(leaf_p, panel_half, panel_r);
        let panel_inside = 1.0 - smoothstep(-aa, aa, panel_d);
        leaf_col *= mix(1.04, 0.84, panel_inside);

        // Chamfer catch-light along the carved molding groove (darker top-left, gilded bottom-right).
        let bevel_band = 1.0 - smoothstep(0.0, 2.2 * dpr + aa, abs(panel_d));
        let bevel_light = clamp(0.42 + 0.58 * (t_leaf * 0.45 + v_leaf * 0.55), 0.0, 1.0);
        let bevel_col = mix(
            bronze_shadow * 0.85,
            mix(brass_antique, gold_warm, special * 0.65 + hover * 0.40),
            bevel_light,
        );
        leaf_col = mix(leaf_col, bevel_col, bevel_band * 0.78);

        // Engraved wrought-brass corner filigree mounted onto the oak shutter face.
        let leaf_filigree_span = min(min_dim * 0.25, 18.0 * dpr);
        let leaf_filigree = corner_filigree(leaf_p, inner_half - vec2<f32>(2.0 * dpr), leaf_filigree_span, 1.45 * dpr, aa);
        let brass_filigree_col = mix(brass_antique, gold_bright, 0.25 + special * 0.35 + hover * 0.40);
        leaf_col = mix(leaf_col, brass_filigree_col, leaf_filigree * (0.68 + special * 0.22));

        // Special doors (6, 13, 20, 24): pixel-crisp engraved Gothic pointed-arch inlay.
        if special > 0.5 {
            let arch_x = (t_leaf - 0.5) * 2.0;
            let arch_rise = min(inner_size.y * 0.20, 26.0 * dpr);
            let arch_top_px = -inner_half.y + bevel_inset + 4.0 * dpr;
            let arch_y_px = arch_top_px + arch_rise * abs(arch_x) * abs(arch_x);
            let arch_d_px = abs(leaf_p.y - arch_y_px);
            let arch_line = (1.0 - smoothstep(1.1 * dpr, 1.6 * dpr + aa, arch_d_px)) * step(abs(arch_x), 0.66);
            leaf_col = mix(leaf_col, mix(gold_warm, gold_bright, 0.35 + hover * 0.5), arch_line * 0.78);
        }

        // Enchanted arcane rune-shimmer etched into the carved oak face (glows warmly on Hover!).
        let rune_r_px = min(inner_size.x, inner_size.y) * 0.33;
        let rune_p_px = vec2<f32>(leaf_p.x * max(leaf_w, 0.45), leaf_p.y);
        let rune_glow = (0.08 * special + hover * (0.48 + 0.42 * hover_sweep) + open_ease * 0.65) * flicker;
        if rune_glow > 0.0 {
            leaf_col += arcane_rune * rune_glow * arcane_rune_sigil(rune_p_px, rune_r_px, 1.15 * dpr, time, motion, aa);
        }

        // Two forged antique-brass strap hinges in pixel space along the left jamb.
        let hinge_len_px = min(inner_size.x * 0.20, 22.0 * dpr);
        let hinge_x_px = leaf_p.x + inner_half.x;
        let hinge_half_h = 3.2 * dpr;
        let hinge_taper = 1.0 - smoothstep(0.0, hinge_len_px, hinge_x_px) * 0.35;
        let h1_y = -inner_half.y * 0.54;
        let h2_y = inner_half.y * 0.54;
        let h1_dy = abs(leaf_p.y - h1_y) / hinge_taper;
        let h2_dy = abs(leaf_p.y - h2_y) / hinge_taper;
        let hinge_band = (1.0 - smoothstep(hinge_half_h * 0.75, hinge_half_h + aa, h1_dy))
            + (1.0 - smoothstep(hinge_half_h * 0.75, hinge_half_h + aa, h2_dy));
        let hinge_len_mask = 1.0 - smoothstep(hinge_len_px - 2.0 * dpr, hinge_len_px + aa, hinge_x_px);
        let hinge_mask = clamp(hinge_band * hinge_len_mask, 0.0, 1.0);
        let rivet_x = hinge_len_px * 0.66;
        let rivet_d = min(
            length(vec2<f32>(hinge_x_px - rivet_x, leaf_p.y - h1_y)),
            length(vec2<f32>(hinge_x_px - rivet_x, leaf_p.y - h2_y)),
        );
        let rivet_dot = 1.0 - smoothstep(1.1 * dpr, 1.7 * dpr + aa, rivet_d);
        let hinge_col = mix(brass_antique, gold_warm, 0.45 + 0.35 * (1.0 - v_leaf));
        leaf_col = mix(leaf_col, hinge_col, hinge_mask * 0.90);
        leaf_col = mix(leaf_col, bronze_shadow * 0.65, rivet_dot * hinge_mask * 0.78);

        // Ornate wrought-brass ring-pull handle & diamond escutcheon in pixel space on the right latch side.
        let pull_center = vec2<f32>(inner_half.x - min(inner_size.x * 0.17, 17.0 * dpr), inner_size.y * 0.02);
        let pull_p = vec2<f32>((leaf_p.x - pull_center.x) * max(leaf_w, 0.45), leaf_p.y - pull_center.y);
        let pull_scale = clamp(min(inner_size.x, inner_size.y) / 96.0, 0.85, 1.35) * dpr;
        let escutcheon_d = abs(pull_p.x) * 1.15 + abs(pull_p.y) * 0.85 - 5.4 * pull_scale;
        let escutcheon = 1.0 - smoothstep(-aa, aa, escutcheon_d);
        let ring_d = abs(length(pull_p - vec2<f32>(0.0, 1.1 * pull_scale)) - 3.2 * pull_scale);
        let ring_mask = 1.0 - smoothstep(0.95 * pull_scale, 1.45 * pull_scale + aa, ring_d);
        let boss_mask = 1.0 - smoothstep(1.3 * pull_scale, 2.0 * pull_scale + aa, length(pull_p));
        let pull_vis = 1.0 - step(0.95, sin_s) * 0.45;
        leaf_col = mix(leaf_col, bronze_shadow * 1.15, escutcheon * 0.72 * pull_vis);
        leaf_col = mix(
            leaf_col,
            mix(gold_warm, gold_bright, 0.45 + hover * 0.55),
            clamp(max(ring_mask, boss_mask), 0.0, 1.0) * pull_vis,
        );

        // Perspective shading as the shutter folds open + warm golden edge rim-light!
        let angle_shade = mix(1.0, 0.48 + 0.52 * t_leaf, sin_s);
        leaf_col *= angle_shade;
        let outer_edge_glow = smoothstep(0.83, 1.0, t_leaf) * (0.26 + 0.68 * hover + 1.05 * sin_s);
        leaf_col += mix(candle_amber, gold_bright, 0.52) * outer_edge_glow;

        // Warm candlelight seeping around the closed right/bottom jamb crack on Open doors at rest.
        let seam_crack = select(
            0.0,
            (smoothstep(0.85, 1.0, u_in) * 0.70 + smoothstep(0.87, 1.0, v_in) * 0.34)
                * (1.0 - open_ease)
                * flicker,
            is_open,
        );
        leaf_col += candle_amber * seam_crack * (0.48 + hover * 0.70);

        // Enchanted warm shimmer wash across the carved wood on hover.
        leaf_col += arcane_rune * hover * (0.08 + 0.16 * hover_sweep);
    }

    // Composite recessed interior & hinged dark-oak shutter leaf.
    let closed_leaf_alpha = mix(0.84, 0.96, clamp(hover * 0.35 + sin_s * 0.65, 0.0, 1.0));
    let opened_interior_alpha = mix(0.91, 0.97, clamp(hover * 0.35 + opening_burst * 0.55, 0.0, 1.0));
    let body_col = mix(interior_col, leaf_col, leaf_mask);
    let body_alpha = mix(opened_interior_alpha, closed_leaf_alpha, leaf_mask);

    // --- 5. SCULPTED ANTIQUE WROUGHT-BRASS FRAME, CORNER RIVETS & ARCANE SHIMMER ---
    let frame_t = clamp(-outer_d / max(frame_w, 0.001), 0.0, 1.0);
    let ridge = sin(frame_t * 3.1415926);
    let top_light = clamp(0.66 + 0.34 * (1.0 - in.uv.y), 0.0, 1.0);
    let hammered = 0.92 + 0.16 * vnoise(p * 0.14 + vec2<f32>(seed * 7.0), seed_u + 53u);
    let base_brass = mix(
        brass_antique,
        gold_warm,
        clamp(0.36 + special * 0.44 + select(0.0, 0.28, is_open), 0.0, 1.0),
    );
    var frame_col = mix(bronze_shadow, base_brass, 0.34 + 0.66 * ridge) * top_light * hammered;

    let frame_shimmer = select(
        shimmer_wave * (0.36 + special * 0.34) + hover * (0.50 + 0.44 * hover_sweep),
        shimmer_wave * 0.24 + hover * (0.44 + 0.40 * hover_sweep) + solved_boost * 0.72,
        is_opened,
    );
    frame_col = mix(
        frame_col,
        gold_bright,
        clamp((frame_shimmer + press * 0.28 + opening_burst * 0.68) * (0.55 + 0.45 * ridge), 0.0, 0.94),
    );

    // Forged corner brass studs/rivets centered cleanly on the frame corners.
    let corner_pos = half_ext - vec2<f32>(frame_w * 0.55 + r_outer * 0.18);
    let corner_dist = length(abs(p) - corner_pos);
    let stud = (1.0 - smoothstep(frame_w * 0.20, frame_w * 0.38 + aa, corner_dist))
        * select(0.55, 1.0, special > 0.5 || is_open);
    frame_col = mix(frame_col, starlight, stud * 0.72);

    // Crisp gilded inner hairline separating the wrought-brass jamb from the oak shutter.
    let inner_rim = 1.0 - smoothstep(0.0, aa * 1.9, abs(inner_d));
    let rim_col = mix(gold_warm, starlight, clamp(hover * 0.60 + opening_burst * 0.90, 0.0, 1.0));

    var final_col = mix(body_col, frame_col, frame_mask);
    final_col = mix(final_col, rim_col, inner_rim * (0.46 + hover * 0.42 + opening_burst * 0.50));
    let frame_alpha = mix(0.92, 0.99, clamp(special * 0.30 + hover * 0.45 + select(0.0, 0.25, is_open), 0.0, 1.0));
    let final_alpha = mix(body_alpha, frame_alpha, frame_mask) * outer_mask;

    return vec4<f32>(final_col, final_alpha);
}
