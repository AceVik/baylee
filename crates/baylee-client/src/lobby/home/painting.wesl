// What the painted scenes share: the waves everything that moves by itself
// goes by, the light's shape, the dust over the table, and the brass behind
// raised letters. `scene.wesl` draws the paintings with it and `table.wesl`
// the things that lift off the table, so that both show one picture.

// The master's size.
const MASTER: vec2<f32> = vec2<f32>(2720.0, 1536.0);
const TAU: f32 = 6.2831853;

// One pixel of a painting, which covers `step` of its texels each way: four
// samples a quarter pixel off the middle, or its fine lines break up, and out
// of the smaller copy that has two texels to the pixel. One sample of a copy
// would do for the memory, and is seen: the wood and the letters go soft.
fn read_at(picture: texture_2d<f32>, by: sampler, uv: vec2<f32>, step: f32) -> vec4<f32> {
    if step <= 1.25 {
        return textureSampleLevel(picture, by, uv, 0.0);
    }
    let size = max(log2(step) - 1.0, 0.0);
    let q = step * 0.25 / vec2<f32>(textureDimensions(picture));
    return 0.25 * (
        textureSampleLevel(picture, by, uv - q, size)
        + textureSampleLevel(picture, by, uv + vec2<f32>(q.x, -q.y), size)
        + textureSampleLevel(picture, by, uv + vec2<f32>(-q.x, q.y), size)
        + textureSampleLevel(picture, by, uv + q, size)
    );
}

// The dust in the lantern's light, in the master's own pixels: where it may
// be, which is all table and no figure, how it drifts in a second, and how
// large and how bright a mote gets.
const DUST_FROM: vec2<f32> = vec2<f32>(1088.0, 1198.0);
const DUST_OVER: vec2<f32> = vec2<f32>(843.0, 184.0);
const DUST_DRIFT: vec2<f32> = vec2<f32>(-6.6, -5.4);
const DUST_LIGHT: vec3<f32> = vec3<f32>(1.0, 0.75, 0.40);
const MOTES: i32 = 12;

// The brightest that brass gets behind raised letters, and how much of what
// lies above that is kept: a highlight there would swallow them.
const BRASS: f32 = 0.19;
const GLEAM: f32 = 0.1;
// The plates' own colour where no light falls on them, at a brightness of one.
const METAL: vec3<f32> = vec3<f32>(1.74, 0.86, 0.21);

// The flame, 0 to 1: two waves that never fall together.
fn flicker(t: f32) -> f32 {
    return clamp(0.6 * sin(TAU * 3.1 * t) + 0.4 * sin(TAU * 7.3 * t + 1.3), 0.0, 1.0);
}

// The invitation: 600 ms up and 600 ms down, once every nine seconds.
fn invitation(t: f32, since: f32) -> f32 {
    let at = fract((t - since) / 9.0) * 9.0 - 7.8;
    return smoothstep(0.0, 0.6, at) * (1.0 - smoothstep(0.6, 1.2, at));
}

// What a light's four strengths are taken times: at rest, with the flame,
// with the slow breath, and with the invitation.
fn waves(t: f32, moves: f32, since: f32) -> vec4<f32> {
    return vec4<f32>(
        1.0,
        flicker(t) * moves,
        sin(TAU * t / 2.4) * moves,
        invitation(t, since) * moves,
    );
}

// How near a point, in shares of the master, is to the middle of a light: 1
// there, and 0 from its rim on, which is what most points say of most lights.
fn falls(shape: vec4<f32>, at: vec2<f32>) -> f32 {
    if shape.z <= 0.0 {
        return 0.0;
    }
    let out = (at - shape.xy) / shape.zw;
    let far = dot(out, out);
    if far >= 1.0 {
        return 0.0;
    }
    return 1.0 - smoothstep(0.55, 1.0, sqrt(far));
}

// How strong a light is now ([`waves`]).
fn burns(strength: vec4<f32>, waves: vec4<f32>) -> f32 {
    return clamp(dot(strength, waves), 0.0, 1.0);
}

