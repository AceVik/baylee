use super::*;
use crate::rank_art::promotion::Step;
use std::collections::HashSet;

#[test]
fn every_approved_painting_has_one_portable_asset_and_cache_key() {
    let mut paths = HashSet::new();
    let mut keys = HashSet::new();
    for style in &catalog::STYLES[..usize::from(catalog::UNRANKED)] {
        for deck in [false, true] {
            for division in 0..=style.divisions {
                let art = RankArt::badge(style.english, Some(division), deck, None).unwrap();
                assert_eq!(
                    art,
                    RankArt::badge(style.slug, Some(division), deck, None).unwrap()
                );
                let path = art.path();
                assert!(paths.insert(path));
                assert!(keys.insert(art));
                let frame = if deck {
                    RankArt::deck_frame(style.english, Some(division), None)
                } else {
                    RankArt::frame(style.english, Some(division), None)
                }
                .unwrap();
                assert!(paths.insert(frame.path()));
                assert!(keys.insert(frame));
            }
        }
    }
    for place in [1, 2, 3] {
        let art = RankArt::badge("champion", None, false, Some(place)).unwrap();
        assert!(paths.insert(art.path()));
        assert!(keys.insert(art));
        for frame in [
            RankArt::frame("champion", None, Some(place)),
            RankArt::deck_frame("champion", None, Some(place)),
        ]
        .map(Option::unwrap)
        {
            assert_eq!(frame.podium, u8::try_from(place).unwrap());
            assert!(paths.insert(frame.path()));
            assert!(keys.insert(frame));
        }
        assert_eq!(
            RankArt::badge("champion", None, true, Some(place))
                .unwrap()
                .podium,
            0
        );
    }
    assert_eq!((paths.len(), keys.len()), (149, 149));
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    catalog::embed(app.world().resource());
    let server = app.world().resource::<AssetServer>();
    let source = server.get_source("embedded").unwrap();
    bevy::tasks::block_on(async {
        use bevy::asset::io::Reader as _;
        let mut bytes = Vec::new();
        for path in paths {
            let local = std::path::Path::new(path.strip_prefix("embedded://").unwrap());
            let mut reader = source.reader().read(local).await.unwrap();
            bytes.clear();
            reader.read_to_end(&mut bytes).await.unwrap();
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(
                &bytes[16..24],
                &[0, 0, 1, 128, 0, 0, 1, 128],
                "{path}: 384 × 384"
            );
        }
        // The client and the gallery both illuminate the paintings with these
        // exact bytes. A packaged client resolves this name without a filesystem.
        let mut finish = source
            .reader()
            .read(std::path::Path::new(
                "baylee_client_table/rank_art/finish.wesl",
            ))
            .await
            .unwrap();
        bytes.clear();
        finish.read_to_end(&mut bytes).await.unwrap();
        assert_eq!(
            bytes,
            include_bytes!("../../../../art/baylee/ranks/finish.wgsl").as_slice()
        );
    });
    assert!(RankArt::badge("../../other", None, false, None).is_none());
    assert_eq!(
        RankArt::frame("diamond", Some(1), Some(1)).unwrap().podium,
        0
    );
    assert_eq!(RankArt::frame("iron", Some(250), None).unwrap().division, 0);
    assert_ne!(
        RankArt::deck_frame("unranked", None, None),
        RankArt::frame("unranked", None, None)
    );
}

#[test]
fn both_directions_use_the_confirmed_rank_and_skip_incomplete_or_unranked_drops() {
    let art = |tier: &str, div, place| RankArt::badge(tier, div, false, place).unwrap();
    let step = |before, after| {
        Promotion {
            before,
            after,
            label: String::new(),
            names: Default::default(),
        }
        .step()
    };
    let gold = art("gold", Some(4), None);
    let gold_iii = art("gold", Some(3), None);
    let bronze = art("bronze", Some(1), None);
    let neutral = art("unranked", None, None);
    let champ = |place| art("champion", None, Some(place));
    assert_eq!(step(neutral, bronze), Some(Step::League));
    assert_eq!(step(bronze, gold), Some(Step::League));
    assert_eq!(step(gold, gold_iii), Some(Step::Division));
    assert_eq!(step(gold_iii, gold), Some(Step::DivisionDown));
    assert_eq!(step(gold, bronze), Some(Step::LeagueDown));
    assert_eq!(step(gold_iii, art("gold", None, None)), None);
    let deck = RankArt::badge("gold", Some(3), true, None).unwrap();
    assert_eq!(step(gold, deck), None, "different tracks");
    assert_eq!(
        step(deck, RankArt::badge("gold", Some(4), true, None).unwrap()),
        Some(Step::DivisionDown)
    );
    assert_eq!(step(gold, gold), None);
    assert_eq!(step(gold, neutral), None);
    assert_eq!(step(gold, art("master", None, None)), Some(Step::Elite));
    assert_eq!(step(champ(17), champ(4)), None);
    assert_eq!(step(champ(4), champ(3)), Some(Step::Elite));
    assert_eq!(step(champ(3), champ(2)), Some(Step::Elite));
    assert_eq!(step(champ(2), champ(1)), Some(Step::Elite));
    assert_eq!(step(champ(1), champ(2)), None);
}

