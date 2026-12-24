// The fireworks of the new year, which are conjured under the tavern's
// rafters: rockets with their tails, five kinds of bursts whose sparks slow
// down and sink, the smoke they leave, and the light they throw on the room,
// which is darker for them.
//
// Two quads over the whole window: `room` is their light, by which what is
// drawn below is multiplied, and `sparks` are they themselves. The programme of
// what rises when is the client's (`client_core::season::show`), of which up to
// 24 shells lie here at once; where each spark is at a moment follows from the renderer's clock
// alone. A spark is found and not searched for: every layer of a burst has its
// sparks in even slices of a circle, and a pixel asks only for the one in its
// own. So a hundred sparks cost what four do.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

const SHELLS: i32 = 24;
const LAYERS: i32 = 4;
const TAU: f32 = 6.2831853;
// How dark the room gets for them, and how strongly a burst lights it and the
// smoke in it.
const DARK: f32 = 0.62;
const RELIGHT: f32 = 0.90;
const SMOKE: f32 = 0.14;
// After this long nothing of a burst's light is left to see.
const FLASHED: f32 = 3.2;
// The light of a burst: up in this time, down with this exponent a second
// (`show::FLASH_UP`, `FLASH_DOWN`).
const FLASH_UP: f32 = 0.14;
const FLASH_DOWN: f32 = 1.9;
// The colour of an ember.
const EMBER: vec3<f32> = vec3<f32>(1.0, 0.24, 0.03);
const HOT: vec3<f32> = vec3<f32>(1.0, 0.86, 0.62);

const RING: i32 = 1;
const WILLOW: i32 = 2;
const PALM: i32 = 3;
const CRACKLE: i32 = 4;

struct Shell {
    // When it leaves, bursts and is gone, and what scatters its sparks.
    when: vec4<f32>,
    // Where it leaves from and where it bursts, in heights of the sky from
    // its upper left corner.
    path: vec4<f32>,
    // How far its sparks fly, in heights of the sky, its shape, whether the
    // second colour is its core's, and its share of the room's light.
    form: vec4<f32>,
    // Its colours.
    first: vec4<f32>,
    second: vec4<f32>,
}

