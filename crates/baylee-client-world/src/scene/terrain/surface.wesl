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

// A green glass channel. Two oblique swells carry smaller capillaries past
// the bridge, with separate running paint strokes in the foam and silt.
fn river(base: PbrInput, t: f32) -> PbrInput {
    var s = base;
    let p = s.world_position.xz + vec2(0.0,11.0);
    let flow = p - vec2(t * 0.43, 0.0);
    let a = vec2(2.27, 6.14);
    let b = vec2(-3.25, 11.46);
    let c = vec2(6.48, 24.5);
    let first = dot(a, flow);
    let second = dot(b, flow) + t * 0.74;
    let swell = sin(first) + sin(second);
    let third = dot(c, flow) + 1.2 * swell - t * 1.4;
    let crest = sin(third);
    let small = textureSample(turf, repeating, flow * vec2(0.15,0.69) + swell * 0.043).g;
    let ripples = textureSample(loam, repeating, p * vec2(0.19,1.37) - vec2(0.133,0.01)*t).r;
    let basin = s.world_position.y > 0.0;
    let r = max(0.001, length(s.world_position.xz));
    let circle = 48.0 * r - 5.41 * t;
    let ring = sin(circle);
    let wave = select(0.009 * swell + 0.0025 * crest, 0.0026 * ring, basin);
    // The starlike reflections expose 2×2 pixel steps in screen-space
    // derivatives. Differentiate the wave trains analytically instead.
    let current = a * cos(first) + b * cos(second);
    let running = 0.009 * current + 0.0025 * (c + 1.2 * current) * cos(third);
    let circular = 0.1248 * cos(circle) * s.world_position.xz / r;
    let grain = vec2(small - 0.064, ripples - 0.176);
    let slope = select(running, circular, basin) + grain * vec2(0.59, 0.72);
    s.N = normalize(vec3(-slope.x, 1.0, -slope.y));

    let wall = 1.92 - abs(p.y);
    let pier = abs(p.x) - 2.75;
    let bank = select(min(wall, pier), select(1.33,0.8,s.world_position.y > 1.0)-r, basin);
    let eddy = smoothstep(0.43,0.86,small * 2.64 + ripples * 1.62 + 0.12 * crest);
    let foam = (1.0 - smoothstep(0.03,0.31,bank + wave * 2.5)) * eddy;
    let depth = smoothstep(0.05,1.58,bank + wave * 5.0);
    let shallows = vec3(0.018,0.129,0.118) * (0.7 + 1.7 * ripples);
    let deep = vec3(0.009,0.053,0.074);
    let pool = vec3(0.025,0.31,0.33) * (0.65 + 0.14 * ring + 1.3 * ripples);
    let stream = select(mix(shallows, deep, depth), pool, basin);
    s.material.base_color = vec4(mix(stream, vec3(0.43,0.74,0.65), foam),1.0);
    s.material.perceptual_roughness = 0.28 + foam * 0.23;

    // Break the reflected sky and the gold cast of the two pairs of bridge
    // lanterns into separate filaments. Recesses by the piers stay dark.
    let looking = reflect(-s.V, s.N);
    let light = smoothstep(0.62,0.99,looking.y - 0.05 + grain.x * 0.9);
    let sparkle = smoothstep(0.69,0.97,light + ripples * 0.54) * eddy;
    let sky = vec3(0.13,0.29,0.35) * (light * 0.53 + sparkle) * (0.35 + depth);
    let dx = pier - 0.43 + looking.x * 0.55 + swell * 0.13 + slope.y * 2.6;
    let glint = exp(-dx * dx * 2.8 - max(wall,0.0) * 0.94) * (0.17 + eddy * 1.45);
    let reflection = select(vec3(1.0,0.45,0.11) * glint, pool * (0.18 + 1.17 * eddy), basin);
    s.material.emissive = vec4(sky + reflection, 0.0);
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
