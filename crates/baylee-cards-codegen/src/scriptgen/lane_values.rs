//! Values the older rules do not read: damage, counters, tokens, life and the
//! amounts behind them, where the DSL already says the sentence.
//!
//! [`Tx::effect_of_inner`] is the one entrance for effects. It asks the older
//! rules first and tries this module only where they refuse, so nothing that
//! was read before is read differently.

use super::chains::LineFlags;
use super::effects::RememberedThisWay;
use super::walk::{Straight, walk_card};
use super::{CardScript, Chain, Params, Price, SubtypeCatalogs, TokenLookup, Tx};

/// What a line that targets one player hands to its effect.
const CHOSEN_PLAYER: &str = "TargetSpec::Player(PlayerRel::Chosen)";

/// Whoever the attacker of an attack trigger attacks, player or planeswalker.
const ATTACKED: &str = "TriggeredDefender.Opponent & Valid Planeswalker.TriggeredDefender";

/// The key [`with_first_target_bitten`] writes on a line it has made out of
/// two; no script has it.
pub(super) const BITES_FIRST: &str = "SecondTargetBitesFirst";

/// The key [`with_same_name_set`] writes on a line it has made out of two;
/// no script has it.
const SAME_NAME: &str = "SameNameToo";

/// Marks of the "unless" prices only this module writes and reads; each
/// begins with [`UNLESS_MARK`].
pub(super) const UNLESS_MARK: &str = "__VALUES_";
const UNLESS_SACRIFICE: &str = "__VALUES_SACRIFICE__:";
const UNLESS_HAND: &str = "__VALUES_HAND__:";
const UNLESS_COUNTERS: &str = "__VALUES_COUNTERS__:";

/// "Sacrifice it" about the object a delayed trigger is about: its own
/// controller can, and only while that object is theirs (CR 701.21a).
/// `Effect::SacrificeEvent` is the other sentence, "its controller sacrifices
/// it", whoever that is by then.
pub(super) const SACRIFICE_IT: &str = "Effect::SacrificeObject { target: TargetSpec::EventObject }";

