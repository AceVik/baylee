//! All surfaces are native descendants of one non-pickable root. Only the
//! glass (and its controls) can intercept a terrain click.
pub(crate) mod frame;
mod widgets;

use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    InputClass, ShellMetrics, Viewport, controls::Kit, fonts::UiFonts, glyph, px_fixed, scale,
    tokens,
};
use baylee_client_table::settings::ClientSettings;
use baylee_client_world::{CharacterPortrait, SpeakerPortrait, WorldCamera};
use baylee_world_client_core::{ConnectionFailure, LogEntry, Phase, WorldClient};
use baylee_world_protocol::{Appearance, Notice};
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use crate::{
    hud::inventory::{self, Selection},
    icons::ItemArt,
    input::{Action, Draft, Panel, button},
    map::MapArt,
    projection::{Prompt, item_name, notice},
};

#[derive(Component)]
pub(crate) struct Surface;

#[derive(Component)]
struct SheetScroll;

/// Snapshot revision deliberately excludes motion. A target coming into
/// reach changes the prompt, walking another centimetre does not.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Paint {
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
    enemy: Option<u16>,
    prompt: Option<Prompt>,
    message: Option<Notice>,
    music: bool,
    lang: Lang,
    camera: Option<Entity>,
    size: Vec2,
    metrics: ShellMetrics,
    map_ready: bool,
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
        if self.menu.is_some() {
            root.insert(BackgroundColor(Color::srgba(0.012, 0.022, 0.04, 0.52)));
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
    scroll: Query<'w, 's, &'static ScrollPosition, With<SheetScroll>>,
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
        let prompt =
            if draft.menu.is_none() && draft.panel == Panel::None && client.dialogue.is_none() {
                client.view.as_deref().and_then(Prompt::nearby)
            } else {
                None
            };
        Some(Paint {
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
            enemy: self.hover.as_deref().and_then(|h| h.0),
            prompt,
            message: draft.message,
            music: draft.menu.is_none() && self.settings.music.gain() > 0.0,
            lang: Lang::of(&self.settings.lang),
            camera: self.cameras.single().ok(),
            size: scale::space(window, Some(&self.ui)),
            metrics: ShellMetrics::under(viewport, self.settings.text_size, self.ui.0),
            map_ready: client.phase == Phase::Exploring && self.map_art.is_some(),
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
    if *last == Some(paint) && !screen.roots.is_empty() {
        return;
    }
    let scroll = if last.is_some_and(|old| {
        old.phase == paint.phase
            && old.panel == paint.panel
            && old.menu == paint.menu
            && old.market == paint.market
            && old.dialogue == paint.dialogue
            && old.conversation == paint.conversation
    }) {
        screen.scroll.single().cloned().unwrap_or_default()
    } else {
        default()
    };
    *last = Some(paint);
    for entity in &screen.roots {
        commands.entity(entity).despawn();
    }
    let id = paint.spawn_surface(&mut commands);
    let mut ui = Canvas {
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
        character_portrait: screen.portrait.as_ref().map(|portrait| &portrait.0),
        speaker: screen.speaker.as_deref(),
    };
    if let Some(page) = paint.menu {
        ui.options(page, &screen.settings);
        return;
    }
    match (client.phase, client.view.as_deref()) {
        (Phase::Editor, _) => {
            ui.editor(&client);
            ui.menu(paint.music);
        }
        (Phase::Exploring, Some(view)) => {
            ui.hover_host();
            ui.hud(
                &client,
                view,
                draft.panel,
                client.dialogue,
                paint.prompt,
                paint.enemy,
            );
            if !matches!(
                draft.panel,
                Panel::Map | Panel::Inventory | Panel::Market | Panel::Growth(_)
            ) && !inventory::shopping(view, client.dialogue)
            {
                ui.menu(paint.music);
            }
        }
        (Phase::Failed, _) => ui.connection(connection_message(paint.connection_failure)),
        (Phase::Connecting | Phase::Exploring, _) => ui.connection(Phrase::WorldConnecting),
        (Phase::Off | Phase::Duel, _) => return,
    }
    if let Some(message) = draft
        .message
        .filter(|_| matches!(client.phase, Phase::Exploring | Phase::Editor))
    {
        ui.toast(message, &client);
    }
}

pub(crate) struct Canvas<'a, 'w, 's> {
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
    pub(crate) follow_up: Option<u16>,
    pub(crate) scroll: ScrollPosition,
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
            glyph::BARS,
            self.tr(Phrase::WorldMenu),
            button("menu", Action::Menu(crate::menu::Page::Home)),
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
    fn toast(&mut self, message: Notice, client: &WorldClient) {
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
            | Notice::Sold
            | Notice::PickedUp
            | Notice::Completed
            | Notice::Victory
            | Notice::Invited
            | Notice::Exchanged => (glyph::CHECK, tokens::GAIN),
            _ => (glyph::INFO, tokens::GOLD),
        };
        // The victory acknowledgement precedes the updated inventory.
        // Only show loot in the interval after that acknowledgement.
        if message == Notice::Victory
            && let Some(item) = client
                .log
                .iter()
                .rev()
                .take_while(|entry| !matches!(entry, LogEntry::Notice(_)))
                .find_map(|entry| match entry {
                    LogEntry::Loot(item) => Some(*item),
                    _ => None,
                })
        {
            self.item_art(slot, item, 52., true);
            let text = self.column(slot, 1.);
            self.bold(text, self.tr(notice(message)), color);
            let found = Phrase::WorldLogLoot.fill(self.lang(), &[self.tr(item_name(item))]);
            self.body(text, &found);
            return;
        }
        self.icon(slot, icon, m.text, color);
        let text = self.column(slot, 0.);
        self.body(text, self.tr(notice(message)));
    }
}
