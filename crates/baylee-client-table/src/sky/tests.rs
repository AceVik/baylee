use super::*;
use crate::feltmat::{Landscape, TableTheme};
use baylee_client_core::sky::SkyMode;
use bevy::shader::{ShaderCache, ShaderCacheSource, ShaderDefVal};

/// Composes the sky as the renderer does, with bevy's two modules in the
/// shapes it reads of them, and validates what comes out.
fn compose(themed: bool, simple: bool) -> String {
    let modules = [
        (
            "bevy_pbr/render/forward_io.wesl",
            "struct VertexOutput { @builtin(position) position: vec4<f32> }",
        ),
        (
            "bevy_pbr/render/mesh_view_bindings.wesl",
            "struct Globals { time: f32 }
struct View { main_pass_viewport: vec4<f32> }
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(11) var<uniform> globals: Globals;",
        ),
        (
            "baylee_client_table/shaders/colour.wesl",
            include_str!("../shaders/colour.wesl"),
        ),
        (
            "baylee_client_table/shaders/noise.wesl",
            include_str!("../shaders/noise.wesl"),
        ),
        (
            "baylee_client_table/shaders/sky_themes.wesl",
            include_str!("../shaders/sky_themes.wesl"),
        ),
        (
            "baylee_client_table/shaders/sky.wesl",
            include_str!("../shaders/sky.wesl"),
        ),
    ];
    let mut assets = Assets::<Shader>::default();
    let mut cache = ShaderCache::new((), |(), source, _| {
        let ShaderCacheSource::Wgsl(wgsl) = source else {
            panic!("expected composed WGSL")
        };
        crate::cardmat::testing::check_wgsl(&wgsl, "");
        Ok(wgsl.clone())
    });
    let mut sky = None;
    for (path, source) in modules {
        let shader = Shader::from_wesl(source, format!("embedded://{path}"));
        let id = assets.add(shader.clone()).id();
        cache.set_shader(id, shader);
        sky = Some(id);
    }
    let mut defs = vec![ShaderDefVal::UInt("MATERIAL_BIND_GROUP".into(), 3)];
    if themed {
        defs.push("THEMED".into());
    }
    if simple {
        defs.push("SIMPLE".into());
    }
    let sky = sky.expect("the sky is the last of them");
    (*cache.get(0, sky, &defs).expect("the sky composes")).clone()
}

#[test]
fn the_sky_compiles_for_every_table() {
    // Validated without any capability a browser may lack, and no table
    // pays for the landscapes of another.
    let skies = [(false, false), (true, false), (false, true), (true, true)]
        .map(|(themed, simple)| (themed, simple, compose(themed, simple)));
    let reads = |wgsl: &str| wgsl.matches("field").count();
    let full = reads(&skies[0].2);
    for (themed, simple, wgsl) in skies {
        assert_eq!(wgsl.contains("ranked_sky"), themed);
        if simple {
            // One deck, and no look towards the light.
            assert!(reads(&wgsl) + 5 <= full, "{} of {full}", reads(&wgsl));
        }
        // A level taken from neighbouring pixels is undefined behind a
        // branch, and a browser refuses the shader for it.
        for implicit in ["textureSample(", "dpdx", "dpdy", "fwidth"] {
            assert!(!wgsl.contains(implicit), "{implicit}");
        }
        assert!(!wgsl.contains("discard"), "early depth is what it lives by");
    }
}

/// The sparse things in both modules hash their lattice with the one integer
/// hash in `noise.wesl`, and so does the felt. The sky and the felt each
/// kept a float hash of their own, and one Windows machine drew the sky
/// and the table as squares with them (report of 28 September): a hash
/// whose float rounding a compiler may change gives a corner two values.
#[test]
fn the_sky_and_the_felt_hash_their_lattice_in_integers() {
    for (name, source) in [
        ("sky.wesl", include_str!("../shaders/sky.wesl")),
        (
            "sky_themes.wesl",
            include_str!("../shaders/sky_themes.wesl"),
        ),
        ("felt.wesl", include_str!("../shaders/felt.wesl")),
    ] {
        assert!(
            !source.contains("fn hash2") && !source.contains("fn vnoise"),
            "{name} keeps a hash of its own instead of noise.wesl's"
        );
        assert!(
            source
                .lines()
                .any(|line| line.starts_with("import baylee_client_table::shaders::noise::")),
            "{name} does not import noise.wesl's hash"
        );
    }
    let noise = include_str!("../shaders/noise.wesl");
    let start = noise.find("fn hash2").expect("noise.wesl defines hash2");
    let body = &noise[start..start + noise[start..].find("\n}").expect("hash2 ends")];
    assert!(
        body.contains("vec2<i32>(floor(p))"),
        "hash2 hashes the cell in integers"
    );
    for float_step in ["dot(", "sin(", "fract(h"] {
        assert!(
            !body.contains(float_step),
            "hash2 does float arithmetic: {float_step}"
        );
    }
}

#[test]
fn the_felt_reads_its_cubic_noise_through_bevys_wesl_resolver() {
    let felt = include_str!("../shaders/felt.wesl");
    assert!(felt.lines().any(|line| {
        line.starts_with("import baylee_client_table::shaders::noise::") && line.contains("vnoise")
    }));
    crate::cardmat::testing::check_wesl(
        &[(
            "baylee_client_table/shaders/noise.wesl",
            include_str!("../shaders/noise.wesl"),
        )],
        "baylee_client_table/shaders/noise_probe.wesl",
        "import baylee_client_table::shaders::noise::{hash_cell, vnoise};\n@fragment fn fragment() -> @location(0) vec4<f32> { return vec4<f32>(vnoise(vec2<f32>(0.25, -0.5)), hash_cell(vec2<i32>(1, 2)), 0.0, 1.0); }",
    );
}

