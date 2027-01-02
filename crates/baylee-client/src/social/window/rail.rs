//! The rail owns two lists. Only the people and groups can scroll.
use super::super::{call, zoom::by_layout};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_protocol::social::Shown;
use head::Tab;

#[derive(Component)]
pub(super) struct Conversations;

/// The rail's width, a conversation's place in it and its portrait, from the
/// roomiest layout to the closest.
const RAIL_W: [f32; 3] = [56., 46., 36.];
const CELL_H: [f32; 3] = [52., 42., 34.];
const DISC: [f32; 3] = [40., 32., 26.];

/// How wide the rail stands beside the messages.
pub(super) fn width() -> f32 {
    by_layout(52., RAIL_W)
}

fn cell() -> f32 {
    by_layout(52., CELL_H)
}

/// The portrait in the window's head.
fn portrait() -> f32 {
    by_layout(32., [32., 28., 22.])
}

fn disc() -> f32 {
    by_layout(40., DISC)
}

/// A pointer or keyboard cursor resting on a moving target gets two
/// seconds to finish the gesture. A new item may still take a free place.
#[derive(Default)]
pub(super) struct Rest {
    last: Option<(Option<Vec2>, Option<Entity>)>,
    changed: u64,
    pub hold: bool,
}

pub(super) fn watch(
    rail: Query<&RelativeCursorPosition, With<Conversations>>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    cells: Query<&Cell>,
    mut windows: ResMut<Windows>,
) {
    let point = rail
        .iter()
        .find(|r| r.cursor_over())
        .and_then(|r| r.normalized);
    let at = focus.and_then(|f| f.get()).filter(|e| cells.contains(*e));
    let state = &mut windows.bypass_change_detection().lobby.rest;
    let now = super::super::now_ms();
    if state.last != Some((point, at)) {
        state.last = Some((point, at));
        state.changed = now;
    }
    state.hold = (point.is_some() || at.is_some()) && now.saturating_sub(state.changed) < 2000;
}

#[derive(Default)]
struct Presence {
    dots: std::collections::HashMap<ChatView, (Shown, Option<u64>)>,
}

#[test]
fn a_return_cancels_the_whole_offline_delay() {
    let tab = ChatView::Fixed(ChatTab::Global);
    let mut p = Presence::default();
    let mut show = |s, now| p.update(&tab, Some(s), now);
    assert_eq!(show(Shown::Online, 0), Some(Shown::Online));
    assert_eq!(show(Shown::Offline, 10), Some(Shown::Online));
    assert_eq!(show(Shown::Online, 7990), Some(Shown::Online));
    assert_eq!(show(Shown::Offline, 8000), Some(Shown::Online));
    assert_eq!(show(Shown::Offline, 15999), Some(Shown::Online));
    assert_eq!(show(Shown::Offline, 16000), Some(Shown::Offline));
    assert_eq!(show(Shown::Online, 16001), Some(Shown::Online));
}

impl Presence {
    fn update(&mut self, view: &ChatView, status: Option<Shown>, now: u64) -> Option<Shown> {
        let Some(status) = status else {
            self.dots.remove(view);
            return None;
        };
        let (shown, since) = self.dots.entry(view.clone()).or_insert((status, None));
        if status == Shown::Offline
            && *shown != status
            && now.saturating_sub(*since.get_or_insert(now)) < 8000
        {
            return Some(*shown);
        }
        *since = None;
        *shown = status;
        Some(status)
    }
}

#[derive(Component)]
pub(super) struct Cell {
    pub selected: bool,
    cross: Option<Entity>,
}

pub(super) fn hover(
    cells: Query<(&Cell, &RelativeCursorPosition)>,
    mut crosses: Query<(&mut Visibility, &RelativeCursorPosition)>,
) {
    for (cell, rel) in &cells {
        if let Some(id) = cell.cross
            && let Ok((mut vis, here)) = crosses.get_mut(id)
        {
            vis.set_if_neq(
                if cell.selected && (rel.cursor_over() || here.cursor_over()) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            );
        }
    }
}

