//! Carry just the two table switches across gateways. A new gateway still
//! owns its whisper and friend-request settings.
use super::{HttpTag, Method, SocialHost, transport, wire::SocialSettings};
use baylee_client_core::prefs::TableSharing;
use bevy::prelude::ResMut;

#[derive(Default)]
pub(super) struct Sharing {
    account: Option<TableSharing>,
    save: bool,
    send: bool,
}

impl Sharing {
    pub(super) fn choose(&mut self, settings: SocialSettings) {
        self.account = Some(TableSharing {
            share_table: settings.share_table,
            friend_watch: settings.friend_watch,
        });
        self.save = true;
    }

    /// Take an older account's first pair once. Thereafter a gateway may
    /// report a withdrawal from another device, but cannot enable sharing.
    pub(super) fn receive(&mut self, settings: &mut SocialSettings, first: bool) {
        if let Some(account) = self.account {
            settings.share_table = account.share_table && (first || settings.share_table);
            settings.friend_watch = account.friend_watch && (first || settings.friend_watch);
        } else {
            self.choose(*settings);
        }
        self.send |= first;
    }

    fn outgoing(&mut self, mut settings: SocialSettings) -> Option<SocialSettings> {
        let account = self.account?;
        if !std::mem::take(&mut self.send) {
            return None;
        }
        settings.share_table = account.share_table;
        settings.friend_watch = account.friend_watch;
        Some(settings)
    }
}

/// Before processing incoming frames, load the account copy or save an edit.
/// After the first snapshot on each connection, put the merged settings back
/// through the same route as a change in Privacy.
pub(in crate::social) fn sync(host: &mut SocialHost, prefs: &mut ResMut<crate::prefs::Prefs>) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    let sharing = &mut bridge.sharing;
    if std::mem::take(&mut sharing.save) {
        if prefs.all().sharing != sharing.account {
            prefs.edit().sharing = sharing.account;
        }
    } else {
        sharing.account = prefs.all().sharing;
    }
    if bridge.game_welcomed
        && !bridge.session.token.is_empty()
        && let Some(settings) = sharing.outgoing(bridge.game.settings)
        && let Ok(body) = serde_json::to_value(settings)
    {
        transport::request(
            &host.mailbox,
            &bridge.session.gateway,
            &bridge.session.token,
            HttpTag::Settings,
            Method::Put,
            "/social/settings",
            Some(&body),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::prefs::Preferences;

    #[test]
    fn one_pair_travels_with_the_account_without_changing_other_settings() {
        for share_table in [false, true] {
            for friend_watch in [false, true] {
                let mut first = Sharing::default();
                let mut old = SocialSettings {
                    share_table,
                    friend_watch,
                    ..Default::default()
                };
                first.receive(&mut old, true);
                let prefs = Preferences {
                    sharing: first.account,
                    ..Default::default()
                };
                let saved = serde_json::from_str(&prefs.to_json()).unwrap();
                let mut next = Sharing {
                    account: Preferences::from_account(saved).sharing,
                    ..Default::default()
                };
                let mut other = SocialSettings {
                    requests_open: false,
                    share_table: !share_table,
                    friend_watch: !friend_watch,
                    ..Default::default()
                };
                next.receive(&mut other, true);
                assert_eq!(
                    (other.share_table, other.friend_watch),
                    (share_table, friend_watch)
                );
                assert!(!other.requests_open);
                assert_eq!(next.outgoing(other), Some(other));
                assert_eq!(next.outgoing(other), None);
                next.receive(&mut other, false);
                assert_eq!(next.outgoing(other), None);
                next.receive(&mut other, true);
                assert_eq!(next.outgoing(other), Some(other));
            }
        }
    }
}
