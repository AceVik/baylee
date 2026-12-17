//! The Mana-AI a challenge is certified against: the one the live host seats.
//!
//! A hosted challenge pays the house's mana with the Mana-AI
//! (`baylee-engine-server`, `mana.rs` and `startup.rs`), so the solver seats
//! the same one, in play and at resume. A solution is therefore certified
//! against a payment mode plus a model (its checksum); [`Identity`] says which,
//! and a challenge certified under another model is found out by
//! [`Identity::ensure_running`].

use anyhow::{Result, ensure};
use baylee_ai::mana::{ManaSeat, Payment};
use baylee_gamehost::Session;

/// The setting the engine-server reads.
const VARIABLE: &str = "BAYLEE_MANA_PAYMENT";

/// Whose payment the house plays, read as the engine-server's
/// `baylee_engine_server::mana::read` reads it (mirrored here: that crate is
/// a server binary's, with the whole tower stack behind it). Unset or empty
/// is `net`, `off` is `None`, and a value that is none of the three is
/// `heuristic`, as there.
#[must_use]
pub fn read(value: Option<&str>) -> Option<Payment> {
    match value.map(str::trim) {
        None | Some("") => Some(Payment::Net),
        Some("off") => None,
        Some(name) => Payment::named(name).or(Some(Payment::Heuristic)),
    }
}

/// The setting of this process, read once.
#[must_use]
pub fn payment() -> Option<Payment> {
    static SETTING: std::sync::OnceLock<Option<Payment>> = std::sync::OnceLock::new();
    *SETTING.get_or_init(|| read(std::env::var(VARIABLE).ok().as_deref()))
}

/// Seats the Mana-AI at `session`'s house chairs, as the engine-server does
/// (`Session::set_mana_payment`), or none for `off`.
pub(super) fn seat(session: &mut Session, payment: Option<Payment>) {
    if let Some(payment) = payment {
        session.set_mana_payment(payment);
    }
}

/// What a challenge was certified against.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Identity {
    /// Whose payment was played: `None` for `off` (no Mana-AI seated).
    pub payment: Option<Payment>,
    /// The model's format (2 for `BMN2`, 3 for `BMN3`) and its checksum
    /// (`MODEL_SUM`), as the engine seated at the house loaded it. `None`
    /// when none is seated or the model failed its check (the planner pays).
    pub model: Option<(u8, u64)>,
}

impl Identity {
    /// The identity of the Mana-AI this binary seats for `payment`.
    #[must_use]
    pub fn of(payment: Option<Payment>) -> Self {
        let model = payment.and_then(|payment| {
            ManaSeat::new(payment, None)
                .engine(|engine| engine.model().ok())
                .map(|model| (model.version, model.sum))
        });
        Self { payment, model }
    }

    /// The payment mode as the setting names it.
    #[must_use]
    pub fn payment_name(&self) -> &'static str {
        self.payment.map_or("off", Payment::name)
    }

    /// The model's sum as the sidecar writes it: sixteen hex digits.
    #[must_use]
    pub fn sum_text(&self) -> Option<String> {
        self.model.map(|(_, sum)| format!("{sum:016x}"))
    }

    /// The identity as the evidence `report.json` carries it.
    #[must_use]
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "payment": self.payment_name(),
            "model_format": self.model.map(|(version, _)| version),
            "model_sum": self.sum_text(),
        })
    }

    /// Refuses a challenge certified against another Mana-AI than the one
    /// this binary runs with the setting of this process.
    ///
    /// # Errors
    /// The payment mode or the model differs: certify the challenge again.
    // TODO: called only by tests so far. Production enforcement needs the identity in the
    // Central `Package` / tower `Prepared` bundle; then check it where a stored challenge is
    // loaded to be hosted. House generation (a) is decided: from generation 36 the house's
    // net is pinned to its generation (`baylee_ai::mana::house`), so the sum of the engine a
    // challenge is hosted on is `house::of_label(&identity.ai)` (`standard-house-{n}`).
    pub fn ensure_running(&self) -> Result<()> {
        let running = Self::of(payment());
        ensure!(
            *self == running,
            "challenge certified against Mana-AI {self}, this binary seats {running}: certify it again"
        );
        Ok(())
    }
}

impl core::fmt::Display for Identity {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "payment {}", self.payment_name())?;
        match self.model {
            Some((version, _)) => write!(
                f,
                ", BMN{version} model sum {}",
                self.sum_text().unwrap_or_default()
            ),
            None => write!(f, ", no model"),
        }
    }
}
