use crate::said::{format_profile_handle, overlay, reconcile, retire};
use crate::{
    CentralHttp, Endpoint, Error, GatewayHttp,
    data::{AccountData, LegacyData, SignInStep},
    wire::{Discovery, GatewayAct, GatewayPurpose},
};
use central_api::legacy::LegacySnapshot;
use central_client::Session;
use zeroize::Zeroizing;

mod administration;
mod advent;
mod archive;
mod assistant;
mod challenges;
mod decks;
mod funding;
mod gateway_import;
mod invites;
mod legacy_decks;
mod own;
mod page;
mod paged_decks;
mod pairing;
mod proof;
mod ranked;
mod social;
mod tower;

pub use funding::funding_read;
pub use invites::friend_invite_info;
pub(crate) use page::{FromThePage, is_past};
pub use pairing::{PairedSession, PairingClaim};
pub use ranked::{RankedModelPlay, player_awards, player_games, ranked_read};

/// Restored native account. All network operations are blocking and belong on a worker.
pub struct Account {
    pub(crate) older_central: bool,
    pub(crate) http: CentralHttp,
    pub(crate) session: Session,
    pub(crate) proof: proof::Proof,
    data: AccountData,
    // Last values submitted by this caller. A background merge must not make a
    // still-open settings form's unchanged values look like new edits.
    submitted_preferences: serde_json::Value,
    submitted_gateways: Vec<String>,
    /// A legacy move waits for Baylee Central's terms: its close is refused
    /// until they are accepted. Nothing is held for it; the password was
    /// dropped with the sign-in (`docs/central-login.md` §"Legacy migration").
    held: bool,
    /// Baylee Central's terms in force were unaccepted when the sign-in read
    /// them, and have not been accepted through this account since.
    terms_open: bool,
    /// Whether Central answers for a match's table decks in this session.
    table_decks: ranked::TakesPart,
}

/// A session whose account could not be read now, and why.
struct NotRestored {
    error: Error,
    http: CentralHttp,
    session: Session,
}

impl Account {
    /// Authenticate centrally and resume a previous migration. A legacy
    /// account (discovery says `Legacy`) signs in once at this Central with
    /// its old password, which Central checks against the official gateway's
    /// hash; the account is then enrolled and signed in through OPAQUE, and
    /// the password only ever unwraps the master key. Right after, the
    /// account's key check is stored where Central has none, so the website
    /// can pair a client with it later ([`Account::claim_pairing`]).
    ///
    /// While the account has not accepted Baylee Central's terms in force
    /// ([`Account::central_terms_open`]), the sign-in succeeds and the
    /// migration waits: show the terms, accept them ([`Account::accept_terms`])
    /// and call [`Account::finish_migration`] ([`Account::migration_held`]
    /// says whether one waits).
    ///
    /// # Errors
    /// Refuses corrupt/unsupported account data, conflicts and failed or ambiguous network calls.
    pub fn login(
        endpoint: Endpoint,
        username: String,
        password: String,
        local_gateways: Vec<String>,
    ) -> Result<Self, Error> {
        Self::login_at(
            endpoint,
            username,
            password,
            local_gateways,
            &mut SignInStep::Start,
        )
    }

    /// As [`Self::login`], leaving the caller the step that failed.
    ///
    /// # Errors
    /// The same refusals as [`Self::login`].
    pub fn login_at(
        endpoint: Endpoint,
        username: String,
        password: String,
        local_gateways: Vec<String>,
        step: &mut SignInStep,
    ) -> Result<Self, Error> {
        let password = Zeroizing::new(password);
        let http = CentralHttp::new(endpoint);
        *step = SignInStep::Discover;
        let identity = match central_client::discover(&http, username.clone())? {
            Discovery::Central { identity } => identity,
            Discovery::Legacy => {
                // The one time the password leaves the device, to this Central.
                *step = SignInStep::Authenticate;
                let enrollment = central_client::legacy_login(&http, username, &password)?;
                *step = SignInStep::Migrate;
                let mut gateways = local_gateways;
                if !gateways.iter().any(|g| g == &enrollment.gateway) {
                    gateways.insert(0, enrollment.gateway.clone());
                }
                let data = from_source(gateways, &enrollment.gateway, enrollment.snapshot)?;
                central_client::enroll(
                    &http,
                    enrollment.identity,
                    enrollment.ticket,
                    password.to_string(),
                    &data.write()?,
                )?;
                enrollment.identity
            }
        };
        *step = SignInStep::Authenticate;
        let session = central_client::login(&http, identity, password.to_string())?;
        drop(password);
        // The key check, which an account needs before the website can pair
        // a client with it (`docs/central-login.md` §"Signing in from the
        // website"): Central takes it only within two minutes of a password
        // proof, so right here, and once. A Central that cannot store it now
        // costs this sign-in nothing; the next one tries again.
        let _ = session.ensure_key_check(&http);
        let mut account = Self::restore(http, session, step)?;
        account.proof.password_login = true;
        Ok(account)
    }

