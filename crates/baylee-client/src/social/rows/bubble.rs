//! A message keeps the same root and content while its delivery changes.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::social::zoom::finger;
use crate::social::{menu::RowPress, window::ChatPress};
use crate::ui_button::UiButton;
use bevy::picking::{hover::HoverMap, pointer::PointerId};
use bevy::ui::{RelativeCursorPosition, ScrollPosition};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::social) struct Grouping {
    pub joined: bool,
    pub next: bool,
    pub tag: bool,
}

#[derive(Component)]
pub(in crate::social) struct Actions {
    slot: Entity,
    stamp: Option<u64>,
    lang: Lang,
    inks: Inks,
}

/// The same hold threshold as the menu. A swipe cancels the hold. Keep
/// the tools after release so the next tap can actually reach them.
#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::social) struct Holding<'w, 's> {
    help: Option<Res<'w, crate::ui_button::TouchHelp>>,
    touches: Option<Res<'w, Touches>>,
    hits: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    scrolled: Query<'w, 's, (), Changed<ScrollPosition>>,
    rows: Query<'w, 's, (), With<Actions>>,
    active: Local<'s, Option<Entity>>,
}

impl Holding<'_, '_> {
    // A row passing under the pointer during a wheel step should not
    // cause a new toolbar and a layout of the entire history.
    fn passing(&self, row: Entity) -> bool {
        self.parents
            .get(row)
            .is_ok_and(|list| self.scrolled.contains(list.parent()))
    }

    fn update(&mut self) {
        let (Some(help), Some(touches), Some(hits)) = (
            self.help.as_deref(),
            self.touches.as_deref(),
            self.hits.as_deref(),
        ) else {
            return;
        };
        if !help.active() {
            *self.active = None;
            return;
        }
        let mut down = touches.iter();
        let Some(touch) = down.next() else { return };
        if down.next().is_some() || touch.distance().length() > crate::ui_button::TOUCH_SLOP {
            *self.active = None;
            return;
        }
        let id = PointerId::Touch(touch.id());
        let target = hits.get(&id).and_then(|hit| {
            hit.keys().find_map(|&e| {
                std::iter::once(e)
                    .chain(self.parents.iter_ancestors(e))
                    .find(|&node| self.rows.contains(node))
            })
        });
        if target != *self.active {
            *self.active = target.filter(|_| help.held(id) == Some(true));
        }
    }
}

