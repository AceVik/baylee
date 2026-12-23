//! Reflexive triggered abilities (CR 603.12) that keep a number: "roll a
//! d20. When you do, … where X is the result", "you may pay {1}{W} any
//! number of times. When you pay this cost one or more times, … that many",
//! "when it deals excess damage this way"; and which earlier instruction a
//! "when you do" looks at.

use super::lane_triggers::Choice;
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

    /// "Mill four cards. When you do": the condition that all four of them
    /// were, in the words `try_wave26e_mill_trigger_chain` has for it, so
    /// that a card reads the same on either way. `None` for anything else,
    /// with nothing taken from `p`.
    pub(super) fn reflexive_all_milled(&self, p: &mut Params, chain: &Chain) -> Option<String> {
        let n: u8 = p
            .peek("ConditionCompare")?
            .strip_prefix("EQ")?
            .parse()
            .ok()
            .filter(|&n| n > 1)?;
        let mill = chain.effects.last()?;
        if !matches!(
            p.peek("ConditionDefined"),
            Some("Remembered" | "RememberedLKI")
        ) || p.peek("ConditionPresent") != Some("Card")
            || !mill.starts_with(&format!("Effect::Mill {{ amount: Amount::Fixed({n}),"))
        {
            return None;
        }
        for key in ["ConditionCompare", "ConditionDefined", "ConditionPresent"] {
            p.take(key);
        }
        Some(format!(
            "Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Milled(&Filter::Any)), {n})"
        ))
    }

    /// "When you do, choose one —": the modes of an `ImmediateTrigger` that
    /// executes a `Charm`, as the arguments of a `modal_triggered!`. `None`
    /// where it executes anything else, which `p` still names then.
    pub(super) fn reflexive_modes(
        &mut self,
        p: &mut Params,
        optional: bool,
    ) -> Result<Option<String>, ()> {
        let Some((_, mut charm)) = p
            .peek("Execute")
            .and_then(|name| self.svars.get(name.trim()))
            .and_then(|body| Params::parse(body))
            .filter(|(api, _)| api == "Charm")
        else {
            return Ok(None);
        };
        p.take("Execute");
        if optional {
            self.note("an optional `ImmediateTrigger` with modes".to_string());
            return Err(());
        }
        let outer = self.trigger_mode.take();
        let in_delayed = std::mem::replace(&mut self.in_delayed, true);
        let is_self = std::mem::replace(&mut self.trigger_is_self, false);
        let read = self.charm_of_a_reflexive(&mut charm);
        self.trigger_mode = outer;
        self.in_delayed = in_delayed;
        self.trigger_is_self = is_self;
        read.map(Some).ok_or(())
    }

    fn charm_of_a_reflexive(&mut self, charm: &mut Params) -> Option<String> {
        charm.drop_prose();
        let Some(choices) = charm.take("Choices") else {
            return self.deny("a modal trigger with no `Choices$`".to_string());
        };
        let several = self.several_trigger_modes(charm, &choices, "Trigger::WhenYouDo")?;
        if let Some(key) = charm.first_key() {
            return self.deny(format!("unclaimed parameter `Charm.{key}`"));
        }
        let modes = match &several {
            Choice::One => self.read_charm_modes(&choices),
            Choice::Several(several) => {
                self.read_several_modes(&choices, several.different_players)
            }
        }?;
        if modes.len() < 2 {
            return self.deny("a modal trigger with one mode".to_string());
        }
        let choose = match &several {
            Choice::One => String::new(),
            Choice::Several(several) => self.several_modes_choice(several, &modes)?,
        };
        let modes: Vec<String> = modes.into_iter().map(|(mode, _, _, _)| mode).collect();
        Some(format!("&[{}]{choose}", modes.join(", ")))
    }

    /// The instruction that makes the ability with `modes` trigger, which is
    /// written after the ability being read.
    pub(super) fn reflexive_with_modes(
        &mut self,
        when: &str,
        once: bool,
        condition: &str,
        remember: &str,
        modes: String,
    ) -> Option<String> {
        if condition != "None" {
            return self.deny("a condition on a reflexive trigger with modes".to_string());
        }
        // Only what a card prints as its own ability has a list the modes
        // can stand in, and one after each.
        if !self.reflexive_may_follow || self.reflexive_ability.is_some() {
            return self.deny("a reflexive trigger with modes in another ability".to_string());
        }
        self.reflexive_ability = Some(format!("modal_triggered!(Trigger::WhenYouDo, {modes})"));
        Some(format!(
            "Effect::ReflexiveAbility {{ when: {when}, once: {once}, remember: {remember} }}"
        ))
    }

    /// Writes the triggered `ability` and, after it, the reflexive one with
    /// modes that it makes trigger.
    pub(super) fn push_with_its_reflexive(&mut self, ability: String) -> Option<()> {
        let reflexive = self.reflexive_ability.take();
        let makes = ability.matches("Effect::ReflexiveAbility {").count();
        if makes != usize::from(reflexive.is_some()) || (makes > 0 && ability.contains("Grant")) {
            return self.deny("a reflexive trigger with modes in another ability".to_string());
        }
        self.body.abilities.push(ability);
        self.body.abilities.extend(reflexive);
        Some(())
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
}
