//! The frame and all its controls stay put when the same matter rings again.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::{glyph, icon_tf};
use crate::notices::{Notices, Reply};
use crate::shellkit::avatar;
use baylee_client_core::{lobby::strips::ago, notices::STANDS};
use baylee_client_kit::elide::ElideText;
use bevy::ui::RelativeCursorPosition;

#[derive(Clone)]
pub(crate) struct Card {
    pub(crate) root: Entity,
    pub(crate) id: u64,
    body: Entity,
    sentence: Entity,
    title: Entity,
    disc: Entity,
    person: Option<Person>,
    count: Entity,
    pill: Entity,
    action: Option<Entity>,
    input: Option<(Entity, Entity)>,
}

#[derive(Component)]
pub(in crate::notices) struct Thread(u64);

#[derive(Component)]
pub(in crate::notices) struct Age(u64);

fn sender(machine: Option<&Social>, item: &Item<What>, lang: Lang) -> Option<Person> {
    let What::Social(toast) = &item.what else {
        return None;
    };
    let machine = machine?;
    match &item.about {
        About::FriendRequest(tag) => Some(machine.person(tag)),
        About::TableInvite(id) => machine
            .contacts()
            .invites
            .iter()
            .find(|i| i.id == *id)
            .map(|i| i.from.clone()),
        About::GroupInvite(id) => machine
            .friends()
            .group_invites
            .iter()
            .find(|i| i.group == *id)
            .map(|i| i.inviter.clone()),
        About::Chat(Conv::Dm { .. }) => {
            machine.toast_line(toast, lang).map(|(p, _)| p).or_else(|| {
                if let About::Chat(conv) = &item.about {
                    Some(machine.person(conv.partner(&machine.me().tag)?))
                } else {
                    None
                }
            })
        }
        _ => machine.toast_line(toast, lang).map(|(p, _)| p),
    }
}

fn caption(
    machine: Option<&Social>,
    item: &Item<What>,
    lang: Lang,
    who: Option<&Person>,
) -> (char, Color, String) {
    let (icon, accent, mut title) = head(machine, item, lang);
    if let Some((m, p)) = machine.zip(who) {
        let name = rows::short_name(&m.shown_name(p));
        title = if matches!(item.about, About::Chat(Conv::Group { .. })) {
            ChatPhrase::NoticeInGroup.fill(lang, &[&name, &title])
        } else {
            name
        };
    }
    (icon, accent, title)
}

/// The bell and the lane use the same plate and shoulder mark.
pub(crate) fn disc(
    commands: &mut Commands,
    kit: Kit,
    who: Option<&Person>,
    icon: char,
    accent: Color,
) -> Entity {
    let side = kit.m.px(40.);
    let holder = commands
        .spawn((
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::INK.with_alpha(0.08)),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(p) = who {
        let face = avatar::disc(commands, kit.fonts, &p.handle, 40. * kit.m.factor);
        if p.guest {
            commands
                .entity(face)
                .insert(crate::lobby::ranked_profile::Guest);
        }
        commands
            .entity(holder)
            .add_child(face)
            .insert((Pickable::default(), crate::social::person_link(p)));
    }
    let sign = commands
        .spawn((
            Text::new(icon.to_string()),
            icon_tf(
                kit.fonts,
                if who.is_some() {
                    kit.m.small * 0.68
                } else {
                    kit.m.text
                },
            ),
            TextColor(if who.is_some() { accent } else { tokens::INK }),
            Pickable::IGNORE,
        ))
        .id();
    if who.is_none() {
        commands.entity(holder).add_child(sign);
    } else {
        let mark = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: kit.m.px(-3.),
                    bottom: kit.m.px(-3.),
                    width: kit.m.px(18.),
                    height: kit.m.px(18.),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                ZIndex(2),
                BackgroundColor(kit.look().opaque),
                Pickable::IGNORE,
            ))
            .add_child(sign)
            .id();
        commands.entity(holder).add_child(mark);
    }
    holder
}

fn number_label(count: u32) -> String {
    if count > 99 {
        "99+".into()
    } else {
        count.to_string()
    }
}

