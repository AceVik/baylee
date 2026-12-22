//! Reflexive triggered abilities (CR 603.12) that keep a number: "roll a
//! d20. When you do, … where X is the result", "you may pay {1}{W} any
//! number of times. When you pay this cost one or more times, … that many",
//! "when it deals excess damage this way"; and which earlier instruction a
//! "when you do" looks at.

use super::{Chain, Params, Tx};

/// The number a reflexive trigger keeps.
pub(super) struct KeptNumber {
    /// What is counted as the instruction before it is done.
    amount: String,
    /// "Pay {1}{W} any number of times": the price, and how often at most.
    price: Option<(String, Option<u8>)>,
}

impl KeptNumber {
    /// "When" of the trigger: once, with the number, if there is one.
    pub(super) fn when(&self) -> String {
        format!("ReflexiveWhen::Number({})", self.amount)
    }

    /// The reflexive trigger `effect`, behind the price that sets it off.
    pub(super) fn behind_its_price(&self, effect: String) -> String {
        match &self.price {
            None => effect,
            Some((cost, most)) => format!(
                "Effect::PayAnyNumberOfTimes {{ cost: mana!(\"{cost}\"), most: {most:?}, \
                 then: &[{effect}] }}"
            ),
        }
    }
}

/// What the body of a reflexive trigger being read may ask about what set
/// it off.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Kept {
    /// "That many": the number, or how many cards or permanents it was.
    pub(super) number: bool,
    /// "That card's mana value": exactly one card was moved, and it.
    pub(super) one_card: bool,
}

impl Tx<'_> {
    /// The number an `ImmediateTrigger` line keeps, as its parameters say.
    pub(super) fn reflexive_number(&mut self, p: &mut Params) -> Option<KeptNumber> {
        let unread = || "an `ImmediateTrigger` with announced or remembered amount".to_string();
        if p.has("TriggerAmount") {
            return self.deny(unread());
        }
        let Some(name) = p.take("RememberSVarAmount") else {
            return self.deny(unread());
        };
        let name = name.trim().to_string();
        // "One or more times": a trigger with nought is none.
        let checked = p.take("ConditionCheckSVar");
        if checked.as_deref().is_some_and(|var| var.trim() != name) || p.has("ConditionSVarCompare")
        {
            return self.deny(unread());
        }
        if let Some(announced) = p.take("Announce") {
            let most = p.take("AnnounceMax");
            let price = p.take("Cost").and_then(|cost| {
                let (mana, times) = cost
                    .trim()
                    .strip_prefix("Mana<")?
                    .strip_suffix('>')?
                    .split_once('\\')?;
                (times == announced.trim()).then(|| Self::format_mana_cost_braced(mana))?
            });
            let (Some(price), true, true) = (price, announced.trim() == name, checked.is_some())
            else {
                return self.deny(unread());
            };
            let most = match most.map(|most| most.trim().parse::<u8>()) {
                None => None,
                Some(Ok(most)) => Some(most),
                Some(Err(_)) => return self.deny(unread()),
            };
            return Some(KeptNumber {
                amount: "Amount::ResolutionChosenNumber".to_string(),
                price: Some((price, most)),
            });
        }
        let amount = match self.svars.get(&name).map_or(name.as_str(), |s| s.trim()) {
            "Count$LastDieRoll" => "Amount::LastDieRoll",
            _ if self.excess_damage_var.as_deref() == Some(name.as_str()) => {
                "Amount::ThisWay(ThisWay::ExcessDamage)"
            }
            _ => return self.deny(unread()),
        };
        Some(KeptNumber {
            amount: amount.to_string(),
            price: None,
        })
    }

    /// "That many" and "that card's mana value" in the body of a reflexive
    /// trigger.
    pub(super) fn reflexive_amount(&self, raw: &str) -> Option<String> {
        let kept = self.reflexive_kept.get();
        let raw = raw.trim().trim_start_matches('+');
        let (raw, negative) = raw
            .strip_prefix('-')
            .map_or((raw, false), |raw| (raw, true));
        let count = self.svars.get(raw).map_or(raw, |s| s.trim());
        let (count, twice) = count
            .strip_suffix("/Twice")
            .map_or((count, false), |count| (count, true));
        let amount = match count {
            "Count$TriggerRememberAmount" | "TriggerRemembered$Amount" if kept.number => {
                "Amount::EventAmount"
            }
            "TriggerRemembered$CardManaCost" if kept.one_card => "Amount::EventManaValue",
            _ => return None,
        };
        let amount = if twice {
            format!("Amount::Times {{ base: &{amount}, factor: 2 }}")
        } else {
            amount.to_string()
        };
        Some(if negative {
            format!("Amount::Negated(&{amount})")
        } else {
            amount
        })
    }

    /// The instruction before a "when you do" whose doing it asks for: the
    /// last one that can have moved a card, past draws and scries, and
    /// without the "you may" around it.
    pub(super) fn what_was_done(chain: &Chain) -> Option<&str> {
        let moves_no_card_away = |effect: &str| {
            [
                "Effect::DrawCards",
                "Effect::draw(",
                "Effect::Scry",
                "Effect::GainLife",
                "Effect::gain_life(",
            ]
            .iter()
            .any(|start| effect.starts_with(start))
        };
        let done = chain
            .effects
            .iter()
            .rev()
            .find(|effect| !moves_no_card_away(effect))?;
        Some(
            done.strip_prefix("Effect::MayDo { effects: &[")
                .and_then(|inner| inner.strip_suffix("] }"))
                .unwrap_or(done),
        )
    }

    /// Whether an instruction moves one card or permanent at most, so that
    /// "that card" is one.
    pub(super) fn moves_one_card(effect: &str) -> bool {
        if effect.starts_with("Effect::DiscardForPlayers {") {
            return effect.contains("who: PlayerRel::You, count: 1 }");
        }
        if effect.starts_with("Effect::ExileTop") {
            return effect.contains("who: PlayerRel::You")
                && effect.contains("count: Amount::Fixed(1)");
        }
        effect.starts_with("Effect::exile(TargetSpec::CardInGraveyard(")
            || effect.starts_with("Effect::bounce(")
    }

    /// The same of what set off a trigger that fires for what was done
    /// "this way".
    pub(super) fn reflexive_moves_one_card(&self, when: &str, chain: &Chain) -> bool {
        when.starts_with("ReflexiveWhen::ThisWay(")
            && Self::what_was_done(chain).is_some_and(Self::moves_one_card)
    }

    /// Whether the body a line executes says "that many" of what was done.
    pub(super) fn reflexive_counts_them(&self, p: &Params) -> bool {
        let mut next = p.peek("Execute").map(|name| name.trim().to_string());
        for _ in 0..4 {
            let Some(body) = next.take().and_then(|name| self.svars.get(&name)) else {
                return false;
            };
            let Some((_, step)) = Params::parse(body) else {
                return false;
            };
            if step.entries.iter().any(|(_, value)| {
                self.svars.get(value.trim()).map(|s| s.trim()) == Some("TriggerRemembered$Amount")
            }) {
                return true;
            }
            next = step.peek("SubAbility").map(|name| name.trim().to_string());
        }
        false
    }
}
