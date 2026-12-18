//! All surfaces are native descendants of one non-pickable root. Only the
//! glass (and its controls) can intercept a terrain click.
mod chrome;
pub(crate) mod frame;
pub(crate) mod motion;
mod repaint;
mod widgets;
pub(crate) mod windows;

use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    InputClass, ShellMetrics, Viewport, controls::Kit, fonts::UiFonts, scale, tokens,
};
use baylee_client_table::settings::ClientSettings;
use baylee_client_world::{CharacterPortrait, SpeakerPortrait, WorldCamera};
use baylee_world_client_core::{ConnectionFailure, Phase, WorldClient};
use baylee_world_protocol::{Appearance, Notice};
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use crate::{
    hud::inventory::Selection,
    icons::ItemArt,
    input::{Draft, Panel},
    map::MapArt,
};

#[derive(Component)]
pub(crate) struct Surface;

#[derive(Component)]
struct SheetScroll;

/// Motion alone does not require rebuilding the field controls.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Paint {
    plan: Option<crate::hud::growth::Plan>,
    tracker_folded: bool,
    menu: Option<crate::menu::Page>,
    switches: [bool; 4],
    phase: Phase,
    connection_failure: Option<ConnectionFailure>,
    revision: u64,
    appearance: Appearance,
    face_group: Option<baylee_world_client_core::FaceGroup>,
    starter: u8,
    panel: Panel,
    player_reach: Option<crate::hud::social::Reach>,
    selection: Selection,
    market: crate::hud::market::MarketDraft,
    dialogue: Option<u16>,
    conversation: u64,
    quest_detail: Option<(u64, u16)>,
    enemy: Option<u16>,
    message: Option<Notice>,
    music: bool,
    lang: Lang,
    camera: Option<Entity>,
    size: Vec2,
    metrics: ShellMetrics,
    map_ready: bool,
    waypoint_hint: Option<Phrase>,
    portrait: Option<AssetId<Image>>,
    speaker: Option<AssetId<Image>>,
}

impl Paint {
    fn spawn_surface(&self, commands: &mut Commands) -> Entity {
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
        if self.menu.is_some() && self.phase != Phase::Exploring {
            root.insert(BackgroundColor(tokens::SCRIM));
        }
        if let Some(camera) = self.camera {
            root.insert(UiTargetCamera(camera));
        }
        root.id()
    }
}

#[derive(SystemParam)]
pub(crate) struct Screen<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    roots: Query<'w, 's, Entity, With<Surface>>,
    layers: Query<'w, 's, (Entity, &'static repaint::Layer)>,
    scroll: Query<'w, 's, &'static ScrollPosition, With<SheetScroll>>,
    tracker: Query<'w, 's, (&'static crate::map::Tracker, &'static ScrollPosition)>,
    cameras: Query<'w, 's, Entity, With<WorldCamera>>,
    ui: Res<'w, UiScale>,
    fonts: Res<'w, UiFonts>,
    input: Res<'w, InputClass>,
    settings: Res<'w, ClientSettings>,
    map_art: Option<Res<'w, MapArt>>,
    art: Res<'w, ItemArt>,
    portrait: Option<Res<'w, CharacterPortrait>>,
    speaker: Option<Res<'w, SpeakerPortrait>>,
    hover: Option<Res<'w, baylee_client_world::EnemyHover>>,
}

impl Screen<'_, '_> {
    fn paint(&self, client: &WorldClient, draft: &Draft) -> Option<Paint> {
        let window = self.windows.single().ok()?;
        let mut viewport = Viewport::desktop(window.width(), window.height());
        viewport.input = *self.input;
        Some(Paint {
            plan: draft.plan,
            tracker_folded: draft.tracker_folded,
            menu: draft.menu,
            switches: [
                self.settings.audio.muted,
                self.settings.audio.mute_in_background,
                self.settings.audio.lower_music,
                self.settings.adventure.shadows,
            ],
            phase: client.phase,
            connection_failure: client.connection_failure,
            revision: if draft.menu.is_some() {
                0
            } else {
                client.revision
            },
            // Sliders update their own readouts. Rebuilding the sheet for a
            // drag would despawn its pointer target after the first step.
            appearance: Appearance {
                age: 0,
                height: 0,
                fullness: 0,
                sculpt: [0; 12],
                ..client.appearance
            },
            face_group: client.face_editor.map(|editor| editor.group),
            starter: client.starter,
            panel: draft.panel,
            player_reach: crate::hud::social::Reach::for_panel(client, draft.panel),
            selection: draft.selection,
            market: draft.market,
            dialogue: client.dialogue,
            conversation: client.conversation,
            quest_detail: draft.quest_detail,
            enemy: self.hover.as_deref().and_then(|h| h.0),
            message: draft.message,
            music: self.settings.music.gain() > 0.0,
            lang: Lang::of(&self.settings.lang),
            camera: self.cameras.single().ok(),
            size: scale::space(window, Some(&self.ui)),
            metrics: ShellMetrics::under(viewport, self.settings.text_size, self.ui.0),
            map_ready: client.phase == Phase::Exploring && self.map_art.is_some(),
            waypoint_hint: client
                .view
                .as_deref()
                .filter(|_| draft.panel == Panel::Map)
                .map(crate::map::waypoint_hint),
            portrait: self.portrait.as_ref().map(|portrait| portrait.0.id()),
            speaker: self.speaker.as_ref().map(|portrait| portrait.image.id()),
        })
    }
}

