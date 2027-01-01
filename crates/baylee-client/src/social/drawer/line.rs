//! A list item keeps its buttons, name, portrait and activity independently.
use super::order::{Action, Contact, Line};
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::avatar;
use crate::social::{fade, hint_bundle};
use baylee_client_kit::elide::ElideText;
use baylee_client_kit::glide::Glide;

pub(super) fn square(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    tip: &str,
    press: impl Bundle,
    ink: Color,
) -> Entity {
    let side = zpx(if touch() { 40. } else { 32. });
    let entity = commands
        .spawn((
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(zpx(8.)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, tokens::HOVER),
            children![(
                Text::new(mark.to_string()),
                icon_tf(fonts, z(14.)),
                TextColor(ink),
                Pickable::IGNORE
            )],
        ))
        .id();
    commands
        .entity(entity)
        .insert(press)
        .insert(hint_bundle(tip));
    entity
}

pub(super) fn words(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: &str,
    size: f32,
    bold: bool,
    color: Color,
) -> Entity {
    commands
        .spawn((
            Text::new(text),
            if bold {
                tf_bold(fonts, z(size))
            } else {
                tf(fonts, z(size))
            },
            TextColor(color),
            TextLayout::no_wrap(),
            Node {
                min_width: Val::ZERO,
                max_width: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

pub(super) fn dot(commands: &mut Commands, shown: Shown, shoulder: bool) -> Entity {
    let mut node = Node {
        width: zpx(10.),
        height: zpx(10.),
        flex_shrink: 0.,
        border_radius: BorderRadius::MAX,
        ..default()
    };
    if shoulder {
        node.position_type = PositionType::Absolute;
        node.bottom = zpx(1.);
        node.right = zpx(1.);
        node.width = zpx(12.);
        node.height = zpx(12.);
        node.border = UiRect::all(zpx(2.));
    }
    commands
        .spawn((
            node,
            BackgroundColor(crate::social::card::presence_ink(shown)),
            BorderColor::all(crate::social::rows::LOBBY_GROUND),
            ZIndex(2),
            Pickable::IGNORE,
        ))
        .id()
}

fn face(commands: &mut Commands, fonts: &UiFonts, c: &Contact) -> Entity {
    if let Some(person) = &c.who {
        let face = avatar::disc(commands, fonts, &person.handle, z(40.));
        if person.guest {
            commands
                .entity(face)
                .insert(crate::lobby::ranked_profile::Guest);
        }
        return face;
    }
    commands
        .spawn((
            Node {
                width: zpx(40.),
                height: zpx(40.),
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(crate::social::rows::GROUP_INK.with_alpha(0.13)),
            Pickable::IGNORE,
            children![(
                Text::new("#"),
                tf_bold(fonts, z(19.)),
                TextColor(crate::social::rows::GROUP_INK),
                Pickable::IGNORE
            )],
        ))
        .id()
}

#[derive(Component)]
pub(crate) struct Tools {
    pub(crate) key: String,
    /// The places of its tools that come and go with the pointer.
    passing: Vec<Entity>,
    badge: Entity,
    tally: Entity,
    wash: Entity,
    person: Option<String>,
    permanent: bool,
    visible: bool,
    rank: Option<crate::rank_art::RankArt>,
}

pub(super) struct Painted {
    pub(super) line: Line,
    pub(super) top: f32,
    parts: Parts,
}

enum Parts {
    Header(Entity, Entity),
    Person(Box<PersonRow>),
    Empty,
}

struct PersonRow {
    main: Entity,
    face: Entity,
    holder: Entity,
    shade: Entity,
    wash: Entity,
    count: Entity,
    dot: Entity,
    name: Entity,
    under: Entity,
    mark: Entity,
    detail: Entity,
    unread: Entity,
    badge: Entity,
    tally: Entity,
    slots: [Entity; 3],
}

impl Tools {
    /// Shows its tools as they stand before a pointer comes.
    fn place(&self, commands: &mut Commands, row: &PersonRow) {
        for slot in &row.slots {
            let hidden = !self.visible && self.passing.contains(slot);
            commands.entity(*slot).insert(if hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

fn tools(c: &Contact, row: &PersonRow) -> Tools {
    let permanent = c.status.is_none() || touch();
    Tools {
        key: c.key.clone(),
        passing: (row.slots.iter().zip(&c.actions))
            .enumerate()
            // The menu beside the way to a table stays with it.
            .filter(|(i, _)| *i == 0 || !c.actions[1].as_ref().is_some_and(stands))
            .map(|(_, (slot, _))| *slot)
            .collect(),
        wash: row.wash,
        badge: row.badge,
        tally: row.tally,
        person: c
            .who
            .as_ref()
            .filter(|p| !p.guest)
            .map(|p| p.handle.clone()),
        permanent,
        visible: permanent,
        rank: None,
    }
}

/// Whether the row offers the way to a friend's table. It is offered at rest
/// too: nobody looks for it under a pointer.
fn stands(what: &Action) -> bool {
    matches!(what.2, DrawerPress::Visit(_))
}

/// Where a count stands from the row's end: beside the rank or the menu's
/// sign, and beside the way to the table where one stands.
fn tally_at(c: &Contact) -> Val {
    if c.actions[1].as_ref().is_some_and(stands) {
        zpx(74.)
    } else {
        zpx(38.)
    }
}

fn action(commands: &mut Commands, fonts: &UiFonts, lang: Lang, what: &Action) -> Entity {
    let color = match what.2 {
        DrawerPress::Accept(_) | DrawerPress::JoinGroup(_) | DrawerPress::AnswerInvite(_, true) => {
            tokens::GAIN
        }
        DrawerPress::Decline(_)
        | DrawerPress::DeclineGroup(_)
        | DrawerPress::AnswerInvite(_, false) => tokens::DANGER,
        DrawerPress::More(_) | DrawerPress::GroupMore(_) => tokens::MUTED,
        _ => tokens::GOLD,
    };
    let button = square(
        commands,
        fonts,
        what.0,
        what.1.text(lang),
        (UiButton, what.2.clone()),
        color,
    );
    if color == tokens::GAIN || color == tokens::DANGER || stands(what) {
        let rest = color.with_alpha(0.115);
        commands.entity(button).insert((
            BackgroundColor(rest),
            Feel::tinting_to(rest, color.with_alpha(0.25)),
        ));
    }
    button
}

fn set_actions(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    row: &PersonRow,
    c: &Contact,
    old: Option<&Contact>,
) {
    if old.is_none_or(|o| o.open != c.open) {
        if let Some(press) = c.open.clone() {
            commands.entity(row.main).insert((UiButton, press));
        } else {
            commands
                .entity(row.main)
                .remove::<(UiButton, DrawerPress)>();
        }
    }
    for (i, slot) in row.slots.iter().enumerate() {
        if old.is_some_and(|o| {
            o.actions[i] == c.actions[i] && o.status.is_some() == c.status.is_some()
        }) {
            continue;
        }
        if old.is_some() {
            commands.entity(*slot).despawn_children();
        }
        let reserved = c.status.is_some() || c.actions[i].is_some() || (c.who.is_none() && i == 0);
        commands
            .entity(*slot)
            .entry::<Node>()
            .and_modify(move |mut n| {
                let display = if reserved {
                    Display::Flex
                } else {
                    Display::None
                };
                if n.display != display {
                    n.display = display;
                }
            });
        if let Some(what) = &c.actions[i] {
            let item = action(commands, fonts, lang, what);
            commands.entity(*slot).add_child(item);
        }
    }
}

fn identify(commands: &mut Commands, root: Entity, c: &Contact) {
    if let Some(p) = &c.who {
        commands.entity(root).insert(crate::social::person_link(p));
    }
    if c.actions[2].is_some() {
        commands.entity(root).insert(DrawerRowTarget(c.key.clone()));
    } else {
        commands.entity(root).remove::<DrawerRowTarget>();
    }
}

fn offline(status: Option<Shown>) -> Visibility {
    if status == Some(Shown::Offline) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// What a name is written in: those who are not there stand back.
fn ink(c: &Contact) -> Color {
    if c.who.is_none() {
        crate::social::rows::GROUP_INK
    } else if c.status == Some(Shown::Offline) {
        tokens::MUTED
    } else {
        tokens::INK
    }
}

fn shown_if(it_is: bool) -> Display {
    if it_is { Display::Flex } else { Display::None }
}

fn show(commands: &mut Commands, entity: Entity, it_is: bool) {
    commands
        .entity(entity)
        .entry::<Node>()
        .and_modify(move |mut n| n.display = shown_if(it_is));
}

#[allow(clippy::too_many_lines)]
fn person(commands: &mut Commands, fonts: &UiFonts, lang: Lang, c: &Contact) -> (Entity, Parts) {
    let portrait = face(commands, fonts, c);
    let dot = dot(commands, c.status.unwrap_or(Shown::Offline), true);
    if c.status.is_none() {
        commands.entity(dot).insert(Visibility::Hidden);
    }
    // Cover the portrait and its initials equally, even during a picture change.
    let shade = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            offline(c.status),
            ZIndex(1),
            BackgroundColor(tokens::OPAQUE.with_alpha(0.4)),
            Pickable::IGNORE,
        ))
        .id();
    let holder = commands
        .spawn((
            Node {
                width: zpx(40.),
                height: zpx(40.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[portrait, shade, dot])
        .id();
    let name = words(commands, fonts, &c.title, 14., true, ink(c));
    let detail = words(commands, fonts, &c.detail, 12., false, tokens::MUTED);
    commands.entity(name).insert(ElideText::new(&c.title));
    // A box of its own whose width the words do not change: the ellipsis is
    // measured against it.
    commands.entity(detail).insert(ElideText::new(&c.detail));
    let worded = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: Val::ZERO,
                min_width: Val::ZERO,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(detail)
        .id();
    let mark = commands
        .spawn((
            Text::new(c.mark.map_or_else(String::new, String::from)),
            icon_tf(fonts, z(10.)),
            TextColor(tokens::GOLD),
            Node {
                flex_shrink: 0.,
                display: shown_if(c.mark.is_some()),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let under = commands
        .spawn((
            Node {
                display: shown_if(!c.detail.is_empty()),
                min_width: Val::ZERO,
                align_items: AlignItems::Center,
                column_gap: zpx(5.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[mark, worded])
        .id();
    let labels = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: Val::ZERO,
                min_width: Val::ZERO,
                flex_direction: FlexDirection::Column,
                row_gap: zpx(2.),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[name, under])
        .id();
    let main = commands
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: Val::ZERO,
                height: percent(100),
                column_gap: zpx(12.),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .add_children(&[holder, labels])
        .id();
    let side = if touch() { 40. } else { 32. };
    let slots = std::array::from_fn(|_| {
        commands
            .spawn((
                Node {
                    width: zpx(side),
                    height: zpx(side),
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    });
    let strip = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: zpx(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&slots)
        .id();
    let badge = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: zpx(4.),
                width: zpx(28.),
                height: zpx(28.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let (count, unread) = crate::notices::parts::count(commands, fonts, z(1.), c.unread);
    // At the same distance from the edge in every row, beside the rank or the
    // menu's sign. A row's tools take the place of both. A finger's tools
    // always stand, so there it sits on the portrait.
    let shoulder = c.who.is_some() && touch();
    let tally = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: if shoulder { zpx(-6.) } else { Val::Auto },
                right: if shoulder { Val::Auto } else { tally_at(c) },
                top: if shoulder { zpx(-5.) } else { Val::Auto },
                ..default()
            },
            ZIndex(3),
            Pickable::IGNORE,
        ))
        .add_child(count)
        .id();
    commands.entity(count).insert(if c.unread > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let dock = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[badge, strip])
        .id();
    commands
        .entity(if shoulder { holder } else { dock })
        .add_child(tally);
    let wash = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: Val::ZERO,
                width: percent(100),
                height: percent(100),
                border_radius: BorderRadius::all(zpx(10.)),
                ..default()
            },
            BackgroundColor(tokens::INK.with_alpha(0.065)),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let row = PersonRow {
        count,
        shade,
        wash,
        main,
        face: portrait,
        holder,
        dot,
        name,
        under,
        mark,
        detail,
        unread,
        badge,
        tally,
        slots,
    };
    set_actions(commands, fonts, lang, &row, c, None);
    let tools = tools(c, &row);
    tools.place(commands, &row);
    let root = commands
        .spawn((
            Node {
                height: zpx(ROW_PITCH),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                column_gap: zpx(4.),
                padding: UiRect::horizontal(zpx(8.)),
                border_radius: BorderRadius::all(zpx(10.)),
                ..default()
            },
            tools,
            Outline::new(px(1.), px(0.), Color::NONE),
            RelativeCursorPosition::default(),
            BackgroundColor(Color::NONE),
            bevy::picking::hover::PickingInteraction::None,
        ))
        .add_children(&[wash, main, dock])
        .id();
    identify(commands, root, c);
    (root, Parts::Person(Box::new(row)))
}

fn chevron(closed: bool) -> char {
    if closed {
        glyph::CHEVRON_RIGHT
    } else {
        glyph::CHEVRON_DOWN
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    guest: bool,
    invites: bool,
    line: &Line,
    top: f32,
) -> (Entity, Painted) {
    let (root, parts) = match line {
        Line::Row(c) => person(commands, fonts, lang, c),
        Line::Empty(text) => (
            nothing_listed(
                commands,
                fonts,
                crate::social::zoom::kit(fonts),
                lang,
                guest,
                text,
                invites,
            ),
            Parts::Empty,
        ),
        Line::Heading(section, n, fold) => {
            let title = words(
                commands,
                fonts,
                section.title().text(lang),
                12.,
                true,
                tokens::GOLD,
            );
            let number = words(commands, fonts, &n.to_string(), 12., true, tokens::MUTED);
            let rule = commands
                .spawn((
                    Node {
                        flex_grow: 1.,
                        height: zpx(1.),
                        ..default()
                    },
                    BackgroundColor(tokens::BORDER.with_alpha(0.48)),
                    Pickable::IGNORE,
                ))
                .id();
            let arrow = commands
                .spawn((
                    Text::new(chevron(*fold).to_string()),
                    icon_tf(fonts, z(10.)),
                    TextColor(tokens::MUTED),
                    Pickable::IGNORE,
                ))
                .id();
            let root = commands
                .spawn((
                    UiButton,
                    DrawerPress::Fold(*section, !fold),
                    Node {
                        height: zpx(line.height()),
                        flex_shrink: 0.,
                        align_items: AlignItems::Center,
                        column_gap: zpx(8.),
                        padding: UiRect::horizontal(zpx(8.)),
                        border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Feel::tinting_to(Color::NONE, tokens::GOLD.with_alpha(0.035)),
                ))
                .add_children(&[arrow, title, rule, number])
                .id();
            (root, Parts::Header(number, arrow))
        }
    };
    (
        root,
        Painted {
            line: line.clone(),
            top,
            parts,
        },
    )
}

fn patch_person(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    lang: Lang,
    row: &mut PersonRow,
    old: &Contact,
    c: &Contact,
) {
    if old.title != c.title {
        commands
            .entity(row.name)
            .insert((Text::new(&c.title), ElideText::new(&c.title)));
    }
    if old.detail != c.detail {
        show(commands, row.under, !c.detail.is_empty());
        commands
            .entity(row.detail)
            .insert((Text::new(&c.detail), ElideText::new(&c.detail)));
    }
    if old.mark != c.mark {
        commands
            .entity(row.mark)
            .insert(Text::new(c.mark.map_or_else(String::new, String::from)));
        show(commands, row.mark, c.mark.is_some());
    }
    if !touch() && tally_at(old) != tally_at(c) {
        let right = tally_at(c);
        commands
            .entity(row.tally)
            .entry::<Node>()
            .and_modify(move |mut n| n.right = right);
    }
    if ink(old) != ink(c) {
        commands.entity(row.name).insert(TextColor(ink(c)));
    }
    if old.status != c.status {
        commands.entity(row.shade).insert(offline(c.status));
        commands.entity(row.dot).insert((
            BackgroundColor(crate::social::card::presence_ink(
                c.status.unwrap_or(Shown::Offline),
            )),
            if c.status.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ));
    }
    if old.who != c.who {
        commands.entity(row.face).try_despawn();
        row.face = face(commands, fonts, c);
        commands.entity(row.holder).add_child(row.face);
    }
    let stood = |c: &Contact| c.actions[1].as_ref().is_some_and(stands);
    if old.who != c.who || old.status.is_some() != c.status.is_some() || stood(old) != stood(c) {
        identify(commands, root, c);
        let t = tools(c, row);
        t.place(commands, row);
        commands.entity(root).insert(t);
    }
    if old.unread != c.unread {
        commands
            .entity(row.unread)
            .insert(Text::new(crate::notices::parts::count_label(c.unread)));
        commands.entity(row.count).insert(if c.unread > 0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    set_actions(commands, fonts, lang, row, c, Some(old));
}

pub(super) fn patch(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    lang: Lang,
    painted: &mut Painted,
    line: &Line,
) {
    if painted.line == *line {
        return;
    }
    match (&mut painted.parts, &painted.line, line) {
        (Parts::Person(row), Line::Row(old), Line::Row(c)) => {
            patch_person(commands, root, fonts, lang, row, old, c);
        }
        (
            Parts::Header(count, arrow),
            Line::Heading(_, before, was),
            Line::Heading(section, n, fold),
        ) => {
            if n != before {
                commands.entity(*count).insert(Text::new(n.to_string()));
            }
            if was != fold {
                commands
                    .entity(*arrow)
                    .insert(Text::new(chevron(*fold).to_string()));
                commands
                    .entity(root)
                    .insert(DrawerPress::Fold(*section, !fold));
            }
        }
        _ => {}
    }
    painted.line = line.clone();
}

pub(super) fn reveal(
    mut commands: Commands,
    ui: Res<ChatUi>,
    book: Option<Res<crate::lobby::ranked_profile::Book>>,
    mut rows: Query<(
        &RelativeCursorPosition,
        &mut Tools,
        Option<&fade::Fade>,
        &mut Outline,
    )>,
) {
    if !ui.drawer {
        return;
    }
    for (at, mut tools, entering, mut ring) in &mut rows {
        let selected = ui
            .contacts
            .cursor
            .as_ref()
            .is_some_and(|(key, _)| key == &tools.key);
        let edge = if selected {
            tokens::ACCENT
        } else {
            Color::NONE
        };
        if ring.color != edge {
            ring.color = edge;
        }
        let on = tools.permanent
            || at.cursor_over()
            || selected
            || ui.drawer_menu.as_ref() == Some(&tools.key);
        if tools.visible != on {
            tools.visible = on;
            let parts = [(tools.badge, !on), (tools.tally, !on), (tools.wash, on)];
            for (e, show) in (tools.passing.iter().map(|slot| (*slot, on))).chain(parts) {
                if entering.is_some() {
                    commands.entity(e).insert(if show {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    });
                } else {
                    fade::reveal(&mut commands, e, show);
                }
            }
        }
        if tools.permanent
            || (!tools.is_changed() && !book.as_ref().is_some_and(DetectChanges::is_changed))
        {
            continue;
        }
        let rank = book
            .as_ref()
            .zip(tools.person.as_ref())
            .and_then(|(b, h)| b.arrival_profile(h))
            .and_then(crate::lobby::ranked_profile::Profile::best_standing)
            .and_then(|s| {
                crate::lobby::ranked_profile::badge(s.rank, baylee_account::ranked::Track::Player)
            });
        if rank != tools.rank {
            tools.rank = rank;
            commands.entity(tools.badge).despawn_children();
            if let Some(rank) = rank {
                let badge = commands
                    .spawn((
                        rank,
                        Node {
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(tools.badge).add_child(badge);
            }
        }
    }
}

#[derive(Component, Default)]
pub(super) struct Shift(Glide);

pub(super) fn move_to(commands: &mut Commands, entity: Entity, from: f32, to: f32) {
    commands.queue(move |world: &mut World| {
        if let Some(mut shift) = world.get_mut::<Shift>(entity) {
            shift.0.retarget(Vec2::Y * from, Vec2::Y * to);
        }
    });
}

pub(super) fn advance(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut rows: Query<(&mut Shift, &mut UiTransform)>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (mut shift, mut transform) in &mut rows {
        if shift.0.moving() {
            shift.0.advance(0.18, time.delta_secs().min(0.033), still);
            shift.0.apply(&mut transform);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::friend_table::Visit;
    use bevy::ecs::world::CommandQueue;

    /// What of a row's tools is seen before a pointer comes to it.
    fn at_rest(visit: bool) -> [bool; 3] {
        let juniper = baylee_protocol::social::Person {
            handle: "Juniper#1000".into(),
            tag: "1000".into(),
            guest: false,
        };
        let mut c = Contact {
            key: "1000".into(),
            who: Some(juniper),
            title: "Juniper".into(),
            detail: String::new(),
            mark: None,
            status: Some(Shown::Online),
            open: None,
            actions: [
                Some(Action(
                    glyph::CHAT,
                    ChatPhrase::WhisperButton,
                    DrawerPress::Whisper("1000".into()),
                )),
                None,
                Some(Action(
                    glyph::MORE,
                    ChatPhrase::ContactOptions,
                    DrawerPress::More("1000".into()),
                )),
            ],
            unread: 0,
        };
        if visit {
            let way = Visit::watching("1000");
            c.actions[1] = Some(Action(way.icon(), way.label(), DrawerPress::Visit(way)));
        }
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        let (_, parts) = person(&mut commands, &UiFonts::default(), Lang::En, &c);
        queue.apply(&mut world);
        let Parts::Person(row) = parts else {
            panic!("a person's row");
        };
        (row.slots).map(|slot| world.get::<Visibility>(slot) != Some(&Visibility::Hidden))
    }

    #[test]
    fn the_way_to_a_friend_s_table_is_seen_without_pointing_at_the_row() {
        assert_eq!(at_rest(false), [false, false, false]);
        assert_eq!(at_rest(true), [false, true, true]);
    }
}