impl Tx<'_> {
    /// One effect line as the `Effect` expressions it stands for: the older
    /// rules, and what this module adds where they refuse.
    pub(super) fn effect_of_inner(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        // Words no older rule reads: they would only be left over, and refuse
        // the card after the fact.
        if p.has("Radiance") {
            return self.values_radiance(api, p, target, flags);
        }
        if p.has(SAME_NAME) {
            return self.values_same_name(api, p, target, flags);
        }
        if p.has("SharedKeywordsZone") {
            return self.values_shared_keywords(api, p, target, flags);
        }
        if api == "DealDamage" && p.has("ExcessDamage") {
            return self.values_excess_damage(p, target, flags);
        }
        if Self::values_reads_end_step_itself(api, p, target) {
            return self.values_reanimated_for_a_turn(p, target, flags);
        }
        if api != "Pump" && p.has("ConditionPresent2") {
            return self.values_second_condition(api, p, target, flags);
        }
        let mut probe = p.clone();
        let statics = self.body.statics.len();
        let before = self.unclaimed.borrow().clone();
        if let Some(effects) = self.effect_of_rules(api, p, target, flags) {
            if matches!(api, "PutCounter" | "Investigate") && p.peek("Optional") == Some("True") {
                p.take("Optional");
                return Some(vec![format!(
                    "Effect::MayDo {{ effects: &[{}] }}",
                    effects.join(", ")
                )]);
            }
            // An older rule that passed over half of the sentence: who deals
            // the damage, or the second set of permanents.
            if (api == "DamageAll" && p.has("DamageSource"))
                || (api == "PutCounterAll" && p.has("ValidCards2"))
            {
                let read = self.body.statics.split_off(statics);
                if let Some(whole) = self.values_effect(api, &mut probe, target, flags) {
                    *p = probe;
                    return Some(whole);
                }
                self.body.statics.truncate(statics);
                self.body.statics.push_str(&read);
            }
            return Some(effects);
        }
        let refused_statics = self.body.statics.len();
        let refused = self.unclaimed.replace(before);
        if let Some(effects) = self.values_effect(api, &mut probe, target, flags) {
            *p = probe;
            return Some(effects);
        }
        self.body.statics.truncate(statics.max(refused_statics));
        self.unclaimed.replace(refused);
        None
    }

    /// "Choose up to one —" on a trigger: `MinCharmNum$ 0`, said as one more
    /// mode that does nothing. A trigger that may choose each mode only once
    /// would use that mode up like any other, so the two are not combined;
    /// there, and where more modes may be chosen, the choice says its own
    /// numbers ([`Self::several_trigger_modes`]).
    pub(super) fn values_modal_trigger_up_to_one(p: &mut Params, restriction: &str) -> bool {
        let up_to_one = restriction.is_empty()
            && p.peek("MinCharmNum") == Some("0")
            && matches!(p.peek("CharmNum"), None | Some("1"))
            && !p.has("Optional");
        if up_to_one {
            p.take("MinCharmNum");
            p.take("CharmNum");
        }
        up_to_one
    }

    /// "For the first time each turn", of a permanent that is dealt damage.
    pub(super) fn values_first_time_dealt(
        &self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<bool> {
        match p.take("FirstTime").as_deref() {
            None => Some(false),
            Some("True") if target.is_some_and(|t| !t.contains("Player") && t != "You") => {
                Some(true)
            }
            Some(raw) => self.deny(format!("`FirstTime$ {raw}` of damage dealt at once")),
        }
    }

    /// What the rest of a "one or more" damage trigger asks of its event:
    /// that it is the first of the turn, or which creatures it was.
    pub(super) fn values_damage_at_once(
        &self,
        p: &Params,
        trigger: &str,
        first: bool,
    ) -> Option<String> {
        let group = p
            .peek("Execute")
            .is_some_and(|execute| self.svar_chain_mentions(execute, "TriggeredSources"));
        // This event keeps what dealt the damage.
        if !first && trigger.starts_with("Trigger::DamageAtOnce {") {
            return Some(trigger.to_string());
        }
        let (from, to) = match (first, group) {
            (false, false) => return Some(trigger.to_string()),
            (true, false) => (
                "Trigger::DealtDamage(",
                "Trigger::DealtDamageFirstTimeEachTurn(",
            ),
            (false, true) => (
                "Trigger::OneOrMoreDealCombatDamageToPlayer(",
                "Trigger::GroupDealsCombatDamageToPlayer(",
            ),
            (true, true) => return self.deny("the first of several dealers".to_string()),
        };
        match trigger.strip_prefix(from) {
            Some(rest) => Some(format!("{to}{rest}")),
            None => self.deny(format!("`{to}` said of `{trigger}`")),
        }
    }

    /// An instruction about "each of those creatures" of
    /// [`Self::values_damage_at_once`].
    fn values_each_dealer(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here || self.trigger_mode.as_deref() != Some("DamageDoneOnce") {
            return None;
        }
        for (key, value) in &mut p.entries {
            if key == "Defined" {
                *value = "TriggeredSource".to_string();
            }
        }
        let one = self.effect_of_rules(api, p, target, flags)?.join(", ");
        if !one.contains("Reference") && !one.contains("EventObject") {
            return None;
        }
        Some(vec![format!(
            "Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, filter: &Filter::Any, only_found: true, then: &[{one}] }}"
        )])
    }

    /// "Choose a counter on target permanent. Put another counter of that
    /// kind on it."
    fn values_another_counter(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        p.take("CounterType");
        let on = target?;
        if !flags.targets_here
            || !flags.single_target
            || !(on.starts_with("TargetSpec::Object(")
                || on.starts_with("TargetSpec::PlayerOrObject("))
            || p.has("Choices")
            || p.has("OnlyNewKind")
            || p.has("PutOnDefined")
            || p.has("PutOnEachOther")
        {
            return None;
        }
        // "For each kind of counter on [it], give [it] another of that kind."
        if let Some(each) = p.take("EachExistingCounter") {
            let one = p.take("CounterNum").is_none_or(|n| n == "1");
            return (each == "True" && one).then(|| {
                vec![format!(
                    "Effect::AnotherCounterOfEachKind {{ target: {on} }}"
                )]
            });
        }
        // A chosen kind goes on a permanent only.
        if !on.starts_with("TargetSpec::Object(") {
            return None;
        }
        let n = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        Some(vec![format!(
            "Effect::PutCounterChoice {{ target: {on}, choices: &[], amount: {n} }}"
        )])
    }

    fn values_effect(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        match api {
            "PutCounter" if p.peek("Defined") == Some("TriggeredSources") => {
                self.values_each_dealer(api, p, target, flags)
            }
            "PutCounter" if p.peek("CounterType") == Some("ExistingCounter") => {
                self.values_another_counter(p, target, flags)
            }
            "PutCounter" => self.values_counter_of_choice(p, target, flags),
            "PutCounterAll" if flags.targets_here => {
                self.values_counters_on_a_players(p, target, flags)
            }
            "PutCounterAll" => self.values_two_kinds_of_counters(p, target, flags),
            "EachDamage" => self.values_each_deals(p, target, flags),
            "DamageAll" if p.has("DamageSource") => {
                self.values_damage_each_by_another(p, target, flags)
            }
            "Proliferate" | "Incubate" => self.values_repeated_action(api, p, target, flags),
            "AddOrRemoveCounter" => self.values_add_or_remove_counter(p, target),
            "Investigate" => self.values_investigate(p, target, flags),
            "SetLife" => self.values_set_life(p, target, flags),
            "Token" => self.values_token(p, target, flags),
            "DealDamage" if p.peek("Defined") == Some(ATTACKED) => {
                self.values_damage_to_attacked(p, flags)
            }
            _ => None,
        }
    }

    /// "Deals 1 damage to the player or planeswalker it's attacking": the
    /// attacker is the source of its own attack trigger and otherwise the
    /// creature the trigger's event named.
    fn values_damage_to_attacked(
        &mut self,
        p: &mut Params,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        p.take("Defined");
        let attacker = if flags.targets_here {
            return None;
        } else if self.trigger_is_self
            && matches!(
                self.trigger_mode.as_deref(),
                Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
            )
        {
            "TargetSlot::This"
        } else if self.is_event_object_defined("TriggeredAttacker") {
            "TargetSlot::EventObject"
        } else {
            return None;
        };
        let by_attacker = match p.take("DamageSource").as_deref() {
            None => false,
            Some("TriggeredAttacker" | "TriggeredAttackerLKICopy") => true,
            Some(_) => return None,
        };
        let n = self.amount_or_count_ext(&p.take("NumDmg")?)?;
        Some(vec![format!(
            "Effect::DealDamageToAttackedBy {{ attacker: {attacker}, by_attacker: {by_attacker}, amount: {n} }}"
        )])
    }

    /// "Excess damage is dealt to that creature's controller instead", said of
    /// the one creature the line targets.
    fn values_excess_damage(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if !flags.targets_here
            || !flags.single_target
            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || p.has("DamageSource")
            || p.has("Defined")
            || p.take("ExcessDamage").as_deref() != Some("TargetedController")
        {
            return None;
        }
        let n = self.amount_or_count_ext(&p.take("NumDmg")?)?;
        Some(vec![format!(
            "Effect::DealDamageExcessToController {{ dealer: TargetSlot::This, to: TargetSlot::First, amount: {n}, only_with_trample: false }}"
        )])
    }

    /// The fighter that is neither the source nor a target: "enchanted
    /// creature fights …", "that creature fights …".
    pub(super) fn values_fighter(&self, defined: Option<&str>) -> Option<&'static str> {
        self.trigger_mode.as_ref()?;
        match defined? {
            "Enchanted" | "Equipped" if !self.on_a_spell => Some("TargetSlot::Attached"),
            card if self.is_event_object_defined(card) => Some("TargetSlot::EventObject"),
            _ => None,
        }
    }

    /// "If the creature you control has trample, excess damage is dealt to
    /// that creature's controller instead", of a bite between two targets.
    pub(super) fn values_bite_excess(p: &mut Params) -> Option<&'static str> {
        (p.take("ExcessDamage").as_deref() == Some("ThisTargetedController")
            && p.take("ExcessDamageCondition").as_deref() == Some("Card.withTrample"))
        .then_some("Effect::DealDamageExcessToController { dealer: TargetSlot::First, to: TargetSlot::Second, amount: Amount::TargetPower, only_with_trample: true }")
    }

    /// "Put two +1/+1 counters on each creature you control and two loyalty
    /// counters on each other planeswalker you control": a second
    /// `ValidCards2$`/`CounterType2$` pair is a second kind of counter on
    /// other permanents, in the same number.
    ///
    /// A sentence about the permanents of a player this line targets stays
    /// refused: `Effect::AddCounterFilter` looks at the board without the
    /// resolution, where `PlayerRel::Chosen` is nobody.
    fn values_two_kinds_of_counters(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here {
            return None;
        }
        let valid = p.take("ValidCards")?;
        let kind = super::counter_kind(&p.take("CounterType")?)?;
        let raw = p.take("CounterNum");
        let n = self.amount_or_count_ext(raw.as_deref().unwrap_or("1"))?;
        p.take("IsCurse");
        let mut out = Vec::new();
        let second = p.take("ValidCards2")?;
        let second_kind = super::counter_kind(&p.take("CounterType2")?)?;
        for (valid, kind) in [(valid, kind), (second, second_kind)] {
            out.push(match valid.as_str() {
                "Card.targetedBy"
                    if flags.single_target
                        && target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
                {
                    format!("Effect::AddCounter {{ kind: {kind}, amount: {n} }}")
                }
                "Card.Self" if !self.on_a_spell => {
                    format!("Effect::AddCounterSource {{ kind: {kind}, amount: {n} }}")
                }
                valid => {
                    if names_the_resolution(valid) {
                        return None;
                    }
                    let expr = self.filter_expr(valid)?;
                    let filter = self.body.filter_static("COUNTERS", &expr);
                    format!(
                        "Effect::AddCounterFilter {{ filter: &{filter}, kind: {kind}, amount: {n} }}"
                    )
                }
            });
        }
        Some(out)
    }

    /// "It deals damage equal to its power to each other creature", where "it"
    /// is the creature the ability targets.
    fn values_damage_each_by_another(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here || p.has("RememberDamaged") || p.has("DivideEvenly") {
            return None;
        }
        let source = p.take("DamageSource")?;
        let players = p.take("ValidPlayers");
        p.take("ValidDescription");
        let raw = p.take("NumDmg")?;
        let n = self.amount_or_count_ext(&raw)?;
        // "Until end of turn, whenever he deals combat damage to an opponent,
        // he deals that much damage to each other opponent."
        if source == "EffectSource" {
            let his_damage = self.in_delayed
                && matches!(
                    self.trigger_mode.as_deref(),
                    Some("DamageDone" | "DamageDoneOnce")
                )
                && n == "Amount::EventAmount"
                && players.as_deref() == Some("OppNonTriggeredTarget")
                && !p.has("ValidCards");
            return his_damage.then(|| {
                vec![format!(
                    "Effect::EventObjectDealsDamage {{ amount: {n}, target: TargetSpec::Player(PlayerRel::OtherOpponents) }}"
                )]
            });
        }
        if !matches!(source.as_str(), "ParentTarget" | "Targeted")
            || !flags.single_target
            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
        {
            return None;
        }
        let who = match players.as_deref() {
            None => None,
            Some("Opponent" | "Player.Opponent") => Some("PlayerRel::EachOpponent"),
            Some("Player") => Some("PlayerRel::EachPlayer"),
            Some(_) => return None,
        };
        let one = match (p.take("ValidCards"), who) {
            (None, Some(who)) => format!(
                "Effect::EventObjectDealsDamage {{ amount: {n}, target: TargetSpec::Player({who}) }}"
            ),
            (None, None) => return None,
            (Some(valid), who) => {
                let (valid, others) = match valid.strip_suffix(".NotDefinedTargeted") {
                    Some(base) => (base.to_string(), true),
                    None => (valid, false),
                };
                if names_the_resolution(&valid) || !can_be_dealt_damage(&valid) {
                    return None;
                }
                let expr = self.filter_expr(&valid)?;
                let filter = self.body.filter_static("EACH", &expr);
                let players = who.map_or("None".to_string(), |who| format!("Some({who})"));
                format!(
                    "Effect::EventObjectDealsDamageEach {{ amount: {n}, filter: &{filter}, players: {players}, exclude_event_object: {others} }}"
                )
            }
        };
        Some(vec![format!(
            "Effect::ForEachTarget {{ effects: &[{one}] }}"
        )])
    }

    /// "Proliferate X times" and "incubate 3 X times": the action as often as
    /// the amount says, read once as it begins.
    fn values_repeated_action(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here || (target.is_some() && !flags.prior_target_used) {
            return None;
        }
        let times = p.take(if api == "Proliferate" {
            "Amount"
        } else {
            "Times"
        })?;
        if self.plain_num(&times).is_some() {
            return None;
        }
        let times = self.amount_or_count_ext(&times)?;
        let action = self.effect_of_rules(api, p, target, flags)?.join(", ");
        Some(vec![format!(
            "Effect::Repeat {{ times: {times}, effects: &[{action}] }}"
        )])
    }

    /// "Put a plague counter on ~ or remove a plague counter from it." With
    /// none to remove, only putting one on is possible (CR 608.2d).
    fn values_add_or_remove_counter(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target.is_some() || self.on_a_spell || p.take("Defined").as_deref() != Some("Self") {
            return None;
        }
        let kind = super::counter_kind(&p.take("CounterType")?)?;
        let n = self.plain_num(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        if n != 1 {
            return None;
        }
        let put = format!("Effect::AddCounterSource {{ kind: {kind}, amount: Amount::Fixed(1) }}");
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::CountersOnSelf({kind}, 1), \
             then: &[Effect::ChooseOne {{ choices: &[{put}, Effect::RemoveCounterSelf {{ kind: {kind}, n: 1 }}] }}], \
             otherwise: &[{put}] }}"
        )])
    }

    /// Somebody other than you investigating (CR 701.16a: that player creates
    /// a Clue token).
    fn values_investigate(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let defined = p.take("Defined");
        if defined.is_none() && !flags.targets_here {
            return None;
        }
        let who = self.wave11_player_of_line(defined.as_deref(), target, flags.targets_a_player)?;
        if who == "PlayerRel::You" || !Self::is_single_player_rel(who) {
            return None;
        }
        let amount = match p.take("Num") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(&raw)?,
        };
        let clues = self.resolve_fixed_token_list(super::CLUE_TOKEN_SCRIPT)?;
        let [clue] = clues.as_slice() else {
            return None;
        };
        Some(vec![format!(
            "Effect::CreateTokensFor {{ player: {who}, token: {clue}, amount: {amount} }}"
        )])
    }

    /// "Each player's life total becomes the highest life total among all
    /// players", half a starting life total, and "double its controller's life
    /// total" (a gain of that much, CR 701.10d).
    fn values_set_life(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        p.take("IsCurse");
        let raw = p.take("LifeAmount")?;
        let how = self.svars.get(raw.trim())?.trim().to_string();
        let defined = p.take("Defined");
        if how == "PlayerCountDefinedTriggeredSourceController$LifeTotal/Twice" {
            let double = defined.as_deref() == Some("TriggeredSourceController")
                && target.is_none()
                && !self.in_delayed
                && (self.damage_trigger_binds_source || self.damage_trigger_binds_single_source);
            return double.then(|| {
                vec![
                    "Effect::GainLifeFor { amount: Amount::LifeTotal(PlayerRel::ControllerOfEvent), who: PlayerRel::ControllerOfEvent }"
                        .to_string(),
                ]
            });
        }
        let (who, amount) = match how.as_str() {
            "PlayerCountPlayers$HighestLifeTotal"
                if defined.as_deref() == Some("Player") && target.is_none() =>
            {
                (
                    "PlayerRel::EachPlayer",
                    "Amount::LifeTotal(PlayerRel::MostLifeOrTied)",
                )
            }
            "PlayerCountPlayers$LowestLifeTotal"
                if defined.as_deref() == Some("Player") && target.is_none() =>
            {
                (
                    "PlayerRel::EachPlayer",
                    "Amount::LifeTotal(PlayerRel::LeastLifeOrTied)",
                )
            }
            "TargetedPlayer$StartingLife/HalfDown"
                if defined.is_none()
                    && flags.targets_here
                    && flags.single_target
                    && target == Some(CHOSEN_PLAYER) =>
            {
                (
                    "PlayerRel::Chosen",
                    "Amount::Half { base: &Amount::StartingLifeTotal(PlayerRel::Chosen), round_up: false }",
                )
            }
            _ => return None,
        };
        Some(vec![format!(
            "Effect::SetLifeTotal {{ who: {who}, amount: {amount} }}"
        )])
    }

    /// A token with entry modifiers `CreateTokenModified` and
    /// `CreateTokenAttacking` cannot carry: tapped under another player's
    /// control, or attacking without being tapped. `CreateTokenSized` says
    /// them all, so the token's printed power and toughness are named and the
    /// sized reading takes it from there.
    fn values_token(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if p.has("TokenPower")
            || p.has("TokenToughness")
            || p.has("AttachedTo")
            || p.has("AttachedToPlayer")
            || p.has("RememberTokens")
        {
            return None;
        }
        let both = p.peek("TokenOwner") == Some("TargetedAndYou");
        if both
            && !(flags.targets_here
                && flags.single_target
                && target == Some(CHOSEN_PLAYER)
                && self.current_opponent_target)
        {
            return None;
        }
        if both && !p.has("TokenTapped") && !p.has("TokenAttacking") {
            p.take("TokenOwner");
            let stem = p.take("TokenScript")?;
            let raw = p.take("TokenAmount");
            let amount = match raw {
                None => "Amount::Fixed(1)".to_string(),
                Some(raw) => self.amount_or_count_ext(&raw)?,
            };
            let tokens = self.resolve_fixed_token_list(&stem)?;
            return Some(
                tokens
                    .into_iter()
                    .map(|token| {
                        format!(
                            "Effect::CreateTokensFor {{ player: PlayerRel::YouAndTargetOpponent, token: {token}, amount: {amount} }}"
                        )
                    })
                    .collect(),
            );
        }
        if both && !p.has("TokenAttacking") {
            p.take("TokenOwner");
            if p.take("TokenTapped").as_deref() != Some("True") {
                return None;
            }
            return self.values_tapped_tokens_for(p, "PlayerRel::YouAndTargetOpponent");
        }
        if both || !(p.has("TokenTapped") || p.has("TokenAttacking")) {
            return None;
        }
        let body = self.tokens?.body(p.peek("TokenScript")?, self.cats)?;
        let (Some(power), Some(toughness)) = body.printed_pt() else {
            return None;
        };
        if body.has_characteristic_pt() || power < 0 || toughness < 0 {
            return None;
        }
        p.entries
            .push(("TokenPower".to_string(), power.to_string()));
        p.entries
            .push(("TokenToughness".to_string(), toughness.to_string()));
        self.token_effect(p, target, flags.targets_a_player)
    }

    /// "Target opponent creates a tapped Treasure token", "each player creates
    /// a tapped 2/2 black Bird creature token". A creature token's printed
    /// size is named for the one effect that takes a player and "tapped"; any
    /// other token is made by the one player it goes to.
    pub(super) fn values_tapped_tokens_for(
        &mut self,
        p: &mut Params,
        owner: &str,
    ) -> Option<Vec<String>> {
        p.take("LockTokenScript");
        let Some(stem) = p.take("TokenScript") else {
            return self.deny("a `Token` effect naming no `TokenScript$`".to_string());
        };
        let raw = p.take("TokenAmount");
        let amount = self.resolve_token_amount(raw.as_deref())?;
        let mut effects = Vec::new();
        for (stem, token) in stem
            .split(',')
            .map(str::trim)
            .zip(self.resolve_fixed_token_list(&stem)?)
        {
            let body = self.tokens?.body(stem, self.cats)?;
            if let (Some(power), Some(toughness)) = body.printed_pt()
                && !body.has_characteristic_pt()
                && power >= 0
                && toughness >= 0
            {
                effects.push(format!(
                    "Effect::CreateTokenSized {{ token: {token}, amount: {amount}, power: Amount::Fixed({power}), toughness: Amount::Fixed({toughness}), who: {owner}, tapped: true, attacking: false, haste_until_eot: false, cleanup: CopyCleanup::None }}"
                ));
                continue;
            }
            let one = format!(
                "Effect::CreateTokenModified {{ token: {token}, amount: {amount}, tapped: true, haste: false }}"
            );
            let who = if owner == "PlayerRel::YouAndTargetOpponent" {
                effects.push(one.clone());
                "PlayerRel::Chosen"
            } else {
                owner
            };
            let Some(theirs) = Self::lane_effects_as_player(who, &amount, &one) else {
                return self
                    .deny("a modified token created under another player's control".to_string());
            };
            effects.push(theirs);
        }
        Some(effects)
    }

    /// "Create two tokens, then put X counters on each of them": what one
    /// line creates and remembers, the next puts counters on. The older
    /// reader keeps the sentences about one token that target nothing.
    pub(super) fn values_remembered_tokens(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_a_player: bool,
        earlier_tokens: bool,
    ) -> Option<Vec<String>> {
        let (mut line, mut next) = (p.clone(), sub.clone());
        let statics = self.body.statics.len();
        let before = self.unclaimed.borrow().clone();
        if let Some(effects) = self.remembered_token_follow_up(p, sub, target, targets_a_player) {
            return Some(effects);
        }
        self.body.statics.truncate(statics);
        let refused = self.unclaimed.replace(before);
        // The counters go on every token of the resolution, so on those of an
        // earlier sentence too.
        if !earlier_tokens
            && let Some(effects) =
                self.values_tokens_then_counters(&mut line, &mut next, target, targets_a_player)
        {
            *p = line;
            *sub = next;
            return Some(effects);
        }
        self.unclaimed.replace(refused);
        None
    }

    fn values_tokens_then_counters(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if p.take("RememberTokens").as_deref() != Some("True")
            || !self.sub_is_api(sub.as_deref(), "PutCounter")
        {
            return None;
        }
        // Two different tokens are two creations, and only the last is
        // remembered.
        let created = self.token_effect(p, target, targets_a_player)?;
        let [create] = created.as_slice() else {
            return None;
        };
        if !create.starts_with("Effect::CreateToken") || !p.exhausted() {
            return None;
        }
        let name = sub.take()?;
        let body = self.svars.get(name.trim())?.clone();
        // Nothing after the counters may speak of the tokens again.
        if self.svars.iter().any(|(key, value)| {
            *key != name
                && value.contains("emembered")
                && !value.starts_with("DB$ Cleanup | ClearRemembered$ True")
        }) {
            return None;
        }
        let (_, mut np) = Params::parse(&body)?;
        np.drop_prose();
        if np.take("Defined").as_deref() != Some("Remembered") {
            return None;
        }
        let kinds = np
            .take("CounterType")?
            .split(',')
            .map(|kind| super::counter_kind(kind.trim()))
            .collect::<Option<Vec<_>>>()?;
        let raw = np.take("CounterNum");
        let amount = self.amount_or_count_ext(raw.as_deref().unwrap_or("1"))?;
        let who = np.take("ConditionDefined");
        let present = np.take("ConditionPresent");
        if !matches!(np.take("ConditionCompare").as_deref(), None | Some("EQ1")) {
            return None;
        }
        let counters = match kinds.as_slice() {
            [kind] => {
                format!("Effect::AddCounterCreatedTokens {{ kind: {kind}, amount: {amount} }}")
            }
            // "For each of them, put your choice of …": one question a token.
            many if np.take("CounterTypePerDefined").as_deref() == Some("True") => format!(
                "Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, filter: &Filter::Any, only_found: true, then: &[Effect::PutCounterChoice {{ target: TargetSpec::EventObject, choices: &[{}], amount: {amount} }}] }}",
                many.join(", ")
            ),
            _ => return None,
        };
        let counters = match (who.as_deref(), present.as_deref()) {
            (None, None) => counters,
            (Some("Self"), Some("Card.wasCastFromGraveyard")) if self.on_a_spell => {
                format!("Effect::IfCastFromGraveyard {{ effects: &[{counters}] }}")
            }
            (Some("Self"), Some("Card.wasCast+!wasCastFromYourHand")) if self.on_a_spell => {
                format!(
                    "Effect::IfCondition {{ condition: Condition::CastFromOtherThanHand, then: &[{counters}], otherwise: &[] }}"
                )
            }
            _ => return None,
        };
        *sub = np.take("SubAbility");
        np.exhausted().then(|| vec![create.clone(), counters])
    }

    /// Cleave (CR 702.148a). The reference writes the spell without the words
    /// in square brackets as a second spell line at the cleave cost; it is
    /// read like the first and kept until the card is read to its end.
    pub(super) fn values_cleave_line(&mut self, spec: &str) -> Option<()> {
        const OF_THE_KEYWORD: [&str; 4] = ["Cost$", "NonBasicSpell$", "PrecostDesc$", "CostDesc$"];
        let (_, p) = Params::parse(spec)?;
        if !spec.trim_start().starts_with("SP$")
            || p.peek("NonBasicSpell") != Some("True")
            || p.peek("PrecostDesc") != Some("Cleave")
            || self.values_cleave.is_some()
        {
            return self.deny("a second spell line".to_string());
        }
        let cost = p.peek("Cost")?.to_string();
        let (mana, parts) = self.parse_alt_cost_pieces("Cleave", &cost, true, true)?;
        if mana.is_empty() || !parts.is_empty() {
            return self.deny(format!("the cleave cost `{cost}`"));
        }
        let plain = spec
            .split(" | ")
            .filter(|part| {
                let part = part.trim_start();
                !OF_THE_KEYWORD.iter().any(|key| part.starts_with(key))
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let before = self.body.abilities.len();
        let printed_x = std::mem::replace(&mut self.has_x_mana_cost, mana.contains("{X}"));
        let read = self.rule('A', &plain);
        self.has_x_mana_cost = printed_x;
        read?;
        if self.body.abilities.len() != before + 1 {
            return self.deny("a cleaved spell of several abilities".to_string());
        }
        self.values_cleave = Some((mana, self.body.abilities.pop()?));
        Some(())
    }

    /// Puts the cleaved spell beside the printed one: an alternative cost with
    /// its own text, which is a mode with a cost of its own, as overload is.
    pub(super) fn values_apply_cleave(&mut self) -> Option<()> {
        let Some((mana, cleaved)) = self.values_cleave.take() else {
            return Some(());
        };
        let mode = |spell: &str| {
            let inner = spell.strip_prefix("spell!(")?.strip_suffix(')')?;
            Self::split_top_level_items(inner)
                .iter()
                .enumerate()
                .all(|(at, part)| {
                    let part = part.trim_start();
                    if at == 0 {
                        part.starts_with("&[")
                    } else {
                        part.starts_with("targets = ") || part.starts_with("second_targets = ")
                    }
                })
                .then(|| inner.to_string())
        };
        let alone = self.overload_cost.is_none()
            && self.body.alternative_costs.is_empty()
            && self.body.additional_costs.is_empty()
            && self.body.mandatory_additional_costs.is_empty()
            && self.body.flashback_parts.is_empty();
        let modes = match self.body.abilities.as_slice() {
            [printed] if alone => mode(printed).zip(mode(&cleaved)),
            _ => None,
        };
        let Some((printed, cleaved)) = modes else {
            return self.deny("cleave beside another cost or ability".to_string());
        };
        self.body.abilities[0] = format!(
            "AbilityDef::ModalSpell {{ choose: ModeCount::ONE, modes: &[mode!({printed}), mode!({cleaved}, cost_override = Some(mana!(\"{mana}\")))] }}"
        );
        Some(())
    }

    /// Whether `AtEOT$` stays on the line for
    /// [`Self::values_reanimated_for_a_turn`].
    pub(super) fn values_reads_end_step_itself(
        api: &str,
        p: &Params,
        target: Option<&str>,
    ) -> bool {
        api == "Pump"
            && p.peek("AtEOT") == Some("Sacrifice")
            && p.peek("Defined") == Some("Targeted")
            && target.is_some_and(|t| t.starts_with("TargetSpec::CardInGraveyard("))
    }

    /// "It gains haste. Sacrifice it at the beginning of the next end step",
    /// about a card this line has just put onto the battlefield. The delayed
    /// trigger follows one object, so a line with several targets is refused;
    /// and haste printed without an end lasts (CR 611.2a).
    fn values_reanimated_for_a_turn(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here || !flags.single_target {
            return self.deny("several creatures sacrificed at the next end step".to_string());
        }
        p.take("AtEOT");
        let lasts = !p.has("Duration") && self.values_gain_without_end(p.peek("KW")?)?;
        let mut effects = self.effect_of_rules("Pump", p, target, flags)?;
        if lasts {
            for effect in &mut effects {
                *effect = effect.replace("Duration::UntilEndOfTurn", "Duration::Indefinitely");
            }
        }
        effects.push(format!(
            "Effect::AtNextEndStep {{ effects: &[{SACRIFICE_IT}] }}"
        ));
        Some(effects)
    }

    /// Whether the sentence that gives the first of these keywords names no
    /// end; `None` where no sentence gives it, or two disagree.
    fn values_gain_without_end(&self, keywords: &str) -> Option<bool> {
        let keyword = keywords.split(" & ").next()?.trim().to_ascii_lowercase();
        let oracle = self.oracle.to_ascii_lowercase();
        let mut ends = oracle
            .split(['.', '\n'])
            .filter(|sentence| sentence.contains("gain") && sentence.contains(&keyword))
            .map(|sentence| !sentence.contains("until end of turn"));
        let first = ends.next()?;
        ends.all(|lasts| lasts == first).then_some(first)
    }

    /// What a delayed trigger's "sacrifice" of the object it is about says:
    /// the script writes both sentences alike, the card does not.
    pub(super) fn values_delayed_sacrifice(&self) -> &'static str {
        if self
            .oracle
            .to_ascii_lowercase()
            .contains("controller sacrifices")
        {
            "Effect::SacrificeEvent"
        } else {
            SACRIFICE_IT
        }
    }

    /// Parley's "creatures you control get +1/+1 until end of turn for each
    /// nonland card revealed this way". The set is fixed as it resolves
    /// (CR 611.2c), and so is the number.
    pub(super) fn values_parley_pump(&mut self, p: &mut Params, who: &str) -> Option<String> {
        let valid = p.take("ValidCards")?;
        let mut stat = |key: &str| {
            let raw = p.take(key)?;
            self.parley_valid_amount(raw.strip_prefix('+')?, who)
        };
        let (power, toughness) = (stat("NumAtt")?, stat("NumDef")?);
        if !p.exhausted() || names_the_resolution(&valid) {
            return None;
        }
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("PUMP", &expr);
        Some(format!(
            "Effect::PumpFilter {{ filter: &{filter}, controlled_by: None, power: {power}, toughness: {toughness}, keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }}"
        ))
    }

    /// "If you control an artifact and an enchantment, …": the second half of
    /// the condition, around whatever the line says under the first.
    fn values_second_condition(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let valid = p.take("ConditionPresent2")?;
        if p.entries
            .iter()
            .any(|(key, _)| key.starts_with("Condition") && key.ends_with('2'))
            || !p.has("ConditionPresent")
            || p.has("ConditionDefined")
            || names_the_resolution(&valid)
        {
            return self.deny("a second condition of its own kind".to_string());
        }
        let expr = self.filter_expr(valid.trim())?;
        let filter = self.body.filter_static("COND", &expr);
        let effects = self.effect_of_inner(api, p, target, flags)?;
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::BattlefieldCount(&{filter}, 1), then: &[{}], otherwise: &[] }}",
            effects.join(", ")
        )])
    }

    /// "Target creature gets +2/-2 or -2/+2": you choose as the ability
    /// resolves (CR 608.2d), and every branch speaks of the one target the
    /// line already has.
    pub(super) fn values_choose_about_target(
        &mut self,
        mut p: Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let target = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
        if !matches!(p.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let names = p.take("Choices")?;
        p.take("AILogic");
        if !p.exhausted() {
            return None;
        }
        let mut choices = Vec::new();
        for name in names.split(',').map(str::trim) {
            let body = self.svars.get(name)?.clone();
            // A branch that asks for a word of its own has its own reader,
            // which holds the branches to one common ending.
            if body.starts_with("DB$ ChangeText") {
                return None;
            }
            let mut branch = super::Chain {
                target: Some(target.to_string()),
                ..super::Chain::default()
            };
            self.chain(&body, &mut branch)?;
            if branch.target.as_deref() != Some(target) || branch.second_target.is_some() {
                return None;
            }
            choices.push(match branch.effects.as_slice() {
                [] => return None,
                [only] => only.clone(),
                many => format!("Effect::Sequence(&[{}])", many.join(", ")),
            });
        }
        (choices.len() > 1).then(|| {
            vec![format!(
                "Effect::ChooseOne {{ choices: &[{}] }}",
                choices.join(", ")
            )]
        })
    }

    /// Radiance (an ability word, CR 207.2c): the line's effect on its target
    /// "and each other creature that shares a color with it". The set is the
    /// target itself and everything of its kind that shares a colour with it,
    /// so a colourless target stands alone (CR 105.2c).
    fn values_radiance(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let named = matches!(p.peek("Defined"), Some("Targeted" | "ParentTarget"));
        if p.take("Radiance").as_deref() != Some("True")
            || !flags.single_target
            || flags.targets_here == named
        {
            return self.deny("`Radiance$` away from one target".to_string());
        }
        if named {
            p.take("Defined");
        }
        let kind = target?
            .strip_prefix("TargetSpec::Object(&")?
            .strip_suffix(')')?;
        if !matches!(kind, "Filter::CREATURE" | "Filter::ENCHANTMENT") {
            return self.deny(format!("`Radiance$` on `{kind}`"));
        }
        let filter = self.body.filter_static(
            "RADIANCE",
            &format!(
                "Filter::And(&[{kind}, Filter::Or(&[Filter::Reference, Filter::SharesAColorWith(&Filter::Reference)])])"
            ),
        );
        let duration = "Duration::UntilEndOfTurn";
        Some(match api {
            "DealDamage" if kind == "Filter::CREATURE" => {
                let n = self.amount_or_count_ext(&p.take("NumDmg")?)?;
                vec![format!(
                    "Effect::DealDamageEach {{ amount: {n}, filter: &{filter} }}"
                )]
            }
            "Destroy" => vec![format!("Effect::destroy_all(&{filter})")],
            "Untap" => vec![format!("Effect::UntapAll {{ filter: &{filter} }}")],
            "Pump" => {
                let power = self.pump_all_side(p.take("NumAtt").as_deref().unwrap_or("0"))?;
                let toughness = self.pump_all_side(p.take("NumDef").as_deref().unwrap_or("0"))?;
                let (keywords, rules) = match p.take("KW") {
                    None => ("KeywordSet::EMPTY".to_string(), Vec::new()),
                    Some(kw) => self.pump_kw_and_prevent(&kw, false)?,
                };
                p.take("IsCurse");
                let mut out = Vec::new();
                if power != "Amount::Fixed(0)"
                    || toughness != "Amount::Fixed(0)"
                    || keywords != "KeywordSet::EMPTY"
                {
                    out.push(format!(
                        "Effect::PumpFilter {{ filter: &{filter}, controlled_by: None, power: {power}, toughness: {toughness}, keywords: {keywords}, duration: {duration} }}"
                    ));
                }
                out.extend(
                    rules
                        .iter()
                        .map(|rule| format!("Effect::continuous(&{filter}, {rule}, {duration})")),
                );
                if out.is_empty() {
                    return None;
                }
                out
            }
            _ => return self.deny(format!("`Radiance$` on `{api}`")),
        })
    }

    /// "Target creature and all other creatures with the same name as that
    /// creature": one effect on one set, the target among it, so the damage
    /// is one event and the set is fixed once (CR 611.2c).
    fn values_same_name(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        p.take(SAME_NAME);
        if !flags.targets_here
            || !flags.single_target
            || target != Some("TargetSpec::Object(&Filter::CREATURE)")
        {
            return self.deny("a same-name set around another target".to_string());
        }
        let filter = self.body.filter_static(
            "SAME_NAME",
            "Filter::And(&[Filter::CREATURE, Filter::Or(&[Filter::IsRemembered, Filter::SharesNameWithRemembered])])",
        );
        let effect = match api {
            "DealDamage" => {
                let n = self.amount_or_count_ext(&p.take("NumDmg")?)?;
                format!("Effect::DealDamageEach {{ amount: {n}, filter: &{filter} }}")
            }
            "Pump" => {
                let power = self.pump_all_side(p.take("NumAtt").as_deref().unwrap_or("0"))?;
                let toughness = self.pump_all_side(p.take("NumDef").as_deref().unwrap_or("0"))?;
                p.take("IsCurse");
                format!(
                    "Effect::PumpFilter {{ filter: &{filter}, controlled_by: None, power: {power}, toughness: {toughness}, keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }}"
                )
            }
            _ => return None,
        };
        Some(vec![format!(
            "Effect::RememberTargetsThen {{ then: &[{effect}] }}"
        )])
    }

    /// "Creatures you control gain first strike until end of turn if a
    /// creature you control has first strike. The same is true for flying, …"
    /// — one check and one grant per keyword. No grant changes what a later
    /// check looks for, so asking them in turn is asking them together.
    fn values_shared_keywords(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here || target.is_some() || self.on_a_spell {
            return self.deny("`SharedKeywordsZone$` beside a target".to_string());
        }
        let (zone, holder) = match (
            p.take("SharedKeywordsZone").as_deref(),
            p.take("SharedRestrictions").as_deref(),
        ) {
            (Some("Battlefield"), Some("Creature.YouCtrl")) => {
                ("ZoneSel::Battlefield", "Filter::YOUR_CREATURE")
            }
            (Some("Graveyard"), Some("Creature.YouCtrl")) => {
                ("ZoneSel::GraveyardYou", "Filter::CREATURE")
            }
            _ => return self.deny("`SharedKeywordsZone$` of another set".to_string()),
        };
        let gains = match (api, p.take("Defined").as_deref(), p.take("ValidCards")) {
            ("Pump", Some("Self"), None) => "Filter::This".to_string(),
            ("PumpAll", None, Some(valid)) => self.filter_expr(&valid)?,
            _ => return self.deny(format!("`SharedKeywordsZone$` on `{api}`")),
        };
        let gains = self.body.filter_static("PUMP_ALL", &gains);
        let mut out = Vec::new();
        for word in p.take("KW")?.split('&').map(str::trim) {
            let Some(keyword) = super::keyword_const(word) else {
                return self.deny(format!("`SharedKeywordsZone$` of `{word}`"));
            };
            let has = self.body.filter_static(
                "SHARED",
                &format!("Filter::And(&[{holder}, Filter::HasKeyword({keyword})])"),
            );
            out.push(format!(
                "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::CountOf {{ filter: &{has}, zone: {zone} }}, 1), \
                 then: &[Effect::PumpFilter {{ filter: &{gains}, controlled_by: None, power: Amount::Fixed(0), toughness: Amount::Fixed(0), \
                 keywords: {keyword}, duration: Duration::UntilEndOfTurn }}], otherwise: &[] }}"
            ));
        }
        Some(out)
    }

    /// "Put your choice of a flying counter or a lifelink counter on it"
    /// (CR 608.2d): one kind, chosen as this resolves.
    fn values_counter_of_choice(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let list = p.take("CounterType")?;
        if !list.contains(',') {
            return None;
        }
        let kinds = list
            .split(',')
            .map(|kind| super::counter_kind(kind.trim()))
            .collect::<Option<Vec<_>>>()?;
        let amount = match p.take("CounterNum") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(&raw)?,
        };
        let on = match p.take("Defined").as_deref() {
            None if flags.targets_here && flags.single_target => target?.to_string(),
            None | Some("Self") if target.is_none() && !self.on_a_spell => {
                "TargetSpec::ThisObject".to_string()
            }
            _ => return None,
        };
        Some(vec![format!(
            "Effect::PutCounterChoice {{ target: {on}, choices: &[{}], amount: {amount} }}",
            kinds.join(", ")
        )])
    }

    /// The price of an "unless" line: what the older rules read, and what this
    /// module adds where they refuse. Only [`Self::unless`] may ask here: the
    /// marks are no `CostPart`, and only [`Self::unless_wrap`] spells them out.
    /// Several permanents, and several cards of your own hand, keep the words
    /// of this module; [`Price::Together`] takes every other price of several
    /// like things.
    pub(super) fn values_price_of_unless(&mut self, raw: &str, payer: &str) -> Option<Price> {
        let before = self.unclaimed.borrow().clone();
        if let Some(price) = self.unless_price(raw) {
            if matches!(price, Price::Together(_))
                && let Some(part) = self.values_unless_price(raw)
                && (part.starts_with(UNLESS_SACRIFICE) || payer == "PlayerRel::You")
            {
                return Some(Price::Part(part));
            }
            return Some(price);
        }
        let refused = self.unclaimed.replace(before);
        if let Some(part) = self.values_unless_price(raw) {
            return Some(Price::Part(part));
        }
        self.unclaimed.replace(refused);
        None
    }

    /// An "unless" price of several like things, or one only an instruction
    /// can say: `Sac<2/Land>`, `Discard<2/Card>`, `Discard<1/Random>` and
    /// `SubCounter<2/OIL>`. [`Self::values_unless_wrap`] spells it out.
    fn values_unless_price(&mut self, raw: &str) -> Option<String> {
        let (word, inner) = raw.strip_suffix('>')?.split_once('<')?;
        let mut words = inner.split('/').map(str::trim);
        let n: u8 = words.next()?.parse().ok().filter(|&n| n > 0)?;
        let what = words.next()?;
        Some(match (word, what) {
            ("Sac", valid) if n > 1 => {
                let expr = self.filter_expr(valid)?;
                let filter = self.body.filter_static("COST", &expr);
                format!("{UNLESS_SACRIFICE}{n}:&{filter}")
            }
            ("Discard", "Card") if n > 1 => format!(
                "{UNLESS_HAND}{n}:Effect::DiscardForPlayers {{ who: PlayerRel::You, count: {n} }}"
            ),
            ("Discard", "Random") => format!(
                "{UNLESS_HAND}{n}:Effect::DiscardRandom {{ who: PlayerRel::You, count: Amount::Fixed({n}) }}"
            ),
            ("SubCounter", kind) if inner.matches('/').count() == 1 && !self.on_a_spell => {
                let kind = super::counter_kind(kind)?;
                format!(
                    "{UNLESS_COUNTERS}{kind}, {n}:Effect::RemoveCounterSelf {{ kind: {kind}, n: {n} }}"
                )
            }
            _ => return None,
        })
    }

    /// The question behind a price of [`Self::values_unless_price`]. What
    /// cannot be paid in full is not offered (CR 118.3).
    pub(super) fn values_unless_wrap(
        &self,
        part: &str,
        payer: &str,
        switched: bool,
        one: &str,
    ) -> Option<String> {
        if let Some(rest) = part.strip_prefix(UNLESS_SACRIFICE) {
            let (n, filter) = rest.split_once(':')?;
            let effect = if switched {
                "PlayerMaySacrificeNThen"
            } else {
                "PlayerMaySacrificeNOr"
            };
            return Some(format!(
                "Effect::{effect} {{ player: {payer}, filter: {filter}, count: {n}, effect: &{one} }}"
            ));
        }
        let (condition, pay) = if let Some(rest) = part.strip_prefix(UNLESS_HAND) {
            let (n, pay) = rest.split_once(':')?;
            (
                format!("Condition::AmountAtLeast(Amount::HandSize(PlayerRel::You), {n})"),
                pay,
            )
        } else {
            let (counters, pay) = part.strip_prefix(UNLESS_COUNTERS)?.split_once(":Effect")?;
            (
                format!("Condition::CountersOnSelf({counters})"),
                part.get(part.len() - pay.len() - "Effect".len()..)?,
            )
        };
        if payer != "PlayerRel::You" {
            return self.deny("an unless-cost of several things paid by another".to_string());
        }
        Some(if switched {
            format!(
                "Effect::IfCondition {{ condition: {condition}, then: &[Effect::MayDo {{ effects: &[{pay}, {one}] }}], otherwise: &[] }}"
            )
        } else {
            format!(
                "Effect::IfCondition {{ condition: {condition}, then: &[Effect::ChooseOne {{ choices: &[{pay}, {one}] }}], otherwise: &[{one}] }}"
            )
        })
    }

    /// "You may draw two cards. If you do, …" on a trigger: `Cost$
    /// Draw<2/You>`, an instruction and no cost at all.
    pub(super) fn values_trigger_price(&mut self, cost: &str, rest: &str) -> Option<String> {
        // "Draw a card. If you do, discard a card" has a reader of its own.
        let rest = rest.trim_start();
        if rest.starts_with("AB$ ImmediateTrigger") || rest.starts_with("AB$ Discard") {
            return None;
        }
        // The number is read where the ability resolves, as the rest of it is.
        let resolving = std::mem::replace(&mut self.in_chain_resolution, true);
        let draw = self.draw_cost_effect(cost);
        self.in_chain_resolution = resolving;
        draw
    }

    /// The instruction of [`Self::values_trigger_price`] and what doing it
    /// brings. Nothing here targets, so counters counted are the source's
    /// own, which are remembered once it is gone (CR 608.2h).
    pub(super) fn values_instruction_then(done: &str, effects: &str) -> Option<String> {
        let subject = "Amount::TotalCountersOnSubject";
        // In a loop, or in an ability made for later, "it" is something else.
        if effects.contains(subject)
            && [
                "ForEach",
                "RepeatEach",
                "ReflexiveTrigger",
                "Delayed",
                "targets: Some(",
            ]
            .iter()
            .any(|other| effects.contains(other))
        {
            return None;
        }
        Some(
            format!("Effect::MayDo {{ effects: &[{done}, {effects}] }}")
                .replace(subject, "Amount::TotalCountersOnSource"),
        )
    }

    /// Amounts the older readers do not know. `base` is the count with its
    /// arithmetic already taken off.
    pub(super) fn values_amount(&mut self, base: &str) -> Option<String> {
        if let Some((on, off)) = base
            .strip_prefix("Count$Night.")
            .and_then(|rest| rest.split_once('.'))
        {
            return Self::values_either("Condition::IsNight", on, off);
        }
        if let Some((on, off)) = base
            .strip_prefix("Count$FatefulHour.")
            .and_then(|rest| rest.split_once('.'))
        {
            return Self::values_either("Condition::LifeAtMost(5)", on, off);
        }
        let own_etb = self.is_etb_self_trigger && !self.in_delayed;
        let own_cast = self.trigger_is_self
            && self.trigger_mode.as_deref() == Some("SpellCast")
            && !self.in_delayed;
        let own_death = self.values_own_death();
        Some(
            match base {
                "Count$ValidGraveyard Card.YouOwn$CardTypes" => {
                    "Amount::DistinctCardTypesInZone { zone: ZoneSel::GraveyardYou, filter: &Filter::Any }"
                }
                "Count$CastTotalManaSpent" if own_cast => "Amount::ManaSpentToCast",
                "Count$CastTotalManaSpent Treasure" if self.on_a_spell || own_etb => {
                    "Amount::TreasureManaSpent"
                }
                "Count$Converge" if self.on_a_spell || own_etb => {
                    "Amount::ColorsOfManaSpentToCast"
                }
                "TriggeredCard$CardCounters.ALL" if own_death => "Amount::TotalCountersOnSource",
                "Count$BloodthirstAmount" => "Amount::DamageDealtToOpponentsThisTurn",
                "Count$TotalOppPoisonCounters" => {
                    "Amount::PlayerCounters { player: PlayerRel::EachOpponent, kind: CounterKind::Poison }"
                }
                "PlayerCountPlayers$Counters.RAD" => {
                    "Amount::PlayerCounters { player: PlayerRel::EachPlayer, kind: CounterKind::Rad }"
                }
                "PlayerCountRemembered$Counters.Poison" if self.in_repeat_player => {
                    "Amount::PlayerCounters { player: PlayerRel::EventPlayer, kind: CounterKind::Poison }"
                }
                _ => return None,
            }
            .to_string(),
        )
    }

    /// Amounts other readers know in places of their own, so these are asked
    /// after all of them.
    pub(super) fn values_amount_last(&self, def: &str) -> Option<String> {
        if !self.in_chain_resolution {
            return None;
        }
        Some(
            match def {
                "Remembered$GreatestCardManaCost" if self.values_revealed => {
                    "Amount::ThisWay(ThisWay::GreatestRevealedManaValue)"
                }
                "Count$CardCounters.ALL" if !self.on_a_spell && !self.in_granted_trigger => {
                    "Amount::TotalCountersOnSource"
                }
                "Count$ThisTurnEntered_Battlefield_Card.tokenCreated+YouOwn" => {
                    "Amount::TokensCreatedThisTurn { filter: &Filter::Any, creator: PlayerRel::You }"
                }
                _ => return None,
            }
            .to_string(),
        )
    }

    fn values_either(condition: &str, on: &str, off: &str) -> Option<String> {
        let (on, off) = (on.parse::<u32>().ok()?, off.parse::<u32>().ok()?);
        Some(format!(
            "Amount::IfCondition {{ condition: &{condition}, then: &Amount::Fixed({on}), otherwise: &Amount::Fixed({off}) }}"
        ))
    }
}

