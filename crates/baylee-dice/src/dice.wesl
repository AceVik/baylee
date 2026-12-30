// A die: cast resin, struck metal, or a cut crystal that light runs
// through; and the shadow it lies in. `look.rs` says what the numbers are.
//
// Lit in the same display-linear space as the unlit table. Nothing behind
// the die is read: a crystal shows a small room of this file's own (a tall
// window, a strip, a skylight, lamps) through its own exact faces, which are
// planes, so a ray's way through it is a handful of divisions.
//
// It has its own vertex stage for the camera and the die's turn in the
// die's own space, where the faces stand still.

import bevy_pbr::render::mesh_functions::{get_world_from_local, get_local_from_world, mesh_position_local_to_world};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::view;

struct Finish {
    // Resin: its pigment. Crystal: what one radius of it swallows of each
    // colour, a logarithm. Metal: what it throws back. Then which it is.
    body: vec4<f32>,
    // What a mark is filled with, and how strongly it lights a crystal.
    ink: vec4<f32>,
    // The light that lies under a crystal, and how far its colours wander.
    pool: vec4<f32>,
    // The circle that fits a face, how many slabs, the mark sheet's columns
    // and rows.
    form: vec4<f32>,
    // On the ground: how much of it there is, how high the die hangs and
    // the quad's width in radii. On a die: how far the marks step back that
    // do not say the result, and the cell of a coin's dull side. Last how
    // finely its shape cuts the light.
    ground: vec4<f32>,
    // On the ground: how far the light throws it, how the die is turned, and
    // how much light it gathers.
    thrown: vec4<f32>,
    // On the ground: the die's reach in 24 directions.
    reach: array<vec4<f32>, 6>,
    // The faces in pairs that look away from each other: the direction and
    // the distance of the one, and in `backs` the distance of the other.
    slabs: array<vec4<f32>, 10>,
    backs: array<vec4<f32>, 3>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> finish: Finish;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var marks: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var marks_filter: sampler;

const RESIN: f32 = 0.0;
const CRYSTAL: f32 = 1.0;
const GROUND: f32 = 2.0;
const METAL: f32 = 3.0;

struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv_a: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
}

struct Seen {
    @builtin(position) clip: vec4<f32>,
    // In radii, in the die's own space.
    @location(0) place: vec3<f32>,
    @location(1) facing: vec3<f32>,
    // In the mark's square.
    @location(2) mark: vec2<f32>,
    // How far the face's nearest edge is (-1 on a rounded one), and the
    // mark's cell (-1 for none).
    @location(3) rim_cell: vec2<f32>,
    // The camera in the die's own space.
    @location(4) @interpolate(flat) eye: vec3<f32>,
    // The die's own X and Y in the world.
    @location(5) @interpolate(flat) turn_x: vec3<f32>,
    @location(6) @interpolate(flat) turn_y: vec3<f32>,
}

@vertex
fn vertex(corner: Corner) -> Seen {
    var out: Seen;
    let world = get_world_from_local(corner.instance);
    let at = mesh_position_local_to_world(world, vec4<f32>(corner.position, 1.0));
    out.clip = position_world_to_clip(at.xyz);
    out.place = corner.position;
    out.facing = corner.normal;
    out.mark = corner.uv_a;
    out.rim_cell = corner.uv_b;
    let local = get_local_from_world(corner.instance);
    out.eye = (local * vec4<f32>(view.world_position, 1.0)).xyz;
    out.turn_x = normalize(world[0].xyz);
    out.turn_y = normalize(world[1].xyz);
    return out;
}

