import bevy_render::{view::View, globals::Globals};

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(11) var<uniform> globals: Globals;