pub(super) fn face(c: &mut Commands, fonts: &UiFonts, tab: &Tab, inks: &Inks, side: f32) -> Entity {
    if let Some(name) = &tab.face {
        return crate::shellkit::avatar::disc(c, fonts, name, z(side));
    }
    let (mark, ink) = head::channel(tab.view.tab(), inks);
    let bare = tab.view.tab() == ChatTab::All;
    c.spawn((
        Node {
            width: zpx(side),
            height: zpx(side),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(percent(50)),
            border: UiRect::all(zpx(1.)),
            ..default()
        },
        BackgroundColor(if bare {
            Color::NONE
        } else {
            inks.ink.with_alpha(0.08)
        }),
        BorderColor::all(if bare {
            Color::NONE
        } else {
            inks.soft.with_alpha(0.32)
        }),
        Pickable::IGNORE,
        children![(
            Text::new(mark.to_string()),
            icon_tf(fonts, z(side * 0.32)),
            TextColor(ink),
            Pickable::IGNORE
        )],
    ))
    .id()
}

#[derive(Clone)]
pub(super) struct Place<'a> {
    pub tab: &'a Tab,
    pub selected: bool,
    pub index: usize,
    pub presence: Option<Shown>,
}

pub(super) struct Mounted {
    tab: Tab,
    selected: bool,
    index: usize,
    presence: Option<Shown>,
    dot: Entity,
    count: Entity,
    badge: Entity,
    cross: Option<Entity>,
}

fn badge(n: u32) -> String {
    if n > 99 {
        String::from("99+")
    } else {
        n.to_string()
    }
}

#[allow(clippy::too_many_lines)] // Mount the fixed-size layers together.
pub(super) fn spawn(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    inks: &Inks,
    p: &Place,
) -> (Entity, Mounted) {
    let tab = p.tab;
    let across = super::super::zoom::a_sheet() && inks.hour == crate::shellkit::look::Hour::Dusk;
    let ground = if p.selected {
        inks.accent.with_alpha(0.12)
    } else {
        Color::NONE
    };
    let cell = c
        .spawn((
            UiButton,
            ChatPress::Tab(tab.view.clone()),
            RelativeCursorPosition::default(),
            Node {
                width: if across { zpx(48.) } else { percent(100) },
                height: zpx(if across { 48. } else { cell() }),
                flex_shrink: 0.,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(ground),
            Feel::new(ground),
            super::super::hint_bundle(tab.name.clone()),
        ))
        .id();
    if let Some(name) = &tab.face {
        super::super::rows::person_link(c, cell, name, false, true);
    }
    if let Some(stop) = stops::item("tab", p.index) {
        c.entity(cell).insert(stop);
    }
    let disc = face(c, fonts, tab, inks, disc());
    let dot = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: zpx(5.),
                right: zpx(6.),
                width: zpx(by_layout(11., [11., 10., 8.])),
                height: zpx(by_layout(11., [11., 10., 8.])),
                border_radius: BorderRadius::all(percent(50)),
                border: UiRect::all(zpx(2.)),
                display: show(p.presence.is_some()),
                ..default()
            },
            BorderColor::all(inks.ground),
            BackgroundColor(dot_colour(p.presence)),
            Pickable::IGNORE,
        ))
        .id();
    let count = c
        .spawn((
            Text::new(badge(tab.unread)),
            tf_bold(fonts, z(by_layout(11., [11., 10., 9.]))),
            TextColor(crate::shellkit::tokens::INK_ON_LIGHT),
            Pickable::IGNORE,
        ))
        .id();
    let pill = by_layout(head::COUNT_PILL, [head::COUNT_PILL, 16., 14.]);
    let badge = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: zpx(by_layout(3., [3., 2., 1.])),
                bottom: zpx(by_layout(2., [2., 1., 0.])),
                min_width: zpx(pill),
                height: zpx(pill),
                padding: UiRect::horizontal(zpx(by_layout(3., [3., 3., 2.]))),
                border: UiRect::all(zpx(1.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(zpx(10.)),
                display: show(tab.unread > 0),
                ..default()
            },
            BorderColor::all(inks.ground),
            BackgroundColor(crate::shellkit::tokens::GOLD),
            Pickable::IGNORE,
        ))
        .add_child(count)
        .id();
    let cross = head::cross(c, fonts, lang, &tab.view, inks);
    c.entity(cell)
        .insert(Cell {
            selected: p.selected,
            cross,
        })
        .add_children(&[disc, dot, badge]);
    if let Some(x) = cross {
        let inset = zpx(2.);
        c.entity(x)
            .insert((
                Visibility::Hidden,
                RelativeCursorPosition::default(),
                BackgroundColor(inks.ground),
                Feel::new(inks.ground),
            ))
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.position_type = PositionType::Absolute;
                n.top = inset;
                n.right = inset;
            });
        c.entity(cell).add_child(x);
    }
    (
        cell,
        Mounted {
            tab: tab.clone(),
            selected: p.selected,
            index: p.index,
            presence: p.presence,
            dot,
            count,
            badge,
            cross,
        },
    )
}