// The shadow: what the light throws, soft by height, and the dark where the
// die keeps the sky off the felt. Premultiplied. Under a crystal some of the
// light arrives, gathered and coloured.
fn shadow(uv: vec2<f32>) -> vec4<f32> {
    let s = finish.ground;
    let offset = 0.5 * finish.thrown.xy;
    let p = (uv - 0.5) * s.z;
    let q = p - offset;
    // The outline's supporting lines in steps of 15 degrees.
    var n = vec2<f32>(1.0, 0.0);
    var edge = -2.0;
    for (var i = 0; i < 12; i += 1) {
        let along = dot(q, n);
        let there = finish.reach[i / 4][i % 4];
        let back = finish.reach[i / 4 + 3][i % 4];
        edge = max(edge, max(along - there, -along - back));
        n = 0.9659258 * n + 0.2588190 * vec2<f32>(-n.y, n.x);
    }
    let blur = 0.21 + 0.40 * s.y;
    let shade = 0.83 * (1.0 - smoothstep(-blur, blur, edge - 0.06)) / (1.0 + 0.55 * s.y);
    let ground = (p + offset) / (1.0 + 0.28 * s.y);
    let ambient = 0.87 * exp(-dot(ground, ground) * 1.32) / (1.0 + 1.6 * s.y);
    let dark = s.x * (shade + ambient * (1.0 - shade));
    var tint = finish.pool.rgb * finish.thrown.w;
    if finish.pool.w > 0.0 {
        tint *= 0.25 + 1.6 * spectrum(0.42 * dot(q, vec2<f32>(cos(s.w * 3.0), sin(s.w * 3.0))) + finish.thrown.z * 0.16);
    }
    // Gathered a little past the middle of the shadow, and along its rim
    // where the facets bend it.
    let away = normalize(finish.thrown.xy + vec2<f32>(0.0001, 0.0));
    let f = q - away * 0.34;
    let turned = vec2<f32>(dot(f, away), dot(f, vec2<f32>(-away.y, away.x)));
    let focus = exp(-dot(turned * vec2<f32>(1.35, 2.6), turned * vec2<f32>(1.35, 2.6)));
    let ring = exp(-pow((edge + 0.17) * (9.0 / (1.0 + s.y)), 2.0)) * max(0.0, 0.35 + 0.65 * dot(normalize(q + 0.0001), away));
    let threads = 0.30 + 1.4 * gathered(q * 0.8 - away * 0.3, finish.thrown.z, s.w);
    let light = s.x * (0.20 * focus + 0.045 * ring) * threads / (1.0 + 1.9 * s.y);
    let kept = dark * (1.0 - 0.30 * finish.thrown.w);
    return vec4<f32>(vec3<f32>(0.0004, 0.0006, 0.0014) * kept + tint * light, kept);
}

// A mark's distance near its outline and far from it, in its square, inside
// positive.
fn distance_at(p: vec2<f32>, cell: f32) -> vec2<f32> {
    let grid = finish.form.zw;
    let q = clamp(p, vec2<f32>(0.005), vec2<f32>(0.995));
    let corner = vec2<f32>(cell - grid.x * floor(cell / grid.x), floor(cell / grid.x));
    let read = textureSampleLevel(marks, marks_filter, (corner + q) / grid, 0.0).rg;
    return (read - 0.5) * vec2<f32>(0.083, 0.5);
}

fn softbox(r: vec3<f32>, centre: vec3<f32>, u: vec3<f32>, shape: vec2<f32>) -> f32 {
    let v = cross(u, centre);
    let flat = abs(vec2<f32>(dot(u, r), dot(v, r))) / shape;
    let edge = max(flat.x, flat.y);
    return (1.0 - smoothstep(0.55, 1.4, edge)) * max(0.0, dot(r, centre));
}

// The three lights, their middles and their level axes, of length 1.
const WINDOW: vec3<f32> = vec3<f32>(-0.5921157, 0.6259509, -0.5075278);
const WINDOW_U: vec3<f32> = vec3<f32>(0.6507914, 0.0, -0.7592566);
const STRIP: vec3<f32> = vec3<f32>(0.8620282, 0.4610848, 0.2104952);
const STRIP_U: vec3<f32> = vec3<f32>(-0.2372162, 0.0, 0.9714569);
const SKYLIGHT: vec3<f32> = vec3<f32>(-0.2414023, 0.8304238, -0.5021167);
const SKYLIGHT_U: vec3<f32> = vec3<f32>(0.9012524, 0.0, -0.4332944);
const KEY: vec3<f32> = vec3<f32>(-0.4340826, 0.7484183, -0.5014403);
const COOL: vec3<f32> = vec3<f32>(0.65, 0.78, 1.0);
const WARM: vec3<f32> = vec3<f32>(1.0, 0.87, 0.66);

// How a mark is cut: the ink's share, the slope of its walls, how far down
// it is and how near its outline.
struct Cut {
    ink: f32,
    slope: vec3<f32>,
    fall: f32,
    rim: f32,
}

