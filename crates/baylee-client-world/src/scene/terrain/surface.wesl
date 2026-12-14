import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::globals,
    pbr_types::PbrInput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var turf: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var repeating: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var slabs: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var loam: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> water: vec4<f32>;

// Estimate the slope of a fine height field in metres in the tangent plane.
// The screen footprint accounts for zoom and oblique projection. No tangent
// basis is needed and the same slope follows the stone into its worn edges.
fn relief(p: vec3<f32>, n: vec3<f32>, height: f32) -> vec3<f32> {
    let a = dpdx(p);
    let b = dpdy(p);
    let u = cross(b, n);
    let v = cross(n, a);
    let d = dot(a, u);
    let slope = (u * dpdx(height) + v * dpdy(height)) * sign(d);
    return normalize(n * max(0.0000001, abs(d)) - slope);
}

fn ground(base: PbrInput, w: vec4<f32>) -> PbrInput {
    var s = base;
    let p = s.world_position.xz;
    let curl = sin(p.yx * 1.23 + 1.6 * sin(p * 0.79));
    let moss = textureSample(turf, repeating, p * 0.287 + curl * 0.039).rgb;
    let dirt = textureSample(loam, repeating, p * 0.218 - curl * 0.027).rgb;
    let flag = textureSample(slabs, repeating, p * vec2(0.267,0.255) + curl * 0.004).rgb;
    // The finer soil grain crosses into the moss. High corners of a slab
    // show through before their joints. w.ba carry contact shade and damp.
    let grain = clamp((dirt.r - 0.18) * 2.4 - (moss.g - 0.07) * 4.5, -0.31, 0.31);
    let path = smoothstep(0.08, 0.92, w.g + grain);
    let crown = smoothstep(0.045, 0.18, flag.g);
    let joint = smoothstep(0.1, 0.88, w.r + (crown - 0.5) * 0.46);
    let meadow = moss * vec3(0.91,1.31,1.57);
    let trail = mix(dirt, vec3(dirt.g), 0.19) * vec3(0.94,1.16,1.2);
    let stone = flag * vec3(0.88,1.04,1.22);
    let damp = smoothstep(0.35, 0.95, w.a + grain * 0.36);
    let diffuse = mix(mix(meadow, trail, path), stone, joint);
    let stain = mix(vec3(1.0), vec3(0.63,0.73,0.82), damp);
    s.material.base_color = vec4(diffuse * stain * w.b, 1.0);
    s.material.perceptual_roughness = mix(0.87, 0.72, joint) - damp * (0.22 + 0.025 * joint);
    let height = mix(0.015 * diffuse.g, 0.005 * crown + 0.007 * flag.g, joint);
    s.N = relief(s.world_position.xyz, s.N, height);
    return s;
}

// Light concentrated by the crests. The two refracted wave trains form
// broken arcs on the river bed instead of a regular tiled caustic pattern.
fn caustics(p: vec2<f32>, t: f32, warp: vec2<f32>) -> f32 {
    let source = p * vec2(5.1, 7.8) + warp * 1.8;
    let a = sin(source.x + 0.81 * t + 0.93 * sin(source.y));
    let b = cos(source.y - 0.67 * t + sin(1.34 * source.x));
    let c = sin(source.x * 0.83 - source.y * 1.21 - 0.38 * t);
    let folds = min(abs(a - b), abs(c + a * 0.37 - b));
    let thickness = clamp(fwidth(folds), 0.04, 0.27);
    return (1.0 - smoothstep(0.0, 0.079 + thickness, folds)) * (0.32 + 0.25 * c);
}

