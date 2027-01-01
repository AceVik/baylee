//! Keep editing independent from the field's focus, picking and glass material.

#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::ui::InteractionDisabled;

#[derive(Default)]
pub(in crate::social::window) struct Mounted {
    chrome: Option<u64>,
    row: Option<Entity>,
    editor: Option<Editor>,
    menu: crate::social::attach::Mounted,
    context: Option<ContextBar>,
    /// A search has the room above a system's keyboard, and the box to write in
    /// is put away.
    pub(in crate::social::window) searches: bool,
    /// Whether it is, as last drawn.
    away: bool,
}

impl Mounted {
    #[allow(clippy::too_many_arguments)] // The state already available while painting a window.
    #[allow(clippy::too_many_lines)] // Compare and patch the editor in one pass.
    pub(in crate::social::window) fn sync(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        fonts: &UiFonts,
        lang: Lang,
        machine: &Social,
        ui: &ChatUi,
        frame: Frame,
    ) {
        let c = machine.composer();
        let group = match c.target() {
            Target::Group(GroupRef::Number(n)) => machine
                .contacts()
                .groups
                .get(usize::from(*n).saturating_sub(1))
                .map(|g| (&g.id, &g.name)),
            _ => None,
        };
        let own = machine
            .panel()
            .1
            .and_then(|conv| machine.view_title(&ChatView::of(conv)));
        let chrome = key_of(&(c.target(), group, own, lang as u8, ui.tab()));
        let guest = machine.me().guest && machine.target_conv(c.target()) == Some(Conv::Global);
        if self.row.is_none() || guest != self.editor.is_none() {
            if let Some(old) = self.row.take() {
                commands.entity(old).try_despawn();
            }
            let (row, editor) = mount(commands, fonts, lang, machine, frame);
            commands.entity(parent).add_child(row);
            self.row = Some(row);
            self.editor = editor;
            self.chrome = None;
            self.away = false;
        }
        if self.away != self.searches
            && let Some(row) = self.row
        {
            self.away = self.searches;
            display(commands, row, !self.away);
        }
        if self.chrome != Some(chrome)
            && let Some(editor) = &mut self.editor
        {
            let (label, ink, _) = target_label(machine, c.target(), lang);
            let show = ui.tab() == ChatTab::All;
            display(commands, editor.chip, show);
            display(commands, editor.sep, show);
            let bg = ink.with_alpha(0.14);
            commands.entity(editor.chip).insert((
                BackgroundColor(bg),
                Feel::new(bg),
                crate::social::hint_bundle(label.clone()),
            ));
            let chip = editor.chip;
            commands.queue(move |world: &mut World| {
                if let Some(&first) = world.get::<Children>(chip).and_then(|kids| kids.first()) {
                    world
                        .entity_mut(first)
                        .insert((Text::new(label), TextColor(ink)));
                }
            });
            editor.active = None;
            editor.draft.invalidate();
            self.chrome = Some(chrome);
        }
        let inks = frame.inks();
        let context = if let Some(buffer) = &ui.history_find {
            let mut query = buffer.text().to_owned();
            if ui.typing && ui.field == Field::History {
                query.insert(buffer.cursor(), '│');
            }
            if buffer.is_empty() {
                query.push_str(ChatPhrase::SearchHistory.text(lang));
            }
            Some((true, query))
        } else {
            c.quoted().map(|key| {
                let excerpt = machine
                    .conversation(&key.conv)
                    .and_then(|conv| conv.line(&key.id))
                    .and_then(|l| rows::excerpt(machine, l))
                    .unwrap_or_else(|| ChatPhrase::HiddenLine.text(lang).to_owned());
                (false, excerpt)
            })
        };
        let all = ui.history_find.is_some() && ui.search_all;
        if self.context.as_ref().map(|b| (b.search, b.all)) != context.as_ref().map(|b| (b.0, all))
            && let Some(old) = self.context.take()
        {
            commands.entity(old.root).despawn();
        }
        if let Some((search, text)) = context {
            let bar = self.context.get_or_insert_with(|| {
                ContextBar::mount(commands, parent, fonts, inks, search, all, lang)
            });
            if bar.text != text {
                commands.entity(bar.label).insert(Text::new(&text));
                bar.text = text;
            }
        }
        let Some(editor) = &mut self.editor else {
            return;
        };
        editor.sync(commands, fonts, lang, machine, ui, inks);
        self.menu
            .sync(commands, parent, fonts, lang, machine, ui, inks);
    }
}

