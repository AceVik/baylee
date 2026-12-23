// A picture as a drawing in brown ink: the paper under it stays the light,
// and the picture's dark parts are the ink. It fills the node's oval.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_sampler: sampler;

// The ink where the picture is darkest and where it is lightest, in linear
// light, and how much of it lies on the paper there.
const DARK: vec3<f32> = vec3<f32>(0.0143, 0.0060, 0.0018);
const PALE: vec3<f32> = vec3<f32>(0.2270, 0.1070, 0.0270);
const MOST: f32 = 0.94;
const LEAST: f32 = 0.10;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let off = length(in.uv * 2.0 - 1.0);
    let edge = 1.0 - smoothstep(1.0 - 2.0 * fwidth(off), 1.0, off);
    // The picture is square and covers the oval from its middle.
    let share = in.size / max(in.size.x, in.size.y);
    let at = 0.5 + (in.uv - 0.5) * share;
    let seen = textureSampleLevel(picture, picture_sampler, at, 0.0);
    let bright = dot(seen.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    // As the eye takes the steps of grey, not as light adds up.
    let tone = sqrt(bright);
    let ink = mix(DARK, PALE, tone);
    let much = mix(MOST, LEAST, smoothstep(0.05, 0.95, tone));
    // Towards the rim the drawing thins out, as a vignette does.
    let rim = 1.0 - 0.35 * smoothstep(0.7, 1.0, off);
    return vec4<f32>(ink, much * seen.a * edge * rim);
}
