//! Native shell focus, pointer and shortcut handling. A placement click
//! belongs to one surface even on the frame that a sheet closes.

use baylee_client_kit::controls::{self, Disabled};
use baylee_client_table::{
    shellkit::{
        KitHolds,
        focus::{Activated, Current, Stop, TabOrder},
        pointer::Clickable,
    },
    ui_button::{Clicks, UiButton},
};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Command as Intent, Notice, People};
use bevy::{
    ecs::system::SystemParam,
    input::keyboard::{Key, KeyboardInput},
    picking::hover::HoverMap,
    prelude::*,
};

use uuid::Uuid;

use crate::{ToggleMusic, chat::WorldChatFocus, projection::npc, shell::Surface};

pub(crate) const ORDER: TabOrder = TabOrder {
    name: "adventure",
    stops: &[
        "people",
        "cut-before",
        "cut-after",
        "skin",
        "hair",
        "eyes",
        "cloak",
        "deck-before",
        "deck-after",
        "rotate",
        "zoom",
        "enter",
        "interact",
        "journal",
        "character",
        "inventory",
        "party",
        "map",
        "chat-zone",
        "chat-party",
        "chat-log",
        "chat-minimize",
        "chat-write",
        "chat-send",
        "chat-latest",
        "answer",
        "decline",
        "quests",
        "offers",
        "equipment",
        "trade",
        "barter",
        "confirm",
        "reject",
        "invite",
        "leave",
        "close",
        "music",
        "exit",
    ],
    modal: false,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Panel {
    #[default]
    None,
    Journal,
    Inventory,
    Party,
    Map,
    Barter(Uuid),
}

impl Panel {
    pub(crate) fn shortcut(self) -> &'static str {
        match self {
            Self::Inventory => "I",
            Self::Journal => "J",
            Self::Party => "P",
            Self::Map => "M",
            Self::None | Self::Barter(_) => "",
        }
    }

    fn for_key(key: &Key) -> Option<Self> {
        let Key::Character(letter) = key else {
            return None;
        };
        [Self::Journal, Self::Inventory, Self::Party, Self::Map]
            .into_iter()
            .find(|panel| letter.eq_ignore_ascii_case(panel.shortcut()))
    }
}

#[derive(Resource, Default)]
pub(crate) struct Draft {
    pub(crate) panel: Panel,
    pub(crate) message: Option<Notice>,
    expires: f64,
    members: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Dye {
    Skin,
    Hair,
    Eyes,
    Cloak,
}

impl Dye {
    pub(crate) fn stop(self) -> &'static str {
        match self {
            Self::Skin => "skin",
            Self::Hair => "hair",
            Self::Eyes => "eyes",
            Self::Cloak => "cloak",
        }
    }
}

#[derive(Component, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    People(People),
    Dye(Dye, u8),
    Haircut(bool),
    Starter(bool),
    Rotate,
    Zoom,
    Enter,
    Open(Panel),
    Close,
    Music,
    Exit,
    Send(Intent),
}

pub(crate) fn button(id: &'static str, action: Action) -> impl Bundle {
    (UiButton, Clickable, Stop::new(ORDER.name, id), action)
}

pub(crate) fn choice(id: &'static str, i: u8, selected: bool, action: Action) -> impl Bundle {
    (
        UiButton,
        Clickable,
        Stop::item(ORDER.name, id, i),
        Current(selected),
        action,
    )
}

fn cycle(current: u8, forward: bool, count: u8) -> u8 {
    if forward {
        (current % count + 1) % count
    } else {
        (current % count + count - 1) % count
    }
}

fn edit(client: &mut WorldClient, action: Action) {
    let avatar = &mut client.appearance;
    match action {
        Action::People(people) => avatar.people = people,
        Action::Dye(dye, index) => match dye {
            Dye::Skin => avatar.skin = index,
            Dye::Hair => avatar.hair = index,
            Dye::Eyes => avatar.eyes = index,
            Dye::Cloak => avatar.cloak = index,
        },
        Action::Haircut(next) => avatar.style = cycle(avatar.style, next, 4),
        Action::Starter(next) => client.starter = cycle(client.starter, next, 3),
        Action::Rotate => {
            client.preview_yaw =
                (client.preview_yaw + std::f32::consts::FRAC_PI_4) % std::f32::consts::TAU;
        }
        Action::Zoom => client.preview_zoom = if client.preview_zoom > 1.5 { 1.0 } else { 2.0 },
        Action::Enter => {
            let appearance = *avatar;
            client.send(Intent::Create {
                appearance,
                starter: client.starter,
            });
        }
        _ => {}
    }
}

