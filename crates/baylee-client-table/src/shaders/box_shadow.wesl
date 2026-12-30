// The shadows of one box, all in one drawing (`softshadow.rs`): Bevy's
// formula, laid over one another here instead of by the blending, at the
// corners of a grid that is fine where a shadow changes.

import bevy_render::view::View;

const PI: f32 = 3.14159265358979323846;
const SAMPLES: u32 = 4;

/// What four slices across six blurs add up to where no edge is near:
/// 1.5 * 2 / sqrt(2 * PI) * (exp(-0.28125) + exp(-2.53125)).
const WHOLE: f32 = 0.9986313;

struct Shadow {
    color: vec4<f32>,
    /// Top left, top right, bottom right, bottom left.
    radius_x: vec4<f32>,
    radius_y: vec4<f32>,
    centre: vec2<f32>,
    half_size: vec2<f32>,
    blur: f32,
}

struct Shadows {
    shadows: array<Shadow, 4>,
    /// The space the shadows are given in, on the window.
    axes: vec4<f32>,
    origin: vec2<f32>,
    count: u32,
    /// The grid's lines, four to a vector.
    across: array<vec4<f32>, 48>,
    down: array<vec4<f32>, 48>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> box: Shadows;

struct Varying {
    @builtin(position) position: vec4<f32>,
    /// Multiplied by its alpha.
    @location(0) color: vec4<f32>,
}

fn gaussian(x: f32, sigma: f32) -> f32 {
    return exp(-(x * x) / (2.0 * sigma * sigma)) / (sqrt(2.0 * PI) * sigma);
}

/// Bevy's approximation of the error function.
fn erf(p: vec2<f32>) -> vec2<f32> {
    let s = sign(p);
    let a = abs(p);
    var result = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    result = result * result;
    return s - s / (result * result);
}

/// How much of a slice as wide as twice `c` reaches `x`.
fn slice(x: f32, c: f32, blur: f32) -> f32 {
    let integral = 0.5 + 0.5 * erf((x + vec2(-c, c)) * (sqrt(0.5) / blur));
    return integral.y - integral.x;
}

fn corner(p: vec2<f32>, x: vec4<f32>, y: vec4<f32>) -> vec2<f32> {
    let across = select(x.xy, x.wz, 0.0 < p.y);
    let down = select(y.xy, y.wz, 0.0 < p.y);
    return vec2(select(across.x, across.y, 0.0 < p.x), select(down.x, down.y, 0.0 < p.x));
}

fn shadow(p: vec2<f32>, half_size: vec2<f32>, blur: f32, radius: vec2<f32>) -> f32 {
    let inside = half_size - abs(p);
    // The slices reach three blurs up and down; across, four are enough for
    // the edge to be less than a hundredth of a step of 255 away from none.
    let wide = inside.x >= radius.x + 4.0 * blur;
    let tall = inside.y >= radius.y + 3.0 * blur;
    if tall {
        if wide {
            return WHOLE;
        }
        return WHOLE * slice(p.x, half_size.x, blur);
    }
    let low = p.y - half_size.y;
    let high = p.y + half_size.y;
    let start = clamp(-3.0 * blur, low, high);
    let end = clamp(3.0 * blur, low, high);
    let step = (end - start) / f32(SAMPLES);
    var y = start + step * 0.5;
    var value = 0.0;
    if wide {
        for (var i: u32 = 0; i < SAMPLES; i++) {
            value += gaussian(y, blur) * step;
            y += step;
        }
        return value;
    }
    for (var i: u32 = 0; i < SAMPLES; i++) {
        var c = half_size.x;
        if 0.0 < min(radius.x, radius.y) {
            let d = min(half_size.y - radius.y - abs(p.y - y), 0.0);
            c = half_size.x - radius.x + radius.x * sqrt(max(0.0, 1.0 - d * d / (radius.y * radius.y)));
        }
        value += slice(p.x, c, blur) * gaussian(y, blur) * step;
        y += step;
    }
    return value;
}

/// One more shadow over those so far, colours multiplied by their alpha.
fn over(under: vec4<f32>, one: Shadow, point: vec2<f32>) -> vec4<f32> {
    let p = point - one.centre;
    let radius = corner(p, one.radius_x, one.radius_y);
    let alpha = one.color.a * shadow(p, one.half_size, one.blur, radius);
    return under * (1.0 - alpha) + vec4(one.color.rgb * alpha, alpha);
}

/// A row of the grid is a strip of its own, two corners to a line.
@vertex
fn vertex(@builtin(vertex_index) corner: u32, @builtin(instance_index) row: u32) -> Varying {
    let column = corner / 2u;
    let line = row + corner % 2u;
    let point = vec2(box.across[column / 4u][column % 4u], box.down[line / 4u][line % 4u]);
    var seen = vec4(0.0);
    for (var i = 0u; i < box.count; i++) {
        seen = over(seen, box.shadows[i], point);
    }
    let place = box.origin + box.axes.xy * point.x + box.axes.zw * point.y;
    var out: Varying;
    out.position = view.clip_from_world * vec4(place, 0.0, 1.0);
    out.color = seen;
    return out;
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    return in.color;
}
