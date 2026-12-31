//! A card and its line in the bell share a destination.
use super::{ChatUi, Clicks, LobbyState, Notices, SocialHost, UiAsk, What, answer, reply};
use baylee_client_core::notices::About;
use baylee_client_core::settings_map;
use bevy::prelude::*;

/// A press on a notice, in the lane or in the bell's list.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(crate) enum NoticePress {
    /// A card's body: to what it is about.
    Open(u64),
    /// One of a card's buttons.
    Button(u64, usize),
    /// A card's cross.
    Close(u64),
    /// The cross of the Decks screen's Undo.
    CloseUndo,
    /// A line of the bell's list: to what it is about.
    Go(About),
    Decide(About, bool),
    Reply(u64),
    Send(u64),
    AllRead,
}

impl NoticePress {
    fn card(&self) -> Option<u64> {
        match self {
            Self::Open(id)
            | Self::Close(id)
            | Self::Button(id, _)
            | Self::Reply(id)
            | Self::Send(id) => Some(*id),
            Self::CloseUndo | Self::Go(_) | Self::Decide(..) | Self::AllRead => None,
        }
    }
}

fn read_here(notices: &Notices, commands: &mut Commands, id: u64) -> bool {
    if notices.on_glass
        && let Some(view) = &notices.drawn
        && notices.lane.up(false).any(|i| {
            i.id == id
                && matches!(
                    i.about,
                    About::Answer | About::Trouble | About::Ranked | About::Administration { .. }
                )
        })
        && let Some((_, card)) = notices.cards.get(&id)
    {
        card.read(commands, view.m);
        return true;
    }
    false
}
/// Leads to what a notice is about.
pub(super) fn go(
    about: &About,
    host: Option<&mut SocialHost>,
    ui: Option<&mut ChatUi>,
    lobby: Option<&mut LobbyState>,
) {
    if let Some(lobby) = lobby {
        if *about == About::Update {
            crate::lobby::table_settings::open_at(lobby, settings_map::Section::Updates);
        }
        if lobby.header_menu.is_some() {
            lobby.header_menu = None;
        }
    }
    let (Some(host), Some(ui)) = (host, ui) else {
        return;
    };
    match about {
        About::Chat(conv) => host.asks.push(UiAsk::Open(conv.clone())),
        About::FriendRequest(_) | About::GroupInvite(_) | About::TableInvite(_) | About::People => {
            host.asks.push(UiAsk::Drawer);
        }
        About::Devices => {
            crate::social::header_ask(host, ui, crate::lobby::ShellAsk::ChatPrivacy);
        }
        // The waiting table's card carries the lobby's own Return.
        About::MyTable
        | About::Ranked
        | About::Update
        | About::Answer
        | About::Trouble
        | About::Administration { .. } => {}
    }
}

pub(super) fn presses(
    mut commands: Commands,
    mut clicks: Clicks<NoticePress>,
    mut host: Option<ResMut<SocialHost>>,
    mut ui: Option<ResMut<ChatUi>>,
    mut lobby: Option<ResMut<LobbyState>>,
    mut notices: ResMut<Notices>,
) {
    let swept = notices.bypass_change_detection().swept.take();
    for press in clicks.read() {
        if swept.is_some() && press.card() == swept {
            continue;
        }
        match press {
            NoticePress::Reply(id) => {
                if let Some(ui) = ui.as_deref_mut() {
                    reply::begin(&notices, ui, id);
                }
            }
            NoticePress::Send(id) => {
                if let (Some(host), Some(ui)) = (host.as_deref_mut(), ui.as_deref_mut())
                    && ui.reply.as_ref().is_some_and(|r| r.id == id)
                {
                    answer(host, ui);
                }
            }
            NoticePress::Decide(about, accept) => {
                use baylee_client_core::social::Intent;
                if let Some(host) = host.as_deref_mut()
                    && host.machine().is_some_and(|m| !m.settled(&about))
                {
                    let intent = match about {
                        About::FriendRequest(tag) if accept => Intent::Accept { tag },
                        About::FriendRequest(tag) => Intent::Decline { tag },
                        About::GroupInvite(id) if accept => Intent::JoinGroup { id },
                        About::GroupInvite(id) => Intent::DeclineGroup { id },
                        About::TableInvite(id) => Intent::AnswerInvite { id, accept },
                        _ => continue,
                    };
                    host.act(intent);
                    if let Some(lobby) = lobby.as_deref_mut() {
                        lobby.header_menu = None;
                    }
                }
            }
            NoticePress::AllRead => {
                if let Some(lobby) = lobby.as_deref_mut() {
                    lobby.bell.read_all();
                }
                if let Some(host) = host.as_deref_mut()
                    && let Some(machine) = host.machine()
                {
                    let ids: Vec<_> = machine.waiting().map(|c| c.id.clone()).collect();
                    for id in ids {
                        host.act(baylee_client_core::social::Intent::MarkRead(id));
                    }
                }
            }
            NoticePress::Button(id, index) => {
                let intent = notices.lane.take(id).and_then(|item| match item.what {
                    What::Social(toast) => toast.actions.into_iter().nth(index).map(|(_, i)| i),
                    _ => None,
                });
                if let (Some(intent), Some(host)) = (intent, host.as_deref_mut()) {
                    host.act(intent);
                }
            }
            NoticePress::Open(id) => {
                if !read_here(&notices, &mut commands, id)
                    && let Some(item) = notices.lane.take(id)
                {
                    go(
                        &item.about,
                        host.as_deref_mut(),
                        ui.as_deref_mut(),
                        lobby.as_deref_mut(),
                    );
                }
            }
            NoticePress::Close(id) => {
                notices.lane.take(id);
            }
            NoticePress::CloseUndo => {
                if let Some(lobby) = lobby.as_deref_mut() {
                    lobby.undo = None;
                }
            }
            NoticePress::Go(about) => go(
                &about,
                host.as_deref_mut(),
                ui.as_deref_mut(),
                lobby.as_deref_mut(),
            ),
        }
    }
}