    /// An AI runner's session of the AI account `account`: the runner token
    /// `token` traded at Central for an ordinary native session of an
    /// account it lists (baylee-central `docs/ai-players.md` §2). No
    /// password opened it and it holds no master key, so it restores
    /// nothing: its document, library, chat keys and vault refuse, and
    /// [`Account::data`] is empty. Renewal, the terms, ranked admission and
    /// the relay work as for any native session.
    ///
    /// # Errors
    /// `Rejected` for every refusal of the token (unknown, revoked,
    /// expired, not listing the account, no AI); `Busy` past Central's
    /// budgets; transport failure. The session ends on a failure after it.
    pub fn ai_runner(
        endpoint: Endpoint,
        token: &crate::Token,
        account: [u8; 16],
    ) -> Result<Self, Error> {
        let http = CentralHttp::new(endpoint);
        let session = central_client::ai_runner_session(&http, token, account)?;
        let terms_open = match session.terms_status(&http) {
            Ok(status) => !status.accepted,
            Err(error) => {
                let _ = session.logout(&http);
                return Err(error);
            }
        };
        let data = AccountData::unrestored();
        Ok(Self {
            older_central: false,
            proof: proof::Proof::default(),
            http,
            session,
            submitted_preferences: data.preferences.clone(),
            submitted_gateways: Vec::new(),
            data,
            held: false,
            terms_open,
            table_decks: ranked::TakesPart::default(),
        })
    }

    /// Whether this is an AI runner's session ([`Account::ai_runner`]).
    #[must_use]
    pub const fn is_ai_runner(&self) -> bool {
        self.session.is_runner()
    }

    /// The signed-in account from a fresh session, a password's or a
    /// pairing's, by [`Self::restored`]. The session ends on any failure.
    pub(crate) fn restore(
        http: CentralHttp,
        session: Session,
        step: &mut SignInStep,
    ) -> Result<Self, Error> {
        Self::restored(http, session, step).map_err(|failed| {
            let _ = failed.session.logout(&failed.http);
            failed.error
        })
    }

    /// The account of a session: its document read and checked, the restore
    /// confirmed, Central's terms asked about, and a move from a gateway account
    /// resumed. The session is given back with a failure.
    fn restored(
        http: CentralHttp,
        mut session: Session,
        step: &mut SignInStep,
    ) -> Result<Self, Box<NotRestored>> {
        *step = SignInStep::Restore;
        let read = AccountData::read(session.document()).and_then(|data| {
            *step = SignInStep::Confirm;
            session.confirm_restored(&http)?;
            *step = SignInStep::Terms;
            Ok((data, !session.terms_status(&http)?.accepted))
        });
        let (data, terms_open) = match read {
            Ok(read) => read,
            Err(error) => {
                return Err(Box::new(NotRestored {
                    error,
                    http,
                    session,
                }));
            }
        };
        let mut account = Self {
            older_central: false,
            proof: proof::Proof::default(),
            http,
            session,
            submitted_preferences: data.preferences.clone(),
            submitted_gateways: data.gateways.clone(),
            data,
            held: false,
            terms_open,
            table_decks: ranked::TakesPart::default(),
        };
        if terms_open && account.data.legacy.is_some() {
            account.held = true;
            return Ok(account);
        }
        *step = SignInStep::Migrate;
        if let Err(error) = account.resume_migration() {
            return Err(Box::new(NotRestored {
                error,
                http: account.http,
                session: account.session,
            }));
        }
        account
            .submitted_preferences
            .clone_from(&account.data.preferences);
        account
            .submitted_gateways
            .clone_from(&account.data.gateways);
        Ok(account)
    }

