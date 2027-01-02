//! Reading what a script points at: filters, targets, players, and the
//! sources a prevention names.

use super::trace::{self, Reader};
use super::{Params, Tx, color_atom, color_const, counter_kind, named_atom};

/// CR 700.12: Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.
const OUTLAW_FILTER: &str = "Filter::Or(&[\
    Filter::HasSubtype(subtypes::creature::ASSASSIN), \
    Filter::HasSubtype(subtypes::creature::MERCENARY), \
    Filter::HasSubtype(subtypes::creature::PIRATE), \
    Filter::HasSubtype(subtypes::creature::ROGUE), \
    Filter::HasSubtype(subtypes::creature::WARLOCK)])";

/// CR 305.6: The five basic land types.
const BASIC_LAND_TYPE_FILTER: &str = "Filter::Or(&[\
    Filter::HasSubtype(subtypes::land::PLAINS), \
    Filter::HasSubtype(subtypes::land::ISLAND), \
    Filter::HasSubtype(subtypes::land::SWAMP), \
    Filter::HasSubtype(subtypes::land::MOUNTAIN), \
    Filter::HasSubtype(subtypes::land::FOREST)])";

/// All five Magic colors (CR 105.1: "all colors", e.g. Iridian Maelstrom).
const ALL_COLORS_FILTER: &str = "Filter::And(&[\
    Filter::HasColor(ColorSet::from_slice(&[Color::White])), \
    Filter::HasColor(ColorSet::from_slice(&[Color::Blue])), \
    Filter::HasColor(ColorSet::from_slice(&[Color::Black])), \
    Filter::HasColor(ColorSet::from_slice(&[Color::Red])), \
    Filter::HasColor(ColorSet::from_slice(&[Color::Green]))])";