/// Every drift of the sky is `n / HOUR` tiles a second with a whole `n`: the
/// renderer's clock starts again after an hour, and a sky that had gone a
/// part of a tile by then would jump.
#[test]
fn every_drift_closes_with_the_clock() {
    let source = include_str!("../shaders/sky.wesl");
    let mut found = 0;
    for (at, _) in source.match_indices("/ HOUR") {
        let before = source[..at].trim_end();
        if before.ends_with(')') {
            // A star's own beat, a whole number of them by `floor`.
            continue;
        }
        let number = before.rsplit(['(', ' ']).next().unwrap_or_default();
        let turns: f32 = number.parse().expect("a number over HOUR");
        assert!(turns.fract().abs() < f32::EPSILON, "{turns} turns an hour");
        found += 1;
    }
    assert!(found >= 6, "only {found} drifts were read");
    assert!((Time::<Virtual>::default().wrap_period().as_secs_f32() - 3600.0).abs() < f32::EPSILON);
}

/// A themed table is drawn by the other pipeline, and no other one is.
#[test]
fn only_a_themed_table_asks_for_the_themed_sky() {
    let key = |theme| {
        let manner = Manner::of(crate::prefs::Prefs::default().all(), None, theme, None);
        let noise = crate::tilenoise::TileNoise(Handle::default());
        SkyKey::from(&SkyMaterial::of(advent_night(), manner, &noise)).themed
    };
    assert!(!key(TableTheme::Standard));
    assert!(key(TableTheme::Advent { door: 1 }));
    assert!(key(TableTheme::Ranked { tier: 0 }));
    assert!(key(TableTheme::Adventure(Landscape::Town)));
}

/// A table with a sky over it, at an hour held by hand.
fn hung(hour: f32, reduce_motion: bool) -> App {
    let mut app = App::new();
    let mut prefs = crate::prefs::Prefs::default();
    prefs.edit().reduce_motion = reduce_motion;
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<SkyMaterial>>()
        .init_resource::<TableLight>()
        .init_resource::<crate::Duel>()
        .insert_resource(prefs)
        .insert_resource(crate::tilenoise::TileNoise(Handle::default()))
        .insert_resource(PinnedHour {
            hour: Some(hour),
            ease: true,
            pace: 0.0,
        })
        .add_systems(Update, (hang_sky, sync_sky).chain());
    app.world_mut().spawn(crate::table::TableCamera);
    app.update();
    app
}

fn drawn(app: &mut App) -> SkyMaterial {
    let mut sky = app.world_mut().query::<&MeshMaterial3d<SkyMaterial>>();
    let handle = sky.single(app.world()).expect("one sky").0.clone();
    let materials = app.world().resource::<Assets<SkyMaterial>>();
    materials.get(&handle).expect("its material").clone()
}

fn sun(app: &mut App) -> f32 {
    let mut sky = app.world_mut().query::<&Sky>();
    let sky = sky.single(app.world()).expect("one sky");
    sky.passage.shown().sun
}

/// With reduced motion the sky stands still and changes at once; without it
/// a change of setting takes its six seconds.
#[test]
fn reduced_motion_freezes_the_sky_and_switches_it_at_once() {
    for reduce in [true, false] {
        let mut app = hung(12.0, reduce);
        app.update();
        let motion = drawn(&mut app).params.shade.w;
        assert!((motion - if reduce { 0.0 } else { 1.0 }).abs() < f32::EPSILON);
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .sky = SkyMode::Night;
        app.update();
        app.update();
        let night = baylee_client_core::sky::phase(SkyMode::Night, 0.0).sun;
        let there = (sun(&mut app) - night).abs() < 1e-4;
        assert_eq!(there, reduce, "after two frames, reduced motion {reduce}");
        for _ in 0..70 {
            app.update();
        }
        assert!((sun(&mut app) - night).abs() < 1e-4, "it arrives");
    }
}

/// A sky that stands where it is wanted is not written again: a material
/// touched is a uniform uploaded.
#[test]
fn a_settled_sky_writes_nothing() {
    let mut app = hung(12.0, false);
    app.update();
    app.update();
    // The tick the assets were last touched at: `is_changed` on the world
    // itself is asked after the frame has cleared its trackers.
    let touched = |app: &App| {
        app.world()
            .resource_ref::<Assets<SkyMaterial>>()
            .last_changed()
    };
    let settled = touched(&app);
    app.update();
    assert_eq!(touched(&app), settled, "nothing moved, and it was written");
    app.insert_resource(PinnedHour {
        hour: Some(19.0),
        ease: false,
        pace: 0.0,
    });
    app.update();
    assert_ne!(
        touched(&app),
        settled,
        "and it is written when something does"
    );
}

/// The noise is painted after the sky may be hung: the sky takes the picture
/// up when it is there.
#[test]
fn the_sky_takes_up_the_noise_when_it_is_painted() {
    let mut app = hung(12.0, false);
    let mut images = Assets::<Image>::default();
    let picture = images.add(Image::default());
    app.insert_resource(images)
        .insert_resource(crate::tilenoise::TileNoise(picture.clone()));
    app.update();
    assert_eq!(drawn(&mut app).noise, picture);
}