/// Whether an effect leaves tokens behind that a later sentence about "those
/// tokens" would take for its own.
pub(super) fn makes_tokens(effect: &str) -> bool {
    ["Token", "Investigate", "Incubate", "Amass", "Populate"]
        .iter()
        .any(|word| effect.contains(word))
}

/// Whether a filter names what only the resolution knows: its target, what it
/// remembered, what set it off. An effect that looks at the board without the
/// resolution would find nothing there and say so to nobody.
fn names_the_resolution(valid: &str) -> bool {
    [
        "argeted",
        "emembered",
        "mprinted",
        "riggered",
        "hosenCard",
        "hosenCtrl",
        "hosenPlayer",
    ]
    .iter()
    .any(|word| valid.contains(word))
}

/// Whether every noun of a filter is one that damage can be dealt to: the
/// sweeping effects pass over anything else in silence.
fn can_be_dealt_damage(valid: &str) -> bool {
    valid.split(',').all(|branch| {
        let noun = branch.trim().split('.').next().unwrap_or_default();
        matches!(noun, "Creature" | "Planeswalker")
    })
}

/// A line that remembers its own target (`RememberTargets$`,
/// `RememberPumped$`) and names it `Remembered` further down says "that
/// creature" in two ways. This writes the script with one of them, so the
/// readers of `Targeted` can take it; only a script the readers refused is
/// asked, and only where nothing else is remembered and nothing after the
/// line targets again.
fn with_targets_named(script: &CardScript) -> Option<CardScript> {
    let flag = |body: &str| {
        ["RememberTargets$ True", "RememberPumped$ True"]
            .into_iter()
            .find(|flag| body.split(" | ").any(|part| part.trim() == *flag))
    };
    let bodies = || {
        let rules = script.rules.iter().map(|(_, body)| body);
        rules.chain(script.svars.values())
    };
    let mut lines = bodies().filter(|body| flag(body).is_some());
    let line = lines.next()?;
    if lines.next().is_some() {
        return None;
    }
    let mut after = Vec::new();
    let mut next = sub_ability(line);
    while let Some(name) = next {
        let body = script.svars.get(name)?;
        if after.contains(&name) || body.contains("ValidTgts$") {
            return None;
        }
        after.push(name);
        next = sub_ability(body);
    }
    let mut out = script.clone();
    let drop_flag = |body: &str| {
        body.split(" | ")
            .filter(|part| flag(part).is_none())
            .collect::<Vec<_>>()
            .join(" | ")
    };
    for (_, body) in &mut out.rules {
        if flag(body).is_some() {
            *body = drop_flag(body);
        } else if body.contains("emembered") {
            return None;
        }
    }
    // The statics an effect grants speak of what that effect remembers.
    let granted: Vec<&str> = after
        .iter()
        .filter_map(|name| script.svars.get(*name))
        .flat_map(|body| body.split(" | "))
        .filter_map(|part| part.trim().strip_prefix("StaticAbilities$ "))
        .flat_map(|names| names.split(','))
        .map(str::trim)
        .collect();
    let mut named = false;
    for (name, body) in &mut out.svars {
        if flag(body).is_some() {
            *body = drop_flag(body);
        }
        if !body.contains("emembered") || granted.contains(&name.as_str()) {
            continue;
        }
        if let Some(stat) = body.strip_prefix("Remembered$") {
            *body = format!("Targeted${stat}");
            named = true;
            continue;
        }
        if !after.contains(&name.as_str()) {
            return None;
        }
        let parts: Option<Vec<String>> = body
            .split(" | ")
            .map(|part| {
                let (key, value) = part.split_once("$ ")?;
                if !value.contains("emembered") {
                    return Some(part.to_string());
                }
                let rest = value.strip_prefix("Remembered")?;
                (rest.is_empty() || rest.starts_with(".sameName")).then(|| {
                    named = true;
                    format!("{key}$ Targeted{rest}")
                })
            })
            .collect();
        *body = parts?.join(" | ");
    }
    named.then_some(out)
}

