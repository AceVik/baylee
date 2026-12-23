//! What a script's `Effect` line says, where the older readers have no word for
//! it: an emblem somebody else gets, and damage dealt to another than the one
//! it was for. Each function answers `None` for a line that is not its own.

use super::{Chain, Params, Tx};

const PLAYERS: [&str; 2] = ["TargetSpec::AnyPlayer", "TargetSpec::AnyOpponent"];

impl Tx<'_> {
    pub(super) fn lane_mixed2_effect(
        &mut self,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if p.has("EffectOwner") {
            return self.effect_emblem_for(p, chain);
        }
        let before = p.clone();
        let readers: [fn(&mut Self, &mut Params, &Chain) -> Option<Vec<String>>; 4] = [
            Self::effect_damage_elsewhere,
            Self::effect_lends_until_cast,
            Self::effect_no_next_untap,
            Self::effect_stays_tapped,
        ];
        for read in readers {
            p.clone_from(&before);
            if let Some(effects) = read(self, p, chain) {
                return Some(effects);
            }
        }
        None
    }

    /// The one static or replacement line `p` names, apart from its prose.
    fn effect_line(&self, p: &mut Params, key: &str) -> Option<(String, Params)> {
        let (mode, mut line) = Params::parse(self.svars.get(p.take(key)?.trim())?)?;
        line.drop_prose();
        Some((mode, line))
    }

    /// "Target land gains '{T}: Add {C}{C}' until this card is cast from exile.
    /// You may cast this card for as long as it remains exiled."
    fn effect_lends_until_cast(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        if chain.target.is_none()
            || !Self::zones_aims_at_one(chain)
            || p.take("RememberObjects").as_deref() != Some("Targeted & Self")
            || p.take("ImprintCards").as_deref() != Some("Self")
            || p.take("Duration").as_deref() != Some("Permanent")
            || p.take("ForgetOnMoved").as_deref() != Some("Exile")
        {
            return None;
        }
        let statics = p.take("StaticAbilities")?;
        let (land, may) = statics.split_once(',')?;
        let mut both = Params::default();
        both.entries.push(("Land".to_string(), land.to_string()));
        both.entries.push(("May".to_string(), may.to_string()));
        let (_, mut land) = self.effect_line(&mut both, "Land")?;
        let (_, mut may) = self.effect_line(&mut both, "May")?;
        let (cast, mut end) = self.effect_line(p, "Triggers")?;
        let itself = |line: &mut Params| {
            line.take("Affected").as_deref() == Some("Card.IsImprinted+IsRemembered")
        };
        if !p.exhausted()
            || may.take("MayPlay").as_deref() != Some("True")
            || !itself(&mut may)
            || may.take("AffectedZone").as_deref() != Some("Exile")
            || !may.exhausted()
            || cast != "SpellCast"
            || end.take("ValidCard").as_deref()
                != Some("Card.IsImprinted+IsRemembered+wasCastFromExile")
            || end.take("Static").as_deref() != Some("True")
            || !self.exiles_itself(end.take("Execute")?.trim())
            || !end.exhausted()
            || land.take("AffectedZone").as_deref() != Some("Battlefield")
            || land.take("Affected").as_deref() != Some("Card.IsRemembered+!IsImprinted")
        {
            return None;
        }
        let ability = land.take("AddAbility")?;
        if !land.exhausted() {
            return None;
        }
        let super::statics::GrantedActivated::Modifier(modifier) =
            self.build_grant_activated_modifier(ability.trim(), "AddAbility$", false)?
        else {
            return None;
        };
        Some(vec![format!(
            "Effect::LendUntilCast {{ modifier: {modifier} }}"
        )])
    }

    /// "Creatures and lands target opponent controls don't untap during their
    /// next untap step."
    fn effect_no_next_untap(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        if !chain
            .target
            .as_deref()
            .is_some_and(|target| PLAYERS.contains(&target))
            || p.take("Duration").as_deref() != Some("Permanent")
            || p.take("RememberObjects").as_deref() != Some("Targeted")
        {
            return None;
        }
        p.take("IsCurse");
        let (mode, mut held) = self.effect_line(p, "StaticAbilities")?;
        let (phase, mut end) = self.effect_line(p, "Triggers")?;
        end.take("TriggerZones");
        if !p.exhausted()
            || mode != "Continuous"
            || !matches!(
                held.take("AffectedZone").as_deref(),
                None | Some("Battlefield")
            )
            || held.take("AddHiddenKeyword").as_deref()
                != Some("This card doesn't untap during your next untap step.")
            || phase != "Phase"
            || end.take("Phase").as_deref() != Some("Untap")
            || end.take("ValidPlayer").as_deref() != Some("Player.IsRemembered")
            || end.take("Static").as_deref() != Some("True")
            || !self.exiles_itself(end.take("Execute")?.trim())
            || !end.exhausted()
        {
            return None;
        }
        // The effect is that player's, so what they control is "yours" to it.
        let theirs = held
            .take("Affected")?
            .split(',')
            .map(|kind| {
                kind.trim()
                    .strip_suffix(".RememberedPlayerCtrl")
                    .map(|kind| format!("{kind}.YouCtrl"))
            })
            .collect::<Option<Vec<_>>>()?
            .join(",");
        if !held.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(&theirs, false)?;
        let filter = self.body.filter_static("HELD", &expr);
        Some(vec![format!(
            "Effect::DontUntapNextUntap {{ who: PlayerRel::Chosen, filter: &{filter} }}"
        )])
    }

    /// "That creature doesn't untap during its controller's untap step for as
    /// long as you control this creature."
    fn effect_stays_tapped(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        if self.on_a_spell
            || !chain
                .target
                .as_deref()
                .is_some_and(|target| target.starts_with("TargetSpec::Object("))
            || p.take("RememberObjects").as_deref() != Some("Targeted")
            || p.take("ForgetOnMoved").as_deref() != Some("Battlefield")
        {
            return None;
        }
        // The script says "in play" where the card says "control".
        let printed = self.oracle.to_ascii_lowercase();
        if !matches!(
            p.take("Duration").as_deref(),
            Some("AsLongAsInPlay" | "AsLongAsControl")
        ) {
            return None;
        }
        let says = |what: &str| printed.contains(&format!(" {what} for as long as you control "));
        let (event, mut held) = self.effect_line(p, "ReplacementEffects")?;
        let modifier = match held.take("ValidStepTurnToController").as_deref() {
            Some("You") if says("doesn't untap during its controller's untap step") => {
                "Modifier::DoesNotUntap"
            }
            None if says("can't become untapped") => {
                "Modifier::Rule(StaticRule::CantBecomeUntapped)"
            }
            _ => return None,
        };
        (p.exhausted()
            && event == "Untap"
            && held.take("ValidCard").as_deref() == Some("Card.IsRemembered")
            && held.take("Layer").as_deref() == Some("CantHappen")
            && held.exhausted())
        .then(|| {
            vec![format!(
                "Effect::ModifyTargets {{ modifier: {modifier}, \
                 duration: Duration::WhileYouControlSource }}"
            )]
        })
    }

    /// "Target opponent gets an emblem with …": the emblem's "you" is that
    /// player (CR 114.2, 113.8).
    fn effect_emblem_for(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        let target = chain.target.as_deref();
        let who = match p.take("EffectOwner")?.as_str() {
            "Targeted" if target.is_some_and(|t| PLAYERS.contains(&t)) => "PlayerRel::Chosen",
            "Player.Opponent" | "Opponent" if target.is_none() => "PlayerRel::EachOpponent",
            _ => return None,
        };
        let emblem = self.emblem_effect_api(p, None)?;
        let [emblem] = emblem.as_slice() else {
            return None;
        };
        let rest = emblem.strip_prefix("Effect::CreateEmblem {")?;
        Some(vec![format!(
            "Effect::CreateEmblemFor {{ who: {who},{rest}"
        )])
    }

    /// "All damage that would be dealt to it this turn is dealt to target
    /// creature instead", "the next time …", "all combat damage …".
    fn effect_damage_elsewhere(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        let event = p.take("ReplacementEffects")?;
        // The permanent is meant as it is now: one that comes back is another.
        if !matches!(
            p.take("Duration").as_deref(),
            None | Some("UntilHostLeavesPlayOrEOT")
        ) {
            return None;
        }
        for key in ["ExileOnMoved", "ForgetOnMoved"] {
            if !matches!(p.take(key).as_deref(), None | Some("Battlefield")) {
                return None;
            }
        }
        // Two of them are both used up by the damage they are for.
        p.take("Stackable");
        p.take("IsCurse");
        let aimed = chain.target.clone();
        match p.take("RememberObjects").as_deref() {
            None => {}
            Some("Targeted") if aimed.is_some() && Self::zones_aims_at_one(chain) => {}
            Some(_) => return None,
        }
        let itself_imprinted = match p.take("ImprintCards").as_deref() {
            None => false,
            Some("Self") => true,
            Some(_) => return None,
        };
        let (kind, mut event) = Params::parse(self.svars.get(event.trim())?)?;
        event.drop_prose();
        if kind != "DamageDone" {
            return None;
        }
        event.take("ActiveZones");
        let itself =
            |word: &str| word == "EffectSource" || (itself_imprinted && word == "IsImprinted");
        let from = match event.take("ValidTarget").as_deref() {
            None => "DealtTo::Anything".to_string(),
            Some("You") => "DealtTo::You".to_string(),
            Some("Opponent") => "DealtTo::AnOpponent".to_string(),
            Some("Creature.EffectSource,You" | "Card.EffectSource,You") => {
                "DealtTo::YouAnd(TargetSpec::ThisObject)".to_string()
            }
            Some("Creature.EffectSource" | "Card.EffectSource") => {
                "DealtTo::Permanent(TargetSpec::ThisObject)".to_string()
            }
            Some("Creature.IsRemembered" | "Card.IsRemembered") => {
                format!("DealtTo::Permanent({})", aimed.as_deref()?)
            }
            Some(both) => {
                let yours = both.strip_prefix("You,")?;
                if !yours.ends_with(".YouCtrl") || yours.contains(',') {
                    return None;
                }
                let expr = self.filter_expr_in_zone(yours, false)?;
                let yours = self.body.filter_static("SHIELDED", &expr);
                format!("DealtTo::YouAndYours(&{yours})")
            }
        };
        let by = match event.take("ValidSource").as_deref() {
            None => "DealtBy::Anything".to_string(),
            Some("Creature.IsRemembered" | "Card.IsRemembered") => {
                format!("DealtBy::Object({})", aimed.as_deref()?)
            }
            Some(source)
                if source
                    .strip_prefix("Card.")
                    .or_else(|| source.strip_prefix("Creature."))
                    .is_some_and(itself) =>
            {
                "DealtBy::Object(TargetSpec::ThisObject)".to_string()
            }
            // "An instant or sorcery spell would deal damage": nothing but a
            // spell is an instant while it deals damage.
            Some("Instant,Sorcery") => "DealtBy::Matching(&Filter::INSTANT_OR_SORCERY)".to_string(),
            Some(_) => return None,
        };
        let combat_only = match event.take("IsCombat").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let to = event.take("DamageTarget");
        let body = event.take("ReplaceWith")?;
        if !event.exhausted() {
            return None;
        }
        let (to, next) = self.effect_dealt_to(&body, to.as_deref(), itself_imprinted)?;
        let to = match to {
            "Remembered" => format!("DealtInsteadTo::Target({})", aimed.as_deref()?),
            "You" => "DealtInsteadTo::You".to_string(),
            "ReplacedSourceController" => "DealtInsteadTo::ItsController".to_string(),
            _ => return None,
        };
        // "The next time" is a word of the card, and so is "combat damage".
        let printed = self.oracle.to_ascii_lowercase();
        if next != printed.contains("the next time ")
            || combat_only != printed.contains("combat damage")
        {
            return None;
        }
        Some(vec![format!(
            "Effect::DealtInstead(&DealtInstead {{ from: {from}, by: {by}, \
             combat_only: {combat_only}, next: {next}, to: {to} }})"
        )])
    }

    /// Who is dealt the damage, and whether only the next damage is meant.
    fn effect_dealt_to(
        &self,
        body: &str,
        to: Option<&str>,
        itself_imprinted: bool,
    ) -> Option<(&'static str, bool)> {
        const WHO: [&str; 3] = ["Remembered", "You", "ReplacedSourceController"];
        let (api, mut dealt) = self.named_step(Some(body))?;
        let after = dealt.take("SubAbility");
        if api == "DealDamage" {
            // The same source deals as much of it to somebody else.
            let amount = dealt.take("NumDmg")?;
            let who = dealt.take("Defined")?;
            return (after.is_none()
                && to.is_none()
                && itself_imprinted
                && dealt.take("CombatDamage").as_deref() == Some("True")
                && dealt.take("DamageSource").as_deref() == Some("Imprinted")
                && self.svars.get(amount.trim())?.trim() == "ReplaceCount$DamageAmount"
                && dealt.exhausted())
            .then(|| WHO.iter().find(|one| **one == who).map(|one| (*one, true)))
            .flatten();
        }
        dealt.take("VarType");
        if api != "ReplaceEffect"
            || dealt.take("VarName").as_deref() != Some("Affected")
            || dealt.take("VarValue").as_deref() != to
            || !dealt.exhausted()
        {
            return None;
        }
        let next = match after {
            None => false,
            Some(name) => {
                let (api, mut over) = self.named_step(Some(&name))?;
                if api != "ChangeZone"
                    || over.take("Defined").as_deref() != Some("Self")
                    || over.take("Origin").as_deref() != Some("Command")
                    || over.take("Destination").as_deref() != Some("Exile")
                    || !over.exhausted()
                {
                    return None;
                }
                true
            }
        };
        WHO.iter()
            .find(|one| Some(**one) == to)
            .map(|one| (*one, next))
    }
}
