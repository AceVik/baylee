//! Who sacrifices what at the next end step, and how many.
//!
//! "Sacrifice it" is said to the ability's controller, who can sacrifice only
//! a permanent they control (CR 701.21a): that is what the rules for the
//! scripts' `AtEOT$ Sacrifice` write ([`SACRIFICE_IT`]). The parameter is the
//! same for "its controller sacrifices it", and for "sacrifice them" about
//! several targets. This module goes over a face once it is read and writes
//! what its sentence says.

use super::Tx;
use super::as_printed::without_reminders;
use super::lane_values::SACRIFICE_IT;

const BY_ITS_CONTROLLER: &str = "Effect::SacrificeEvent";

impl Tx<'_> {
    pub(super) fn sacrifices_as_printed(&mut self, oracle: &str) {
        let said = without_reminders(oracle).to_lowercase();
        let says = |words: &[&str]| words.iter().any(|w| said.contains(w));
        let its_controller = says(&["its controller sacrifices it"])
            && !says(&["sacrifice it", "sacrifice th", "sacrifice cardname"]);
        // This one is about the first target only.
        let first = format!("Effect::AtNextEndStep {{ effects: &[{SACRIFICE_IT}] }}");
        let each = format!(
            "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ step: \
             DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }}, \
             condition: None, targets: None, remember: TriggerRemember::EachTarget, \
             effects: &[{SACRIFICE_IT}] }}"
        );
        for ability in &mut self.body.abilities {
            if its_controller {
                *ability = ability.replace(SACRIFICE_IT, BY_ITS_CONTROLLER);
            }
            let several = ability.contains("TargetReq::up_to(")
                || ["exactly(", "x_targets(", "up_to_x("]
                    .iter()
                    .any(|req| ability.contains(&format!("TargetReq::{req}")));
            if several && says(&["sacrifice them", "sacrifice those"]) {
                *ability = ability.replace(&first, &each);
            }
        }
    }
}
