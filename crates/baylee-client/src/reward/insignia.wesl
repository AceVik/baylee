// Baylee's paw, struck in relief on a jewel. Visible metal comes from one
// continuous height field so the millwork and the paw share the same light.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

// Intro phase, special, finale, reserved. No clock after the presentation.
@group(1) @binding(0) var<uniform> stamp: vec4<f32>;

fn join(a: f32, b: f32) -> f32 {
    let blend = max(0.06 - abs(a - b), 0.0);
    return min(a, b) - blend * blend / 0.24;
}

fn paw(p: vec2<f32>) -> f32 {
    let m = vec2<f32>(abs(p.x), p.y);
    let fore = m - vec2<f32>(0.123, -0.254);
    let side = m - vec2<f32>(0.328, -0.083);
    let toes = min(
        length(vec2<f32>(fore.x + 0.13 * fore.y, fore.y * 0.70)) - 0.089,
        length(vec2<f32>(side.x + 0.36 * side.y, side.y * 0.73)) - 0.077
    );
    let top = length(m - vec2<f32>(0.0, 0.092)) - 0.151;
    let pad = length((m - vec2<f32>(0.139, 0.232)) * vec2<f32>(1.0, 1.15)) - 0.148;
    let base = length(m - vec2<f32>(0.0, 0.174)) - 0.128;
    return min(toes, join(join(pad, top), base));
}

// A brilliant cut with eight planar faces. The inset line is a separate
// polished gold wire running around the deep bezel.
fn octagon(p: vec2<f32>) -> f32 {
    let q = abs(p);
    return max(max(q.x, q.y), (q.x + q.y) * 0.707107);
}

// Elevation, bezel outline, stone outline and front edge. The final tier
// also has a smaller setting between each pair of cardinal stones.
fn carve(p: vec2<f32>) -> vec4<f32> {
    let oct = octagon(p);
    let body = oct * 0.75 + length(p) * 0.25;
    let claw = paw(p);
    let major = max(abs(p.x), abs(p.y));
    let minor = min(abs(p.x), abs(p.y));
    let cardinal = abs(major - 0.745) + 1.08 * minor;
    let diagonal = abs((major + minor) * 0.707107 - 0.733) + (major - minor) * 0.84;
    let diamond = min(cardinal, diagonal + 1.025 - stamp.z);
    let geometric = abs(body - 0.729);
    let bevel = clamp((0.130 - geometric) * 0.74, 0.0, 0.072);
    let wire = max(0.0, 0.033 - abs(oct - 0.547));
    let facets = 0.044 * (1.0 - oct) + 0.36 * clamp(0.515 - oct, 0.0, 0.15);
    let relief = clamp(-claw, 0.0, 0.057) * 0.96;
    let high = max(facets + wire + relief, bevel + max(0.0, 0.078 - diamond));
    let raised = min(min(claw, abs(oct - 0.547) - 0.024), geometric - 0.117);
    return vec4<f32>(high, raised, diamond, body);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let span = max(min(in.size.x, in.size.y), 1.0);
    let aa = 1.18 / span;
    let xy = (in.uv * 2.0 - vec2<f32>(1.0)) * in.size / span;
    // Swing through a shallow angle, showing the dark reverse edge, and
    // settle face-on before the last glint leaves the glass.
    let t = stamp.x;
    let yaw = 0.94 * (1.0 - smoothstep(0.0, 0.52, t)) - 0.13 *
        (smoothstep(0.31, 0.55, t) - smoothstep(0.55, 0.78, t));
    let bearing = sin(yaw);
    let p = vec2<f32>((xy.x - bearing * 0.074) / cos(yaw), xy.y + 0.035);
    let cut = carve(p);
    let wall = octagon(p + vec2<f32>(bearing * 0.21, -0.046));
    // Sample symmetrically at each pixel. Subtracting per-quad derivatives
    // makes fine diagonals look dotted under a travelling specular light.
    let dx = vec2<f32>(aa / cos(yaw), 0.0);
    let dy = vec2<f32>(0.0, aa);
    let normal = normalize(vec3<f32>(
        carve(p - dx).x - carve(p + dx).x,
        carve(p - dy).x - carve(p + dy).x,
        2.0 * aa
    ));

    let sweep = xy.x + xy.y * 0.38 + 1.55 - 3.10 * smoothstep(0.19, 0.97, t);
    let light = normalize(vec3<f32>(-0.42 + bearing, -0.72, 0.76));
    let diffuse = max(dot(normal, light), 0.0);
    let glint = pow(max(dot(normal, normalize(light + vec3<f32>(0.0, 0.0, 1.0))), 0.0), 32.0);
    let polish = (1.0 - smoothstep(0.0, 0.135, abs(sweep))) * (0.25 + 0.75 * diffuse);
    let gold = mix(vec3<f32>(0.96, 0.596, 0.192), vec3<f32>(0.76, 0.86, 0.97), stamp.z);
    let alloy = gold * (0.13 + diffuse * 0.82) + vec3<f32>(0.82 * glint + polish * 0.61);
    let enamel = mix(mix(vec3<f32>(0.005, 0.192, 0.176), vec3<f32>(0.385, 0.055, 0.012),
        stamp.y), vec3<f32>(0.076, 0.092, 0.39), stamp.z);
    let jewel = enamel * (0.17 + 1.17 * diffuse) + vec3<f32>(glint * 0.52 + polish * 0.16);
    let metal = 1.0 - smoothstep(-aa, aa, cut.y);
    let recess = 1.0 - 0.63 * (1.0 - smoothstep(0.0, aa + 0.046, abs(cut.y)));
    var paint = mix(jewel * recess, alloy, metal);
    // Four cardinal stones and a thin patinated groove in the rim.
    let groove = smoothstep(0.005, 0.005 + aa, abs(abs(cut.w - 0.729) - 0.015));
    paint *= 0.53 + 0.47 * groove;
    let setting = 1.0 - smoothstep(0.075 - aa, 0.075 + aa, cut.z);
    paint = mix(paint, jewel * 2.64 + vec3<f32>(0.33 * glint), setting);
    let front = 1.0 - smoothstep(0.85 - aa, 0.85 + aa, cut.w);
    let edge = 1.0 - smoothstep(0.84 - aa, 0.84 + aa, wall);
    let shade = 0.48 * (1.0 - smoothstep(0.76, 0.945, wall));
    let depth = mix(vec3<f32>(0.0), gold * 0.16, edge);
    return vec4<f32>(mix(depth, paint, front), max(max(front, edge), shade));
}
