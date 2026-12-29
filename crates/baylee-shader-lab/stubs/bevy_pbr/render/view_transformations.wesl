import package::render::mesh_view_bindings::view;
fn position_world_to_clip(p: vec3<f32>) -> vec4<f32> { return view.clip_from_world * vec4<f32>(p, 1.0); }
