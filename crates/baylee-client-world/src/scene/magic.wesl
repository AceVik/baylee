import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{view, globals},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> clock: vec4<f32>;

struct Glimmer {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) ink: vec4<f32>,
    @location(2) @interpolate(flat) kind: f32,
}

fn rotate(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2(p.x*c-p.y*s, p.x*s+p.y*c);
}

// Each life starts and ends transparent. Motion comes entirely from the
// shared virtual clock, including the curl used by the trees in wind.wesl.
@vertex
fn vertex(input: Vertex) -> Glimmer {
    let v = decompress_vertex(input, input.instance_index);
    let transform = get_world_from_local(input.instance_index);
    let t = globals.time * clock.x;
    let kind = v.color.a;
    var centre = v.position;
    var size = vec2(0.);
    var intensity = 1.;
    var opacity = clock.y;
    var angle = 0.;
    if kind < 0.7 {
        let seed = fract(dot(centre,vec3(73.43,18.75,61.25)));
        let speed = fract(seed * 19.8);
        let phase = seed * 6.2831853;
        if kind > 0.5 {
            // Travelling pearls are carried into the aperture in a helix.
            let scale = mix(1.,0.69,clock.w);
            let life = fract(seed + (0.117 + speed * 0.139) * t);
            let orbit = phase + 1.95 * life + 0.36 * t;
            let radial = (1.19 - 0.95 * life * life) * vec2(cos(orbit),sin(orbit));
            centre = vec3(radial * vec2(1.63,2.01) + vec2(0.,2.05), 0.57 * (1.-life)) * scale;
            size = vec2(0.083,0.12) * (0.67+speed) * scale;
            angle = orbit;
            intensity = 3.9;
            opacity *= sin(life*3.141593);
        } else if kind > 0.3 {
            // Parabolic droplets break away from each jet independently.
            let life = fract(seed+(1.54+speed*0.91)*t);
            let spray = vec2(cos(phase),sin(phase)) * (0.061+0.18*speed)*life;
            centre += vec3(spray.x,life*(1.-life)*(0.28+0.71*speed),spray.y);
            size = vec2(0.023,0.038)*(0.57+speed);
            angle = 0.5*sin(phase)*(life*2.-1.);
            opacity *= 1.-smoothstep(0.66,1.,life);
            intensity = 2.5;
        } else {
            let wind = 1.1*t + 0.27*centre.x + 0.18*centre.z;
            if kind > 0.1 && kind < 0.16 {
                // Slow, broad drifts near the ground, faster flakes above.
                let life = fract(seed + (0.117 + 0.106 * speed) * t);
                let height = 5.2 * (1. - life);
                let gust = sin(0.65 * t + centre.z * 0.085);
                centre += vec3(life * 2.4 + 0.64 * gust + 0.21 * sin(wind),
                               height - centre.y, 0.53 * cos(phase + t * 0.7));
                size = vec2(0.022 + 0.036 * speed);
                opacity *= 0.82 * smoothstep(0., 0.12, min(life, 1. - life));
                intensity = 1.44;
            } else if kind > 0.1 {
                let life = fract(seed+t*(0.082+speed*0.074));
                centre += vec3(life*2.7 + 0.51*sin(wind), 3.82*(1.-life)-centre.y, 0.58*cos(phase+t));
                size = vec2(0.034+0.024*abs(cos(phase+2.7*t)),0.078);
                angle = phase+0.88*t+1.77*sin(wind);
                opacity *= smoothstep(0.,0.14,min(life,1.-life));
                intensity = 0.58+0.37*sin(wind);
            } else {
                let drift = phase + (0.45+speed*0.53)*t;
                centre += vec3(0.42*sin(wind)+0.38*cos(drift),0.19*sin(drift),0.44*cos(phase+0.75*t));
                size = vec2(0.067+0.071*speed);
                opacity *= 0.19+0.77*smoothstep(-0.4,1.,cos(2.*drift));
                intensity = 2.7;
            }
        }
    }
    let offset = rotate(size * v.uv,angle);
    let world = transform * vec4(centre,1.) + view.world_from_view * vec4(offset,0.,0.);
    var out: Glimmer;
    out.clip = view.clip_from_world * world;
    out.uv = v.uv;
    out.ink = vec4(v.color.rgb * intensity, opacity);
    out.kind = kind;
    return out;
}

fn trace(d: f32, width: f32) -> f32 {
    return 1. - smoothstep(0.,width,abs(d));
}

// Revolving shield with small diamond settings. Use a periodic angle so
// there is no seam where the two sides of atan2 meet.
fn seal(r: f32, a: f32, pixel: f32) -> f32 {
    let facet = abs(fract(a * 3.81971863)-0.5);
    let gem = abs(r-1.) + facet*0.22;
    let mark = trace(gem-0.041,0.011+pixel) + 1.-smoothstep(0.009,0.026,gem);
    let rail = trace(abs(r-1.)-0.067,0.008+pixel);
    return 1.21*mark + rail*(0.69+0.28*sin(12.*a));
}

