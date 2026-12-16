//! Retain tabs, scroll controls and composer while the world moves or new
//! messages arrive. The sheet has its own root, independent from terrain hits.
use baylee_client_core::social::ChatPhrase;
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    InputClass, Role, ShellMetrics, Viewport,
    controls::Kit,
    feel::Feel,
    fonts::{UiFonts, icon_tf, tf, tf_bold},
    glass::{self, Density},
    glyph, px_fixed, scale, surfaces, tokens,
};
use baylee_client_table::{
    settings::ClientSettings,
    shellkit::{focus::Stop, pointer::Clickable},
    ui_button::UiButton,
};
use baylee_client_world::WorldCamera;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::Zone;
use bevy::{
    ecs::system::SystemParam,
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    window::PrimaryWindow,
};

use super::{
    Action, Chat, Tab,
    composer::Editor,
    feed::{Feed, List},
    placement::{Frame, Grip, tab_height},
    visible,
};
use crate::{
    input::{Draft, ORDER},
    shell::frame,
};

#[derive(Component)]
pub(super) struct Root;

impl Tab {
    pub(super) fn ink(self) -> Color {
        match self {
            Self::Zone => tokens::GOLD,
            Self::Guild => tokens::GAIN,
            Self::Party => tokens::ACCENT,
            Self::Whisper => Color::srgb(0.94, 0.72, 1.0),
            Self::Log => tokens::SILVER,
        }
    }

    fn label(self, lang: Lang) -> (char, &'static str) {
        match self {
            Self::Zone => (glyph::COMPASS, Phrase::WorldChatZone.text(lang)),
            Self::Party => (glyph::FRIENDS, Phrase::WorldParty.text(lang)),
            Self::Guild => (glyph::SHIELD, Phrase::GuildChat.text(lang)),
            Self::Whisper => (glyph::CHAT, ChatPhrase::WhisperButton.text(lang)),
            Self::Log => (glyph::LOG, Phrase::WorldChatLog.text(lang)),
        }
    }
}

pub(super) fn button(action: Action) -> impl Bundle {
    let stop = match action {
        Action::Open(Tab::Zone) => "chat-zone",
        Action::Open(Tab::Party) => "chat-party",
        Action::Open(Tab::Guild) => "chat-guild",
        Action::Open(Tab::Whisper) => "chat-whisper",
        Action::Open(Tab::Log) => "chat-log",
        Action::Fold => "chat-minimize",
        Action::Write => "chat-write",
        Action::Send => "chat-send",
        Action::Latest => "chat-latest",
    };
    (UiButton, Clickable, Stop::new(ORDER.name, stop), action)
}

