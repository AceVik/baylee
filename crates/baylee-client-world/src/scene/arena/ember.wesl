import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{view, globals},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> running: u32;

struct Brand {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec3<f32>,
    @location(1) ink: vec4<f32>,
}

@vertex
fn vertex(input: Vertex) -> Brand {
    let v = decompress_vertex(input, input.instance_index);
    let model = get_world_from_local(input.instance_index);
    let t = globals.time * f32(running);
    let p = v.position;
    // Keep roots locked to the inscription. Curl each heated rib between
    // its anchors as a gust races up the cage.
    let twist = 0.045 * smoothstep(0.08,0.6,p.y) * sin(7.5*p.y - 5.2*t);
    let displaced = p + vec3(-p.z,0.,p.x)*twist;
    var out: Brand;
    out.clip = view.clip_from_world * (model * vec4(displaced,1.));
    out.local = p;
    out.ink = v.color;
    return out;
}

@fragment
fn fragment(input: Brand) -> @location(0) vec4<f32> {
    let t = globals.time * f32(running);
    let p = input.local;
    let angle = atan2(p.z,p.x);
    // Two hot fronts chase around the engraving and climb the ribs.
    let flare = smoothstep(0.61,1.,cos(2.*angle + 4.7*p.y - 4.1*t));
    let flicker = sin(angle*13. + p.y*7. - 6.5*t) * sin(5.*angle + 3.9*t);
    let heat = 2.15 + 2.7*flare + 0.56*flicker;
    let fire = input.ink.rgb + vec3(0.,0.105,0.012)*flare;
    return vec4(fire*heat,input.ink.a);
}