/// Allocate the tools on first use. A fixed slot participates in flex layout
/// from the first frame, even when the pointer never visits this message.
pub(in crate::social) fn hover(
    mut commands: Commands,
    (fonts, zoom): (Res<UiFonts>, Res<crate::social::zoom::Zoom>),
    rows: Query<(Entity, &Actions, &RelativeCursorPosition, &ChatRow)>,
    ui: Res<super::super::ChatUi>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    mut holding: Holding,
    mut actions: Query<(&mut Visibility, Has<Children>)>,
) {
    holding.update();
    let pointer = !holding.help.as_ref().is_some_and(|t| t.active());
    for (row, buttons, rel, line) in &rows {
        if let Ok((mut visible, ready)) = actions.get_mut(buttons.slot) {
            let on = (pointer && rel.cursor_over() && (ready || !holding.passing(row)))
                || *holding.active == Some(row)
                || ui.row_menu.as_ref() == Some(&line.key)
                || focus.as_ref().and_then(|f| f.get()) == Some(row);
            if on && !ready {
                let _scope = crate::social::zoom::Scope::new(*zoom);
                buttons.mount(&mut commands, &fonts, &line.key);
            }
            visible.set_if_neq(if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

impl Actions {
    fn mount(&self, c: &mut Commands, fonts: &UiFonts, key: &LineKey) {
        let reply = action(
            c,
            fonts,
            &self.inks,
            glyph::QUOTE,
            ChatPress::Reply(key.clone()),
        );
        let copy = action(
            c,
            fonts,
            &self.inks,
            glyph::COPY,
            ChatPress::Copy(key.clone()),
        );
        let menu = action(
            c,
            fonts,
            &self.inks,
            glyph::MORE,
            RowPress::Options(key.clone()),
        );
        for (tool, hint) in [
            (reply, ChatPhrase::ReplyButton),
            (copy, ChatPhrase::CopyButton),
        ] {
            c.entity(tool)
                .insert(crate::social::hint_bundle(hint.text(self.lang)));
        }
        c.entity(self.slot).add_children(&[reply, copy, menu]);
        if let Some(at) = self.stamp {
            let stamp = c
                .spawn((
                    Text::new(clock(at)),
                    tf(fonts, z(self.inks.pt * 0.78)),
                    TextColor(self.inks.soft),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(self.slot).add_child(stamp);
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

fn radius(g: Grouping, mine: bool, room: Room) -> BorderRadius {
    let outer = zpx(room.of([12., 9., 5.]));
    let top = if g.joined { zpx(4.) } else { outer };
    let bottom = if g.next { zpx(4.) } else { outer };
    if mine {
        BorderRadius::new(outer, top, bottom, outer)
    } else {
        BorderRadius::new(top, outer, outer, bottom)
    }
}

/// The channel over a bubble. Over another's whisper their name stands
/// already, so only the kind is said.
fn heading(m: &Social, conv: &ConvId, l: &ChatLine, lang: Lang) -> Option<String> {
    let theirs = matches!(l.kind, LineKind::Message { mine: false, .. });
    if theirs && matches!(conv, Conv::Dm { .. }) {
        return Some(format!("[{}]", ChatPhrase::KindWhispers.text(lang)));
    }
    prefix(m, conv, l, lang)
}

/// The place of something that is no line yet: a row, and the ground an own
/// line has.
pub(in crate::social) fn own_ground(c: &mut Commands, inks: &Inks, room: Room) -> (Entity, Entity) {
    let tight = room.tight();
    let ground = c
        .spawn((
            Node {
                max_width: percent(if tight { 100. } else { 92. * 0.82 }),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: zpx(4.),
                padding: UiRect::axes(zpx(room.of([10., 8., 4.])), zpx(room.of([6., 3., 0.]))),
                border: UiRect::right(zpx(2.)),
                border_radius: radius(Grouping::default(), true, room),
                ..default()
            },
            BorderColor::all(Color::NONE),
            BackgroundColor(if tight {
                Color::NONE
            } else {
                inks.accent.with_alpha(0.14)
            }),
        ))
        .id();
    let row = c
        .spawn((
            Node {
                flex_shrink: 0.,
                justify_content: if tight {
                    JustifyContent::Start
                } else {
                    JustifyContent::End
                },
                margin: UiRect::top(zpx(room.gap(false))),
                ..default()
            },
            crate::ui_button::OwnTouch,
        ))
        .add_child(ground)
        .id();
    (row, ground)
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
                        n.display = if g.joined || style.room.tight() {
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
                let gap = zpx(style.room.gap(g.joined));
                c.entity(row)
                    .entry::<Node>()
                    .and_modify(move |mut n| n.margin.top = gap);
            }
            let corners = radius(g, self.mine, style.room);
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
                            margin: UiRect::bottom(zpx(2.)),
                            flex_shrink: 0.,
                            ..default()
                        })
                        .id();
                    c.entity(self.surface).add_child(id);
                    if l.body().and_then(|b| b.media()).is_some() {
                        // Over the picture's corner, so that it does not move the
                        // picture when it comes.
                        c.entity(id)
                            .insert(BackgroundColor(Color::BLACK.with_alpha(0.55)))
                            .entry::<Node>()
                            .and_modify(|mut n| {
                                n.position_type = PositionType::Absolute;
                                n.right = zpx(4.);
                                n.bottom = zpx(4.);
                                n.margin = UiRect::ZERO;
                                n.border_radius = BorderRadius::MAX;
                            });
                    }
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

fn action_side() -> f32 {
    if finger(0.) > 0. { finger(40.) } else { 24. }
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
            width: zpx(action_side()),
            height: zpx(action_side()),
            flex_shrink: 0.,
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
    let row = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                margin: UiRect::top(zpx(style.room.gap(g.joined))),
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
    // The densest view is a log: every line begins at the left and none has a
    // ground of its own.
    let mine = !tight && !l.hidden && matches!(l.kind, LineKind::Message { mine: true, .. });
    let strip = c
        .spawn((
            Node {
                flex_direction: if mine {
                    FlexDirection::RowReverse
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                column_gap: zpx(style.room.of([8., 6., 4.])),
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
        if !mine {
            let handle = &from.handle;
            let mut name = short_name(&m.shown_name(from));
            if from.guest {
                name = ChatPhrase::GuestNamed.fill(lang, &[&name]);
            }
            let sender = c
                .spawn(Node {
                    min_width: crate::social::zoom::least(),
                    min_height: crate::social::zoom::least(),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                })
                .id();
            let words = c
                .spawn((
                    Text::new(name),
                    tf_bold(fonts, z(inks.pt * 0.92)),
                    TextColor(sender_colour(&from.tag, mine, swatch, inks)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                    Node {
                        min_width: px(0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .id();
            c.entity(sender).add_child(words);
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
            let picture_root = c
                .spawn(Node {
                    align_self: AlignSelf::FlexStart,
                    width: zpx(style.room.of([32., 24., 0.])),
                    flex_shrink: 0.,
                    ..default()
                })
                .id();
            c.entity(picture_root).insert(if g.joined {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            let avatar =
                crate::shellkit::avatar::disc(c, fonts, handle, z(style.room.of([32., 24., 0.])));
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
            && let Some(prefix) = heading(m, conv, l, lang)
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
                row_gap: zpx(if g.joined {
                    0.
                } else {
                    style.room.of([2., 1., 0.])
                }),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(strip).add_child(column);
    let bg = if tight {
        if l.mentions_me {
            inks.accent.with_alpha(0.1)
        } else {
            Color::NONE
        }
    } else if mine {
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
                    zpx(style.room.of([10., 8., 4.])),
                    zpx(style.room.of([6., 3., 0.])),
                ),
                border: if mine {
                    UiRect::right(zpx(2.))
                } else {
                    UiRect::left(zpx(2.))
                },
                border_radius: radius(g, mine, style.room),
                column_gap: zpx(6.),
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
        // A line with a head of its own says the time there already.
        let timed = style.timestamps && !tight && g.joined;
        let buttons = c
            .spawn((
                Node {
                    width: zpx(3. * action_side() + if timed { 40. } else { 0. }),
                    height: zpx(action_side()),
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
        c.entity(line).add_child(buttons);
        c.entity(row).insert(Actions {
            slot: buttons,
            stamp: timed.then_some(l.at),
            lang,
            inks: *inks,
        });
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
