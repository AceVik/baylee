//! Instructions the older readers refuse, read on what the card language says
//! about them. Each function takes only the keys of its own wording.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// "… with total mana value 6 or less": the limit on what the targets just
    /// read add up to.
    pub(super) fn lane_effects2_total_limit(
        &self,
        p: &mut Params,
        spec: &str,
        chain: &mut Chain,
    ) -> Option<()> {
        let (key, of) = if p.has("MaxTotalTargetCMC") {
            ("MaxTotalTargetCMC", "ManaValue")
        } else if p.has("MaxTotalTargetPower") {
            ("MaxTotalTargetPower", "Power")
        } else {
            return Some(());
        };
        let limit = p.take(key)?;
        let of_objects = ["Object(", "CardInGraveyard("]
            .iter()
            .any(|kind| spec.starts_with(&format!("TargetSpec::{kind}")));
        let several = chain.target_up_to.is_some_and(|max| max > 1) || chain.target_up_to_x;
        if !of_objects || !several || chain.target_constraint.is_some() {
            return self.deny(format!("`{key}$` on other than several optional targets"));
        }
        let most = if let Ok(n) = limit.trim().parse::<u32>() {
            format!("Amount::Fixed({n})")
        } else if self.svars.get(limit.trim()).map(|s| s.trim()) == Some("Count$xPaid")
            && (self.has_x
                || (self.is_etb_self_trigger && self.has_x_mana_cost && !self.in_delayed))
        {
            "Amount::X".to_string()
        } else {
            return self.deny(format!("`{key}$ {limit}`"));
        };
        // A run prints a handful of different limits, and a chain names its
        // constraint by a word that outlives it.
        chain.target_constraint = Some(Box::leak(
            format!("TargetConstraint::TotalAtMost {{ of: TargetMeasure::{of}, most: &{most} }}")
                .into_boxed_str(),
        ));
        Some(())
    }
}