/// The script with the players its card prints, where it names fewer: a card
/// that says "a creature you don't control" and nowhere speaks of an
/// opponent also means a teammate's creature (CR 102.3), which a script that
/// says "an opponent controls" leaves out.
pub(super) fn as_printed(script: &CardScript) -> Option<CardScript> {
    const FEWER: &str = "OppCtrl";
    let print = script.oracle.to_ascii_lowercase().replace('\u{2019}', "'");
    if !print.contains("you don't control") || print.contains("opponent") {
        return None;
    }
    let mut out = script.clone();
    let mut found = false;
    let rules = out.rules.iter_mut().map(|(_, body)| body);
    for body in rules.chain(out.svars.values_mut()) {
        if body.contains(FEWER) {
            *body = body.replace(FEWER, "YouDontCtrl");
            found = true;
        }
    }
    found.then_some(out)
}

/// A script the readers refused, with what it says in two ways or on two
/// lines said once.
pub(super) fn said_once(script: &CardScript) -> Option<CardScript> {
    let mut said: Option<CardScript> = None;
    for form in [
        without_locked_words,
        without_unread_memory,
        without_counted_tokens,
        with_targets_named,
        with_first_target_bitten,
        with_same_name_set,
        with_destroyed_remembered,
        with_one_more_found,
        with_checks_named,
        with_bearer_named,
    ] {
        if let Some(next) = form(said.as_ref().unwrap_or(script)) {
            said = Some(next);
        }
    }
    said
}

/// `LockInText$ True` on an instruction: the colour words the script uses to
/// count are none the card prints, so an effect that changes words of a text
/// (CR 612) never reaches them.
fn without_locked_words(script: &CardScript) -> Option<CardScript> {
    const LOCK: &str = "LockInText$ True";
    let locked = |body: &str| {
        !body.trim_start().starts_with("Mode$") && body.split(" | ").any(|part| part.trim() == LOCK)
    };
    let mut out = script.clone();
    let mut found = false;
    let rules = out.rules.iter_mut().map(|(_, body)| body);
    for body in rules.chain(out.svars.values_mut()) {
        if locked(body) {
            let kept: Vec<&str> = body
                .split(" | ")
                .filter(|part| part.trim() != LOCK)
                .collect();
            *body = kept.join(" | ");
            found = true;
        }
    }
    found.then_some(out)
}