// How much dust is lit here. A mote fades in and out at the rim of the
// table's middle, so that none is seen to come or go.
fn dust(at: vec2<f32>, t: f32) -> f32 {
    let over_the_table = at - DUST_FROM;
    if any(over_the_table <= vec2<f32>(0.0)) || any(over_the_table >= DUST_OVER) {
        return 0.0;
    }
    var lit = 0.0;
    for (var i = 0; i < MOTES; i = i + 1) {
        let n = f32(i);
        // Twelve starts that repeat no line: the two steps of a plastic
        // number spread them over the rectangle.
        let start = vec2<f32>(0.7548777 * n + 0.13, 0.5698403 * n + 0.41);
        let along = fract(start + DUST_DRIFT * (0.8 + 0.04 * n) * t / DUST_OVER);
        let mote = DUST_FROM + along * DUST_OVER;
        let size = 3.2 + 0.09 * n;
        let off = at - mote;
        if dot(off, off) < size * size {
            let near = 1.0 - smoothstep(0.0, size, length(off));
            let rim = sin(TAU * 0.5 * along.x) * sin(TAU * 0.5 * along.y);
            let glint = 0.75 + 0.25 * sin(TAU * t / (3.0 + 0.4 * n) + n);
            lit = max(lit, 0.25 * near * rim * glint);
        }
    }
    return lit;
}

// How bright a colour is.
fn brightness(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// How much of a highlight stays where letters stand on this plate.
fn kept_on(plate: vec4<f32>, turn: vec4<f32>, dimmed: f32, words: f32, at: vec2<f32>) -> f32 {
    if plate.z <= 0.0 {
        return 1.0;
    }
    let across = at - plate.xy;
    let off = abs(vec2<f32>(dot(across, turn.xy), dot(across, turn.zw))) / plate.zw;
    let inside = 1.0 - smoothstep(vec2<f32>(0.7), vec2<f32>(1.0), off);
    return mix(1.0, dimmed, inside.x * inside.y * words);
}

// Takes a highlight off the brass where letters stand on it. A highlight is
// nearly white, and white made darker is a green spot on brass: the further one
// is taken down, the more it gets the colour of the metal beside it.
fn taken_down(rgb: vec3<f32>, bright: f32, kept: f32) -> vec3<f32> {
    let level = BRASS + (bright - BRASS) * GLEAM;
    let dimmed = level / bright;
    let share = (1.0 - kept) / (1.0 - dimmed);
    return mix(rgb, mix(METAL * level, rgb * dimmed, dimmed * dimmed), share);
}

// The atlas of the things' shapes: its size, and the room round every shape.
const ATLAS: vec2<f32> = vec2<f32>(1776.0, 952.0);
const ROOM: f32 = 24.0;

// The guest book's ribbon: where it lies in the master, and where its shape
// stands in the atlas.
const RIBBON: vec4<f32> = vec4<f32>(1496.0, 1342.0, 426.0, 174.0);
const RIBBON_SHAPE: vec2<f32> = vec2<f32>(548.0, 728.0);
// How bright the painted red satin is where it is brightest.
const SATIN: f32 = 0.1814;

fn on_the_ribbon(at: vec2<f32>) -> bool {
    return all(at > RIBBON.xy) && all(at < RIBBON.xy + RIBBON.zw);
}

// Where a point of the master on the ribbon stands in the atlas.
fn ribbon_uv(at: vec2<f32>) -> vec2<f32> {
    return (RIBBON_SHAPE + ROOM + at - RIBBON.xy) / ATLAS;
}

// The painted satin in another colour: its folds stay, and its shine is a
// little less than the metal's own.
fn dyed(rgb: vec3<f32>, colour: vec3<f32>, much: f32) -> vec3<f32> {
    let fold = min(brightness(rgb) / SATIN, 1.6);
    return mix(rgb, colour * fold, much);
}