pub(super) fn icon(
    commands: &mut Commands,
    kit: Kit,
    parent: Entity,
    symbol: char,
    ink: Color,
) -> Entity {
    commands
        .spawn((
            Text::new(symbol.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextLayout::no_wrap(),
            TextColor(ink),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

pub(super) fn square(commands: &mut Commands, kit: Kit, parent: Entity, action: Action) -> Entity {
    commands
        .spawn((
            Role::Button,
            button(action),
            Node {
                width: kit.m.px(36.),
                height: kit.m.px(36.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, tokens::GOLD.with_alpha(0.14)),
            ChildOf(parent),
        ))
        .id()
}

fn tab_button(
    commands: &mut Commands,
    kit: Kit,
    row: Entity,
    tab: Tab,
    selected: bool,
    wide: bool,
) -> Entity {
    let m = kit.m;
    let (symbol, label) = tab.label(kit.lang());
    let ink = if selected { tab.ink() } else { tokens::MUTED };
    let base = if selected {
        ink.with_alpha(0.14)
    } else {
        Color::NONE
    };
    // Keep a full pointer target around the compact, icon-height title.
    let target = commands
        .spawn((
            Role::Tab,
            button(Action::Open(tab)),
            Node {
                height: m.px(36.),
                min_width: px_fixed(m.hit),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, tab.ink().with_alpha(0.12)),
            ChildOf(row),
        ))
        .id();
    let id = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                height: px_fixed(tab_height(m)),
                width: Val::Percent(100.),
                column_gap: m.px(6.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::MAX,
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(if selected {
                ink.with_alpha(0.46)
            } else {
                Color::NONE
            }),
            BackgroundColor(base),
            ChildOf(target),
        ))
        .id();
    if wide {
        icon(commands, kit, id, symbol, ink);
    }
    commands.spawn((
        Text::new(label),
        tf_bold(kit.fonts, m.small),
        TextColor(ink),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
        ChildOf(id),
    ));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: m.px(4.),
                top: m.px(2.),
                width: m.px(6.),
                height: m.px(6.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tab.ink()),
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(id),
        ))
        .id()
}

#[derive(Clone, Copy, PartialEq)]
struct Shape {
    owner: Option<uuid::Uuid>,
    wide: bool,
    m: ShellMetrics,
    lang: Lang,
    camera: Option<Entity>,
    tab: Tab,
    folded: bool,
    writable: bool,
    background: bool,
    zone: Option<Zone>,
    whisper: Option<uuid::Uuid>,
}

impl Shape {
    fn frame(self, commands: &mut Commands, bounds: Frame) -> Entity {
        let mut root = commands.spawn((
            Root,
            Name::new("Adventure chat"),
            GlobalZIndex(if self.background { 99 } else { 101 }),
            Role::Panel,
            bounds.node(self.m, self.folded),
            glass::ground(Density::Clear),
            frame::rim(),
            surfaces::elevation_card(),
            Pickable::default(),
        ));
        if let Some(camera) = self.camera {
            root.insert(UiTargetCamera(camera));
        }
        root.id()
    }

    fn tabs(self, commands: &mut Commands, kit: Kit, root: Entity) -> Vec<(Tab, Entity)> {
        let row = commands
            .spawn((
                Node {
                    margin: UiRect::top(kit.m.px(-5.)),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        grip(commands, kit, row, Grip::Move, glyph::BARS);
        let dots = [Tab::Zone, Tab::Party, Tab::Guild, Tab::Whisper, Tab::Log]
            .into_iter()
            .filter(|&tab| tab != Tab::Whisper || self.whisper.is_some())
            .map(|tab| {
                (
                    tab,
                    tab_button(commands, kit, row, tab, self.tab == tab, self.wide),
                )
            })
            .collect();
        let fold = square(commands, kit, row, Action::Fold);
        icon(
            commands,
            kit,
            fold,
            if self.folded {
                glyph::CHEVRON_UP
            } else {
                glyph::CHEVRON_DOWN
            },
            tokens::GOLD,
        );
        if !self.folded {
            grip(commands, kit, row, Grip::Resize, glyph::RESIZE);
        }
        dots
    }
}

fn grip(commands: &mut Commands, kit: Kit, row: Entity, role: Grip, symbol: char) {
    let id = commands
        .spawn((
            role,
            Node {
                width: kit.m.px(24.),
                height: px_fixed(tab_height(kit.m)),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::default(),
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, tokens::GOLD.with_alpha(0.18)),
            ChildOf(row),
        ))
        .id();
    icon(commands, kit, id, symbol, tokens::GOLD);
}

pub(super) struct Mounted {
    bounds: Frame,
    root: Entity,
    shape: Shape,
    dots: Vec<(Tab, Entity)>,
    unread: [bool; 5],
    feed: Feed,
    editor: Option<Editor>,
    latest: Option<Entity>,
}

impl Mounted {
    fn mount(commands: &mut Commands, kit: Kit, shape: Shape, chat: &Chat, bounds: Frame) -> Self {
        let root = shape.frame(commands, bounds);
        let dots = shape.tabs(commands, kit, root);
        let mut feed = Feed::default();
        let mut editor = None;
        if !shape.folded {
            feed.mount(commands, kit, root, chat);
            if chat.tab != Tab::Log {
                commands.spawn((
                    Node {
                        height: px_fixed(1.),
                        flex_shrink: 0.,
                        ..default()
                    },
                    frame::hairline(),
                    Pickable::IGNORE,
                    ChildOf(root),
                ));
                if chat.can_write() {
                    editor = Some(Editor::mount(commands, kit, root, chat));
                } else {
                    commands.spawn((
                        Text::new(
                            if chat.tab == Tab::Guild {
                                Phrase::GuildChatEmpty
                            } else {
                                Phrase::WorldChatPartyOnly
                            }
                            .text(kit.lang()),
                        ),
                        tf(kit.fonts, kit.m.small),
                        TextColor(tokens::MUTED),
                        Node {
                            margin: UiRect::all(kit.m.px(9.)),
                            ..default()
                        },
                        Pickable::IGNORE,
                        ChildOf(root),
                    ));
                }
            }
        }
        if shape.background {
            crate::input::read_only(commands, root);
        }
        Self {
            bounds,
            root,
            shape,
            dots,
            unread: [false; 5],
            editor,
            feed,
            latest: None,
        }
    }

    fn review(&mut self, commands: &mut Commands, kit: Kit, reviewing: bool) {
        if !reviewing {
            if let Some(button) = self.latest.take() {
                commands.entity(button).despawn();
            }
        } else if self.latest.is_none() {
            let m = kit.m;
            let bottom = if self.shape.tab == Tab::Log {
                0.
            } else {
                m.hit
            };
            let id = commands
                .spawn((
                    button(Action::Latest),
                    Node {
                        position_type: PositionType::Absolute,
                        right: m.px(11.),
                        bottom: px_fixed(bottom + m.scaled(4.)),
                        height: px_fixed(m.hit),
                        padding: UiRect::horizontal(m.px(9.)),
                        column_gap: m.px(7.),
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(m.px(4.)),
                        border: UiRect::all(px_fixed(1.)),
                        ..default()
                    },
                    frame::rim(),
                    BackgroundColor(tokens::OPAQUE),
                    Feel::new(tokens::OPAQUE),
                    ChildOf(self.root),
                ))
                .id();
            icon(commands, kit, id, glyph::CHEVRON_DOWN, tokens::GOLD);
            commands.spawn((
                Text::new(Phrase::WorldChatLatest.text(kit.lang())),
                tf_bold(kit.fonts, m.small),
                TextColor(tokens::INK),
                Pickable::IGNORE,
                ChildOf(id),
            ));
            self.latest = Some(id);
        }
    }
}

#[derive(SystemParam)]
pub(super) struct Screen<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cameras: Query<'w, 's, Entity, With<WorldCamera>>,
    ui: Res<'w, UiScale>,
    fonts: Res<'w, UiFonts>,
    input: Res<'w, InputClass>,
    settings: Res<'w, ClientSettings>,
    focus: ResMut<'w, InputFocus>,
    positions: Query<'w, 's, &'static mut ScrollPosition, With<List>>,
    sizes: Query<'w, 's, &'static ComputedNode>,
}

pub(super) fn draw(
    mut commands: Commands,
    mut screen: Screen,
    client: Option<Res<WorldClient>>,
    draft: Res<Draft>,
    mut chat: ResMut<Chat>,
    mut mounted: Local<Option<Mounted>>,
) {
    let (Some(client), Ok(window)) = (
        client.filter(|c| {
            c.phase == baylee_world_client_core::Phase::Exploring
                && !c.deck_builder
                && c.view.as_deref().is_some_and(|v| !v.battling && !v.paused)
        }),
        screen.windows.single(),
    ) else {
        if let Some(panel) = mounted.take() {
            commands.entity(panel.root).despawn();
        }
        return;
    };
    let mut viewport = Viewport::desktop(window.width(), window.height());
    viewport.input = *screen.input;
    let m = ShellMetrics::under(viewport, screen.settings.text_size, screen.ui.0);
    let bounds = chat
        .placement
        .fit(scale::space(window, Some(&screen.ui)), m);
    let shape = Shape {
        owner: chat.owner,
        wide: bounds.width >= m.scaled(if chat.whisper.is_some() { 600. } else { 474. }),
        m,
        lang: Lang::of(&screen.settings.lang),
        camera: screen.cameras.single().ok(),
        tab: chat.tab,
        folded: chat.folded,
        writable: chat.can_write(),
        background: !visible(&client, &draft)
            || (!chat.typing
                && (draft.panel != crate::input::Panel::None || client.dialogue.is_some())),
        zone: chat.zone,
        whisper: chat.whisper,
    };
    let kit = Kit {
        fonts: &screen.fonts,
        m: shape.m,
        language: shape.lang,
    };
    if mounted.as_ref().is_some_and(|p| p.shape != shape)
        && let Some(panel) = mounted.take()
    {
        commands.entity(panel.root).despawn();
    }
    let panel =
        mounted.get_or_insert_with(|| Mounted::mount(&mut commands, kit, shape, &chat, bounds));
    if panel.bounds != bounds {
        panel.bounds = bounds;
        commands
            .entity(panel.root)
            .insert(bounds.node(m, shape.folded));
    }
    if let Some(editor) = &mut panel.editor {
        if chat.typing && screen.focus.get() != Some(editor.field) {
            screen.focus.set(editor.field, FocusCause::Navigated);
        }
        editor.sync(&mut commands, kit, &chat);
    }
    let reviewing = panel.feed.sync(
        &mut commands,
        kit,
        &chat,
        &client,
        &mut screen.positions,
        &screen.sizes,
    );
    panel.review(&mut commands, kit, reviewing && !shape.background);
    if !chat.folded && !reviewing {
        chat.unread[shape.tab as usize] = false;
    }
    for &(tab, dot) in &panel.dots {
        let i = tab as usize;
        if panel.unread[i] != chat.unread[i] {
            panel.unread[i] = chat.unread[i];
            commands.entity(dot).insert(if chat.unread[i] {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}