    /// Validated account-owned metadata, available only after successful restoration.
    #[must_use]
    pub const fn data(&self) -> &AccountData {
        &self.data
    }

    /// Trusted Central origin (`http://127.0.0.1:...` or `https://central.baylee.app`).
    #[must_use]
    pub fn endpoint_origin(&self) -> &str {
        self.http.endpoint().origin()
    }

    /// Central's stable public profile identifier for the authenticated account.
    #[must_use]
    pub fn public_id(&self) -> crate::ranked::Id {
        self.session.identity().account
    }

    /// Active `Authorization: Bearer ...` header for opening the Central `/v1/ws` push stream.
    #[must_use]
    pub fn bearer_header(&self) -> Option<Zeroizing<String>> {
        self.http.last_bearer()
    }

    /// How far Central's clock is ahead of this computer's, in milliseconds,
    /// by its last answer ([`CentralHttp::clock_offset`]).
    #[must_use]
    pub fn clock_offset(&self) -> Option<i64> {
        self.http.clock_offset()
    }

    /// Public `Name#Tag` handle (or username) for the native lobby header,
    /// read after sign-in without requiring accepted terms.
    #[must_use]
    pub fn profile_handle(&self) -> Option<String> {
        let export = self.session.export(&self.http).ok()?;
        let name = export
            .display_name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(export.username);
        Some(format_profile_handle(name, export.tag))
    }

    fn resume_migration(&mut self) -> Result<(), Error> {
        if self.data.legacy.is_none() {
            return Ok(());
        }
        for _ in 0..3 {
            let legacy = self.data.legacy.as_ref().ok_or(Error::Rejected)?;
            let digest = legacy.digest;
            let result = if legacy.paged.is_some() {
                self.finish_paged_move()
            } else if legacy.complete && self.session.migration_closed(&self.http)? {
                Ok(())
            } else {
                self.session.legacy_link(&self.http, digest)
            };
            match result {
                Ok(()) => return self.confirm_legacy_closed(digest),
                Err(Error::Conflict) => {
                    let snapshot = self.session.legacy_export(&self.http)?;
                    self.restore_source(snapshot)?;
                }
                Err(error) => return Err(error),
            }
        }
        Err(Error::Conflict)
    }

    fn restore_source(&mut self, snapshot: LegacySnapshot) -> Result<(), Error> {
        self.session.refresh(&self.http)?;
        let mut current = AccountData::read(self.session.document())?;
        let previous = current.legacy.as_ref().ok_or(Error::Rejected)?;
        if previous.account_id != snapshot.legacy_id {
            return Err(Error::Rejected);
        }
        if previous.digest == snapshot.digest {
            self.data = current;
            return self.session.confirm_restored(&self.http);
        }
        let next = from_source(current.gateways.clone(), &previous.gateway, snapshot)?;
        if next
            .legacy
            .as_ref()
            .is_some_and(|source| source.paged.is_none())
        {
            current.preferences = next.preferences;
        }
        current.legacy = next.legacy;
        self.session.save(&self.http, &current.write()?)?;
        self.session.refresh(&self.http)?;
        self.data = AccountData::read(self.session.document())?;
        self.session.confirm_restored(&self.http)
    }

    /// Whether a migration waits for Baylee Central's terms to be accepted.
    #[must_use]
    pub const fn migration_held(&self) -> bool {
        self.held
    }

    /// Whether Baylee Central's terms in force waited for this account when it
    /// signed in, and have not been accepted through it since: they come
    /// before any gateway, since Central gives no ticket until then.
    #[must_use]
    pub const fn central_terms_open(&self) -> bool {
        self.terms_open
    }

    /// Resume the migration [`Account::login`] held back for Baylee Central's
    /// terms, once they are accepted. Nothing when none waits.
    ///
    /// # Errors
    /// As the sign-in's migration: conflicts, refusals and failed network
    /// calls. The next sign-in resumes it.
    pub fn finish_migration(&mut self) -> Result<(), Error> {
        if !std::mem::take(&mut self.held) {
            return Ok(());
        }
        self.resume_migration()?;
        self.submitted_preferences
            .clone_from(&self.data.preferences);
        self.submitted_gateways.clone_from(&self.data.gateways);
        Ok(())
    }

