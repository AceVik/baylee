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
    motion::Step,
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

struct TabFace {
    tab: Tab,
    face: Entity,
    symbol: Entity,
    title: Entity,
    dot: Entity,
    level: f32,
    selected: bool,
}

impl TabFace {
    fn sync(&mut self, commands: &mut Commands, active: Tab, step: Step) {
        let selected = active == self.tab;
        let ink = self.tab.ink();
        if selected != self.selected {
            self.selected = selected;
            let color = TextColor(if selected { ink } else { tokens::MUTED });
            commands.entity(self.title).insert(color);
            commands.entity(self.symbol).insert(color);
        }
        if let Some(t) = step.advance(&mut self.level, selected) {
            commands.entity(self.face).insert((
                BackgroundColor(ink.with_alpha(0.14 * t)),
                BorderColor::all(ink.with_alpha(0.46 * t)),
            ));
        }
    }

    fn resize(&self, commands: &mut Commands, wide: bool) {
        commands
            .entity(self.symbol)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.display = if wide { Display::Flex } else { Display::None };
            });
    }
}

fn tab_button(commands: &mut Commands, kit: Kit, row: Entity, tab: Tab, wide: bool) -> TabFace {
    let m = kit.m;
    let (symbol, label) = tab.label(kit.lang());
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
            BorderColor::all(Color::NONE),
            BackgroundColor(Color::NONE),
            ChildOf(target),
        ))
        .id();
    let symbol = icon(commands, kit, id, symbol, tokens::MUTED);
    let title = commands
        .spawn((
            Text::new(label),
            tf_bold(kit.fonts, m.small),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
            ChildOf(id),
        ))
        .id();
    let dot = commands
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
        .id();
    let face = TabFace {
        tab,
        face: id,
        symbol,
        title,
        dot,
        level: 0.,
        selected: false,
    };
    if !wide {
        face.resize(commands, false);
    }
    face
}

#[derive(Clone, Copy, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "what the panel was drawn from, compared whole to know when to redraw"
)]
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
    whisper: bool,
}

impl Shape {
    /// Only these fields can change without replacing the panel itself.
    fn same_frame(self, next: Self) -> bool {
        Self {
            wide: next.wide,
            tab: next.tab,
            folded: next.folded,
            writable: next.writable,
            ..self
        } == next
    }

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

    fn tabs(self, commands: &mut Commands, kit: Kit, root: Entity) -> Header {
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
        let tabs = [Tab::Zone, Tab::Party, Tab::Guild, Tab::Whisper, Tab::Log]
            .into_iter()
            .filter(|&tab| tab != Tab::Whisper || self.whisper)
            .map(|tab| tab_button(commands, kit, row, tab, self.wide))
            .collect();
        let fold = square(commands, kit, row, Action::Fold);
        let chevron = icon(
            commands,
            kit,
            fold,
            if self.folded {
                glyph::CHEVRON_UP
            } else {
                glyph::CHEVRON_DOWN
            },
            if self.folded {
                tokens::GOLD
            } else {
                tokens::SILVER
            },
        );
        Header {
            row,
            tabs,
            chevron,
            fold_level: if self.folded { 1. } else { 0. },
            resize: (!self.folded).then(|| grip(commands, kit, row, Grip::Resize, glyph::RESIZE)),
        }
    }
}

struct Header {
    row: Entity,
    tabs: Vec<TabFace>,
    chevron: Entity,
    fold_level: f32,
    resize: Option<Entity>,
}

impl Header {
    fn fold(&mut self, commands: &mut Commands, kit: Kit, folded: bool, step: Step) {
        if folded == self.resize.is_some() {
            let symbol = if let Some(grip) = self.resize.take() {
                commands.entity(grip).despawn();
                glyph::CHEVRON_UP
            } else {
                self.resize = Some(grip(commands, kit, self.row, Grip::Resize, glyph::RESIZE));
                glyph::CHEVRON_DOWN
            };
            commands
                .entity(self.chevron)
                .insert(Text::new(symbol.to_string()));
        }
        if let Some(t) = step.advance(&mut self.fold_level, folded) {
            commands
                .entity(self.chevron)
                .insert(TextColor(tokens::SILVER.mix(&tokens::GOLD, t)));
        }
    }
}

