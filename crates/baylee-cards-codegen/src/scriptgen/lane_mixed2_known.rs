//! Lasting effects that go on knowing something of the moment they began: a
//! number counted then ("creatures with power less than or equal to that
//! number can't block this turn") or a name ("spells with the same name as
//! that creature can't be cast until your next turn").

use super::lane_zones::spec_of;
use super::{Chain, Params, Tx};

const NAMED: &str = "Filter::NamedBySource";

impl Tx<'_> {
    pub(super) fn lane_mixed2_known(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        match api.as_str() {
            "NameCard" | "ChangeZone" if p.has("SubAbility") => {
                self.known_name(&api, &mut p, chain)
            }
            "Effect" if p.has("SetChosenNumber") => self.known_number(&mut p, chain),
            _ => None,
        }
    }

    /// The step that chooses a name, or that returns the object whose name is
    /// meant, and the lock that speaks of it.
    fn known_name(&mut self, api: &str, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let mut sub = p.take("SubAbility");
        let (next, mut said) = self.moved_next(&mut sub)?;
        if next != "Effect" {
            return None;
        }
        let duration = match said.take("Duration").as_deref() {
            None => "Duration::UntilEndOfTurn",
            Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
            Some(_) => return None,
        };
        let theirs = match (api, said.take("RememberObjects").as_deref()) {
            ("NameCard", None) => false,
            ("ChangeZone", Some("Targeted & TargetedOwner")) => true,
            _ => return None,
        };
        let statics = said.take("StaticAbilities")?;
        if !said.exhausted() || p.has("TargetMax") || p.has("TargetMin") {
            return None;
        }
        let locks = self.known_locks(&statics, theirs)?;
        let start = chain.effects.len();
        self.chain(&spec_of(api, p), chain)?;
        if theirs {
            // Its name has to be read before it leaves.
            let target = chain.target.clone()?;
            if chain.target_up_to.is_some() || chain.target_exact.is_some() {
                return None;
            }
            chain
                .effects
                .insert(start, format!("Effect::NameOf {{ card: {target} }}"));
        }
        chain.effects.push(format!(
            "Effect::Knowing {{ known: Knowing::Name, effects: \
             &[Effect::continuous(&Filter::Any, {locks}, {duration})] }}"
        ));
        self.chain_sub_ability(sub, chain)
    }

    /// Who can't cast (or play) a card of that name. A land that can't be
    /// played and a spell that can't be cast are one rule about cards.
    fn known_locks(&mut self, statics: &str, theirs: bool) -> Option<String> {
        let mut casting = None;
        let mut lands = false;
        for name in statics.split(',') {
            let (mode, mut line) = Params::parse(self.svars.get(name.trim())?)?;
            line.drop_prose();
            let valid = line.take("ValidCard")?;
            let who = line.take("Caster");
            if !line.exhausted() {
                return None;
            }
            match mode.as_str() {
                "CantBeCast" if casting.is_none() => casting = Some((valid, who)),
                "CantPlayLand" if !lands && who.is_none() && valid == "Card.NamedCard" => {
                    lands = true;
                }
                _ => return None,
            }
        }
        let (valid, who) = casting?;
        let filter = match (valid.as_str(), theirs) {
            ("Card.NamedCard", false) => NAMED.to_string(),
            ("Card.nonLand+NamedCard", false)
            | ("Card.nonLand+sharesNameWith RememberedLKI", true) => {
                format!("Filter::And(&[Filter::NONLAND, {NAMED}])")
            }
            _ => return None,
        };
        let filter = self.body.filter_static("NAMED", &filter);
        Some(match (who.as_deref(), theirs, lands) {
            (None, false, true) => format!("Modifier::PlayersCantPlay(&{filter})"),
            (None, false, false) => {
                format!("Modifier::PlayersCantCast {{ who: PlayerRel::EachPlayer, filter: &{filter} }}")
            }
            (Some("Opponent"), false, false) => format!("Modifier::OpponentsCantCast(&{filter})"),
            (Some("Player.IsRemembered"), true, false) => format!(
                "Modifier::PlayersCantCast {{ who: PlayerRel::OwnerOfTarget, filter: &{filter} }}"
            ),
            _ => return None,
        })
    }

    /// "Each creature with mana value X can't attack or block this turn."
    fn known_number(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let sub = p.take("SubAbility");
        let number = p.take("SetChosenNumber")?;
        let number = self.amount_or_count_ext(&number)?;
        // Two such effects are two rules, and both are obeyed.
        p.take("Stackable");
        let name = p.take("StaticAbilities")?;
        let (mode, mut line) = Params::parse(self.svars.get(name.trim())?)?;
        line.drop_prose();
        if !p.exhausted() {
            return None;
        }
        let (whom, modifiers): (String, Vec<&str>) = match mode.as_str() {
            "Continuous"
                if line.take("AddHiddenKeyword").as_deref()
                    == Some("CARDNAME can't attack or block.") =>
            {
                (
                    line.take("Affected")?,
                    vec!["Modifier::CantAttack", "Modifier::CantBlock(&Filter::Any)"],
                )
            }
            "CantBlock" => (
                line.take("ValidCard")?,
                vec!["Modifier::CantBlock(&Filter::Any)"],
            ),
            "CantBlockUnless" => {
                self.is_that_number(&line.take("Cost")?)?;
                (
                    line.take("ValidCard").unwrap_or_else(|| "Creature".into()),
                    vec!["Modifier::BlockManaTax { amount: Amount::EventManaValue }"],
                )
            }
            "CantAttackUnless" => {
                self.is_that_number(&line.take("Cost")?)?;
                (
                    line.take("ValidCard")?,
                    vec![
                        "Modifier::AttackManaTax { target: AttackTaxTarget::AnyDefender, \
                         amount: Amount::EventManaValue }",
                    ],
                )
            }
            _ => return None,
        };
        if !line.exhausted() {
            return None;
        }
        let filter = self.known_group(&whom)?;
        let effects: Vec<String> = modifiers
            .iter()
            .map(|modifier| {
                format!("Effect::continuous(&{filter}, {modifier}, Duration::UntilEndOfTurn)")
            })
            .collect();
        chain.effects.push(format!(
            "Effect::Knowing {{ known: Knowing::Number({number}), effects: &[{}] }}",
            effects.join(", ")
        ));
        self.chain_sub_ability(sub, chain)
    }

    fn is_that_number(&self, value: &str) -> Option<()> {
        (self.svars.get(value.trim())?.trim() == "Count$ChosenNumber").then_some(())
    }

    /// Creatures, some of them compared with the number.
    fn known_group(&mut self, whom: &str) -> Option<String> {
        const NUMBER: &str = "&Amount::EventManaValue";
        let (kind, traits) = whom.split_once('.').unwrap_or((whom, ""));
        let mut plain = Vec::new();
        let mut compared = Vec::new();
        for one in traits.split('+').filter(|one| !one.is_empty()) {
            if one == "cmcEQChosen" {
                compared.push(format!("Filter::CmcEqualsAmount({NUMBER})"));
            } else if let Some(bound) = one.strip_prefix("powerLE")
                && self.is_that_number(bound).is_some()
            {
                compared.push(format!("Filter::PowerAtMostAmount({NUMBER})"));
            } else if one.contains("Chosen") {
                return None;
            } else {
                plain.push(one);
            }
        }
        let rest = if plain.is_empty() {
            kind.to_string()
        } else {
            format!("{kind}.{}", plain.join("+"))
        };
        let mut parts = vec![self.filter_expr_in_zone(&rest, false)?];
        parts.extend(compared);
        let expr = if let [one] = parts.as_slice() {
            one.clone()
        } else {
            format!("Filter::And(&[{}])", parts.join(", "))
        };
        Some(self.body.filter_static("COUNTED", &expr))
    }
}
