//! The head and search stay above the scroller. A keystroke changes only
//! the ink inside its field, even when it removes the last result.
use super::line::{dot, square, words};
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::entry;
use crate::social::zoom::kit;
use baylee_client_core::{i18n::Phrase, social::Social, textbuf::TextBuffer};
use baylee_protocol::social::Person;

pub(super) struct Frame {
    pub root: Entity,
    pub list: Entity,
    pub stack: Entity,
    pub spacers: [Entity; 2],
    status: Entity,
    dot: Entity,
    choice: Choice,
    find: Option<Edit>,
    invite: Option<Entity>,
    offers_invite: Option<bool>,
    entry: Option<Prompt>,
    place: Entity,
}

struct Prompt {
    root: Entity,
    what: Entry,
    field: Edit,
    disabled: bool,
    ok: Entity,
    buttons: Entity,
    caption: String,
}

// The search is the drawer's one permanent editor. The kit pans the
// measured text under the caret and keeps the selection on the same spans.
impl entry::Source for ChatUi {
    fn buffer(&self) -> &TextBuffer {
        &self.find
    }

    fn focused(&self) -> bool {
        self.drawer && self.typing && self.field == Field::Find
    }

    fn place(&mut self, cursor: usize, anchor: Option<usize>) {
        if self.drawer {
            self.find.place(cursor, anchor);
            self.typing = true;
            self.field = Field::Find;
        }
    }
}

struct Edit {
    root: Entity,
    words: Entity,
    text: String,
    cursor: usize,
    focus: bool,
}