fn grip(commands: &mut Commands, kit: Kit, row: Entity, role: Grip, symbol: char) -> Entity {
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
    id
}

pub(super) struct Mounted {
    bounds: Frame,
    root: Entity,
    shape: Shape,
    header: Header,
    content: Option<Entity>,
    unread: [bool; 5],
    feed: Feed,
    editor: Option<Editor>,
    latest: Option<Entity>,
}

impl Mounted {
    fn mount(commands: &mut Commands, kit: Kit, shape: Shape, chat: &Chat, bounds: Frame) -> Self {
        let root = shape.frame(commands, bounds);
        let header = shape.tabs(commands, kit, root);
        let mut panel = Self {
            bounds,
            root,
            shape,
            header,
            content: None,
            unread: [false; 5],
            editor: None,
            feed: Feed::default(),
            latest: None,
        };
        panel.channel(commands, kit, chat);
        panel
    }

    // Replace only the transcript and its channel-specific controls. The
    // focused channel button, drag handles and all unread dots survive.
    fn channel(&mut self, commands: &mut Commands, kit: Kit, chat: &Chat) {
        if let Some(old) = self.content.take() {
            commands.entity(old).despawn();
        }
        self.feed = Feed::default();
        self.editor = None;
        if !chat.folded {
            let root = commands
                .spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: px_fixed(0.),
                        min_height: px_fixed(0.),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(self.root),
                ))
                .id();
            self.content = Some(root);
            self.feed.mount(commands, kit, root, chat);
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
                    self.editor = Some(Editor::mount(commands, kit, root, chat));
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
        if self.shape.background {
            crate::input::read_only(commands, self.root);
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
    time: Res<'w, Time>,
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
        whisper: chat.whisper.is_some(),
    };
    let kit = Kit {
        fonts: &screen.fonts,
        m: shape.m,
        language: shape.lang,
    };
    if mounted.as_ref().is_some_and(|p| !p.shape.same_frame(shape))
        && let Some(panel) = mounted.take()
    {
        commands.entity(panel.root).despawn();
    }
    let panel =
        mounted.get_or_insert_with(|| Mounted::mount(&mut commands, kit, shape, &chat, bounds));
    let before = panel.shape;
    panel.shape = shape;
    let fold_changed = before.folded != shape.folded;
    if fold_changed || before.tab != shape.tab || before.writable != shape.writable {
        panel.channel(&mut commands, kit, &chat);
    }
    let step = Step::new(screen.time.delta_secs(), client.reduce_motion);
    panel.header.fold(&mut commands, kit, shape.folded, step);
    if fold_changed || panel.bounds != bounds {
        panel.bounds = bounds;
        commands
            .entity(panel.root)
            .insert(bounds.node(m, shape.folded));
    }
    if let Some(editor) = &mut panel.editor {
        if chat.typing && screen.focus.get() != Some(editor.field) {
            screen.focus.set(editor.field, FocusCause::Navigated);
        }
        editor.sync(&mut commands, kit, &chat, step);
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
    if !chat.folded && !reviewing && chat.unread[shape.tab as usize] {
        chat.unread[shape.tab as usize] = false;
    }
    for face in &mut panel.header.tabs {
        if before.wide != shape.wide {
            face.resize(&mut commands, shape.wide);
        }
        face.sync(&mut commands, shape.tab, step);
        let i = face.tab as usize;
        if panel.unread[i] != chat.unread[i] {
            panel.unread[i] = chat.unread[i];
            commands.entity(face.dot).insert(if chat.unread[i] {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}
