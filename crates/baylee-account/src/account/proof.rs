//! Password checks run on the serial account worker. The original operation stays
//! on its stack. Only an explicit request for proof permits one more attempt.
use super::{Account, Error, GatewayAct, GatewayPurpose, Session, Zeroizing};
use crate::{Administration, CentralHttp, SignedToken, Turned, advent, email, gateway};
use central_api::{admin::client, wire::GatewayOrder};
use central_client::{Deletion, GatewayRegistration};

type Prompt = Box<dyn Fn() -> Result<Zeroizing<String>, Error> + Send + Sync>;

#[derive(Default)]
pub(crate) struct Proof {
    pub(crate) prompt: Option<Prompt>,
    pub(super) password_login: bool,
    pub(crate) device: Option<[u8; 16]>,
    pub(crate) generation: u64,
    proven: bool,
    uncertain: bool,
}

impl Account {
    /// Install the local password dialog for this session only.
    pub fn password_dialog(
        &mut self,
        prompt: impl Fn() -> Result<Zeroizing<String>, Error> + Send + Sync + 'static,
    ) {
        self.proof.prompt = Some(Box::new(prompt));
    }

    /// True only for the initial password exchange, never a pairing or device.
    #[must_use]
    pub const fn password_login(&self) -> bool {
        self.proof.password_login
    }

    /// A device session without any password proof.
    #[must_use]
    pub const fn unproven_device(&self) -> bool {
        self.proof.device.is_some() && !self.proof.proven
    }

    /// Each change invalidates every earlier grant.
    #[must_use]
    pub const fn proof_generation(&self) -> u64 {
        self.proof.generation
    }

    /// Prove the password on the current session, preserving its document.
    ///
    /// # Errors
    /// Wrong password, ended session or no reliable answer.
    pub fn prove_password(&mut self, password: String) -> Result<(), Error> {
        let mut password = Zeroizing::new(password);
        if self.proof.uncertain {
            self.check_active()?;
            self.proof.uncertain = false;
        }
        let answer = self
            .session
            .prove_password(&self.http, std::mem::take(&mut password));
        if answer == Err(Error::Unavailable) {
            self.proof.uncertain = true;
            self.check_active()?;
            self.proof.uncertain = false;
        }
        answer?;
        self.bearer_changed()
    }

    fn bearer_changed(&mut self) -> Result<(), Error> {
        self.proof.generation = self.proof.generation.wrapping_add(1);
        self.proof.proven = true;
        // Refresh the transport's last bearer before the push socket redials.
        self.check_active()
    }

    fn password(&self) -> Result<String, Error> {
        let mut secret = self.proof.prompt.as_ref().ok_or(Error::Rejected)?()?;
        Ok(std::mem::take(&mut *secret))
    }

    pub(crate) fn prove(&mut self) -> Result<(), Error> {
        self.prove_password(self.password()?)
    }

    pub(crate) fn with_proof<T>(
        &mut self,
        ask: impl Fn(&Session, &CentralHttp) -> Result<Option<T>, Error>,
    ) -> Result<T, Error> {
        if let Some(answer) = ask(&self.session, &self.http)? {
            return Ok(answer);
        }
        self.prove()?;
        ask(&self.session, &self.http)?.ok_or(Error::Rejected)
    }

    /// [`Self::with_proof`] for an act or an order at `gateway`. Central signs one
    /// only for a session that holds its administrator's token there, and proving
    /// the password begins a session without any: that token is asked for first,
    /// then the act or the order once more.
    fn with_proof_at<T>(
        &mut self,
        gateway: &str,
        ask: impl Fn(&Session, &CentralHttp) -> Result<Option<T>, Error>,
    ) -> Result<T, Error> {
        self.with_proof(|session, http| match ask(session, http) {
            Err(Error::Rejected) => {
                match session.try_gateway_token(http, gateway.into(), GatewayPurpose::Admin)? {
                    Some(_) => ask(session, http),
                    None => Ok(None),
                }
            }
            answer => answer,
        })
    }

    pub(crate) fn read_as_admin(&mut self, ask: &client::Ask) -> Result<serde_json::Value, Error> {
        // A Carry holds a single-use permit. Only administer may replay a change.
        if matches!(ask, client::Ask::Carry { .. } | client::Ask::Permit { .. }) {
            return Err(Error::Rejected);
        }
        let request = central_api::encode(ask)?;
        self.with_proof(|session, http| {
            let answer = session.administration(http, central_api::decode(&request)?)?;
            Ok((!client::prove_again(&answer)).then_some(answer))
        })
    }