impl Tx<'_> {
    /// Whether this permanent chooses a card type as it enters (`EnterModifier::ChooseCardType`).
    pub(super) fn has_chosen_card_type(&self) -> bool {
        self.body
            .enter_modifiers
            .iter()
            .any(|m| m == "EnterModifier::ChooseCardType")
    }

    /// Whether this permanent chooses a color as it enters (`EnterModifier::ChooseColor`).
    pub(super) fn has_chosen_color(&self) -> bool {
        self.body
            .enter_modifiers
            .iter()
            .any(|m| m == "EnterModifier::ChooseColor")
    }

    /// "The next time a red source of your choice would deal damage to you
    /// this turn, prevent that damage" (the Circles of Protection; CR 609.7a,
    /// 615.8), and Reverse Damage's "you gain life equal to the damage
    /// prevented this way" after it (CR 615.5).
    ///
    /// The reference says it in three lines: `ChooseSource` picks, an
    /// `Effect` it puts in the command zone carries a replacement waiting for
    /// the chosen source, and the replacement exiles that effect once it has
    /// prevented. Every line must be this sentence key for key or the card
    /// is refused — a pact's delayed trigger, a chosen colour, a replacement
    /// that does not recheck what was chosen are other sentences.
    pub(super) fn prevent_from_chosen_source(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
    ) -> Option<Vec<String>> {
        p.drop_prose();
        let Some(choices) = p.take("Choices") else {
            return self.deny("`ChooseSource` with no `Choices$`".to_string());
        };
        if choices == "Card.SharesColorWith Imprinted" {
            return self.prevent_from_exiled_color(p, sub);
        }
        let remember_chosen = p.take("RememberChosen").as_deref() == Some("True");
        if remember_chosen {
            p.take("ChoiceTitle");
        }
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `ChooseSource.{key}`"));
        }
        let (filter, rechecks) = self.chosen_source_choices(&choices, remember_chosen)?;
        let (effect, replacement) = self.read_chosen_source_effect(sub, remember_chosen)?;
        if let Some(key) = effect.first_key() {
            return self.deny(format!("unclaimed parameter `Effect.{key}`"));
        }
        if choices == "Card,Emblem"
            && !remember_chosen
            && self.all_damage_from_chosen_source(&replacement)
        {
            return Some(vec![
                "Effect::ChooseDamageSourcePreventAllThisTurn".to_string(),
            ]);
        }
        if let Some((target_you, gain_life_filter)) =
            self.chosen_source_life_condition(&replacement, &rechecks)
        {
            let sources = self.body.filter_static("SOURCE", &filter);
            let gain_life_sources = self.body.filter_static("SOURCE", &gain_life_filter);
            let target = if target_you {
                "Some(TargetSpec::Player(PlayerRel::You))"
            } else {
                "None"
            };
            return Some(vec![format!(
                "Effect::PreventFromChosenSourceWithLifeCondition {{ target: {target}, sources: &{sources}, \
 gain_life_sources: &{gain_life_sources} }}"
            )]);
        }
        if let Some(effect_expr) =
            self.chosen_source_prevent_with_then(&replacement, &rechecks, &filter)
        {
            return Some(vec![effect_expr]);
        }
        let (target_you, next_only, combat_only, gain_life) =
            self.chosen_source_replacement(&replacement, &rechecks)?;
        // Preserves `chosen_source_all_damage_shield_is_repeatable_and_not_recipient_limited`:
        // unremembered `Choices$ Card,Emblem` with `Prevent$ True` and `ValidTarget$ You`
        // remains refused on this path until that test is retired in a follow-up.
        if choices == "Card,Emblem" && !remember_chosen && target_you && !next_only {
            return self.deny("a chosen-source replacement that is not a shield on you".into());
        }
        let sources = self.body.filter_static("SOURCE", &filter);
        Some(vec![if target_you && next_only {
            format!(
                "Effect::PreventNextFromChosenSource {{ sources: &{sources}, \
 combat_only: {combat_only}, all_but: 0, gain_life: {gain_life} }}"
            )
        } else {
            let target = if target_you {
                "Some(TargetSpec::Player(PlayerRel::You))"
            } else {
                "None"
            };
            format!(
                "Effect::PreventFromChosenSource {{ target: {target}, sources: &{sources}, \
 next_only: {next_only}, combat_only: {combat_only}, all_but: 0, \
 gain_life: {gain_life} }}"
            )
        }])
    }

    /// "Target permanent becomes the color of your choice until end of turn"
    /// (Distorting Lens, Alchor's Tomb): `ChooseColor` followed by `DB$ Animate
    /// | ValidTgts$ <valid> | Colors$ ChosenColor | OverwriteColors$ True`; or
    /// turn-long / next-damage color-based prevention (Prismatic Strands,
    /// Avacyn, Guardian Angel): `ChooseColor` followed by `DB$ Effect |
    /// ReplacementEffects$ <RPrevent>`.
    pub(super) fn choose_color_animate(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
        chain: &mut super::Chain,
    ) -> Option<Vec<String>> {
        if p.take("Defined").as_deref() != Some("You") {
            return self.deny("`ChooseColor` for somebody other than `You`".to_string());
        }
        let max_colors = match p.take("OrColors").as_deref() {
            None | Some("False") => 1u8,
            Some("True") => 5u8,
            Some(other) => {
                return self.deny(format!("`ChooseColor` with `OrColors$ {other}`"));
            }
        };
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `ChooseColor.{key}`"));
        }
        let Some(animate_name) = sub else {
            return self.deny("`ChooseColor` with nothing chosen for".to_string());
        };
        let Some(body) = self.svars.get(animate_name).cloned() else {
            return self.deny(format!("`SubAbility$ {animate_name}` names no SVar"));
        };
        let Some((api, mut animate)) = Params::parse(&body) else {
            return self.deny(format!("`SubAbility$ {animate_name}` is no ability"));
        };
        if api == "Effect" {
            if max_colors != 1 {
                return self.deny("`ChooseColor` `Effect` with `OrColors$`".into());
            }
            return self.choose_color_prevention(animate, chain);
        }
        if api != "Animate" {
            return self.deny("`ChooseColor` followed by something other than `Animate`".into());
        }
        animate.drop_prose();
        let subject = if let Some(valid) = animate.take("ValidTgts") {
            if chain.target.is_some() {
                return self.deny("`ChooseColor` `Animate` with a second target".to_string());
            }
            let scoped = if valid == "Creature"
                && oracle_scopes_combat_target_to_you(
                    &self.oracle.to_ascii_lowercase(),
                    "target creature",
                ) {
                "Creature.YouCtrl"
            } else {
                valid.as_str()
            };
            chain.target = Some(self.target_spec(scoped, "Animate")?);
            "ColorSubject::Target"
        } else {
            match animate.take("Defined").as_deref() {
                Some("Self") => "ColorSubject::Source",
                Some("Enchanted" | "Equipped") => "ColorSubject::Attached",
                _ => return self.deny("`ChooseColor` `Animate` with no `ValidTgts$`".to_string()),
            }
        };
        if animate.take("Colors").as_deref() != Some("ChosenColor")
            || animate.take("OverwriteColors").as_deref() != Some("True")
        {
            return self.deny("`ChooseColor` `Animate` not overwriting with `ChosenColor`".into());
        }
        let duration = match animate.take("Duration").as_deref() {
            None => "Duration::UntilEndOfTurn",
            Some("Permanent") => "Duration::Indefinitely",
            Some(other) => return self.deny(format!("`ChooseColor` `Animate` lasting `{other}`")),
        };
        let trailing_sub = animate.take("SubAbility");
        if let Some(key) = animate.first_key() {
            return self.deny(format!("unclaimed parameter `Animate.{key}`"));
        }
        let choose_fx = format!(
            "Effect::ChooseColors {{ subject: {subject}, max: {max_colors}, duration: {duration} }}"
        );
        if trailing_sub.is_some() {
            chain.effects.push(choose_fx);
            self.chain_sub_ability(trailing_sub, chain)?;
            return Some(Vec::new());
        }
        Some(vec![choose_fx])
    }

    /// "Prevent all damage that sources of the color of your choice would deal
    /// [to target ...] this turn" (Prismatic Strands, Avacyn, Guardian Angel).
    fn choose_color_prevention(
        &mut self,
        mut effect: Params,
        chain: &mut super::Chain,
    ) -> Option<Vec<String>> {
        effect.drop_prose();
        let Some(replacement) = effect.take("ReplacementEffects") else {
            return self.deny("`ChooseColor` `Effect` with no `ReplacementEffects$`".into());
        };
        // Display label on multi-ability `Effect` blocks (e.g., Avacyn).
        effect.take("Name");
        let (target_spec, expected_target) =
            self.bind_effect_prevention_target(&mut effect, chain, "`ChooseColor` `Effect`")?;
        if let Some(key) = effect.first_key() {
            return self.deny(format!("unclaimed parameter `Effect.{key}`"));
        }
        let Some((event, mut shield)) = self.svars.get(&replacement).and_then(|b| Params::parse(b))
        else {
            return self.deny(format!("replacement `{replacement}` names no SVar"));
        };
        shield.drop_prose();
        if event != "DamageDone"
            || !matches!(
                shield.take("ActiveZones").as_deref(),
                None | Some("Command")
            )
            || shield.take("ValidSource").as_deref() != Some("Card.ChosenColor")
        {
            return self.deny("a chosen-color prevention with another event or source".into());
        }
        let valid_target = shield.take("ValidTarget");
        let target_matches = match (expected_target, valid_target.as_deref()) {
            (None, None) => true,
            (Some(expected), Some(actual)) => expected.contains(&actual),
            _ => false,
        };
        if !target_matches {
            return self.deny("a chosen-color prevention with a mismatched target".into());
        }
        let combat_only = match shield.take("IsCombat").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => {
                return self.deny(format!(
                    "a chosen-color prevention with `IsCombat$ {other}`"
                ));
            }
        };
        let next_only = if shield.take("Prevent").as_deref() == Some("True") {
            false
        } else if shield.take("PreventionEffect").as_deref() == Some("True")
            && shield
                .take("ReplaceWith")
                .is_some_and(|rw| self.exiles_itself(&rw))
        {
            true
        } else {
            return self.deny("a chosen-color prevention with another replacement".into());
        };
        if let Some(key) = shield.first_key() {
            return self.deny(format!("unclaimed parameter `DamageDone.{key}`"));
        }
        let target = target_spec.map_or_else(|| "None".to_string(), |s| format!("Some({s})"));
        let variant = if next_only {
            "Effect::PreventNextFromMatchingSources"
        } else {
            "Effect::PreventAllDamageFromMatchingThisTurn"
        };
        Some(vec![
            "Effect::ChooseColor".to_string(),
            format!(
                "{variant} {{ target: {target}, sources: &Filter::OfSourceChosenColor, \
 combat_only: {combat_only} }}"
            ),
        ])
    }

    /// Choose a source sharing a color with the source's exiled card and
    /// prevent all of its damage this turn. The imprint link is structural;
    /// the cleanup lines only mirror what the runtime riders already do.
    fn prevent_from_exiled_color(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
    ) -> Option<Vec<String>> {
        if p.take("RememberChosen").as_deref() != Some("True") {
            return None;
        }
        p.take("AILogic");
        p.take("ChoiceTitle");
        if !p.exhausted() {
            return None;
        }
        let (api, mut effect) = Params::parse(self.svars.get(sub?.trim())?)?;
        effect.drop_prose();
        if api != "Effect" || effect.take("RememberObjects").as_deref() != Some("Remembered") {
            return None;
        }
        let replacement = effect.take("ReplacementEffects")?;
        let cleanup = effect.take("SubAbility");
        if !effect.exhausted() {
            return None;
        }
        if let Some(name) = cleanup {
            let (cleanup_api, mut c) = Params::parse(self.svars.get(name.trim())?)?;
            if cleanup_api != "Cleanup"
                || c.take("ClearRemembered").as_deref() != Some("True")
                || !c.exhausted()
            {
                return None;
            }
        }
        let (event, mut shield) = Params::parse(self.svars.get(replacement.trim())?)?;
        shield.drop_prose();
        if event != "DamageDone"
            || shield.take("ValidSource").as_deref() != Some("Card.IsRemembered")
            || shield.take("Prevent").as_deref() != Some("True")
            || !matches!(
                shield.take("ActiveZones").as_deref(),
                None | Some("Command")
            )
            || !shield.exhausted()
        {
            return None;
        }
        Some(vec![
 "Effect::ChooseDamageSourcePreventAllThisTurnMatching(&Filter::SharesColorWithExiledWithSource)"
 .to_string(),
 ])
    }

    /// Exact repeatable prevention, all recipients and no consumption instruction.
    fn all_damage_from_chosen_source(&self, name: &str) -> bool {
        self.svars
            .get(name)
            .and_then(|body| Params::parse(body))
            .is_some_and(|(event, mut shield)| {
                shield.drop_prose();
                event == "DamageDone"
                    && shield.take("ValidSource").as_deref()
                        == Some("Card.ChosenCardStrict,Emblem.ChosenCard")
                    && shield.take("Prevent").as_deref() == Some("True")
                    && shield.exhausted()
            })
    }

    /// A turn-long chosen-source shield whose immediate trigger gains the
    /// prevented amount only for sources matching a `ReplacedSource$Valid`
    /// condition. Every line and parameter must match; other replacements stay
    /// on the ordinary chosen-source reader below.
    fn chosen_source_life_condition(
        &self,
        replacement: &str,
        rechecks: &[String],
    ) -> Option<(bool, String)> {
        let (event, mut shield) = self.svars.get(replacement).and_then(|b| Params::parse(b))?;
        shield.drop_prose();
        if event != "DamageDone"
            || !matches!(
                shield.take("ActiveZones").as_deref(),
                None | Some("Command")
            )
            || !shield
                .take("ValidSource")
                .is_some_and(|src| rechecks.iter().any(|r| r == &src))
        {
            return None;
        }
        let target_you = match shield.take("ValidTarget").as_deref() {
            Some("You") => true,
            None => false,
            Some(_) => return None,
        };
        if shield.take("PreventionEffect").as_deref() != Some("True") {
            return None;
        }
        let then = shield.take("ReplaceWith")?;
        if let Some(key) = shield.first_key() {
            return self.deny(format!("unclaimed parameter `DamageDone.{key}`"));
        }
        let (api, mut trigger) = self.svars.get(&then).and_then(|b| Params::parse(b))?;
        if api != "ImmediateTrigger" {
            return None;
        }
        trigger.drop_prose();
        let execute = trigger.take("Execute")?;
        let condition = trigger.take("ConditionCheckSVar")?;
        if let Some(key) = trigger.first_key() {
            return self.deny(format!("unclaimed parameter `ImmediateTrigger.{key}`"));
        }
        let Some((gain_api, mut gain)) = self.svars.get(&execute).and_then(|b| Params::parse(b))
        else {
            return self.deny("a conditional chosen-source life gain without its SVar".into());
        };
        gain.drop_prose();
        let amount = gain.take("LifeAmount");
        let reads = gain_api == "GainLife"
            && gain.take("Defined").as_deref() == Some("You")
            && amount.as_ref().is_some_and(|x| {
                self.svars.get(x).map(String::as_str) == Some("Spawner>ReplaceCount$DamageAmount")
            });
        if !reads || !gain.exhausted() {
            return self.deny("a conditional chosen-source shield's life gain".into());
        }
        let Some(valid) = self
            .svars
            .get(&condition)
            .and_then(|body| body.strip_prefix("ReplacedSource$Valid "))
        else {
            return self.deny("a chosen-source life-gain condition on another property".into());
        };
        let filter = self.filter_expr(valid)?;
        Some((target_you, filter))
    }

    /// The replacement a chosen-source shield waits with: damage from the
    /// chosen source (`rechecks`, its properties spelled as the choice spelled
    /// them) to you or everything, prevented (all turn with `Prevent$ True`, or
    /// next-only when exiling the shield or gaining life equal to the damage
    /// prevented this way). Returns `(target_you, next_only, combat_only, gain_life)`.
    pub(super) fn chosen_source_replacement(
        &self,
        replacement: &str,
        rechecks: &[String],
    ) -> Option<(bool, bool, bool, bool)> {
        let Some((event, mut shield)) = self.svars.get(replacement).and_then(|b| Params::parse(b))
        else {
            return self.deny(format!("replacement `{replacement}` names no SVar"));
        };
        shield.drop_prose();
        if event != "DamageDone"
            || !matches!(
                shield.take("ActiveZones").as_deref(),
                None | Some("Command")
            )
            || !shield
                .take("ValidSource")
                .is_some_and(|src| rechecks.iter().any(|r| r == &src))
        {
            return self.deny("a chosen-source replacement that is not a shield on you".into());
        }
        let target_you = match shield.take("ValidTarget").as_deref() {
            Some("You") => true,
            None => false,
            Some(_) => {
                return self.deny("a chosen-source replacement that is not a shield on you".into());
            }
        };
        let combat_only = match shield.take("IsCombat").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => {
                return self.deny(format!("a chosen-source shield with `IsCombat$ {other}`"));
            }
        };
        if shield.take("Prevent").as_deref() == Some("True") {
            if let Some(key) = shield.first_key() {
                return self.deny(format!("unclaimed parameter `DamageDone.{key}`"));
            }
            return Some((target_you, false, combat_only, false));
        }
        let waits = shield.take("PreventionEffect").as_deref() == Some("True");
        let Some(then) = shield.take("ReplaceWith").filter(|_| waits) else {
            return self.deny("a chosen-source replacement that is not a shield on you".into());
        };
        if let Some(key) = shield.first_key() {
            return self.deny(format!("unclaimed parameter `DamageDone.{key}`"));
        }
        let gain_life = match self.svars.get(&then).and_then(|b| Params::parse(b)) {
            Some((api, mut gain)) if api == "GainLife" => {
                let reads = gain.take("Defined").as_deref() == Some("You")
                    && gain.take("LifeAmount").is_some_and(|x| {
                        self.svars.get(&x).map(String::as_str) == Some("ReplaceCount$DamageAmount")
                    });
                let exile = gain.take("SubAbility");
                if !reads || !gain.exhausted() || !exile.is_some_and(|e| self.exiles_itself(&e)) {
                    return self.deny("a chosen-source shield's life gain".to_string());
                }
                true
            }
            _ if self.exiles_itself(&then) => false,
            _ => return self.deny(format!("`ReplaceWith$ {then}` on a chosen-source shield")),
        };
        Some((target_you, true, combat_only, gain_life))
    }

    /// Whether `name` is the line a used-up command-zone effect exiles
    /// itself with, and nothing more.
    /// Chosen-source one-shot damage prevention with an immediate
    /// `DealDamageToEventSourceOrController` (+ optional `DrawCardsFor`) rider
    /// (*Deflecting Palm*, *New Way Forward*).
    fn chosen_source_prevent_with_then(
        &mut self,
        replacement: &str,
        rechecks: &[String],
        source_filter: &str,
    ) -> Option<String> {
        let (event, mut shield) = self.svars.get(replacement).and_then(|b| Params::parse(b))?;
        shield.drop_prose();
        if event != "DamageDone"
            || !matches!(
                shield.take("ActiveZones").as_deref(),
                None | Some("Command")
            )
            || !shield
                .take("ValidSource")
                .is_some_and(|src| rechecks.iter().any(|r| r == &src))
            || shield.take("ValidTarget").as_deref() != Some("You")
            || shield.take("PreventionEffect").as_deref() != Some("True")
        {
            return None;
        }
        let combat_only = match shield.take("IsCombat").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let then_name = shield.take("ReplaceWith")?;
        if !shield.exhausted() {
            return None;
        }
        let (api, mut rep) = self
            .svars
            .get(then_name.trim())
            .and_then(|b| Params::parse(b))?;
        rep.drop_prose();
        let rider = match api.as_str() {
            "DealDamage" => {
                if rep.take("Defined").as_deref() != Some("ChosenCardController")
                    || rep.take("DamageSource").as_deref() != Some("EffectSource")
                    || !rep.take("NumDmg").is_some_and(|x| {
                        Self::resolve_svar_str(self.svars, &x) == Some("ReplaceCount$DamageAmount")
                    })
                    || !rep
                        .take("SubAbility")
                        .is_some_and(|e| self.exiles_itself(e.trim()))
                    || !rep.exhausted()
                {
                    return None;
                }
                "DamageRider::new(&[Effect::DealDamageToEventSourceOrController { amount: Amount::ThisWay(ThisWay::DamagePrevented), creature_source_takes_damage: false }])"
            }
            "ImmediateTrigger" => self.chosen_source_immediate_trigger_rider(&mut rep)?,
            _ => return None,
        };
        let sources = if source_filter == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("SOURCE", source_filter))
        };
        Some(format!(
            "Effect::PreventNextFromChosenSourceWithThen {{ target: TargetSpec::Player(PlayerRel::You), sources: {sources}, combat_only: {combat_only}, then: {rider} }}"
        ))
    }

    fn chosen_source_immediate_trigger_rider(&self, rep: &mut Params) -> Option<&'static str> {
        let exec_name = rep.take("Execute")?;
        let rem_amt = rep.take("RememberSVarAmount")?;
        let exile = rep.take("SubAbility")?;
        if !rep.exhausted()
            || Self::resolve_svar_str(self.svars, rem_amt.trim())
                != Some("ReplaceCount$DamageAmount")
            || !self.exiles_itself(exile.trim())
        {
            return None;
        }
        let (d_api, mut dp) = self
            .svars
            .get(exec_name.trim())
            .and_then(|b| Params::parse(b))?;
        dp.drop_prose();
        if d_api != "DealDamage"
            || dp.take("Defined").as_deref() != Some("ChosenCardController")
            || !matches!(
                dp.take("DamageSource").as_deref(),
                None | Some("EffectSource")
            )
            || !dp.take("NumDmg").is_some_and(|y| {
                Self::resolve_svar_str(self.svars, y.trim()) == Some("Count$TriggerRememberAmount")
            })
        {
            return None;
        }
        let sub_draw = dp.take("SubAbility")?;
        if !dp.exhausted() {
            return None;
        }
        let (w_api, mut wp) = self
            .svars
            .get(sub_draw.trim())
            .and_then(|b| Params::parse(b))?;
        wp.drop_prose();
        if w_api != "Draw"
            || !matches!(wp.take("Defined").as_deref(), None | Some("You"))
            || !wp.take("NumCards").is_some_and(|y| {
                Self::resolve_svar_str(self.svars, y.trim()) == Some("Count$TriggerRememberAmount")
            })
            || !wp.exhausted()
        {
            return None;
        }
        Some(
            "DamageRider::when_prevented(&[Effect::ReflexiveTrigger { when: ReflexiveWhen::Always, once: true, condition: None, targets: None, remember: TriggerRemember::EventObject, effects: &[Effect::DealDamageToEventSourceOrController { amount: Amount::EventAmount, creature_source_takes_damage: false }, Effect::DrawCardsFor { who: PlayerRel::You, amount: Amount::EventAmount }] }])",
        )
    }

    pub(super) fn exiles_itself(&self, name: &str) -> bool {
        self.svars
            .get(name)
            .and_then(|body| Params::parse(body))
            .is_some_and(|(api, mut z)| {
                api == "ChangeZone"
                    && z.take("Defined").as_deref() == Some("Self")
                    && z.take("Origin").as_deref() == Some("Command")
                    && z.take("Destination").as_deref() == Some("Exile")
                    && z.exhausted()
            })
    }

    /// A valid-string (`Creature.YouCtrl+nonToken`) as a `Filter`.
    pub(super) fn filter_expr(&self, valid: &str) -> Option<String> {
        self.filter_expr_in_zone(valid, false)
    }

    fn push_filter_base(
        &self,
        base: &str,
        card_zone: bool,
        clauses: &mut Vec<String>,
        state: &mut FilterAltState,
    ) -> bool {
        match base {
            "Card" | "card" => {}
            "Permanent" if !card_zone => {}
            "Permanent" => clauses.push(
                "Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::BATTLE)\
 .union(TypeSet::CREATURE).union(TypeSet::ENCHANTMENT)\
 .union(TypeSet::LAND).union(TypeSet::PLANESWALKER))"
                    .to_string(),
            ),
            "Creature" => clauses.push("Filter::CREATURE".to_string()),
            "Artifact" => clauses.push("Filter::ARTIFACT".to_string()),
            "Enchantment" => clauses.push("Filter::ENCHANTMENT".to_string()),
            "Land" => clauses.push("Filter::LAND".to_string()),
            "Planeswalker" => clauses.push("Filter::PLANESWALKER".to_string()),
            "Battle" => clauses.push("Filter::HasType(TypeSet::BATTLE)".to_string()),
            "Instant" => clauses.push("Filter::HasType(TypeSet::INSTANT)".to_string()),
            "Sorcery" => clauses.push("Filter::HasType(TypeSet::SORCERY)".to_string()),
            "Spell" => clauses.push("Filter::InZone(ZoneRef::Stack)".to_string()),
            "Basic" => clauses.push("Filter::HasSupertype(SupertypeSet::BASIC)".to_string()),
            "Legendary" => {
                clauses.push("Filter::HasSupertype(SupertypeSet::LEGENDARY)".to_string());
            }
            "Snow" => clauses.push("Filter::HasSupertype(SupertypeSet::SNOW)".to_string()),
            "Self" => clauses.push("Filter::This".to_string()),
            "Enchanted" | "Equipped" => clauses.push("Filter::AttachedToBySource".to_string()),
            "Kicked" => clauses.push("Filter::Kicked".to_string()),
            "Historic" => clauses.push("Filter::Historic".to_string()),
            "Outlaw" => clauses.push(OUTLAW_FILTER.to_string()),
            "Ringbearer" | "RingBearer" => clauses.push("Filter::RingBearer".to_string()),
            _ => {
                if let Some(path) = self.cats.const_path(base) {
                    clauses.push(format!("Filter::HasSubtype({path})"));
                    return true;
                }
                if !base.is_empty() && base != "lowestCMC" {
                    match self.push_filter_atom(base, card_zone, clauses, state) {
                        AtomParse::Matched => return true,
                        AtomParse::Failed | AtomParse::LowestCmc => return false,
                        AtomParse::Unknown => {}
                    }
                }
                self.note(format!("filter base `{base}`"));
                return false;
            }
        }
        true
    }

    fn source_power_var_atom(&self, atom: &str) -> Option<&'static str> {
        let (filter, var) = atom
            .strip_prefix("powerLT")
            .map(|v| ("Filter::PowerLessThanSourcePower", v))
            .or_else(|| {
                atom.strip_prefix("powerLE")
                    .map(|v| ("Filter::PowerAtMostSourcePower", v))
            })
            .or_else(|| {
                atom.strip_prefix("toughnessLT")
                    .map(|v| ("Filter::ToughnessLessThanSourcePower", v))
            })?;
        let var = var.trim();
        if var.is_empty() || !var.chars().all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        let def = self.svars.get(var).map(|s| s.trim())?;
        let matches_source_power =
            def == "Count$CardPower" || (self.trigger_is_self && def == "TriggeredCard$CardPower");
        matches_source_power.then_some(filter)
    }

    /// Wave 26e: SVar-compared mana-value and power filter atoms backed by Wave 14a's
    /// dynamic `Filter::{CmcAtMostAmount, CmcEqualsAmount, PowerAtMostAmount, PowerAtLeastAmount}`.
    ///
    /// Mana-value atoms are scoped to card zones (`card_zone == true`: library searches,
    /// graveyard/hand/exile/stack targets, `Dig`/`DigUntil`, `Play`) so legacy battlefield
    /// refusal pins remain intact while unlocking real Paper tutors/reanimators/free-casts
    /// (*Beseech the Queen*, *Mausoleum Secrets*, *Alesha, Who Laughs at Fate*, *Keldon
    /// Flamesage*, *Buster Sword*, *Bortuk Bonerattle*, *Powerbalance*).
    pub(super) fn dynamic_amount_filter_atom(&self, atom: &str, card_zone: bool) -> Option<String> {
        if let Some(expr) = self.wave29c_dynamic_cmc_filter_atom(atom, card_zone) {
            return Some(expr);
        }
        let (variant, var) = if card_zone && let Some(v) = atom.strip_prefix("cmcLE") {
            ("Filter::CmcAtMostAmount", v)
        } else if card_zone
            && !self.on_a_spell
            && let Some(v) = atom.strip_prefix("cmcEQ")
        {
            ("Filter::CmcEqualsAmount", v)
        } else if !card_zone
            && let Some(v) = atom.strip_prefix("cmcEQ")
            && let Some(amt) = self.wave28d_greatest_mv_filter_amount(v.trim())
        {
            return Some(format!("Filter::CmcEqualsAmount(&{amt})"));
        } else if let Some(v) = atom.strip_prefix("powerLE") {
            ("Filter::PowerAtMostAmount", v)
        } else {
            let v = atom.strip_prefix("powerGE")?;
            ("Filter::PowerAtLeastAmount", v)
        };
        let var = var.trim();
        if var.is_empty()
            || !var.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            || !var.chars().all(|c| c.is_ascii_alphanumeric())
        {
            return None;
        }
        let amt = self.svar_to_filter_amount(var)?;
        Some(format!("{variant}(&{amt})"))
    }

    pub(super) fn svar_to_filter_amount(&self, var: &str) -> Option<String> {
        self.svar_to_filter_amount_depth(var, 0)
    }

    #[allow(clippy::too_many_lines)]
    fn svar_to_filter_amount_depth(&self, var: &str, depth: u8) -> Option<String> {
        if depth >= 3 {
            return None;
        }
        let def = self.svars.get(var)?.trim();
        let (head, suffix) = def.split_once('/').map_or((def, ""), |(h, s)| (h, s));
        let base = match head.trim() {
            "Count$Domain" => "Amount::BasicLandTypesAmong(&Filter::YOUR_LAND)".to_string(),
            "Count$CardPower" if !self.on_a_spell => "Amount::SourcePower".to_string(),
            "Count$xPaid"
                if self.has_x
                    || (self.is_etb_self_trigger && self.has_x_mana_cost && !self.in_delayed) =>
            {
                "Amount::X".to_string()
            }
            "Count$LifeOppsLostThisTurn" => "Amount::OpponentsLifeLostThisTurn".to_string(),
            "Count$LifeYouGainedThisTurn" => {
                "Amount::LifeGainedThisTurn(PlayerRel::You)".to_string()
            }
            "Count$DamageDealtToOpponentsThisTurn"
            | "Count$TotalDamageDealtToOpponentsThisTurn" => {
                "Amount::DamageDealtToOpponentsThisTurn".to_string()
            }
            "TriggeredPlayersDefenders$Amount"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("Attacks" | "AttackersDeclared" | "AttackersDeclaredOneTarget")
                ) =>
            {
                "Amount::OpponentsYouAttackedThisCombat".to_string()
            }
            "Count$CardsDrawnThisTurn" => "Amount::CardsDrawnThisTurn(PlayerRel::You)".to_string(),
            "Count$YourLifeTotal" => "Amount::LifeTotal(PlayerRel::You)".to_string(),
            "Count$ValidPlayer" => "Amount::Players(PlayerRel::EachPlayer)".to_string(),
            "Count$NumOpponents" => "Amount::Players(PlayerRel::EachOpponent)".to_string(),
            "Count$CastTotalManaSpent" | "Count$ManaSpentToCast" if self.on_a_spell => {
                "Amount::ManaSpentToCast".to_string()
            }
            "TriggerCount$DamageAmount"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("DamageDone" | "DamageDoneOnce")
                ) =>
            {
                "Amount::EventAmount".to_string()
            }
            "TriggeredCard$CardManaCost"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("SpellCast" | "ChangesZone" | "Sacrificed")
                ) =>
            {
                "Amount::EventManaValue".to_string()
            }
            "TriggeredCard$CardPower"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("ChangesZone" | "Sacrificed" | "Attacks" | "Blocks" | "DamageDone")
                ) =>
            {
                "Amount::EventPower".to_string()
            }
            "Sacrificed$CardManaCost"
                if self.cost_sacrifices_other
                    || self.cost_sacrifices_self
                    || self.capture_scope.is_none() =>
            {
                "Amount::SacrificedManaValue".to_string()
            }
            "Sacrificed$CardPower" => "Amount::SacrificedPower".to_string(),
            "Sacrificed$CardToughness" => "Amount::SacrificedToughness".to_string(),
            other if self.wave28d_remembered_filter_amount_base(other).is_some() => self
                .wave28d_remembered_filter_amount_base(other)?
                .to_string(),
            other if self.wave29c_svar_filter_amount_base(other).is_some() => {
                self.wave29c_svar_filter_amount_base(other)?.to_string()
            }
            other if other.starts_with("SVar$") => {
                let inner_var = other.strip_prefix("SVar$")?.trim();
                self.svar_to_filter_amount_depth(inner_var, depth + 1)?
            }
            other if other.starts_with("Count$Devotion.") => {
                let col = color_const(other.strip_prefix("Count$Devotion.")?.trim())?;
                format!("Amount::Devotion {{ who: PlayerRel::You, colors: ColorSet::of({col}) }}")
            }
            other if other.starts_with("Count$DevotionDual.") => {
                let (a, b) = other.strip_prefix("Count$DevotionDual.")?.split_once('.')?;
                let ca = color_const(a.trim())?;
                let cb = color_const(b.trim())?;
                if ca == cb {
                    return None;
                }
                format!(
                    "Amount::Devotion {{ who: PlayerRel::You, colors: ColorSet::from_slice(&[{ca}, {cb}]) }}"
                )
            }
            other
                if !self.on_a_spell
                    && (self.trigger_mode.is_some() || !self.cost_sacrifices_self)
                    && other.starts_with("Count$CardCounters.") =>
            {
                let code = other.strip_prefix("Count$CardCounters.")?.trim();
                let kind =
                    counter_kind(code).or_else(|| counter_kind(&code.to_ascii_uppercase()))?;
                format!("Amount::CountersOnSource({kind})")
            }
            other if other.starts_with("Count$Valid ") => {
                let inner = other.strip_prefix("Count$Valid ")?.trim();
                if let Some(valid) = inner.strip_suffix("$GreatestCardManaCost") {
                    let valid = valid.trim();
                    if valid.is_empty()
                        || valid.contains('$')
                        || Self::has_dynamic_var_filter(valid)
                    {
                        return None;
                    }
                    let expr = self.filter_expr(valid)?;
                    format!("Amount::GreatestManaValueAmong(&{expr})")
                } else if let Some(valid) = inner.strip_suffix("$GreatestCardPower") {
                    let valid = valid.trim();
                    if valid.is_empty()
                        || valid.contains('$')
                        || Self::has_dynamic_var_filter(valid)
                    {
                        return None;
                    }
                    let expr = self.filter_expr(valid)?;
                    format!("Amount::GreatestPowerAmong(&{expr})")
                } else if let Some(valid) = inner.strip_suffix("$CardPower") {
                    let valid = valid.trim();
                    if valid.is_empty()
                        || valid.contains('$')
                        || Self::has_dynamic_var_filter(valid)
                    {
                        return None;
                    }
                    let expr = self.filter_expr(valid)?;
                    format!("Amount::TotalPowerAmong(&{expr})")
                } else {
                    if inner.is_empty()
                        || inner.contains('$')
                        || Self::has_dynamic_var_filter(inner)
                    {
                        return None;
                    }
                    let expr = self.filter_expr(inner)?;
                    format!("Amount::CountOf {{ filter: &{expr}, zone: ZoneSel::Battlefield }}")
                }
            }
            other if other.starts_with("Count$ValidGraveyard ") => {
                let inner = other.strip_prefix("Count$ValidGraveyard ")?.trim();
                if inner.is_empty() || inner.contains('$') || Self::has_dynamic_var_filter(inner) {
                    return None;
                }
                let (zone, cleaned) = if let Some(c) = Self::strip_your_graveyard_owner(inner) {
                    ("ZoneSel::GraveyardYou", c)
                } else if let Some(c) = Self::strip_opp_graveyard_owner(inner) {
                    ("ZoneSel::GraveyardOpponents", c)
                } else if !inner.contains("Own") && !inner.contains("Ctrl") {
                    ("ZoneSel::GraveyardAll", inner.to_string())
                } else {
                    return None;
                };
                let expr = self.filter_expr_in_zone(&cleaned, true)?;
                format!("Amount::CountOf {{ filter: &{expr}, zone: {zone} }}")
            }
            other if other.starts_with("Count$ValidHand ") => {
                let inner = other.strip_prefix("Count$ValidHand ")?.trim();
                if inner.is_empty() || inner.contains('$') || Self::has_dynamic_var_filter(inner) {
                    return None;
                }
                let cleaned = Self::strip_your_graveyard_owner(inner)?;
                let expr = self.filter_expr_in_zone(&cleaned, true)?;
                format!("Amount::CountOf {{ filter: &{expr}, zone: ZoneSel::HandYou }}")
            }
            _ => return None,
        };
        if suffix.is_empty() {
            return Some(base);
        }
        if suffix == "Twice" {
            Some(format!("Amount::Times {{ base: &{base}, factor: 2 }}"))
        } else if suffix == "Thrice" {
            Some(format!("Amount::Times {{ base: &{base}, factor: 3 }}"))
        } else if let Some(n) = suffix
            .strip_prefix("Times.")
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|&n| n >= 2)
        {
            Some(format!("Amount::Times {{ base: &{base}, factor: {n} }}"))
        } else if let Some(n) = suffix
            .strip_prefix("Plus.")
            .and_then(|s| s.parse::<u32>().ok())
        {
            Some(format!("Amount::Plus {{ base: &{base}, offset: {n} }}"))
        } else if let Some(n) = suffix
            .strip_prefix("Minus.")
            .and_then(|s| s.parse::<u32>().ok())
        {
            Some(format!(
                "Amount::SaturatingSub {{ base: &{base}, subtract: {n} }}"
            ))
        } else if suffix == "HalfDown" {
            Some(format!("Amount::Half {{ base: &{base}, round_up: false }}"))
        } else if suffix == "HalfUp" {
            Some(format!("Amount::Half {{ base: &{base}, round_up: true }}"))
        } else {
            None
        }
    }

    /// Prevents cyclic `SVar` expansion when `Count$Valid*` appears inside a dynamic
    /// amount-compared filter atom.
    fn has_dynamic_var_filter(raw: &str) -> bool {
        raw.split([',', '.', '+']).any(|part| {
            let t = part.trim();
            ["cmcLE", "cmcEQ", "powerLE", "powerGE"]
                .iter()
                .any(|prefix| {
                    t.strip_prefix(prefix)
                        .and_then(|rest| rest.chars().next())
                        .is_some_and(|c| c.is_ascii_alphabetic())
                })
        })
    }

    #[allow(clippy::too_many_lines)]
    fn push_filter_atom(
        &self,
        atom: &str,
        card_zone: bool,
        clauses: &mut Vec<String>,
        state: &mut FilterAltState,
    ) -> AtomParse {
        let clause = match atom {
            // "Enchanted creature gets +2/+1", "equipped creature has
            // flying": one filter for both, because there is one
            // question — what is this permanent attached to — and the
            // corpus asks it in the two words the two card types
            // print. An Aura and an Equipment differ in what happens
            // when the answer is nothing (CR 704.5m against
            // 704.5n–p), which is the state-based actions' business
            // and not this clause's.
            "EnchantedBy" | "EquippedBy" | "AttachedBy" => "Filter::AttachedToBySource".to_string(),
            "!EnchantedBy" | "!EquippedBy" | "!AttachedBy" => {
                "Filter::Not(&Filter::AttachedToBySource)".to_string()
            }
            // "Attached to CARDNAME" keeps the named host even when
            // several other creatures receive the bonus.
            "Attached"
                if self.rule_sentence().is_some_and(|s| {
                    s.contains("for each aura and equipment attached to cardname")
                }) =>
            {
                "Filter::AttachedTo(&Filter::This)".to_string()
            }
            "Attached" => "Filter::AttachedToSource".to_string(),
            // "A creature with the greatest power among creatures on the
            // battlefield", ties included. The comparison is among creatures,
            // so what it is asked of has to be one too: a permanent that only
            // prints a power (an uncrewed Vehicle) never qualifies. The
            // clause is added where the base did not say it already.
            "greatestPower" if !card_zone => {
                if !clauses.iter().any(|clause| clause == "Filter::CREATURE") {
                    clauses.push("Filter::CREATURE".to_string());
                }
                super::atoms::GREATEST_POWER_ON_BATTLEFIELD.to_string()
            }
            "PairedWith" if !card_zone => "Filter::PairedWithSource".to_string(),
            "equipped" => "Filter::Equipped".to_string(),
            "!equipped" => "Filter::Not(&Filter::Equipped)".to_string(),
            "YouCtrl" => {
                state.has_controller = true;
                "Filter::ControlledByYou".to_string()
            }
            "YourTeamCtrl" => {
                state.has_controller = true;
                "Filter::ControlledByYourTeam".to_string()
            }
            "YouDontCtrl" | "ControlledBy Player.Other" => {
                state.has_controller = true;
                "Filter::Not(&Filter::ControlledByYou)".to_string()
            }
            "OppCtrl" => {
                state.has_controller = true;
                "Filter::ControlledByOpponent".to_string()
            }
            "ChosenCtrl" | "ControlledBy Player.Chosen" | "ControlledBy ChosenPlayer"
                if !card_zone && self.has_chosen_source_player() =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::ChosenBySource)".to_string()
            }
            other if !card_zone && let Some(expr) = self.wave18b_controlled_by_noted(other) => {
                state.has_controller = true;
                expr
            }
            "ActivePlayerCtrl" | "ControlledBy Player.Active" | "ControlledBy ActivePlayer" => {
                state.has_controller = true;
                "Filter::ControlledByActivePlayer".to_string()
            }
            "!ActivePlayerCtrl" => {
                state.has_controller = true;
                "Filter::Not(&Filter::ControlledByActivePlayer)".to_string()
            }
            "ControlledBy DelayTriggerRemembered" if self.reflexive_remembers_active_player => {
                self.reflexive_active_player_read.set(true);
                state.has_controller = true;
                "Filter::ControlledByActivePlayer".to_string()
            }
            "DefenderCtrl" | "DefendingPlayerCtrl" | "ControlledBy DefendingPlayer"
                if !card_zone =>
            {
                state.has_controller = true;
                "Filter::ControlledByDefendingPlayer".to_string()
            }
            "EnchantedPlayerCtrl"
            | "ControlledBy EnchantedPlayer"
            | "ControlledBy Player.EnchantedBy" => {
                state.has_controller = true;
                "Filter::ControlledByEnchantedPlayer".to_string()
            }
            "ControlledBy EnchantedController" | "ControlledBy Player.EnchantedController" => {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::ControllerOfAttached)".to_string()
            }
            "ControlledBy TriggeredPlayer" if self.trigger_mode.as_deref() == Some("Phase") => {
                state.has_controller = true;
                "Filter::ControlledByActivePlayer".to_string()
            }
            // The player who declared attackers is the active player (CR
            // 508.1a): Mirkwood Trapper's "if they aren't attacking you".
            "ControlledBy TriggeredAttackingPlayer"
                if self.trigger_mode.as_deref() == Some("AttackersDeclared") =>
            {
                state.has_controller = true;
                "Filter::ControlledByActivePlayer".to_string()
            }
            "ControlledBy TriggeredPlayer"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some(
                        "LifeGained"
                            | "LifeLost"
                            | "Discarded"
                            | "LandPlayed"
                            | "SearchedLibrary"
                            | "Sacrificed"
                    )
                ) =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::EventPlayer)".to_string()
            }
            "ControlledBy TriggeredCardController"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("ChangesZone" | "SpellCast" | "TapsForMana" | "Taps" | "Untaps")
                ) =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::ControllerOfEvent)".to_string()
            }
            "ControlledBy TriggeredCardController"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("Drawn" | "Discarded" | "Sacrificed")
                ) =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::EventPlayer)".to_string()
            }
            "ControlledBy TriggeredActivator"
                if self.trigger_mode.as_deref() == Some("SpellCast") =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::EventPlayer)".to_string()
            }
            "ControlledBy TriggeredActivator"
                if self.trigger_mode.as_deref() == Some("TapsForMana") =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::ControllerOfEvent)".to_string()
            }
            "ControlledBy TriggeredTarget"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("DamageDone" | "DamageDoneOnce")
                ) =>
            {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::DamagedPlayer)".to_string()
            }
            "ControlledBy TriggeredDefendingPlayer"
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                ) =>
            {
                state.has_controller = true;
                "Filter::ControlledByDefendingPlayer".to_string()
            }
            "ControlledBy TargetedController" if !card_zone => {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::ControllerOfTarget)".to_string()
            }
            "ControlledBy TargetedOrController" if !card_zone => {
                state.has_controller = true;
                "Filter::ControlledBy(PlayerRel::TargetPlayerOrController)".to_string()
            }
            "ControlledBy ChoosingPlayer" if !card_zone => {
                state.has_controller = true;
                "Filter::ControlledByChooser".to_string()
            }
            "IsCommander" => {
                state.has_is_commander = true;
                "Filter::IsCommander".to_string()
            }
            "!IsCommander" | "nonCommander" => "Filter::Not(&Filter::IsCommander)".to_string(),
            "IsRingbearer" | "IsRingBearer" => "Filter::RingBearer".to_string(),
            "!IsRingbearer" | "!IsRingBearer" | "nonRingbearer" | "nonRingBearer" => {
                "Filter::Not(&Filter::RingBearer)".to_string()
            }
            "NamedCard" => "Filter::NamedBySource".to_string(),
            "NotDefinedTargeted" if !card_zone && self.current_object_target => {
                "Filter::Not(&Filter::Reference)".to_string()
            }
            "wasDealtDamageThisTurn" => "Filter::DealtDamageThisTurn".to_string(),
            "!wasDealtDamageThisTurn" => "Filter::Not(&Filter::DealtDamageThisTurn)".to_string(),
            "Damaged" if !card_zone => "Filter::DealtDamageToSourceThisTurn".to_string(),
            "attackedThisTurn" => "Filter::AttackedThisTurn".to_string(),
            "!attackedThisTurn" => "Filter::Not(&Filter::AttackedThisTurn)".to_string(),
            "blockedThisTurn" => "Filter::BlockedThisTurn".to_string(),
            "!blockedThisTurn" => "Filter::Not(&Filter::BlockedThisTurn)".to_string(),
            "wasCastFromHand" | "CastFromHand" => "Filter::CastFromHand".to_string(),
            "!wasCastFromHand" => "Filter::Not(&Filter::CastFromHand)".to_string(),
            "wasCastFromYourHand"
                if self.on_a_spell || self.trigger_mode.as_deref() == Some("SpellCast") =>
            {
                // A card in your hand is yours; out of another player's hand
                // it is theirs.
                "Filter::And(&[Filter::CastFromHand, Filter::OwnedByYou])".to_string()
            }
            "!wasCastFromYourHand"
                if self.on_a_spell || self.trigger_mode.as_deref() == Some("SpellCast") =>
            {
                "Filter::Not(&Filter::And(&[Filter::CastFromHand, Filter::OwnedByYou]))".to_string()
            }
            "wasCastFromTheirHand" if self.trigger_mode.as_deref() == Some("SpellCast") => {
                "Filter::CastFromHand".to_string()
            }
            "!wasCastFromTheirHand" if self.trigger_mode.as_deref() == Some("SpellCast") => {
                "Filter::Not(&Filter::CastFromHand)".to_string()
            }
            "wasCastFromYourHandByYou" if self.trigger_mode.as_deref() == Some("SpellCast") => {
                state.has_controller = true;
                "Filter::And(&[Filter::CastFromHand, Filter::ControlledByYou])".to_string()
            }
            other if let Some(cast_atom) = Self::wave17a_was_cast_atom(other) => cast_atom,
            "counters_GE1_ALL" | "counters_GT0_ALL" | "HasCounters" => {
                "Filter::HasAnyCounter".to_string()
            }
            "counters_EQ0_ALL" | "counters_LE0_ALL" | "counters_LT1_ALL" | "!HasCounters" => {
                "Filter::Not(&Filter::HasAnyCounter)".to_string()
            }
            "inZoneBattlefield" | "inRealZoneBattlefield" => {
                "Filter::InZone(ZoneRef::Battlefield)".to_string()
            }
            "inZoneStack" => "Filter::InZone(ZoneRef::Stack)".to_string(),
            "Historic" => "Filter::Historic".to_string(),
            "nonHistoric" | "!Historic" => "Filter::Not(&Filter::Historic)".to_string(),
            "Outlaw" => OUTLAW_FILTER.to_string(),
            "nonOutlaw" | "!Outlaw" => format!("Filter::Not(&{OUTLAW_FILTER})"),
            "hasABasicLandType" => BASIC_LAND_TYPE_FILTER.to_string(),
            "!hasABasicLandType" | "nonBasicLandType" => {
                format!("Filter::Not(&{BASIC_LAND_TYPE_FILTER})")
            }
            "AllColors" => ALL_COLORS_FILTER.to_string(),
            "!AllColors" | "nonAllColors" => format!("Filter::Not(&{ALL_COLORS_FILTER})"),
            "setATQ" => {
                "Filter::NameOriginallyPrintedIn(OriginalExpansion::Antiquities)".to_string()
            }
            "setARN" => {
                "Filter::NameOriginallyPrintedIn(OriginalExpansion::ArabianNights)".to_string()
            }
            "ControllerControlsPlains" if !card_zone => {
                "Filter::ControllerControls(&Filter::HasSubtype(subtypes::land::PLAINS))"
                    .to_string()
            }
            "ControllerControlsIsland" if !card_zone => {
                "Filter::ControllerControls(&Filter::HasSubtype(subtypes::land::ISLAND))"
                    .to_string()
            }
            "ControllerControlsSwamp" if !card_zone => {
                "Filter::ControllerControls(&Filter::HasSubtype(subtypes::land::SWAMP))".to_string()
            }
            "ControllerControlsMountain" if !card_zone => {
                "Filter::ControllerControls(&Filter::HasSubtype(subtypes::land::MOUNTAIN))"
                    .to_string()
            }
            "ControllerControlsForest" if !card_zone => {
                "Filter::ControllerControls(&Filter::HasSubtype(subtypes::land::FOREST))"
                    .to_string()
            }
            "lowestCMC" if !card_zone => {
                return AtomParse::LowestCmc;
            }
            "AdventureCard" => "Filter::HasAdventure".to_string(),
            "!AdventureCard" | "nonAdventureCard" => {
                "Filter::Not(&Filter::HasAdventure)".to_string()
            }
            "OmenCard" => "Filter::HasOmen".to_string(),
            "!OmenCard" | "nonOmenCard" => "Filter::Not(&Filter::HasOmen)".to_string(),
            "withMorph" | "withMegamorph" => "Filter::HasMorph".to_string(),
            "!withMorph" | "!withMegamorph" => "Filter::Not(&Filter::HasMorph)".to_string(),
            "DoubleFaced" => "Filter::DoubleFaced".to_string(),
            "!DoubleFaced" => "Filter::Not(&Filter::DoubleFaced)".to_string(),
            "CanTransform" => "Filter::CanTransform".to_string(),
            "!CanTransform" => "Filter::Not(&Filter::CanTransform)".to_string(),
            "flipped" => "Filter::Flipped".to_string(),
            "!flipped" => "Filter::Not(&Filter::Flipped)".to_string(),
            "IsSingleTarget" => "Filter::WithSingleTarget".to_string(),
            "!IsSingleTarget" => "Filter::Not(&Filter::WithSingleTarget)".to_string(),
            "withCumulative upkeep" => "Filter::HasCumulativeUpkeep".to_string(),
            "withoutCumulative upkeep" | "!withCumulative upkeep" => {
                "Filter::Not(&Filter::HasCumulativeUpkeep)".to_string()
            }
            "Permanent" if !card_zone => return AtomParse::Matched,
            "Permanent" => "Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::BATTLE)\
 .union(TypeSet::CREATURE).union(TypeSet::ENCHANTMENT)\
 .union(TypeSet::LAND).union(TypeSet::PLANESWALKER))"
                .to_string(),
            "nonPermanent" | "!Permanent" => {
                "Filter::HasType(TypeSet::INSTANT.union(TypeSet::SORCERY))".to_string()
            }
            "YouOwn" => {
                state.has_you_own = true;
                "Filter::OwnedByYou".to_string()
            }
            "YouDontOwn" => "Filter::Not(&Filter::OwnedByYou)".to_string(),
            "OppOwn" => "Filter::OwnedBy(PlayerRel::EachOpponent)".to_string(),
            "ExiledByYou" if card_zone => "Filter::ExiledByYou".to_string(),
            "Other" | "StrictlyOther" => "Filter::Another".to_string(),
            "Self" | "StrictlySelf" => "Filter::This".to_string(),
            "attacking" => "Filter::Attacking".to_string(),
            "!attacking" => "Filter::Not(&Filter::Attacking)".to_string(),
            "attackingYou" => "Filter::AttackingYou".to_string(),
            _ if let Some(whom) = Self::lane_triggers2_attacking_atom(atom) => whom,
            // "Attacking that player", of the player this creature attacks.
            "attacking TriggeredDefender" if self.trigger_about_self_attacking => {
                "Filter::AttackingDefender(DefenderIs::Player(PlayerRel::DefendingPlayer))"
                    .to_string()
            }
            "attackersBandedWith" => "Filter::BandedWithSource".to_string(),
            "blocking" => "Filter::Blocking".to_string(),
            "!blocking" => "Filter::Not(&Filter::Blocking)".to_string(),
            "blockingSource" | "blockingSelf" => "Filter::BlockingSource".to_string(),
            "blockedBySource" => "Filter::BlockedBySource".to_string(),
            "NotDefinedTargeted" | "!targetedBy" if !card_zone => {
                "Filter::Not(&Filter::Reference)".to_string()
            }
            "!TriggeredAttacker"
                if !card_zone
                    && !self.on_a_spell
                    && matches!(
                        self.trigger_mode.as_deref(),
                        Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                    ) =>
            {
                "Filter::Not(&Filter::Reference)".to_string()
            }
            "blockingEquipped"
                if !card_zone
                    && !self.on_a_spell
                    && self.trigger_mode.as_deref() == Some("AttackerBlocked")
                    && !self.trigger_is_self =>
            {
                "Filter::BlockingReference".to_string()
            }
            "blockingTriggeredAttacker"
                if self.trigger_mode.as_deref() == Some("AttackerBlocked") =>
            {
                if self.trigger_is_self {
                    "Filter::BlockingSource".to_string()
                } else {
                    "Filter::BlockingReference".to_string()
                }
            }
            "blocked" => "Filter::Blocked".to_string(),
            "!blocked" => "Filter::Not(&Filter::Blocked)".to_string(),
            "unblocked" => "Filter::Unblocked".to_string(),
            "!unblocked" => "Filter::Not(&Filter::Unblocked)".to_string(),
            "tapped" | "!untapped" => "Filter::Tapped".to_string(),
            "untapped" | "!tapped" => "Filter::Untapped".to_string(),
            "enchanted" => "Filter::Enchanted".to_string(),
            "!enchanted" | "unEnchanted" => "Filter::Not(&Filter::Enchanted)".to_string(),
            "token" => "Filter::IsToken".to_string(),
            "nonToken" | "!token" => "Filter::Not(&Filter::IsToken)".to_string(),
            // `LacksType` and not `Not(&…)`: the two are the same
            // predicate (`eval.rs` negates one line to get the
            // other) and the DSL already carries a name for each,
            // so writing the negation out would give "not a
            // creature" a second spelling that only `filter_hash`
            // can tell from the first.
            "nonLand" | "!Land" => "Filter::NONLAND".to_string(),
            "Land" => "Filter::LAND".to_string(),
            "Artifact" => "Filter::ARTIFACT".to_string(),
            "Creature" => "Filter::CREATURE".to_string(),
            "Enchantment" => "Filter::ENCHANTMENT".to_string(),
            "Planeswalker" => "Filter::PLANESWALKER".to_string(),
            "Battle" => "Filter::HasType(TypeSet::BATTLE)".to_string(),
            "Instant" => "Filter::INSTANT".to_string(),
            "Sorcery" => "Filter::SORCERY".to_string(),
            "nonCreature" | "!Creature" => "Filter::NONCREATURE".to_string(),
            // Supertypes read like subtypes in a script filter but are
            // a different set on the card (CR 205.4).
            "Basic" => "Filter::HasSupertype(SupertypeSet::BASIC)".to_string(),
            "nonBasic" | "!Basic" => {
                "Filter::Not(&Filter::HasSupertype(SupertypeSet::BASIC))".to_string()
            }
            "Legendary" => "Filter::HasSupertype(SupertypeSet::LEGENDARY)".to_string(),
            "nonLegendary" | "!Legendary" => {
                "Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY))".to_string()
            }
            "Snow" => "Filter::HasSupertype(SupertypeSet::SNOW)".to_string(),
            "nonSnow" | "!Snow" => {
                "Filter::Not(&Filter::HasSupertype(SupertypeSet::SNOW))".to_string()
            }
            "WarpedInExile" | "ExiledWithWarp" => "Filter::WarpedInExile".to_string(),
            "!WarpedInExile" | "!ExiledWithWarp" => {
                "Filter::Not(&Filter::WarpedInExile)".to_string()
            }
            "IsMonstrous" | "monstrous" => "Filter::Monstrous".to_string(),
            "!IsMonstrous" | "!monstrous" | "nonMonstrous" => {
                "Filter::Not(&Filter::Monstrous)".to_string()
            }
            "IsSuspected" | "suspected" => "Filter::Suspected".to_string(),
            "!IsSuspected" | "!suspected" | "nonSuspected" => {
                "Filter::Not(&Filter::Suspected)".to_string()
            }
            "IsSolved" | "solved" => "Filter::Solved".to_string(),
            "!IsSolved" | "!solved" | "nonSolved" => "Filter::Not(&Filter::Solved)".to_string(),
            // Card-type negations a noun cannot say "not" to on its
            // own ("nonartifact, nonblack creature").
            "nonArtifact" | "!Artifact" => "Filter::LacksType(TypeSet::ARTIFACT)".to_string(),
            "nonEnchantment" | "!Enchantment" => {
                "Filter::LacksType(TypeSet::ENCHANTMENT)".to_string()
            }
            "nonPlaneswalker" | "!Planeswalker" => {
                "Filter::LacksType(TypeSet::PLANESWALKER)".to_string()
            }
            "nonBattle" | "!Battle" => "Filter::LacksType(TypeSet::BATTLE)".to_string(),
            "nonInstant" | "!Instant" => "Filter::LacksType(TypeSet::INSTANT)".to_string(),
            "nonSorcery" | "!Sorcery" => "Filter::LacksType(TypeSet::SORCERY)".to_string(),
            "Colorless" => "Filter::IsColorless".to_string(),
            "ColorlessSource" => {
                state.source_color = Some("colorless");
                "Filter::IsColorless".to_string()
            }
            "nonColorless" | "!Colorless" | "nonColorlessSource" | "!ColorlessSource"
            | "Colored" => "Filter::Not(&Filter::IsColorless)".to_string(),
            "MonoColor" => "Filter::Monocolored".to_string(),
            "!MonoColor" | "nonMonoColor" => "Filter::Not(&Filter::Monocolored)".to_string(),
            "MultiColor" => "Filter::And(&[Filter::Not(&Filter::IsColorless), \
 Filter::Not(&Filter::Monocolored)])"
                .to_string(),
            "nonMultiColor" | "!MultiColor" => {
                "Filter::Or(&[Filter::IsColorless, Filter::Monocolored])".to_string()
            }
            "ChosenColor" => "Filter::OfSourceChosenColor".to_string(),
            "!ChosenColor" | "nonChosenColor" => {
                "Filter::Not(&Filter::OfSourceChosenColor)".to_string()
            }
            "ChosenType" if let Some(kind) = self.chosen_card_type => {
                format!("Filter::HasType({kind})")
            }
            "ChosenType"
                if self.has_chosen_creature_type()
                    || (self.has_chosen_basic_land_type()
                        && clauses.iter().any(|c| c == "Filter::LAND")) =>
            {
                "Filter::MatchesChosenTypeOfSource".to_string()
            }
            "ChosenType" if self.has_chosen_card_type() => {
                "Filter::OfSourceChosenCardType".to_string()
            }
            "NotedType" if self.has_chosen_creature_type() => {
                "Filter::MatchesChosenTypeOfSource".to_string()
            }
            "IsNotChosenType" | "!ChosenType" | "nonChosenType"
                if self.has_chosen_creature_type()
                    || (self.has_chosen_basic_land_type()
                        && clauses.iter().any(|c| c == "Filter::LAND")) =>
            {
                "Filter::Not(&Filter::MatchesChosenTypeOfSource)".to_string()
            }
            "IsNotChosenType" | "!ChosenType" | "nonChosenType" if self.has_chosen_card_type() => {
                "Filter::Not(&Filter::OfSourceChosenCardType)".to_string()
            }
            "kicked" | "Kicked" => "Filter::Kicked".to_string(),
            "!kicked" => "Filter::Not(&Filter::Kicked)".to_string(),
            "faceDown" => "Filter::FaceDown".to_string(),
            "faceUp" => "Filter::Not(&Filter::FaceDown)".to_string(),
            "hasManaAbility" => "Filter::HasManaAbility".to_string(),
            "!hasManaAbility" => "Filter::Not(&Filter::HasManaAbility)".to_string(),
            "hasNonManaActivatedAbility" => "Filter::HasNonManaActivatedAbility".to_string(),
            "!hasNonManaActivatedAbility" => {
                "Filter::Not(&Filter::HasNonManaActivatedAbility)".to_string()
            }
            "withRampage" => "Filter::HasRampage".to_string(),
            "!withRampage" => "Filter::Not(&Filter::HasRampage)".to_string(),
            "withToxic" => "Filter::HasToxic".to_string(),
            "HauntedBy" => "Filter::HauntedBySource".to_string(),
            "sameName" => "Filter::SameNameAsSource".to_string(),
            "hasXCost" => "Filter::XInManaCost".to_string(),
            "!hasXCost" => "Filter::Not(&Filter::XInManaCost)".to_string(),
            "!withToxic" | "withoutToxic" => "Filter::Not(&Filter::HasToxic)".to_string(),
            "ThisTurnEntered" if !card_zone => "Filter::EnteredThisTurn".to_string(),
            "!ThisTurnEntered" if !card_zone => "Filter::Not(&Filter::EnteredThisTurn)".to_string(),
            "ThisTurnEntered" if card_zone => {
                "Filter::EnteredCurrentZoneThisTurn(None)".to_string()
            }
            "!ThisTurnEntered" if card_zone => {
                "Filter::Not(&Filter::EnteredCurrentZoneThisTurn(None))".to_string()
            }
            atom if entered_current_zone_from_filter(atom).is_some() => {
                entered_current_zone_from_filter(atom).expect("checked")
            }
            "PutIntoGraveyardThisTurn" if card_zone => {
                "Filter::PutIntoGraveyardThisTurn".to_string()
            }
            "!PutIntoGraveyardThisTurn" if card_zone => {
                "Filter::Not(&Filter::PutIntoGraveyardThisTurn)".to_string()
            }
            "surveilledThisTurn" if card_zone => "Filter::SurveilledByYouThisTurn".to_string(),
            "!surveilledThisTurn" if card_zone => {
                "Filter::Not(&Filter::SurveilledByYouThisTurn)".to_string()
            }
            "!firstTurnControlled" if !card_zone => "Filter::ControlledSinceTurnBegan".to_string(),
            "firstTurnControlled" if !card_zone => {
                "Filter::Not(&Filter::ControlledSinceTurnBegan)".to_string()
            }
            "sharesNameWith ExiledWith" | "sharesNameWith Imprinted" => {
                "Filter::SameNameAsLinkedExile".to_string()
            }
            atom if Self::lane_faults_same_name(atom).is_some() => {
                Self::lane_faults_same_name(atom).expect("checked")
            }
            // "With the same name as that spell": the event's object, which
            // is what the reference is while the ability has no target.
            "sharesNameWith TriggeredCard" if self.trigger_mode.as_deref() == Some("SpellCast") => {
                "Filter::SharesNameWithReference".to_string()
            }
            "sharesNameWith Remembered.ExiledWithSource"
                if self.capture_scope.is_none()
                    && self.wave30a_can_claim_linked_exile_remembered() =>
            {
                "Filter::SameNameAsLinkedExile".to_string()
            }
            "!sharesNameWith ExiledWith" | "!sharesNameWith Imprinted" => {
                "Filter::Not(&Filter::SameNameAsLinkedExile)".to_string()
            }
            atom if self.capture_scope.is_some()
                && self.wave27c_remembered_filter_atom(atom).is_some() =>
            {
                self.wave27c_remembered_filter_atom(atom).expect("checked")
            }
            "sharesCreatureTypeWith" | "sharesCreatureTypeWith Self" => {
                "Filter::SharesCreatureTypeWith(&Filter::This)".to_string()
            }
            "sharesCreatureTypeWith Equipped"
            | "sharesCreatureTypeWith Enchanted"
            | "sharesCreatureTypeWith AttachedBy" => {
                "Filter::SharesCreatureTypeWith(&Filter::AttachedToBySource)".to_string()
            }
            "sharesCreatureTypeWith Commander" => "Filter::SharesSubtypeWithCommander".to_string(),
            "SharesColorWith Equipped" | "SharesColorWith Enchanted" => {
                "Filter::SharesAColorWith(&Filter::AttachedToBySource)".to_string()
            }
            "!SharesColorWith Equipped" | "!SharesColorWith Enchanted" => {
                "Filter::Not(&Filter::SharesAColorWith(&Filter::AttachedToBySource))".to_string()
            }
            "SharesColorWith MostProminentColor" => {
                "Filter::SharesColorWithMostCommon(&Filter::Any)".to_string()
            }
            "SharesColorWith" | "SharesColorWith Self" => {
                "Filter::SharesColorWithSource".to_string()
            }
            "!SharesColorWith" | "!SharesColorWith Self" => {
                "Filter::Not(&Filter::SharesColorWithSource)".to_string()
            }
            "SharesCMCWith" | "SharesCMCWith Self" | "cmcEQSelf" | "SameCMCAsSelf" => {
                "Filter::SameManaValueAsSource".to_string()
            }
            "!SharesCMCWith" | "!SharesCMCWith Self" | "cmcNESelf" | "!SameCMCAsSelf" => {
                "Filter::Not(&Filter::SameManaValueAsSource)".to_string()
            }
            "cmcEQChosen" | "cmcEQChosenNumber" | "cmcEQCount$ChosenNumber"
                if self.has_chosen_source_number()
                    && !self
                        .svars
                        .values()
                        .any(|v| v.contains("Count$ChosenNumber")) =>
            {
                "Filter::CmcEqualsChosenNumber".to_string()
            }
            "powerEQChosen" | "powerEQChosenNumber"
                if self.has_chosen_source_number()
                    && !self
                        .svars
                        .values()
                        .any(|v| v.contains("Count$ChosenNumber")) =>
            {
                "Filter::PowerEqualsChosenNumber".to_string()
            }
            "toughnessEQChosen" | "toughnessEQChosenNumber"
                if self.has_chosen_source_number()
                    && !self
                        .svars
                        .values()
                        .any(|v| v.contains("Count$ChosenNumber")) =>
            {
                "Filter::ToughnessEqualsChosenNumber".to_string()
            }
            other
                if other
                    .strip_prefix("cmcEQ")
                    .or_else(|| other.strip_prefix("cmcNE"))
                    .and_then(|var| self.svars.get(var.trim()))
                    .is_some_and(|def| def.trim() == "Count$CardManaCost") =>
            {
                if other.starts_with("cmcNE") {
                    "Filter::Not(&Filter::SameManaValueAsSource)".to_string()
                } else {
                    "Filter::SameManaValueAsSource".to_string()
                }
            }
            other
                if self.on_a_spell
                    && other
                        .strip_prefix("cmcLE")
                        .and_then(|var| self.svars.get(var.trim()))
                        .is_some_and(|def| {
                            matches!(
                                def.trim(),
                                "Count$Converge"
                                    | "Count$ColorsOfManaSpentToCast"
                                    | "Count$ColorsSpent"
                            )
                        }) =>
            {
                "Filter::CmcAtMostColorsSpent".to_string()
            }
            other
                if !self.in_delayed
                    && (self.on_a_spell || self.trigger_is_self || self.trigger_mode.is_none())
                    && other
                        .strip_prefix("cmcLE")
                        .and_then(|var| self.svars.get(var.trim()))
                        .is_some_and(|def| def.trim() == "Count$CastSnowManaSpent") =>
            {
                "Filter::CmcAtMostSnowManaSpent".to_string()
            }
            other
                if (self.has_x
                    || (self.is_etb_self_trigger && self.has_x_mana_cost && !self.in_delayed))
                    && other
                        .strip_prefix("cmcLE")
                        .or_else(|| other.strip_prefix("cmcEQ"))
                        .and_then(|var| {
                            let var = var.trim();
                            self.svars.get(var).map(|def| (var, def.trim()))
                        })
                        .is_some_and(|(var, def)| {
                            def == "Count$xPaid" || (var == "X" && def == "Targeted$CardManaCost")
                        }) =>
            {
                if other.starts_with("cmcEQ") {
                    "Filter::CmcExactlyX".to_string()
                } else {
                    "Filter::CmcAtMostX".to_string()
                }
            }
            other if other.starts_with("AttachedTo ") => {
                let inner_raw = other.trim_start_matches("AttachedTo ").trim();
                if inner_raw == "Card.Self" || inner_raw == "Self" {
                    "Filter::AttachedToSource".to_string()
                } else if let Some(host) = super::lane_newsets::enchanted_player(inner_raw) {
                    format!("Filter::AttachedToPlayer({host})")
                } else if inner_raw.contains("AttachedTo")
                    || inner_raw.contains("SharesColorWith")
                    || inner_raw.contains("sharesCreatureTypeWith")
                    || inner_raw.contains("IsRemembered")
                    || inner_raw.contains("Targeted")
                    || inner_raw.contains("Triggered")
                    || matches!(inner_raw, "You" | "Player" | "Opponent")
                    || inner_raw.starts_with("Player.")
                {
                    self.note(format!("filter atom `{other}`"));
                    return AtomParse::Failed;
                } else {
                    let Some(inner) = self.filter_expr(inner_raw) else {
                        return AtomParse::Failed;
                    };
                    format!("Filter::AttachedTo(&{inner})")
                }
            }
            other
                if other.starts_with("SharesColorWith Valid ")
                    || other.starts_with("!SharesColorWith Valid ") =>
            {
                let (negated, inner_raw) =
                    other.strip_prefix("!SharesColorWith Valid ").map_or_else(
                        || (false, other.trim_start_matches("SharesColorWith Valid ")),
                        |r| (true, r),
                    );
                let inner_raw = inner_raw.trim();
                if inner_raw.contains("SharesColorWith")
                    || inner_raw.contains("sharesCreatureTypeWith")
                    || inner_raw.contains("AttachedTo")
                {
                    self.note(format!("filter atom `{other}`"));
                    return AtomParse::Failed;
                }
                let Some(inner) = self.filter_expr(inner_raw) else {
                    return AtomParse::Failed;
                };
                let pos = format!("Filter::SharesAColorWith(&{inner})");
                if negated {
                    format!("Filter::Not(&{pos})")
                } else {
                    pos
                }
            }
            other
                if other.starts_with("sharesCreatureTypeWith Valid ")
                    || other.starts_with("!sharesCreatureTypeWith Valid ")
                    || other.starts_with("SharesCreatureTypeWith Valid ")
                    || other.starts_with("!SharesCreatureTypeWith Valid ") =>
            {
                let (negated, inner_raw) = if let Some(r) = other
                    .strip_prefix("!sharesCreatureTypeWith Valid ")
                    .or_else(|| other.strip_prefix("!SharesCreatureTypeWith Valid "))
                {
                    (true, r)
                } else if let Some(r) = other
                    .strip_prefix("sharesCreatureTypeWith Valid ")
                    .or_else(|| other.strip_prefix("SharesCreatureTypeWith Valid "))
                {
                    (false, r)
                } else {
                    return AtomParse::Unknown;
                };
                let inner_raw = inner_raw.trim();
                if inner_raw.contains("sharesCreatureTypeWith")
                    || inner_raw.contains("SharesCreatureTypeWith")
                    || inner_raw.contains("SharesColorWith")
                    || inner_raw.contains("AttachedTo")
                {
                    self.note(format!("filter atom `{other}`"));
                    return AtomParse::Failed;
                }
                let Some(inner) = self.filter_expr(inner_raw) else {
                    return AtomParse::Failed;
                };
                let pos = format!("Filter::SharesCreatureTypeWith(&{inner})");
                if negated {
                    format!("Filter::Not(&{pos})")
                } else {
                    pos
                }
            }
            "" => return AtomParse::Matched,
            other if other.starts_with("counters_") => {
                let Some(expr) = counter_atom_filter(other) else {
                    self.note(format!("filter atom `{other}`"));
                    return AtomParse::Failed;
                };
                match expr {
                    CounterAtom::Always => return AtomParse::Matched,
                    CounterAtom::Filter(clause) => clause,
                }
            }
            // A colour word (CR 105.2): "black creatures", "target
            // green spell", "nonblack creature". A colour is not a
            // subtype, so it is asked before the subtype arm below,
            // which would otherwise refuse `Black` as an unknown type.
            other if color_atom(other).is_some() => {
                let (negated, color) = color_atom(other).unwrap_or_default();
                let has = format!("Filter::HasColor(ColorSet::from_slice(&[Color::{color}]))");
                if negated {
                    format!("Filter::Not(&{has})")
                } else {
                    has
                }
            }
            other if other.strip_suffix("Source").and_then(color_atom).is_some() => {
                let (negated, color) = other
                    .strip_suffix("Source")
                    .and_then(color_atom)
                    .unwrap_or_default();
                if !negated {
                    state.source_color = match color {
                        "White" => Some("white"),
                        "Blue" => Some("blue"),
                        "Black" => Some("black"),
                        "Red" => Some("red"),
                        "Green" => Some("green"),
                        _ => None,
                    };
                }
                let has = format!("Filter::HasColor(ColorSet::from_slice(&[Color::{color}]))");
                if negated {
                    format!("Filter::Not(&{has})")
                } else {
                    has
                }
            }
            other
                if other
                    .strip_prefix('!')
                    .and_then(named_target_name)
                    .is_some() =>
            {
                let name = other
                    .strip_prefix('!')
                    .and_then(named_target_name)
                    .unwrap_or_default();
                format!("Filter::Not(&Filter::Named({name:?}))")
            }
            other if self.source_power_var_atom(other).is_some() => self
                .source_power_var_atom(other)
                .unwrap_or_default()
                .to_string(),
            other if self.worded_atom(other).is_some() => {
                if let Some(name) = named_target_name(other) {
                    state.named_targets.push(name);
                }
                let Some(expr) = self.worded_atom(other) else {
                    return AtomParse::Unknown;
                };
                expr
            }
            // `Creature.Goblin` puts the subtype after the base, so
            // an atom can name one too — and it is the commonest
            // shape in the corpus, not a corner.
            other => {
                if let Some(expr) = self.dynamic_amount_filter_atom(other, card_zone) {
                    expr
                } else if let Some(expr) = self.wave29a_filter_atom(other, card_zone) {
                    expr
                } else if let Some(expr) = self.lane_filter_atom(other, card_zone) {
                    expr
                } else if let Some(expr) = self.lane_filters_atom(other) {
                    expr
                } else if let Some(expr) = self.lane_mixed2_atom(other) {
                    expr
                } else if let Some(expr) = self.filter_word(other, card_zone) {
                    expr
                } else {
                    let (negated, name) = other
                        .strip_prefix("non")
                        .or_else(|| other.strip_prefix('!'))
                        .map_or((false, other), |rest| (true, rest));
                    let Some(path) = self.cats.const_path(name) else {
                        return AtomParse::Unknown;
                    };
                    if negated {
                        format!("Filter::Not(&Filter::HasSubtype({path}))")
                    } else {
                        format!("Filter::HasSubtype({path})")
                    }
                }
            }
        };
        clauses.push(clause);
        AtomParse::Matched
    }

    /// Whether a valid-string asks nothing of what it describes: `Card`
    /// anywhere, and `Permanent` on the battlefield, where every object is
    /// one. In a card zone `Permanent` is a permanent card (CR 110.4a) and
    /// asks for one of the six permanent types: Lion Sash's "if it was a
    /// permanent card", read as no filter at all, grew the Sash for an
    /// exiled instant too (report 01a26eb2).
    pub(super) fn valid_is_unrestricted(valid: &str, card_zone: bool) -> bool {
        match valid.trim() {
            "Card" => true,
            "Permanent" => !card_zone,
            _ => false,
        }
    }

    /// A valid-string as the filter a "this way" count asks of what moved,
    /// written as a reference: `&Filter::Any` where it asks nothing
    /// ([`Self::valid_is_unrestricted`]), else a named static with `prefix`.
    pub(super) fn this_way_filter_ref(
        &mut self,
        valid: &str,
        card_zone: bool,
        prefix: &str,
    ) -> Option<String> {
        if Self::valid_is_unrestricted(valid, card_zone) {
            return Some("&Filter::Any".to_string());
        }
        let expr = self.filter_expr_in_zone(valid.trim(), card_zone)?;
        Some(format!("&{}", self.body.filter_static(prefix, &expr)))
    }

    /// A valid-string as a `Filter`, distinguishing battlefield objects
    /// (`card_zone == false`, where every object is already a permanent) from
    /// card zones such as graveyards and libraries (`card_zone == true`, where
    /// `"Permanent"` means a permanent card under CR 110.4a).
    pub(super) fn filter_expr_in_zone(&self, valid: &str, card_zone: bool) -> Option<String> {
        trace::reading(Reader::Filter, valid, || {
            self.filter_expr_in_zone_inner(valid, card_zone)
        })
    }

    #[allow(clippy::too_many_lines)]
    fn filter_expr_in_zone_inner(&self, valid: &str, card_zone: bool) -> Option<String> {
        const EXILED_WITH_THIS: &str = "sharesNameWith ValidExile Card.ExiledWithSource";
        if let Some((which, named)) = valid.split_once("+sharesNameWith Valid ") {
            return self.lane_faults_shares_a_name(which, named, card_zone);
        }
        if valid.contains(EXILED_WITH_THIS) {
            let said = valid.replace(EXILED_WITH_THIS, "sharesNameWith ExiledWith");
            return self.filter_expr_in_zone_inner(&said, card_zone);
        }
        if let Some(said) = super::filter_words::aura_words(valid) {
            return self.filter_expr_in_zone_inner(&said, card_zone);
        }
        let raw_alts: Vec<&str> = valid.split(',').collect();
        let mut alternatives: Vec<String> = Vec::new();
        for &alt in &raw_alts {
            if !card_zone
                && raw_alts.len() > 1
                && emblem_subsumed_by_card_inner(
                    alt,
                    &raw_alts,
                    Some(self.cats),
                    !self.type_line.split_whitespace().any(|w| w == "Emblem"),
                )
            {
                continue;
            }
            if let Some(targeted_expr) = self.wave28d_targeted_filter_alt(alt, card_zone) {
                alternatives.push(targeted_expr);
                continue;
            }
            let mut clauses = Vec::new();
            let mut state = FilterAltState::default();
            let raw_atoms: Vec<&str> = if alt.contains("AttachedTo ")
                || alt.contains("AttachedByValid ")
                || alt.contains("SharesColorWith Valid ")
                || alt.contains("sharesCreatureTypeWith Valid ")
                || alt.contains("SharesCreatureTypeWith Valid ")
                || alt.contains("ControlledBy Player.")
                || alt.contains("sharesNameWith Remembered.")
                || alt.contains("attacking Valid ")
            {
                let Some((base, tail)) = alt.split_once('.') else {
                    return self.deny(format!("filter base `{}`", alt.trim()));
                };
                if !self.push_filter_base(base.trim(), card_zone, &mut clauses, &mut state) {
                    return None;
                }
                let mut parts: Vec<&str> = Vec::new();
                let mut saw_embedded = false;
                for piece in tail.split('+') {
                    if saw_embedded {
                        // A `+` following an embedded sub-filter is ambiguous between the
                        // inner and outer predicates; refuse rather than mis-scope it.
                        self.note(format!("filter atom `{tail}`"));
                        return None;
                    }
                    let t = piece.trim();
                    if t.starts_with("AttachedTo ")
                        || t.starts_with("SharesColorWith Valid ")
                        || t.starts_with("!SharesColorWith Valid ")
                        || t.starts_with("sharesCreatureTypeWith Valid ")
                        || t.starts_with("!sharesCreatureTypeWith Valid ")
                        || t.starts_with("SharesCreatureTypeWith Valid ")
                        || t.starts_with("!SharesCreatureTypeWith Valid ")
                        || t.starts_with("attacking Valid ")
                    {
                        saw_embedded = true;
                    }
                    if let Some(after) =
                        t.strip_prefix("sharesNameWith Remembered.ExiledWithSource.")
                    {
                        parts.push("sharesNameWith Remembered.ExiledWithSource");
                        for extra in after.split('.').map(str::trim).filter(|a| !a.is_empty()) {
                            parts.push(extra);
                        }
                    } else {
                        parts.push(t);
                    }
                }
                parts
            } else {
                let mut atoms = alt.split('.');
                let base = atoms.next()?.trim();
                if base == "Targeted"
                    && raw_alts.len() == 1
                    && !card_zone
                    && self.trigger_mode.is_none()
                    && !self.in_delayed
                {
                    let tail: Vec<&str> = atoms
                        .flat_map(|a| a.split('+'))
                        .map(str::trim)
                        .filter(|a| !a.is_empty())
                        .collect();
                    // The target's name, not the one of the card that asks.
                    let of_the_target = tail.contains(&"sameName");
                    let read = (!of_the_target)
                        .then(|| self.wave28a_targeted_base_filter(&tail, &mut state))
                        .flatten();
                    let Some(expr) = read else {
                        self.note("filter base `Targeted`".to_string());
                        return None;
                    };
                    alternatives.push(expr);
                    continue;
                }
                if !self.push_filter_base(base, card_zone, &mut clauses, &mut state) {
                    return None;
                }
                atoms.flat_map(|a| a.split('+')).collect()
            };
            let mut lowest_cmc = false;
            for atom in raw_atoms {
                let atom = atom.trim();
                match self.push_filter_atom(atom, card_zone, &mut clauses, &mut state) {
                    AtomParse::Matched => {}
                    AtomParse::LowestCmc => lowest_cmc = true,
                    AtomParse::Failed => return None,
                    AtomParse::Unknown => {
                        self.note(format!("filter atom `{atom}`"));
                        return None;
                    }
                }
            }
            if !card_zone && !state.has_controller {
                let lower = self.oracle.to_ascii_lowercase();
                // Some corpus scripts write `Card.IsCommander+YouOwn` where the
                // Oracle text explicitly scopes to "a commander you control"
                // rather than "your commander" (Norn's Choirmaster).
                if state.has_is_commander
                    && state.has_you_own
                    && lower.contains("commander you control")
                    && !lower.contains("commander you own")
                    && !lower.contains("your commander")
                {
                    for clause in &mut clauses {
                        if clause == "Filter::OwnedByYou" {
                            *clause = "Filter::ControlledByYou".to_string();
                        }
                    }
                }
                // Some corpus scripts omit `+YouCtrl` on a named-permanent
                // filter whose Oracle text unambiguously restricts to "you
                // control named <Name>" (Baloth Packhunter, Charmed Stray).
                if (!state.named_targets.is_empty()
                    && state
                        .named_targets
                        .iter()
                        .all(|name| oracle_scopes_named_to_you(&lower, name)))
                    || state.source_color.is_some_and(|color_word| {
                        oracle_scopes_combat_target_to_you(&lower, &format!("{color_word} source"))
                    })
                    || (clauses.iter().any(|c| c == "Filter::Blocking")
                        && oracle_scopes_combat_target_to_you(&lower, "target blocking creature"))
                    || (clauses.iter().any(|c| c == "Filter::Attacking")
                        && oracle_scopes_combat_target_to_you(&lower, "target attacking creature"))
                {
                    clauses.push("Filter::ControlledByYou".to_string());
                }
            }
            let mut expr = match clauses.len() {
                0 => "Filter::Any".to_string(),
                1 => clauses.remove(0),
                _ => format!("Filter::And(&[{}])", clauses.join(", ")),
            };
            if lowest_cmc {
                expr = format!("Filter::LowestManaValueOnBattlefield(&{expr})");
            }
            // "With cycling or typecycling" is one filter said twice.
            if !alternatives.contains(&expr) {
                alternatives.push(expr);
            }
        }
        let expr = match alternatives.len() {
            0 => return None,
            1 => alternatives.remove(0),
            _ => format!("Filter::Or(&[{}])", alternatives.join(", ")),
        };
        Some(Self::named_constant(&expr))
    }

    /// The name for a filter the DSL already has one for, or the expression
    /// unchanged.
    pub(super) fn named_constant(expr: &str) -> String {
        if matches!(
            expr,
            "Filter::And(&[Filter::RingBearer, Filter::ControlledByYou])"
                | "Filter::And(&[Filter::ControlledByYou, Filter::RingBearer])"
        ) {
            return "Filter::YOUR_RING_BEARER".to_string();
        }
        Self::NAMED
            .iter()
            .find(|(written, _)| *written == expr)
            .map_or_else(|| expr.to_string(), |(_, name)| (*name).to_string())
    }

    /// A `ValidTgts$` value as a `TargetSpec` expression.
    /// The zone a target lives in comes from the *effect*, not from the
    /// valid-string: `TargetSpec::Object` enumerates the battlefield and
    /// nothing else, so a counterspell built out of one offers permanents
    /// as targets and counters nothing.
    pub(super) fn target_spec(&mut self, valid: &str, api: &str) -> Option<String> {
        trace::reading(Reader::Target, valid, || self.target_spec_inner(valid, api))
    }

    fn spell_sets_discard_value(&self, valid: &str, api: &str) -> bool {
        api == "Counter"
            && valid == "Card"
            && self
                .svars
                .get("X")
                .is_some_and(|x| x.trim() == "Targeted$CardManaCost")
            && self
                .rule_sentence()
                .is_some_and(|s| s.contains("counter target spell with mana value x"))
    }

    /// A target that is one player and nothing else.
    fn one_player_target(&mut self, valid: &str) -> Option<&'static str> {
        // "Target player" and "target opponent" are both a *choice*, and
        // they are different choices: `Player(PlayerRel::Opponent)` would be
        // every opponent and no choice at all. When the corpus script writes
        // `ValidTgts$ Player` on a card whose Oracle text says "target
        // opponent" (Dread Rider), the Oracle restriction wins.
        if let Some(test) = self.player_test_of(valid) {
            self.player_test = Some(test.to_string());
            return Some("TargetSpec::AnyPlayer");
        }
        if valid == "Player" {
            self.plain_player_target = true;
            let lower = self.oracle.to_ascii_lowercase();
            if lower.contains("target opponent") && !lower.contains("target player") {
                return Some("TargetSpec::AnyOpponent");
            }
            return Some("TargetSpec::AnyPlayer");
        }
        match valid {
            "Opponent" | "Player.Opponent" => Some("TargetSpec::AnyOpponent"),
            "Player.attackedWithCreaturesThisTurn" => Some("TargetSpec::PlayerWhoAttackedThisTurn"),
            "Player.Opponent+Active" => Some("TargetSpec::ActiveOpponent"),
            _ => None,
        }
    }

    fn target_spec_inner(&mut self, valid: &str, api: &str) -> Option<String> {
        if self.spell_sets_discard_value(valid, api) {
            return Some("TargetSpec::Spell(&Filter::CmcExactlyX)".to_string());
        }
        if let Some(spec) = self.one_player_target(valid) {
            return Some(spec.to_string());
        }
        if matches!(
            valid,
            "Player,Planeswalker"
                | "Planeswalker,Player"
                | "Player,Card.Planeswalker"
                | "Card.Planeswalker,Player"
        ) {
            let lower = self.oracle.to_ascii_lowercase();
            if lower.contains("target opponent") && !lower.contains("target player") {
                return Some("TargetSpec::OpponentOrObject(&Filter::PLANESWALKER)".to_string());
            }
            return Some("TargetSpec::PlayerOrObject(&Filter::PLANESWALKER)".to_string());
        }
        if matches!(
            valid,
            "Opponent,Planeswalker"
                | "Planeswalker,Opponent"
                | "Player.Opponent,Planeswalker"
                | "Planeswalker,Player.Opponent"
                | "Opponent,Card.Planeswalker"
                | "Card.Planeswalker,Opponent"
                | "Player.Opponent,Card.Planeswalker"
                | "Card.Planeswalker,Player.Opponent"
        ) {
            return Some("TargetSpec::OpponentOrObject(&Filter::PLANESWALKER)".to_string());
        }
        // "Any target" (CR 115.4) spans objects and players, which is why it
        // is a spec and not a filter — there is nothing on a player for a
        // `Filter` to match.
        if valid == "Any" {
            return Some("TargetSpec::AnyTarget".to_string());
        }
        if let Some(spec) = self.any_target_with_object_exclusions(valid) {
            return Some(spec);
        }
        if matches!(api, "DealDamage" | "PreventDamage" | "Attach")
            && let Some(mixed) = self.mixed_player_object_target(valid)
        {
            return Some(mixed);
        }
        // A cast-time first target cannot refer to a resolution-only target, chooser, or reference.
        if valid == "Targeted"
            || valid.contains("Targeted.")
            || valid.contains("ControlledBy Targeted")
            || valid.contains("ControlledBy ChoosingPlayer")
            || valid.contains("NotDefinedTargeted")
            || valid.contains("!targetedBy")
            || valid.contains("!TriggeredAttacker")
        {
            return None;
        }
        if let Some(spec) = self.lane_filter_damaged_players_target(valid, api) {
            return Some(spec);
        }
        if api != "Counter"
            && let Some(event_ctrl_atom) = match self.trigger_mode.as_deref() {
                Some("DamageDone" | "DamageDoneOnce") => Some("ControlledBy TriggeredTarget"),
                Some("SpellCast") => Some("ControlledBy TriggeredActivator"),
                Some("BecomesTarget") => Some("ControlledBy TriggeredSourceSAController"),
                Some(
                    "LifeGained" | "LifeLost" | "Discarded" | "LandPlayed" | "SearchedLibrary"
                    | "Sacrificed",
                ) => Some("ControlledBy TriggeredPlayer"),
                Some("Drawn") => Some("ControlledBy TriggeredCardController"),
                _ => None,
            }
            && let Some(stripped) = valid
                .split(',')
                .map(|alt| strip_atom_from_alt(alt, event_ctrl_atom))
                .collect::<Option<Vec<_>>>()
        {
            let expr = self.filter_expr(&stripped.join(","))?;
            let name = self.body.filter_static("TARGET", &expr);
            return Some(format!("TargetSpec::ObjectOfEventPlayer(&{name})"));
        }
        let expr = if api == "Counter" {
            self.filter_expr_in_zone(valid, true)?
        } else {
            self.filter_expr(valid)?
        };
        let name = self.body.filter_static("TARGET", &expr);
        Some(match api {
            "Counter" => format!("TargetSpec::Spell(&{name})"),
            _ => format!("TargetSpec::Object(&{name})"),
        })
    }

    /// CR 115.4: `ValidTgts$ Any.<object-exclusions>` ("any target that isn't a
    /// Dinosaur / Dragon / commander", "any other target") ->
    /// `TargetSpec::PlayerOrObject(&Filter::And(&[CREATURE_PW_BATTLE, ...]))`.
    ///
    /// Strictly accepts ONLY exclusions that can NEVER disqualify a player (a
    /// player has no card types, subtypes, supertypes, colors, commander status,
    /// token status, or attachment link to a permanent/Aura/Equipment source).
    /// Refuses player-applicable predicates such as `wasDealtDamageThisTurn`
    /// (*Needle Drop*), `YouCtrl`, `OppCtrl`, `Damaged`, or `attacking`.
    fn any_target_with_object_exclusions(&mut self, valid: &str) -> Option<String> {
        let rest = valid.strip_prefix("Any.")?;
        if rest.is_empty() || rest.contains(',') {
            return None;
        }
        let mut clauses = vec![
 "Filter::HasType(TypeSet::CREATURE.union(TypeSet::PLANESWALKER).union(TypeSet::BATTLE))"
 .to_string(),
 ];
        let mut saw_any = false;
        for atom in rest
            .split(['+', '.'])
            .map(str::trim)
            .filter(|a| !a.is_empty())
        {
            saw_any = true;
            let clause = match atom {
                "!IsCommander" | "nonCommander" => "Filter::Not(&Filter::IsCommander)".to_string(),
                "!EnchantedBy" | "!EquippedBy" | "!AttachedBy" => {
                    "Filter::Not(&Filter::AttachedToBySource)".to_string()
                }
                "Other" | "StrictlyOther" => "Filter::Another".to_string(),
                "nonToken" | "!token" => "Filter::Not(&Filter::IsToken)".to_string(),
                "nonCreature" | "!Creature" => "Filter::NONCREATURE".to_string(),
                "nonLand" | "!Land" => "Filter::NONLAND".to_string(),
                "nonArtifact" | "!Artifact" => "Filter::LacksType(TypeSet::ARTIFACT)".to_string(),
                "nonEnchantment" | "!Enchantment" => {
                    "Filter::LacksType(TypeSet::ENCHANTMENT)".to_string()
                }
                "nonPlaneswalker" | "!Planeswalker" => {
                    "Filter::LacksType(TypeSet::PLANESWALKER)".to_string()
                }
                "nonBattle" | "!Battle" => "Filter::LacksType(TypeSet::BATTLE)".to_string(),
                "nonInstant" | "!Instant" => "Filter::LacksType(TypeSet::INSTANT)".to_string(),
                "nonSorcery" | "!Sorcery" => "Filter::LacksType(TypeSet::SORCERY)".to_string(),
                "nonBasic" | "!Basic" => {
                    "Filter::Not(&Filter::HasSupertype(SupertypeSet::BASIC))".to_string()
                }
                "nonLegendary" | "!Legendary" => {
                    "Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY))".to_string()
                }
                "nonSnow" | "!Snow" => {
                    "Filter::Not(&Filter::HasSupertype(SupertypeSet::SNOW))".to_string()
                }
                other if matches!(color_atom(other), Some((true, _))) => {
                    let (_, color) = color_atom(other)?;
                    format!(
                        "Filter::Not(&Filter::HasColor(ColorSet::from_slice(&[Color::{color}])))"
                    )
                }
                other => {
                    let name = other
                        .strip_prefix("non")
                        .or_else(|| other.strip_prefix('!'))?;
                    let path = self.cats.const_path(name)?;
                    format!("Filter::Not(&Filter::HasSubtype({path}))")
                }
            };
            clauses.push(clause);
        }
        if !saw_any {
            return None;
        }
        let expr = format!("Filter::And(&[{}])", clauses.join(", "));
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::PlayerOrObject(&{name})"))
    }

    /// "Target creature or player": only for effects that mean something to
    /// both, which the caller answers for.
    pub(super) fn mixed_player_object_target(&mut self, valid: &str) -> Option<String> {
        if !valid.contains(',') {
            return None;
        }
        let alts: Vec<&str> = valid
            .split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .collect();
        let mut saw_player = false;
        let mut saw_opponent = false;
        let mut objects: Vec<&str> = Vec::new();
        for &alt in &alts {
            match alt {
                "Player" => saw_player = true,
                "Opponent" | "Player.Opponent" => saw_opponent = true,
                _ => objects.push(alt),
            }
        }
        if objects.is_empty() || (!saw_player && !saw_opponent) || (saw_player && saw_opponent) {
            return None;
        }
        if saw_player
            && objects.len() == 3
            && objects.contains(&"Creature")
            && objects.contains(&"Planeswalker")
            && objects.contains(&"Battle")
        {
            return Some("TargetSpec::AnyTarget".to_string());
        }
        let expr = self.filter_expr(&objects.join(","))?;
        let name = self.body.filter_static("TARGET", &expr);
        let opponents_only = saw_opponent || {
            let lower = self.oracle.to_ascii_lowercase();
            lower.contains("target opponent") && !lower.contains("target player")
        };
        Some(if opponents_only {
            format!("TargetSpec::OpponentOrObject(&{name})")
        } else {
            format!("TargetSpec::PlayerOrObject(&{name})")
        })
    }

    /// "Target spell or permanent": `TargetSpec::StackOrBattlefield` over the
    /// valid-string's filter (using `card_zone = true` so `Permanent` retains
    /// its CR 110.4b permanent-card type union on the stack).
    pub(super) fn spell_or_permanent_target(&mut self, valid: &str) -> Option<String> {
        let expr = self.filter_expr_in_zone(valid, true)?;
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::StackOrBattlefield(&{name})"))
    }

    /// "Target activated ability [from a <valid> source]":
    /// `TargetSpec::AbilityOnStack` over `Filter::ActivatedAbilityFrom`.
    pub(super) fn activated_ability_target(&mut self, valid: &str) -> Option<String> {
        // The script names the permanent only; the print names the ability.
        let printed = self.oracle.to_ascii_lowercase();
        let loyalty = printed.contains("target loyalty ability");
        let named = loyalty || printed.contains("target activated ability");
        // Beside a planeswalker the printed word is "loyalty ability": where the
        // print names neither, or other permanents stand in the same list, this
        // would say too much.
        if valid
            .split(',')
            .any(|alt| alt.trim().starts_with("Planeswalker"))
            && (!named || valid.contains(','))
        {
            return self.deny("a target loyalty ability".to_string());
        }
        let source = self.filter_expr(valid)?;
        let mut expr = format!("Filter::ActivatedAbilityFrom(&{source})");
        if loyalty {
            expr = format!("Filter::And(&[Filter::LoyaltyAbility, {expr}])");
        }
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::AbilityOnStack(&{name})"))
    }

    /// "Target creature card in your graveyard": a `CardInGraveyard` spec,
    /// whose player is whose graveyard. In a graveyard the reference's
    /// `YouCtrl` means "yours" (a card there is controlled by nobody, and
    /// its owner is whose graveyard it is in); no such qualifier is any
    /// graveyard unless the target line scopes it to "your graveyard"
    /// (Misery Charm). Its own description takes precedence over the whole
    /// card's Oracle text, since another chapter or mode may use a different
    /// scope. The rest of the valid-string is the card's filter.
    pub(super) fn graveyard_target(
        &mut self,
        valid: &str,
        defined_controller: Option<&str>,
        description: Option<&str>,
    ) -> Option<String> {
        let (mut whose, cleaned_alts, below_event) = self.split_graveyard_target_alts(valid)?;
        if defined_controller == Some("ParentTarget") {
            if whose != "PlayerRel::EachPlayer" || below_event {
                return None;
            }
            let filter = self.filter_expr_in_zone(&cleaned_alts.join(","), true)?;
            let filter = self.body.filter_static("TARGET", &filter);
            return Some(format!(
                "TargetSpec::CardInFirstTargetsGraveyard(&{filter})"
            ));
        }
        if whose == "PlayerRel::EachPlayer"
            && description
                .and_then(Self::targets_own_graveyard)
                .or_else(|| Self::targets_own_graveyard(self.oracle))
                == Some(true)
        {
            whose = "PlayerRel::You";
        }
        whose = self.resolve_graveyard_defined_controller(whose, defined_controller)?;
        let filter = self.filter_expr_in_zone(&cleaned_alts.join(","), true)?;
        let filter = self.body.filter_static("TARGET", &filter);
        let variant = if below_event {
            "TargetSpec::CardInGraveyardBelowEvent"
        } else {
            "TargetSpec::CardInGraveyard"
        };
        Some(format!("{variant}(&{filter}, {whose})"))
    }

    fn targets_own_graveyard(text: &str) -> Option<bool> {
        let text = text.to_ascii_lowercase();
        if [
            "in a graveyard",
            "from a graveyard",
            "in any graveyard",
            "from any graveyard",
            "in graveyards",
            "from graveyards",
            "in that player's graveyard",
            "from that player's graveyard",
            "in their graveyard",
            "from their graveyard",
        ]
        .into_iter()
        .any(|phrase| text.contains(phrase))
        {
            Some(false)
        } else {
            (text.contains("from your graveyard") || text.contains("in your graveyard"))
                .then_some(true)
        }
    }

    /// Whether the current trigger populates `PendingTrigger::event_mana_value`
    /// from the battlefield departure LKI (`state.ltb_mana_values`).
    fn trigger_populates_ltb_mana_value(&self) -> bool {
        match self.trigger_mode.as_deref() {
            Some("Sacrificed") => true,
            Some("ChangesZone") if !self.is_etb_self_trigger => {
                if self.oracle.is_empty() {
                    return true;
                }
                let lower = self.oracle.to_ascii_lowercase();
                lower.contains("dies")
                    || lower.contains("leaves the battlefield")
                    || lower.contains("from the battlefield")
            }
            _ => false,
        }
    }

    fn is_below_event_cmc_atom(&self, atom: &str) -> bool {
        let Some(var) = atom.strip_prefix("cmcLT") else {
            return false;
        };
        let var = var.trim();
        !var.is_empty()
            && var.chars().all(|c| c.is_ascii_alphabetic())
            && self.trigger_populates_ltb_mana_value()
            && self.svars.get(var).map(|s| s.trim()) == Some("TriggeredCard$CardManaCost")
    }

    #[allow(clippy::too_many_lines)]
    fn split_graveyard_target_alts(
        &self,
        valid: &str,
    ) -> Option<(&'static str, Vec<String>, bool)> {
        let mut whose: Option<&'static str> = None;
        let mut below_event: Option<bool> = None;
        let mut cleaned_alts = Vec::new();
        for alt in valid.split(',') {
            let mut parts = alt
                .split('.')
                .flat_map(|s| s.split('+'))
                .map(str::trim)
                .filter(|a| !a.is_empty());
            let base = parts.next()?;
            let mut alt_whose: Option<&'static str> = None;
            let mut alt_below_event = false;
            let mut kept = Vec::new();
            for atom in parts {
                match atom {
                    "YouCtrl" | "YouOwn" => alt_whose = Some("PlayerRel::You"),
                    "OppCtrl" | "OppOwn" | "YouDontOwn" | "YouDontCtrl" => {
                        alt_whose = Some("PlayerRel::Opponent");
                    }
                    "DefenderCtrl" | "DefenderOwn" | "OwnedBy TriggeredDefendingPlayer"
                        if matches!(
                            self.trigger_mode.as_deref(),
                            Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                        ) =>
                    {
                        alt_whose = Some("PlayerRel::DefendingPlayer");
                    }
                    "OwnedBy TriggeredTarget" | "ControlledBy TriggeredTarget"
                        if matches!(
                            self.trigger_mode.as_deref(),
                            Some("DamageDone" | "DamageDoneOnce")
                        ) =>
                    {
                        alt_whose = Some("PlayerRel::DamagedPlayer");
                    }
                    "ActivePlayerCtrl" | "ActivePlayerOwn" | "OwnedBy TriggeredPlayer"
                        if self.trigger_mode.as_deref() == Some("Phase") =>
                    {
                        alt_whose = Some("PlayerRel::ActivePlayer");
                    }
                    "OwnedBy TriggeredPlayer" | "ControlledBy TriggeredPlayer"
                        if matches!(
                            self.trigger_mode.as_deref(),
                            Some(
                                "LifeGained"
                                    | "LifeLost"
                                    | "Discarded"
                                    | "LandPlayed"
                                    | "SearchedLibrary"
                                    | "Sacrificed"
                            )
                        ) =>
                    {
                        alt_whose = Some("PlayerRel::EventPlayer");
                    }
                    "OwnedBy TriggeredActivator" | "ControlledBy TriggeredActivator"
                        if self.trigger_mode.as_deref() == Some("SpellCast") =>
                    {
                        alt_whose = Some("PlayerRel::EventPlayer");
                    }
                    "OwnedBy TriggeredCardController" | "ControlledBy TriggeredCardController"
                        if self.trigger_mode.as_deref() == Some("ChangesZone") =>
                    {
                        alt_whose = Some("PlayerRel::ControllerOfEvent");
                    }
                    "OwnedBy TriggeredCardOwner"
                        if matches!(
                            self.trigger_mode.as_deref(),
                            Some("ChangesZone" | "Sacrificed")
                        ) =>
                    {
                        alt_whose = Some("PlayerRel::OwnerOfEvent");
                    }
                    "OwnedBy Player.EnchantedBy"
                    | "OwnedBy EnchantedPlayer"
                    | "EnchantedPlayerOwn" => {
                        alt_whose = Some("PlayerRel::EnchantedPlayer");
                    }
                    "OwnedBy EnchantedController" | "OwnedBy Player.EnchantedController" => {
                        alt_whose = Some("PlayerRel::ControllerOfAttached");
                    }
                    "ThisTurnEntered" => kept.push("PutIntoGraveyardThisTurn"),
                    "!ThisTurnEntered" => kept.push("!PutIntoGraveyardThisTurn"),
                    other if self.is_below_event_cmc_atom(other) => {
                        alt_below_event = true;
                    }
                    other => kept.push(other),
                }
            }
            match (whose, alt_whose) {
                (None, w) => whose = w,
                (Some(prev), Some(curr)) if prev != curr => return None,
                _ => {}
            }
            match (below_event, alt_below_event) {
                (None, b) => below_event = Some(b),
                (Some(prev), curr) if prev != curr => return None,
                _ => {}
            }
            // Stir the Grave spells its "with mana value X or less" bound as
            // `SVar:X:Targeted$CardManaCost` instead of `+cmcLEX` on `ValidTgts$`.
            // Require `{X}` in `ManaCost:` so non-X spells that compute life or
            // damage from `Targeted$CardManaCost` (e.g. Sheoldred's Restoration)
            // do not receive a bogus `Filter::CmcAtMostX` target restriction.
            if !alt_below_event
                && self.has_x
                && self.has_x_mana_cost
                && self.svars.get("X").map(String::as_str) == Some("Targeted$CardManaCost")
                && !kept.iter().any(|a| a.starts_with("cmc"))
            {
                kept.push("cmcLEX");
            }
            if kept.is_empty() {
                cleaned_alts.push(base.to_string());
            } else {
                cleaned_alts.push(format!("{base}.{}", kept.join("+")));
            }
        }
        Some((
            whose.unwrap_or("PlayerRel::EachPlayer"),
            cleaned_alts,
            below_event.unwrap_or(false),
        ))
    }

    fn resolve_graveyard_defined_controller(
        &self,
        whose: &'static str,
        defined_controller: Option<&str>,
    ) -> Option<&'static str> {
        Some(match defined_controller {
            None => whose,
            Some("You") => "PlayerRel::You",
            Some("TriggeredCardController") if whose == "PlayerRel::You" => whose,
            Some("TriggeredPlayer") if self.trigger_mode.as_deref() == Some("Phase") => {
                "PlayerRel::ActivePlayer"
            }
            Some("TriggeredDefendingPlayer")
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                ) =>
            {
                "PlayerRel::DefendingPlayer"
            }
            Some("TriggeredTarget")
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("DamageDone" | "DamageDoneOnce")
                ) =>
            {
                "PlayerRel::DamagedPlayer"
            }
            Some(_) => return None,
        })
    }

    /// `Defined$ You` and friends as a `PlayerRel`.
    ///
    /// Two of them mean "that player" of the trigger being read, and what
    /// that is depends on the trigger: the player whose step began for a
    /// `Phase` trigger, the controller of the card that moved for a
    /// `ChangesZone` one. Anywhere else the same words name something this
    /// reader cannot see, and refuse.
    #[allow(clippy::too_many_lines)]
    pub(super) fn player_rel(&self, defined: Option<&str>) -> Option<&'static str> {
        let trigger = self.trigger_mode.as_deref();
        Some(match defined.unwrap_or("You") {
            "You" => "PlayerRel::You",
            "Opponent" | "Player.Opponent" => "PlayerRel::Opponent",
            "Player" => "PlayerRel::EachPlayer",
            "Player.Other" => "PlayerRel::EachOtherPlayer",
            "ActivePlayer" | "Player.Active" => "PlayerRel::ActivePlayer",
            // Gift recipient (CR 702.174a).
            "Promised" => "PlayerRel::GiftRecipient",
            // "Enchanted land's controller" (CR 303.4e).
            "EnchantedController" | "Player.EnchantedController" => {
                "PlayerRel::ControllerOfAttached"
            }
            // "Enchanted player" (CR 303.4b, CR 303.4m: Curses and player Auras).
            "EnchantedPlayer" | "Player.EnchantedBy" | "Player.EnchantedPlayer" => {
                "PlayerRel::EnchantedPlayer"
            }
            "TriggeredPlayer" if trigger == Some("Phase") => "PlayerRel::ActivePlayer",
            "TriggeredPlayer" | "TriggeredCardController" if trigger == Some("Sacrificed") => {
                "PlayerRel::EventPlayer"
            }
            "TriggeredCardOwner" if trigger == Some("Sacrificed") => "PlayerRel::OwnerOfEvent",
            "TriggeredAttackingPlayer"
                if matches!(
                    trigger,
                    Some("AttackersDeclared" | "AttackersDeclaredOneTarget")
                ) =>
            {
                "PlayerRel::EventPlayer"
            }
            // Last known (CR 603.10a): a land put into a graveyard is
            // controlled by nobody by the time the ability resolves.
            "TriggeredCardController" if trigger == Some("ChangesZone") => {
                "PlayerRel::ControllerOfEvent"
            }
            "TriggeredCardOwner" if trigger == Some("ChangesZone") => "PlayerRel::OwnerOfEvent",
            // The permanent tapped for mana is the event's object, and its
            // controller is the only player who can have tapped it for mana
            // (CR 602.2): "its controller" and "that player" are one seat.
            "TriggeredCardController" | "TriggeredActivator" if trigger == Some("TapsForMana") => {
                "PlayerRel::ControllerOfEvent"
            }
            // The permanent that became tapped is the event's object.
            "TriggeredCardController" if matches!(trigger, Some("Taps" | "Untaps")) => {
                "PlayerRel::ControllerOfEvent"
            }
            // "Whenever an opponent casts a spell, … that player": the one
            // who cast it, read off the cast (CR 112.2: the player who put
            // it on the stack). Not "each opponent", which is what the
            // hand-written cards had said (Rhystic Study).
            "TriggeredActivator"
                if matches!(
                    trigger,
                    Some("SpellCast" | "SpellCopy" | "AbilityCast" | "LoyaltyAbilityActivated")
                ) =>
            {
                "PlayerRel::EventPlayer"
            }
            // Whoever helped to pay for it (`lane_mixed2_helped_spell_trigger`).
            "TriggeredSpellAbility>ManaSpender.Other" if trigger == Some("SpellCastWithHelp") => {
                "PlayerRel::EventPlayer"
            }
            // "That spell's controller": the spell is the event's object,
            // asked for its controller as the ability resolves, last known
            // if it has left the stack (CR 608.2h).
            "TriggeredCardController" if trigger == Some("SpellCast") => {
                "PlayerRel::ControllerOfEvent"
            }
            "TriggeredCardController" | "TriggeredCardOwner" if trigger == Some("Drawn") => {
                "PlayerRel::EventPlayer"
            }
            "TriggeredCardController" if trigger == Some("LandPlayed") => "PlayerRel::EventPlayer",
            // The player a damage trigger's damage was dealt to: the
            // `DamageDone` rule reads only triggers whose target is a
            // player, so `TriggeredTarget` is one.
            "TriggeredTarget" if matches!(trigger, Some("DamageDone" | "DamageDoneOnce")) => {
                "PlayerRel::DamagedPlayer"
            }
            "TriggeredTargetController"
                if matches!(trigger, Some("DamageDone" | "DamageDoneOnce")) =>
            {
                "PlayerRel::ControllerOfEvent"
            }
            "TriggeredBlockerController" if trigger == Some("Blocks") => {
                "PlayerRel::ControllerOfEvent"
            }
            "TriggeredAttackerController"
                if matches!(trigger, Some("Attacks" | "AttackerUnblocked")) =>
            {
                "PlayerRel::ControllerOfEvent"
            }
            "TriggeredAttackerController"
                if trigger == Some("AttackerBlocked") && !self.trigger_is_self =>
            {
                "PlayerRel::ControllerOfEvent"
            }
            "TriggeredAttackerController"
                if trigger == Some("AttackerBlocked") && self.trigger_is_self =>
            {
                "PlayerRel::You"
            }
            "TriggeredSourceSAController" | "TriggeredSourceController"
                if trigger == Some("BecomesTarget") =>
            {
                "PlayerRel::EventPlayer"
            }
            "TriggeredSourceController"
                if matches!(trigger, Some("DamageDone" | "DamageDoneOnce"))
                    && self.damage_trigger_binds_single_source =>
            {
                "PlayerRel::EventSourceController"
            }
            "TriggeredPlayer"
                if matches!(
                    trigger,
                    Some(
                        "LifeGained"
                            | "LifeLost"
                            | "Discarded"
                            | "LandPlayed"
                            | "SearchedLibrary"
                            | "Shuffled"
                            | "Drawn"
                    )
                ) =>
            {
                "PlayerRel::EventPlayer"
            }
            "TriggeredCardOwner" | "TriggeredCardController" if trigger == Some("Discarded") => {
                "PlayerRel::EventPlayer"
            }
            "TriggeredCauseController" if trigger == Some("Discarded") && self.trigger_is_self => {
                "PlayerRel::EventPlayer"
            }
            "TriggeredDefendingPlayer" | "DefendingPlayer"
                if matches!(
                    trigger,
                    Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                ) =>
            {
                "PlayerRel::DefendingPlayer"
            }
            "Player.attackedBySourceThisCombat"
                if trigger == Some("Attacks")
                    && self.trigger_is_self
                    && !self.body.abilities.iter().any(|a| a.contains("Myriad")) =>
            {
                "PlayerRel::DefendingPlayer"
            }
            "NextPlayerToYourRight" => "PlayerRel::PlayerToYourRight",
            "RememberedPlayer" if self.in_secret_guesser_ctx => "PlayerRel::Chosen",
            "Remembered" | "Player.IsRemembered" if self.in_repeat_player => {
                "PlayerRel::EventPlayer"
            }
            "TriggeredAttackingPlayer"
                if matches!(
                    trigger,
                    Some("Attacks" | "AttackersDeclared" | "AttackerBlocked" | "AttackerUnblocked")
                ) =>
            {
                "PlayerRel::EventPlayer"
            }
            other if self.wave27c_remembered_player_rel(other).is_some() => {
                self.wave27c_remembered_player_rel(other)?
            }
            _ => return None,
        })
    }

    /// The same as [`Self::player_rel`], for an effect on a line that may
    /// *target a player itself*.
    ///
    /// The corpus leaves `Defined$` off when the effect means its own line's
    /// target. Reading the absent key as `You` there is how Piranha Marsh —
    /// "target player loses 1 life" — generated as a land that drains its
    /// own controller.
    ///
    /// Its **own line's**, and never the chain's: a sub-ability inherits no
    /// target from the line in front of it, and says `Defined$ Targeted`
    /// when it means one. Last Caress is the card that proved it — "target
    /// player loses 1 life and you gain 1 life. Draw a card." is a targeting
    /// `LoseLife` followed by a bare `GainLife` and a bare `Draw`, and read
    /// against the chain it generated as a sorcery whose target gained the
    /// life and drew the card while its caster got neither.
    pub(super) fn player_rel_of(
        &self,
        defined: Option<&str>,
        targets_a_player: bool,
    ) -> Option<&'static str> {
        if defined.is_none() && targets_a_player {
            return Some("PlayerRel::Chosen");
        }
        self.player_rel(defined)
    }

    /// [`Self::player_rel_of`], and the two `Defined$` words that name the
    /// chain's target: `Targeted` is the player it targeted (`Chosen`),
    /// `TargetedController` the controller of the object or spell it
    /// targeted (`ControllerOfTarget`, last known, CR 608.2h). Each is read
    /// only against a chain whose target is that kind of thing; a word that
    /// names a target the chain does not have is refused.
    pub(super) fn player_of_line(
        &self,
        defined: Option<&str>,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<&'static str> {
        let player_target = matches!(
            target,
            Some(
                "TargetSpec::Player(PlayerRel::Chosen)"
                    | "TargetSpec::AnyPlayer"
                    | "TargetSpec::AnyOpponent"
                    | "TargetSpec::PlayerWhoAttackedThisTurn"
                    | "TargetSpec::ActiveOpponent"
            )
        );
        let object_target = target.is_some_and(|t| {
            t.starts_with("TargetSpec::Spell(")
                || t.starts_with("TargetSpec::Object(")
                || t.starts_with("TargetSpec::StackOrBattlefield(")
                || t.starts_with("TargetSpec::ObjectOfEventPlayer(")
                || t.starts_with("TargetSpec::ObjectOrCardInAnyGraveyard(")
        });
        match defined {
            Some("Targeted" | "TargetedPlayer") if player_target => Some("PlayerRel::Chosen"),
            Some("ParentTarget") if player_target && !targets_a_player => Some("PlayerRel::Chosen"),
            Some("TargetedController") if object_target => Some("PlayerRel::ControllerOfTarget"),
            Some("ParentTargetController") if object_target && !targets_a_player => {
                Some("PlayerRel::ControllerOfTarget")
            }
            Some(
                "Targeted"
                | "TargetedPlayer"
                | "ParentTarget"
                | "TargetedController"
                | "ParentTargetController",
            ) => None,
            other => self.player_rel_of(other, targets_a_player),
        }
    }

    /// Lower a `Targeted.<atoms>` battlefield filter on a non-trigger,
    /// non-delayed ability where `RuleContext::reference` unconditionally names
    /// `targets[0]` (*Blastfire Bolt*, *Turn to Slag*, *Exhilarating Elocution*,
    /// *Phalanx Tactics*, *Sigil Blessing*).
    ///
    /// Requires at least one explicit reference-binding atom (`Other` /
    /// `StrictlyOther` -> `Filter::Not(&Filter::Reference)` or `Attached` ->
    /// `Filter::AttachedTo(&Filter::Reference)`), and permits ONLY a strict
    /// allowlist of non-source-relative companion atoms (never `Self`,
    /// `sameName`, `PairedWith`, `sharesCardTypeWith`, `Damaged`, `IsRemembered`,
    /// or `EnchantedBy`/`EquippedBy`/`AttachedBy`).
    fn wave28a_targeted_base_filter(
        &self,
        atoms: &[&str],
        state: &mut FilterAltState,
    ) -> Option<String> {
        if atoms.is_empty() {
            return None;
        }
        let mut clauses: Vec<String> = Vec::new();
        let mut saw_ref_binding = false;
        for &atom in atoms {
            match atom {
                "Other" | "StrictlyOther" => {
                    saw_ref_binding = true;
                    clauses.push("Filter::Not(&Filter::Reference)".to_string());
                }
                "Attached" => {
                    saw_ref_binding = true;
                    clauses.push("Filter::AttachedTo(&Filter::Reference)".to_string());
                }
                _ if self.is_safe_targeted_companion_atom(atom) => {
                    match self.push_filter_atom(atom, false, &mut clauses, state) {
                        AtomParse::Matched => {}
                        AtomParse::LowestCmc | AtomParse::Unknown | AtomParse::Failed => {
                            return None;
                        }
                    }
                }
                _ => return None,
            }
        }
        if !saw_ref_binding || clauses.is_empty() {
            return None;
        }
        Some(if clauses.len() == 1 {
            clauses.pop().expect("len == 1")
        } else {
            format!("Filter::And(&[{}])", clauses.join(", "))
        })
    }

    fn is_safe_targeted_companion_atom(&self, atom: &str) -> bool {
        if matches!(
            atom,
            "Card"
                | "Permanent"
                | "Creature"
                | "Artifact"
                | "Enchantment"
                | "Land"
                | "Planeswalker"
                | "Battle"
                | "nonCreature"
                | "!Creature"
                | "nonArtifact"
                | "!Artifact"
                | "nonEnchantment"
                | "!Enchantment"
                | "nonLand"
                | "!Land"
                | "nonPlaneswalker"
                | "!Planeswalker"
                | "nonBattle"
                | "!Battle"
                | "Basic"
                | "nonBasic"
                | "!Basic"
                | "Legendary"
                | "nonLegendary"
                | "!Legendary"
                | "Snow"
                | "nonSnow"
                | "!Snow"
                | "YouCtrl"
                | "OppCtrl"
                | "YouDontCtrl"
                | "ActivePlayerCtrl"
                | "token"
                | "nonToken"
                | "!token"
                | "tapped"
                | "!tapped"
                | "untapped"
                | "!untapped"
                | "attacking"
                | "!attacking"
                | "blocking"
                | "!blocking"
                | "blocked"
                | "!blocked"
                | "unblocked"
                | "!unblocked"
                | "enchanted"
                | "!enchanted"
                | "equipped"
                | "!equipped"
                | "Colorless"
                | "nonColorless"
                | "!Colorless"
                | "Colored"
                | "MonoColor"
                | "!MonoColor"
                | "nonMonoColor"
                | "MultiColor"
                | "!MultiColor"
                | "nonMultiColor"
                | "Historic"
                | "nonHistoric"
                | "!Historic"
                | "Outlaw"
                | "nonOutlaw"
                | "!Outlaw"
        ) {
            return true;
        }
        if color_atom(atom).is_some() {
            return true;
        }
        let name = atom
            .strip_prefix("non")
            .or_else(|| atom.strip_prefix('!'))
            .unwrap_or(atom);
        self.cats.const_path(name).is_some()
    }

    /// Validates and wraps a formatted `TargetReq` expression with
    /// `TargetConstraint::SameController` (`TargetsWithSameController$ True`).
    ///
    /// Refuses player-targeting specs or single-target requirements where a
    /// group-level controller/zone-owner constraint has no meaning.
    pub(super) fn apply_same_controller_target_req(
        &self,
        req_expr: &str,
        target_spec: &str,
        multi_target: bool,
    ) -> Option<String> {
        let object_only = target_spec.starts_with("TargetSpec::Object(")
            || target_spec.starts_with("TargetSpec::CardInGraveyard(")
            || target_spec.starts_with("TargetSpec::CardInGraveyardBelowEvent(")
            || target_spec.starts_with("TargetSpec::Spell(")
            || target_spec.starts_with("TargetSpec::StackOrBattlefield(")
            || target_spec.starts_with("TargetSpec::ObjectOrCardInAnyGraveyard(");
        if !object_only || !multi_target {
            return self.deny(
                "`TargetsWithSameController$` on a non-multi-object target requirement".into(),
            );
        }
        Some(format!(
            "{req_expr}.with_constraint(TargetConstraint::SameController)"
        ))
    }
}

