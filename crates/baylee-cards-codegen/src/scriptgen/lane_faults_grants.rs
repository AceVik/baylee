//! A replacement effect a continuous effect grants: "equipped creature has
//! 'You can't lose the game and your opponents can't win the game'"
//! (`AddReplacementEffect$`), as the static ability it is.

use super::saga_ward_convoke::ExtraOutcome;
use super::statics::split_plain_static_ability;
use super::{Params, Tx};

impl Tx<'_> {
    /// The `R:` lines `raw` names, each as a `Modifier::GrantStatic` for what
    /// `filter` says.
    pub(super) fn lane_faults_grants_replacements(
        &mut self,
        raw: &str,
        filter: &str,
        out: &mut Vec<String>,
    ) -> Option<()> {
        for name in raw.split('&').map(str::trim).filter(|s| !s.is_empty()) {
            let Some(mut line) = self.svars.get(name).cloned() else {
                return self.deny(format!("`AddReplacementEffect$ {name}` naming no `SVar`"));
            };
            let Some((event, p)) = Params::parse(&line) else {
                return self.deny("a granted replacement without `Event$`".to_string());
            };
            // It is there while its permanent is, so it cannot say how that
            // permanent enters.
            if event == "Moved" && p.peek("Destination") == Some("Battlefield") {
                return self.deny("a granted replacement of entering".to_string());
            }
            if !p.has("ActiveZones") {
                line.push_str(" | ActiveZones$ Battlefield");
            }
            let before = (
                self.body.abilities.len(),
                self.body.statics.len(),
                self.body.enter_modifiers.len(),
                self.body.keywords.len(),
            );
            let read = match self.try_extra_replacement(&line) {
                ExtraOutcome::Handled(read) => read,
                ExtraOutcome::Pass => self.replacement(&line),
            };
            let granted = self.body.abilities.split_off(before.0);
            if read.is_none() {
                self.body.statics.truncate(before.1);
                return None;
            }
            if granted.is_empty()
                || self.body.enter_modifiers.len() != before.2
                || self.body.keywords.len() != before.3
            {
                return self.deny("a granted replacement that is no static ability".to_string());
            }
            for expr in granted {
                let Some((whom, modifier)) = split_plain_static_ability(&expr) else {
                    return self
                        .deny("a granted replacement with a zone or a condition".to_string());
                };
                let whom = self.body.filter_static("GRANTED_STATIC", whom);
                let modifier =
                    format!("Modifier::GrantStatic {{ filter: &{whom}, modifier: &{modifier} }}");
                out.push(Self::static_expr(filter, &modifier));
            }
        }
        Some(())
    }
}
