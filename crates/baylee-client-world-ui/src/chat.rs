//! Adventure has its own transient channels. The realm alone echoes a sent
//! line. Closing a visit drops even unsent text and outstanding clipboard reads.
mod composer;
mod feed;
mod insert;
pub(crate) mod links;
mod motion;
mod panel;
mod placement;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use baylee_client_core::textbuf::TextBuffer;
use baylee_client_kit::{controls, scroll};
use baylee_client_table::{
    outside::OuterKeys,
    shellkit::{
        KitHolds,
        focus::{Activated, FocusSystems, Remembered},
    },
    ui_button::Clicks,
};
use baylee_world_client_core::{Phase, WorldClient, WorldUiSet};
use baylee_world_protocol::{ChatChannel, Command as Intent, Notice, Snapshot, Zone, valid_chat};
use bevy::{
    ecs::system::SystemParam,
    input::keyboard::{Key, KeyboardInput},
    input_focus::{InputFocus, InputFocusVisible},
    picking::hover::HoverMap,
    prelude::*,
};
use uuid::Uuid;

use crate::input::{self, Draft, Panel};

pub(crate) struct WorldChatPlugin;

impl Plugin for WorldChatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chat>()
            .add_observer(insert::secondary)
            .init_resource::<WorldChatFocus>()
            .init_resource::<InputFocus>()
            .init_resource::<InputFocusVisible>()
            .init_resource::<Remembered>()
            .add_systems(
                Update,
                (
                    handle
                        .after(FocusSystems)
                        .after(scroll::scroll_lists)
                        .before(input::handle),
                    panel::draw.after(input::handle),
                )
                    .in_set(WorldUiSet),
            )
            .add_systems(
                PostUpdate,
                (crate::line::reveal_caret, feed::clamp_bottom).after(bevy::ui::UiSystems::Layout),
            );
    }
}

/// Includes the input that dismissed the editor, so the same Escape cannot
/// also leave Adventure. Hover owns the wheel even at a transcript boundary.
#[derive(Resource, Default)]
pub(crate) struct WorldChatFocus {
    pub(crate) typing: bool,
    pub(crate) hovered: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Zone,
    Party,
    Guild,
    Whisper,
    Log,
}