/// "Create two … tokens. When you do, …": the reference counts the tokens
/// the instruction asked for and divides by as many, so that what a
/// replacement effect adds triggers nothing more. That is one reflexive
/// trigger, which the reader makes of a plain "when you do". A script that
/// speaks of the tokens in any other place keeps its words.
fn without_counted_tokens(script: &CardScript) -> Option<CardScript> {
    const FLAG: &str = "RememberOriginalTokens$ True";
    let value = |body: &str, key: &str| {
        body.split(" | ")
            .find_map(|part| part.trim().strip_prefix(key).map(|v| v.trim().to_string()))
    };
    let without = |body: &str, start: &str| {
        body.split(" | ")
            .filter(|part| !part.trim().starts_with(start))
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let mut out = script.clone();
    let mut then = None;
    for body in out
        .rules
        .iter_mut()
        .map(|(_, body)| body)
        .chain(out.svars.values_mut())
    {
        if body.split(" | ").any(|part| part.trim() == FLAG) {
            let made = value(body, "TokenAmount$").unwrap_or_else(|| "1".to_string());
            let next = value(body, "SubAbility$")?;
            if then.replace((made, next)).is_some() {
                return None;
            }
            *body = without(body, FLAG);
        }
    }
    let (made, next) = then?;
    let reflexive = out.svars.get_mut(&next)?;
    let times = value(reflexive, "TriggerAmount$")?;
    let once = match times.strip_prefix("Remembered$Amount")? {
        "" => made == "1",
        rest => rest.strip_prefix("/DivideEvenlyDown.") == Some(made.as_str()),
    };
    if !once || !reflexive.starts_with("DB$ ImmediateTrigger") {
        return None;
    }
    *reflexive = without(reflexive, "TriggerAmount$");
    let asked = out
        .rules
        .iter()
        .map(|(_, body)| body)
        .chain(out.svars.values())
        .any(|body| {
            body.split(" | ")
                .any(|part| part.contains("emember") && !part.contains("Clear"))
        });
    (!asked).then_some(out)
}

/// An activated ability that remembers the tokens it made, or the card it
/// took into a hand, in a script that never says `Remembered`: what nobody
/// asks about is no part of the rules text. Any other flag stays refused; a
/// card exiled "with" a permanent is one that something still asks about.
fn without_unread_memory(script: &CardScript) -> Option<CardScript> {
    let flag = |body: &str| {
        let has = |key: &str| body.split(" | ").any(|part| part.trim().starts_with(key));
        if body.starts_with("AB$ Token ") && !has("AttachedTo$") {
            Some("RememberTokens$ True")
        } else if body.starts_with("AB$ Dig ") && !has("DestinationZone$") {
            Some("RememberChanged$ True")
        } else {
            None
        }
    };
    let mut out = script.clone();
    let mut found = false;
    for (_, body) in &mut out.rules {
        let Some(flag) = flag(body.trim()) else {
            continue;
        };
        let kept: Vec<&str> = body
            .split(" | ")
            .filter(|part| part.trim() != flag)
            .collect();
        let kept = kept.join(" | ");
        found |= kept != *body;
        *body = kept;
    }
    let mut bodies = out
        .rules
        .iter()
        .map(|(_, body)| body)
        .chain(out.svars.values());
    let asked = bodies.any(|body| {
        body.split(" | ")
            .any(|part| part.contains("emember") && !part.contains("Clear"))
    });
    (found && !asked).then_some(out)
}

/// "[Something about target A.] Target B deals damage equal to its power to
/// A" names the second target on a line of its own and A as what the first
/// line remembered. Written as one line with [`BITES_FIRST`].
fn with_first_target_bitten(script: &CardScript) -> Option<CardScript> {
    const FLAG: &str = "RememberTargets$ True";
    let has_flag = |body: &str| body.split(" | ").any(|part| part.trim() == FLAG);
    let bodies = || {
        let rules = script.rules.iter().map(|(_, body)| body);
        rules.chain(script.svars.values())
    };
    let mut lines = bodies().filter(|body| has_flag(body));
    let second = sub_ability(lines.next()?)?;
    if lines.next().is_some() {
        return None;
    }
    let (only, target) = Params::parse(script.svars.get(second)?)?;
    let bite = sub_ability(script.svars.get(second)?)?;
    let (deals, mut damage) = Params::parse(script.svars.get(bite)?)?;
    damage.drop_prose();
    let amount = damage.take("NumDmg")?;
    if only != "TargetOnly"
        || !target.has("ValidTgts")
        || deals != "DealDamage"
        || damage.take("Defined").as_deref() != Some("Remembered")
        || damage.take("DamageSource").as_deref() != Some("ParentTarget")
        || script.svars.get(amount.trim()).map(|def| def.trim()) != Some("ParentTargeted$CardPower")
    {
        return None;
    }
    if let Some(done) = damage.take("SubAbility") {
        let (cleanup, _) = Params::parse(script.svars.get(done.trim())?)?;
        if cleanup != "Cleanup" {
            return None;
        }
    }
    if !damage.exhausted() {
        return None;
    }
    let mut out = script.clone();
    let rules = out.rules.iter_mut().map(|(_, body)| body);
    for body in rules.chain(out.svars.values_mut()) {
        if has_flag(body) {
            let kept: Vec<&str> = body
                .split(" | ")
                .filter(|part| part.trim() != FLAG)
                .collect();
            *body = kept.join(" | ");
        }
    }
    let line = out.svars.get_mut(second)?;
    let kept: Vec<&str> = line
        .split(" | ")
        .filter(|part| part.trim().starts_with("ValidTgts"))
        .collect();
    *line = format!(
        "DB$ DealDamage | {} | {BITES_FIRST}$ True",
        kept.join(" | ")
    );
    Some(out)
}

/// "Whenever this Equipment becomes attached to a creature, … that creature
/// … another target creature": as the ability is put on the stack, that
/// creature is the one this is attached to, and once this is attached to
/// something else what lasts "for as long as this remains attached to it"
/// has ended before it began (CR 611.2b).
fn with_bearer_named(script: &CardScript) -> Option<CardScript> {
    const OTHER: &str = "!TriggeredTarget";
    let mut out = script.clone();
    let mut found = false;
    for (_, body) in script.rules.iter().filter(|(_, body)| {
        let has = |wanted: &str| body.split(" | ").any(|part| part.trim() == wanted);
        has("Mode$ Attached") && has("ValidSource$ Card.Self")
    }) {
        let name = body
            .split(" | ")
            .find_map(|part| part.trim().strip_prefix("Execute$"))?
            .trim();
        let then = out.svars.get_mut(name)?;
        if then.contains(OTHER) && then.contains("Duration$ UntilUnattached") {
            *then = then.replace(OTHER, "!EquippedBy");
            found = true;
        }
    }
    found.then_some(out)
}

/// "… deals 1 damage to target creature and each other creature with the same
/// name as that creature" stands on two lines, one for the target and one for
/// the others. Where both do the same, they are one line with [`SAME_NAME`].
fn with_same_name_set(script: &CardScript) -> Option<CardScript> {
    let merge = |body: &str| -> Option<String> {
        let (api, first) = Params::parse(body)?;
        if !body
            .split(" | ")
            .any(|part| part.trim() == "ValidTgts$ Creature")
        {
            return None;
        }
        let (all, mut second) = Params::parse(script.svars.get(sub_ability(body)?)?)?;
        let numbers: &[&str] = match (api.as_str(), all.as_str()) {
            ("Pump", "PumpAll") => &["NumAtt", "NumDef"],
            ("DealDamage", "DamageAll") => &["NumDmg"],
            _ => return None,
        };
        second.drop_prose();
        if !matches!(
            second.take("ValidCards").as_deref(),
            Some("Targeted.sameName+Other" | "Targeted.sameName+Other+Creature")
        ) || numbers
            .iter()
            .any(|key| second.take(key).as_deref() != first.peek(key))
            || (api == "Pump" && (first.has("KW") || first.has("Duration")))
        {
            return None;
        }
        second.take("ValidDescription");
        second.take("IsCurse");
        // Two lines of one damage event end in the line that deals it.
        let mapped = first.peek("DamageMap") == Some("True");
        let next = second.take("SubAbility").filter(|name| {
            !mapped || script.svars.get(name.trim()).map(|s| s.trim()) != Some("DB$ DamageResolve")
        });
        if !second.exhausted() || (mapped && next.is_some()) {
            return None;
        }
        let mut parts: Vec<String> = body
            .split(" | ")
            .filter(|part| {
                !part.trim().starts_with("SubAbility$") && part.trim() != "DamageMap$ True"
            })
            .map(str::to_string)
            .collect();
        parts.push(format!("{SAME_NAME}$ True"));
        parts.extend(next.map(|name| format!("SubAbility$ {name}")));
        Some(parts.join(" | "))
    };
    let mut out = script.clone();
    let mut merged = false;
    let rules = out.rules.iter_mut().map(|(_, body)| body);
    for body in rules.chain(out.svars.values_mut()) {
        if let Some(one) = merge(body) {
            *body = one;
            merged = true;
        }
    }
    merged.then_some(out)
}

/// The form [`said_once`] gives a script, where that is the form
/// [`super::transcode`] reads it in: the reports have to walk the same one.
pub(super) fn form_that_reads(
    script: &CardScript,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
) -> Option<CardScript> {
    let named = said_once(script)?;
    let reads = |script: &CardScript| walk_card(script, cats, tokens, &mut Straight).is_some();
    (!reads(script) && reads(&named)).then_some(named)
}

fn sub_ability(body: &str) -> Option<&str> {
    body.split(" | ")
        .find_map(|part| part.trim().strip_prefix("SubAbility$ "))
        .map(str::trim)
}

impl Tx<'_> {
    /// What a line that remembers its result did, as `ThisWay` counts it.
    pub(super) fn values_this_way(api: &str, p: &Params) -> Option<String> {
        Some(match api {
            "Draw" => "ThisWay::Drawn".to_string(),
            "DealDamage" => "ThisWay::DamageDealt".to_string(),
            "PutCounter" | "PutCounterAll" => format!(
                "ThisWay::CountersPut({})",
                super::counter_kind(p.peek("CounterType")?.trim())?
            ),
            _ => return None,
        })
    }

    /// Claims the parameter that makes such a line remember its result.
    pub(super) fn values_counted_flag(api: &str, p: &mut Params) -> Option<&'static str> {
        let (key, wanted): (&'static str, &[&str]) = match api {
            "Draw" => ("RememberDrawn", &["True", "AllReplaced"]),
            "PutCounter" | "PutCounterAll" if p.has("RememberPut") => ("RememberPut", &["True"]),
            "DealDamage" | "PutCounter" | "PutCounterAll" => ("RememberAmount", &["True"]),
            _ => return None,
        };
        wanted.contains(&p.take(key)?.as_str()).then_some(key)
    }

    /// Whether a later line counts what this one did ("that many", "the
    /// number of cards drawn this way"). The lines read before this rule
    /// existed keep their own.
    pub(super) fn values_counts_for_later(&self, api: &str, p: &Params, sub: Option<&str>) -> bool {
        let mut probe = p.clone();
        if Self::values_counted_flag(api, &mut probe).is_none() {
            return false;
        }
        let Some((next, line)) = sub
            .and_then(|name| self.svars.get(name.trim()))
            .and_then(|body| Params::parse(body))
        else {
            return false;
        };
        // "Discards that many" and "deals that much" after a draw remember
        // the cards themselves (`CaptureAffected`).
        if api == "Draw" && matches!(next.as_str(), "Discard" | "DealDamage") {
            return false;
        }
        !line.has("ConditionDefined") && self.values_reads_remembered(&line)
    }

    /// Whether a line's own value is a count of what is remembered.
    pub(super) fn values_reads_remembered(&self, line: &Params) -> bool {
        line.entries.iter().any(|(key, value)| {
            key != "SubAbility"
                && self.svars.get(value.trim()).is_some_and(|def| {
                    matches!(
                        def.trim(),
                        "Remembered$Amount" | "Count$RememberedSize" | "Count$RememberedNumber"
                    )
                })
        })
    }

    /// "Put a counter on it. When you do, …": what the first sentence did is
    /// what the trigger of the second waits for (CR 603.12).
    pub(super) fn values_claim_counted(&mut self, api: &str, p: &mut Params, sub: Option<&str>) {
        if !self.sub_is_api(sub, "ImmediateTrigger") {
            return;
        }
        let Some(line) = sub
            .and_then(|name| self.svars.get(name.trim()))
            .and_then(|body| Params::parse(body))
            .map(|(_, line)| line)
        else {
            return;
        };
        let waits = line.peek("ConditionDefined") == Some("Remembered")
            && line.peek("ConditionPresent") == Some("Card")
            || line.has("TriggerAmount") && api != "Draw";
        let mut probe = p.clone();
        let Some(counted) = Self::values_this_way(api, &probe) else {
            return;
        };
        if waits && api != "DealDamage" && Self::values_counted_flag(api, &mut probe).is_some() {
            *p = probe;
            self.values_counted = Some(counted);
        }
    }

    /// "Each player reveals the top card of their library …": what a later
    /// sentence asks of those cards is their greatest mana value.
    pub(super) fn values_each_reveals_chain(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut p = p.clone();
        // A count of what was remembered, not `ClearRemembered$`.
        let counts = |def: &&String| {
            def.match_indices("Remembered$")
                .any(|(at, _)| !def[..at].ends_with(|c: char| c.is_ascii_alphanumeric()))
        };
        let asked = self.svars.values().any(|def| counts(&def));
        let known = self
            .svars
            .values()
            .filter(counts)
            .all(|def| def.trim() == "Remembered$GreatestCardManaCost");
        if p.take("Defined").as_deref() != Some("Player")
            || p.take("RememberRevealed").as_deref() != Some("True")
            || !p.exhausted()
            || !asked
            || !known
        {
            return None;
        }
        let next = self.svars.get(sub?.trim())?.clone();
        chain.effects.push(
            "Effect::ForEachPlayer { players: PlayerRel::EachPlayer, effects: &[Effect::RevealTop { player: PlayerRel::EventPlayer, count: Amount::Fixed(1), filter: &Filter::Any, if_matches: &[], otherwise: &[] }] }"
                .to_string(),
        );
        let outer = std::mem::replace(&mut self.values_revealed, true);
        let read = self.chain(&next, chain);
        self.values_revealed = outer;
        read
    }

    /// "Deals 5 or more damage" (`DamageAmount$ GE5`). The amount belongs to
    /// the event, so it is asked as the ability triggers.
    pub(super) fn values_damage_amount_clause(p: &mut Params) -> Option<String> {
        let least = p
            .peek("DamageAmount")?
            .strip_prefix("GE")?
            .parse::<u32>()
            .ok()
            .filter(|n| *n >= 1)?;
        p.take("DamageAmount");
        Some(format!(
            "Condition::AmountAtLeast(Amount::EventAmount, {least})"
        ))
    }

    /// "Each player may draw up to that many cards", in turn order.
    pub(super) fn values_each_may_draw_up_to(players: &str, max: &str) -> String {
        format!(
            "Effect::ForEachPlayer {{ players: {players}, effects: &[Effect::ChooseNumberEx {{ chooser: PlayerRel::EventPlayer, min: Amount::Fixed(0), max: {max}, prompt: NumberChoiceKind::Choice, pay_cost: None, then: &[Effect::DrawCardsFor {{ amount: Amount::ResolutionChosenNumber, who: PlayerRel::EventPlayer }}] }}] }}"
        )
    }

    /// "Each player may draw up to two cards. For each card less than two a
    /// player draws this way, that player gains 2 life": counted by what was
    /// drawn, not by what was chosen.
    pub(super) fn values_life_for_fewer_drawn_chain(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut p = p.clone();
        p.take("Upto");
        p.take("RememberDrawn");
        let offered = p.take("NumCards")?.parse::<u32>().ok()?;
        let every = p.take("Defined")? == "Player" && p.exhausted();
        let (repeat, mut each) = Params::parse(self.svars.get(sub?.trim())?)?;
        each.drop_prose();
        let after = each.take("SubAbility");
        let body = each.take("RepeatSubAbility")?;
        let (api, mut gain) = Params::parse(self.svars.get(body.trim())?)?;
        gain.drop_prose();
        let amount = gain.take("LifeAmount")?;
        if !every
            || repeat != "RepeatEach"
            || each.take("RepeatPlayers")? != "Player"
            || !each.exhausted()
            || api != "GainLife"
            || gain.take("Defined")? != "Player.IsRemembered"
            || !gain.exhausted()
        {
            return None;
        }
        let fewer = |def: &str| {
            def.trim()
                .strip_prefix("Remembered$Valid Card.RememberedPlayerOwn/NMinus.")
                .and_then(|n| n.parse().ok())
                == Some(offered)
        };
        let def = self.svars.get(amount.trim())?.trim();
        let doubled = def
            .strip_prefix("SVar$")
            .and_then(|def| def.strip_suffix("/Twice"))
            .and_then(|var| self.svars.get(var))
            .is_some_and(|def| fewer(def));
        let factor = if doubled {
            2
        } else if fewer(def) {
            1
        } else {
            return None;
        };
        chain.effects.push(Self::values_each_may_draw_up_to(
            "PlayerRel::EachPlayer",
            &format!("Amount::Fixed({offered})"),
        ));
        chain.effects.push(format!(
            "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[Effect::GainLifeFor {{ amount: Amount::Times {{ base: &Amount::ConstantMinus {{ constant: {offered}, subtract: &Amount::ThisWayBy {{ what: ThisWay::Drawn, who: PlayerRel::EventPlayer }} }}, factor: {factor} }}, who: PlayerRel::EventPlayer }}] }}"
        ));
        self.chain_sub_ability(after, chain)
    }

    /// "Counter target spell. If a permanent spell is countered this way,
    /// exile it instead …. You may cast that card …": two lines for one
    /// counter, the second for the spells the sentence names.
    pub(super) fn values_counter_by_kind(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let mut plain = p.clone();
        plain.take("TargetType");
        let var = plain.take("ConditionCheckSVar")?;
        plain.take("ConditionSVarCompare");
        let valid = self
            .svars
            .get(var.trim())?
            .trim()
            .strip_prefix("Targeted$Valid ")?
            .to_string();
        let (api, mut other) = Params::parse(self.svars.get(sub.as_deref()?.trim())?)?;
        other.drop_prose();
        let mut after = other.take("SubAbility");
        if !plain.exhausted()
            || api != "Counter"
            || other.take("Defined").as_deref() != Some("Targeted")
            || other.take("ConditionCheckSVar").as_deref() != Some(var.as_str())
            || other.take("ConditionSVarCompare").as_deref() != Some("GE1")
        {
            return None;
        }
        let there = self.wave28_effects_counter_exile_play(&mut other, &mut after, target)?;
        let spell = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("COUNTERED", &spell);
        *p = plain;
        *sub = after;
        Some(vec![format!(
            "Effect::IfTargetMatchesElse {{ filter: &{filter}, then: &[{}], otherwise: &[Effect::CounterTargetSpell] }}",
            there.join(", ")
        )])
    }

    /// "Target creature you control becomes a copy of target card in exile":
    /// the second target is the permanent, the first is what it becomes.
    pub(super) fn values_second_becomes_first(
        clone_target: Option<&str>,
        defined: Option<&str>,
        first: Option<&str>,
        until_your_next_turn: bool,
    ) -> Option<String> {
        let one_object = first?.starts_with("TargetSpec::Object(")
            || first?.starts_with("TargetSpec::CardInExile(");
        (until_your_next_turn
            && one_object
            && clone_target == Some("ThisTargetedCard")
            && defined == Some("ParentTarget"))
        .then(|| {
            format!(
                "subject: TargetSlot::Second, original: {}, original_is_second_target: false",
                first.unwrap_or_default()
            )
        })
    }

    /// "Whenever this Equipment becomes attached to a creature", "whenever an
    /// Aura becomes attached to this".
    pub(super) fn values_attached_trigger(
        &mut self,
        p: &mut Params,
        zoned: bool,
    ) -> Option<String> {
        if !zoned || p.has("Static") || p.has("TargetRelativeToSource") {
            return self.deny("trigger mode `Attached`".to_string());
        }
        let mut one = |key: &str| match p.take(key).as_deref() {
            None => Some("Filter::Any".to_string()),
            Some("Card.Self") => Some("Filter::This".to_string()),
            Some(valid) => {
                let expr = self.filter_expr(valid)?;
                Some(self.body.filter_static("TRIGGER", &expr))
            }
        };
        let (what, to) = (one("ValidSource")?, one("ValidTarget")?);
        self.values_attached_to_this = to == "Filter::This";
        Some(format!(
            "Trigger::BecomesAttached {{ what: &{what}, to: &{to} }}"
        ))
    }

    /// The end of a copy that is not the end of a turn.
    pub(super) fn values_copy_tie(duration: &str) -> Option<&'static str> {
        Some(match duration {
            "UntilHostLeavesPlay" => "UntilSourceLeaves",
            "UntilUnattached" => "WhileSourceAttached",
            "UntilTargetedUntaps" => "WhileOriginalTapped",
            _ => return None,
        })
    }

    /// "Enchanted creature becomes a copy of that creature until this Aura
    /// leaves the battlefield", "[it] becomes a copy of that creature for as
    /// long as that creature remains tapped", "for as long as this remains
    /// attached to it, that creature becomes a copy of another target
    /// creature": who becomes one (`CloneTarget$`), of what (`Defined$`).
    pub(super) fn values_tied_copy(
        &mut self,
        tie: &str,
        (subject, original): (Option<&str>, Option<&str>),
        target: Option<&str>,
        targets_here: bool,
        (mods, optional): (&str, bool),
    ) -> Option<Vec<String>> {
        let original = match original {
            None if targets_here => target?,
            Some("Targeted" | "ParentTarget") if !targets_here => target?,
            _ => return None,
        };
        let subject = match subject {
            None | Some("Self") if !self.on_a_spell => "This",
            Some("Enchanted" | "Equipped") if !self.on_a_spell => "Attached",
            Some(it) if self.is_event_object_defined(it) => "EventObject",
            _ => return None,
        };
        let fits = match tie {
            "WhileOriginalTapped" => original.starts_with("TargetSpec::Object("),
            "WhileSourceAttached" => subject != "This",
            _ => true,
        };
        if !fits {
            return None;
        }
        let copy = format!(
            "Effect::BecomeCopyWhile {{ subject: TargetSlot::{subject}, original: {original}, original_is_second_target: false, tie: CopyTie::{tie}, mods: &[{mods}] }}"
        );
        Some(vec![if optional {
            format!("Effect::MayDo {{ effects: &[{copy}] }}")
        } else {
            copy
        }])
    }

    /// Whether this is read inside "when this dies" or leaves, whose card's
    /// controller is "you".
    pub(super) fn values_own_death(&self) -> bool {
        self.trigger_is_self
            && self.trigger_mode.as_deref() == Some("ChangesZone")
            && !self.is_etb_self_trigger
            && !self.in_delayed
    }

    /// The part of a turn a `SkipPhase` line has a player skip once.
    pub(super) fn values_skipped_part(p: &mut Params) -> Option<&'static str> {
        let mut probe = p.clone();
        let part = match (
            probe.take("Step").as_deref(),
            probe.take("Phase").as_deref(),
            probe.take("Start").as_deref(),
            probe.take("Duration").as_deref(),
        ) {
            (Some("Untap"), None, None, None) => "UntapStep",
            (Some("Draw"), None, None, None) => "DrawStep",
            (
                None,
                Some("BeginCombat"),
                Some("FromNext"),
                Some("UntilTheEndOfTargetedNextTurn"),
            ) => "CombatPhasesOfNextTurn",
            (None, Some("BeginCombat"), None, Some("NextThisTurn")) => "CombatPhaseThisTurn",
            _ => return None,
        };
        if probe.has("NumPhases") {
            return None;
        }
        *p = probe;
        Some(part)
    }

    /// "Another black spell [you cast] this turn", said by the spell itself
    /// or by the permanent it became.
    pub(super) fn values_other_spells_cast(&mut self, valid: &str) -> Option<String> {
        if self.in_delayed || valid.contains(['$', '/', ',', ' ']) {
            return None;
        }
        let atoms: Vec<&str> = valid.trim().strip_prefix("Card.")?.split('+').collect();
        if !atoms.contains(&"!CastSaSource") {
            return None;
        }
        let caster = if atoms.contains(&"YouCtrl") {
            "PlayerRel::You"
        } else {
            "PlayerRel::EachPlayer"
        };
        let kinds: Vec<&str> = atoms
            .into_iter()
            .filter(|atom| !matches!(*atom, "!CastSaSource" | "YouCtrl"))
            .collect();
        let filter = match kinds.as_slice() {
            // Every other spell of yours is read where it is asked (a self
            // cast trigger, a spell, an enters ability).
            [] if caster == "PlayerRel::You" => return None,
            [] => "&Filter::Any".to_string(),
            ["White" | "Blue" | "Black" | "Red" | "Green"] => {
                let expr = self.filter_expr_in_zone(&format!("Card.{}", kinds[0]), true)?;
                format!("&{}", self.body.filter_static("SPELLS", &expr))
            }
            _ => return None,
        };
        Some(format!(
            "Amount::OtherSpellsCastThisTurn {{ filter: {filter}, caster: {caster} }}"
        ))
    }

    /// What follows damage about what was "dealt damage this way", inside the
    /// capture of it: "it gets +5/+0", "can't block", "attacks this turn if
    /// able", "can't be regenerated", "when it dies this turn", and for a
    /// player "if a player is dealt damage this way".
    pub(super) fn values_after_damage(&mut self, api: &str, p: &Params) -> Option<Vec<String>> {
        let mut p = p.clone();
        p.take("SubAbility");
        p.take("IsCurse");
        p.take("ForgetOnMoved");
        let each = |filter: &str, effect: &str| {
            Some(vec![format!(
                "Effect::ForEachRemembered {{ filter: &{filter}, effects: &[{effect}] }}"
            )])
        };
        let objects = |raw: Option<String>| match raw.as_deref() {
            Some("Remembered") => Some("Filter::Any"),
            Some("Remembered.Creature") => Some("Filter::CREATURE"),
            _ => None,
        };
        match api {
            "Pump" => {
                let filter = objects(p.take("Defined"))?;
                let side = |raw: Option<String>| raw.map_or(Some(0), |n| n.parse::<i32>().ok());
                let (power, toughness) = (side(p.take("NumAtt"))?, side(p.take("NumDef"))?);
                let keyword = p.take("KW");
                if !p.exhausted() {
                    return None;
                }
                match keyword.as_deref() {
                    None if (power, toughness) != (0, 0) => {
                        let amount = |n: i32| {
                            if n < 0 {
                                format!("Amount::Negated(&Amount::Fixed({}))", n.unsigned_abs())
                            } else {
                                format!("Amount::Fixed({n})")
                            }
                        };
                        each(
                            filter,
                            &format!(
                                "Effect::PumpEventObject {{ power: {}, toughness: {}, keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }}",
                                amount(power),
                                amount(toughness)
                            ),
                        )
                    }
                    Some("HIDDEN CARDNAME can't block.") if (power, toughness) == (0, 0) => each(
                        filter,
                        "Effect::AddTempModifier { target: TargetSpec::EventObject, modifier: Modifier::CantBlock(&Filter::Any), duration: Duration::UntilEndOfTurn }",
                    ),
                    _ => None,
                }
            }
            "Effect" => self.values_rule_after_damage(p),
            // "When a creature dealt damage this way dies this turn", for each
            // of them.
            "DelayedTrigger" => {
                let died = self.values_death_watch(p, "Remembered")?;
                each("Filter::CREATURE", &died)
            }
            "RepeatEach" => {
                if p.take("RepeatCards").as_deref() != Some("Card.IsRemembered")
                    || p.take("UseImprinted").as_deref() != Some("True")
                {
                    return None;
                }
                let body = self.svars.get(p.take("RepeatSubAbility")?.trim())?.clone();
                let (inner, mut watch) = Params::parse(&body)?;
                watch.drop_prose();
                if inner != "DelayedTrigger" || !p.exhausted() {
                    return None;
                }
                let died = self.values_death_watch(watch, "Imprinted")?;
                each("Filter::CREATURE", &died)
            }
            // "If a player is dealt damage this way": one target, so one.
            "Scry" | "Discard" => {
                if p.take("ConditionDefined").as_deref() != Some("Remembered")
                    || p.take("ConditionPresent").as_deref() != Some("Player")
                    || p.take("ConditionCompare").as_deref() != Some("GE1")
                    || !self.capture_scope.as_ref()?.single_object
                {
                    return None;
                }
                let theirs = p.peek("Defined") == Some("Player.IsRemembered");
                if theirs {
                    p.take("Defined");
                    p.entries.push(("Defined".into(), "Targeted".into()));
                } else if p.peek("Defined") != Some("You") {
                    return None;
                }
                let who = "TargetSpec::Player(PlayerRel::EventPlayer)";
                let effects = self.effect_of(api, &mut p, theirs.then_some(who), false, theirs)?;
                p.exhausted().then(|| {
                    vec![format!(
                        "Effect::ForEachPlayer {{ players: PlayerRel::RememberedPlayer, effects: &[{}] }}",
                        effects.join(", ")
                    )]
                })
            }
            _ => None,
        }
    }

    /// `Effect` lines of [`Self::values_after_damage`]: one rule about the
    /// remembered ones, for this turn or for good.
    fn values_rule_after_damage(&mut self, mut p: Params) -> Option<Vec<String>> {
        let about = p.take("RememberObjects")?;
        let duration = p.take("Duration");
        if let Some(name) = p.take("Triggers") {
            // "Whenever a creature you control dealt damage this way dies this
            // turn, …"
            let mut watch = self.svars.get(name.trim())?.clone();
            let valid = "ValidCard$ Creature.YouCtrl+IsRemembered";
            if about != "Remembered"
                || duration.is_some()
                || !p.exhausted()
                || !watch.contains(valid)
            {
                return None;
            }
            watch = watch.replace(valid, "ValidCard$ Card.IsTriggerRemembered");
            let (_, mut watch) = Params::parse(&format!("DB$ DelayedTrigger | {watch}"))?;
            watch.drop_prose();
            watch.entries.push(("ThisTurn".into(), "True".into()));
            watch
                .entries
                .push(("RememberObjects".into(), "Remembered".into()));
            let died = self.values_death_watch(watch, "Remembered")?;
            let yours = died.replacen(
                "&Trigger::Dies(&Filter::This)",
                "&Trigger::Dies(&Filter::And(&[Filter::This, Filter::ControlledByYou]))",
                1,
            );
            return (yours != died).then(|| {
                vec![format!(
                    "Effect::ForEachRemembered {{ filter: &Filter::CREATURE, effects: &[{yours}] }}"
                )]
            });
        }
        let rule = self.svars.get(p.take("StaticAbilities")?.trim())?.clone();
        if !p.exhausted() {
            return None;
        }
        let (_, mut rule) = Params::parse(&format!("DB$ Static | {rule}"))?;
        rule.drop_prose();
        let mode = rule.take("Mode")?;
        let creatures = match about.as_str() {
            "Remembered" => Some("Filter::Any"),
            "Remembered.Creature" => Some("Filter::CREATURE"),
            "Player.IsRemembered" => None,
            _ => return None,
        };
        let is = |raw: Option<String>, wanted: &str| raw.as_deref() == Some(wanted);
        let effect = match (mode.as_str(), creatures, duration.as_deref()) {
            ("MustAttack", Some(_), None) if is(rule.take("ValidCreature"), "Card.IsRemembered") => {
                "Effect::AddTempModifier { target: TargetSpec::EventObject, modifier: Modifier::AttacksEachCombat, duration: Duration::UntilEndOfTurn }".to_string()
            }
            ("CantRegenerate", Some(_), None) if is(rule.take("ValidCard"), "Card.IsRemembered") => {
                "Effect::CantBeRegeneratedThisTurn { target: TargetSpec::EventObject }".to_string()
            }
            ("CantGainLife", None, Some("Permanent"))
                if is(rule.take("ValidPlayer"), "Player.IsRemembered") =>
            {
                "Effect::continuous(&Filter::Any, Modifier::PlayersCantGainLife(PlayerRel::EventPlayer), Duration::Indefinitely)".to_string()
            }
            ("CantBeCast", None, None) if is(rule.take("Caster"), "Player.IsRemembered") => {
                let spells = self.filter_expr_in_zone(&rule.take("ValidCard")?, true)?;
                let filter = self.body.filter_static("SPELLS", &spells);
                format!(
                    "Effect::continuous(&Filter::Any, Modifier::PlayerCantCast {{ who: PlayerRel::EventPlayer, filter: &{filter} }}, Duration::UntilEndOfTurn)"
                )
            }
            _ => return None,
        };
        rule.exhausted().then(|| {
            vec![match creatures {
                Some(filter) => format!(
                    "Effect::ForEachRemembered {{ filter: &{filter}, effects: &[{effect}] }}"
                ),
                None => format!(
                    "Effect::ForEachPlayer {{ players: PlayerRel::RememberedPlayer, effects: &[{effect}] }}"
                ),
            }]
        })
    }

    /// "When it dies this turn, …", of the event's object.
    fn values_death_watch(&mut self, mut p: Params, of: &str) -> Option<String> {
        p.take("SubAbility");
        if p.peek("Mode") != Some("ChangesZone")
            || p.take("RememberObjects").as_deref() != Some(of)
            || p.peek("ValidCard") != Some("Card.IsTriggerRemembered")
            || p.peek("Origin") != Some("Battlefield")
            || p.peek("Destination") != Some("Graveyard")
            || p.peek("ThisTurn") != Some("True")
        {
            return None;
        }
        p.entries
            .push(("RememberObjects".into(), "Targeted".into()));
        let scope = self.capture_scope.take();
        let read = self.delayed_trigger(
            &mut p,
            Some("TargetSpec::Object(&Filter::CREATURE)"),
            false,
            &Chain::default(),
        );
        self.capture_scope = scope;
        let read = read?;
        let watched = "watch: TriggerRemember::FirstTarget";
        (read.matches("TriggerRemember::FirstTarget").count() == 1 && read.contains(watched))
            .then(|| read.replace(watched, "watch: TriggerRemember::EventObject"))
    }

    /// "You may exile a card from your hand. If you do, …" (`Cost$
    /// ExileFromHand<1/Card>` on a trigger or a chapter).
    pub(super) fn values_exile_from_hand_price(&mut self, cost: &str) -> Option<String> {
        let body = cost.strip_prefix("ExileFromHand<1/")?.strip_suffix('>')?;
        let valid = body.split('/').next()?;
        if valid == "CARDNAME" || valid.contains(' ') {
            return None;
        }
        let card = self.filter_expr_in_zone(valid, true)?;
        let filter = self.body.filter_static("PRICE", &card);
        Some(format!("ExileFromHand(&{filter})"))
    }

    /// "You may reveal the top card of your library. Draw a card if it's a(n)
    /// [quality] card. If you don't draw a card this way, …": the last
    /// sentence also holds when nothing was revealed.
    pub(super) fn values_reveal_to_draw_chain(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let is_true = |p: &mut Params, key: &str| p.take(key).as_deref() == Some("True");
        let mut p = p.clone();
        let revealed = is_true(&mut p, "RevealOptional")
            && is_true(&mut p, "RememberRevealed")
            && is_true(&mut p, "NoPeek")
            && p.exhausted();
        let (draws, mut draw) = Params::parse(self.svars.get(sub?.trim())?)?;
        draw.drop_prose();
        let last = draw.take("SubAbility")?;
        if !revealed
            || draws != "Draw"
            || draw.take("ConditionDefined").as_deref() != Some("Remembered")
            || !matches!(draw.take("ConditionCompare").as_deref(), None | Some("GE1"))
            || !is_true(&mut draw, "RememberDrawn")
        {
            return None;
        }
        let quality = draw.take("ConditionPresent")?;
        let (api, mut line) = Params::parse(self.svars.get(last.trim())?)?;
        line.drop_prose();
        let var = line.take("ConditionCheckSVar")?;
        // Of the remembered card, which was on top of the library, "in your
        // hand" is that it was drawn.
        if line.take("ConditionSVarCompare").as_deref() != Some("EQ0")
            || self.svars.get(var.trim()).map(|def| def.trim())
                != Some("Remembered$Valid Card.YouOwn+inZoneHand")
        {
            return None;
        }
        let after = line.take("SubAbility");
        let drawn = self.effect_of("Draw", &mut draw, None, false, false)?;
        let otherwise = self.effect_of(&api, &mut line, None, false, false)?;
        if !draw.exhausted() || !line.exhausted() {
            return None;
        }
        let card = self.filter_expr_in_zone(&quality, true)?;
        let filter = self.body.filter_static("REVEALED", &card);
        chain.effects.push(format!(
            "Effect::MayDo {{ effects: &[Effect::RevealTop {{ player: PlayerRel::You, count: Amount::Fixed(1), filter: &{filter}, if_matches: &[{}], otherwise: &[] }}] }}",
            drawn.join(", ")
        ));
        chain.effects.push(format!(
            "Effect::IfCondition {{ condition: Condition::Not(&Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Drawn), 1)), then: &[{}], otherwise: &[] }}",
            otherwise.join(", ")
        ));
        self.chain_sub_ability(after, chain)
    }

    /// "Target player investigates. Target creature gets +1/+0. Untap it.":
    /// a further sentence about the second target, an object where the first
    /// one is a player.
    pub(super) fn values_about_second_target(
        &mut self,
        api: &str,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !matches!(api, "Untap" | "Tap" | "Pump" | "PutCounter")
            || p.peek("Defined") != Some("ParentTarget")
            || !matches!(
                chain.target.as_deref(),
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
            || chain.second_target_range.is_some()
            || chain.second_target_up_to.is_some_and(|n| n > 1)
        {
            return None;
        }
        let second = chain.second_target.clone()?;
        if !second.starts_with("TargetSpec::Object(") {
            return None;
        }
        let inner = self.effect_of_inner(
            api,
            p,
            Some(&second),
            LineFlags {
                targets_here: false,
                targets_a_player: false,
                single_target: true,
                prior_target_used: true,
            },
        )?;
        Some(vec![format!(
            "Effect::WithSecondTarget(&[{}])",
            inner.join(", ")
        )])
    }

    /// The "when you do" of an `ImmediateTrigger` behind such a line: its
    /// `ReflexiveWhen`, and how many it asks for when that is more than one.
    pub(super) fn values_when_you_do(
        &mut self,
        p: &mut Params,
    ) -> Option<(String, Option<String>)> {
        let counted = self.values_counted.take()?;
        // The script counts one trigger for each counter that was put; the
        // printed sentence says "when you do" once.
        if let Some(raw) = p.take("TriggerAmount") {
            let count = raw.split("/DivideEvenlyDown.").next()?;
            if count != "Count$RememberedNumber" {
                return self.deny(format!("an `ImmediateTrigger` with `TriggerAmount$ {raw}`"));
            }
            return Some((format!("ReflexiveWhen::ThisWay({counted})"), None));
        }
        p.take("ConditionDefined");
        p.take("ConditionPresent");
        let least: u32 = match p.take("ConditionCompare") {
            None => 1,
            Some(raw) => raw.strip_prefix("GE")?.parse().ok()?,
        };
        let more = (least > 1)
            .then(|| format!("Condition::AmountAtLeast(Amount::ThisWay({counted}), {least})"));
        Some((format!("ReflexiveWhen::ThisWay({counted})"), more))
    }

    /// "When you do, if it has four or more quest counters on it, …": the
    /// trigger's own condition, which the script writes twice.
    pub(super) fn values_when_you_do_if(&mut self, p: &mut Params) -> Option<String> {
        let valid = p.take("ConditionPresent")?;
        if p.take("IsPresent").as_deref() != Some(valid.as_str()) || p.has("ConditionCompare") {
            return self.deny(format!(
                "`ConditionPresent$ {valid}` behind \"when you do\""
            ));
        }
        self.present_clause(&mut Params::default(), &valid)
    }
}

