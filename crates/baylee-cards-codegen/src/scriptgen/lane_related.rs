//! Groups of targets that stand in a relation to one another: "two target
//! creatures controlled by different players", "up to six target creature
//! cards with different names".

use super::{Chain, Params, Tx};

/// The script's name for a relation, the words the card has for it, and the
/// relation. One name stands for two of them: only the card tells a card type
/// from a permanent type.
const RELATIONS: &[(&str, &[&str], &str)] = &[
    (
        "TargetsWithDifferentControllers",
        &[
            "controlled by different players",
            "with different controllers",
        ],
        "TargetConstraint::Related(TargetRelation::DifferentControllers)",
    ),
    (
        "TargetsWithSameCardType",
        &["that share a card type"],
        "TargetConstraint::Related(TargetRelation::SharesCardType)",
    ),
    (
        "TargetsWithSameCardType",
        &["that share a permanent type"],
        "TargetConstraint::Related(TargetRelation::SharesPermanentType)",
    ),
    (
        "TargetsWithSameCreatureType",
        &["that share a creature type"],
        "TargetConstraint::Related(TargetRelation::SharesCreatureType)",
    ),
    (
        "TargetsWithDifferentNames",
        &["with different names"],
        "TargetConstraint::Related(TargetRelation::DifferentNames)",
    ),
    (
        "TargetsWithEqualToughness",
        &["with equal toughness"],
        "TargetConstraint::Related(TargetRelation::SameToughness)",
    ),
];

/// The script's parameter and value for what a second target has to do with
/// the first one, and the filter that asks it of the first.
const PARTNERS: &[(&str, &str, &str)] = &[
    (
        "TargetsWithSharedCardType",
        "ParentTarget",
        "Filter::SharesCardTypeWithReference",
    ),
    (
        "TargetsWithRelatedProperty",
        "LECMC",
        "Filter::CmcAtMostAmount(&Amount::GreatestManaValueAmong(&Filter::Reference))",
    ),
    (
        "TargetsWithRelatedProperty",
        "LEPower",
        "Filter::PowerAtMostReference",
    ),
    (
        "TargetsWithDefinedController",
        "ParentTargetedController",
        "Filter::Not(&Filter::NotControlledByReferenceController)",
    ),
];

/// "Two target creatures that share no creature types … fight each other".
const RIVALS: &str = "TargetsWithoutSameCreatureType";

/// "Exchange control of two target …" where the two are one related group.
const EXCHANGE: &str = "Effect::ExchangeControl";

