//! The shell owns focus for hero and guild names. Keep the text cursor across redraws, and
//! only redraw the whole sheet when a validation message actually changes.
use baylee_client_core::{Lang, Phrase, textbuf::TextBuffer};
use baylee_client_kit::{
    Role, ShellMetrics,
    controls::{self, Kit},
    fonts::UiFonts,
    glyph, px_fixed, tokens,
};
use baylee_client_table::shellkit::{
    KitHolds,
    focus::{Activated, FocusSystems, Remembered},
};
use baylee_world_client_core::{Phase, WorldClient, WorldUiSet};
use baylee_world_protocol::NAME_LIMIT;
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    ecs::system::SystemParam,
    input::keyboard::{Key, KeyboardInput},
    input_focus::{FocusCause, InputFocus},
    picking::hover::HoverMap,
    prelude::*,
};

use super::{Pick, actions};
use crate::{
    input::{self, Action, button},
    line::{Line, TrackView},
    shell::{self, Canvas},
};

pub(crate) struct NamePlugin;

impl Plugin for NamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NameFocus>().add_systems(
            Update,
            (
                handle.after(FocusSystems).before(input::handle),
                paint.after(shell::draw),
            )
                .in_set(WorldUiSet),
        );
    }
}

#[derive(Resource, Default)]
pub(crate) struct NameFocus {
    // Includes the keyboard event which dismissed the editor.
    pub(crate) typing: bool,
    active: bool,
    buffer: TextBuffer,
    paste: Option<ClipboardRead>,
}

#[derive(Component)]
struct Field {
    track: TrackView,
    hint: &'static str,
    language: Lang,
    metrics: ShellMetrics,
}

impl Canvas<'_, '_, '_> {
    pub(super) fn name_field(&mut self, parent: Entity) {
        self.edit_name(
            parent,
            "hero-name",
            Action::Creator(Pick::Name),
            Phrase::WorldHeroRequired,
        );
    }

    pub(crate) fn guild_name_field(&mut self, parent: Entity) {
        self.edit_name(parent, "guild-name", Action::GuildName, Phrase::GuildName);
    }

    fn edit_name(&mut self, parent: Entity, stop: &'static str, action: Action, hint: Phrase) {
        let m = self.kit.m;
        let field = self
            .cmd
            .spawn((
                Role::Field,
                button(stop, action),
                Node {
                    height: px_fixed(m.hit),
                    flex_shrink: 0.,
                    column_gap: m.px(8.),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(m.px(10.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(m.px(4.)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BorderColor::all(tokens::BORDER),
                ChildOf(parent),
            ))
            .id();
        self.icon(field, glyph::PERSON, m.small, tokens::GOLD);
        let widget = Field {
            track: TrackView::mount(self.cmd, field),
            hint: self.tr(hint),
            language: self.lang(),
            metrics: m,
        };
        self.cmd.entity(field).insert(widget);
    }
}

#[derive(SystemParam)]
struct Controls<'w, 's> {
    fields: Query<'w, 's, Entity, With<Field>>,
    parents: Query<'w, 's, &'static ChildOf>,
    hover: Option<Res<'w, HoverMap>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    activated: MessageReader<'w, 's, Activated>,
    keyboard: MessageReader<'w, 's, KeyboardInput>,
    codes: Option<Res<'w, ButtonInput<KeyCode>>>,
    clipboard: Option<ResMut<'w, Clipboard>>,
    focus: ResMut<'w, InputFocus>,
    remembered: ResMut<'w, Remembered>,
    holds: Res<'w, KitHolds>,
    outside: Res<'w, baylee_client_table::outside::OuterKeys>,
}

fn handle(
    client: Option<ResMut<WorldClient>>,
    mut draft: ResMut<input::Draft>,
    mut state: ResMut<NameFocus>,
    mut ui: Controls,
) {
    let guild = draft.panel == input::Panel::Guild;
    let Some(mut client) = client.filter(|c| {
        if draft.menu.is_some() {
            return false;
        }
        if guild {
            c.phase == Phase::Exploring && c.guild.as_ref().is_none_or(|v| v.guild.is_none())
        } else {
            c.phase == Phase::Editor && c.selected.is_none()
        }
    }) else {
        ui.keyboard.clear();
        ui.activated.clear();
        if state.active || state.typing || !state.buffer.is_empty() {
            *state = NameFocus::default();
        }
        return;
    };
    let displayed = if guild {
        &draft.guild_name
    } else {
        &client.name
    };
    if state.buffer.text() != displayed.as_str() {
        state.buffer = TextBuffer::new(displayed);
        state.paste = None;
    }
    let field = ui.fields.single().ok();
    if let Some(id) = field
        && ui.focus.get() == Some(id)
        && ui
            .mouse
            .as_ref()
            .is_some_and(|buttons| buttons.just_pressed(MouseButton::Left))
        && !controls::hovered_has_ancestor(id, ui.hover.as_deref(), &ui.parents)
    {
        ui.focus.clear();
        ui.remembered.0 = None;
    }
    let mut active = field.is_some() && ui.focus.get() == field;
    for event in ui.activated.read() {
        active = Some(event.entity) == field;
    }
    state.active = active && !ui.holds.0 && !ui.outside.report;
    state.typing = state.active;
    if !state.active {
        state.paste = None;
        ui.keyboard.clear();
        return;
    }

    let state = &mut *state;
    let standard = ButtonInput::default();
    let codes = ui.codes.as_deref().unwrap_or(&standard);
    let mut line = Line {
        field: &mut state.buffer,
        paste: &mut state.paste,
        limit: NAME_LIMIT,
    };
    line.poll_paste();
    for key in ui.keyboard.read().filter(|key| key.state.is_pressed()) {
        if matches!(key.logical_key, Key::Enter | Key::Escape) && !key.repeat {
            state.active = false;
            *line.paste = None;
            ui.focus.clear();
            ui.remembered.0 = None;
            break;
        }
        line.edit(key, codes, ui.clipboard.as_deref_mut());
    }
    if guild {
        if draft.guild_name != state.buffer.text() {
            state.buffer.text().clone_into(&mut draft.guild_name);
        }
    } else if client.name != state.buffer.text() {
        let before = actions::name_error(&client);
        state.buffer.text().clone_into(&mut client.name);
        if before != actions::name_error(&client) {
            client.revision = client.revision.wrapping_add(1);
        }
    }
}

fn paint(
    mut commands: Commands,
    mut fields: Query<(Entity, &mut Field, &mut BorderColor)>,
    fonts: Res<UiFonts>,
    mut focus: ResMut<InputFocus>,
    state: Res<NameFocus>,
) {
    let Ok((id, mut field, mut border)) = fields.single_mut() else {
        return;
    };
    if state.active && focus.get() != Some(id) {
        focus.set(id, FocusCause::Navigated);
    }
    let kit = Kit {
        fonts: &fonts,
        m: field.metrics,
        language: field.language,
    };
    let hint = field.hint;
    if field.track.sync(
        &mut commands,
        kit,
        &state.buffer,
        state.active,
        hint,
        tokens::GOLD,
    ) {
        *border = BorderColor::all(if state.active {
            tokens::GOLD
        } else {
            tokens::BORDER
        });
    }
}
