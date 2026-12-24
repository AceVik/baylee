// What the open guest book on the table wears: the player's picture in a ring
// of their league's metal, and the wax seal of their best award. Both lie on
// the page and move with it.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct FaceParams {
    // Whether it is the seal, how much of it is there, how much of the place's
    // light falls on it, and how pale it is.
    look: vec4<f32>,
    // The ring's metal and whether there is one, or the wax in the light.
    metal: vec4<f32>,
    // The stone and whether there is one, or the wax in the shade.
    gem: vec4<f32>,
    // The oval's radii (or the seal's), the ring's width, and one pixel of
    // the screen, all in the master's.
    size: vec4<f32>,
    // This quad's size in the master's pixels, and whether there is a picture.
    room: vec4<f32>,
    // The light that runs over the book and the one that stands on it: where,
    // in shares of the ring, and how strong.
    shine: vec4<f32>,
}

@group(1) @binding(0) var<uniform> params: FaceParams;
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;

const TAU: f32 = 6.2831853;
// Where the lantern stands from here.
const LANTERN: vec2<f32> = vec2<f32>(0.6, -0.8);
const GLINT: vec3<f32> = vec3<f32>(1.0, 0.86, 0.58);
const SHADE: vec3<f32> = vec3<f32>(0.0037, 0.0018, 0.0006);

fn over(under: vec4<f32>, rgb: vec3<f32>, much: f32) -> vec4<f32> {
    return vec4<f32>(under.rgb * (1.0 - much) + rgb * much, under.a * (1.0 - much) + much);
}

// The light at this place: warm, and never quite the picture's own white.
fn lit(rgb: vec3<f32>) -> vec3<f32> {
    return rgb * mix(vec3<f32>(0.72, 0.56, 0.38), vec3<f32>(1.0, 0.84, 0.62), params.look.z);
}

// The picture, read sixteen times to the pixel: it is many times larger than
// it is shown, and has no smaller copies of itself.
fn portrait_at(at: vec2<f32>) -> vec4<f32> {
    let side = 2.0 * max(params.size.x, params.size.y);
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 16; i = i + 1) {
        let step = (vec2<f32>(f32(i % 4), f32(i / 4)) + 0.5) * 0.25 - 0.5;
        let uv = 0.5 + (at + step * params.size.w) / side;
        let read = textureSampleLevel(picture, picture_sampler, uv, 0.0);
        sum = sum + vec4<f32>(read.rgb * read.a, read.a);
    }
    return sum / 16.0;
}

// How much of the light that runs over the book is here.
fn glint(across: f32) -> f32 {
    let runs = (across - params.shine.x) / 0.16;
    let stands = (across - params.shine.z) / 0.22;
    return params.shine.y * exp(-runs * runs) + params.shine.w * exp(-stands * stands);
}

fn portrait(at: vec2<f32>) -> vec4<f32> {
    let radii = params.size.xy;
    let wide = params.size.z;
    let fine = params.size.w * 0.7;
    let short = min(radii.x, radii.y);
    // About how far outside the oval this is.
    let off = (length(at / radii) - 1.0) * short;
    let out = normalize(at / (radii * radii) + vec2<f32>(0.00001));
    var c = vec4<f32>(0.0);
    let ring = params.metal.w;
    // The ring lies on the page and throws a little shadow.
    let under = (length((at + LANTERN * 2.0) / radii) - 1.0) * short - wide;
    c = over(c, SHADE, ring * 0.45 * (1.0 - smoothstep(-1.0, 5.0, under)));
    if params.room.z > 0.5 {
        let seen = portrait_at(at);
        var rgb = seen.rgb / max(seen.a, 0.001);
        let grey = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        rgb = mix(rgb, vec3<f32>(0.85 * grey + 0.03), 0.8 * params.look.w);
        // The ring stands higher than the picture in it.
        let rim = 1.0 - 0.55 * smoothstep(-7.0, 0.0, off) * (0.6 + 0.4 * dot(out, LANTERN));
        c = over(c, lit(rgb) * rim, seen.a * (1.0 - smoothstep(-fine, fine, off)));
    }
    if ring > 0.0 {
        let along = clamp(off / wide, 0.0, 1.0);
        let bow = 2.0 * along - 1.0;
        let round = sqrt(max(1.0 - bow * bow, 0.0));
        let slope = bow * dot(out, LANTERN);
        let much = smoothstep(-fine, fine, off) * (1.0 - smoothstep(-fine, fine, off - wide));
        var rgb = lit(params.metal.rgb) * (0.34 + 0.42 * round + 0.55 * slope);
        rgb = rgb + GLINT * pow(max(0.62 * round + 0.55 * slope, 0.0), 7.0)
            * (0.35 + 0.4 * params.look.z);
        rgb = rgb + GLINT * 0.8 * round * glint(0.5 + 0.5 * at.x / radii.x);
        c = over(c, max(rgb, vec3<f32>(0.0)), much * ring);
    }
    if params.gem.w > 0.0 {
        // One stone at the ring's lowest point, in a dark setting.
        let off_it = at - vec2<f32>(0.0, radii.y + wide * 0.5);
        let r = wide * 0.95;
        let d = length(off_it) - r;
        c = over(c, params.metal.rgb * 0.10, params.gem.w * (1.0 - smoothstep(-fine, fine, d - 1.1)));
        let facet = 0.55 + 0.45 * dot(off_it / r, LANTERN);
        let spark = exp(-dot(off_it / r - LANTERN * 0.4, off_it / r - LANTERN * 0.4) * 9.0);
        let rgb = params.gem.rgb * (0.30 + 0.75 * facet) + GLINT * spark
            * (0.55 + 0.6 * params.look.z);
        c = over(c, rgb, params.gem.w * (1.0 - smoothstep(-fine, fine, d)));
    }
    return c;
}