    /// Gateway admission never exposes the central password, master key or session token.
    ///
    /// # Errors
    /// Refuses unsupported/unregistered gateways and failed or expired admission.
    pub fn admit(&self, gateway: &str) -> Result<crate::Admission, Error> {
        self.admit_saying(gateway).map_err(|turned| turned.error)
    }

    /// [`Account::admit`], with what the gateway said when it turned the account
    /// away.
    ///
    /// # Errors
    /// As [`Account::admit`].
    pub fn admit_saying(&self, gateway: &str) -> Result<crate::Admission, crate::Turned> {
        let (source, token) = self.gateway_token(gateway)?;
        source.admit(&token).map_err(|mut turned| {
            turned.error = gateway_refusal(turned.error);
            turned
        })
    }

    /// Carries a gateway's session on with a later token: it lasts as long as
    /// that token, and the terms the account accepted since reach the gateway.
    ///
    /// # Errors
    /// As [`Account::admit`]; [`Error::Rejected`] also when the gateway does
    /// not hold the session any more, and admitting again is the way back.
    pub fn refresh_gateway(&self, gateway: &str) -> Result<crate::Admission, Error> {
        let (source, token) = self.gateway_token(gateway)?;
        // Only Central, asked above, can say its terms are due. A `403` from
        // the gateway says nothing about them, and a client must not offer
        // Central's sheet, whose *Later* signs out of Central, on its word.
        source.refresh(&token).map_err(gateway_refusal)
    }

    /// A token for `gateway`, with the transport to present it there.
    fn gateway_token(&self, gateway: &str) -> Result<(GatewayHttp, crate::SignedToken), Error> {
        self.gateway_token_for(gateway, GatewayPurpose::Admit)
    }

    /// Whether Central lets this account administer `gateway`, by asking it for
    /// the token that says so and throwing the token away: no session begins
    /// anywhere. `None` while Central does not say, as during a ranked match.
    #[must_use]
    pub fn administers(&self, gateway: &str) -> Option<bool> {
        match self.administrator_token(gateway) {
            Ok(_) => Some(true),
            Err(Error::Rejected) => Some(false),
            Err(_) => None,
        }
    }

    /// Opens an administrator's session at `gateway`.
    ///
    /// # Errors
    /// `Rejected` for an account that does not administer it, `Conflict` while
    /// the account plays a ranked match, and as [`Account::admit_saying`].
    pub fn administer(&self, gateway: &str) -> Result<crate::Administration, crate::Turned> {
        let (source, token) = self.gateway_token_for(gateway, GatewayPurpose::Admin)?;
        source.administer(&token)
    }

    /// Central's word of this moment that this account administers `gateway`,
    /// for what a gateway asks that of.
    ///
    /// # Errors
    /// As [`Account::administer`].
    pub fn administrator_token(&self, gateway: &str) -> Result<crate::SignedToken, Error> {
        self.gateway_token_for(gateway, GatewayPurpose::Admin)
            .map(|(_, token)| token)
    }

    /// Central's word of this moment that this account may do `act` to `game`
    /// at `gateway`, good for that and nothing else, once.
    ///
    /// # Errors
    /// `Conflict` for a ranked match the account plays in, and while it plays
    /// any; as [`Account::administer`].
    pub fn act_token(
        &self,
        gateway: &str,
        act: GatewayAct,
        game: &str,
    ) -> Result<crate::SignedToken, Error> {
        let game = uuid::Uuid::parse_str(game).map_err(|_| Error::Unavailable)?;
        self.session
            .gateway_act_token(&self.http, gateway.into(), act, game.into_bytes())
            .map(|(token, _)| token)
    }

    /// The gateways Baylee Central lists, with their own counts.
    ///
    /// # Errors
    /// Failed network calls.
    pub fn listed_gateways(&self) -> Result<Vec<crate::ListedGateway>, Error> {
        crate::admission::listed(&self.http)
    }