fn counter(commands: &mut Commands, kit: Kit, count: u32) -> (Entity, Entity) {
    let number = commands
        .spawn((
            Text::new(number_label(count)),
            tf_bold(kit.fonts, kit.m.small * 0.86),
            TextColor(kit.look().opaque),
            Pickable::IGNORE,
        ))
        .id();
    let pill = commands
        .spawn((
            Node {
                width: kit.m.px(28.),
                height: kit.m.px(20.),
                padding: UiRect::horizontal(kit.m.px(4.)),
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            if count > 1 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            Pickable::IGNORE,
        ))
        .add_child(number)
        .id();
    (pill, number)
}

fn column(
    commands: &mut Commands,
    kit: Kit,
    item: &Item<What>,
    title: &str,
) -> (Entity, Entity, Entity, Entity) {
    let label = commands
        .spawn((
            Text::new(title),
            tf_bold(kit.fonts, kit.m.text * 0.82),
            ElideText::new(title),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let clip = commands
        .spawn((
            Node {
                min_width: Val::ZERO,
                flex_grow: 1.,
                flex_basis: Val::ZERO,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(label)
        .id();
    let (pill, number) = counter(commands, kit, item.count);
    let age = commands
        .spawn((
            Age(item.id),
            Node {
                width: kit.m.px(if kit.m.touch() { 54. } else { 48. }),
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                ..default()
            },
            Text::new(ChatPhrase::NoticeNow.text(kit.language)),
            tf(kit.fonts, kit.m.small * 0.82),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let side = kit.m.px(if kit.m.touch() { 40. } else { 24. });
    let close = commands
        .spawn((
            UiButton,
            NoticePress::Close(item.id),
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::ambience::Feel::rising_to(Color::NONE, tokens::HOVER),
            children![(
                Text::new(glyph::CLOSE.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.85),
                TextColor(tokens::MUTED),
                Pickable::IGNORE
            )],
        ))
        .id();
    let heading = commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[clip, pill, age, close])
        .id();
    (heading, label, number, pill)
}

#[allow(clippy::too_many_lines)]
pub(crate) fn draw(
    commands: &mut Commands,
    kit: Kit,
    machine: Option<&Social>,
    item: &Item<What>,
    lobby: bool,
) -> Card {
    let id = item.id;
    let person = sender(machine, item, kit.language);
    let (icon, accent, title) = caption(machine, item, kit.language, person.as_ref());
    let disc = disc(commands, kit, person.as_ref(), icon, accent);
    let (heading, title, count, pill) = column(commands, kit, item, &title);
    if let Some(who) = &person {
        commands
            .entity(title)
            .insert((Pickable::default(), crate::social::person_link(who)));
    }
    let sentence = sentence(commands, kit, machine, item);
    let message = matches!(item.about, About::Chat(_));
    let ceiling = match &item.what {
        What::Said(..) | What::Announced(..) | What::ToTheTable(_) | What::OneHost => {
            SAID_MAX_HEIGHT
        }
        _ if message => 40.,
        _ => WORDS_MAX_HEIGHT,
    };
    let body = commands
        .spawn(Node {
            width: Val::Percent(100.),
            min_width: Val::ZERO,
            height: if message {
                kit.m.px(ceiling)
            } else {
                Val::Auto
            },
            max_height: kit.m.px(ceiling),
            overflow: Overflow::clip(),
            ..default()
        })
        .add_child(sentence)
        .id();
    match &item.about {
        About::MyTable => {
            commands
                .entity(body)
                .insert(Press::Header(HeaderPress::Return));
        }
        About::Answer | About::Trouble | About::Ranked | About::Administration { .. } => {
            commands.entity(body).insert(Pickable::IGNORE);
        }
        _ => {
            commands.entity(body).insert((
                UiButton,
                NoticePress::Open(id),
                BackgroundColor(Color::NONE),
            ));
        }
    }
    let stack = commands
        .spawn((
            Node {
                min_width: Val::ZERO,
                flex_basis: Val::ZERO,
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[heading, body])
        .id();
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                column_gap: kit.m.px(12.),
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[disc, stack])
        .id();
    let root = commands
        .spawn((
            crate::shellkit::role::Role::Toast,
            RelativeCursorPosition::default(),
            Node {
                width: Val::Percent(100.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(kit.m.px(10.), kit.m.px(12.), kit.m.px(10.), kit.m.px(10.)),
                row_gap: kit.m.px(6.),
                border: UiRect::new(px_fixed(3.), px_fixed(1.), px_fixed(1.), px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(kit.look().opaque.with_alpha(0.98)),
            BorderColor {
                left: accent,
                ..BorderColor::all(tokens::BORDER)
            },
            crate::shellkit::surfaces::popover_shadow(),
            Pickable::default(),
        ))
        .add_child(row)
        .id();
    let mut action = None;
    let mut input = None;
    if let What::Social(toast) = &item.what {
        if !toast.actions.is_empty() {
            let buttons = buttons(commands, kit, id, toast);
            commands.entity(root).add_child(buttons);
        } else if lobby
            && matches!(
                item.about,
                About::Chat(Conv::Dm { .. } | Conv::Group { .. })
            )
        {
            let press = controls::button_compact_wide(
                commands,
                kit,
                None,
                ChatPhrase::ReplyButton.text(kit.language),
                Heavy::Ghost,
                Live::Yes,
                (UiButton, NoticePress::Reply(id)),
            );
            let high = kit.m.px(if kit.m.touch() { 44. } else { 32. });
            commands
                .entity(press)
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.width = Val::Percent(100.);
                    n.height = high;
                    n.min_height = high;
                });
            let send = commands
                .spawn((
                    UiButton,
                    NoticePress::Send(id),
                    Node {
                        width: high,
                        height: high,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![(
                        Text::new(glyph::SEND.to_string()),
                        icon_tf(kit.fonts, kit.m.small),
                        TextColor(tokens::GOLD),
                        Pickable::IGNORE
                    )],
                ))
                .id();
            let text = words(commands, kit, "");
            commands.entity(text).insert((
                TextLayout::no_wrap(),
                Node {
                    flex_grow: 1.,
                    min_width: Val::ZERO,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ));
            let field = commands
                .spawn((
                    Node {
                        display: Display::None,
                        height: high,
                        align_items: AlignItems::Center,
                        padding: UiRect::left(kit.m.px(8.)),
                        border_radius: BorderRadius::all(kit.m.px(8.)),
                        ..default()
                    },
                    BackgroundColor(Color::BLACK.with_alpha(0.42)),
                    Pickable::IGNORE,
                ))
                .add_children(&[text, send])
                .id();
            commands.entity(root).add_children(&[press, field]);
            action = Some(press);
            input = Some((field, text));
        }
    }
    if !item.asks {
        let thread = commands
            .spawn((
                Thread(id),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    bottom: Val::ZERO,
                    width: Val::Percent(100.),
                    height: px_fixed(2.),
                    ..default()
                },
                BackgroundColor(tokens::GOLD.with_alpha(0.75)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(thread);
    }
    Card {
        root,
        id,
        body,
        sentence,
        title,
        disc,
        person,
        count,
        pill,
        action,
        input,
    }
}

pub(crate) fn patch(
    commands: &mut Commands,
    kit: Kit,
    machine: Option<&Social>,
    card: &mut Card,
    item: &Item<What>,
) {
    let who = sender(machine, item, kit.language);
    let (icon, accent, title) = caption(machine, item, kit.language, who.as_ref());
    if who != card.person {
        let next = disc(commands, kit, who.as_ref(), icon, accent);
        let before = card.disc;
        commands.queue(move |world: &mut World| {
            if let Some(parent) = world.get::<ChildOf>(before).map(ChildOf::parent) {
                world.entity_mut(parent).insert_child(0, next);
                world.despawn(before);
            }
        });
        if let Some(person) = &who {
            commands
                .entity(card.title)
                .insert(crate::social::person_link(person));
        }
        card.disc = next;
        card.person = who;
    }
    if commands.get_entity(card.title).is_ok() {
        commands
            .entity(card.title)
            .queue(move |mut entity: EntityWorldMut| {
                if entity.get::<ElideText>().is_none_or(|t| t.full() != title) {
                    entity.insert((ElideText::new(&title), Text::new(title)));
                }
            });
    }
    commands
        .entity(card.count)
        .insert(Text::new(number_label(item.count)));
    commands
        .entity(card.pill)
        .insert((Visibility::Inherited, crate::social::BadgePulse::default()));
    let next = sentence(commands, kit, machine, item);
    commands.entity(card.body).add_child(next);
    crate::social::fade::leave(commands, card.sentence, 0.12);
    crate::social::fade::appear(commands, next, 0.12);
    card.sentence = next;
}

pub(crate) fn show_reply(commands: &mut Commands, card: &Card, reply: Option<&Reply>) {
    if let (Some(action), Some((field, text))) = (card.action, card.input) {
        let active = reply.filter(|r| r.id == card.id);
        for (e, show) in [(field, active.is_some()), (action, active.is_none())] {
            commands.entity(e).entry::<Node>().and_modify(move |mut n| {
                let display = if show { Display::Flex } else { Display::None };
                if n.display != display {
                    n.display = display;
                }
            });
        }
        if let Some(r) = active {
            let (before, after) = r.words.text().split_at(r.words.cursor());
            let words = Text::new(format!("{before}│{after}"));
            commands
                .entity(text)
                .entry::<Text>()
                .and_modify(move |mut t| {
                    t.set_if_neq(words);
                });
        }
    }
}

pub(crate) fn tick(
    notices: Res<Notices>,
    mut lines: Query<(&Thread, &mut UiTransform)>,
    mut ages: Query<(&Age, &mut Text)>,
    mut last_second: Local<i64>,
) {
    let Some(now) = &notices.drawn else { return };
    for (thread, mut transform) in &mut lines {
        if let Some(clock) = notices.clocks.iter().find(|c| c.id == thread.0) {
            let ratio = (1. - clock.elapsed / STANDS).clamp(0., 1.);
            transform.set_if_neq(UiTransform {
                scale: Vec2::new(ratio, 1.),
                translation: Val2::percent((ratio - 1.) * 50., 0.),
                ..default()
            });
        }
    }
    if ages.is_empty() || *last_second == crate::wallclock::unix() {
        return;
    }
    *last_second = crate::wallclock::unix();
    for (age, mut t) in &mut ages {
        if let Some(clock) = notices.clocks.iter().find(|c| c.id == age.0) {
            let age = if *last_second - clock.start < 60 {
                ChatPhrase::NoticeNow.text(now.lang).into()
            } else {
                ago(*last_second, clock.start, now.lang)
            };
            t.set_if_neq(Text::new(age));
        }
    }
}