/// An overloaded spell with more than one instruction about its target: "each"
/// takes the place of "target" in all of them (CR 702.96a). `None` is a spell
/// of one instruction, or one that says something else besides.
pub(super) fn overload_of_several(ability: &str, mana: &str) -> Option<String> {
    let inner = ability.strip_prefix("spell!(&[")?.strip_suffix(')')?;
    let (effects, tail) =
        inner.split_once("], targets = Some(TargetReq::one(TargetSpec::Object(")?;
    let filter = tail.strip_suffix(")))")?;
    let several = Tx::split_top_level_items(effects);
    if several.len() < 2 || filter.contains(", ") {
        return None;
    }
    let each = several
        .iter()
        .map(|effect| {
            // "Can't be blocked" changes no characteristic, so it holds for
            // whatever fits when blockers are chosen (CR 611.2c), while a
            // keyword of `PumpFilter` stays with the creatures of now.
            if let Some(duration) = effect
                .strip_prefix("Effect::PumpTarget { power: Amount::Fixed(0), toughness: Amount::Fixed(0), keywords: KeywordSet::UNBLOCKABLE, duration: ")
                .and_then(|rest| rest.strip_suffix(" }"))
            {
                return Some(format!(
                    "Effect::continuous({filter}, Modifier::CantBeBlockedBy(&Filter::Any), {duration})"
                ));
            }
            if ["UNBLOCKABLE", "CANT_", "MUST_"].iter().any(|word| effect.contains(word)) {
                return None;
            }
            super::keywords::map_overload_effect(effect, filter)
        })
        .collect::<Option<Vec<_>>>()?
        .join(", ");
    Some(format!(
        "AbilityDef::ModalSpell {{ choose: ModeCount::ONE, modes: &[mode!(&[{effects}], targets = Some(TargetReq::one(TargetSpec::Object({filter})))), mode!(&[{each}], cost_override = Some(mana!(\"{mana}\")))] }}"
    ))
}

