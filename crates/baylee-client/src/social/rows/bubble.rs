//! A message keeps the same root and content while its delivery changes.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::social::{menu::RowPress, window::ChatPress};
use crate::ui_button::UiButton;
use bevy::ui::RelativeCursorPosition;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::social) struct Grouping {
    pub joined: bool,
    pub next: bool,
    pub tag: bool,
}

#[derive(Component)]
pub(in crate::social) struct Actions(Entity);

pub(in crate::social) fn hover(
    rows: Query<(Entity, &Actions, &RelativeCursorPosition)>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    mut actions: Query<&mut Visibility>,
) {
    for (row, buttons, rel) in &rows {
        if let Ok(mut visible) = actions.get_mut(buttons.0) {
            let on = rel.cursor_over() || focus.as_ref().and_then(|f| f.get()) == Some(row);
            visible.set_if_neq(if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

pub(in crate::social) struct Bubble {
    strip: Entity,
    header: Entity,
    picture: Option<Entity>,
    tag: Option<Entity>,
    surface: Entity,
    mark: Option<Entity>,
    sign: Option<Entity>,
    answers: Option<Entity>,
    question: Option<Asked>,
    mine: bool,
    group: Grouping,
    status: Option<(ChatPhrase, Vec<String>)>,
}

fn radius(g: Grouping, mine: bool) -> BorderRadius {
    let outer = zpx(12.);
    let top = if g.joined { zpx(4.) } else { outer };
    let bottom = if g.next { zpx(4.) } else { outer };
    if mine {
        BorderRadius::new(outer, top, bottom, outer)
    } else {
        BorderRadius::new(top, outer, outer, bottom)
    }
}

fn edge(l: &ChatLine) -> Color {
    if l.state == LineState::Failed {
        palette::DANGER
    } else if l.mentions_me {
        palette::CANDLE
    } else {
        Color::NONE
    }
}

impl Bubble {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::social) fn refresh(
        &mut self,
        c: &mut Commands,
        row: Entity,
        fonts: &UiFonts,
        lang: Lang,
        m: &Social,
        l: &ChatLine,
        inks: &Inks,
        style: RowStyle,
        swatch: Option<Color>,
        g: Grouping,
    ) {
        c.entity(self.strip).try_despawn();
        if let Some(old) = self.answers {
            c.entity(old).try_despawn();
        }
        c.entity(row).remove::<Actions>();
        *self = mount(
            c,
            row,
            fonts,
            lang,
            m,
            &l.key.conv,
            l,
            inks,
            style,
            swatch,
            g,
        );
    }
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)] // One diff per independent part of the row.
    pub(in crate::social) fn patch(
        &mut self,
        c: &mut Commands,
        row: Entity,
        fonts: &UiFonts,
        lang: Lang,
        m: &Social,
        l: &ChatLine,
        inks: &Inks,
        style: RowStyle,
        g: Grouping,
    ) {
        if self.group != g {
            if self.group.tag != g.tag
                && let Some(tag) = self.tag
            {
                c.entity(tag).entry::<Node>().and_modify(move |mut n| {
                    n.display = if g.tag { Display::Flex } else { Display::None };
                });
            }
            if self.group.joined != g.joined {
                c.entity(self.header)
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.display = if g.joined {
                            Display::None
                        } else {
                            Display::Flex
                        }
                    });
                if let Some(pic) = self.picture {
                    c.entity(pic).insert(if g.joined {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    });
                }
                let gap = zpx(if g.joined || style.room.tight() {
                    2.
                } else {
                    12.
                });
                c.entity(row)
                    .entry::<Node>()
                    .and_modify(move |mut n| n.margin.top = gap);
            }
            let corners = radius(g, self.mine);
            c.entity(self.surface)
                .entry::<Node>()
                .and_modify(move |mut n| n.border_radius = corners);
            self.group = g;
        }
        let question = asked(m, &l.key.conv, l, lang);
        if question != self.question {
            if let Some(old) = self.answers.take() {
                c.entity(old).try_despawn();
            }
            if let Some(ask) = question.clone() {
                let bar = answers(c, fonts, lang, l, inks, style, ask);
                c.entity(row).add_child(bar);
                self.answers = Some(bar);
            }
            self.question = question;
        }
        if self.mine {
            let status = m.line_status(l);
            if Some(&status) != self.status.as_ref() {
                c.entity(self.surface).insert(BorderColor::all(edge(l)));
                let (mark, colour) = match l.state {
                    LineState::Pending
                        if matches!(
                            status.0,
                            ChatPhrase::ChatAwaitKeys | ChatPhrase::ChatVerifyKeys
                        ) =>
                    {
                        (glyph::LOCK, palette::CANDLE)
                    }
                    LineState::Pending => (glyph::CLOCK, inks.soft),
                    LineState::Final => (glyph::CHECK, TEAM_INK),
                    LineState::Failed => ('!', palette::DANGER),
                };
                let font = if l.state == LineState::Failed {
                    tf_bold(fonts, z(11.))
                } else {
                    icon_tf(fonts, z(9.))
                };
                let id = *self.mark.get_or_insert_with(|| {
                    let id = c
                        .spawn(Node {
                            width: zpx(14.),
                            height: zpx(14.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            align_self: AlignSelf::FlexEnd,
                            flex_shrink: 0.,
                            ..default()
                        })
                        .id();
                    c.entity(self.surface).add_child(id);
                    id
                });
                c.entity(id).insert(crate::social::hint_bundle(notice_text(
                    status.0, &status.1, lang,
                )));
                let sign = c
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            ..default()
                        },
                        Text::new(mark.to_string()),
                        font,
                        TextColor(colour),
                        Pickable::IGNORE,
                    ))
                    .id();
                if let Some(old) = self.sign.replace(sign) {
                    use crate::social::window::fade::Fade;
                    c.entity(old).insert(Fade::leave(0.12));
                    c.entity(sign).insert(Fade::enter(0.12));
                }
                c.entity(id).add_child(sign);
                self.status = Some(status);
            }
        }
    }
}