#[derive(Default)]
struct FilterAltState {
    has_controller: bool,
    has_is_commander: bool,
    has_you_own: bool,
    source_color: Option<&'static str>,
    named_targets: Vec<String>,
}

enum AtomParse {
    Matched,
    LowestCmc,
    Unknown,
    Failed,
}

/// Removes `needle` from a dot/plus-delimited filter alternative, returning
/// `Some(cleaned)` only when `needle` appeared as a non-base atom.
pub(super) fn strip_atom_from_alt(alt: &str, needle: &str) -> Option<String> {
    let mut parts = alt
        .split('.')
        .flat_map(|s| s.split('+'))
        .map(str::trim)
        .filter(|a| !a.is_empty());
    let base = parts.next()?;
    let mut found = false;
    let mut kept = Vec::new();
    for atom in parts {
        if atom == needle {
            found = true;
        } else {
            kept.push(atom);
        }
    }
    if !found {
        return None;
    }
    Some(if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}.{}", kept.join("+"))
    })
}

enum CounterAtom {
    Always,
    Filter(String),
}

/// Parses `counters_<OP><N>_<KIND>`, `counters_<OP><N>_ALL`, or bare
/// `counters_<OP><N>` into a `Filter` expression (`CounterAtom::Always` for
/// tautological `GE0`, or `None` on unsupported input).
fn counter_atom_filter(other: &str) -> Option<CounterAtom> {
    let (comparison, raw) = other
        .strip_prefix("counters_GE")
        .map(|raw| ("GE", raw))
        .or_else(|| other.strip_prefix("counters_GT").map(|raw| ("GT", raw)))
        .or_else(|| other.strip_prefix("counters_LE").map(|raw| ("LE", raw)))
        .or_else(|| other.strip_prefix("counters_LT").map(|raw| ("LT", raw)))
        .or_else(|| other.strip_prefix("counters_EQ").map(|raw| ("EQ", raw)))?;
    let (n_str, kind) = match raw.split_once('_') {
        Some((n_str, "ALL")) => (n_str, None),
        Some((n_str, code)) => (n_str, Some(counter_kind(code)?)),
        None => (raw, None),
    };
    let n = n_str.parse::<u16>().ok()?;
    let at_least = |k: u16| match kind.as_deref() {
        Some(kind) => format!("Filter::CountersAtLeast({kind}, {k})"),
        None => format!("Filter::AnyCountersAtLeast({k})"),
    };
    match comparison {
        "GE" if n == 0 => Some(CounterAtom::Always),
        "GE" => Some(CounterAtom::Filter(at_least(n))),
        "GT" => Some(CounterAtom::Filter(at_least(n.checked_add(1)?))),
        "LT" if n > 0 => Some(CounterAtom::Filter(format!(
            "Filter::Not(&{})",
            at_least(n)
        ))),
        "LE" => Some(CounterAtom::Filter(format!(
            "Filter::Not(&{})",
            at_least(n.checked_add(1)?)
        ))),
        "EQ" if n == 0 => Some(CounterAtom::Filter(format!(
            "Filter::Not(&{})",
            at_least(1)
        ))),
        "EQ" => {
            let above = n.checked_add(1)?;
            Some(CounterAtom::Filter(format!(
                "Filter::And(&[{}, Filter::Not(&{})])",
                at_least(n),
                at_least(above)
            )))
        }
        _ => None,
    }
}