fn show(on: bool) -> Display {
    if on { Display::Flex } else { Display::None }
}

fn dot_colour(p: Option<Shown>) -> Color {
    p.map_or(Color::NONE, super::super::card::presence_ink)
}

fn patch(c: &mut Commands, id: Entity, old: &mut Mounted, p: &Place, inks: &Inks) {
    let tab = p.tab;
    if old.index != p.index
        && let Some(stop) = stops::item("tab", p.index)
    {
        c.entity(id).insert(stop);
        old.index = p.index;
    }
    if old.selected != p.selected {
        let ground = if p.selected {
            inks.accent.with_alpha(0.12)
        } else {
            Color::NONE
        };
        c.entity(id).insert((
            Cell {
                selected: p.selected,
                cross: old.cross,
            },
            BackgroundColor(ground),
            Feel::new(ground),
        ));
        old.selected = p.selected;
    }
    if old.presence != p.presence {
        c.entity(old.dot)
            .insert(BackgroundColor(dot_colour(p.presence)));
        display(c, old.dot, p.presence.is_some());
        old.presence = p.presence;
    }
    if old.tab.name != tab.name {
        c.entity(id)
            .insert(super::super::hint_bundle(tab.name.clone()));
    }
    if old.tab.unread != tab.unread {
        if !p.selected && tab.unread > old.tab.unread {
            c.entity(id).insert(super::movement::Beat::default());
        }
        c.entity(old.count).insert(Text::new(badge(tab.unread)));
        if (old.tab.unread == 0) != (tab.unread == 0) {
            display(c, old.badge, tab.unread > 0);
        }
    }
    old.tab.clone_from(tab);
}

#[allow(clippy::struct_excessive_bools)] // Independent visibility flags for the controls.
pub(super) struct Chrome {
    fixed: Entity,
    people: Entity,
    channels: keyed::List<ChatView, Mounted>,
    conversations: keyed::List<ChatView, Mounted>,
    menu: Entity,
    older: Entity,
    label: Entity,
    sub: Entity,
    lock: Entity,
    gear: Entity,
    portrait: Option<Entity>,
    heading: Entity,
    folded_count: (Entity, u32, bool),
    view: Option<ChatView>,
    title: String,
    detail: String,
    locked: bool,
    open: bool,
    filtered: bool,
    has_older: bool,
    presence: Presence,
    pub order: Vec<ChatView>,
}

#[derive(Component)]
pub(super) struct Bar(pub bool);

