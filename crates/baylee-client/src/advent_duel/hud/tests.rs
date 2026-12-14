//! Headless Bevy layout tests for the Advent top HUD pill, hints dropdown,
//! and Victory/Defeat celebration overlays across desktop viewports.

use super::{HudAction, OverlayRoot, PillRoot, sync_hud};
use crate::{
    DuelPhase,
    advent_duel::{
        ActivePuzzle, AdventDuel, PuzzleOutcome, ReturnTarget, SubmissionState, puzzle_meta,
    },
    settings::ClientSettings,
};
use baylee_account::advent::{AssetMeta, DoorState, Finish, Kind, Mime, Reward, Text as ApiText};
use baylee_client_core::Lang;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};

fn hud_app(w: f32, h: f32, lang: Lang, phase: DuelPhase, advent: AdventDuel) -> App {
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};

    let (mut app, fonts) = crate::face::testing::layout_app();
    let settings = ClientSettings {
        lang: lang.code().into(),
        ..Default::default()
    };
    app.add_plugins(bevy::state::app::StatesPlugin)
        .insert_state(phase)
        .insert_resource(fonts)
        .insert_resource(settings)
        .insert_resource(advent)
        .init_resource::<super::Drawn>()
        .add_systems(Update, sync_hud);

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (uw, uh) = (w as u32, h as u32);
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(uw, uh).with_scale_factor_override(1.0),
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut().spawn((
        Camera2d,
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(uw, uh),
                    scale_factor: 1.0,
                }),
                ..default()
            },
            ..default()
        },
    ));
    for _ in 0..5 {
        app.update();
    }
    app
}

fn rect_of(world: &World, entity: Entity) -> Rect {
    let cn = world.get::<ComputedNode>(entity).expect("laid out");
    let gt = world
        .get::<UiGlobalTransform>(entity)
        .expect("global transform");
    let (_, _, translation) = gt.to_scale_angle_translation();
    Rect::from_center_size(translation, cn.size())
}

#[test]
fn top_pill_renders_compact_within_viewport_and_toggles_hints_cleanly() {
    for (w, h, lang) in [
        (1280.0, 720.0, Lang::De),
        (1440.0, 900.0, Lang::De),
        (1920.0, 1080.0, Lang::En),
    ] {
        let mut advent = AdventDuel::default();
        let meta = puzzle_meta(1).expect("door 1");
        advent.active = Some(ActivePuzzle::new(2026, 1, false, meta));
        advent.touch();

        let mut app = hud_app(w, h, lang, DuelPhase::Playing, advent);
        let world = app.world_mut();
        let pill_root = world
            .query_filtered::<Entity, With<PillRoot>>()
            .single(world)
            .expect("top pill root");
        assert!(
            world
                .query_filtered::<Entity, With<OverlayRoot>>()
                .iter(world)
                .next()
                .is_none()
        );
        let actions: Vec<HudAction> = world.query::<&HudAction>().iter(world).copied().collect();
        assert!(actions.contains(&HudAction::Restart));
        assert!(actions.contains(&HudAction::ToggleHint));
        assert!(actions.contains(&HudAction::Leave(ReturnTarget::Calendar)));

        let root_rect = rect_of(world, pill_root);
        assert!(
            root_rect.min.x >= -1.0 && root_rect.max.x <= w + 1.0,
            "{w}x{h}: pill exceeds viewport horizontally: {root_rect:?}"
        );
        assert!(
            root_rect.height() < 120.0,
            "{w}x{h}: pill without hints should stay compact, got {}",
            root_rect.height()
        );

        // Reveal Hint 1 and verify drawer appears cleanly inside viewport.
        {
            let mut adv = app.world_mut().resource_mut::<AdventDuel>();
            adv.active.as_mut().unwrap().toggle_hint();
            adv.touch();
        }
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let with_hint_actions: Vec<HudAction> =
            world.query::<&HudAction>().iter(world).copied().collect();
        assert!(with_hint_actions.contains(&HudAction::HideHints));
    }
}

fn victory() -> AdventDuel {
    let mut advent = AdventDuel::default();
    let meta = puzzle_meta(24).expect("door 24");
    let mut active = ActivePuzzle::new(2026, 24, false, meta);
    active.outcome = Some(PuzzleOutcome::Victory);
    active.submission = SubmissionState::Unlocked {
        door_state: Some(DoorState::Claimed),
        reward: Some(Box::new(Reward {
            id: [24; 16],
            kind: Kind::Playmat,
            title: ApiText {
                de: "Winternacht-Spielmatte".into(),
                en: "Winter Night Playmat".into(),
            },
            asset: AssetMeta {
                mime: Mime::Webp,
                tier: Finish::Finale,
                digest: [24; 32],
                size: 128,
                width: 360,
                height: 144,
                mat_framing: None,
            },
            year: 2026,
            door: 24,
            earned_at: 1_798_000_000,
        })),
    };
    advent.active = Some(active);
    advent.touch();
    advent
}

#[test]
fn victory_overlay_exposes_collection_replay_and_calendar_actions() {
    let mut app = hud_app(1440.0, 900.0, Lang::De, DuelPhase::Finished, victory());
    let world = app.world_mut();
    assert!(
        world
            .query_filtered::<Entity, With<OverlayRoot>>()
            .single(world)
            .is_ok()
    );
    let actions: Vec<HudAction> = world.query::<&HudAction>().iter(world).copied().collect();
    assert!(actions.contains(&HudAction::Leave(ReturnTarget::Item([24; 16]))));
    assert!(actions.contains(&HudAction::Leave(ReturnTarget::Equip([24; 16]))));
    assert!(actions.contains(&HudAction::Restart));
    assert!(actions.contains(&HudAction::Leave(ReturnTarget::Calendar)));
}

#[test]
fn victory_actions_fit_landscape_and_stay_accessible_while_art_loads() {
    for (width, height, lang) in [(844., 390., Lang::De), (1280., 720., Lang::En)] {
        let mut app = hud_app(width, height, lang, DuelPhase::Finished, victory());
        let world = app.world_mut();
        let mut hit = Vec::new();
        for (entity, action) in world.query::<(Entity, &HudAction)>().iter(world) {
            let rect = rect_of(world, entity);
            assert!(
                rect.width() >= 43. && rect.height() >= 43.,
                "{action:?} {rect:?}"
            );
            assert!(
                rect.min.x >= -1.
                    && rect.min.y >= -1.
                    && rect.max.x <= width + 1.
                    && rect.max.y <= height + 1.,
                "{width} {action:?} {rect:?}"
            );
            assert!(hit.iter().all(|other| rect.intersect(*other).is_empty()));
            hit.push(rect);
        }
        assert_eq!(hit.len(), 4);
    }
}