impl Draft {
    fn sync(&mut self, client: &mut WorldClient, now: f64) {
        if let Some(message) = client.notice.take() {
            self.message = Some(message);
            self.expires = now + 4.0;
        } else if now >= self.expires {
            self.message = None;
        }
        let Some(view) = client
            .view
            .as_deref()
            .filter(|_| client.phase == Phase::Exploring)
        else {
            self.panel = Panel::None;
            client.dialogue = None;
            return;
        };
        if self.members != view.party.len() {
            self.members = view.party.len();
            if self.message == Some(Notice::Invited) {
                self.message = None;
            }
        }
        if let Panel::Barter(with) = self.panel
            && (view.trade.is_some()
                || !view
                    .party
                    .iter()
                    .any(|m| m.id == with && m.zone == view.me.zone))
        {
            self.panel = Panel::Party;
        }
        if view.battling || view.paused || view.proposal.is_some() {
            self.panel = Panel::None;
            client.dialogue = None;
        } else if let Some(id) = client.dialogue {
            if npc(view, id).is_some() {
                self.panel = Panel::None;
            } else {
                client.dialogue = None;
            }
        }
    }

    fn perform(&mut self, client: &mut WorldClient, action: Action) {
        match action {
            Action::Exit => client.exit = true,
            Action::Close => {
                client.dialogue = None;
                self.panel = Panel::None;
            }
            action if client.phase == Phase::Editor => edit(client, action),
            Action::Open(panel) if client.phase == Phase::Exploring => {
                client.dialogue = None;
                self.panel = panel;
            }
            Action::Send(intent) if client.phase == Phase::Exploring => {
                if matches!(
                    intent,
                    Intent::Accept(_) | Intent::Complete(_) | Intent::Challenge(_)
                ) {
                    client.dialogue = None;
                }
                client.send(intent);
            }
            _ => {}
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct Controls<'w, 's> {
    roots: Query<'w, 's, Entity, With<Surface>>,
    hover: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    clicks: Clicks<'w, 's, Action>,
    stops: Query<'w, 's, &'static Action, Without<Disabled>>,
    activated: MessageReader<'w, 's, Activated>,
    keyboard: MessageReader<'w, 's, KeyboardInput>,
    keys: Option<Res<'w, ButtonInput<Key>>>,
    chat: Res<'w, WorldChatFocus>,
    holds: Res<'w, KitHolds>,
    toggle: MessageWriter<'w, ToggleMusic>,
}

pub(crate) fn handle(
    client: Option<ResMut<WorldClient>>,
    time: Res<Time>,
    mut draft: ResMut<Draft>,
    mut controls: Controls,
) {
    let mut clicks = controls.clicks.read();
    let mut escape = false;
    let mut shortcut = None;
    for event in controls
        .keyboard
        .read()
        .filter(|key| key.state.is_pressed() && !key.repeat)
    {
        escape |= event.logical_key == Key::Escape;
        shortcut = shortcut.or_else(|| Panel::for_key(&event.logical_key));
    }
    let pressed = controls
        .activated
        .read()
        .filter(|event| event.by_key)
        .filter_map(|event| controls.stops.get(event.entity).ok().cloned());
    clicks.extend(pressed);
    let Some(mut client) = client.filter(|c| !matches!(c.phase, Phase::Off | Phase::Duel)) else {
        if draft.panel != Panel::None || draft.message.is_some() || draft.members != 0 {
            *draft = Draft::default();
        }
        return;
    };
    draft.sync(&mut client, time.elapsed_secs_f64());
    let modal = client.dialogue.is_some() || draft.panel != Panel::None;
    let hovered = controls.roots.iter().any(|root| {
        controls::hovered_has_ancestor(root, controls.hover.as_deref(), &controls.parents)
    });
    let busy = client.phase != Phase::Exploring
        || client
            .view
            .as_ref()
            .is_none_or(|v| v.battling || v.paused || v.proposal.is_some());
    client.blocked = busy
        || hovered
        || modal
        || !clicks.is_empty()
        || controls.holds.0
        || controls.chat.typing
        || controls.chat.hovered;
    if controls.holds.0 || controls.chat.typing {
        return;
    }
    if escape {
        if let Some(check) = client.view.as_ref().and_then(|v| v.proposal)
            && client.phase == Phase::Exploring
        {
            client.send(Intent::Ready {
                check: check.id,
                accept: false,
            });
        } else {
            draft.perform(
                &mut client,
                if modal { Action::Close } else { Action::Exit },
            );
        }
        return;
    }
    if let Some(panel) = shortcut
        && !busy
        && clicks.is_empty()
        && client.dialogue.is_none()
        && !controls.keys.as_ref().is_some_and(|keys| {
            keys.any_pressed([Key::Control, Key::Alt, Key::Super, Key::Meta, Key::Shift])
        })
    {
        client.blocked = true;
        draft.panel = if panel == draft.panel {
            Panel::None
        } else {
            panel
        };
    }
    for action in clicks {
        if action == Action::Music {
            controls.toggle.write(ToggleMusic);
        } else {
            draft.perform(&mut client, action);
        }
    }
}
