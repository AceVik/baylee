//! Account-password handoff and off-thread vault startup. A failed unlock is
//! never the absence of keys. Guests and the page of a gateway use memory only
//! ([`memory_only`]); Baylee's own page keeps its archive at Central alone.

use baylee_client_core::lobby::LobbyRequest;
use zeroize::Zeroizing;

use super::{SocialHost, social};
use crate::lobby::LobbyState;

/// Short-lived authentication material. Never serialized or printed.
pub(crate) struct Login {
    gateway: String,
    token: Option<String>,
    password: Zeroizing<String>,
    previous: Option<Zeroizing<String>>,
    created: web_time::Instant,
}

impl std::fmt::Debug for Login {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Login([redacted])")
    }
}

impl Login {
    /// For `gateway`, by `gateway_list::same`.
    pub(crate) fn is_for(&self, gateway: &str) -> bool {
        baylee_client_core::lobby::gateway_list::same(&self.gateway, gateway)
    }

    pub(crate) fn from_request(gateway: &str, request: &LobbyRequest) -> Option<Self> {
        // The page of a gateway keeps no vault, so it keeps no password either.
        if !crate::lobby::central::here() {
            return None;
        }
        let (password, previous) = match request {
            LobbyRequest::LogIn { password, .. } => (password, None),
            LobbyRequest::ChangePassword {
                password,
                new_password,
                ..
            } => (new_password, Some(Zeroizing::new(password.clone()))),
            _ => return None,
        };
        Some(Self {
            gateway: gateway.trim_end_matches('/').to_string(),
            token: None,
            password: Zeroizing::new(password.clone()),
            previous,
            created: web_time::Instant::now(),
        })
    }

    pub(crate) fn accept(&mut self, token: &str) {
        self.token = Some(token.to_string());
    }
}

/// Whether this session's chat lives and ends with the client.
pub(super) fn memory_only(session: &super::Session) -> bool {
    session.guest || !crate::lobby::central::here()
}

pub(crate) fn discard_stale_login(lobby: &mut LobbyState) {
    if lobby.vault_login.as_ref().is_some_and(|l| {
        l.created.elapsed().as_secs() > 120
            || !l.is_for(&lobby.gateway)
            || l.token
                .as_deref()
                .is_some_and(|t| Some(t) != lobby.lobby.token())
    }) {
        lobby.vault_login = None;
    }
}

/// The worker's lifecycle, with passwords owned by its job rather than ECS.
#[derive(Default)]
pub(crate) struct Access {
    pub(crate) prefs: social::ChatPrefs,
    pub(crate) attempted: bool,
    pub(crate) error: Option<Error>,
    central: Option<crate::lobby::central::Handle>,
    sync: Option<std::sync::Arc<worker::central::SyncState>>,
    ack: AckGate,
    job: Option<Job>,
    /// A restore that came back without a chat is not started again before
    /// this `now_ms`; zero when none did.
    busy_until: u64,
    /// The wait the next such restore gets, in milliseconds: zero until one
    /// failed, then doubling to `worker::BUSY_WAIT_MAX_MS` or, for what heals
    /// more slowly, `worker::FAILED_WAIT_MAX_MS`.
    busy_wait: u64,
}

impl Access {
    pub(crate) fn reject_transport(&mut self, now: u64) {
        self.attempted = true;
        self.came_back(Error::SignedOut, now);
    }

    pub(crate) fn clear_sync(&mut self) {
        self.sync = None;
        self.ack = AckGate::default();
    }

    pub(crate) fn snapshot_owner(&self) -> Option<std::sync::Arc<worker::central::SyncState>> {
        self.sync.clone()
    }

    /// The account's own folder on this device, once its chat is open.
    pub(crate) fn folder(&self) -> Option<std::path::PathBuf> {
        self.sync.as_ref()?.folder()
    }

    /// Return true when a Central chat ACK was retained until its manifest is durable.
    pub(crate) fn defer_ack(&mut self, upto: u64) -> bool {
        let Some(sync) = &self.sync else {
            return false;
        };
        self.ack.hold(upto, sync.generation());
        sync.queue(false);
        true
    }