fn connection_message(failure: Option<ConnectionFailure>) -> Phrase {
    match failure {
        Some(ConnectionFailure::Unauthorized) => Phrase::AdventureUnauthorized,
        Some(ConnectionFailure::Forbidden) => Phrase::AdventureForbidden,
        Some(ConnectionFailure::Incompatible) => Phrase::AdventureIncompatible,
        Some(ConnectionFailure::Busy) => Phrase::AdventureBusy,
        Some(ConnectionFailure::Unavailable) => Phrase::AdventureOffline,
        None => Phrase::WorldDisconnected,
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "the whole shell drawn in one pass, top to bottom"
)]
pub(crate) fn draw(
    mut commands: Commands,
    screen: Screen,
    client: Option<Res<WorldClient>>,
    draft: Res<Draft>,
    mut last: Local<Option<Paint>>,
) {
    let Some(client) =
        client.filter(|c| !c.deck_builder && !matches!(c.phase, Phase::Off | Phase::Duel))
    else {
        for entity in &screen.roots {
            commands.entity(entity).despawn();
        }
        *last = None;
        return;
    };
    let Some(paint) = screen.paint(&client, &draft) else {
        return;
    };
    let root = screen.roots.single().ok();
    if *last == Some(paint) && root.is_some() {
        return;
    }
    let repaint = root.and_then(|_| last.and_then(|old| paint.partial(old)));
    let scroll = if last.is_some_and(|old| {
        old.phase == paint.phase
            && old.panel == paint.panel
            && old.plan.is_some() == paint.plan.is_some()
            && old.menu == paint.menu
            && old.market == paint.market
            && old.selection.barter == paint.selection.barter
            && old.dialogue == paint.dialogue
            && old.conversation == paint.conversation
    }) {
        screen.scroll.single().cloned().unwrap_or_default()
    } else {
        default()
    };
    *last = Some(paint);
    let id = if let (Some(layer), Some(root)) = (repaint, root) {
        for (entity, existing) in &screen.layers {
            if *existing >= layer {
                commands.entity(entity).despawn();
            }
        }
        root
    } else {
        for entity in &screen.roots {
            commands.entity(entity).despawn();
        }
        paint.spawn_surface(&mut commands)
    };
    let mut ui = Canvas {
        plan: paint.plan,
        music: paint.music,
        tracker_folded: paint.tracker_folded,
        tracker_scroll: screen
            .tracker
            .single()
            .ok()
            .filter(|(tracker, _)| {
                client
                    .view
                    .as_ref()
                    .and_then(|view| view.quest.as_ref())
                    .is_some_and(|quest| quest.id == tracker.0)
            })
            .map_or_else(Default::default, |(_, pos)| pos.clone()),
        guild_info: client.guild.as_ref(),
        guild_confirm: draft.guild_confirm,
        root: id,
        cmd: &mut commands,
        kit: Kit {
            fonts: &screen.fonts,
            m: paint.metrics,
            language: paint.lang,
        },
        size: paint.size,
        selection: paint.selection,
        market_draft: paint.market,
        market_view: client.market.as_ref(),
        scroll,
        map_art: screen.map_art.as_deref(),
        art: &screen.art,
        greeting: client.greeting.as_ref(),
        follow_up: client.follow_up,
        quest_detail: draft.quest_detail,
        character_portrait: screen.portrait.as_ref().map(|portrait| &portrait.0),
        speaker: screen.speaker.as_deref(),
    };
    if let Some(page) = paint.menu {
        if let (Phase::Exploring, Some(view)) = (client.phase, client.view.as_deref()) {
            ui.backdrop(view, true);
        }
        ui.options(page, &screen.settings);
        return;
    }
    if repaint.is_none() {
        match (client.phase, client.view.as_deref()) {
            (Phase::Editor, _) => {
                ui.editor(&client);
                ui.menu(paint.music);
            }
            (Phase::Exploring, Some(view)) => {
                ui.hover_host();
                ui.hud(&client, view, draft.panel, client.dialogue);
            }
            (Phase::Failed, _) => ui.connection(connection_message(paint.connection_failure)),
            (Phase::Connecting | Phase::Exploring, _) => ui.connection(Phrase::WorldConnecting),
            (Phase::Off | Phase::Duel, _) => return,
        }
    }
    ui.layers(&client, &paint, repaint);
}

pub(crate) struct Canvas<'a, 'w, 's> {
    pub(crate) plan: Option<crate::hud::growth::Plan>,
    pub(crate) guild_info: Option<&'a baylee_world_protocol::GuildView>,
    pub(crate) guild_confirm: Option<uuid::Uuid>,
    pub(crate) root: Entity,
    pub(crate) cmd: &'a mut Commands<'w, 's>,
    pub(crate) kit: Kit<'a>,
    pub(crate) size: Vec2,
    pub(crate) selection: Selection,
    pub(crate) market_draft: crate::hud::market::MarketDraft,
    pub(crate) market_view: Option<&'a baylee_world_protocol::MarketView>,
    pub(crate) map_art: Option<&'a MapArt>,
    pub(crate) character_portrait: Option<&'a Handle<Image>>,
    pub(crate) speaker: Option<&'a SpeakerPortrait>,
    pub(crate) art: &'a ItemArt,
    pub(crate) greeting: Option<&'a baylee_world_protocol::Words>,
    pub(crate) quest_detail: Option<(u64, u16)>,
    pub(crate) follow_up: Option<u16>,
    pub(crate) scroll: ScrollPosition,
    pub(crate) music: bool,
    pub(crate) tracker_folded: bool,
    pub(crate) tracker_scroll: ScrollPosition,
}
