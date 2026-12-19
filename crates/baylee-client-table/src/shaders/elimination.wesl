// A spiral collapses into the nameplate before releasing a front of
// indigo and copper. Viewport diagonals keep the front circular
// on every aspect and let it reach the cards at the same time as the CPU.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
@group(1) @binding(0) var<uniform> source: vec4<f32>;

fn gleam(d: f32, width: f32) -> f32 {
    let v = d / width;
    return 1.0 / (1.0 + v * v);
}

fn seed(i: f32) -> f32 {
    let q = fract(i * 0.1031);
    let k = q * (q + 33.33);
    return fract(k * (k + k));
}

// One tumbling sliver per angular sector. Neighbours give independent
// launch speeds. The wide dim streak behind each sliver is its wake.
fn shards(turn: f32, r: f32, t: f32, count: f32, offset: f32) -> vec2<f32> {
    let cell = turn * count + offset;
    let id = floor(cell);
    let rand = seed(id - count * floor(id / count) + offset);
    let spin = fract(rand * 137.0);
    let path = (0.03 + 0.28 * rand) * (1.0 - exp(-t * 4.5));
    let local = vec2<f32>((fract(cell)-0.50) * (6.283185 / count) * r, r - path);
    let a = 0.21 + (spin - 0.5) * t * 9.0;
    let uv = abs(vec2<f32>(cos(a)*local.x + sin(a)*local.y, cos(a)*local.y - sin(a)*local.x));
    let w = 0.00055 + spin * 0.00145;
    let shard = 1.0 - smoothstep(w * 0.55, w + 0.0005, uv.x + uv.y * 0.31);
    let haze = gleam(local.x, w * 1.2) * gleam(local.y, w * 6.0);
    return vec2<f32>(shard, haze) * smoothstep(0.0, 0.06, r)
        * (1.0 - smoothstep(0.22 + spin * 0.48, 1.17, t));
}

// Spiral filaments converge on a dark core. The orbit accelerates as
// the seal contracts. Only shade pixels close to the affected plate.
fn gather(r: f32, a: f32, t: f32) -> vec4<f32> {
    let f = smoothstep(0.0, 0.32, t);
    let pull = t*t;
    let curl = a + 8.0*r - 1.8*pull;
    let arm = 0.5 + 0.5*cos(6.0*curl + 0.7*sin(3.0*curl));
    let rays = pow(arm, 8.0);
    let radius = 0.147 - 0.126*pull;
    let ring = gleam(r-radius+0.002*sin(6.0*curl), 0.0016+0.002*pull);
    let fog = gleam(r-radius,0.023);
    let seed_r = seed(floor((curl+3.141593)*6.0));
    let dust = gleam(fract(6.0*curl)-0.5, 0.032)
        * gleam(r - 0.22*fract(seed_r - 1.1*t - pull), 0.007);
    let cloak = (1.0-smoothstep(0.015,0.235,r))*f;
    let vein = rays*0.36*gleam(r-radius,0.075) + 0.28*fog;
    let metal = clamp(ring*(0.6+0.4*arm)+dust,0.0,1.0);
    let col = mix(vec3<f32>(0.016,0.008,0.04),vec3<f32>(0.18,0.12,0.52),vein);
    return vec4<f32>(mix(col,vec3<f32>(0.72,0.34,0.14),metal),clamp(cloak*(0.47+vein+metal),0.0,0.88));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = source.z;
    let size = max(length(in.size), 1.0);
    let p = (in.uv - source.xy) * in.size / size;
    let r = length(p);
    let edge = r - source.w;
    if t < 0.0 {
        if r > 0.24 { return vec4<f32>(0.0); }
        return gather(r,atan2(p.y,p.x+0.000001),source.w);
    }
    if r > 0.34 && (edge > 0.045 || edge < -0.10) {
        return vec4<f32>(0.0);
    }
    let a = atan2(p.y, p.x + 0.000001);
    let fade = 1.0 - smoothstep(0.23, 0.74, t);
    let ripple = sin(17.0*a + t*8.0) + 0.35*sin(49.0*a - t*24.0);
    let crest = edge + 0.0025*ripple;
    let contour = gleam(crest, 0.001 + 0.7 / size);
    let echo = gleam(edge + 0.017 + ripple*0.005, 0.0011);
    let wash = gleam(crest, 0.018) * (1.0 - smoothstep(0.0, 0.032, edge));
    let front = (0.47 * contour + 0.16 * echo + 0.28 * wash) * fade;

    let rays = pow(0.5 + 0.5 * cos(29.0*a + 3.7*sin(a*13.0) + t*3.0), 6.0);
    let blaze = exp(-t*5.2) * (1.0 - smoothstep(0.02, 0.32, r));
    let star = gleam(p.y, 0.0021) * gleam(p.x, 0.11) + 0.7*gleam(p.x, 0.0015)*gleam(p.y, 0.049);
    let core = (gleam(r, 0.023) * 1.48 + 0.28*star + rays * 0.24) * blaze;
    let spiral = sin(a*5.0 + 51.0*r - 6.0*t);
    let bloom = gleam(r - 0.09*t - 0.016*spiral, 0.025) * exp(-t*2.7);
    let turn = a / 6.283185 + 0.5;
    let bits = shards(turn, r, t, 71.0, 0.31) + shards(turn, r, t, 37.0, 8.91);
    let fire = 0.87*bits.x + 0.21 * bits.y;
    let energy = core + front + fire + 0.35 * bloom;
    let blue = mix(vec3<f32>(0.13, 0.055, 0.32), vec3<f32>(0.10, 0.41, 0.59),
        clamp(contour + 0.35 + 0.28 * ripple, 0.0, 1.0));
    let sparks = mix(vec3<f32>(0.72, 0.18, 0.035), vec3<f32>(0.84, 0.46, 0.16), min(bits.x, 1.0));
    let ink = mix(blue, sparks, clamp(fire * 2.0, 0.0, 1.0));
    let heart = smoothstep(0.22, 1.16, core);
    return vec4<f32>(mix(ink, vec3<f32>(0.85, 0.48, 0.23), heart),
        min(energy, 0.88) * (1.0 - smoothstep(1.0, 1.25, t)));
}