/// `Destroy` that remembers "as last known" what it destroyed remembers the
/// same objects as one that remembers them as destroyed. Not where the card
/// says "dies this way": a creature that was exiled instead was destroyed and
/// did not die (CR 700.4).
fn with_destroyed_remembered(script: &CardScript) -> Option<CardScript> {
    let print = script.oracle.to_ascii_lowercase();
    if ["dies this way", "die this way", "died this way"]
        .iter()
        .any(|died| print.contains(died))
    {
        return None;
    }
    let mut out = script.clone();
    let mut found = false;
    let rules = out.rules.iter_mut().map(|(_, body)| body);
    for body in rules.chain(out.svars.values_mut()) {
        let api = body.split(" | ").next().unwrap_or_default();
        if api.ends_with("$ Destroy") && body.contains("RememberLKI$ True") {
            *body = body.replace("RememberLKI$ True", "RememberDestroyed$ True");
            found = true;
        }
    }
    found.then_some(out)
}

/// "If a land was destroyed this way, … up to two basic land cards …
/// Otherwise, … a basic land card": the script finds "how many lands were
/// destroyed, plus one" of them. One object was destroyed at most, so that is
/// two sentences under a condition and its opposite.
fn with_one_more_found(script: &CardScript) -> Option<CardScript> {
    let one_destroyed = script
        .rules
        .iter()
        .map(|(_, body)| body)
        .chain(script.svars.values())
        .any(|body| {
            body.contains("$ Destroy |")
                && body.contains("RememberDestroyed$ True")
                && !body.contains("TargetMax$")
        });
    let (name, quality) = script.svars.iter().find_map(|(name, def)| {
        let valid = def.trim().strip_prefix("Remembered$Valid ")?;
        Some((name.clone(), valid.strip_suffix("/Plus.1")?.to_string()))
    })?;
    let number = format!("ChangeNum$ {name}");
    let says = |body: &str| body.split(" | ").any(|part| part.trim() == number);
    let mut lines = script.svars.iter().filter(|(_, body)| says(body));
    let (line, body) = lines.next()?;
    if !one_destroyed || lines.next().is_some() || body.contains("Condition") {
        return None;
    }
    let mut parts: Vec<&str> = body.split(" | ").collect();
    let after = parts
        .iter()
        .position(|part| part.trim().starts_with("SubAbility$"))
        .map(|at| parts.remove(at).to_string());
    parts.retain(|part| part.trim() != number);
    let rest = parts.join(" | ");
    let (count, otherwise) = (format!("{name}Destroyed"), format!("{line}Otherwise"));
    let mut out = script.clone();
    out.svars.insert(
        line.clone(),
        format!(
            "{rest} | ChangeNum$ 2 | ConditionCheckSVar$ {count} | ConditionSVarCompare$ GE1 | SubAbility$ {otherwise}"
        ),
    );
    let mut last =
        format!("{rest} | ChangeNum$ 1 | ConditionCheckSVar$ {count} | ConditionSVarCompare$ EQ0");
    if let Some(after) = after {
        last.push_str(" | ");
        last.push_str(&after);
    }
    out.svars.insert(otherwise, last);
    out.svars
        .insert(count, format!("Remembered$Valid {quality}"));
    Some(out)
}