/// Extracts the card name from a `named<Name>` filter atom, matching both
/// plain names and semicolon-escaped commas.
fn named_target_name(atom: &str) -> Option<String> {
    if let Some(name) = named_atom(atom) {
        return Some(name.to_string());
    }
    let raw = atom.strip_prefix("named")?;
    (!raw.is_empty()
        && raw.contains(';')
        && raw
            .chars()
            .all(|c| c.is_alphanumeric() || " '-;".contains(c)))
    .then(|| raw.replace(';', ","))
}

/// Returns `true` when Oracle text explicitly scopes permanents named `name`
/// to `"you control named <name>"` without also mentioning an unscoped
/// permanent/creature/card named `name`.
fn oracle_scopes_named_to_you(oracle_lower: &str, name: &str) -> bool {
    let name_lower = name.to_ascii_lowercase();
    oracle_lower.contains(&format!("you control named {name_lower}"))
        && !oracle_lower.contains(&format!("creature named {name_lower}"))
        && !oracle_lower.contains(&format!("creatures named {name_lower}"))
        && !oracle_lower.contains(&format!("permanent named {name_lower}"))
        && !oracle_lower.contains(&format!("permanents named {name_lower}"))
        && !oracle_lower.contains(&format!("card named {name_lower}"))
        && !oracle_lower.contains(&format!("cards named {name_lower}"))
}

