//! "Target spell or permanent becomes the color of your choice": the script
//! chooses the color first, the card as the spell resolves.
use super::Tx;

impl Tx<'_> {
    /// The target of such a line where a script names the zones it is in.
    pub(super) fn zones2_recolored_target(&mut self, valid: &str, zones: &str) -> Option<String> {
        match zones {
            "Stack,Battlefield" | "Battlefield,Stack"
                if self.zones2_prints(&["target spell or permanent becomes "]) =>
            {
                self.spell_or_permanent_target(valid)
            }
            "Stack" if self.zones2_prints(&[" spell becomes the color "]) => {
                let expr = self.filter_expr_in_zone(valid, true)?;
                let name = self.body.filter_static("TARGET", &expr);
                Some(format!("TargetSpec::Spell(&{name})"))
            }
            _ => self.deny(format!("`ChooseColor` for a target in `TgtZone$ {zones}`")),
        }
    }
}
