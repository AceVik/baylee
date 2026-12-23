//! Lane "targets", December 2026: counters distributed among permanents that
//! are not targeted ("among any number of creatures you control"), chosen as
//! the effect is applied (CR 608.2d).

use super::{Chain, Params, Tx, counter_kind};

impl Tx<'_> {
    /// Whether the line behind `p` is such a distribution.
    pub(super) fn lane_shared(api: &str, p: &Params) -> bool {
        api == "PutCounter" && p.has("DividedAsYouChoose") && p.has("Choices")
    }

    /// Whether `p` names a target only for the distribution that follows it:
    /// "distribute four +1/+1 counters among any number of creatures target
    /// player controls".
    pub(super) fn lane_shared_follows(&self, p: &Params) -> bool {
        p.peek("SubAbility")
            .and_then(|name| self.svars.get(name.trim()))
            .and_then(|line| Params::parse(line))
            .is_some_and(|(api, next)| Self::lane_shared(&api, &next))
    }

    /// Reads the line and what follows it.
    pub(super) fn lane_shared_counters(&mut self, mut p: Params, chain: &mut Chain) -> Option<()> {
        p.drop_prose();
        p.claim_label("ChoiceTitle", "Choices");
        let raw = p.take("CounterNum")?;
        // How few there may be is what the card says ("among any number of" may
        // be none, CR 107.1c); the scripts of one sentence differ in it.
        let same = |value: Option<String>| value.is_none_or(|value| value.trim() == raw.trim());
        if !same(p.take("DividedAsYouChoose"))
            || !same(p.take("ChoiceAmount"))
            || !matches!(p.take("MinChoiceAmount").as_deref(), None | Some("0" | "1"))
        {
            return self.deny("a distribution with other numbers of its own".to_string());
        }
        let code = p.take("CounterType")?;
        let Some(kind) = counter_kind(&code) else {
            return self.deny(format!("counter `{code}`"));
        };
        let amount = self.distributed_amount(&raw)?;
        let choices = p.take("Choices")?;
        let (who, choices) = self.distributed_among(&choices)?;
        let among = self.distributed_filter(&choices, chain)?;
        let next = p.take("SubAbility");
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `PutCounter.{key}`"));
        }
        let filter = self.body.filter_static("AMONG", &among);
        chain.effects.push(format!(
            "Effect::DistributeCounters {{ among: Recipients::{who}(&{filter}), kind: {kind}, amount: {amount} }}"
        ));
        match next {
            Some(next) => self.chain_sub_ability(Some(next), chain),
            None => Some(()),
        }
    }

    /// The permanents it is distributed among: "creatures target player
    /// controls" are those of the player the line in front has targeted.
    fn distributed_filter(&mut self, choices: &str, chain: &Chain) -> Option<String> {
        const THEIRS: &str = "TargetedPlayerCtrl";
        if !choices.contains(THEIRS) {
            return self.filter_expr(choices);
        }
        if !matches!(
            chain.target.as_deref(),
            Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
        ) {
            return self.deny("a distribution among nobody's permanents".to_string());
        }
        let kinds = Self::strip_remembered_ctrl_or_own(choices, THEIRS, THEIRS)?;
        let kinds = self.filter_expr(&kinds)?;
        Some(format!(
            "Filter::And(&[{kinds}, Filter::ControlledBy(PlayerRel::Chosen)])"
        ))
    }

    /// Whom the card says it is distributed among, and the kind of permanent.
    fn distributed_among(&mut self, choices: &str) -> Option<(&'static str, String)> {
        let text = self.oracle.to_ascii_lowercase();
        let mut said = text
            .split("distribute ")
            .skip(1)
            .filter_map(|rest| rest.split_once(" among "))
            .map(|(_, whom)| whom.split(['.', '\n']).next().unwrap_or(whom));
        let (Some(whom), None) = (said.next(), said.next()) else {
            return self.deny("a distribution the card does not say once".to_string());
        };
        let others = choices
            .split_once(',')
            .filter(|(first, _)| first.trim() == "Card.Self")
            .map(|(_, others)| others.trim().to_string());
        match others {
            Some(others) if whom.starts_with("it and any number of ") => {
                Some(("ThisAndAnyNumberOf", others))
            }
            None if whom.starts_with("any number of ") => {
                Some(("AnyNumberOf", choices.to_string()))
            }
            None if !whom.contains("any number") && !whom.contains(" and ") => {
                Some(("Of", choices.to_string()))
            }
            _ => self.deny(format!("a distribution among `{choices}`")),
        }
    }

    /// How many: "equal to the number of +1/+1 counters on it" of a creature
    /// that died is read as it last was.
    fn distributed_amount(&mut self, raw: &str) -> Option<String> {
        let own = self
            .svars
            .get(raw.trim())
            .and_then(|def| def.trim().strip_prefix("TriggeredCard$CardCounters."))
            .filter(|_| self.trigger_is_self && self.trigger_mode.as_deref() == Some("ChangesZone"))
            .and_then(|code| counter_kind(code.trim()));
        match own {
            Some(kind) => Some(format!("Amount::CountersOnSource({kind})")),
            None => self.amount_or_count_ext(raw),
        }
    }
}
