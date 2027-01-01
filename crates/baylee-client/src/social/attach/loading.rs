//! Keep an empty list quiet for the first 150 milliseconds of a request.
use super::{ChatUi, Kind, LobbyState, SocialHost, replays};
use crate::lobby::{
    Mailbox,
    replays::{Online, ask_online},
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Status {
    #[default]
    Ready,
    Waiting,
    Skeleton,
    Failed,
    #[cfg(feature = "dev-control")]
    Empty,
}

#[derive(Default, Debug)]
pub(in crate::social) struct Loading {
    pub(super) status: Status,
    elapsed: std::time::Duration,
}

impl Loading {
    pub(in crate::social) fn active(&self) -> bool {
        self.status != Status::Ready
    }
    pub(super) fn status(&self) -> Status {
        self.status
    }

    pub(super) fn wait(&mut self, delta: std::time::Duration) {
        self.elapsed = self.elapsed.saturating_add(delta);
        if self.elapsed.as_millis() >= 150 {
            self.status = Status::Skeleton;
        }
    }
}

pub(super) fn update(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    lobby: Option<ResMut<LobbyState>>,
    mailbox: Option<Res<Mailbox>>,
    time: Res<Time<Real>>,
) {
    if ui.share.is_none() || !matches!(ui.links.status, Status::Waiting | Status::Skeleton) {
        return;
    }
    let (Some(mut lobby), Some(mailbox), Some(m)) = (
        lobby,
        mailbox,
        host.bypass_change_detection().machine.as_mut(),
    ) else {
        return;
    };
    if m.me().gateway.is_empty()
        || m.composer()
            .suggestions()
            .is_none_or(|s| s.kind != Kind::Replay)
    {
        return;
    }
    if ui.links.elapsed.is_zero() {
        if let Some(offset) = ui.share.as_ref().and_then(|s| s.page) {
            ask_online(&mut lobby, &mailbox, offset);
        } else if matches!(lobby.replays.online, Online::Unasked | Online::Missed) {
            ask_online(&mut lobby, &mailbox, 0);
        }
    }
    match lobby.replays.online {
        Online::Asking(_) => ui.links.wait(time.delta()),
        Online::Read => {
            ui.links.wait(time.delta());
            replays::poll(&mut host, &mut ui, &lobby);
        }
        Online::Missed | Online::Unasked => ui.links.status = Status::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skeleton_waits_for_a_slow_reply() {
        let mut load = Loading {
            status: Status::Waiting,
            ..default()
        };
        load.wait(std::time::Duration::from_millis(149));
        assert_eq!(load.status(), Status::Waiting);
        load.wait(std::time::Duration::from_millis(1));
        assert_eq!(load.status(), Status::Skeleton);
    }
}
