//! Lane "targets", December 2026: what follows an exchange of control and
//! asks about the two permanents that were exchanged.

use super::{Chain, Params, Tx};

/// The most sentences behind the exchange.
const STEPS: usize = 4;

/// "If you do": both have changed hands (CR 701.12a).
const EXCHANGED: &str = "Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ControlChanged), 2)";
/// "If you control neither": asked of the two as the sentence is reached.
const NEITHER: &str = "Condition::AmountCompare { left: &Amount::CountOf { \
     filter: &Filter::And(&[Filter::IsRemembered, Filter::ControlledByYou]), \
     zone: ZoneSel::Battlefield }, op: AmountCmp::Equal, right: &Amount::Fixed(0) }";

impl Tx<'_> {
    /// Reads an exchange that keeps what it exchanged for the steps behind it.
    pub(super) fn lane_exchanged(&mut self, mut p: Params, chain: &mut Chain) -> Option<()> {
        let first = p.take("RememberExchanged").as_deref() == Some("True")
            && chain.effects.is_empty()
            && chain.target.is_none();
        let Some(mut next) = p.take("SubAbility").filter(|_| first) else {
            return self.deny("an exchange remembered for nothing".to_string());
        };
        self.chain(&line("ExchangeControl", &p), chain)?;
        let mut asked = None;
        let mut steps = Chain {
            target: chain.target.clone(),
            ..Chain::default()
        };
        for _ in 0..STEPS {
            let body = self.svars.get(next.trim())?.clone();
            let (api, mut step) = Params::parse(&body)?;
            if api == "Cleanup" {
                return self.exchanged_then(asked?, steps, chain);
            }
            let about = [
                step.take("ConditionDefined"),
                step.take("ConditionPresent"),
                step.take("ConditionCompare"),
            ];
            if asked.get_or_insert_with(|| about.clone()) != &about {
                return self.deny("an exchange followed by several questions".to_string());
            }
            next = step.take("SubAbility")?;
            self.exchanged = true;
            let read = self.chain(&line(&api, &step), &mut steps);
            self.exchanged = false;
            read?;
        }
        self.deny("an exchange with more behind it".to_string())
    }

    /// Puts the steps behind the question that all of them ask.
    fn exchanged_then(
        &mut self,
        asked: [Option<String>; 3],
        steps: Chain,
        chain: &mut Chain,
    ) -> Option<()> {
        if steps.target != chain.target || steps.second_target.is_some() {
            return self.deny("an exchange followed by another target".to_string());
        }
        let oracle = self.oracle.to_ascii_lowercase();
        let then = steps.effects.join(", ");
        let ask = |condition: &str| {
            format!(
                "Effect::IfCondition {{ condition: {condition}, then: &[{then}], otherwise: &[] }}"
            )
        };
        match asked.each_ref().map(Option::as_deref) {
            [Some("Remembered"), Some("Card"), None] if oracle.contains(". if you do, ") => {
                chain.effects.push(ask(EXCHANGED));
            }
            [
                Some("Remembered"),
                Some("Creature.YouDontCtrl"),
                Some("EQ2"),
            ] if oracle.contains(". if you control neither creature, ") => {
                let exchange = std::mem::take(&mut chain.effects).join(", ");
                chain.effects.push(format!(
                    "Effect::RememberTargetsThen {{ then: &[{exchange}, {}] }}",
                    ask(NEITHER)
                ));
            }
            _ => {
                return self.deny("a question about an exchange the card does not ask".to_string());
            }
        }
        chain.could_add_mana |= steps.could_add_mana;
        chain.moves_library |= steps.moves_library;
        Some(())
    }
}

/// The line `p` is, without what was taken from it.
pub(super) fn line(api: &str, p: &Params) -> String {
    std::iter::once(format!("DB$ {api}"))
        .chain(
            p.entries
                .iter()
                .map(|(key, value)| format!("{key}$ {value}")),
        )
        .collect::<Vec<_>>()
        .join(" | ")
}