    /// The gateway at `origin`, by the rules of this account's Central: a
    /// development origin is reachable from a development Central alone.
    fn gateway_at(&self, origin: &str) -> Result<GatewayHttp, Error> {
        if self.http.endpoint().legacy_origin().is_some() {
            GatewayHttp::live(origin)
        } else {
            GatewayHttp::development(origin)
        }
    }

    fn gateway_token_for(
        &self,
        gateway: &str,
        purpose: GatewayPurpose,
    ) -> Result<(GatewayHttp, crate::SignedToken), Error> {
        let source = self.gateway_at(gateway)?;
        let (token, _) = self
            .session
            .gateway_token(&self.http, gateway.into(), purpose)?;
        Ok((source, token))
    }

    /// Baylee Central's terms in force and whether this account accepted them
    /// (`docs/protocol.md` §"Terms of use (WG-1)").
    ///
    /// # Errors
    /// Refuses a revoked session and failed network calls.
    pub fn central_terms_status(&self) -> Result<central_client::TermsStatus, Error> {
        self.session.terms_status(&self.http)
    }

    /// Baylee Central's terms in force, checked against their digest.
    ///
    /// # Errors
    /// Refuses a document that does not match its digest and failed network calls.
    pub fn central_terms(&self) -> Result<Option<crate::terms::TermsDocument>, Error> {
        central_client::central_terms(&self.http)
    }

    /// Accept exactly the version and digest of the terms this client showed:
    /// Baylee Central's, or a gateway's by its origin. Accepting it again is
    /// no error.
    ///
    /// # Errors
    /// `Conflict` when the terms changed since they were read (read and show
    /// them again); refuses a revoked session and failed network calls.
    pub fn accept_terms(
        &mut self,
        subject: crate::terms::TermsSubject,
        version: &crate::terms::TermsVersion,
    ) -> Result<(), Error> {
        let central = matches!(subject, crate::terms::TermsSubject::Central);
        self.session.accept_terms(&self.http, subject, version)?;
        if central {
            self.terms_open = false;
        }
        Ok(())
    }

    /// Save changed preferences and/or saved gateways with optimistic concurrency.
    /// Unknown preference fields are retained. A conflict requires explicit reconciliation.
    ///
    /// # Errors
    /// No local success is reported for rejected, stale or ambiguous writes.
    pub fn save(
        &mut self,
        preferences: Option<serde_json::Value>,
        gateways: Option<Vec<String>>,
    ) -> Result<(), Error> {
        let mut submitted = self.submitted_preferences.clone();
        if let Some(preferences) = preferences {
            if !preferences.is_object() {
                return Err(Error::Rejected);
            }
            overlay(&mut submitted, preferences);
        }
        let submitted_gateways = gateways.unwrap_or_else(|| self.submitted_gateways.clone());
        // Read before a write to reconcile independent device edits and ambiguous prior replies.
        // Conflicting edits to the same value are refused, never last-writer-wins.
        self.session.refresh(&self.http)?;
        let current = AccountData::read(self.session.document())?;
        let preferences = reconcile(
            &self.submitted_preferences,
            &submitted,
            &current.preferences,
        )?;
        let gateways = if submitted_gateways == self.submitted_gateways {
            current.gateways.clone()
        } else if current.gateways == self.submitted_gateways
            || current.gateways == submitted_gateways
        {
            submitted_gateways.clone()
        } else {
            return Err(Error::Conflict);
        };
        let next = AccountData {
            gateways,
            preferences,
            ..current
        };
        let encoded = next.write()?;
        if encoded.as_slice() != self.session.document() {
            self.session.save(&self.http, &encoded)?;
        }
        self.data = next;
        self.submitted_preferences = submitted;
        self.submitted_gateways = submitted_gateways;
        Ok(())
    }

    /// Takes a setting's older name out of the account where its new one stands
    /// beside it ([`RETIRED`]), so that clients 0.5.0 and 0.5.1 can sign in
    /// again. Asks Central nothing when there is none, and leaves an account
    /// alone whose migration is held ([`Account::migration_held`]).
    ///
    /// # Errors
    /// As [`Account::save`]; the account then stays as it was.
    pub fn retire_old_names(&mut self) -> Result<(), Error> {
        if !self.held && retire(&mut self.data.preferences.clone()) {
            self.save(None, None)?;
        }
        Ok(())
    }

