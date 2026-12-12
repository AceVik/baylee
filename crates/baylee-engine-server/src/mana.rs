//! Whose mana payment the house plays on this host: the operator's setting.
//!
//! `BAYLEE_MANA_PAYMENT` is `net` (the Mana-AI's pick; the default, also
//! when unset), `heuristic` (the planner's, as before; the Mana-AI still
//! runs beside it for the comparison) or `off` (no Mana-AI at all). A model
//! that fails its check plays the planner's payment whatever this says.

use baylee_ai::mana::Payment;

/// The setting, read once. `None` is `off`.
#[must_use]
pub fn payment() -> Option<Payment> {
    static SETTING: std::sync::OnceLock<Option<Payment>> = std::sync::OnceLock::new();
    *SETTING.get_or_init(|| {
        let setting = read(std::env::var("BAYLEE_MANA_PAYMENT").ok().as_deref());
        tracing::info!(
            payment = setting.map_or("off", Payment::name),
            "the house's mana payment"
        );
        setting
    })
}

/// The reading itself, with the variable's value handed in. A value that is
/// none of the three is read as `heuristic`, and said: a setting that meant
/// to switch the net off must not leave it on.
#[must_use]
pub fn read(value: Option<&str>) -> Option<Payment> {
    match value.map(str::trim) {
        None | Some("") => Some(Payment::Net),
        Some("off") => None,
        Some(name) => Payment::named(name).or_else(|| {
            tracing::warn!(
                value = name,
                "BAYLEE_MANA_PAYMENT is none of net, heuristic, off: the heuristic pays"
            );
            Some(Payment::Heuristic)
        }),
    }
}