fn action(
    c: &mut Commands,
    fonts: &UiFonts,
    inks: &Inks,
    icon: char,
    press: impl Bundle,
) -> Entity {
    c.spawn((
        UiButton,
        press,
        Node {
            width: zpx(24.),
            height: zpx(24.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(zpx(6.)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        crate::ambience::Feel::tinting_to(Color::NONE, inks.accent.with_alpha(0.18)),
        children![(
            Text::new(icon.to_string()),
            icon_tf(fonts, z(11.)),
            TextColor(inks.soft),
            Pickable::IGNORE
        )],
    ))
    .id()
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(in crate::social) fn spawn_row(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    m: &Social,
    conv: &ConvId,
    l: &ChatLine,
    inks: &Inks,
    style: RowStyle,
    swatch: Option<Color>,
    g: Grouping,
) -> (Entity, Bubble) {
    let tight = style.room.tight();
    let row = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                margin: UiRect::top(zpx(if tight || g.joined { 2. } else { 12. })),
                ..default()
            },
            ChatRow { key: l.key.clone() },
            crate::ui_button::OwnTouch,
            RelativeCursorPosition::default(),
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ))
        .id();
    (
        row,
        mount(c, row, fonts, lang, m, conv, l, inks, style, swatch, g),
    )
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn mount(
    c: &mut Commands,
    row: Entity,
    fonts: &UiFonts,
    lang: Lang,
    m: &Social,
    conv: &ConvId,
    l: &ChatLine,
    inks: &Inks,
    style: RowStyle,
    swatch: Option<Color>,
    g: Grouping,
) -> Bubble {
    let tight = style.room.tight();
    let mine = !l.hidden && matches!(l.kind, LineKind::Message { mine: true, .. });
    let strip = c
        .spawn((
            Node {
                flex_direction: if mine {
                    FlexDirection::RowReverse
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                column_gap: zpx(8.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(row).add_child(strip);
    let header = c
        .spawn((
            Node {
                display: if g.joined || tight {
                    Display::None
                } else {
                    Display::Flex
                },
                column_gap: zpx(6.),
                align_items: AlignItems::Center,
                justify_content: if mine {
                    JustifyContent::End
                } else {
                    JustifyContent::Start
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut picture = None;
    let mut number = None;
    if !tight
        && !l.hidden
        && let LineKind::Message { from, .. } = &l.kind
    {
        let handle = &from.handle;
        let mut name = short_name(&m.shown_name(from));
        if from.guest && !mine {
            name = ChatPhrase::GuestNamed.fill(lang, &[&name]);
        }
        let sender = c
            .spawn((
                Text::new(name),
                tf_bold(fonts, z(inks.pt * 0.92)),
                TextColor(sender_colour(&from.tag, mine, swatch, inks)),
                TextLayout::no_wrap(),
                Node {
                    min_width: px(0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        c.entity(header).add_child(sender);
        {
            let tag = c
                .spawn((
                    Node {
                        display: if g.tag { Display::Flex } else { Display::None },
                        flex_shrink: 0.,
                        ..default()
                    },
                    Text::new(format!("#{}", from.tag)),
                    tf(fonts, z(inks.pt * 0.78)),
                    TextColor(inks.soft),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(header).add_child(tag);
            number = Some(tag);
        }
        if !mine {
            let picture_root = c
                .spawn(Node {
                    align_self: AlignSelf::FlexStart,
                    width: zpx(32.),
                    flex_shrink: 0.,
                    ..default()
                })
                .id();
            c.entity(picture_root).insert(if g.joined {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            let avatar = crate::shellkit::avatar::disc(c, fonts, handle, z(32.));
            if from.guest {
                c.entity(avatar).insert(crate::lobby::ranked_profile::Guest);
            }
            c.entity(picture_root).add_child(avatar);
            c.entity(strip).add_child(picture_root);
            picture = Some(picture_root);
            for e in [picture_root, sender] {
                c.entity(e).insert((
                    Pickable::default(),
                    ChatName {
                        handle: handle.clone(),
                        tag: from.tag.clone(),
                        guest: from.guest,
                    },
                ));
                person_link(c, e, handle, from.guest, false);
            }
        }
        if style.prefix
            && let Some(prefix) = prefix(m, conv, l, lang)
        {
            let chip = c
                .spawn((
                    UiButton,
                    ChatPress::Tab(social::ChatView::of(conv)),
                    Node {
                        min_width: px(0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    children![(
                        Text::new(prefix),
                        tf(fonts, z(inks.pt * 0.82)),
                        TextColor(channel_ink(conv, inks)),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE
                    )],
                ))
                .id();
            c.entity(header).add_child(chip);
        }
        if style.timestamps {
            let stamp = c
                .spawn((
                    Text::new(clock(l.at)),
                    tf(fonts, z(inks.pt * 0.78)),
                    TextColor(inks.soft),
                    TextLayout::no_wrap(),
                    Node {
                        flex_shrink: 0.,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(header).add_child(stamp);
        }
    }
    let column = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: if mine {
                    AlignItems::FlexEnd
                } else {
                    AlignItems::FlexStart
                },
                width: percent(if tight { 100 } else { 92 }),
                min_width: px(0),
                row_gap: zpx(if g.joined || tight { 0. } else { 2. }),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(strip).add_child(column);
    let bg = if mine {
        inks.accent.with_alpha(0.14)
    } else if l.body().is_some() {
        inks.ink.with_alpha(0.075)
    } else {
        Color::NONE
    };
    let surface = c
        .spawn((
            Node {
                max_width: percent(if tight { 100 } else { 82 }),
                min_width: px(0),
                padding: UiRect::axes(
                    zpx(if tight { 4. } else { 10. }),
                    zpx(if tight { 1. } else { 6. }),
                ),
                border: if mine {
                    UiRect::right(zpx(2.))
                } else {
                    UiRect::left(zpx(2.))
                },
                border_radius: radius(g, mine),
                column_gap: zpx(4.),
                ..default()
            },
            BorderColor::all(edge(l)),
            BackgroundColor(bg),
            Pickable::IGNORE,
        ))
        .id();
    let line = c
        .spawn((
            Node {
                width: percent(100),
                flex_direction: if mine {
                    FlexDirection::RowReverse
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                column_gap: zpx(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(column).add_children(&[header, line]);
    c.entity(line).add_child(surface);
    content(c, surface, fonts, lang, m, conv, l, inks, style, swatch);
    if !l.hidden && l.body().is_some() {
        let buttons = c
            .spawn((
                Node {
                    flex_shrink: 0.,
                    flex_direction: if mine {
                        FlexDirection::RowReverse
                    } else {
                        FlexDirection::Row
                    },
                    align_items: AlignItems::Center,
                    ..default()
                },
                Visibility::Hidden,
            ))
            .id();
        let reply = action(
            c,
            fonts,
            inks,
            glyph::QUOTE,
            ChatPress::Reply(l.key.clone()),
        );
        let menu = action(
            c,
            fonts,
            inks,
            glyph::MORE,
            RowPress::Options(l.key.clone()),
        );
        c.entity(buttons).add_children(&[reply, menu]);
        if style.timestamps && !tight {
            let stamp = c
                .spawn((
                    Text::new(clock(l.at)),
                    tf(fonts, z(inks.pt * 0.78)),
                    TextColor(inks.soft),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(buttons).add_child(stamp);
        }
        c.entity(line).add_child(buttons);
        c.entity(row).insert(Actions(buttons));
    }
    let mut state = Bubble {
        strip,
        header,
        picture,
        tag: number,
        surface,
        mark: None,
        sign: None,
        answers: None,
        question: None,
        mine,
        group: g,
        status: None,
    };
    state.patch(c, row, fonts, lang, m, l, inks, style, g);
    state
}