    /// What it brings to the game. `handle` is its name where the sign-in said
    /// it already; Central is asked otherwise.
    pub fn arrival(&mut self, handle: Option<String>) -> crate::Arrival {
        // Not worth a refused sign-in: an older name that could not be removed
        // now goes with the next save.
        let _ = self.retire_old_names();
        crate::Arrival {
            public_id: self.public_id(),
            handle: handle.or_else(|| self.profile_handle()),
            preferences: self.data.preferences.clone(),
            gateways: self.data.gateways.clone(),
            terms_open: self.central_terms_open(),
        }
    }

    /// The key of this device's local chat vault whose 32-byte scope is
    /// `scope` (`docs/password-vault.md` §"The account key"), derived from the
    /// master key, which never leaves the SDK. Opens that vault without the
    /// password.
    ///
    /// # Errors
    /// Only for an identity the endpoint cannot bind, never for a live account.
    pub fn local_vault_key(&self, scope: &[u8; 32]) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.session.local_vault_key(scope)
    }

    /// Check whether this account session is still the sole active login.
    ///
    /// # Errors
    /// Rejection means revoked/expired; unavailability is never proof of a valid session.
    pub fn check_active(&self) -> Result<(), Error> {
        self.session.check_active(&self.http)
    }

    /// Renew the Central session: it expires 30 minutes from now, at most 12
    /// hours after this sign-in, and the gateway admissions made from it last
    /// as long (baylee-central `docs/operations.md` §"Sessions"). Returns the
    /// new absolute Unix-seconds expiry.
    ///
    /// # Errors
    /// Refuses an expired, replaced or revoked session, and a Central that does
    /// not renew yet; a failed renewal ends nothing ([`Account::check_active`]
    /// says whether the session lives).
    pub fn renew(&self) -> Result<i64, Error> {
        self.session.renew(&self.http)
    }

    /// Revoke remotely before discarding local keys.
    ///
    /// # Errors
    /// Failure means remote revocation could not be confirmed; secrets still drop locally.
    pub fn logout(self) -> Result<(), Error> {
        if crate::covers::PROFILE_COVERS_LIVE
            && !self.older_central
            && !self.is_ai_runner()
            && !self.terms_open
        {
            let _ = self.withdraw_covers();
        }
        self.session.logout(&self.http)
    }
}

// A typed settings form cannot represent fields added by a newer client.
// Overlay recursively so submitting known fields never deletes unknown siblings.
fn gateway_refusal(error: Error) -> Error {
    // Only Central can require acceptance of Central's own terms.
    match error {
        Error::TermsRequired => Error::Rejected,
        other => other,
    }
}

/// The official gateway's export of a legacy account, exactly as it wrote it:
/// its whole preferences document and its decks with their history.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    preferences: serde_json::Value,
    decks: serde_json::Value,
}

/// A first account document from a legacy account's source, checked
/// against its digest by the SDK already.
fn from_source(
    gateways: Vec<String>,
    origin: &str,
    snapshot: LegacySnapshot,
) -> Result<AccountData, Error> {
    let (source, paged) = match serde_json::from_slice::<Source>(&snapshot.document) {
        Ok(s) if s.preferences.is_object() && s.decks.is_array() => (s, None),
        Ok(_) => return Err(Error::Rejected),
        Err(_) => {
            let compact: central_api::legacy::ArchiveSource =
                central_api::decode(&snapshot.document)?;
            if !compact.paged_deck_source.valid() {
                return Err(Error::Rejected);
            }
            (
                Source {
                    preferences: serde_json::json!({}),
                    decks: serde_json::json!([]),
                },
                Some(compact.paged_deck_source),
            )
        }
    };
    Ok(AccountData {
        extra: serde_json::Map::new(),
        version: 1,
        gateways,
        preferences: source.preferences,
        legacy: Some(LegacyData {
            digest: snapshot.digest,
            complete: false,
            gateway: origin.into(),
            account_id: snapshot.legacy_id,
            username: snapshot.username,
            decks: source.decks,
            paged,
            restored_digest: None,
            restored_root: None,
        }),
        chat: crate::chat::ChatArchive::default(),
        deck_library: None,
    })
}

#[cfg(test)]
mod tests;