// How loud a mark is. The face that says the result looks up, and on a d4 or
// a d3 it is the mark that stands upright; the others step back, so that it
// alone is read at a glance. `down` is where the mark's foot points.
fn spoken(normal: vec3<f32>, down: vec3<f32>) -> f32 {
    let quiet = abs(finish.ground.x);
    let upright = smoothstep(0.1, 0.5, -down.y / max(length(down), 0.0001));
    let says = select(smoothstep(0.80, 0.97, normal.y), upright, finish.ground.x < 0.0);
    return mix(1.0 - 0.48 * quiet, 1.0 + 0.18 * min(quiet, 1.0), says);
}

fn resin(in: Seen, place: vec3<f32>, normal: vec3<f32>, eye: vec3<f32>) -> vec4<f32> {
    let facing = clamp(dot(normal, eye), 0.0, 1.0);
    let dx = dpdx(place);
    let dy = dpdy(place);
    let s = cross(dy, normal);
    let t = cross(normal, dx);
    let det = dot(dx, s);
    let inv = select(-1.0, 1.0, det >= 0.0) / max(abs(det), 0.000000001);
    let cut = engraved(in, eye, facing, s, t, inv);
    // A hair of a crown on the polished faces, steeper towards the edge.
    let plane = step(-0.02, in.rim_cell.x);
    let border = max(0.0, in.rim_cell.x) / (3.0 * finish.form.x);
    let height = dot(in.place, in.facing);
    let out = (dot(in.place, in.place) - height * height) / (4.0 * finish.form.x * finish.form.x);
    let crown = (0.010 * (1.0 + 2.0 * out) / 3.0 + 0.005 * exp(-border * 36.0)) * plane;
    let slope = (s * dpdx(crown) + t * dpdy(crown)) * inv;
    let coat = normalize(normal + slope / max(length(slope), 0.00001) * min(0.24, 0.032 + 0.20 * exp(-border * 30.0)) * plane);
    let n = normalize(coat - cut.slope);
    let pigment = mix(finish.body.rgb, finish.ink.rgb, cut.ink * min(spoken(normal, (s * dpdx(in.mark.y) + t * dpdy(in.mark.y)) * inv), 1.0));
    let lift = 0.5 + 0.5 * dot(n, KEY);
    let irradiance = vec3<f32>(0.09) + COOL * (0.15 + 0.17 * n.y) + WARM * 0.68 * lift * lift;
    let diffuse = pigment * irradiance * (1.0 - 0.48 * cut.rim - 0.085 * cut.fall);
    let r = reflect(-eye, n);
    let dark = 1.0 - smoothstep(0.03, 0.38, finish.body.g);
    let glaze = 0.042 + mix(0.32, 0.10, dark) * pow(1.0 - facing, 4.0);
    let window = softbox(r, WINDOW, WINDOW_U, vec2<f32>(0.23, 0.64));
    let strip = softbox(r, STRIP, STRIP_U, vec2<f32>(0.37, 0.15));
    let skylight = softbox(r, SKYLIGHT, SKYLIGHT_U, vec2<f32>(0.30, 0.49));
    let reflected = COOL * (0.06 + 0.18 * max(r.y, 0.0) + 9.0 * window + 2.55 * skylight)
        + WARM * (6.0 * strip + 4.0 * pow(max(dot(r, KEY), 0.0), 36.0));
    // Only the reflected lights catch the fillets. A continuous rim on
    // black resin would look like white paint around each triangular face.
    let tint = mix(vec3<f32>(1.0), vec3<f32>(0.24, 0.36, 0.52), dark);
    let spec = glaze * reflected * tint * (1.0 - 0.76 * cut.fall) / (1.0 + 1.4 * length(fwidth(normal)));
    return vec4<f32>(diffuse + spec / (vec3<f32>(1.0) + spec), 1.0);
}