// A droplet falling through each bowl makes an outward wave and a weaker
// return off the lip. The canal has crossing wave trains instead. They travel
// east and curl into the shadow beside the bridge piers.
fn river(base: PbrInput, t: f32) -> PbrInput {
    var s = base;
    let bowl = s.world_position.y > 0.0;
    let r = max(0.001, length(s.world_position.xz));
    let radius = select(1.31, 0.77, s.world_position.y > 1.0);
    let radial = s.world_position.xz / r;
    let p = s.world_position.xz + vec2(0.0, 11.0);
    let wall = 1.81 - abs(p.y);
    let pier = abs(p.x) - 2.84;
    let bank = select(min(wall, pier), radius - r, bowl);
    let tail = exp(-0.49 * max(0.0, pier));

    // Keep advection uniform in time. Warping the coordinates instead of
    // multiplying time by a varying speed avoids stretching the painted grain
    // into lines after a long visit.
    let travel = p.x - 0.48 * t;
    let curl = sin(dot(p, vec2(2.21, 4.12)) - 1.71 * t);
    let flow = vec2(travel + 0.12 * sin(p.y * 5.3), p.y + curl * (0.046 + 0.106 * tail));
    let major = dot(vec2(2.31, 6.15), flow);
    let minor = dot(vec2(-3.77, 9.84), flow) + 1.17 * t;
    let swell = sin(major) + sin(minor);
    let fine = dot(vec2(6.48, 24.5), flow) + 1.2 * swell - t * 1.4;
    let crest = sin(fine);
    let eddies = textureSample(turf, repeating, flow * vec2(0.25, 0.77) + swell * 0.043).g;
    let streaks = textureSample(loam, repeating, flow * vec2(0.19, 1.19) - vec2(0.037, 0.01)*t).r;
    let grain = vec2(eddies - 0.064, streaks - 0.176);
    let drops = dot(radial, vec2(3.2, 1.87));
    let circle = 43.0 * r - 6.4 * t + drops * 0.36;
    let return_wave = 29.0 * (radius-r) - 4.72 * t + 0.79 * sin(drops);
    let ring = sin(circle) + 0.53 * sin(return_wave);
    let wave = select(0.009 * swell + 0.0025 * crest, 0.003 * ring, bowl);

    // Analytic slopes keep the fast-moving highlights free of derivative
    // blocks. Small eddies carry cold foam along the banks and around stone.
    let current = vec2(2.31, 6.15) * cos(major) + vec2(-3.77, 9.84) * cos(minor);
    let running = 0.009 * current + 0.0025 * (vec2(6.48, 24.5) + 1.2 * current) * cos(fine);
    let circular = (0.134 * cos(circle) - 0.047 * cos(return_wave)) * radial;
    let slope = select(running, circular, bowl) + grain * vec2(0.87, 0.72);
    s.N = normalize(vec3(-slope.x, 1.0, -slope.y));

    let spray = smoothstep(0.29, 0.79, eddies * 2.64 + streaks * 1.62 + 0.12 * crest);
    let edge = bank + wave * 2.8 + grain.x * 0.68;
    let froth = (1.0 - smoothstep(0.012, 0.21, edge)) * spray;
    let seam = 1.0 - smoothstep(0.0, 0.034, abs(edge - 0.071));
    let wake = (1.0 - smoothstep(0.0, 0.052, abs(crest - 0.69))) * spray;
    let foam = clamp(froth + seam * 0.34 + wake * 0.27, 0.0, 0.88);

    // A refracted stone bed disappears beneath deeper blue-green water.
    let depth = smoothstep(0.07, select(1.48, 0.54, bowl), edge);
    let bed_uv = s.world_position.xz + slope * (0.42 + 0.57 * depth);
    let bed = textureSample(slabs, repeating, bed_uv * 0.61).rgb;
    let beams = caustics(bed_uv, t, slope);
    let shallows = (vec3(0.012,0.105,0.099) + bed * vec3(0.15,0.53,0.46)) * (0.75 + 1.54 * streaks);
    let deep = vec3(0.009,0.039,0.066);
    let pool = vec3(0.018,0.24,0.28) * (0.79 + 0.11 * ring + 1.2 * streaks) + bed * 0.27;
    let stream = select(mix(shallows, deep, depth), pool, bowl);
    let rays = vec3(0.11, 0.34, 0.26) * beams * select(1.0 - depth * 0.84, 1.0, bowl);
    s.material.base_color = vec4(mix(stream + rays, vec3(0.41,0.74,0.67), foam),1.0);
    s.material.perceptual_roughness = 0.23 + foam * 0.29 + 0.09 * depth;

    // Break the reflected sky and the gold cast of the two pairs of bridge
    // lanterns into separate filaments. Recesses by the piers stay dark.
    let looking = reflect(-s.V, s.N);
    let sheen = smoothstep(0.47, 0.91, looking.y + grain.x * 0.47);
    let sparkle = smoothstep(0.73, 1.0, sheen + streaks * 0.5) * spray;
    let sky = vec3(0.085, 0.205, 0.301) * (sheen * 0.38 + sparkle) * (0.29 + depth);
    let dx = pier - 0.31 + looking.x * 0.44 + swell * 0.13 + slope.y * 2.67;
    let glint = exp(-dx * dx * 3.8 - max(wall,0.0) * 0.94) * (0.095 + 2.18 * spray);
    let reflection = select(vec3(1.0,0.48,0.13) * glint, pool * (0.25 + 0.82 * spray), bowl);
    s.material.emissive = vec4(sky + reflection + rays * 0.14, 0.0);
    return s;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var s = pbr_input_from_standard_material(in, front);
    if water.x > 0.5 {
        s = river(s, globals.time * water.y);
    } else {
        s = ground(s, in.color);
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(s, apply_pbr_lighting(s));
    return out;
}
