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
struct Surface {
    settings: vec4<f32>,
    boat: vec4<f32>,
    wake: vec4<f32>,
    tint: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> surface: Surface;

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
    var meadow = moss * vec3(0.91,1.31,1.57);
    var trail = mix(dirt, vec3(dirt.g), 0.19) * vec3(0.94,1.16,1.2);
    var stone = flag * vec3(0.88,1.04,1.22);
    // One uniform branch per landscape. Reuse the grain fields so the
    // detail has the same mip filtering and cost at every camera height.
    let biome = surface.settings.z;
    var ridge = 0.;
    var polish = 0.;
    if biome == 1. {
        let wind = sin(dot(p,vec2(4.3,1.8)) + curl.x*2.7 + dirt.g*5.);
        let frost = smoothstep(0.01,0.22,moss.g + 0.034*wind);
        meadow = mix(vec3(0.33,0.47,0.62),vec3(0.81,0.90,0.93),frost);
        trail = vec3(0.25,0.37,0.48)*(0.71+dirt.r*1.6);
        stone = vec3(0.073,0.13,0.19)+flag.g*vec3(0.51,0.92,1.24);
        ridge = 0.004*wind*(1.-path);
        polish = 0.18*path;
    } else if biome == 2. {
        let dunes = sin(dot(p,vec2(6.4,11.9)) + curl.y*2.2 + dirt.r*3.);
        let rust = smoothstep(0.04,0.35,dirt.r + 0.029*dunes + 0.12*w.a);
        meadow = mix(vec3(0.32,0.09,0.045),vec3(0.78,0.41,0.17),rust);
        trail = vec3(0.92,0.59,0.32)*(0.28 + dirt.r);
        stone = flag.r*vec3(1.34,0.63,0.35);
        ridge = 0.006*dunes*(1.-path);
    } else if biome == 3. {
        let dew = smoothstep(0.12,0.27,moss.g+0.03*curl.y);
        let petals = dew*smoothstep(0.22,0.34,dirt.r)*(1.-path);
        meadow = mix(vec3(0.033,0.045,0.083),vec3(0.21,0.11,0.31),dew);
        meadow += petals*vec3(0.47,0.23,0.34);
        trail = vec3(0.39,0.31,0.54)*(0.27 + 1.47*dirt.r);
        stone = flag.g*vec3(0.82,1.16,1.71);
        s.material.emissive = vec4(vec3(0.35,0.1,0.27)*petals,0.);
    } else if biome == 4. {
        let seam = 1.-smoothstep(0.002,0.019,abs(flag.g-0.059));
        let copper = smoothstep(0.11,0.34,dirt.r+0.046*curl.x);
        meadow = vec3(0.024,0.039,0.062) + moss.g*vec3(0.26,0.34,0.46);
        trail = mix(vec3(0.066,0.084,0.115),vec3(0.38,0.24,0.135),copper);
        stone = flag.g*vec3(0.61,0.81,0.97) + path*vec3(0.061,0.058,0.052);
        let charged = seam*smoothstep(0.64,1.,w.a)*(1.-copper);
        s.material.emissive = vec4(vec3(0.016,0.37,0.41)*charged,0.);
        polish = 0.07*joint;
    }
    let damp = smoothstep(0.35, 0.95, (w.a + grain * 0.36) * surface.tint.a);
    let diffuse = mix(mix(meadow, trail, path), stone, joint) * surface.tint.rgb;
    let stain = mix(vec3(1.0), vec3(0.63,0.73,0.82), damp);
    // Broad soft-edged cloud shadows travel with the high wind. Keep
    // the sheltered interior of the vault in its own cool light.
    var veil = vec3(1.);
    if surface.settings.x > -0.5 {
        let sky = p - vec2(0.74,0.12) * (globals.time * surface.settings.y);
        let cloud = sin(dot(sky,vec2(0.26,0.21))+0.68*curl.y) + 0.73*sin(dot(sky,vec2(-0.15,0.47)));
        veil = mix(vec3(0.71,0.81,0.93),vec3(1.055,1.04,1.0),smoothstep(-1.3,0.44,cloud));
    }
    s.material.base_color = vec4(diffuse * stain * veil * w.b, 1.0);
    s.material.perceptual_roughness = mix(0.87, 0.72, joint) - damp * (0.22 + 0.025 * joint) - polish;
    let height = mix(0.015 * diffuse.g + ridge, 0.005 * crown + 0.007 * flag.g, joint);
    s.N = relief(s.world_position.xyz, s.N, height);
    return s;
}