// The mark lies BELOW the face. The near lip hides part of the coloured
// floor at shallow angles. The surface gradient of a negative height field
// lights the inside of the bevel without a tangent stream on the mesh.
fn engraved(in: Seen, eye: vec3<f32>, facing: f32, s: vec3<f32>, t: vec3<f32>, inv: f32) -> Cut {
    let marked = step(-0.5, in.rim_cell.y);
    let du = dpdx(in.mark);
    let dv = dpdy(in.mark);
    let uv_per_unit = sqrt(abs(du.x * dv.y - du.y * dv.x) * abs(inv));
    let width = clamp(0.46 * max(length(du), length(dv)), 0.0015, 0.036);
    let d = mix(-0.0415, distance_at(in.mark, in.rim_cell.y).x, marked);
    let fall = smoothstep(-0.006, 0.012, d);
    let travel = clamp(0.006 * fall / max(facing, 0.18), 0.0, 0.026);
    let offset = (du * dot(eye, s) + dv * dot(eye, t)) * (inv * travel / max(uv_per_unit, 0.001));
    let low = mix(-0.0415, distance_at(in.mark - offset, in.rim_cell.y).x, marked);
    let depth = -0.013 * fall / max(uv_per_unit, 0.001);
    var cut: Cut;
    // The opposite walls occlude the cut when the face is edge-on.
    cut.ink = smoothstep(-width, width, min(d, low) + 0.001) * smoothstep(0.055, 0.22, facing);
    cut.slope = (s * dpdx(depth) + t * dpdy(depth)) * inv;
    cut.fall = fall;
    cut.rim = exp(-abs(d) * 96.0) * marked;
    return cut;
}

// Struck metal: the mark and a slim border stand up from a duller field,
// and the light runs over it in the two bright wedges a minted coin has.
fn metal(in: Seen, place: vec3<f32>, normal: vec3<f32>, eye: vec3<f32>) -> vec4<f32> {
    let facing = clamp(dot(normal, eye), 0.0, 1.0);
    let dx = dpdx(place);
    let dy = dpdy(place);
    let s = cross(dy, normal);
    let t = cross(normal, dx);
    let det = dot(dx, s);
    let inv = select(-1.0, 1.0, det >= 0.0) / max(abs(det), 0.000000001);
    // Which way the mark's own axes run on the face, and how the way to its
    // outline changes along them: read off the field, a texel and a half to
    // each side, for a slope that is smooth from pixel to pixel.
    let along_u = (s * dpdx(in.mark.x) + t * dpdy(in.mark.x)) * inv;
    let along_v = (s * dpdx(in.mark.y) + t * dpdy(in.mark.y)) * inv;
    let marked = step(-0.5, in.rim_cell.y);
    let cell = max(in.rim_cell.y, 0.0);
    let wide = max(0.011, 0.5 * max(length(dpdx(in.mark)), length(dpdy(in.mark))));
    let d = mix(-0.0415, distance_at(in.mark, cell).x, marked);
    let du = distance_at(in.mark + vec2<f32>(wide, 0.0), cell).x - distance_at(in.mark - vec2<f32>(wide, 0.0), cell).x;
    let dv = distance_at(in.mark + vec2<f32>(0.0, wide), cell).x - distance_at(in.mark - vec2<f32>(0.0, wide), cell).x;
    let across = (du * along_u + dv * along_v) * marked / (2.0 * wide * max(length(along_u), 0.001));
    let flat = step(0.0, in.rim_cell.x);
    let blur = max(0.010, wide * 0.8);
    let struck = smoothstep(-blur, blur * 0.6, d);
    let wall = exp(-pow((d + 0.2 * blur) / (0.75 * blur), 2.0));
    // The border stands as high, its wall towards the field.
    let rim_way = (s * dpdx(in.rim_cell.x) + t * dpdy(in.rim_cell.x)) * inv * flat;
    let soft = max(0.012, fwidth(in.rim_cell.x));
    let lip = (1.0 - smoothstep(0.076 - soft, 0.076 + soft, in.rim_cell.x)) * flat;
    let lip_wall = exp(-pow((in.rim_cell.x - 0.076) / soft, 2.0)) * flat;
    let slope = across * wall * 0.95 - rim_way * lip_wall * 0.85;
    // The rim is reeded, too finely to be seen from afar.
    let ridge = in.mark.x * 452.389;
    let rim = step(in.rim_cell.y, -1.5) * (1.0 - smoothstep(0.35, 0.75, abs(normal.y)));
    let seen = rim * (1.0 - smoothstep(0.9, 2.6, fwidth(ridge)));
    let round = normalize(cross(vec3<f32>(in.turn_y), normal) + vec3<f32>(0.00001));
    let n = normalize(normal - slope + round * cos(ridge) * 0.62 * seen);
    let raised = max(struck * marked, lip);
    let dull = marked * step(abs(in.rim_cell.y - finish.ground.y), 0.5);

    let r = reflect(-eye, n);
    let window = softbox(r, WINDOW, WINDOW_U, vec2<f32>(0.30, 0.70));
    let strip = softbox(r, STRIP, STRIP_U, vec2<f32>(0.45, 0.24));
    let skylight = softbox(r, SKYLIGHT, SKYLIGHT_U, vec2<f32>(0.46, 0.62));
    let mirrored = COOL * (0.05 + 0.34 * smoothstep(-0.35, 0.9, r.y) + 1.25 * window + 0.42 * skylight)
        + WARM * (0.10 + 1.05 * strip + 1.3 * pow(max(dot(r, KEY), 0.0), 24.0));
    // The field was struck by a die with a fine turned grain.
    let out = normalize(place.xz - normal.xz * dot(place, normal) + vec2<f32>(0.0001));
    let to = normalize(KEY.xz + eye.xz * 0.6);
    let wedge = pow(abs(dot(out, to)), 7.0);
    let field = COOL * 0.10 + WARM * (0.09 + 0.62 * wedge);
    let shade = 1.0 - 0.65 * exp(-max(-d, 0.0) * 62.0) * marked * (1.0 - struck);
    let bright = finish.body.rgb + (1.0 - finish.body.rgb) * pow(1.0 - facing, 5.0);
    let low = bright * field * shade * mix(1.0, 0.34, dull);
    let high = bright * mirrored * (0.85 + 0.45 * raised);
    let turned = flat * (1.0 - raised);
    var color = mix(high, low, turned * 0.86);
    color *= 1.0 - 0.27 * rim + 0.48 * seen * cos(ridge);
    return vec4<f32>(color / (1.0 + max(max(color.r, color.g) - 0.8, 0.0)), 1.0);
}