// How far outside a five-pointed star this is; its points at a radius of one.
fn star(at: vec2<f32>) -> f32 {
    let turn = TAU / 5.0;
    let a = atan2(at.x, -at.y);
    let part = abs(fract(a / turn + 0.5) - 0.5) * turn;
    let p = length(at) * vec2<f32>(sin(part), cos(part));
    // The side from the point to the notch beside it.
    let notch = 0.42 * vec2<f32>(sin(turn * 0.5), cos(turn * 0.5));
    let side = notch - vec2<f32>(0.0, 1.0);
    let normal = normalize(vec2<f32>(-side.y, side.x));
    return dot(p - vec2<f32>(0.0, 1.0), normal);
}

fn seal(at: vec2<f32>) -> vec4<f32> {
    let a = atan2(at.y, at.x);
    let r = params.size.x
        * (1.0 + 0.05 * sin(3.0 * a + 0.7) + 0.035 * sin(5.0 * a + 2.1) + 0.02 * sin(8.0 * a));
    let fine = params.size.w * 0.7;
    let far = length(at);
    let out = at / max(far, 0.001);
    let share = far / r;
    var c = over(
        vec4<f32>(0.0),
        SHADE,
        0.5 * (1.0 - smoothstep(-2.0, 4.0, length(at + LANTERN * 2.0) - r)),
    );
    // A rim that runs up and a face that was pressed flat.
    let rim = smoothstep(0.62, 0.80, share) - 1.6 * smoothstep(0.82, 1.0, share);
    let inner = smoothstep(0.58, 0.66, share) * (1.0 - smoothstep(0.70, 0.80, share));
    var light = 0.55 - 0.35 * inner * dot(out, LANTERN) + 0.30 * rim * dot(out, LANTERN) * -1.0;
    light = light + 0.45 * smoothstep(0.80, 0.98, share) * dot(out, LANTERN);
    // The mark pressed into it: lit on the side away from the lantern.
    let mark = at / (r * 0.50);
    let edge = params.size.w / (r * 0.50);
    let in_it = 1.0 - smoothstep(-edge, edge, star(mark));
    let lower = 1.0 - smoothstep(-edge, edge, star(mark + LANTERN * 0.16));
    light = light - 0.22 * in_it + 0.30 * clamp(in_it - lower, 0.0, 1.0);
    var rgb = mix(params.gem.rgb, params.metal.rgb, clamp(light, 0.0, 1.0));
    rgb = lit(rgb) * (0.75 + 0.35 * clamp(light, 0.0, 1.0));
    let spot = at / r - LANTERN * 0.72;
    rgb = rgb + GLINT * (0.30 + 0.3 * params.look.z) * exp(-dot(spot, spot) * 40.0);
    rgb = rgb + GLINT * 0.35 * glint(0.5 + 0.5 * at.x / r);
    return over(c, rgb, 1.0 - smoothstep(-fine, fine, far - r));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.uv - 0.5) * params.room.xy;
    var c: vec4<f32>;
    if params.look.x > 0.5 {
        c = seal(at);
    } else {
        c = portrait(at);
    }
    if c.a <= 0.001 {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(c.rgb / c.a, c.a * params.look.y);
}