// In the water pass the first tile carries two slopes and the matching
// elevation. Two scales shear past each other at different velocities.
// A third, finer layer runs across them, breaking up the longer crests.
fn waves(p: vec2<f32>, t: f32, tail: f32) -> vec3<f32> {
    let wind = vec2(p.x-0.44*t,p.y);
    let sweep = wind * vec2(0.137,0.193);
    let large = textureSample(turf,repeating,sweep).rgb - vec3(0.5);
    let across = p * vec2(0.211,0.382) - vec2(0.066,-0.028)*t;
    let small = textureSample(turf,repeating,across+large.xy*0.047).rgb - vec3(0.5);
    let fine = textureSample(turf,repeating,p.yx*vec2(0.67,0.49) + vec2(0.05,0.117)*t).grb - vec3(0.5);
    return large*0.53 + small*(0.223+0.12*tail) + fine*0.115;
}

// Collapse the symmetry of the eight jets into one octant so every
// impact can have its own expanding rings for the cost of one distance.
fn fountain_delta(p: vec2<f32>, upper: bool) -> vec2<f32> {
    let q = abs(p);
    let sector = vec2(max(q.x,q.y),min(q.x,q.y));
    // Components of the jet at 22.5 degrees on the 1.16 m circle.
    return select(sector-vec2(1.071700,0.443913),p,upper);
}

// The horizontal face is opaque. Refract the reflected landmarks rather
// than sampling the frame, so the transparent wisps never reflect themselves.
fn reflection(p: vec2<f32>, v: vec3<f32>, normal: vec3<f32>, light: f32) -> vec3<f32> {
    let ray = reflect(-v,normal);
    let wall = max(0.,p.y+1.81);
    let path = wall / max(0.18,-ray.z);
    let hit = vec2(abs(p.x+ray.x*path),ray.y*path);
    let post = abs(fract((hit.x-2.84)/1.92+0.5)-0.5);
    let chain = 1.17-0.86*post*(1.-post);
    let iron = (1.-smoothstep(0.02,0.084,post))*(1.-smoothstep(1.25,1.43,hit.y));
    let cable = 1.-smoothstep(0.021,0.07,abs(hit.y-chain));
    let sky_mask = smoothstep(0.63,0.97,hit.y)*(1.-max(iron,cable*0.75));
    let canopy = sin(1.43*hit.x+2.6*hit.y) + 0.64*cos(3.13*hit.x-4.1*hit.y);
    let sky = mix(vec3(0.033,0.081,0.089),vec3(0.14,0.34,0.53),smoothstep(-1.,0.93,canopy+0.33));
    let fresnel = 0.19+0.74*smoothstep(0.26,0.69,1.-dot(v,normal));
    let mirror = mix(vec3(0.008,0.028,0.042),sky*fresnel,sky_mask);
    // Warm shafts of light below the two bridge lamps, broken by ripples.
    let dx = abs(p.x-0.14+ray.x*1.46) - 2.67 + 1.41*normal.z;
    let glint = exp(-dx*dx*2.83-0.54*wall) * (0.32+2.4*light);
    let sun = smoothstep(0.97,1.,dot(ray,vec3(-0.49,0.71,-0.506)));
    return mirror + vec3(1.,0.48,0.105)*glint + vec3(1.4,1.06,0.72)*sun*sun*sky_mask*light;
}

fn stream(base: PbrInput, uv: vec2<f32>, t: f32) -> PbrInput {
    var s = base;
    let phase = uv.y*13.-t*11.4;
    let braid = sin(uv.x*33.+1.89*sin(phase*0.56+uv.x*8.));
    let sheet = 0.37 + 0.14*braid + 0.18*sin(phase+braid) + 0.22*uv.y;
    let shine = smoothstep(0.4,0.49,abs(uv.x-0.5)) + smoothstep(0.79,1.,braid);
    s.material.base_color = vec4(vec3(0.25,0.67,0.69)*sheet,1.);
    s.material.emissive = vec4(vec3(0.43,0.86,1.)*(0.21*sheet+0.66*shine),0.);
    s.material.perceptual_roughness = 0.22;
    return s;
}