fn portal(uv: vec2<f32>, ground: bool, pixel: f32, t: f32) -> vec4<f32> {
    let age = globals.time - clock.z;
    let rising = clock.w > 0.5 && clock.x > 0.5 && age >= -0.07;
    let open = select(1.,smoothstep(0.,0.72,age),rising);
    let gold = clock.w;
    let glow = mix(vec3(0.078,0.84,0.78),vec3(1.,0.39,0.054),gold);
    let core = mix(vec3(0.005,0.018,0.076),vec3(0.059,0.009,0.051),gold);
    let electric = mix(vec3(0.32,1.,0.98),vec3(1.,0.79,0.35),gold);
    let p = uv * (1.30 / (0.19+0.81*open));
    let r = length(p);
    if r > 1.254 {
        return vec4(0.);
    }
    let a = atan2(p.y,p.x+0.000001);
    if ground {
        let stroke = seal(r,a+0.128*t,pixel);
        let reflection = trace(r-0.81,0.41);
        let halo = trace(r-0.84,0.019+pixel)*(0.55+0.31*sin(6.*a-t));
        return vec4(glow*0.85 + electric*(halo+stroke), min(1.,0.17*reflection+stroke+halo)*open);
    }
    let turn = a-0.42*t;
    // Three interleaving streams curl into the dark centre. Twist is greatest
    // at the throat, with quieter water-colour veils between the filaments.
    let twist = turn + 1.96*r + 0.47*sin(5.*turn+6.*r+0.19*t);
    let veil = sin(3.*twist + 8.6*r + 0.91*t);
    let stream = sin(7.*twist + 18.*r - 0.38*t + 1.6*veil);
    let threads = sin(10.*turn + 41.*r + 2.5*stream - t);
    let body = smoothstep(0.036,0.92,r);
    let fill = smoothstep(-1.,1.,0.58*veil+0.32*stream+0.1*threads);
    let web = trace(stream-0.58*veil,0.19+pixel)*smoothstep(0.3,1.,fill);
    let whorl = trace(r-0.85,0.60) * (0.25*fill+0.16*web);
    // Nested light fronts sink toward an offset vanishing point.
    let throat = length(p - vec2(0.10,-0.05)*(1.-body));
    let fronts = pow(0.5+0.5*cos(24.*throat+3.1*t+0.65*veil), 6.);
    let depth = fronts * smoothstep(0.09,0.42,throat) * (1.-smoothstep(0.53,0.91,throat));
    let liquid = core + body*mix(vec3(0.012,0.053,0.24),vec3(0.34,0.024,0.052),gold)*fill + glow*(whorl+0.43*depth);
    let crest = 0.019*sin(5.*turn+1.61*t) + 0.018*sin(9.*turn+0.72*veil);
    let rim = r-0.93-crest;
    let wire = trace(rim,0.024+pixel);
    let braid = trace(r-0.92+1.41*crest,0.011+pixel);
    let sparks = seal(r-0.136, a+0.173*t, pixel);
    let penumbra = trace(rim,0.205);
    let energy = 0.36+0.20*fill+0.21*sin(4.*turn+t);
    let stroke = wire*3.7 + braid*1.71 + sparks*1.12;
    let radiance = electric*(stroke+0.24*penumbra) + glow*(2.5*energy*trace(rim,0.087)+0.61*penumbra);
    let rim_alpha = min(1., penumbra+sparks);
    let through = (1.-smoothstep(0.9,1.04,r))*(0.75+0.18*fill);
    let alpha = max(through,rim_alpha)*open;
    return vec4(liquid + radiance * (1.+2.*(1.-open)),alpha);
}

@fragment
fn fragment(in: Glimmer) -> @location(0) vec4<f32> {
    let pixel = min(0.037, length(fwidth(in.uv))*0.54);
    if in.kind > 0.7 {
        let sheet = portal(in.uv, in.kind < 0.9, pixel, globals.time*clock.x);
        return vec4(sheet.rgb,sheet.a*in.ink.a);
    }
    if in.kind > 0.1 && in.kind < 0.16 {
        return vec4(in.ink.rgb, in.ink.a * (1. - smoothstep(0.08, 1., dot(in.uv, in.uv))));
    }
    if in.kind > 0.16 && in.kind < 0.3 {
        let leaf = abs(in.uv.x) + in.uv.y * in.uv.y;
        let fold = select(0.67,1., in.uv.x>0.);
        return vec4(in.ink.rgb*fold,in.ink.a*(1.-smoothstep(0.72,1.,leaf)));
    }
    let d = dot(in.uv,in.uv);
    let drop = in.kind > 0.3 && in.kind < 0.5;
    let radius = select(0.071,0.48,drop);
    let glint = 1.-smoothstep(0.,radius,d);
    let haze = max(0.,1.-d);
    return vec4(in.ink.rgb,in.ink.a*(0.84*glint+0.085*haze*haze*haze));
}