pub(super) fn start_menu(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    guest: bool,
    inks: &Inks,
) -> (Entity, Entity) {
    let menu = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                left: zpx(width() - 4.),
                bottom: zpx(6.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(zpx(6.)),
                border: UiRect::all(zpx(1.)),
                border_radius: BorderRadius::all(zpx(12.)),
                ..default()
            },
            BackgroundColor(inks.ground.with_alpha(1.)),
            BorderColor::all(inks.line),
            ZIndex(20),
            elevation(),
        ))
        .id();
    let button = |c: &mut Commands, label: ChatPhrase, action| {
        let b = head::text_button(c, fonts, label.text(lang), action, inks);
        let high = fpx(if super::super::zoom::a_sheet() {
            40.
        } else {
            32.
        });
        c.entity(b).entry::<Node>().and_modify(move |mut n| {
            n.min_height = high;
        });
        c.entity(menu).add_child(b);
        b
    };
    if !guest {
        button(c, ChatPhrase::FindOrAdd, ChatPress::FindPerson);
        button(c, ChatPhrase::NewGroupButton, ChatPress::NewGroup);
        button(c, ChatPhrase::FriendsTitle, ChatPress::Friends);
    }
    let talks = button(
        c,
        ChatPhrase::AllConversations,
        ChatPress::Older(OlderPress::Talks),
    );
    c.entity(talks).insert(stops::one("more"));
    let older = button(
        c,
        ChatPhrase::OlderTables,
        ChatPress::Older(OlderPress::List),
    );
    c.entity(older).insert(stops::one("older"));
    display(c, older, false);
    (menu, older)
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn mount(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    frame: Frame,
    root: Entity,
    rail: Entity,
    head: Entity,
    guest: bool,
) -> Chrome {
    let inks = frame.inks();
    let across = super::super::zoom::a_sheet() && frame == Frame::Table;
    let direction = if across {
        FlexDirection::Row
    } else {
        FlexDirection::Column
    };
    let fixed = c
        .spawn(Node {
            width: if across { Val::Auto } else { percent(100) },
            flex_direction: direction,
            flex_shrink: 0.,
            ..default()
        })
        .id();
    let rule = c
        .spawn((
            Node {
                width: zpx(if across { 1. } else { disc() * 0.8 }),
                height: zpx(if across { 32. } else { 1. }),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(inks.line),
            Pickable::IGNORE,
        ))
        .id();
    let people = c
        .spawn((
            Conversations,
            crate::hud::Scrolls,
            ScrollPosition::default(),
            RelativeCursorPosition::default(),
            Node {
                width: if across { Val::Auto } else { percent(100) },
                min_width: px(0),
                flex_grow: 1.,
                min_height: px(0),
                flex_direction: direction,
                overflow: if across {
                    Overflow::scroll_x()
                } else {
                    Overflow::scroll_y()
                },
                ..default()
            },
        ))
        .id();
    let tool = |c: &mut Commands, mark, press, phrase: ChatPhrase| {
        head::tool(
            c,
            fonts,
            &inks,
            false,
            (mark, press, phrase.text(lang).into()),
        )
    };
    let plus = tool(
        c,
        glyph::PLUS,
        ChatPress::Start,
        ChatPhrase::StartConversation,
    );
    // Commands run after the zoom scope closes. Measure here so the two
    // plus buttons share their size and baseline at every display scale.
    let step = disc() / 40.;
    let side = zpx(disc());
    c.entity(plus).entry::<Node>().and_modify(move |mut n| {
        n.width = side;
        n.height = side;
        n.border_radius = BorderRadius::MAX;
    });
    // Short tangents leave a broken rim around Start. All are inert.
    for i in 0..16_u8 {
        let angle = f32::from(i) * std::f32::consts::TAU / 16.;
        let (sin, cos) = angle.sin_cos();
        let dash = c
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: zpx((20. + sin * 18.5) * step - 2.),
                    top: zpx((20. - cos * 18.5) * step - 0.5),
                    width: zpx(4.),
                    height: zpx(1.),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(angle)),
                BackgroundColor(inks.soft.with_alpha(0.72)),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(plus).add_child(dash);
    }
    let foot = c
        .spawn(Node {
            height: super::composer::row_height(),
            width: if across { zpx(48.) } else { Val::Auto },
            justify_content: JustifyContent::Center,
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            ..default()
        })
        .add_child(plus)
        .id();
    let bar = c
        .spawn((
            Bar(across),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: zpx(if across { 32. } else { 3. }),
                height: zpx(if across { 3. } else { cell() * 32. / 52. }),
                border_radius: BorderRadius::all(zpx(2.)),
                ..default()
            },
            BackgroundColor(inks.accent),
            Pickable::IGNORE,
            ZIndex(4),
        ))
        .id();
    c.entity(rail)
        .add_children(&[fixed, rule, people, foot, bar]);
    let (menu, older) = start_menu(c, fonts, lang, guest, &inks);
    c.entity(root).add_child(menu);
    let heading = c
        .spawn((
            Node {
                width: zpx(portrait()),
                height: zpx(portrait()),
                flex_shrink: 0.,
                align_self: AlignSelf::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let folded = head::count_pill(c, fonts, 0, false, &inks);
    let offset = zpx(-4.);
    c.entity(folded)
        .insert(ZIndex(1))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.display = Display::None;
            n.position_type = PositionType::Absolute;
            n.bottom = offset;
            n.right = offset;
        });
    c.entity(heading).add_child(folded);
    let label = c
        .spawn((
            Text::default(),
            tf_bold(fonts, z(13.)),
            TextColor(inks.ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let sub = c
        .spawn((
            Text::default(),
            tf(fonts, z(10.)),
            TextColor(inks.soft),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let one_line = by_layout(0., [0., 0., 1.]) > 0.;
    let words = c
        .spawn((
            Node {
                // The lowest head has the height for one line, so what a
                // person does stands behind the name there.
                flex_direction: if one_line {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                column_gap: zpx(8.),
                align_items: if one_line {
                    AlignItems::Baseline
                } else {
                    AlignItems::Start
                },
                align_self: AlignSelf::Center,
                justify_content: if one_line {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                margin: UiRect::horizontal(zpx(8.)),
                flex_grow: 1.,
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[label, sub])
        .id();
    let lock = tool(c, glyph::LOCK, ChatPress::Lock, ChatPhrase::EncryptionTitle);
    c.entity(lock).insert(Visibility::Hidden);
    // Shown and armed once it is known whom the conversation is with.
    let [phone, camera] = [false, true].map(|film| {
        let (mark, words) = call::entry::Offer::Free.button(film);
        let press = call::entry::Ringer::Head { film };
        let button = head::tool(
            c,
            fonts,
            &inks,
            false,
            (mark, press, words.text(lang).into()),
        );
        c.entity(button)
            .insert(Visibility::Hidden)
            .entry::<Node>()
            .and_modify(|mut node| node.display = Display::None);
        if let Some(stop) = stops::item("call", usize::from(film)) {
            c.entity(button).insert(stop);
        }
        button
    });
    let search = tool(
        c,
        glyph::MAGNIFIER,
        ChatPress::Search,
        ChatPhrase::SearchHistory,
    );
    let gear = tool(c, glyph::GEAR, ChatPress::Gear, ChatPhrase::ChatOptions);
    c.entity(head)
        .add_children(&[heading, words, phone, camera, lock, search, gear]);
    if frame != Frame::Table {
        let fold = tool(
            c,
            if frame == Frame::Room {
                glyph::CHEVRON_DOWN
            } else {
                glyph::MINUS
            },
            ChatPress::Minimise,
            ChatPhrase::FoldTableChat,
        );
        if frame == Frame::Room {
            c.entity(fold).insert(stops::one("fold"));
        }
        c.entity(head).add_child(fold);
    }
    if frame != Frame::Room {
        let close = head::tool(
            c,
            fonts,
            &inks,
            false,
            (
                glyph::CLOSE,
                ChatPress::Close,
                baylee_client_core::i18n::Phrase::TransferClose
                    .text(lang)
                    .into(),
            ),
        );
        c.entity(close).insert(stops::one("close"));
        c.entity(head).add_child(close);
    }
    Chrome {
        fixed,
        people,
        channels: default(),
        conversations: default(),
        menu,
        older,
        label,
        sub,
        lock,
        gear,
        portrait: None,
        heading,
        folded_count: (folded, 0, false),
        view: None,
        title: String::new(),
        detail: String::new(),
        locked: false,
        open: false,
        filtered: false,
        has_older: false,
        presence: default(),
        order: Vec::new(),
    }
}

impl Chrome {
    pub fn waiting(&self) -> bool {
        self.presence.dots.values().any(|(_, since)| {
            since.is_some_and(|t| super::super::now_ms().saturating_sub(t) >= 8000)
        })
    }
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(super) fn paint(
        &mut self,
        c: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        inks: &Inks,
        m: &Social,
        ui: &ChatUi,
        tabs: &[Tab],
    ) {
        let shown = |tab: &Tab| {
            tab.view
                .own()
                .and_then(|v| v.partner(&m.me().tag))
                .and_then(|t| m.contacts().friend(t))
        };
        let now = super::super::now_ms();
        self.order = tabs.iter().map(|t| t.view.clone()).collect();
        let members = match &ui.view {
            ChatView::With(Conv::Group { id }) => m.contacts().group(id),
            _ => None,
        };
        self.presence.dots.retain(|v, _| {
            self.order.contains(v)
                || members.is_some_and(|group| {
                    v.own()
                        .and_then(|conv| conv.partner(&m.me().tag))
                        .is_some_and(|tag| {
                            m.contacts().is_friend(tag)
                                && group.members.iter().any(|person| person.person.tag == tag)
                        })
                })
        });
        for (fixed, parent, list) in [
            (true, self.fixed, &mut self.channels),
            (false, self.people, &mut self.conversations),
        ] {
            let places = tabs
                .iter()
                .enumerate()
                .filter(|(_, t)| t.view.own().is_none() == fixed)
                .map(|(index, tab)| {
                    (
                        tab.view.clone(),
                        Place {
                            tab,
                            selected: tab.view == ui.view,
                            index,
                            presence: self.presence.update(
                                &tab.view,
                                shown(tab).map(|f| f.presence.status),
                                now,
                            ),
                        },
                    )
                });
            keyed::sync(
                c,
                parent,
                list,
                places,
                |c, p| spawn(c, fonts, lang, inks, p),
                |c, e, r, p| patch(c, e, r, p, inks),
                |c, e, _| {
                    c.entity(e).try_despawn();
                },
            );
        }
        if self.open != (ui.chip_menu || ui.walking && ui.older.is_none()) {
            self.open = ui.chip_menu || ui.walking && ui.older.is_none();
            display(c, self.menu, self.open);
        }
        if self.has_older != m.has_older_tables() {
            self.has_older = !self.has_older;
            display(c, self.older, self.has_older);
        }
        let Some(tab) = tabs.iter().find(|t| t.view == ui.view) else {
            return;
        };
        let n = if ui.minimised { tab.unread } else { 0 };
        let (pill, old, urgent) = self.folded_count;
        if n != old || (n > 0 && tab.urgent != urgent) {
            self.folded_count = (pill, n, tab.urgent);
            display(c, pill, n > 0);
            c.queue(move |world: &mut World| {
                if let Some(&label) = world
                    .get::<Children>(pill)
                    .and_then(|children| children.first())
                {
                    world.entity_mut(label).insert(Text::new(badge(n)));
                }
            });
        }
        let locked = m
            .view_conv(&ui.view)
            .is_some_and(|id| !matches!(id, Conv::Global));
        if self.locked != locked {
            self.locked = locked;
            c.entity(self.lock).insert(if locked {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        let filter = m.prefs().filter(ui.tab());
        let filtered = filter != TabFilter::standard(ui.tab());
        let changed = self.view.as_ref() != Some(&ui.view);
        if changed || filtered != self.filtered {
            self.filtered = filtered;
            let bg = if filtered {
                inks.accent.with_alpha(0.14)
            } else {
                Color::NONE
            };
            c.entity(self.gear).insert((
                BackgroundColor(bg),
                Feel::new(bg),
                super::super::hint_bundle(
                    ChatPhrase::FilterTitle.fill(lang, &[tab_name(ui.tab(), lang)]),
                ),
            ));
        }
        if changed {
            if self.view.is_some() {
                for e in [self.label, self.sub] {
                    super::fade::words(c, e);
                }
            }
            self.view = Some(ui.view.clone());
            let disc = face(c, fonts, tab, inks, portrait());
            if let Some(old) = self.portrait.replace(disc) {
                c.entity(old).try_despawn();
            }
            c.entity(self.heading).add_child(disc);
            for e in [self.heading, self.label] {
                if let Some(name) = &tab.face {
                    rows::person_link(c, e, name, false, false);
                    c.entity(e).insert(Pickable::default());
                } else {
                    c.entity(e)
                        .remove::<(
                            crate::shellkit::avatar::PersonLink,
                            crate::lobby::ranked_profile::table::Preview,
                        )>()
                        .insert(Pickable::IGNORE);
                }
            }
        }
        let title = if tab.face.is_some() {
            rows::short_name(&tab.name)
        } else {
            tab.name.clone()
        };
        let detail = match &ui.view {
            ChatView::With(Conv::Group { id }) => {
                let (count, online) = head::group_count(m, id, |tag, state| {
                    Conv::dm(&m.me().tag, tag)
                        .and_then(|id| self.presence.update(&ChatView::With(id), Some(state), now))
                        .is_some_and(|s| s != Shown::Offline)
                });
                ChatPhrase::GroupCount.fill(lang, &[&count.to_string(), &online.to_string()])
            }
            _ if let Some(friend) = shown(tab) => super::super::drawer::place_words(
                self.presence
                    .dots
                    .get(&tab.view)
                    .map_or(friend.presence.status, |p| p.0),
                friend.presence.place.as_ref(),
                lang,
            ),
            _ if locked => ChatPhrase::EncryptionTitle.text(lang).to_owned(),
            _ if ui.tab() == ChatTab::Global => if m.online() {
                ChatPhrase::StatusOnline
            } else {
                ChatPhrase::ChatOffline
            }
            .text(lang)
            .to_owned(),
            _ => String::new(),
        };
        if title != self.title {
            c.entity(self.label).insert(Text::new(&title));
            self.title = title;
        }
        if detail != self.detail || changed {
            c.entity(self.sub).insert(Text::new(&detail));
            display(c, self.sub, !detail.is_empty());
            self.detail = detail;
        }
    }
}
