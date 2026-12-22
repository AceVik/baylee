//! Values the older rules do not read: damage, counters, tokens, life and the
//! amounts behind them, where the DSL already says the sentence.
//!
//! [`Tx::effect_of_inner`] is the one entrance for effects. It asks the older
//! rules first and tries this module only where they refuse, so nothing that
//! was read before is read differently.

use super::chains::LineFlags;
use super::{Params, Tx};

/// What a line that targets one player hands to its effect.
const CHOSEN_PLAYER: &str = "TargetSpec::Player(PlayerRel::Chosen)";

/// Marks of the "unless" prices only this module writes and reads; each
/// begins with [`UNLESS_MARK`].
pub(super) const UNLESS_MARK: &str = "__VALUES_";
const UNLESS_SACRIFICE: &str = "__VALUES_SACRIFICE__:";
const UNLESS_HAND: &str = "__VALUES_HAND__:";
const UNLESS_COUNTERS: &str = "__VALUES_COUNTERS__:";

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
        if p.has("SharedKeywordsZone") {
            return self.values_shared_keywords(api, p, target, flags);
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
    /// would use that mode up like any other, so the two are not combined.
    pub(super) fn values_modal_trigger_up_to_one(
        &self,
        p: &mut Params,
        restriction: &str,
    ) -> Option<bool> {
        match p.take("MinCharmNum").as_deref() {
            None => Some(false),
            Some("0") if restriction.is_empty() => Some(true),
            Some(n) => self.deny(format!("a modal trigger choosing at least `{n}`")),
        }
    }

    fn values_effect(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        match api {
            "PutCounter" => self.values_counter_of_choice(p, target, flags),
            "PutCounterAll" => self.values_two_kinds_of_counters(p, target, flags),
            "DamageAll" if p.has("DamageSource") => {
                self.values_damage_each_by_another(p, target, flags)
            }
            "DamageAll" => self.values_damage_player_and_theirs(p, target, flags),
            "EachDamage" => self.values_each_deals_damage(p, target, flags),
            "Proliferate" | "Incubate" => self.values_repeated_action(api, p, target, flags),
            "AddOrRemoveCounter" => self.values_add_or_remove_counter(p, target),
            "Investigate" => self.values_investigate(p, target, flags),
            "SetLife" => self.values_set_life(p, target, flags),
            "Token" => self.values_token(p, target, flags),
            _ => None,
        }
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
                    if valid.contains("argeted") {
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

    /// The filter of a sentence about "each … target player controls". The
    /// printed noun may name that player itself (`TargetedPlayerCtrl`) or
    /// leave it to the line's target; any other word about a controller says
    /// something else and refuses.
    fn values_filter_of_chosen_player(&mut self, valid: &str) -> Option<String> {
        let mut branches = Vec::new();
        for branch in valid.split(',').map(str::trim) {
            let (head, rest) = branch.split_once('.').unwrap_or((branch, ""));
            let kept: Vec<&str> = rest
                .split('+')
                .map(str::trim)
                .filter(|atom| !atom.is_empty() && *atom != "TargetedPlayerCtrl")
                .collect();
            if kept
                .iter()
                .any(|atom| atom.contains("Ctrl") || atom.contains("Controlled"))
                || kept.iter().any(|atom| atom.contains("argeted"))
            {
                return None;
            }
            branches.push(if kept.is_empty() {
                head.to_string()
            } else {
                format!("{head}.{}", kept.join("+"))
            });
        }
        let expr = self.filter_expr(&branches.join(","))?;
        Some(format!(
            "Filter::And(&[{expr}, Filter::ControlledBy(PlayerRel::Chosen)])"
        ))
    }

    /// "~ deals N damage to target player and each creature that player
    /// controls."
    fn values_damage_player_and_theirs(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if !flags.targets_here
            || !flags.single_target
            || target != Some(CHOSEN_PLAYER)
            || p.take("ValidPlayers").as_deref() != Some("Targeted")
            || p.has("RememberDamaged")
            || p.has("DivideEvenly")
        {
            return None;
        }
        let n = self.amount_or_count_ext(&p.take("NumDmg")?)?;
        p.take("ValidDescription");
        let filter = self.values_filter_of_chosen_player(&p.take("ValidCards")?)?;
        let filter = self.body.filter_static("EACH", &filter);
        Some(vec![
            format!("Effect::DealDamage {{ amount: {n}, target: {CHOSEN_PLAYER} }}"),
            format!("Effect::DealDamageEach {{ amount: {n}, filter: &{filter} }}"),
        ])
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
                if valid.contains("argeted") {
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

    /// "Each Dragon you control deals damage equal to its power to target
    /// creature", and "each creature deals damage to itself equal to its
    /// power".
    fn values_each_deals_damage(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let damagers = match (p.take("DefinedDamagers"), p.take("ValidCards")) {
            (Some(raw), None) => raw.strip_prefix("Valid ")?.trim().to_string(),
            (None, Some(raw)) => raw,
            _ => return None,
        };
        p.take("ValidDescription");
        p.take("DamageDesc");
        if damagers.contains("argeted") {
            return None;
        }
        let recipient = match (
            p.take("EachToItself").as_deref(),
            p.take("Defined").as_deref(),
        ) {
            (Some("True"), None) if !flags.targets_here && target.is_none() => {
                "TargetSpec::EventObject".to_string()
            }
            (None, None) if flags.targets_here && flags.single_target => target?.to_string(),
            (None, Some("Targeted" | "ParentTarget")) if flags.single_target => target?.to_string(),
            _ => return None,
        };
        let raw = p.take("NumDmg")?;
        let one = if self.is_power_of(&raw, &["Count$CardPower"]) {
            format!("Effect::EventObjectDealsDamageEqualToPower {{ target: {recipient} }}")
        } else {
            let n = self.plain_num(&raw)?;
            format!(
                "Effect::EventObjectDealsDamage {{ amount: Amount::Fixed({n}), target: {recipient} }}"
            )
        };
        let expr = self.filter_expr(&damagers)?;
        let filter = self.body.filter_static("DAMAGERS", &expr);
        Some(vec![format!(
            "Effect::ForEachMatching {{ filter: &{filter}, effects: &[{one}] }}"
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
            "DealDamage" => {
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

    /// An "unless" price of several like things, or one only an instruction
    /// can say: `Sac<2/Land>`, `Discard<2/Card>`, `Discard<1/Random>` and
    /// `SubCounter<2/OIL>`. [`Self::values_unless_wrap`] spells it out.
    pub(super) fn values_unless_price(&mut self, raw: &str) -> Option<String> {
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
            let outcome = if switched { "Then" } else { "Or" };
            return Some(format!(
                "Effect::PlayerMaySacrificeN{outcome} {{ player: {payer}, filter: {filter}, count: {n}, effect: &{one} }}"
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
        self.draw_cost_effect(cost)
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
        let own_death = self.trigger_is_self
            && self.trigger_mode.as_deref() == Some("ChangesZone")
            && !own_etb
            && !self.in_delayed;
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
