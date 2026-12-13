//! Keep editing independent from the field's focus, picking and glass material.

#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::ui::InteractionDisabled;

#[derive(Debug, Default)]
pub(in crate::social::window) struct Mounted {
    chrome: Option<u64>,
    editor: Option<Editor>,
    menu: Option<(u64, Entity)>,
}

impl Mounted {
    #[allow(clippy::too_many_arguments)] // The state already available while painting a window.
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
        let chrome = key_of(&(c.target(), group, lang as u8, machine.me().guest));
        if self.chrome != Some(chrome) {
            let (row, editor) = mount(commands, fonts, lang, machine, frame);
            commands.entity(parent).despawn_children().add_child(row);
            *self = Self {
                chrome: Some(chrome),
                editor,
                menu: None,
            };
        }
        let Some(editor) = &mut self.editor else {
            return;
        };
        let inks = frame.inks();
        editor.sync(commands, fonts, lang, machine, ui, inks);
        let suggestions = c
            .suggestions()
            .filter(|_| ui.typing && ui.field == Field::Composer);
        let labels: Vec<_> = suggestions.map_or_default(|s| {
            s.items
                .iter()
                .take(6)
                .filter_map(|item| c.suggestion_label(item))
                .collect()
        });
        let highlight = suggestions.map_or(0, |s| s.highlight);
        let key = (!labels.is_empty()).then(|| key_of(&(&labels, highlight)));
        if key == self.menu.map(|(k, _)| k) {
            return;
        }
        if let Some((_, old)) = self.menu.take() {
            commands.entity(old).despawn();
        }
        if let Some(key) = key {
            let pop = super::suggestions(commands, fonts, &labels, highlight, inks);
            commands.entity(parent).add_child(pop);
            self.menu = Some((key, pop));
        }
    }
}

#[derive(Debug)]
pub(super) struct Editor {
    frame: Entity,
    field: Entity,
    send: Entity,
    icon: Entity,
    focused: bool,
    active: Option<bool>,
    draft: draft::Spans,
    hint: Option<(String, Entity)>,
}

impl Editor {
    pub(super) fn new(frame: Entity, field: Entity, send: Entity, icon: Entity) -> Self {
        Self {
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
        let focused = ui.typing && ui.field == Field::Composer;
        if self.focused != focused {
            self.focused = focused;
            commands
                .entity(self.frame)
                .insert(BorderColor::all(if focused {
                    inks.accent.with_alpha(0.88)
                } else {
                    rows::GLASS_RULE
                }));
        }
        self.draft
            .sync(commands, self.field, fonts, machine, lang, focused, inks);
        let active = !c.text().trim().is_empty();
        if self.active != Some(active) {
            self.active = Some(active);
            if active {
                let bg = inks.accent.with_alpha(0.18);
                commands
                    .entity(self.send)
                    .remove::<(
                        InteractionDisabled,
                        crate::lobby::HoverHint,
                        crate::hud::Hint,
                    )>()
                    .insert((BackgroundColor(bg), ChatPress::Send, Feel::new(bg)));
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
                commands.entity(self.frame).insert_child(3, id);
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