impl Edit {
    fn new(commands: &mut Commands, fonts: &UiFonts, press: DrawerPress) -> Self {
        let find = press == DrawerPress::Find;
        let root = commands
            .spawn((
                UiButton,
                press,
                crate::shellkit::pointer::Writable,
                Node {
                    height: zpx(40.),
                    flex_shrink: 1.,
                    flex_grow: 1.,
                    min_width: Val::ZERO,
                    padding: UiRect::horizontal(zpx(12.)),
                    column_gap: zpx(8.),
                    align_items: AlignItems::Center,
                    border: UiRect::all(zpx(1.)),
                    border_radius: BorderRadius::all(zpx(10.)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::BLACK.with_alpha(0.32)),
                BorderColor::all(tokens::BORDER.with_alpha(0.5)),
            ))
            .id();
        if find {
            let mark = commands
                .spawn((
                    Text::new(glyph::MAGNIFIER.to_string()),
                    icon_tf(fonts, z(13.)),
                    TextColor(tokens::MUTED),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(root).add_child(mark);
        }
        let words = if find {
            entry::view::<ChatUi>(
                commands,
                tf(fonts, z(13.)),
                entry::Said {
                    text: "",
                    hint: ChatPhrase::FindOrAdd.text(kit(fonts).language),
                    ink: tokens::INK,
                    muted: tokens::MUTED,
                },
                false,
                Node {
                    flex_grow: 1.,
                    flex_basis: Val::ZERO,
                    min_width: Val::ZERO,
                    height: percent(100),
                    ..default()
                },
            )
        } else {
            words(commands, fonts, "", 13., false, tokens::MUTED)
        };
        commands.entity(root).add_child(words);
        Self {
            root,
            words,
            text: String::new(),
            cursor: 0,
            focus: false,
        }
    }

    fn focus(&mut self, commands: &mut Commands, focus: bool) {
        if self.focus != focus {
            commands
                .entity(self.root)
                .insert(BorderColor::all(if focus {
                    tokens::ACCENT
                } else {
                    tokens::BORDER.with_alpha(0.5)
                }));
            self.focus = focus;
        }
    }

    fn patch(&mut self, commands: &mut Commands, buf: &TextBuffer, focus: bool) {
        if self.focus == focus && self.text == buf.text() && self.cursor == buf.cursor() {
            return;
        }
        self.focus(commands, focus);
        buf.text().clone_into(&mut self.text);
        self.cursor = buf.cursor();
        let (before, after) = buf.text().split_at(buf.cursor());
        let shown = if focus {
            let skip = before.chars().count().saturating_sub(24);
            format!("{}│{after}", before.chars().skip(skip).collect::<String>())
        } else {
            self.text.clone()
        };
        commands.entity(self.words).insert((
            Text::new(shown),
            TextColor(if focus || !self.text.is_empty() {
                tokens::INK
            } else {
                tokens::MUTED
            }),
        ));
    }
}

fn shown(choice: Choice) -> Shown {
    match choice {
        Choice::Online => Shown::Online,
        Choice::Afk => Shown::Away,
        Choice::Offline => Shown::Offline,
    }
}

#[allow(clippy::too_many_lines)] // The account and its three controls.
fn header(
    commands: &mut Commands,
    fonts: &UiFonts,
    m: &Social,
    lang: Lang,
) -> (Entity, Entity, Entity) {
    let me = m.me();
    let who = Person {
        tag: me.tag.clone(),
        handle: me.handle.clone(),
        guest: me.guest,
    };
    let disc = crate::shellkit::avatar::disc(commands, fonts, &me.handle, z(48.));
    if me.guest {
        commands
            .entity(disc)
            .insert(crate::lobby::ranked_profile::Guest);
    } else {
        commands.entity(disc).insert((
            UiButton,
            Pickable::default(),
            crate::lobby::ranked_profile::OpenProfile(me.handle.clone()),
            crate::social::person_link(&who),
        ));
    }
    let title = crate::social::rows::short_name(&me.handle);
    let name = words(commands, fonts, &title, 15., true, tokens::INK);
    commands
        .entity(name)
        .insert(baylee_client_kit::elide::ElideText::new(title));
    let tag = words(
        commands,
        fonts,
        &format!("#{}", me.tag),
        11.,
        false,
        tokens::MUTED,
    );
    commands
        .entity(tag)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    let identity = commands
        .spawn((
            Node {
                align_items: AlignItems::Baseline,
                // Where the name leaves the tag no room it goes below.
                flex_wrap: FlexWrap::Wrap,
                column_gap: zpx(5.),
                min_width: Val::ZERO,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[name, tag])
        .id();
    commands
        .entity(name)
        .insert((Pickable::default(), crate::social::person_link(&who)));
    let dot = dot(commands, shown(m.choice()), false);
    let status = words(
        commands,
        fonts,
        choice_phrase(m.choice()).text(lang),
        if touch() { 10. } else { 12. },
        false,
        tokens::INK,
    );
    let arrow = commands
        .spawn((
            Text::new(glyph::CHEVRON_DOWN.to_string()),
            icon_tf(fonts, z(9.)),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let pill = commands
        .spawn((
            UiButton,
            DrawerPress::Status,
            Node {
                height: zpx(if touch() { 40. } else { 24. }),
                align_self: AlignSelf::FlexStart,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(zpx(8.)),
                column_gap: zpx(6.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::INK.with_alpha(0.07)),
            Feel::tinting_to(tokens::INK.with_alpha(0.07), tokens::HOVER),
        ))
        .add_children(&[dot, status, arrow])
        .id();
    let labels = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: zpx(3.),
                flex_basis: Val::ZERO,
                flex_grow: 1.,
                min_width: Val::ZERO,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[identity, pill])
        .id();
    let actions = commands
        .spawn((
            Node {
                flex_shrink: 0.,
                column_gap: zpx(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !me.guest {
        let add = square(
            commands,
            fonts,
            glyph::PLUS,
            ChatPhrase::NewGroupButton.text(lang),
            (UiButton, DrawerPress::NewGroup),
            tokens::GOLD,
        );
        commands.entity(actions).add_child(add);
    }
    let settings = square(
        commands,
        fonts,
        glyph::GEAR,
        ChatPhrase::PrivacyButton.text(lang),
        (UiButton, DrawerPress::Privacy),
        tokens::MUTED,
    );
    let close = square(
        commands,
        fonts,
        glyph::CLOSE,
        Phrase::TransferClose.text(lang),
        (UiButton, DrawerPress::Close),
        tokens::MUTED,
    );
    commands.entity(actions).add_children(&[settings, close]);
    let head = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: zpx(8.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[disc, labels, actions])
        .id();
    (head, status, dot)
}

fn list(commands: &mut Commands) -> (Entity, Entity, Entity, [Entity; 2]) {
    let stack = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let spacers = std::array::from_fn(|_| {
        commands
            .spawn((
                Node {
                    height: Val::ZERO,
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    });
    let list = commands
        .spawn((
            DrawerList,
            crate::hud::Scrolls,
            ScrollPosition::default(),
            RelativeCursorPosition::default(),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                min_height: Val::ZERO,
                min_width: Val::ZERO,
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .add_children(&[spacers[0], stack, spacers[1]])
        .id();
    let track = crate::hud::logpanel::scrollbar(
        commands,
        list,
        (
            tokens::BORDER.with_alpha(0.12),
            tokens::GOLD.with_alpha(0.3),
        ),
        crate::hud::logpanel::at_rest,
    );
    let scale = z(1.);
    commands
        .entity(track)
        .insert((DrawerScrollbar(list), Visibility::Hidden))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.position_type = PositionType::Absolute;
            n.right = px(3. * scale);
            n.top = px(6. * scale);
            n.bottom = px(6. * scale);
            n.width = px(3. * scale);
        });
    let middle = commands
        .spawn((
            Node {
                flex_grow: 1.,
                min_height: Val::ZERO,
                padding: UiRect::horizontal(zpx(8.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[list, track])
        .id();
    (middle, list, stack, spacers)
}

#[allow(clippy::too_many_lines)] // One retained frame.
pub(super) fn mount(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    m: &Social,
    width: f32,
) -> Frame {
    let root = commands
        .spawn((
            Drawer,
            ChatSurface,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                top: Val::ZERO,
                bottom: Val::ZERO,
                right: Val::ZERO,
                width: px(width),
                // The card hangs free of the header and the window's edge.
                padding: if crate::social::zoom::a_sheet() {
                    UiRect::new(zpx(2.), zpx(6.), zpx(4.), zpx(6.))
                } else {
                    UiRect::new(zpx(2.), zpx(10.), zpx(8.), zpx(10.))
                },
                ..default()
            },
            UiTransform::from_translation(Val2::px(width, 0.)),
            BackgroundColor(Color::NONE),
            crate::social::window::stacked(10),
            Visibility::Hidden,
        ))
        .id();
    let card = commands
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: Val::ZERO,
                min_height: Val::ZERO,
                flex_direction: FlexDirection::Column,
                border: UiRect::all(zpx(1.)),
                border_radius: BorderRadius::all(zpx(tokens::RADIUS_PANEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Solid),
        ))
        .id();
    let (head, status, dot) = header(commands, fonts, m, lang);
    let top = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: zpx(12.),
                padding: UiRect::new(zpx(15.), zpx(16.), zpx(16.), zpx(12.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(head)
        .id();
    let mut find = None;
    let mut invite = None;
    if !m.me().guest {
        let field = Edit::new(commands, fonts, DrawerPress::Find);
        let plus = square(
            commands,
            fonts,
            glyph::USER_PLUS,
            ChatPhrase::InviteFriendButton.text(lang),
            crate::lobby::invites::OpenInvites,
            tokens::GOLD,
        );
        let line = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[field.root, plus])
            .id();
        commands.entity(top).add_child(line);
        find = Some(field);
        invite = Some(plus);
    }
    let place = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                padding: UiRect::horizontal(zpx(16.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let (middle, list, stack, spacers) = list(commands);
    commands.entity(card).add_children(&[top, place, middle]);
    commands.entity(root).add_child(card);
    Frame {
        root,
        list,
        stack,
        spacers,
        status,
        dot,
        choice: m.choice(),
        find,
        invite,
        offers_invite: None,
        place,
        entry: None,
    }
}

fn ok(commands: &mut Commands, fonts: &UiFonts, disabled: bool, words: &str) -> Entity {
    entry_button(
        commands,
        fonts,
        ChatPhrase::OkButton.text(kit(fonts).language),
        Weight::Primary,
        DrawerPress::EntryOk,
        disabled.then(|| words.to_owned()),
    )
}

impl Frame {
    #[allow(clippy::too_many_lines)] // Only the optional prompt changes its controls.
    pub(super) fn patch(
        &mut self,
        commands: &mut Commands,
        fonts: &UiFonts,
        m: &Social,
        ui: &ChatUi,
        invites: bool,
    ) {
        let kit = kit(fonts);
        let lang = kit.language;
        if m.choice() != self.choice {
            self.choice = m.choice();
            commands
                .entity(self.status)
                .insert(Text::new(choice_phrase(self.choice).text(lang)));
            commands
                .entity(self.dot)
                .insert(BackgroundColor(crate::social::card::presence_ink(shown(
                    self.choice,
                ))));
        }
        if let Some(find) = self.find.as_mut() {
            find.focus(commands, ui.drawer && ui.typing && ui.field == Field::Find);
        }
        if self.offers_invite != Some(invites)
            && let Some(invite) = self.invite
        {
            self.offers_invite = Some(invites);
            commands
                .entity(invite)
                .entry::<Node>()
                .and_modify(move |mut n| {
                    let display = if invites {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    if n.display != display {
                        n.display = display;
                    }
                });
        }
        if self
            .entry
            .as_ref()
            .is_some_and(|p| ui.entry.as_ref().is_none_or(|(e, _)| e != &p.what))
            && let Some(prompt) = self.entry.take()
        {
            commands.entity(prompt.root).try_despawn();
        }
        let Some((what, buffer)) = ui.entry.as_ref() else {
            return;
        };
        let disabled = !matches!(what, Entry::Nickname(_)) && buffer.text().trim().is_empty();
        let prompt = self.entry.get_or_insert_with(|| {
            let caption = match what {
                Entry::NewGroup => ChatPhrase::GroupNameLabel.text(lang).to_owned(),
                Entry::Rename(_) => ChatPhrase::RenameGroup.text(lang).to_owned(),
                Entry::Nickname(tag) => {
                    ChatPhrase::NicknameLabel.fill(lang, &[&m.person(tag).handle])
                }
                Entry::InviteToGroup(_) => ChatPhrase::InviteLabel.text(lang).to_owned(),
            };
            let heading = words(commands, fonts, &caption, 12., false, tokens::MUTED);
            let field = Edit::new(commands, fonts, DrawerPress::Entry);
            let ok = ok(commands, fonts, disabled, &caption);
            let cancel = entry_button(
                commands,
                fonts,
                ChatPhrase::CancelButton.text(lang),
                Weight::Secondary,
                DrawerPress::EntryCancel,
                None,
            );
            let buttons = surfaces::dialog_button_row(commands, kit, &[ok, cancel]);
            let root = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: zpx(4.),
                        flex_shrink: 0.,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_children(&[heading, field.root, buttons])
                .id();
            commands.entity(self.place).add_child(root);
            Prompt {
                root,
                what: what.clone(),
                field,
                disabled,
                ok,
                buttons,
                caption,
            }
        });
        if prompt.disabled != disabled {
            prompt.disabled = disabled;
            commands.entity(prompt.ok).try_despawn();
            prompt.ok = ok(commands, fonts, disabled, &prompt.caption);
            commands
                .entity(prompt.ok)
                .entry::<Node>()
                .and_modify(|mut n| {
                    n.flex_grow = 1.;
                    n.flex_basis = Val::ZERO;
                    n.min_width = Val::ZERO;
                });
            commands.entity(prompt.buttons).insert_child(0, prompt.ok);
        }
        prompt
            .field
            .patch(commands, buffer, ui.typing && ui.field == Field::Entry);
    }
}