// The room a crystal stands in, `apart` splitting its colours as a prism
// does. It is near: across one flat facet the view of it moves, so a window
// is a shape that slides over the face and not a face that turns white. Dark
// enough between the lights that every facet says which way it looks.
fn room(toward: vec3<f32>, place: vec3<f32>, apart: f32) -> vec3<f32> {
    let r = normalize(toward * 2.6 + place);
    let split = vec3<f32>(-apart, 0.0, apart);
    let sky = mix(vec3<f32>(0.004, 0.006, 0.011), vec3<f32>(0.085, 0.125, 0.21), smoothstep(-0.05, 0.95, r.y));
    // A tall window of two by three panes.
    let wu = (vec3<f32>(dot(WINDOW_U, r)) + split) / 0.30;
    let wv = dot(cross(WINDOW_U, WINDOW), r) / 0.60;
    let bar = abs(fract(wv * 1.5 + 0.5) - 0.5);
    let panes = (1.0 - smoothstep(vec3<f32>(0.86), vec3<f32>(1.0), max(abs(wu), vec3<f32>(abs(wv)))))
        * smoothstep(vec3<f32>(0.05), vec3<f32>(0.13), abs(wu)) * smoothstep(0.04, 0.09, bar);
    let window = panes * step(0.0, dot(r, WINDOW));
    let s = max(abs(vec3<f32>(dot(STRIP_U, r)) + split) / 0.42, vec3<f32>(abs(dot(cross(STRIP_U, STRIP), r)) / 0.11));
    let strip = (1.0 - smoothstep(vec3<f32>(0.80), vec3<f32>(1.10), s)) * step(0.0, dot(r, STRIP));
    // Lamps all round, small and bright, for the facets no window reaches.
    let q = r.xz / (1.0 + abs(r.y)) * 4.2 + vec2<f32>(0.31, 0.17);
    let cell = floor(q);
    let hash = fract(sin(dot(cell, vec2<f32>(12.9898, 78.233)) + step(r.y, 0.0) * 3.1) * vec3<f32>(43758.547, 22578.146, 19642.349));
    let f = length(fract(q) - 0.5 - (hash.xy - 0.5) * 0.5);
    let lamp = (1.0 - smoothstep(vec3<f32>(0.05), vec3<f32>(0.15), abs(vec3<f32>(f) + split * 0.7))) * step(0.40, hash.z);
    return sky + COOL * window * 3.4 + WARM * strip * 3.0 + mix(COOL, WARM, hash.x) * lamp * 2.4;
}