fn river(base: PbrInput, t: f32, vertex: vec4<f32>) -> PbrInput {
    var s = base;
    let world = s.world_position.xyz;
    let bowl = world.y > 0.;
    let upper = world.y > 1.;
    let p = world.xz + vec2(0.,11.);
    let r = length(world.xz);
    let pier = abs(p.x)-2.84;
    let bank = select(min(1.81-abs(p.y),pier),select(1.31,0.77,upper)-r,bowl);
    let tail = 1.-smoothstep(0.,2.3,pier);
    let wave = waves(p,t,tail);
    let grit = textureSample(loam,repeating,vec2(p.x-0.51*t,p.y)*vec2(0.32,0.68)+wave.xy*0.12).r;
    let outfall = vec2(abs(p.x)-surface.settings.z,abs(p.y)-1.22);
    let spacing = surface.settings.w;
    let nearest = outfall - vec2(spacing*round(outfall.x/spacing),0.);
    let delta = select(nearest,fountain_delta(world.xz,upper),bowl);
    let d = length(delta);
    let pulse = d*36.-t*7.9+wave.z*0.74;
    let ripples = (1.-smoothstep(0.05,select(0.98,0.57,bowl),d));
    let rings = cos(pulse)*ripples;
    let slope = wave.xy*vec2(0.74,0.98) + 0.14*rings*delta/max(d,0.01);
    s.N = normalize(vec3(-slope.x,1.,-slope.y));

    // The highest ripples wander up the stone. Foam breaks into strings
    // of pearls in the eddies and gathers under the falling sheets.
    let margin = bank + wave.z*0.42+0.11*slope.y;
    let pixel = clamp(length(fwidth(p))*0.61,0.004,0.035);
    let line = 1.-smoothstep(0.009,0.022+pixel,abs(margin-0.066));
    let streak = smoothstep(0.11,0.31,grit+wave.z*0.63);
    let shore = (1.-smoothstep(0.034,0.27,margin))*(0.19+0.81*streak);
    let splash = 1.-smoothstep(0.041,0.204,d+wave.z*0.28);
    let surf = smoothstep(0.91,1.,rings)*0.43 + splash*(0.52+0.63*streak);
    let boat_pos = surface.boat.xz + surface.wake.xz*sin(surface.boat.w*t);
    let hull = world.xz-boat_pos;
    let trail = abs(hull.y)-0.125-0.33*hull.x+0.36*wave.z;
    let bow = 1.-smoothstep(0.012,0.077+pixel,abs(trail));
    let wake_fade = smoothstep(-0.39,-0.27,hull.x)*(1.-smoothstep(0.19,1.97,hull.x));
    let foam = clamp(shore + 0.56*line + surf + wake_fade*bow*(0.21+0.61*streak),0.,1.);

    // Refraction increases with depth. Intersections of the two wave
    // fronts focus light on a submerged bed, fading to deep teal midstream.
    let depth = smoothstep(0.02,select(1.31,0.61,bowl),margin);
    let bed_uv = world.xz + (0.31+depth*0.62)*slope;
    let bed = textureSample(slabs,repeating,bed_uv*0.62).rgb;
    let caustic = abs(sin(6.7*bed_uv.x+wave.z*1.7+0.86*t) + cos(9.2*bed_uv.y-slope.y*3.1-0.67*t));
    let focus = 1.-smoothstep(0.012,0.098+pixel*6.,caustic);
    let light = smoothstep(0.031,0.18,wave.z+0.43*slope.y);
    let rays = vec3(0.093,0.36,0.28)*focus*(1.-depth*0.87)*(0.27+0.65*light);
    let shallow = vec3(0.012,0.113,0.123)+bed*vec3(0.15,0.49,0.47);
    let deep = vec3(0.006,0.048,0.079)*(0.81+0.97*grit);
    let basin = (vec3(0.018,0.238,0.29)+0.13*bed)*(0.83+0.24*rings+0.95*grit);
    let base_tint = select(mix(shallow,deep,depth),basin,bowl);
    let tint = (base_tint+rays)*(0.95+wave.z*0.74);
    let white = vec3(0.48,0.79,0.75);
    let reflected = select(reflection(p,s.V,s.N,light),basin*(0.23+0.98*light),bowl);
    let highlights = mix(reflected,vec3(0.12,0.28,0.3),foam) + rays*0.37;
    s.material.base_color = vec4(mix(tint,white,foam),1.);
    s.material.emissive = vec4(highlights,0.);
    s.material.perceptual_roughness = 0.27 + foam*0.32;

    // Run after the derivative-dependent samples. The sheet triangles
    // share both the material and the draw with the canal and pools.
    if vertex.b < 0.5 {
        return stream(base,vertex.rg,t);
    }
    return s;
}

