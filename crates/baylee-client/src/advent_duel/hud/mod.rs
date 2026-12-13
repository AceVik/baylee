//! Compact festive HUD pill and Victory/Defeat celebration overlay for local
//! Advent puzzle matches on the 3D table.

use crate::hud::UiFonts;
use crate::{
    DuelPhase, DuelSet,
    advent_duel::{AdventCommand, AdventDuel, ReturnTarget},
    lobby::advent::Book,
    settings::ClientSettings,
    shellkit::{self, InputClass, controls::Kit, focus::Activated},
    ui_button::{Clicks, UiButton},
};
use baylee_client_core::Lang;
use bevy::prelude::*;

mod draw;
use crate::reward;
#[cfg(test)]
mod tests;

#[derive(Component)]
pub(super) struct PillRoot;

#[derive(Component)]
pub(super) struct OverlayRoot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(UiButton)]
pub(super) enum HudAction {
    Restart,
    ToggleHint,
    HideHints,
    Resubmit,
    Leave(ReturnTarget),
}

#[derive(Resource, Default)]
struct Drawn {
    active: bool,
    phase: Option<DuelPhase>,
    revision: u64,
    book_revision: u64,
    lang: Option<Lang>,
    size: IVec2,
    metrics: Option<shellkit::ShellMetrics>,
}

pub(crate) fn install(app: &mut App) {
    shellkit::install(app);
    app.init_resource::<Drawn>()
        .add_systems(
            PostUpdate,
            reward::reveal.before(bevy::ui::UiSystems::Prepare),
        )
        .init_resource::<AdventDuel>()
        .add_message::<AdventCommand>()
        .add_systems(
            Update,
            (handle_clicks, sync_hud)
                .chain()
                .in_set(DuelSet::Present)
                .run_if(resource_exists::<UiFonts>)
                .run_if(not(in_state(DuelPhase::Closed))),
        )
        .add_systems(OnEnter(DuelPhase::Closed), cleanup);
}

fn cleanup(
    mut commands: Commands,
    pills: Query<Entity, With<PillRoot>>,
    overlays: Query<Entity, With<OverlayRoot>>,
    mut drawn: ResMut<Drawn>,
) {
    for entity in &pills {
        commands.entity(entity).try_despawn();
    }
    for entity in &overlays {
        commands.entity(entity).try_despawn();
    }
    *drawn = Drawn::default();
}

fn handle_clicks(
    mut clicks: Clicks<HudAction>,
    mut out: MessageWriter<AdventCommand>,
    mut keys: MessageReader<Activated>,
    actions: Query<&HudAction>,
) {
    let activated = keys
        .read()
        .filter(|key| key.by_key)
        .filter_map(|key| actions.get(key.entity).ok().copied());
    for action in clicks.read().into_iter().chain(activated) {
        let cmd = match action {
            HudAction::Restart => AdventCommand::Restart,
            HudAction::ToggleHint => AdventCommand::ToggleHint,
            HudAction::HideHints => AdventCommand::HideHints,
            HudAction::Resubmit => AdventCommand::Resubmit,
            HudAction::Leave(target) => AdventCommand::Leave(target),
        };
        out.write(cmd);
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_hud(
    mut commands: Commands,
    advent_duel: Option<Res<AdventDuel>>,
    phase: Option<Res<State<DuelPhase>>>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<ClientSettings>>,
    book: Option<Res<Book>>,
    input: Option<Res<InputClass>>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    pills: Query<Entity, With<PillRoot>>,
    overlays: Query<Entity, With<OverlayRoot>>,
    mut drawn: ResMut<Drawn>,
) {
    let (Some(advent_duel), Some(phase), Some(fonts)) = (advent_duel, phase, fonts) else {
        return;
    };
    let active = advent_duel.active.as_ref();
    let current_phase = *phase.get();
    let lang = settings.as_deref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let text_size = settings.as_deref().map_or_default(|s| s.text_size);
    let (win_w, win_h) = crate::hud::scale::window_space(&windows, ui.as_deref())
        .map_or((1280.0, 720.0), |s| (s.x, s.y));
    // Measure against the real viewport. Bevy already applies the HUD's
    // scale, including the minimum canvas fit on a small landscape screen.
    let scale = ui.as_ref().map_or(1., |s| s.0.max(f32::EPSILON));
    let metrics = shellkit::ShellMetrics::under(
        shellkit::Viewport {
            width: win_w * scale,
            height: win_h * scale,
            platform: shellkit::Platform::current(),
            input: input.as_deref().copied().unwrap_or_default(),
        },
        text_size,
        scale,
    );
    #[expect(
        clippy::cast_possible_truncation,
        reason = "viewport dimensions fit comfortably inside i32"
    )]
    let size = IVec2::new(win_w.round() as i32, win_h.round() as i32);
    let book_revision = if current_phase == DuelPhase::Finished {
        book.as_deref().map_or(0, Book::presentation_revision)
    } else {
        0
    };

    let same = drawn.active == active.is_some()
        && drawn.phase == Some(current_phase)
        && drawn.revision == advent_duel.revision()
        && drawn.book_revision == book_revision
        && drawn.lang == Some(lang)
        && drawn.size == size
        && drawn.metrics == Some(metrics);
    if same {
        return;
    }

    *drawn = Drawn {
        active: active.is_some(),
        phase: Some(current_phase),
        revision: advent_duel.revision(),
        book_revision,
        lang: Some(lang),
        size,
        metrics: Some(metrics),
    };

    for entity in &pills {
        commands.entity(entity).try_despawn();
    }
    for entity in &overlays {
        commands.entity(entity).try_despawn();
    }

    let Some(puzzle) = active else {
        return;
    };

    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };

    if current_phase == DuelPhase::Finished {
        draw::spawn_finish_overlay(&mut commands, kit, puzzle, book.as_deref(), win_w, win_h);
    } else {
        draw::spawn_top_pill(&mut commands, kit, puzzle, win_w);
    }
}