// What light a crystal gathers on the felt under it: bright threads that
// cross, brightest under its middle. `turn` is how the die lies and `grain`
// how fine its shape cuts the light, so no two dice throw the same.
fn gathered(at: vec2<f32>, turn: f32, grain: f32) -> f32 {
    let axis = vec2<f32>(cos(turn), sin(turn));
    let p = vec2<f32>(dot(at, axis), dot(at, vec2<f32>(-axis.y, axis.x))) * grain + vec2<f32>(turn, grain) * 2.7;
    let a = sin(dot(p, vec2<f32>(5.1, 2.3)) + 1.9 * sin(dot(p, vec2<f32>(-1.7, 3.9))));
    let b = sin(dot(p, vec2<f32>(-2.6, 5.7)) + 1.6 * sin(dot(p, vec2<f32>(3.4, 1.2)) + 1.3));
    let threads = 1.0 - min(abs(a), abs(b));
    let t2 = threads * threads;
    return (0.12 + 0.95 * t2 * t2 * t2) * exp(-1.1 * dot(at, at)) + 0.05;
}

// A colour of the rainbow, never dark.
fn spectrum(t: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(6.2831853 * (vec3<f32>(t) - vec3<f32>(0.0, 0.33, 0.67)));
}

fn schlick(c: f32) -> f32 {
    let m = clamp(1.0 - c, 0.0, 1.0);
    let m2 = m * m;
    return 0.055 + 0.945 * m2 * m2 * m;
}

const DENSE: f32 = 1.62;

fn crystal(in: Seen, turn: mat3x3<f32>, normal: vec3<f32>, slope: vec3<f32>) -> vec4<f32> {
    let n = normalize(in.facing);
    let ray = normalize(in.place - in.eye);
    let facing = clamp(-dot(ray, n), 0.0, 1.0);
    let wander = finish.pool.w;

    // Through the body: in, up to three walls, and at each what does not
    // turn back goes out into the room.
    var p = in.place;
    var d = refract(ray, n, 1.0 / DENSE);
    var left = vec3<f32>(1.0);
    var light = vec3<f32>(0.0);
    var seam = 0.0;
    let count = i32(finish.form.y);
    // How high its middle is over the felt where it lies; in the air the
    // felt is farther off and what it shows is smaller, which nobody sees.
    let height = finish.form.x;
    for (var bounce = 0; bounce < 3; bounce += 1) {
        var near = 9.0;
        var next = 9.0;
        var wall = vec3<f32>(0.0, 1.0, 0.0);
        for (var i = 0; i < 10; i += 1) {
            if i >= count { break; }
            let slab = finish.slabs[i];
            let k = dot(slab.xyz, d);
            let a = dot(slab.xyz, p);
            let space = select(finish.backs[i / 4][i % 4] + a, slab.w - a, k > 0.0);
            let far = max(space, 0.0) / max(abs(k), 0.0001);
            next = min(next, max(far, near));
            if far < near {
                near = far;
                wall = slab.xyz * sign(k);
            }
        }
        p += d * near;
        left *= exp(finish.body.rgb * near);
        if bounce == 0 { seam = next - near; }
        let c = clamp(dot(wall, d), 0.0, 1.0);
        let root = 1.0 - DENSE * DENSE * (1.0 - c * c);
        let inner = reflect(d, wall);
        if root > 0.0 {
            let there = sqrt(root);
            let out = turn * (DENSE * d + (there - DENSE * c) * wall);
            let back = schlick(there);
            let low = turn * p;
            // Down is the felt, lit by what the die gathered there.
            let foot = low.xz + out.xz * ((low.y + height) / max(-out.y, 0.2));
            let felt = finish.pool.rgb * gathered(foot, in.turn_x.x * 2.0, finish.ground.w);
            let met = mix(room(out, low, 0.030), felt, smoothstep(0.02, -0.10, out.y));
            light += left * (1.0 - back) * met;
            left *= back;
        }
        d = inner;
    }
    light += left * finish.pool.rgb * 0.16;

    // A rainbow's facets each have their hue, neighbours next to each other
    // in the spectrum, and it runs along the facet and with the eye.
    let hue = 1.05 * dot(n, vec3<f32>(0.62, 0.41, -0.67)) + 1.25 * facing + 0.24 * dot(in.place, vec3<f32>(0.58, -0.46, 0.67));
    let film = mix(vec3<f32>(1.0), 1.7 * spectrum(hue) * spectrum(hue), wander);
    light = light * mix(vec3<f32>(1.0), 0.20 + 1.5 * film, wander) + film * wander * 0.13;

    // The back edges, seen through the front: a dark line where two walls
    // meet, and beside it the light one of them bends.
    let thin = 0.012 + fwidth(in.place.x) + fwidth(in.place.y);
    let line = 1.0 - smoothstep(0.0, thin * 1.8, seam);
    let beside = smoothstep(thin * 1.2, thin * 2.6, seam) * (1.0 - smoothstep(thin * 2.6, thin * 6.5, seam));
    light = light * (1.0 - 0.55 * line) + (finish.pool.rgb * 0.20 + light * 0.45) * beside;

    // What the front throws back. Every edge is cut once more, a slim
    // bevel, and each looks at another part of the room.
    let rim = in.rim_cell.x;
    let bevel = select(1.0 - smoothstep(0.030, 0.030 + thin, rim), 1.0, rim < 0.0);
    let lean = normalize(n + slope * 0.62 * step(0.0, rim));
    let front = mix(facing, clamp(-dot(ray, lean), 0.0, 1.0), bevel);
    var glaze = vec3<f32>(schlick(front));
    glaze *= mix(vec3<f32>(1.0), 0.6 + 2.6 * film, wander);
    let place = turn * in.place;
    // A rounded edge is a pixel wide at most, and the whole room in it: from
    // afar it is only as light as what it leans to.
    let fine = smoothstep(0.12, 0.45, length(fwidth(normal)));
    let lift = 0.5 + 0.5 * dot(turn * lean, KEY);
    let broad = (vec3<f32>(0.30) + finish.pool.rgb * 0.5) * lift * lift * lift;
    let glint = mix((glaze * 2.4 + 0.10) * room(turn * reflect(ray, lean), place, 0.03), broad, fine);
    let shine = mix(glaze * room(turn * reflect(ray, n), place, 0.02) * 1.5, glint, bevel);
    light *= 1.0 - 0.45 * bevel;
    light += finish.pool.rgb * film * bevel * 0.07;

    return vec4<f32>(light + shine, 1.0);
}