impl Tx<'_> {
    /// Reads the relation of a group of targets, and with it how many there
    /// are. `Some(false)` leaves a line without one to the ordinary reader;
    /// a relation this can't place refuses the line.
    ///
    /// `many` says whether the line's effect takes every target of a group.
    pub(super) fn lane_related_targets(
        &mut self,
        api: &str,
        p: &mut Params,
        (valid, spec): (&str, &str),
        many: bool,
        chain: &mut Chain,
    ) -> Option<bool> {
        let Some((key, _, _)) = RELATIONS
            .iter()
            .find(|(key, _, _)| p.peek(key) == Some("True"))
        else {
            return Some(false);
        };
        let oracle = self.oracle.to_ascii_lowercase();
        let named: Vec<_> = RELATIONS
            .iter()
            .filter(|(name, words, _)| {
                name == key && words.iter().any(|said| oracle.contains(said))
            })
            .collect();
        let [(_, _, constraint)] = named[..] else {
            return self.deny(format!("`{key}` in words the card does not have"));
        };
        let exchange = api == "ExchangeControl" && !p.has("Defined") && !p.has("SubAbility");
        let objects = ["TargetSpec::Object(", "TargetSpec::CardInGraveyard("]
            .iter()
            .any(|of| spec.starts_with(of));
        if !(many || exchange) || !objects || chain.target_constraint.is_some() {
            return self.deny(format!("`{key}` on `{api}`"));
        }
        let (min, max) = (p.peek("TargetMin")?.trim(), p.peek("TargetMax")?.trim());
        let every = self.every_related(constraint, max, valid);
        match (min.parse::<u8>().ok()?, max.parse::<u8>()) {
            (0, Err(_)) if every && !exchange => chain.target_up_to = Some(u8::MAX),
            (0, Ok(max)) if (2..u8::MAX).contains(&max) && !exchange => {
                chain.target_up_to = Some(max);
            }
            (2, Ok(2)) => chain.target_exact = Some(2),
            _ => return self.deny(format!("`{key}` for {min} to {max} targets")),
        }
        for taken in ["TargetMin", "TargetMax", key] {
            p.take(taken);
        }
        chain.target_constraint = Some(constraint);
        Some(true)
    }

    /// "Target permanent an opponent controls that shares a card type with it",
    /// "another target creature that player controls": what the second target
    /// has to do with the first, where that is one permanent.
    pub(super) fn lane_related_partner_words(
        p: &Params,
        chain: &Chain,
    ) -> Option<&'static (&'static str, &'static str, &'static str)> {
        let one_permanent = chain
            .target
            .as_deref()
            .is_some_and(|spec| spec.starts_with("TargetSpec::Object("))
            && chain.target_exact.is_none()
            && chain.target_range.is_none()
            && chain.target_up_to.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && chain.target_constraint.is_none();
        PARTNERS.iter().find(|(key, value, _)| {
            one_permanent && p.peek(key) == Some(value) && !p.has("TargetsWithSharedTypes")
        })
    }

    /// The requirement of such a second target.
    pub(super) fn lane_related_partner(
        &mut self,
        valid: &str,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<String> {
        let (key, _, relation) = Self::lane_related_partner_words(p, chain)?;
        let mut parts = vec![self.filter_expr(valid)?, (*relation).to_string()];
        match p.take("TargetUnique").as_deref() {
            None => {}
            Some("True") => parts.push("Filter::Not(&Filter::Reference)".to_string()),
            Some(_) => return None,
        }
        p.take(key);
        parts.retain(|part| part != "Filter::Any");
        let name = self
            .body
            .filter_static("TARGET", &format!("Filter::And(&[{}])", parts.join(", ")));
        Some(format!("TargetSpec::Object(&{name})"))
    }

    /// The second of two creatures that fight and share no creature type: a
    /// fight has a slot for each of them, so the relation is asked of the
    /// second. The parameter stays for [`Self::lane_related_takes_rivals`].
    pub(super) fn lane_related_rivals(
        &mut self,
        valid: &str,
        p: &Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if p.peek(RIVALS) == Some("True") {
            let expr = self.filter_expr(valid)?;
            let name = self.body.filter_static(
                "TARGET",
                &format!(
                    "Filter::And(&[{expr}, \
                     Filter::Not(&Filter::SharesCreatureTypeWith(&Filter::Reference))])"
                ),
            );
            chain.second_target = Some(format!("TargetSpec::Object(&{name})"));
        }
        Some(())
    }

    /// Whether the two targets of a fight are such a pair.
    pub(super) fn lane_related_takes_rivals(p: &mut Params) -> bool {
        p.take(RIVALS).as_deref() == Some("True")
    }

    /// Whether a most number of targets is no limit: as many as there are
    /// players, where no two targets share one, or as many as there are
    /// permanents of the kind the line targets.
    fn every_related(&self, constraint: &str, max: &str, valid: &str) -> bool {
        let most = self.svars.get(max).map_or(max, |def| def.trim());
        (most == "PlayerCountPlayers$Amount" && constraint.contains("DifferentControllers"))
            || most
                .strip_prefix("Count$Valid ")
                .is_some_and(|counted| counted.trim() == valid.trim())
    }

    /// "Exchange control of two target permanents that share a card type". A
    /// line of this kind names two targets in one group only where they stand
    /// in a relation ([`Self::lane_related_targets`]).
    pub(super) fn lane_related_exchange(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        if !targets_here
            || single_target
            || !target.is_some_and(|spec| spec.starts_with("TargetSpec::Object("))
            || p.has("Defined")
        {
            return None;
        }
        Some(vec![Self::lane_related_may_exchange(p)?])
    }

    /// "You may exchange control of …": asked as it resolves.
    pub(super) fn lane_related_may_exchange(p: &mut Params) -> Option<String> {
        Some(match p.take("Optional").as_deref() {
            None | Some("False") => EXCHANGE.to_string(),
            Some("True") => format!("Effect::MayDo {{ effects: &[{EXCHANGE}] }}"),
            Some(_) => return None,
        })
    }
}
