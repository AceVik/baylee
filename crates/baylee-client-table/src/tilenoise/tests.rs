use super::*;

#[test]
fn the_module_compiles() {
    crate::cardmat::testing::check_wesl(
        &[(
            "baylee_client_table/shaders/tile_noise.wesl",
            include_str!("../shaders/tile_noise.wesl"),
        )],
        "baylee_client_table/shaders/tile_noise_probe.wesl",
        "import baylee_client_table::shaders::tile_noise::tile_vnoise;
@group(0) @binding(0) var tile: texture_2d<f32>;
@group(0) @binding(1) var tile_sampler: sampler;
@fragment fn fragment() -> @location(0) vec4<f32> {
    return vec4<f32>(tile_vnoise(tile, tile_sampler, vec2<f32>(0.25, -0.5)));
}",
    );
}

/// The picture arrives after its last row, in a handle of its own, and
/// nothing is painted afterwards.
#[test]
fn the_picture_is_handed_over_once() {
    let mut app = App::new();
    app.init_resource::<Assets<Image>>()
        .insert_resource(TileNoise(Handle::default()))
        .insert_resource(Easel {
            texels: vec![0; (SIDE - 1) * SIDE * 4],
            rows: SIDE - 1,
        })
        .add_systems(Update, paint.run_if(resource_exists::<Easel>));
    app.update();
    let noise = app.world().resource::<TileNoise>().clone();
    assert_ne!(noise.0, Handle::default());
    assert!(!app.world().contains_resource::<Easel>());
    let image = app.world().resource::<Assets<Image>>().get(&noise.0);
    let image = image.expect("the picture is there");
    assert_eq!(image.texture_descriptor.mip_level_count, LEVELS);
    app.update();
    assert_eq!(*app.world().resource::<TileNoise>(), noise);
}
