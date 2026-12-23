//! "Is put into a graveyard from anywhere": a card that comes to a graveyard
//! from any zone or from a library, for a permanent that watches and for the
//! card itself.
use super::{Params, Tx};

impl Tx<'_> {
    /// Whether this is "when [this card] is put into a graveyard from
    /// anywhere" (or from a library).
    pub(super) fn names_its_own_burial(p: &Params) -> bool {
        matches!(p.peek("Origin"), Some("Any" | "Library"))
            && p.peek("Destination") == Some("Graveyard")
            && p.peek("ValidCard") == Some("Card.Self")
    }

    /// Whether the trigger is one the card has where it lands: the condition
    /// cannot be met on the battlefield, so the ability functions in the
    /// graveyard (CR 113.6k), which the script leaves unsaid.
    pub(super) fn triggers_on_its_own_burial(mode: &str, p: &Params) -> bool {
        mode == "ChangesZone" && Self::names_its_own_burial(p) && p.peek("TriggerZones").is_none()
    }

    /// `Trigger::PutIntoGraveyard` for a `ChangesZone` trigger into the
    /// graveyard from `origin`, which is `Any` or `Library`.
    ///
    /// The trigger sees cards and no tokens, so a valid-string from anywhere
    /// has to say `!token`, or it means permanents as well and is refused.
    pub(super) fn put_into_graveyard_trigger(
        &mut self,
        origin: &str,
        valid: &str,
        execute: Option<&str>,
    ) -> Option<String> {
        let from = match origin {
            "Any" => "None",
            "Library" => "Some(ZoneRef::Library)",
            // "From anywhere other than the battlefield".
            "Library,Hand,Exile,Command,Stack" => "Some(ZoneRef::NotBattlefield)",
            _ => return self.deny(format!("put into a graveyard from {origin}")),
        };
        // The card is its owner's in a graveyard. Who controlled it before is
        // a different player for a permanent somebody else controlled.
        if execute.is_some_and(|name| self.svar_chain_mentions(name, "TriggeredCardController")) {
            return self.deny("the controller of a card put into a graveyard".to_string());
        }
        let filter = if valid == "Card.Self" {
            "&Filter::This".to_string()
        } else {
            let mut cards = Vec::new();
            for alternative in valid.split(',') {
                let (base, atoms) = alternative
                    .trim()
                    .split_once('.')
                    .unwrap_or((alternative, ""));
                let atoms: Vec<&str> = atoms.split('+').filter(|atom| !atom.is_empty()).collect();
                if atoms.contains(&"Self") {
                    return self.deny("this card or another put into a graveyard".to_string());
                }
                if origin != "Library" && !atoms.contains(&"!token") {
                    return self.deny("a token put into a graveyard from anywhere".to_string());
                }
                // A card in a graveyard has no controller, and what asks for
                // one means its owner (CR 108.4a).
                let kept: Vec<&str> = atoms
                    .into_iter()
                    .filter(|atom| *atom != "!token")
                    .map(|atom| match atom {
                        "YouCtrl" => "YouOwn",
                        "OppCtrl" => "OppOwn",
                        other => other,
                    })
                    .collect();
                cards.push(if kept.is_empty() {
                    base.trim().to_string()
                } else {
                    format!("{}.{}", base.trim(), kept.join("+"))
                });
            }
            let expr = self.filter_expr_in_zone(&cards.join(","), true)?;
            format!("&{}", self.body.filter_static("TRIGGER", &expr))
        };
        Some(format!(
            "Trigger::PutIntoGraveyard {{ origin: {from}, filter: {filter} }}"
        ))
    }
}