#[derive(Debug)]
struct ContextBar {
    root: Entity,
    label: Entity,
    text: String,
    search: bool,
    all: bool,
}

impl ContextBar {
    fn mount(
        commands: &mut Commands,
        parent: Entity,
        fonts: &UiFonts,
        inks: Inks,
        search: bool,
        all: bool,
        lang: Lang,
    ) -> Self {
        let icon = if search {
            glyph::MAGNIFIER
        } else {
            glyph::QUOTE
        };
        let label = commands
            .spawn((
                Text::default(),
                TextLayout::no_wrap(),
                tf(fonts, z(12.)),
                TextColor(inks.ink),
                Node {
                    min_width: zpx(0.),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let main = commands
            .spawn((
                UiButton,
                if search {
                    ChatPress::FocusSearch
                } else {
                    ChatPress::Field
                },
                Node {
                    flex_grow: 1.,
                    column_gap: zpx(8.),
                    min_width: zpx(0.),
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![(
                    Text::new(icon.to_string()),
                    icon_tf(fonts, z(11.)),
                    TextColor(inks.accent),
                    Pickable::IGNORE
                )],
            ))
            .add_child(label)
            .id();
        if search {
            let writable = crate::shellkit::pointer::Writable;
            commands.entity(main).insert(writable);
        }
        let close = Self::close(commands, fonts, inks, search);
        let root = commands
            .spawn((
                Node {
                    flex_shrink: 0.,
                    height: zpx(40.),
                    margin: UiRect::axes(zpx(8.), zpx(2.)),
                    border: UiRect::all(zpx(1.)),
                    padding: UiRect::left(zpx(9.)),
                    border_radius: BorderRadius::all(zpx(7.)),
                    ..default()
                },
                BackgroundColor(inks.field),
                BorderColor::all(inks.line),
            ))
            .add_children(&[main, close])
            .id();
        if search {
            let scope = Self::scope_button(commands, fonts, lang, inks, all);
            commands.entity(root).insert_child(1, scope);
        }
        commands.entity(parent).insert_child(0, root);
        Self {
            root,
            label,
            text: String::new(),
            search,
            all,
        }
    }

    fn close(commands: &mut Commands, fonts: &UiFonts, inks: Inks, search: bool) -> Entity {
        commands
            .spawn((
                UiButton,
                if search {
                    ChatPress::DismissSearch
                } else {
                    ChatPress::DismissQuote
                },
                Node {
                    width: fpx(28.),
                    height: fpx(27.),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(zpx(6.)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                Feel::tinting_to(Color::NONE, inks.accent.with_alpha(0.13)),
                children![(
                    Text::new(glyph::CLOSE.to_string()),
                    icon_tf(fonts, z(11.)),
                    TextColor(inks.soft),
                    Pickable::IGNORE
                )],
            ))
            .id()
    }

    fn scope_button(
        commands: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        inks: Inks,
        all: bool,
    ) -> Entity {
        let ink = if all { inks.accent } else { inks.soft };
        let bg = ink.with_alpha(if all { 0.16 } else { 0.06 });
        commands
            .spawn((
                UiButton,
                ChatPress::SearchAll,
                Node {
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    min_height: least(),
                    padding: UiRect::horizontal(zpx(8.)),
                    border_radius: BorderRadius::all(zpx(6.)),
                    ..default()
                },
                BackgroundColor(bg),
                Feel::tinting_to(bg, ink.with_alpha(0.25)),
                children![(
                    Text::new(ChatPhrase::TabAll.text(lang)),
                    tf_bold(fonts, z(11.)),
                    TextColor(ink),
                    Pickable::IGNORE
                )],
            ))
            .id()
    }
}

pub(super) struct Editor {
    chip: Entity,
    sep: Entity,
    frame: Entity,
    field: Entity,
    send: Entity,
    icon: Entity,
    focused: bool,
    active: Option<(bool, bool)>,
    draft: draft::Spans,
    hint: Option<(String, Entity)>,
}

impl Editor {
    fn send_control(
        &mut self,
        commands: &mut Commands,
        machine: &Social,
        ui: &ChatUi,
        lang: Lang,
        inks: Inks,
    ) {
        use crate::social::media::voice;
        let c = machine.composer();
        let active = !c.text().trim().is_empty();
        let mic = c.text().is_empty()
            && ui.media_ready
            && voice::AVAILABLE
            && machine
                .target_conv(c.target())
                .is_some_and(|conv| machine.media_allowed(&conv));
        if self.active != Some((active, mic)) {
            self.active = Some((active, mic));
            commands.entity(self.send).remove::<voice::Mic>();
            commands
                .entity(self.icon)
                .despawn_related::<Children>()
                .insert(Text::new(if mic {
                    String::new()
                } else {
                    glyph::SEND.to_string()
                }));
            if mic {
                commands
                    .entity(self.send)
                    .remove::<(InteractionDisabled, ChatPress)>()
                    .insert((
                        voice::Mic,
                        BackgroundColor(Color::NONE),
                        Feel::tinting_to(Color::NONE, inks.accent.with_alpha(0.13)),
                        crate::social::hint_bundle(ChatPhrase::VoiceRecord.text(lang)),
                    ));
                commands.entity(self.icon).insert(Node {
                    width: zpx(20.),
                    height: zpx(22.),
                    ..default()
                });
                voice::icon(commands, self.icon, inks.accent);
            } else if active {
                let bg = Color::NONE;
                commands
                    .entity(self.send)
                    .remove::<(
                        InteractionDisabled,
                        crate::lobby::HoverHint,
                        crate::hud::Hint,
                    )>()
                    .insert((
                        BackgroundColor(bg),
                        ChatPress::Send,
                        Feel::tinting_to(bg, inks.accent.with_alpha(0.13)),
                    ));
                commands.entity(self.icon).insert(TextColor(inks.accent));
            } else {
                commands
                    .entity(self.send)
                    .remove::<(ChatPress, Feel)>()
                    .insert((
                        InteractionDisabled,
                        BackgroundColor(Color::NONE),
                        crate::social::hint_bundle(placeholder(machine, c.target(), lang)),
                    ));
                commands
                    .entity(self.icon)
                    .insert(TextColor(inks.soft.with_alpha(0.62)));
            }
        }
    }

    pub(super) fn new(
        frame: Entity,
        field: Entity,
        send: Entity,
        icon: Entity,
        chip: Entity,
        sep: Entity,
    ) -> Self {
        Self {
            chip,
            sep,
            frame,
            field,
            send,
            icon,
            focused: false,
            active: None,
            draft: default(),
            hint: None,
        }
    }

    #[allow(clippy::too_many_arguments)] // the field and what it shows
    fn sync(
        &mut self,
        commands: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        machine: &Social,
        ui: &ChatUi,
        inks: Inks,
    ) {
        let c = machine.composer();
        let focused =
            ui.typing && ui.field == Field::Composer && c.suggestions().is_none_or(|s| s.inline);
        if self.focused != focused {
            self.focused = focused;
            commands
                .entity(self.frame)
                .insert(BorderColor::all(if focused {
                    inks.accent.with_alpha(0.88)
                } else {
                    inks.line
                }));
        }
        self.draft
            .sync(commands, self.field, fonts, machine, lang, focused, inks);
        self.send_control(commands, machine, ui, lang, inks);
        let count = c.chars();
        let hint = ui
            .hint
            .map(|(phrase, _)| phrase.text(lang).to_owned())
            .or_else(|| (count >= 900).then(|| format!("{count} / 1000")));
        if self.hint.as_ref().map(|(text, _)| text) == hint.as_ref() {
            return;
        }
        let Some(text) = hint else {
            if let Some((_, old)) = self.hint.take() {
                commands.entity(old).despawn();
            }
            return;
        };
        let hint = self.hint.take().map_or_else(
            || {
                let id = commands
                    .spawn((
                        tf(fonts, z(10.5)),
                        Node {
                            min_width: zpx(0.0),
                            max_width: Val::Percent(30.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                commands
                    .entity(self.frame)
                    .insert_child(if machine.me().guest { 3 } else { 4 }, id);
                id
            },
            |(_, id)| id,
        );
        commands.entity(hint).insert((
            Text::new(&text),
            TextColor(if ui.hint.is_some() {
                palette::DANGER
            } else {
                inks.soft
            }),
        ));
        self.hint = Some((text, hint));
    }
}