@fragment
fn fragment(in: Seen) -> @location(0) vec4<f32> {
    if finish.body.w == GROUND { return shadow(in.mark); }
    let turn = mat3x3<f32>(in.turn_x, in.turn_y, cross(in.turn_x, in.turn_y));
    let place = turn * in.place;
    let normal = turn * normalize(in.facing);
    let eye = turn * normalize(in.eye - in.place);
    if finish.body.w == RESIN { return resin(in, place, normal, eye); }
    if finish.body.w == METAL { return metal(in, place, normal, eye); }

    let facing = clamp(dot(normal, eye), 0.0, 1.0);
    let dx = dpdx(place);
    let dy = dpdy(place);
    let s = cross(dy, normal);
    let t = cross(normal, dx);
    let det = dot(dx, s);
    let inv = select(-1.0, 1.0, det >= 0.0) / max(abs(det), 0.000000001);
    let cut = engraved(in, eye, facing, s, t, inv);
    // Away from the nearest edge, in the die's own space.
    let inwards = (s * dpdx(in.rim_cell.x) + t * dpdy(in.rim_cell.x)) * inv;
    let body = crystal(in, turn, normal, -(inwards * turn)).rgb;
    // A figure stands in a calm of the crystal's own colour.
    let wide = mix(-0.25, distance_at(in.mark, in.rim_cell.y).y, step(-0.5, in.rim_cell.y));
    let calm = smoothstep(-0.16, -0.01, wide) * smoothstep(0.05, 0.4, facing);
    let light = dot(finish.ink.rgb, vec3<f32>(0.33)) > 0.4;
    let deep = select(vec3<f32>(0.34) + 0.30 * finish.pool.rgb, finish.pool.rgb * 0.13, light);
    var color = mix(body, body * 0.18 + deep, calm * 0.80);
    // The enamel, its walls in shade.
    let n = normalize(normal - cut.slope);
    let lift = 0.5 + 0.5 * dot(n, KEY);
    let says = spoken(normal, (s * dpdx(in.mark.y) + t * dpdy(in.mark.y)) * inv);
    let enamel = finish.ink.rgb * (vec3<f32>(0.24) + COOL * 0.22 + WARM * 0.62 * lift * lift) * select(1.0, says, light);
    color = mix(color * (1.0 - 0.5 * cut.rim), enamel, cut.ink * select(min(0.25 + 0.75 * says, 1.0), 1.0, light));
    // The soft shoulder of a bright light, colours kept.
    let top = max(color.r, max(color.g, color.b));
    color = color / (1.0 + max(top - 0.75, 0.0)) + vec3<f32>(0.10) * smoothstep(0.9, 3.0, top);
    return vec4<f32>(color, 1.0);
}