    pub(crate) fn ready_ack(&self) -> Option<u64> {
        self.ack.ready(self.sync.as_ref()?.acknowledged()?)
    }

    pub(crate) fn sent_ack(&mut self, upto: u64) {
        self.ack.sent(upto);
    }

    pub(crate) fn sync_status(&self) -> Option<SyncStatus> {
        self.sync.as_ref().map(|sync| sync.status())
    }

    pub(crate) fn is_central(&self) -> bool {
        self.central.is_some()
    }
}

/// An ACK covers every completed disk effect before it, including the full device state.
#[derive(Default)]
struct AckGate(Option<(u64, u64)>);

impl AckGate {
    fn hold(&mut self, upto: u64, generation: u64) {
        if self.0.is_none_or(|(prior, _)| upto >= prior) {
            self.0 = Some((upto, generation));
        }
    }
    fn ready(&self, uploaded: u64) -> Option<u64> {
        self.0
            .filter(|(_, generation)| *generation <= uploaded)
            .map(|(upto, _)| upto)
    }
    fn sent(&mut self, upto: u64) {
        if self.0.is_some_and(|(pending, _)| pending == upto) {
            self.0 = None;
        }
    }
}

/// Local progress, never a claim that an offline device's pending writes were uploaded.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SyncStatus {
    Pending,
    Failed,
    Saved,
}

impl SyncStatus {
    pub(crate) const fn phrase(self) -> social::ChatPhrase {
        match self {
            Self::Pending => social::ChatPhrase::ArchivePending,
            Self::Failed => social::ChatPhrase::ArchiveFailed,
            Self::Saved => social::ChatPhrase::ArchiveSaved,
        }
    }
}
use worker::Job;
pub(crate) use worker::{Choice, Error};
mod worker;
pub(crate) use worker::{begin, follow};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delivery_ack_waits_for_its_complete_snapshot_and_survives_failed_send() {
        let mut gate = AckGate::default();
        gate.hold(10, 5);
        assert_eq!(
            gate.ready(4),
            None,
            "failed/unacknowledged upload cannot discard the inbox"
        );
        assert_eq!(gate.ready(5), Some(10));
        assert_eq!(
            gate.ready(5),
            Some(10),
            "socket failure retains the pending ACK"
        );
        gate.hold(11, 6);
        gate.sent(10);
        assert_eq!(
            gate.ready(5),
            None,
            "an older completed upload cannot release a newer delivery"
        );
        assert_eq!(gate.ready(6), Some(11));
        gate.sent(11);
        assert_eq!(gate.ready(u64::MAX), None);
    }
    #[test]
    fn only_auth_requests_supply_redacted_one_shot_credentials() {
        assert!(Login::from_request("https://example.test", &LobbyRequest::ListDecks).is_none());
        let mut login = Login::from_request(
            "https://example.test/",
            &LobbyRequest::LogIn {
                username: "alice".into(),
                password: "secret".into(),
            },
        )
        .unwrap();
        assert!(login.token.is_none());
        assert!(!format!("{login:?}").contains("secret"));
        login.accept("accepted-token");
        assert_eq!(login.token.as_deref(), Some("accepted-token"));
        assert_eq!(login.gateway, "https://example.test");
    }

    /// A sign-in at the live gateway is for a session there by either
    /// address. (A Central sign-in hands the chat no password any more.)
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn a_login_is_for_the_live_gateway_by_either_address() {
        use baylee_client_core::lobby::gateway_list::{KEYED, PINNED};
        let login = Login::from_request(
            PINNED,
            &LobbyRequest::LogIn {
                username: "alice".into(),
                password: "secret".into(),
            },
        )
        .unwrap();
        assert!(login.is_for(PINNED));
        assert!(login.is_for(KEYED));
        assert!(login.is_for(&format!("{KEYED}/")));
        assert!(!login.is_for("https://example.test"));
    }
}