// The open sea has long cross-swell and copper flecks below the sun.
// The smaller marsh pools are shaded by willows and catch rain rings.
fn open_water(base: PbrInput, time: f32) -> PbrInput {
    var s = base;
    let sea = surface.settings.x > 2.5;
    let p = s.world_position.xz;
    let t = time * select(0.32,0.86,sea);
    let swell = sin(p.y*2.35 + t*1.85 + sin(p.x*0.81 - t));
    let wave = waves(p*select(1.21,0.76,sea), t, 0.);
    let slope = wave.xy*select(0.52,0.96,sea) + vec2(0.,swell*select(0.012,0.064,sea));
    let normal = normalize(vec3(slope.x,1.,slope.y));
    let ray = reflect(-s.V,normal);
    let fresnel = 0.13+0.68*smoothstep(0.17,0.73,1.-dot(s.V,normal));
    let cloud = sin(p.x*0.68+ray.x*7.) + cos(p.y*1.14+ray.z*13.);
    var body = select(vec3(0.019,0.18,0.15),vec3(0.012,0.107,0.17),sea);
    var sky = select(vec3(0.19,0.64,0.60),vec3(0.54,0.58,0.83),sea);
    var spark = select(vec3(0.35,0.99,0.85),vec3(1.,0.61,0.32),sea);
    if surface.settings.z == 2. {
        body = vec3(0.019,0.292,0.298);
        sky = vec3(0.42,0.77,0.68);
        spark = vec3(1.,0.78,0.36);
    } else if surface.settings.z == 3. {
        body = vec3(0.083,0.067,0.26);
        sky = vec3(0.57,0.44,0.94);
        spark = vec3(0.84,0.55,0.95);
    }
    let reflected = sky * fresnel * (0.46+0.54*smoothstep(-1.6,1.97,cloud));
    let sand = textureSample(loam,repeating,p*0.28 + slope*0.34).r;
    let bank = min(p.y-4.,max(min(abs(p.x),abs(abs(p.x)-12.))-2.,p.y-16.));
    let wash = bank + wave.z*0.68 + swell*0.046;
    let lace = (1.-smoothstep(0.06,0.38,abs(wash))) * smoothstep(0.08,0.31,sand);
    let ripple = length(fract(p*0.41)-0.5);
    let phase = fract(t*0.62+dot(floor(p*0.41),vec2(0.71,0.37)));
    let circle = (1.-smoothstep(0.004,0.025,abs(ripple-0.39*phase)))*(1.-phase);
    let foam = select(circle*0.084,lace*0.51,sea);
    let glint = smoothstep(0.956,1.,dot(ray,normalize(vec3(-0.74,0.68,-0.6))));
    s.material.base_color = vec4(mix(body*(0.6+sand),sky,foam),1.);
    s.material.emissive = vec4(reflected + spark*(glint*glint*0.85+foam*0.21),0.);
    s.material.perceptual_roughness = select(0.34,0.25,sea)+0.25*foam;
    s.N = normal;
    return s;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var s = pbr_input_from_standard_material(in, front);
    if surface.settings.x > 1.5 {
        s = open_water(s, globals.time * surface.settings.y);
    } else if surface.settings.x > 0.5 {
        s = river(s, globals.time * surface.settings.y, in.color);
    } else {
        s = ground(s, in.color);
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(s, apply_pbr_lighting(s));
    return out;
}