impl From<ChatChannel> for Tab {
    fn from(channel: ChatChannel) -> Self {
        match channel {
            ChatChannel::Zone => Self::Zone,
            ChatChannel::Party => Self::Party,
            ChatChannel::Guild => Self::Guild,
            ChatChannel::Whisper(_) => Self::Whisper,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Action {
    Open(Tab),
    Fold,
    Write,
    Send,
    Latest,
}

#[derive(Resource, Default)]
struct Chat {
    placement: placement::Placement,
    owner: Option<Uuid>,
    zone: Option<Zone>,
    party: Vec<Uuid>,
    guild: Vec<Uuid>,
    tab: Tab,
    channel: ChatChannel,
    whisper: Option<Uuid>,
    contacts: VecDeque<(Uuid, String)>,
    folded: bool,
    typing: bool,
    drafts: [TextBuffer; 4],
    paste: Option<bevy::clipboard::ClipboardRead>,
    unread: [bool; 5],
    received: u64,
    logged: u64,
}

impl Chat {
    fn draft(&self) -> &TextBuffer {
        &self.drafts[Tab::from(self.channel) as usize]
    }

    fn draft_mut(&mut self) -> &mut TextBuffer {
        &mut self.drafts[Tab::from(self.channel) as usize]
    }

    fn can_write(&self) -> bool {
        match self.channel {
            ChatChannel::Zone => true,
            ChatChannel::Party => !self.party.is_empty(),
            ChatChannel::Guild => !self.guild.is_empty(),
            ChatChannel::Whisper(id) => self.whisper == Some(id),
        }
    }

    fn select(&mut self, tab: Tab) {
        if tab == Tab::Whisper && self.whisper.is_none() {
            return;
        }
        self.tab = tab;
        self.folded = false;
        self.typing = false;
        self.paste = None;
        match tab {
            Tab::Zone => self.channel = ChatChannel::Zone,
            Tab::Party => self.channel = ChatChannel::Party,
            Tab::Guild => self.channel = ChatChannel::Guild,
            Tab::Whisper => {
                if let Some(id) = self.whisper {
                    self.channel = ChatChannel::Whisper(id);
                }
            }
            Tab::Log => {}
        }
    }

    fn select_whisper(&mut self, id: Uuid, name: String) {
        self.remember(id, name);
        if self.whisper != Some(id) {
            self.drafts[Tab::Whisper as usize].clear();
        }
        self.whisper = Some(id);
        self.select(Tab::Whisper);
        self.typing = true;
    }

    fn remember(&mut self, id: Uuid, name: String) {
        self.contacts.retain(|(known, _)| *known != id);
        self.contacts.push_back((id, name));
        if self.contacts.len() > 100
            && let Some(oldest) = self
                .contacts
                .iter()
                .position(|(id, _)| Some(*id) != self.whisper)
        {
            self.contacts.remove(oldest);
        }
    }

    fn contact(&self, id: Uuid) -> Option<&str> {
        self.contacts
            .iter()
            .find(|(known, _)| *known == id)
            .map(|(_, name)| name.as_str())
    }

    fn recipient(&self) -> Option<&str> {
        self.whisper.and_then(|id| self.contact(id))
    }

    /// A draft is for a particular audience, including across modal sheets.
    /// A new member must never silently receive a message begun before joining.
    fn observe(&mut self, client: &WorldClient, view: &Snapshot) {
        if self.owner != Some(view.me.id) {
            *self = Self {
                owner: Some(view.me.id),
                ..default()
            };
        }
        if self.zone != Some(view.me.zone) {
            self.zone = Some(view.me.zone);
            self.reset_channel(ChatChannel::Zone);
        }
        if self
            .party
            .iter()
            .copied()
            .ne(view.party.iter().map(|m| m.id))
        {
            self.party.clear();
            self.party.extend(view.party.iter().map(|m| m.id));
            self.reset_channel(ChatChannel::Party);
        }
        let guild = client.guild.as_ref().and_then(|state| state.guild.as_ref());
        let audience = || {
            guild
                .into_iter()
                .flat_map(|g| std::iter::once(g.id).chain(g.members.iter().map(|member| member.id)))
        };
        if self.guild.iter().copied().ne(audience()) {
            self.guild.clear();
            self.guild.extend(audience());
            self.reset_channel(ChatChannel::Guild);
        }
        let count = client.chat_received.saturating_sub(self.received) as usize;
        for line in client
            .chat
            .iter()
            .skip(client.chat.len().saturating_sub(count))
        {
            if line.author != view.me.id {
                self.unread[Tab::from(line.channel) as usize] = true;
                if matches!(line.channel, ChatChannel::Whisper(target) if target == view.me.id) {
                    self.remember(line.author, line.name.clone());
                    self.whisper.get_or_insert(line.author);
                }
            }
        }
        if client.log_received > self.logged && self.logged != 0 {
            self.unread[Tab::Log as usize] = true;
        }
        self.received = client.chat_received;
        self.logged = client.log_received;
    }

    fn reset_channel(&mut self, channel: ChatChannel) {
        let index = Tab::from(channel) as usize;
        self.drafts[index].clear();
        self.unread[index] = false;
        if self.channel == channel {
            self.paste = None;
        }
    }

    fn send(&mut self, client: &mut WorldClient) {
        if !self.can_write() || self.tab != Tab::from(self.channel) || self.folded {
            return;
        }
        let text = self.draft().text().trim();
        if text.is_empty() {
            self.typing = false;
        } else if valid_chat(text) {
            let queued = client.outbox.len();
            client.send(Intent::Chat {
                channel: self.channel,
                text: text.to_owned(),
            });
            if client.outbox.len() > queued {
                self.draft_mut().clear();
                self.typing = false;
            }
        } else {
            client.notice = Some(Notice::ChatInvalid);
        }
    }
}

fn visible(client: &WorldClient, draft: &Draft) -> bool {
    client.phase == Phase::Exploring
        && !client.deck_builder
        && matches!(
            draft.panel,
            Panel::None | Panel::Inventory | Panel::Market | Panel::Barter(_)
        )
        && draft.menu.is_none()
        && (client.dialogue.is_none()
            || client
                .view
                .as_deref()
                .is_some_and(|view| crate::hud::inventory::shopping(view, client.dialogue)))
        && client.social.is_none()
        && client
            .view
            .as_ref()
            .is_some_and(|v| !v.battling && !v.paused)
}

#[derive(SystemParam)]
struct Controls<'w, 's> {
    grips: Query<
        'w,
        's,
        (
            &'static placement::Grip,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    scale: Res<'w, UiScale>,
    roots: Query<'w, 's, Entity, With<panel::Root>>,
    hover: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    clicks: Clicks<'w, 's, Action>,
    actions: Query<'w, 's, &'static Action>,
    activated: MessageReader<'w, 's, Activated>,
    keys: MessageReader<'w, 's, KeyboardInput>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    codes: Option<Res<'w, ButtonInput<KeyCode>>>,
    clipboard: Option<ResMut<'w, bevy::clipboard::Clipboard>>,
    holds: Res<'w, KitHolds>,
    outside: Res<'w, OuterKeys>,
    focus: ResMut<'w, InputFocus>,
    ring: Res<'w, InputFocusVisible>,
    remembered: ResMut<'w, Remembered>,
    transcript:
        Query<'w, 's, (&'static mut ScrollPosition, &'static ComputedNode), With<feed::List>>,
}

impl Controls<'_, '_> {
    fn drag(&self, placement: &mut placement::Placement) -> bool {
        let captured = placement.drag.is_some();
        let Some(mouse) = self
            .mouse
            .as_deref()
            .filter(|m| m.pressed(MouseButton::Left))
        else {
            placement.drag = None;
            return captured;
        };
        let Ok(window) = self.windows.single() else {
            placement.drag = None;
            return captured;
        };
        let Some(cursor) = baylee_client_kit::scale::cursor(window, Some(&self.scale)) else {
            placement.drag = None;
            return captured;
        };
        if mouse.just_pressed(MouseButton::Left) {
            // A press and a cursor move can arrive in the same frame.
            // Hit test the rendered grip directly, before the next hover pass.
            let physical = cursor * self.scale.0 * window.scale_factor();
            if let Some((&grip, _, _)) = self
                .grips
                .iter()
                .find(|(_, node, pose)| node.contains_point(**pose, physical))
            {
                placement.begin(grip, cursor);
            }
        } else {
            placement.update(cursor);
        }
        placement.drag.is_some()
    }

    fn writing(&self) -> bool {
        self.focus.get().and_then(|e| self.actions.get(e).ok()) == Some(&Action::Write)
    }

    fn blur(&mut self) {
        if self.writing() {
            self.focus.clear();
            self.remembered.0 = None;
        }
    }

    fn latest(&mut self) {
        if let Ok((mut scroll, node)) = self.transcript.single_mut() {
            scroll.y = feed::end(node);
        }
    }

    fn scroll(&mut self, pages: f32) {
        if let Ok((mut scroll, node)) = self.transcript.single_mut() {
            scroll.y = scroll::scrolled(
                scroll.y,
                pages * node.size().y * node.inverse_scale_factor() * 0.9,
                node.size().y,
                node.content_size().y,
                node.inverse_scale_factor(),
            );
        }
    }
}

#[allow(clippy::too_many_lines, reason = "one chat frame, read top to bottom")]
fn handle(
    client: Option<ResMut<WorldClient>>,
    draft: Res<Draft>,
    mut chat: ResMut<Chat>,
    mut capture: ResMut<WorldChatFocus>,
    mut ui: Controls,
) {
    *capture = default();
    let mut presses = ui.clicks.read();
    // A mouse click also gives a stop focus. Only a *visible* keyboard
    // ring reserves Enter for that stop on the following frame.
    let walking = ui.ring.0 && ui.focus.get().is_some();
    for event in ui.activated.read().filter(|e| e.by_key) {
        if let Ok(&action) = ui.actions.get(event.entity)
            && (walking || ui.focus.get() != Some(event.entity))
        {
            presses.push(action);
        }
    }
    let Some(mut client) = client.filter(|c| matches!(c.phase, Phase::Exploring | Phase::Duel))
    else {
        if chat.owner.is_some() {
            *chat = default();
        }
        ui.blur();
        ui.keys.clear();
        return;
    };
    if let Some(view) = client.view.as_deref() {
        chat.observe(&client, view);
    }
    capture.typing = chat.typing;
    if !visible(&client, &draft) || ui.holds.0 || ui.outside.report {
        chat.placement.drag = None;
        chat.typing = false;
        chat.paste = None;
        ui.blur();
        ui.keys.clear();
        return;
    }
    let over_sheet = draft.panel != Panel::None || client.dialogue.is_some();
    let drag = (!over_sheet || chat.typing) && ui.drag(&mut chat.placement);
    capture.hovered = drag
        || !presses.is_empty()
        || ui
            .roots
            .iter()
            .any(|root| controls::hovered_has_ancestor(root, ui.hover.as_deref(), &ui.parents));
    let clicked_away = !capture.hovered
        && ui
            .mouse
            .as_ref()
            .is_some_and(|m| m.just_pressed(MouseButton::Left));
    // The modal focus scope can return focus to a slot between secondary
    // press and release. Keep the composer alive for the entire gesture.
    chat.typing =
        (ui.writing() || (chat.typing && over_sheet)) && !clicked_away && chat.can_write();
    if let Some((id, name)) = client
        .whisper
        .take()
        .filter(|(id, _)| Some(*id) != chat.owner)
    {
        chat.select_whisper(id, name);
    }
    for action in presses {
        match action {
            Action::Open(tab) => {
                let linking = chat.typing && over_sheet;
                chat.select(tab);
                if linking && tab != Tab::Log && chat.can_write() {
                    chat.typing = true;
                }
            }
            Action::Fold => {
                chat.folded = !chat.folded;
                chat.typing = false;
            }
            Action::Write => chat.typing = chat.can_write(),
            Action::Send => chat.send(&mut client),
            Action::Latest => ui.latest(),
        }
    }
    capture.typing |= chat.typing;
    if chat.typing {
        chat.line().poll_paste();
    }
    let mut pages = 0.;
    let standard = ButtonInput::default();
    let codes = ui.codes.as_deref().unwrap_or(&standard);
    for key in ui.keys.read().filter(|key| key.state.is_pressed()) {
        match key.logical_key {
            Key::Enter if !key.repeat && chat.typing => chat.send(&mut client),
            Key::Enter
                if !key.repeat
                    && !walking
                    && !draft.selection.barter.typing()
                    && chat.can_write() =>
            {
                chat.folded = false;
                chat.tab = chat.channel.into();
                chat.typing = true;
            }
            Key::Escape if !key.repeat && chat.typing => chat.typing = false,
            Key::PageUp if chat.typing || capture.hovered => pages -= 1.,
            Key::PageDown if chat.typing || capture.hovered => pages += 1.,
            _ if chat.typing => chat.line().edit(key, codes, ui.clipboard.as_deref_mut()),
            _ => {}
        }
        capture.typing |= chat.typing;
    }
    if pages != 0. {
        ui.scroll(pages);
    }
    if !chat.typing {
        chat.paste = None;
        ui.blur();
    }
}
