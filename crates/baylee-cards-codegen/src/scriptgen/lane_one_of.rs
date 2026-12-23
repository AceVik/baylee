//! "Choose two target creatures controlled by the same player. One of them …,
//! the other …": the targets are one group, somebody names one of the two as
//! the spell resolves, and each instruction behind that speaks of one half.

use super::{Chain, Params, Tx};

/// The sets such a choice is made from, as far as they are the targets alone.
/// The second half needs the line in front to remember its targets.
const TARGETED: &[&str] = &["Creature.targetedBy", "Card.targetedBy"];
const REMEMBERED: &[&str] = &["Creature.IsRemembered", "Card.IsRemembered"];

impl Tx<'_> {
    /// Whether the line behind `TargetOnly` has somebody name one of its
    /// targets, so that a group of two may be read here.
    pub(super) fn lane_one_of_follows(&self, api: &str, p: &Params) -> bool {
        let names_a_target = |line: &Params| {
            line.peek("DefinedCards") == Some("Targeted")
                || line
                    .peek("Choices")
                    .is_some_and(|set| TARGETED.contains(&set) || REMEMBERED.contains(&set))
        };
        match api {
            "ChangeZone" => is_a_random_return(p),
            "ChooseCard" => names_a_target(p),
            "ChoosePlayer" => p
                .peek("SubAbility")
                .and_then(|next| self.svars.get(next.trim()))
                .and_then(|body| Params::parse(body))
                .is_some_and(|(api, next)| api == "ChooseCard" && names_a_target(&next)),
            _ => false,
        }
    }

    /// Reads the whole of it: who names one of the two, what happens to the
    /// one, and what to the other. Nothing is taken from `p` or `sub` unless
    /// all of it is read.
    pub(super) fn lane_one_of_targets(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let target = chain.target.as_deref()?;
        if let Some(effect) = self.random_return(p, sub.as_deref()?, chain) {
            *sub = None;
            return Some(vec![effect]);
        }
        let zone = if target.starts_with("TargetSpec::Object(") {
            None
        } else if target.starts_with("TargetSpec::CardInGraveyard(")
            && target.ends_with(", PlayerRel::You)")
        {
            Some("Graveyard")
        } else {
            return None;
        };
        if chain.target_exact != Some(2) && chain.target_up_to != Some(2) {
            return None;
        }
        let remembers = match (p.peek("RememberTargets"), p.peek("RememberObjects")) {
            (None, None) => false,
            (Some("True"), None) | (None, Some("Targeted")) => true,
            _ => return None,
        };
        let step = |tx: &Self, name: &str| -> Option<(String, Params)> {
            let (api, mut line) = Params::parse(tx.svars.get(name.trim())?)?;
            line.drop_prose();
            Some((api, line))
        };
        let mut effects = Vec::new();
        let (mut api, mut line) = step(self, sub.as_deref()?)?;
        let chooser = if api == "ChoosePlayer" {
            line.take("ChoiceTitle");
            let by_you = matches!(line.take("Defined").as_deref(), None | Some("You"));
            if !by_you || line.take("Choices").as_deref() != Some("Player.Opponent") {
                return None;
            }
            let next = line.take("SubAbility")?;
            if !line.exhausted() {
                return None;
            }
            (api, line) = step(self, &next)?;
            if line.take("Defined").as_deref() != Some("ChosenPlayer") {
                return None;
            }
            effects.push("Effect::ChoosePlayerFrom { among: PlayerRel::Opponent }".to_string());
            "PlayerRel::Chosen"
        } else {
            match line.take("Defined").as_deref() {
                None | Some("You") => "PlayerRel::You",
                Some("TargetedController")
                    if chain.target_constraint == Some("TargetConstraint::SameController") =>
                {
                    "PlayerRel::ControllerOfTarget"
                }
                _ => return None,
            }
        };
        line.take("ChoiceTitle");
        let from_the_targets = match (line.take("DefinedCards"), line.take("Choices")) {
            (Some(set), None) => set == "Targeted",
            (None, Some(set)) => {
                TARGETED.contains(&set.as_str())
                    || (remembers && REMEMBERED.contains(&set.as_str()))
            }
            _ => false,
        };
        let forgets = line.take("ForgetChosen").as_deref() == Some("True");
        if api != "ChooseCard"
            || !from_the_targets
            || line.take("ChoiceZone").as_deref() != zone
            || line.take("Mandatory").as_deref() != Some("True")
            || !matches!(line.take("Amount").as_deref(), None | Some("1"))
        {
            return None;
        }
        let mut next = line.take("SubAbility");
        if !line.exhausted() {
            return None;
        }
        let (mut one, mut other) = (Vec::new(), Vec::new());
        while let Some(name) = next.take() {
            let (api, mut line) = step(self, &name)?;
            if api == "Cleanup" {
                line.entries
                    .retain(|(key, value)| !(key.starts_with("Clear") && value == "True"));
                if !line.exhausted() {
                    return None;
                }
                break;
            }
            next = line.take("SubAbility");
            let who = line.peek("Defined")?.to_string();
            let half = match who.as_str() {
                "ChosenCard" if other.is_empty() => &mut one,
                "Targeted.!ChosenCard" => &mut other,
                "Remembered" if remembers && forgets => &mut other,
                _ => return None,
            };
            if api == "SacrificeAll" && line.entries.len() == 1 {
                // "That player sacrifices one": its controller does, whoever
                // named it.
                half.push("Effect::SacrificeEvent".to_string());
                continue;
            }
            half.extend(self.delegate_event_object_step(
                &api,
                &mut line,
                &who,
                &format!("{who}Controller"),
                &format!("{who}Owner"),
            )?);
        }
        if one.is_empty() {
            return None;
        }
        p.take("RememberTargets");
        p.take("RememberObjects");
        *sub = None;
        effects.push(name_one(chooser, &one, &other));
        Some(effects)
    }

    /// "Tap up to three target creatures. Put a stun counter on one of them":
    /// whether the line puts counters on one of the targets in front of it.
    pub(super) fn lane_counter_on_one(api: &str, p: &Params, chain: &Chain) -> bool {
        api == "PutCounter"
            && chain
                .target
                .as_deref()
                .is_some_and(|target| target.starts_with("TargetSpec::Object("))
            && chain.second_target.is_none()
            && !p.has("ValidTgts")
            && p.peek("Choices").is_some_and(|set| TARGETED.contains(&set))
    }

    /// Reads that line: you name the one as the spell resolves, among the
    /// targets that are still there.
    pub(super) fn lane_counter_on_one_target(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        const WHO: &str = "ChosenCard";
        p.drop_prose();
        p.take("Choices");
        p.take("ChoiceTitle");
        let next = p.take("SubAbility");
        p.entries.push(("Defined".to_string(), WHO.to_string()));
        let put = self.delegate_event_object_step(
            "PutCounter",
            &mut p,
            WHO,
            "ChosenCardController",
            "ChosenCardOwner",
        )?;
        chain.effects.push(name_one("PlayerRel::You", &put, &[]));
        self.chain_sub_ability(next, chain)
    }

    /// "Return two of them at random to the battlefield and put the other on
    /// the bottom of your library": as many of the targets as are left, up to
    /// that number, and what is still in the graveyard behind them.
    fn random_return(&mut self, p: &mut Params, sub: &str, chain: &Chain) -> Option<String> {
        let own_graveyard = chain.target.as_deref().is_some_and(|spec| {
            spec.starts_with("TargetSpec::CardInGraveyard(") && spec.ends_with(", PlayerRel::You)")
        });
        let several = chain.target_exact?;
        if !own_graveyard || p.peek("RememberObjects") != Some("Targeted") {
            return None;
        }
        let (api, mut line) = Params::parse(self.svars.get(sub.trim())?)?;
        line.drop_prose();
        if api != "ChangeZone" || !is_a_random_return(&line) {
            return None;
        }
        let back: u8 = line.take("ChangeNum")?.trim().parse().ok()?;
        let (rest_api, mut rest) = Params::parse(self.svars.get(line.take("SubAbility")?.trim())?)?;
        rest.drop_prose();
        let expected = |line: &mut Params, wanted: &[(&str, &str)]| {
            wanted
                .iter()
                .all(|(key, value)| line.take(key).as_deref() == Some(value))
                && line.exhausted()
        };
        let said = expected(
            &mut line,
            &[
                ("ChangeType", "Card.IsRemembered"),
                ("Origin", "Graveyard"),
                ("Destination", "Battlefield"),
                ("AtRandom", "True"),
                ("Hidden", "True"),
                ("ForgetChanged", "True"),
            ],
        ) && rest_api == "ChangeZoneAll"
            && expected(
                &mut rest,
                &[
                    ("ChangeType", "Card.IsRemembered"),
                    ("Origin", "Graveyard"),
                    ("Destination", "Library"),
                    ("LibraryPosition", "-1"),
                    ("ForgetChanged", "True"),
                ],
            );
        if !said || back == 0 || back >= several {
            return None;
        }
        p.take("RememberObjects");
        let some = |count: u8, to: &str| {
            format!(
                "Effect::ChooseCardConstrained {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Graveyard(PlayerRel::You), filter: &Filter::IsRemembered, \
                 min: 0, max: Amount::Fixed({count}), at_random: true, distinct_names: false, \
                 reveal_chosen: false, movement: {to}, then: &[] }}"
            )
        };
        Some(format!(
            "Effect::RememberTargetsThen {{ then: &[{}, {}] }}",
            some(back, "ChooseMove::Battlefield { tapped: false }"),
            some(several, "ChooseMove::BottomOfLibrary")
        ))
    }
}

/// One of the targets is named: what happens to it, and what to the others.
fn name_one(chooser: &str, one: &[String], other: &[String]) -> String {
    format!(
        "Effect::RememberTargetsThen {{ then: &[Effect::ChooseCardEx {{ chooser: {chooser}, \
         zone: ChooseZone::Remembered, filter: &Filter::Any, min: 1, max: Amount::Fixed(1), \
         reveal_chosen: false, movement: ChooseMove::None, \
         not_chosen_movement: ChooseMove::None, then: &[{}], for_unchosen: &[{}] }}] }}",
        one.join(", "),
        other.join(", ")
    )
}

/// Whether the line puts some of what is remembered on the battlefield,
/// picked at random.
fn is_a_random_return(line: &Params) -> bool {
    line.peek("AtRandom") == Some("True")
        && line.peek("ChangeType") == Some("Card.IsRemembered")
        && line.peek("Origin") == Some("Graveyard")
        && line.peek("Destination") == Some("Battlefield")
}