impl Tx<'_> {
    /// A sentence about what this resolution destroyed that no count of it
    /// alone says: one per object for its controller, one about the others
    /// that died, or counters on a permanent chosen now.
    pub(super) fn values_after_destroying(
        &mut self,
        api: &str,
        sp: &mut Params,
        kind: RememberedThisWay,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if kind != RememberedThisWay::Destroyed {
            return None;
        }
        let mut line = sp.clone();
        let statics = self.body.statics.len();
        let before = self.unclaimed.borrow().clone();
        let effects = match api {
            "RepeatEach" => self.values_each_destroyed(&mut line),
            "PutCounter" if line.has("Choices") => {
                self.values_counters_for_the_destroyed(&mut line, kind)
            }
            _ if line.has("ConditionCheckSVar") => {
                self.values_if_another_died(api, &mut line, target)
            }
            _ => None,
        };
        if effects.is_some() && line.exhausted() {
            *sp = line;
            return effects;
        }
        self.body.statics.truncate(statics);
        self.unclaimed.replace(before);
        None
    }

    /// "Each player loses life equal to the number of creatures they controlled
    /// that were destroyed this way". A token destroyed this way counts, and
    /// each is its last controller's. "For each creature destroyed this way,
    /// its controller creates a … token" is [`Self::for_each_captured`]'s.
    fn values_each_destroyed(&mut self, line: &mut Params) -> Option<Vec<String>> {
        let is_true = |p: &mut Params, key: &str| p.take(key).as_deref() == Some("True");
        let inner = line.take("RepeatSubAbility")?;
        let (api, mut each) = Params::parse(self.svars.get(inner.trim())?)?;
        each.drop_prose();
        let number = each.take("LifeAmount")?;
        (line.take("RepeatPlayers").as_deref() == Some("Player")
            && api == "LoseLife"
            && each.take("Defined").as_deref() == Some("Player.IsRemembered")
            && self.svars.get(number.trim()).map(|def| def.trim())
                == Some("RememberedLKI$Valid Card.RememberedPlayerCtrl")
            && each.exhausted())
        .then(|| {
            vec![
                "Effect::LoseLife { amount: Amount::ThisWayBy { what: ThisWay::Destroyed(&Filter::Any), who: PlayerRel::Recipient }, target: PlayerRel::EachPlayer }"
                    .to_string(),
            ]
        })
    }

    /// "Choose a planeswalker you control. Put two loyalty counters on it for
    /// each planeswalker destroyed this way."
    fn values_counters_for_the_destroyed(
        &mut self,
        line: &mut Params,
        kind: RememberedThisWay,
    ) -> Option<Vec<String>> {
        let choices = line.take("Choices")?;
        let quality = choices.strip_suffix(".YouCtrl")?;
        line.take("ChoiceTitle");
        let counter = super::counter_kind(&line.take("CounterType")?)?;
        let (count, false) = self.remembered_this_way_amount(&line.take("CounterNum")?, kind)?
        else {
            return None;
        };
        let expr = self.filter_expr(quality)?;
        let filter = self.body.filter_static("CHOSEN_COUNTER", &expr);
        Some(vec![format!(
            "Effect::PutCountersOnChosenControlled {{ who: PlayerRel::You, filter: &{filter}, kind: {counter}, count: {count} }}"
        )])
    }

    /// "Destroy target creature. If another creature died this turn, …": one
    /// more died this turn than died of this.
    fn values_if_another_died(
        &mut self,
        api: &str,
        line: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let var = line.take("ConditionCheckSVar")?;
        let def = self.svars.get(var.trim())?.trim().to_string();
        let quality = def
            .strip_prefix("Count$ThisTurnEntered_Graveyard_from_Battlefield_")?
            .strip_suffix(".!IsRemembered")?;
        if quality.contains(['.', ',', '+'])
            || !matches!(
                line.take("ConditionSVarCompare").as_deref(),
                None | Some("GE1")
            )
        {
            return None;
        }
        let all = self.wave27a_count_expr(
            &format!("Count$ThisTurnEntered_Graveyard_from_Battlefield_{quality}"),
            0,
            false,
        )?;
        let expr = self.filter_expr(quality)?;
        let filter = self.body.filter_static("DIED", &expr);
        let then = self.effect_of_followup(api, line, target)?;
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::AmountCompare {{ left: &{all}, op: AmountCmp::AtLeast, right: &Amount::Plus {{ base: &Amount::ThisWay(ThisWay::Died(&{filter})), offset: 1 }} }}, then: &[{}], otherwise: &[] }}",
            then.join(", ")
        )])
    }
}

impl Tx<'_> {
    /// "Put a +1/+1 counter on each creature target player controls."
    fn values_counters_on_a_players(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if target != Some(CHOSEN_PLAYER) || !flags.single_target || p.has("ValidCards2") {
            return None;
        }
        let valid = p.take("ValidCards")?;
        if names_the_resolution(&valid) || valid.contains("Ctrl") {
            return None;
        }
        let kind = super::counter_kind(&p.take("CounterType")?)?;
        let n = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        p.take("IsCurse");
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static(
            "COUNTERS",
            &format!("Filter::And(&[{expr}, Filter::ControlledBy(PlayerRel::Chosen)])"),
        );
        Some(vec![format!(
            "Effect::AddCounterFilter {{ filter: &{filter}, kind: {kind}, amount: {n} }}"
        )])
    }

    /// "Each creature deals damage to itself equal to its power"; "each Dragon
    /// creature you control deals damage equal to its power to target player
    /// or planeswalker".
    fn values_each_deals(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        p.claim_label("ValidDescription", "ValidCards");
        p.claim_label("DamageDesc", "NumDmg");
        let valid = p.take("ValidCards")?;
        let power = p.take("NumDmg")?;
        if !self.resolves_to_card_power(&power) || names_the_resolution(&valid) {
            return None;
        }
        let to = match p.take("EachToItself").as_deref() {
            Some("True") if target.is_none() => "TargetSpec::EventObject",
            None if flags.targets_here && flags.single_target => target?,
            _ => return None,
        };
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("DAMAGERS", &expr);
        Some(vec![format!(
            "Effect::ForEachMatching {{ filter: &{filter}, effects: &[Effect::EventObjectDealsDamageEqualToPower {{ target: {to} }}] }}"
        )])
    }
}

impl Tx<'_> {
    /// "Exile target creature. At the beginning of the next end step, return
    /// that card to the battlefield under its owner's control with a +1/+1
    /// counter on it." The delayed ability is about the card in exile
    /// (CR 603.7c); a token has gone by then.
    pub(super) fn values_return_with_counters(
        exiled: &str,
        tapped: bool,
        counters: Option<&(String, String)>,
    ) -> Vec<String> {
        let back = Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::EventObject)",
            Some("ZoneRef::Exile"),
            false,
            true,
            tapped,
            None,
            counters,
            &[],
            "Duration::Indefinitely",
        );
        vec![
            format!("Effect::exile({exiled})"),
            format!(
                "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }}, condition: None, targets: None, remember: TriggerRemember::EachExiledThisWay, effects: &[{back}] }}"
            ),
        ]
    }
}

impl Tx<'_> {
    /// What a shield does with the damage it has just prevented (CR 615.5):
    /// "you gain life equal to the damage prevented this way", "for each 1
    /// damage prevented this way, put a +1/+1 counter on that creature".
    pub(super) fn values_prevented_then(
        &self,
        rider: &str,
        shield: &mut Params,
        to: &str,
    ) -> Option<String> {
        const PREVENTED: &str = "Amount::ThisWay(ThisWay::DamagePrevented)";
        let whom = shield.take("ShieldEffectTarget");
        let (api, mut then) = Params::parse(self.svars.get(rider.trim())?)?;
        then.drop_prose();
        if then.take("Defined").as_deref() != Some("ShieldEffectTarget") {
            return None;
        }
        let op = match (api.as_str(), whom.as_deref()) {
            ("GainLife", Some("You")) => (then.take("LifeAmount").as_deref()
                == Some("PreventedDamage"))
            .then(|| format!("Effect::GainLife {{ amount: {PREVENTED} }}"))?,
            ("PutCounter", Some("Targeted")) if to.starts_with("TargetSpec::Object(") => {
                let kind = super::counter_kind(then.take("CounterType")?.trim())?;
                (then.take("CounterNum").as_deref() == Some("PreventedDamage")).then(|| {
                    format!(
                        "Effect::AddCounterDamagedObject {{ kind: {kind}, amount: {PREVENTED} }}"
                    )
                })?
            }
            _ => return None,
        };
        then.exhausted().then_some(op)
    }
}

impl Tx<'_> {
    /// "Spend this mana only to cast an Equipment spell or activate an equip
    /// ability", "only to turn permanents face up": a restriction that names
    /// a kind of payment and not only a spell or a source.
    pub(super) fn values_only_payments(
        &self,
        valid: &str,
    ) -> Option<super::mana::SpendRestriction> {
        let mut kinds: Vec<&str> = Vec::new();
        let mut spells: Vec<String> = Vec::new();
        let mut creatures = false;
        let mut named = false;
        for alt in valid.split(',').map(str::trim) {
            let kind = match alt {
                "Spell.isCastFaceDown" => "PaymentKind::FaceDownSpell",
                "Spell.Disturb" => "PaymentKind::DisturbSpell",
                "Activated.Equip" => "PaymentKind::Ability(ActivatedAbilityKind::Equip)",
                "Activated.PowerUp" => "PaymentKind::Ability(ActivatedAbilityKind::PowerUp)",
                "Activated.ClassLevelUp" => {
                    "PaymentKind::Ability(ActivatedAbilityKind::ClassLevel)"
                }
                "Static.isTurnFaceUp" => "PaymentKind::TurningFaceUp",
                "Static.isTurnFaceUp+Creature" => {
                    creatures = true;
                    "PaymentKind::TurningFaceUp"
                }
                "Static.Unlock" => "PaymentKind::UnlockingDoor",
                "Static.Foretelling" => "PaymentKind::Foretelling",
                spell => {
                    let spell = spell
                        .strip_prefix("Spell.")
                        .filter(|rest| !rest.is_empty())?;
                    spells.push(super::mana::normalize_spend_valid(spell));
                    continue;
                }
            };
            named = true;
            kinds.push(kind);
        }
        // What is turned face up is the one thing here a filter says more of.
        let others = kinds.iter().any(|kind| {
            !matches!(
                *kind,
                "PaymentKind::TurningFaceUp"
                    | "PaymentKind::FaceDownSpell"
                    | "PaymentKind::DisturbSpell"
            )
        });
        if !named || (creatures && others) {
            return None;
        }
        let filter = if spells.is_empty() {
            "Filter::Any".to_string()
        } else {
            kinds.insert(0, "PaymentKind::MatchingSpell");
            self.parse_spend_side(false, &spells)?
        };
        Some((
            filter,
            Some(format!("ManaUse::Only(&[{}])", kinds.join(", ")).into()),
            creatures.then(|| "Filter::CREATURE".to_string()),
        ))
    }
}

/// A condition that spells its number out (`ConditionCheckSVar$
/// TriggeredSpellAbility$CardManaCostLKI`) says the same with a name for it,
/// which is how the readers of conditions look a number up.
fn with_checks_named(script: &CardScript) -> Option<CardScript> {
    let mut out = script.clone();
    let mut named: Vec<(String, String)> = Vec::new();
    let rules = out.rules.iter_mut().map(|(_, body)| body);
    for body in rules.chain(out.svars.values_mut()) {
        let parts: Vec<String> = body
            .split(" | ")
            .map(|part| {
                let Some((key, number)) = part.trim().split_once("$ ") else {
                    return part.to_string();
                };
                if !matches!(key, "ConditionCheckSVar" | "CheckSVar") || !number.contains('$') {
                    return part.to_string();
                }
                let number = number.trim();
                let at = named
                    .iter()
                    .position(|(_, known)| known == number)
                    .unwrap_or(named.len());
                if at == named.len() {
                    named.push((format!("CheckedNumber{at}"), number.to_string()));
                }
                format!("{key}$ {}", named[at].0)
            })
            .collect();
        *body = parts.join(" | ");
    }
    if named.is_empty() || named.iter().any(|(name, _)| out.svars.contains_key(name)) {
        return None;
    }
    out.svars.extend(named);
    Some(out)
}

impl Tx<'_> {
    /// "Choose target instant or sorcery spell that targets only a single
    /// permanent or player" (Radiate), "target spell or ability" that does.
    pub(super) fn values_spell_with_one_target(
        &mut self,
        valid: &str,
        p: &mut Params,
    ) -> Option<String> {
        const ONE: &str = "Filter::TargetsOnePermanentOrPlayer";
        if p.peek("TargetValidTargeting") != Some("Permanent.inRealZoneBattlefield,Player") {
            return self.deny("a copy for each target of a spell that targets …".to_string());
        }
        let spec = match (p.peek("TargetType")?, valid) {
            ("SpellAbility.numTargets EQ1", "Card") => {
                format!("TargetSpec::SpellOrAbility(&{ONE})")
            }
            ("Spell.numTargets EQ1", _) => {
                let spell = self.filter_expr_in_zone(valid, true)?;
                let full = format!("Filter::And(&[{spell}, {ONE}])");
                let name = self.body.filter_static("TARGET", &full);
                format!("TargetSpec::Spell(&{name})")
            }
            _ => return None,
        };
        p.take("TargetValidTargeting");
        Some(spec)
    }

    /// The permanents `CopyForEachCanTarget$` and `CanTargetOtherCondition$`
    /// name, without the players among them, and whether there are any. The
    /// filter is read for `copier`, so "they control" is spelled as "you
    /// control" there.
    fn values_others_to_target(&mut self, each: &str, copier: &str) -> Option<(String, bool)> {
        let mut players = false;
        let mut kinds: Vec<String> = Vec::new();
        for alt in each.split(',').map(str::trim) {
            if alt == "Player" {
                players = true;
                continue;
            }
            let (noun, atoms) = alt.split_once('.').unwrap_or((alt, ""));
            let mut kept: Vec<&str> = Vec::new();
            for atom in atoms.split('+').filter(|atom| !atom.is_empty()) {
                match atom {
                    // Only a permanent is meant anyway.
                    "inZoneBattlefield" | "inRealZoneBattlefield" => {}
                    "YouCtrl" if copier == "You" => kept.push("YouCtrl"),
                    "ControlledBy TriggeredActivator" if copier == "TriggeredActivator" => {
                        kept.push("YouCtrl");
                    }
                    // Said about somebody else than who copies.
                    _ if atom.contains("Ctrl") || atom.contains("Control") => return None,
                    _ => kept.push(atom),
                }
            }
            if self.values_only_this_is_targeted {
                kept.push("Other");
            }
            kinds.push(if kept.is_empty() {
                noun.to_string()
            } else {
                format!("{noun}.{}", kept.join("+"))
            });
        }
        if kinds.is_empty() {
            return None;
        }
        let expr = self.filter_expr(&kinds.join(","))?;
        Some((self.body.filter_static("COPIED_FOR", &expr), players))
    }

    /// "If you control one or more other creatures that spell could target"
    /// (Beamsplitter Mage).
    pub(super) fn values_could_target_if(&mut self, p: &mut Params) -> Option<String> {
        if self.trigger_mode.as_deref() != Some("SpellCast") || !self.values_only_this_is_targeted {
            return None;
        }
        let each = p.peek("CanTargetOtherCondition")?.to_string();
        let (others, players) = self.values_others_to_target(&each, "You")?;
        if players {
            return None;
        }
        p.take("CanTargetOtherCondition");
        Some(format!("Condition::EventSpellCouldTarget(&{others})"))
    }

    /// `CopySpellAbility | CopyForEachCanTarget$`: "copy that spell for each
    /// other creature you control that the spell could target. Each copy
    /// targets a different one of those creatures" (Zada, Hedron Grinder).
    pub(super) fn values_copy_for_each(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let each = p.take("CopyForEachCanTarget")?;
        let copier = p.take("Controller").unwrap_or_else(|| "You".to_string());
        let controller = match copier.as_str() {
            "You" => "PlayerRel::You",
            // "That player copies that spell": who cast it.
            "TriggeredActivator" | "TriggeredSpellAbilityController"
                if self.trigger_mode.as_deref() == Some("SpellCast") =>
            {
                "PlayerRel::EventPlayer"
            }
            _ => return None,
        };
        let one = match p.take("ChooseOnlyOne").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let kind = p.take("TargetType");
        let copied = match (kind.as_deref(), p.take("Defined").as_deref()) {
            (Some("Spell.numTargets EQ1" | "SpellAbility.numTargets EQ1"), None)
                if targets_here =>
            {
                target?.to_string()
            }
            (None, Some("TriggeredSpellAbility"))
                if self.trigger_mode.as_deref() == Some("SpellCast")
                    && !targets_here
                    && target.is_none() =>
            {
                "TargetSpec::EventObject".to_string()
            }
            _ => return None,
        };
        let (others, players) = self.values_others_to_target(&each, &copier)?;
        let not_its_target = !self.values_only_this_is_targeted || targets_here;
        Some(vec![format!(
            "Effect::CopyForEachItCouldTarget {{ target: {copied}, controller: {controller}, \
             others: &{others}, players: {players}, not_its_target: {not_its_target}, one: {one} }}"
        )])
    }
}