#[test]
fn rank_shader_entry_points_validate_on_native_frontend() {
    let ui = "struct UiVertexOutput { @location(0) uv: vec2<f32>, @builtin(position) position: vec4<f32> }; struct Globals { time: f32 };";
    crate::cardmat::tests::check_wgsl(include_str!("../shaders/rank_glow.wesl"), ui);
    // The real WESL linker strips module prefixes. Use distinct names here for the
    // standalone gallery entry points and the portrait library's private helpers.
    let gallery = include_str!("../../../../art/baylee/ranks/finish.wgsl");
    let portrait = include_str!("portrait.wesl").replace("TAU", "PORTRAIT_TAU");
    let ui = format!("{ui}\n{gallery}\n{portrait}\n");
    crate::cardmat::tests::check_wgsl(include_str!("corona.wesl"), &ui);
    crate::cardmat::tests::check_wgsl(include_str!("surface.wesl"), &ui);
}

#[test]
fn profile_rows_share_frame_material_and_standing_idle_uploads_nothing() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Material>()
        .init_asset::<Image>()
        .init_resource::<Paints>()
        .add_systems(Update, dress);
    let gold = RankArt::frame("gold", Some(4), None).unwrap();
    let first = app.world_mut().spawn(gold).id();
    let second = app.world_mut().spawn(gold).id();
    app.update();
    let handle = |app: &App, entity| {
        app.world()
            .get::<MaterialNode<Material>>(entity)
            .unwrap()
            .0
            .id()
    };
    assert_eq!(handle(&app, first), handle(&app, second));
    app.world_mut()
        .entity_mut(first)
        .insert(RankArt::frame("gold", Some(3), None).unwrap());
    app.update();
    assert_ne!(handle(&app, first), handle(&app, second));
    assert_eq!(app.world().resource::<Assets<Material>>().len(), 2);
    let tick = app.world().read_change_tick();
    app.update();
    assert!(
        !app.world()
            .resource_ref::<Assets<Material>>()
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick())
    );
}

#[test]
fn rank_glow_shares_material_handles_and_honors_reduce_motion() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Material>()
        .init_asset::<GlowMaterial>()
        .init_asset::<Image>()
        .init_resource::<Paints>()
        .add_systems(Update, dress);
    let diamond = RankArt::badge("diamond", Some(2), false, None).unwrap();
    let a = app.world_mut().spawn(RankGlow(diamond)).id();
    let b = app.world_mut().spawn(RankGlow(diamond)).id();
    app.update();
    let ha = app
        .world()
        .get::<MaterialNode<GlowMaterial>>(a)
        .unwrap()
        .0
        .id();
    let hb = app
        .world()
        .get::<MaterialNode<GlowMaterial>>(b)
        .unwrap()
        .0
        .id();
    assert_eq!(ha, hb);
    let mat = app
        .world()
        .resource::<Assets<GlowMaterial>>()
        .get(ha)
        .unwrap();
    assert!(mat.params.timing.y > 0.5, "animated by default");
    let mut prefs = crate::prefs::Prefs::default();
    prefs.edit().reduce_motion = true;
    app.insert_resource(prefs);
    app.update();
    let mat = app
        .world()
        .resource::<Assets<GlowMaterial>>()
        .get(ha)
        .unwrap();
    assert_eq!(mat.params.timing.y, 0.0, "static when reduce_motion is on");
}