/// Returns `true` when an `Emblem[.<ctrl>]` alternative in a battlefield/source
/// comma-list is already matched by a companion `Card[.<ctrl>][+Other][+non<Type>...]`
/// alternative in the same list. Emblems carry `TypeSet::EMPTY` and a controller
/// equal to their owner, and no card-level replacement effect is itself an Emblem,
/// so `Filter::Any`, `Filter::Another`, controller predicates, and
/// `Filter::LacksType(...)` already match them.
pub(super) fn emblem_subsumed_by_card(alt: &str, all_alts: &[&str]) -> bool {
    emblem_subsumed_by_card_inner(alt, all_alts, None, true)
}

fn emblem_subsumed_by_card_inner(
    alt: &str,
    all_alts: &[&str],
    cats: Option<&crate::catalog::SubtypeCatalogs>,
    allow_other: bool,
) -> bool {
    fn is_ctrl_atom(atom: &str) -> bool {
        matches!(
            atom,
            "YouCtrl"
                | "OppCtrl"
                | "YouDontCtrl"
                | "ActivePlayerCtrl"
                | "DefenderCtrl"
                | "EnchantedPlayerCtrl"
                | "ColorlessSource"
                | "Colorless"
        )
    }
    fn is_always_true_for_emblem(
        atom: &str,
        cats: Option<&crate::catalog::SubtypeCatalogs>,
        allow_other: bool,
    ) -> bool {
        if matches!(
            atom,
            "nonCreature"
                | "!Creature"
                | "nonArtifact"
                | "!Artifact"
                | "nonEnchantment"
                | "!Enchantment"
                | "nonLand"
                | "!Land"
                | "nonPlaneswalker"
                | "!Planeswalker"
                | "nonBattle"
                | "!Battle"
                | "nonInstant"
                | "!Instant"
                | "nonSorcery"
                | "!Sorcery"
                | "nonPermanent"
                | "!Permanent"
                | "nonBasic"
                | "!Basic"
                | "nonLegendary"
                | "!Legendary"
                | "nonSnow"
                | "!Snow"
                | "nonToken"
                | "!token"
        ) {
            return true;
        }
        if allow_other && matches!(atom, "Other" | "StrictlyOther") {
            return true;
        }
        if matches!(color_atom(atom), Some((true, _))) {
            return true;
        }
        if let Some(cats) = cats
            && let Some(name) = atom.strip_prefix("non").or_else(|| atom.strip_prefix('!'))
            && cats.const_path(name).is_some()
        {
            return true;
        }
        false
    }
    let mut parts = alt
        .split('.')
        .flat_map(|s| s.split('+'))
        .map(str::trim)
        .filter(|a| !a.is_empty());
    if parts.next() != Some("Emblem") {
        return false;
    }
    let mut emblem_ctrl: Vec<&str> = Vec::new();
    for atom in parts {
        if is_ctrl_atom(atom) {
            emblem_ctrl.push(atom);
        } else {
            return false;
        }
    }
    emblem_ctrl.sort_unstable();
    all_alts.iter().any(|other| {
        let mut op = other
            .split('.')
            .flat_map(|s| s.split('+'))
            .map(str::trim)
            .filter(|a| !a.is_empty());
        if op.next() != Some("Card") {
            return false;
        }
        let mut card_ctrl: Vec<&str> = Vec::new();
        for atom in op {
            if is_ctrl_atom(atom) {
                card_ctrl.push(atom);
            } else if !is_always_true_for_emblem(atom, cats, allow_other) {
                return false;
            }
        }
        card_ctrl.sort_unstable();
        card_ctrl == emblem_ctrl
    })
}

fn oracle_scopes_combat_target_to_you(lower_oracle: &str, phrase: &str) -> bool {
    let total = lower_oracle.matches(phrase).count();
    let yours = lower_oracle
        .matches(&format!("{phrase} you control"))
        .count();
    total > 0 && total == yours
}

fn entered_current_zone_from_filter(atom: &str) -> Option<String> {
    let (negated, rest) = if let Some(r) = atom.strip_prefix('!') {
        (true, r)
    } else {
        (false, atom)
    };
    let zone = match rest.strip_prefix("ThisTurnEnteredFrom_")? {
        "Battlefield" => "ZoneRef::Battlefield",
        "Graveyard" => "ZoneRef::Graveyard",
        "Library" => "ZoneRef::Library",
        "Exile" => "ZoneRef::Exile",
        "Hand" => "ZoneRef::Hand",
        "Stack" => "ZoneRef::Stack",
        "Command" => "ZoneRef::Command",
        _ => return None,
    };
    let inner = format!("Filter::EnteredCurrentZoneThisTurn(Some({zone}))");
    Some(if negated {
        format!("Filter::Not(&{inner})")
    } else {
        inner
    })
}
