//! "You may pay {X}. If you do, …" and "When you do, …": a price whose X is
//! said as it is paid, while the ability resolves (CR 107.3f), and what then
//! counts by that X.

use super::activated::OptionalTriggerPrice;
use super::{Chain, Tx};

/// What a reflexive trigger that compares something with X keeps: X itself,
/// nought included, since nought was paid too.
pub(super) const KEEPS_X: &str = "TriggerRemember::Counting(&Amount::ResolutionChosenNumber)";
/// When a reflexive trigger that only does something X times triggers.
pub(super) const WHEN_X: &str = "ReflexiveWhen::Number(Amount::ResolutionChosenNumber)";

impl Tx<'_> {
    /// X in a comparison, while a price of X or the reflexive trigger it sets
    /// off is read.
    pub(super) fn paid_x_to_compare(&self, name: &str) -> Option<String> {
        let paid = self.in_resolution_chosen_x
            && self.svars.get(name).map(|s| s.trim()) == Some("Count$xPaid");
        let amount = if paid {
            "Amount::ResolutionChosenNumber".to_string()
        } else {
            self.reflexive_amount(name)?
        };
        self.paid_x_compared.set(true);
        Some(amount)
    }

    /// The price as it is written once its effects are read. Targets are
    /// chosen before anything is paid (CR 603.3d), so none of them can be
    /// about X; and where something is compared with X, paying nought is not
    /// the same as not paying.
    pub(super) fn paid_x_settled(
        &self,
        price: OptionalTriggerPrice,
        chain: &Chain,
    ) -> Option<OptionalTriggerPrice> {
        let compared = self.paid_x_compared.take();
        let OptionalTriggerPrice::ChooseNumberPay {
            pay_kind,
            prompt,
            max,
            first,
            ..
        } = price
        else {
            return Some(price);
        };
        let about_x = self.body.statics.lines().filter_map(|line| {
            let (name, said) = line.strip_prefix("static ")?.split_once(':')?;
            said.contains("Amount::ResolutionChosenNumber")
                .then(|| format!("&{name}"))
        });
        let targets = [&chain.target, &chain.second_target, &chain.third_target];
        let too_early = about_x.into_iter().any(|filter| {
            targets
                .iter()
                .any(|target| target.as_ref().is_some_and(|t| t.contains(&filter)))
        });
        if chain.target_is_x || chain.target_up_to_x || too_early {
            return self.deny("a target chosen by an X that is paid later".to_string());
        }
        Some(OptionalTriggerPrice::ChooseNumberPay {
            pay_kind,
            prompt,
            max,
            first,
            compared,
        })
    }
}

/// Whether a keyword line is cycling for an X, which "when you cycle this
/// card" then goes by (CR 107.3e).
pub(super) fn cycles_for_x(line: &str) -> bool {
    line.trim()
        .strip_prefix("Cycling:")
        .is_some_and(|cost| cost.split_whitespace().any(|part| part == "X"))
}

/// `chosen` behind the mana that is paid whatever X is, or behind a "you may"
/// where nought counts.
pub(super) fn behind_the_rest(chosen: String, first: &str, compared: bool) -> String {
    if !first.is_empty() {
        format!(
            "Effect::PlayerMayPayManaThen {{ player: PlayerRel::You, cost: mana!(\"{first}\"), \
             effects: &[{chosen}] }}"
        )
    } else if compared {
        format!("Effect::MayDo {{ effects: &[{chosen}] }}")
    } else {
        chosen
    }
}
