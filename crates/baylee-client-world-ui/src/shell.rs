//! All surfaces are native descendants of one non-pickable root. Only the
//! glass (and its controls) can intercept a terrain click.
mod widgets;

use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    InputClass, ShellMetrics, Viewport, controls::Kit, fonts::UiFonts, glyph, px_fixed, scale,
    tokens,
};
use baylee_client_table::settings::ClientSettings;
use baylee_client_world::WorldCamera;
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Appearance, Notice};
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use crate::{
    input::{Action, Draft, Panel, button},
    projection::{Prompt, notice},
};

#[derive(Component)]
pub(crate) struct Surface;

#[derive(Component)]
struct SheetScroll;

/// Snapshot revision deliberately excludes motion. A target coming into
/// reach changes the prompt, walking another centimetre does not.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Paint {
    phase: Phase,
    revision: u64,
    appearance: Appearance,
    starter: u8,
    panel: Panel,
    dialogue: Option<u16>,
    prompt: Option<Prompt>,
    message: Option<Notice>,
    music: bool,
    lang: Lang,
    camera: Option<Entity>,
    size: Vec2,
    metrics: ShellMetrics,
}

#[derive(SystemParam)]
pub(crate) struct Screen<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    roots: Query<'w, 's, Entity, With<Surface>>,
    scroll: Query<'w, 's, &'static ScrollPosition, With<SheetScroll>>,
    cameras: Query<'w, 's, Entity, With<WorldCamera>>,
    ui: Res<'w, UiScale>,
    fonts: Res<'w, UiFonts>,
    input: Res<'w, InputClass>,
    settings: Res<'w, ClientSettings>,
}

pub(crate) fn draw(
    mut commands: Commands,
    screen: Screen,
    client: Option<Res<WorldClient>>,
    draft: Res<Draft>,
    mut last: Local<Option<Paint>>,
) {
    let Some(client) = client.filter(|c| !matches!(c.phase, Phase::Off | Phase::Duel)) else {
        for entity in &screen.roots {
            commands.entity(entity).despawn();
        }
        *last = None;
        return;
    };
    let Ok(window) = screen.windows.single() else {
        return;
    };
    let mut viewport = Viewport::desktop(window.width(), window.height());
    viewport.input = *screen.input;
    let size = scale::space(window, Some(&screen.ui));
    let metrics = ShellMetrics::under(viewport, screen.settings.text_size, screen.ui.0);
    let lang = Lang::of(&screen.settings.lang);
    let prompt = if draft.panel == Panel::None && client.dialogue.is_none() {
        client.view.as_deref().and_then(Prompt::nearby)
    } else {
        None
    };
    let paint = Paint {
        phase: client.phase,
        revision: client.revision,
        appearance: client.appearance,
        starter: client.starter,
        panel: draft.panel,
        dialogue: client.dialogue,
        prompt,
        message: draft.message,
        music: screen.settings.music.gain() > 0.0,
        lang,
        camera: screen.cameras.single().ok(),
        size,
        metrics,
    };
    if *last == Some(paint) && !screen.roots.is_empty() {
        return;
    }
    let scroll = if last.is_some_and(|old| {
        old.phase == paint.phase && old.panel == paint.panel && old.dialogue == paint.dialogue
    }) {
        screen.scroll.single().cloned().unwrap_or_default()
    } else {
        default()
    };
    *last = Some(paint);
    for entity in &screen.roots {
        commands.entity(entity).despawn();
    }
    let mut root = commands.spawn((
        Surface,
        Name::new("Adventure"),
        Pickable::IGNORE,
        GlobalZIndex(100),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
    ));
    if let Some(camera) = paint.camera {
        root.insert(UiTargetCamera(camera));
    }
    let id = root.id();
    let mut ui = Canvas {
        root: id,
        cmd: &mut commands,
        kit: Kit {
            fonts: &screen.fonts,
            m: metrics,
            language: lang,
        },
        size,
        scroll,
    };
    match (client.phase, client.view.as_deref()) {
        (Phase::Editor, _) => {
            ui.editor(&client);
            ui.menu(paint.music);
        }
        (Phase::Exploring, Some(view)) => {
            ui.hud(view, draft.panel, client.dialogue, prompt);
            ui.menu(paint.music);
        }
        (Phase::Failed, _) => ui.connection(Phrase::WorldDisconnected),
        (Phase::Connecting | Phase::Exploring, _) => ui.connection(Phrase::WorldConnecting),
        (Phase::Off | Phase::Duel, _) => return,
    }
    if let Some(message) = draft
        .message
        .filter(|_| matches!(client.phase, Phase::Exploring | Phase::Editor))
    {
        ui.toast(message);
    }
}

pub(crate) struct Canvas<'a, 'w, 's> {
    pub(crate) root: Entity,
    pub(crate) cmd: &'a mut Commands<'w, 's>,
    pub(crate) kit: Kit<'a>,
    pub(crate) size: Vec2,
    scroll: ScrollPosition,
}

impl Canvas<'_, '_, '_> {
    fn menu(&mut self, music: bool) {
        let m = self.kit.m;
        let menu = self.dock(
            self.root,
            Node {
                top: m.px(16.),
                right: m.px(20.),
                ..default()
            },
        );
        let (icon, label) = if music {
            (glyph::BELL, Phrase::MusicPlaying)
        } else {
            (glyph::BELL_SLASH, Phrase::MusicSilent)
        };
        self.compact(menu, icon, self.tr(label), button("music", Action::Music));
        self.compact(
            menu,
            glyph::HOUSE,
            self.tr(Phrase::BackToLobby),
            button("exit", Action::Exit),
        );
    }
    fn connection(&mut self, description: Phrase) {
        let m = self.kit.m;
        let panel = self.glass(
            self.root,
            Node {
                flex_direction: FlexDirection::Column,
                width: m.px(410.),
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: px_fixed(m.gap),
                ..default()
            },
        );
        self.headline(panel, glyph::SUN, self.tr(Phrase::WorldTown));
        self.body(panel, self.tr(description));
        self.submit(
            panel,
            self.tr(Phrase::BackToLobby),
            button("exit", Action::Exit),
        );
    }
    fn toast(&mut self, message: Notice) {
        let m = self.kit.m;
        let slot = self.dock(
            self.root,
            Node {
                top: m.px(88.),
                width: m.px(284.),
                max_width: Val::Percent(48.),
                ..default()
            },
        );
        let (icon, color) = match message {
            Notice::Purchased
            | Notice::Completed
            | Notice::Victory
            | Notice::Invited
            | Notice::Exchanged => (glyph::CHECK, tokens::GAIN),
            _ => (glyph::INFO, tokens::GOLD),
        };
        self.icon(slot, icon, m.text, color);
        let text = self.column(slot, 0.);
        self.body(text, self.tr(notice(message)));
    }
}