    pub(crate) fn change_as_admin(&mut self, change: &client::Change) -> Result<bool, Error> {
        self.with_proof(|session, http| {
            // Start at Permit even if the original Carry needed proof.
            Ok(session.administer(http, change.clone())?.then_some(true))
        })
    }

    /// Keep a one-time reply on the local administrator's thread. Only an
    /// explicit request for proof starts another permit.
    ///
    /// # Errors
    /// A refusal, cancelled proof or transport failure ends the attempt.
    pub fn change_with_reply(&mut self, change: &client::Change) -> Result<client::Json, Error> {
        self.with_proof(|session, http| session.administer_with_reply(http, change.clone()))
    }

    pub(crate) fn admin_token(&mut self, gateway: &str) -> Result<SignedToken, Error> {
        self.gateway_at(gateway)?;
        self.with_proof(|session, http| {
            Ok(session
                .try_gateway_token(http, gateway.into(), GatewayPurpose::Admin)?
                .map(|(token, _)| token))
        })
    }

    pub(crate) fn open_admin(&mut self, gateway: &str) -> Result<Administration, Turned> {
        let source = self.gateway_at(gateway)?;
        source.administer(&self.admin_token(gateway)?)
    }

    pub(crate) fn act_as_admin(
        &mut self,
        gateway: &str,
        act: GatewayAct,
        game: &str,
    ) -> Result<SignedToken, Error> {
        let game = uuid::Uuid::parse_str(game)
            .map_err(|_| Error::Unavailable)?
            .into_bytes();
        self.with_proof_at(gateway, |session, http| {
            Ok(session
                .try_gateway_act_token(http, gateway.into(), act, game)?
                .map(|(token, _)| token))
        })
    }

    pub(crate) fn order_as_admin(
        &mut self,
        gateway: &str,
        order: &GatewayOrder,
    ) -> Result<Option<SignedToken>, Error> {
        self.with_proof_at(gateway, |session, http| {
            Ok(session
                .gateway_order_token(http, gateway.into(), order.clone())?
                .map(|(token, _)| token))
        })
        .map(Some)
    }

    pub(crate) fn watch_or_play(
        &mut self,
        request: &advent::Request,
    ) -> Result<advent::Response, Error> {
        self.with_proof(|session, http| session.try_advent(http, request.clone()))
    }

    /// Register a gateway after any password proof Central asks for.
    ///
    /// # Errors
    /// Invalid gateway, cancelled proof or Central refused the request.
    pub fn register_gateway(
        &mut self,
        origin: &str,
        metadata: &gateway::GatewayMetadata,
    ) -> Result<GatewayRegistration, Error> {
        self.with_proof(|session, http| {
            session.try_register_gateway(http, origin.into(), metadata.clone())
        })
    }

    /// Replace the gateway's administrators, preserving the expected revision.
    ///
    /// # Errors
    /// Conflicting revision, cancelled proof or Central refused the request.
    pub fn set_gateway_admins(
        &mut self,
        gateway: [u8; 16],
        revision: u64,
        accounts: &[[u8; 16]],
    ) -> Result<u64, Error> {
        self.with_proof(|session, http| {
            session.try_set_gateway_admins(http, gateway, revision, accounts.to_vec())
        })
    }

    /// Reading the address is the only e-mail action without a password.
    ///
    /// # Errors
    /// A password or address was refused or Central did not answer.
    pub fn email(&mut self, request: email::EmailRequest) -> Result<email::EmailState, Error> {
        if !matches!(request, email::EmailRequest::Status) {
            self.prove()?;
        }
        self.session.email(&self.http, request)
    }

    /// A password change proves the old password in the change itself.
    ///
    /// # Errors
    /// A password was refused or Central did not answer.
    pub fn change_password(&mut self, mut new: Zeroizing<String>) -> Result<(), Error> {
        let current = self.password()?;
        self.session
            .change_password(&self.http, current, std::mem::take(&mut new))?;
        self.bearer_changed()
    }

    /// Prove the password for a separate, explicit deletion confirmation.
    ///
    /// # Errors
    /// Central refused the password or cannot start deletion.
    pub fn start_deletion(&self) -> Result<Deletion, Error> {
        self.session.start_deletion(&self.http, self.password()?)
    }

    /// Finish the confirmed deletion after showing its affected gateways.
    ///
    /// # Errors
    /// The confirmation expired or Central refused the deletion.
    pub fn delete_account(&self, deletion: Deletion) -> Result<(), Error> {
        self.session.delete_account(&self.http, deletion)
    }
}