struct SkyParams {
    // The part of the node the fireworks have: left, top, width, height,
    // in units of the node's own height.
    sky: vec4<f32>,
    // The node's width over its height, how much of all this is there, the
    // size of a spark in heights of the sky, and how much detail there is: 1
    // for all of it, 0 for less, -1 where the device is struggling.
    look: vec4<f32>,
    // When the show began in the renderer's clock, its first and last second,
    // and how much smoke hangs there.
    show: vec4<f32>,
    // Where the people of the painting lie, in shares of the node (width 0:
    // nowhere).
    people: vec4<f32>,
    // Where the tree stands, or its branches, likewise.
    tree: vec4<f32>,
    shells: array<Shell, 24>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: SkyParams;
@group(1) @binding(1) var people_picture: texture_2d<f32>;
@group(1) @binding(2) var people_sampler: sampler;
@group(1) @binding(3) var tree_picture: texture_2d<f32>;
@group(1) @binding(4) var tree_sampler: sampler;

// Two numbers from 0 to 1 for a count (PCG).
fn roll(n: u32) -> vec2<f32> {
    let a = n * 747796405u + 2891336453u;
    let b = ((a >> ((a >> 28u) + 4u)) ^ a) * 277803737u;
    let c = (b >> 22u) ^ b;
    return vec2<f32>(f32(c & 65535u), f32(c >> 16u)) / 65535.0;
}

// How a shape flies: how fast the air holds its sparks, how they sink, how
// long the trail behind each is in seconds, and in how many straight pieces
// that is drawn.
fn flight(shape: i32) -> vec4<f32> {
    switch shape {
        case 1: { return vec4<f32>(3.2, 0.040, 0.24, 1.0); }
        case 2: { return vec4<f32>(1.35, 0.055, 1.70, 8.0); }
        case 3: { return vec4<f32>(2.2, 0.075, 0.95, 4.0); }
        case 4: { return vec4<f32>(3.0, 0.040, 0.22, 1.0); }
        default: { return vec4<f32>(2.9, 0.045, 0.34, 2.0); }
    }
}

// One layer of a shape: how many sparks, from which share of the reach to
// which, and how wide each is. A ball seen from outside has most of its sparks
// near its rim, and the counts follow that.
fn layer_of(shape: i32, layer: i32) -> vec4<f32> {
    switch shape * 4 + layer {
        case 0: { return vec4<f32>(46.0, 0.88, 1.00, 1.0); }
        case 1: { return vec4<f32>(40.0, 0.74, 0.92, 1.0); }
        case 2: { return vec4<f32>(32.0, 0.48, 0.74, 1.0); }
        case 3: { return vec4<f32>(18.0, 0.18, 0.48, 1.0); }

        case 4: { return vec4<f32>(58.0, 0.985, 1.015, 1.1); }
        case 5: { return vec4<f32>(44.0, 0.92, 1.05, 0.8); }
        case 6: { return vec4<f32>(16.0, 0.08, 0.26, 1.0); }

        case 8: { return vec4<f32>(38.0, 0.82, 1.00, 0.9); }
        case 9: { return vec4<f32>(32.0, 0.54, 0.84, 0.9); }
        case 10: { return vec4<f32>(24.0, 0.22, 0.56, 0.9); }

        case 12: { return vec4<f32>(9.0, 0.86, 1.00, 2.1); }
        case 13: { return vec4<f32>(7.0, 0.50, 0.76, 1.8); }
        case 14: { return vec4<f32>(46.0, 0.50, 1.02, 0.7); }
        case 15: { return vec4<f32>(30.0, 0.16, 0.50, 0.7); }

        case 16: { return vec4<f32>(40.0, 0.84, 1.00, 0.9); }
        case 17: { return vec4<f32>(34.0, 0.62, 0.86, 0.9); }
        case 18: { return vec4<f32>(24.0, 0.34, 0.62, 0.9); }
        case 19: { return vec4<f32>(12.0, 0.12, 0.34, 0.9); }
        default: { return vec4<f32>(0.0); }
    }
}

// How far a spark has flown: fast at first, then held by the air.
fn flown(age: f32, drag: f32) -> f32 {
    return 1.0 - exp(-age * drag);
}

// How far it has sunk: faster and faster, up to what the air allows.
fn sunk(age: f32, sinks: f32) -> f32 {
    return sinks * age * age / (1.0 + 0.35 * age);
}

// The small ball a crackling spark ends in, around `to`.
fn pop(to: vec2<f32>, age: f32, reach: f32, id: u32, star: f32) -> f32 {
    let turn = atan2(to.y, to.x) / TAU + 0.5;
    let own = min(floor(turn * 9.0), 8.0);
    let dice = roll(id * 17u + u32(own) * 5u);
    let angle = ((own + 0.5 + (dice.x - 0.5) * 0.95) / 9.0 - 0.5) * TAU;
    let speck = vec2<f32>(cos(angle), sin(angle)) * reach * flown(age, 8.0) * (0.25 + 0.75 * dice.y);
    let off = to - speck;
    let specks = 2.4 * dice.x * exp(-dot(off, off) / (star * star * 0.6)) * exp(-age * 5.0);
    let flash = 0.9 * exp(-dot(to, to) / (reach * reach * 0.20)) * exp(-age * 13.0);
    return specks + flash;
}

fn burst(shell: Shell, to: vec2<f32>, age: f32) -> vec3<f32> {
    let size = shell.form.x;
    let shape = i32(shell.form.y);
    let lasts = shell.when.z - shell.when.y;
    let seed = u32(shell.when.w * 60000.0) * 131u;
    let detail = params.look.w;
    let star = params.look.z;
    let fly = flight(shape);
    let drag = fly.x;
    let sinks = fly.y;
    // With less detail there are fewer sparks, and less to draw of each.
    let parts = i32(max(floor(fly.w * select(0.6, 1.0, detail > 0.5) + 0.4), 1.0));
    let layers = LAYERS - 1 + i32(detail);
    let share = 0.66 + 0.34 * detail;
    // A ring lies in a plane that is seen from the side.
    let tilt = select(1.0, 0.44, shape == RING);
    let turned = shell.when.w * TAU;
    let axis = vec2<f32>(cos(turned), sin(turned));
    let tick = u32(floor(age * 9.0));
    // How far a spark lies from the middle of its slice. The long trails of a
    // willow bend, and have to stay in theirs.
    let loose = select(0.72, 0.40, shape == WILLOW);

    var sum = vec3<f32>(0.0);
    for (var layer = 0; layer < layers; layer = layer + 1) {
        let band = layer_of(shape, layer);
        // A palm of two fronds is none.
        let count = max(floor(band.x * share), min(band.x, 6.0));
        if count < 1.0 {
            continue;
        }
        let width = star * band.w;
        // How far the light of a spark can lie from it.
        var margin = width * 9.0;
        if shape == CRACKLE {
            margin = max(margin, 0.03);
        }
        var best = vec3<f32>(0.0);
        for (var part = 0; part < parts; part = part + 1) {
            let begins = age - fly.z * f32(part) / f32(parts);
            if begins <= 0.0 {
                break;
            }
            let ends = max(age - fly.z * f32(part + 1) / f32(parts), 0.0);
            let far = vec2<f32>(flown(begins, drag), flown(ends, drag)) * size;
            let down = vec2<f32>(sunk(begins, sinks), sunk(ends, sinks));
            let here = to - vec2<f32>(0.0, (down.x + down.y) * 0.5);
            let flat = vec2<f32>(dot(here, axis), (here.y * axis.x - here.x * axis.y) / tilt);
            let r = length(flat);
            let slack = (margin + (down.x - down.y) * 0.5) / tilt;
            if r > far.x * band.z + slack || r < far.y * band.y - slack {
                continue;
            }
            // The spark this pixel's slice has.
            let own = min(floor((atan2(flat.y, flat.x) / TAU + 0.5) * count), count - 1.0);
            let id = seed + u32(layer) * 977u + u32(own) * 7u;
            let a = roll(id);
            let b = roll(id + 3u);
            let angle = ((own + 0.5 + (a.x - 0.5) * loose) / count - 0.5) * TAU;
            let plane = vec2<f32>(cos(angle), sin(angle) * tilt);
            let way = vec2<f32>(
                axis.x * plane.x - axis.y * plane.y,
                axis.y * plane.x + axis.x * plane.y,
            ) * mix(band.y, band.z, a.y);
            let head = way * far.x + vec2<f32>(0.0, down.x);
            let back = way * far.y + vec2<f32>(0.0, down.y) - head;
            let off = to - head;
            let along = clamp(dot(off, back) / max(dot(back, back), 1e-9), 0.0, 1.0);
            let beside = length(off - back * along);
            let behind = (f32(part) + along) / f32(parts);

            // Each burns as brightly and as long as it happens to.
            let bright = 0.30 + 1.15 * b.y * b.y;
            var out = lasts * (0.56 + 0.44 * b.x);
            var popped = -1.0;
            if shape == CRACKLE {
                out = lasts * (0.36 + 0.40 * b.x);
                popped = age - out;
            }
            var life = 1.0 - smoothstep(out * 0.55, out, age);
            if shape == CRACKLE {
                life = 1.0 - smoothstep(out - 0.05, out, age);
            }
            // Towards its end it flickers, a point of light for itself.
            let late = smoothstep(lasts * 0.35, lasts * 0.7, age);
            life = life * mix(1.0, 0.35 + 1.1 * roll(id + tick * 6151u).x, late * 0.8);

            // The trail narrows and cools. What is narrower than a pixel is
            // fainter instead.
            let narrow = width * (1.0 - 0.62 * behind);
            let seen = max(narrow, star * 0.62);
            var line = exp(-beside * beside / (seen * seen)) * (narrow / seen);
            line = line * (1.0 - behind) * (1.0 - behind);
            if fly.z > 0.5 {
                // Long trails are sparks that were left behind and glitter.
                let left = begins + (ends - begins) * along;
                let grain = roll(id * 31u + u32(max(left, 0.0) * 26.0) * 7919u + tick * 13u).x;
                line = line * mix(1.0, 0.25 + 1.6 * grain * grain, smoothstep(0.05, 0.3, behind));
            }
            var tint = shell.first.rgb;
            if shell.form.z > 0.5 {
                if layer >= 2 {
                    tint = shell.second.rgb;
                }
            } else {
                let when = lasts * (0.24 + 0.16 * a.x);
                tint = mix(tint, shell.second.rgb, smoothstep(when, when + 0.35, age));
            }
            let cool = mix(tint, EMBER, 0.65 * behind);
            var light = cool * line * 1.25 * life;
            if part == 0 {
                // The spark itself, and the glow around it.
                let d = dot(off, off);
                let point = exp(-d / (width * width * 1.5));
                let glow = exp(-d / (width * width * 26.0));
                light = light + (mix(tint, HOT, 0.40) * point * 2.6 + tint * glow * 0.42) * life;
                if popped > 0.0 && popped < 0.6 && layer < 3 {
                    let reach = min(0.026, 0.42 * TAU * far.x * band.y / count);
                    light = light + HOT * pop(off, popped, reach, id, star);
                }
            }
            best = max(best, light * bright);
        }
        sum = sum + best;
    }
    // All of it is white hot at first.
    let hot = exp(-age * 5.5);
    let grey = dot(sum, vec3<f32>(0.4, 0.4, 0.2));
    return mix(sum, HOT * grey * 1.5, hot * 0.75);
}

// How much of a picture that lies there covers this point.
fn covers(at: vec2<f32>, area: vec4<f32>) -> vec3<f32> {
    let on = (at - area.xy) / max(area.zw, vec2<f32>(1e-5));
    let there = step(0.0, on.x) * step(on.x, 1.0) * step(0.0, on.y) * step(on.y, 1.0);
    return vec3<f32>(on, there * step(1e-5, area.z));
}

// A rocket on its way up, with a tail of sparks that stays behind.
fn rocket(shell: Shell, at: vec2<f32>, t: f32) -> vec3<f32> {
    let u = (t - shell.when.x) / (shell.when.y - shell.when.x);
    let rise = shell.path.zw - shell.path.xy;
    let head = shell.path.xy + rise * (1.0 - (1.0 - u) * (1.0 - u));
    let up = normalize(rise);
    let to = at - head;
    let behind = -dot(to, up);
    let beside = dot(to, vec2<f32>(-up.y, up.x));
    let star = params.look.z;
    let trail = 0.20 * (1.0 - u * 0.7);
    if behind < -star * 12.0 || behind > trail || abs(beside) > star * 14.0 {
        return vec3<f32>(0.0);
    }
    let back = max(behind, 0.0);
    // Sparks that fall off it to both sides.
    let cell = u32(back / star * 0.5) * 31u + u32(shell.when.w * 9000.0);
    let grain = roll(cell + u32(t * 20.0) * 17u);
    let aside = beside - (grain.y - 0.5) * back * 0.10;
    let width = star * (0.7 + 2.0 * back / trail);
    let gone = 1.0 - back / trail;
    let tail = exp(-aside * aside / (width * width)) * gone * gone
        * smoothstep(-star, star, behind) * (0.20 + 0.95 * grain.x * grain.x);
    let d = dot(to, to);
    let light = 1.5 * exp(-d / (star * star * 2.2)) + 0.22 * exp(-d / (star * star * 40.0));
    let there = smoothstep(0.0, 0.08, u) * (1.0 - smoothstep(0.92, 1.0, u));
    return (HOT * light + vec3<f32>(1.0, 0.66, 0.28) * tail * 0.8) * there;
}

// A soft field of noise, 0 to 1.
fn soft(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let on = at - cell;
    let w = on * on * (3.0 - 2.0 * on);
    let n = vec2<u32>(vec2<i32>(cell) + vec2<i32>(4096));
    let row = n.y * 4099u;
    let a = roll(n.x + row).x;
    let b = roll(n.x + 1u + row).x;
    let c = roll(n.x + row + 4099u).x;
    let d = roll(n.x + 1u + row + 4099u).x;
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

// The smoke at this point: it drifts and turns over slowly.
fn smoke(at: vec2<f32>, t: f32) -> f32 {
    let slow = vec2<f32>(t * 0.035, -t * 0.012);
    var much = soft(at * vec2<f32>(2.1, 3.6) + slow) * 0.62
        + soft(at * vec2<f32>(4.7, 7.9) + slow * 2.3 + vec2<f32>(17.0, 5.0)) * 0.38;
    if params.look.w > 0.5 {
        much = much * 0.82
            + soft(at * vec2<f32>(10.0, 16.0) - slow * 3.1 + vec2<f32>(3.0, 41.0)) * 0.18;
    }
    return smoothstep(0.30, 0.78, much) * (1.0 - smoothstep(0.42, 0.95, at.y));
}

// The second of the show.
fn second() -> f32 {
    let t = globals.time - params.show.x;
    // The renderer's clock starts anew every hour.
    return select(t, t + 3600.0, t < -1800.0);
}

// Where a point of the node lies in the sky, in heights of it.
fn place(uv: vec2<f32>) -> vec2<f32> {
    return (uv * vec2<f32>(params.look.x, 1.0) - params.sky.xy) / params.sky.w;
}

// How dark the room is for them, 0 to 1: it dims before the first burst and
// comes back after the last.
fn dusk(t: f32) -> f32 {
    let up = clamp((t - params.show.y) / 2.0, 0.0, 1.0);
    let down = clamp((params.show.z - t) / 5.0, 0.0, 1.0);
    let edge = min(up, down);
    return edge * edge * (3.0 - 2.0 * edge);
}

// The light of a burst as it comes and goes.
fn flash(shell: Shell, age: f32) -> f32 {
    return min(age / FLASH_UP, 1.0) * exp(-age * FLASH_DOWN) * shell.form.w;
}

// The light that all bursts together throw on this point.
fn falls(at: vec2<f32>, t: f32) -> vec3<f32> {
    var lit = vec3<f32>(0.0);
    for (var i = 0; i < SHELLS; i = i + 1) {
        let shell = params.shells[i];
        if t <= shell.when.y || t >= shell.when.y + FLASHED {
            continue;
        }
        let to = at - shell.path.zw;
        lit = lit + mix(shell.first.rgb, HOT, 0.25) * flash(shell, t - shell.when.y)
            / (1.0 + dot(to, to) * 4.0);
    }
    // No light is without end.
    return lit / (1.0 + 0.40 * dot(lit, vec3<f32>(0.4, 0.4, 0.2)));
}

fn twig(uv: vec2<f32>) -> f32 {
    let stand = covers(uv, params.tree);
    return textureSampleLevel(tree_picture, tree_sampler, stand.xy, 0.0).a * stand.z;
}

fn dither(position: vec4<f32>) -> f32 {
    return (roll(u32(position.x) * 3u + u32(position.y) * 8191u).x - 0.5) / 255.0;
}

@fragment
fn room(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = second();
    let dim = dusk(t);
    // The tree has lights of its own.
    let dark = DARK * dim * (1.0 - 0.6 * twig(in.uv));
    let light = falls(place(in.uv), t) * dim * RELIGHT + dither(in.position);
    return vec4<f32>(clamp(light, vec3<f32>(0.0), vec3<f32>(1.0)), dark) * params.look.y;
}

// All rockets and bursts at this point.
fn all_sparks(at: vec2<f32>, t: f32) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    for (var i = 0; i < SHELLS; i = i + 1) {
        let shell = params.shells[i];
        if t <= shell.when.x || t >= shell.when.z {
            continue;
        }
        if t < shell.when.y {
            light = light + rocket(shell, at, t);
            continue;
        }
        let age = t - shell.when.y;
        let to = at - shell.path.zw;
        let d = dot(to, to);
        let size = shell.form.x;
        // The glow around its middle, and the white of its first moment.
        if age < FLASHED && d < size * size * 2.4 {
            let tint = mix(shell.first.rgb, HOT, 0.15);
            light = light + tint * flash(shell, age) * 0.34 * exp(-d / (size * size * 0.42));
            light = light + HOT * min(age / 0.05, 1.0) * exp(-age * 7.0) * 0.95
                * exp(-d / (size * size * 0.020));
        }
        // Its sparks are in a circle that sinks with them.
        let fall = sunk(age, flight(i32(shell.form.y)).y);
        let round = to - vec2<f32>(0.0, fall * 0.5);
        let reach = size * 1.06 + fall * 0.5 + 0.03;
        if dot(round, round) < reach * reach {
            light = light + burst(shell, to, age);
        }
    }
    return light;
}

@fragment
fn sparks(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = second();
    let at = place(in.uv);
    // Nothing of them comes lower than the table, where they fade, and they
    // are in the room, behind the people and the tree. Where nothing of them
    // would be seen, nothing is asked for: that is about half of the picture.
    let sit = covers(in.uv, params.people);
    let person = textureSampleLevel(people_picture, people_sampler, sit.xy, 0.0).r * sit.z;
    let behind = (1.0 - person) * (1.0 - twig(in.uv));
    let seen = behind * (1.0 - smoothstep(0.86, 1.0, at.y));
    var light = vec3<f32>(0.0);
    if seen > 0.004 {
        light = all_sparks(at, t);
    }
    var haze = 0.0;
    if params.show.w > 0.002 && at.y < 0.95 && params.look.w > -0.5 {
        haze = params.show.w * smoke(at, t) * dusk(t) * mix(0.35, 1.0, behind);
    }
    // Where much light meets it goes white and never hard.
    light = 1.0 - exp(-1.35 * light * seen * (1.0 - 0.25 * haze));
    var mist = vec3<f32>(0.0);
    if haze > 0.0 {
        mist = haze * (falls(at, t) * SMOKE + vec3<f32>(0.008, 0.008, 0.011));
    }
    let colour = max(light + mist + dither(in.position), vec3<f32>(0.0));
    return vec4<f32>(colour, haze * 0.10) * params.look.y;
}
