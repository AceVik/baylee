import bevy_pbr::render::{
    mesh_functions::{get_world_from_local, mesh_position_local_to_world, mesh_normal_local_to_world},
    view_transformations::position_world_to_clip,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex, VertexOutput, decompress_vertex};

@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
@else
import bevy_pbr::render::mesh_view_bindings::globals;

// Bevy's prepass has a compact view group. Binding 11 only exists in the
// forward pass. Both clocks reference the exact same Globals buffer.
@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> shadow_clock: Globals;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wind: vec4<f32>;

// Bend is the authored travel in metres. Every attachment inherits its
// parent's travel. World-space gusts continue across mesh boundaries.
fn sway(p: vec3<f32>, bend: f32, t: f32) -> vec3<f32> {
    let long_wave = sin(1.1 * t + 0.27 * p.x + 0.18 * p.z);
    let wave = sin(2.7 * t + 0.5 * p.z);
    let gust = 0.55 + 0.3 * long_wave + 0.15 * wave;
    let rustle = sin(5.3 * t + 3.3 * p.x + 2.4 * p.y - p.z);
    let delta = vec3(gust - 0.34, 0.1 * wave + 0.09 * rustle, 0.23 * long_wave + 0.1 * rustle);
    return p + delta * bend * wind.x;
}

@vertex
fn vertex(input: Vertex) -> VertexOutput {
    let plant = decompress_vertex(input, input.instance_index);
    let model = get_world_from_local(input.instance_index);
    let world = mesh_position_local_to_world(model, vec4(plant.position, 1.0));
    @if(PREPASS_PIPELINE)
    let time = shadow_clock.time;
    @else
    let time = globals.time;

    var out: VertexOutput;
    out.world_position = vec4(sway(world.xyz, plant.color.a, time), 1.0);
    out.position = position_world_to_clip(out.world_position.xyz);
    out.uv = plant.uv;
    out.color = vec4(plant.color.rgb, 1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = input.instance_index;
    @if(!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    out.world_normal = mesh_normal_local_to_world(plant.normal, input.instance_index);
    @if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION) {
        out.unclipped_depth = out.position.z;
        out.position.z = min(out.position.z, 1.0);
    }
    @if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS)
    out.previous_world_position = vec4(sway(world.xyz, plant.color.a, time - shadow_clock.delta_time), 1.0);
    return out;
}
