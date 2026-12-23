//! Instructions the older readers refuse, read on what the card language says
//! about them. Each function takes only the keys of its own wording.

use super::effects::ExileAffectedMarker;
use super::wave27c::CaptureScope;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// "… with total mana value 6 or less": the limit on what the targets just
    /// read add up to.
    pub(super) fn lane_effects2_total_limit(
        &self,
        p: &mut Params,
        spec: &str,
        chain: &mut Chain,
    ) -> Option<()> {
        let (key, of) = if p.has("MaxTotalTargetCMC") {
            ("MaxTotalTargetCMC", "ManaValue")
        } else if p.has("MaxTotalTargetPower") {
            ("MaxTotalTargetPower", "Power")
        } else {
            return Some(());
        };
        let limit = p.take(key)?;
        let of_objects = ["Object(", "CardInGraveyard("]
            .iter()
            .any(|kind| spec.starts_with(&format!("TargetSpec::{kind}")));
        let several = chain.target_up_to.is_some_and(|max| max > 1) || chain.target_up_to_x;
        if !of_objects || !several || chain.target_constraint.is_some() {
            return self.deny(format!("`{key}$` on other than several optional targets"));
        }
        let most = if let Ok(n) = limit.trim().parse::<u32>() {
            format!("Amount::Fixed({n})")
        } else if self.svars.get(limit.trim()).map(|s| s.trim()) == Some("Count$xPaid")
            && (self.has_x
                || (self.is_etb_self_trigger && self.has_x_mana_cost && !self.in_delayed))
        {
            "Amount::X".to_string()
        } else {
            return self.deny(format!("`{key}$ {limit}`"));
        };
        // A run prints a handful of different limits, and a chain names its
        // constraint by a word that outlives it.
        chain.target_constraint = Some(Box::leak(
            format!("TargetConstraint::TotalAtMost {{ of: TargetMeasure::{of}, most: &{most} }}")
                .into_boxed_str(),
        ));
        Some(())
    }

    /// `Pawprint$` on a charm and on each of its modes (CR 700.2i, "choose up
    /// to five {P} worth of modes"): what each mode is worth, in order, or an
    /// empty list for a charm that counts its modes. The charm's own number
    /// is the most it may come to, which `CharmNum$` has to repeat.
    pub(super) fn lane_effects2_pawprints(
        &self,
        p: &mut Params,
        choices: &str,
        most: u8,
        can_repeat_modes: bool,
    ) -> Option<Vec<u8>> {
        let worth = |name: &str| {
            let (_, mode) = Params::parse(self.svars.get(name.trim())?)?;
            mode.peek("Pawprint")?.trim().parse::<u8>().ok()
        };
        let modes: Vec<Option<u8>> = choices.split(',').map(worth).collect();
        let Some(raw) = p.take("Pawprint") else {
            return if modes.iter().all(Option::is_none) {
                Some(Vec::new())
            } else {
                self.deny("a charm mode with pawprints nobody counts".to_string())
            };
        };
        if raw.trim().parse() != Ok(most) || !can_repeat_modes {
            return self.deny(format!("a charm with `Pawprint$ {raw}`"));
        }
        modes
            .into_iter()
            .map(|worth| worth.filter(|worth| (1..=most).contains(worth)))
            .collect::<Option<Vec<u8>>>()
            .or_else(|| self.deny("a charm mode with no pawprints".to_string()))
    }

    /// `Random$` on a charm that triggers: "choose one at random", and with
    /// `Compare` "if [condition], you choose one instead", whose script asks
    /// for the opposite. Nothing for a charm its controller chooses from.
    pub(super) fn lane_effects2_random_mode(&mut self, p: &mut Params) -> Option<String> {
        let Some(random) = p.take("Random") else {
            return Some(String::new());
        };
        let unless = match random.as_str() {
            "True" => "None".to_string(),
            "Compare" => {
                let value = p.take("RandomCompareSVar")?;
                let compare = p.take("RandomCompare")?;
                let chooses = match compare.split_at_checked(2) {
                    Some(("LT", n)) => format!("GE{n}"),
                    Some(("GE", n)) => format!("LT{n}"),
                    Some(("LE", n)) => format!("GT{n}"),
                    Some(("GT", n)) => format!("LE{n}"),
                    _ => return self.deny(format!("a mode at random if `{compare}`")),
                };
                let condition = self
                    .wave27a_svar_condition(&value, &chooses)
                    .or_else(|| self.lane_effects2_count_condition(&value, &chooses))?;
                format!("Some(&{condition})")
            }
            other => return self.deny(format!("a charm with `Random$ {other}`")),
        };
        // Prose: the "instead" just read, or what the modes have in common.
        let _ = p.take("AdditionalDescription");
        Some(format!(
            ", restriction = ModalRestriction::AtRandomUnless({unless})"
        ))
    }

    /// A comparison of what an ability can count with a printed number.
    fn lane_effects2_count_condition(&mut self, value: &str, compare: &str) -> Option<String> {
        let (op, n) = compare.split_at_checked(2)?;
        let (op, n) = (
            super::wave27a::parse_amount_cmp(op)?,
            n.trim().parse::<u32>().ok()?,
        );
        let left = self.amount_or_count_ext(value)?;
        if left.starts_with("Amount::Fixed(") || left.contains("Neg") {
            return None;
        }
        Some(format!(
            "Condition::AmountCompare {{ left: &{left}, op: {op}, right: &Amount::Fixed({n}) }}"
        ))
    }

    /// The chapters whose ability is a charm (CR 714.2b, 700.2b).
    pub(super) fn lane_effects2_modal_chapter(
        &mut self,
        mut p: Params,
        chapters: &[u8],
    ) -> Option<String> {
        p.drop_prose();
        let restriction = self.lane_effects2_random_mode(&mut p)?;
        if !matches!(p.take("CharmNum").as_deref(), None | Some("1")) {
            return self.deny("a chapter with several modes".to_string());
        }
        let Some(choices) = p.take("Choices") else {
            return self.deny("a chapter's charm with no `Choices$`".to_string());
        };
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Charm.{key}` of a chapter"));
        }
        let modes: Vec<String> = self
            .read_charm_modes(&choices)?
            .into_iter()
            .map(|(mode, _, _, _)| mode)
            .collect();
        if modes.len() < 2 {
            return self.deny("a chapter with one mode".to_string());
        }
        let numbers: Vec<String> = chapters.iter().map(u8::to_string).collect();
        Some(format!(
            "modal_triggered!(Trigger::Chapter(&[{}]), &[{}]{restriction})",
            numbers.join(", "),
            modes.join(", ")
        ))
    }

    /// `Effect | StaticAbilities$ S | ForgetOnCast$ F`: "the next [F] spell
    /// you cast this turn" has a keyword, may be cast as though it had flash
    /// or for another price (`Duration::UntilNextMatchingSpell`).
    pub(super) fn lane_effects2_next_spell(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let forget = p.take("ForgetOnCast")?;
        let statics = p.take("StaticAbilities")?;
        if target.is_some()
            || !matches!(p.take("Duration").as_deref(), None | Some("UntilEndOfTurn"))
            || !p.exhausted()
        {
            return None;
        }
        let spells = theirs_removed(&forget)?;
        let body = self.svars.get(statics.trim())?.clone();
        let (mode, mut st) = Params::parse(&body)?;
        st.drop_prose();
        let by_you = |st: &mut Params, key: &str| st.take(key).as_deref() == Some("You");
        let (on_stack, modifier) = match mode.as_str() {
            "Continuous" if st.peek("AffectedZone") == Some("Stack") => {
                st.take("AffectedZone");
                if theirs_removed(&st.take("Affected")?)? != spells {
                    return None;
                }
                let modifier = match st.take("AddKeyword")?.as_str() {
                    "Cascade" => "Modifier::GrantCascade(1)",
                    "Storm" => "Modifier::AddKeyword(KeywordSet::STORM)",
                    "Affinity:Artifact" => "Modifier::GrantAffinity(&Filter::ARTIFACT)",
                    // CR 702.125a: {1} less for each opponent.
                    "Undaunted" => {
                        "Modifier::SpellsCostLessByAmount(Amount::Players(PlayerRel::EachOpponent))"
                    }
                    _ => return None,
                };
                (true, modifier)
            }
            "Continuous" => {
                let zones = st.take("AffectedZone")?;
                let affected = st.take("Affected")?.replace("+nonLand", "");
                if zones != "Hand,Graveyard,Library,Exile,Command"
                    || affected != spells
                    || st.take("ValidSA").as_deref() != Some("Spell")
                    || [
                        "MayPlay",
                        "MayPlayWithoutManaCost",
                        "MayPlayDontGrantZonePermissions",
                    ]
                    .iter()
                    .any(|key| st.take(key).as_deref() != Some("True"))
                {
                    return None;
                }
                (false, ANY_ZONE_FREE)
            }
            "AlternativeCost"
                if st.take("ValidSA").as_deref() == Some("Spell")
                    && by_you(&mut st, "ValidPlayer")
                    && st.take("Cost").as_deref() == Some("PayLife<ConvertedManaCost>") =>
            {
                (false, ANY_ZONE_FOR_LIFE)
            }
            "CastWithFlash"
                if st.take("ValidSA").as_deref() == Some("Spell")
                    && by_you(&mut st, "Caster")
                    && st.take("ValidCard").as_deref() == Some(spells.as_str()) =>
            {
                (
                    false,
                    "Modifier::GrantFlash { who: PlayerRel::You, filter: &Filter::Any }",
                )
            }
            _ => return None,
        };
        if !st.exhausted() {
            return None;
        }
        let filter = self.filter_expr_in_zone(&spells, true)?;
        // A keyword is the spell's, and not of a card that could become it.
        let filter = match (on_stack, filter.as_str()) {
            (true, "Filter::Any") => "Filter::InZone(ZoneRef::Stack)".to_string(),
            (true, _) => format!("Filter::And(&[Filter::InZone(ZoneRef::Stack), {filter}])"),
            (false, _) => filter,
        };
        let filter = if filter == "Filter::Any" {
            filter
        } else {
            self.body.filter_static("NEXT_SPELL", &filter)
        };
        Some(vec![format!(
            "Effect::continuous(&{filter}, {modifier}, Duration::UntilNextMatchingSpell)"
        )])
    }
}

/// "Without paying its mana cost", from wherever the spell may be cast.
const ANY_ZONE_FREE: &str = "Modifier::MayCastWithAltCost { who: PlayerRel::You, zones: AltCastZones::AnyPermitted, grant_zone_permission: false, allow_lands: false, with_flash: false, max_mana_value: None, once_per_turn: false, price: AltCastPrice::Mana(ManaCost::ZERO) }";

/// "Pay life equal to that spell's mana value rather than its mana cost".
const ANY_ZONE_FOR_LIFE: &str = "Modifier::MayCastWithAltCost { who: PlayerRel::You, zones: AltCastZones::AnyPermitted, grant_zone_permission: false, allow_lands: false, with_flash: false, max_mana_value: None, once_per_turn: false, price: AltCastPrice::PayLifeEqualToManaValue }";

/// The spells of `valid` when every one of them is cast by "you", without
/// saying so: `Creature.Red+YouCtrl,Artifact.YouCtrl` is `Creature.Red,Artifact`.
fn theirs_removed(valid: &str) -> Option<String> {
    let mut spells = Vec::new();
    for spell in valid.split(',') {
        let (kind, rest) = spell.trim().split_once('.')?;
        let mut kind = kind;
        let mut kept: Vec<&str> = rest.split('+').filter(|atom| *atom != "YouCtrl").collect();
        if kept.len() == rest.split('+').count() {
            return None;
        }
        // `Card.Creature` says no more than `Creature`.
        if kind == "Card"
            && matches!(
                kept.first(),
                Some(&("Artifact" | "Creature" | "Enchantment" | "Instant" | "Sorcery"))
            )
        {
            kind = kept.remove(0);
        }
        spells.push(if kept.is_empty() {
            kind.to_string()
        } else {
            format!("{kind}.{}", kept.join("+"))
        });
    }
    Some(spells.join(","))
}

impl Tx<'_> {
    /// "Whenever a creature you control becomes tapped …, if it's the first
    /// time that creature has become tapped this turn".
    pub(super) fn lane_effects2_first_tap(&mut self, p: &mut Params) -> Option<String> {
        if p.take("FirstTime").as_deref() != Some("True") {
            return None;
        }
        let valid = p.take("ValidCard")?;
        if valid == "Card.Self" {
            return Some("Trigger::BecomesTappedFirstTimeEachTurn(&Filter::This)".to_string());
        }
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(format!(
            "Trigger::BecomesTappedFirstTimeEachTurn(&{filter})"
        ))
    }

    /// "When you do, …" and "When … become attached to that creature this
    /// way, …" in the second half of a capture (CR 603.12): the trigger is
    /// put on the stack only if the first half did it to something. What it
    /// remembers is that object, or the target it was done to.
    pub(super) fn lane_effects2_when_you_do(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let scope = self.capture_scope.as_ref()?;
        let single = scope.single_object;
        if !scope.from_battlefield
            || !chain.effects.is_empty()
            || p.peek("ConditionDefined") != Some("Remembered")
            || p.peek("ConditionPresent") != Some("Card")
            || !matches!(p.peek("ConditionCompare"), None | Some("GE1"))
        {
            return None;
        }
        let about_target = target.is_some_and(|t| t.starts_with("TargetSpec::Object("));
        // Which object the trigger is about, and what goes around it.
        let (remember, open, close) = match p.peek("RememberObjects")? {
            "Remembered" if single => (
                "TriggerRemember::EventObject",
                "Effect::ForEachRemembered { filter: &Filter::Any, effects: &[",
                "] }",
            ),
            "Targeted" if about_target && chain.second_target.is_none() => {
                ("TriggerRemember::FirstTarget", "", "")
            }
            "ParentTarget"
                if chain
                    .second_target
                    .as_deref()
                    .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                    && chain.second_target_up_to.is_none()
                    && chain.second_target_range.is_none() =>
            {
                (
                    "TriggerRemember::FirstTarget",
                    "Effect::WithSecondTarget(&[",
                    "])",
                )
            }
            _ => return None,
        };
        let mut probe = p.clone();
        for key in [
            "ConditionDefined",
            "ConditionPresent",
            "ConditionCompare",
            "RememberObjects",
        ] {
            probe.take(key);
        }
        let (effects, targets) = self.parse_delayed_body(&mut probe, None, false)?;
        if !probe.exhausted() {
            return None;
        }
        *p = probe;
        let targets = targets.map_or_else(|| "None".to_string(), |req| format!("Some({req})"));
        let trigger = format!(
            "{open}Effect::ReflexiveTrigger {{ when: ReflexiveWhen::Always, once: true, \
             condition: None, targets: {targets}, remember: {remember}, \
             effects: &[{effects}] }}{close}"
        );
        if remember == "TriggerRemember::EventObject" {
            // For each object there is, which is none or one.
            return Some(vec![trigger]);
        }
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::AmountCompare {{ \
             left: &Amount::RememberedCount, op: AmountCmp::AtLeast, \
             right: &Amount::Fixed(1) }}, then: &[{trigger}], otherwise: &[] }}"
        )])
    }

    /// The rest of a line whose `attached` step tells a capture which of the
    /// Equipment became attached: "attach any number of target Equipment you
    /// control to target creature you control. When one or more …".
    pub(super) fn lane_effects2_attached_to_second(
        &mut self,
        attached: &[String],
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let start = sub.clone()?;
        let saved = self.capture_scope.replace(CaptureScope {
            single_object: false,
            guaranteed_valid: None,
            from_battlefield: true,
            you_own_only: false,
            multi_player: false,
            captured_zone: None,
            dest_hand_you: false,
            destroyed: false,
            in_delayed: false,
            target_before_it_moves: false,
        });
        let mut then = Self::lane_effects2_same_targets(chain);
        let mut visited = std::collections::BTreeSet::new();
        let walked = self.wave27c_walk_capture_then(&start, &mut then, &mut visited);
        self.capture_scope = saved;
        let (true, None) = walked? else {
            return None;
        };
        if then.effects.is_empty() {
            return None;
        }
        *sub = None;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{}], then: &[{}] }}",
            attached.join(", "),
            then.effects.join(", ")
        )])
    }

    /// A chain with the targets of `chain` and nothing done yet.
    fn lane_effects2_same_targets(chain: &Chain) -> Chain {
        Chain {
            target: chain.target.clone(),
            target_is_x: chain.target_is_x,
            target_up_to: chain.target_up_to,
            target_exact: chain.target_exact,
            target_range: chain.target_range,
            target_unique: chain.target_unique,
            target_constraint: chain.target_constraint,
            second_target: chain.second_target.clone(),
            second_target_up_to: chain.second_target_up_to,
            second_target_range: chain.second_target_range,
            second_target_constraint: chain.second_target_constraint,
            ..Chain::default()
        }
    }

    /// "Each opponent may [do something]. For each opponent who does, [you do
    /// something]" (tempting offers): `RepeatEach` over players with
    /// `RepeatOptionalForEachPlayer$`. Everybody is asked in turn order, then
    /// it happens for all who said yes at once (CR 101.4), then the rest.
    pub(super) fn lane_effects2_each_may(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        if p.peek("RepeatOptionalForEachPlayer") != Some("True") || self.capture_scope.is_some() {
            return None;
        }
        let mut p = p.clone();
        p.take("RepeatOptionalForEachPlayer");
        p.take("RepeatOptionalMessage");
        p.take("ChangeZoneTable");
        p.take("SubAbility");
        let players = match p.take("RepeatPlayers")?.as_str() {
            "Player" => "PlayerRel::EachPlayer",
            "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
            _ => return None,
        };
        let step = p.take("RepeatSubAbility")?;
        if !p.exhausted() {
            return None;
        }
        let saved_scope = self.capture_scope.replace(CaptureScope {
            single_object: false,
            guaranteed_valid: None,
            from_battlefield: false,
            you_own_only: false,
            multi_player: true,
            captured_zone: None,
            dest_hand_you: false,
            destroyed: false,
            in_delayed: false,
            target_before_it_moves: false,
        });
        let saved_yes = self.lane_effects2_yes.take();
        let mut then = Self::lane_effects2_same_targets(chain);
        let read = self.lane_effects2_offer(&step, sub, &mut then);
        self.capture_scope = saved_scope;
        self.lane_effects2_yes = saved_yes;
        let needs = read?;
        if then.target != chain.target || then.second_target != chain.second_target {
            return None;
        }
        chain.could_add_mana |= then.could_add_mana;
        chain.moves_library |= then.moves_library;
        chain.effects.push(format!(
            "Effect::CaptureAffected {{ first: &[Effect::AskPlayers {{ players: {players}, \
             needs: AskNeeds::{needs} }}], then: &[{}] }}",
            then.effects.join(", ")
        ));
        Some(())
    }

    /// "Its controller creates a tapped Powerstone token": tokens that enter
    /// tapped under `owner`, who is not you. `CreateTokenSized` says how a token
    /// enters and names its power and toughness; one that prints none, as no
    /// creature does, keeps none.
    pub(super) fn lane_effects2_tapped_tokens(
        &mut self,
        p: &mut Params,
        owner: &str,
    ) -> Option<Vec<String>> {
        let stems = p.take("TokenScript")?;
        let raw = p.take("TokenAmount");
        let tokens = self.resolve_fixed_token_list(&stems)?;
        let amount = self.resolve_token_amount(raw.as_deref())?;
        let mut made = Vec::new();
        for (stem, token) in stems.split(',').zip(tokens) {
            let body = self.tokens?.body_fixed(stem.trim(), self.cats)?;
            let (power, toughness) = match body.printed_pt() {
                (None, None) => (0, 0),
                (Some(power), Some(toughness)) if power >= 0 && toughness >= 0 => {
                    (power, toughness)
                }
                _ => return self.deny(format!("the size of the tapped token `{stem}`")),
            };
            if body.has_characteristic_pt() {
                return self.deny(format!("the size of the tapped token `{stem}`"));
            }
            made.push(format!(
                "Effect::CreateTokenSized {{ token: {token}, amount: {amount}, \
                 power: Amount::Fixed({power}), toughness: Amount::Fixed({toughness}), \
                 who: {owner}, tapped: true, attacking: false, haste_until_eot: false, \
                 cleanup: CopyCleanup::None }}"
            ));
        }
        Some(made)
    }

    /// What everybody who said yes does, from `step` on, and what follows,
    /// from `sub` on, in which the number of them may be counted. Returns what
    /// a player needs to be asked (`AskNeeds`): nobody chooses to draw who may
    /// not (CR 121.3).
    fn lane_effects2_offer(
        &mut self,
        step: &str,
        sub: Option<&str>,
        then: &mut Chain,
    ) -> Option<String> {
        let mut count = self
            .svars
            .iter()
            .find(|(_, def)| def.trim() == "PlayerCountRememberedOwner$Amount")
            .map(|(name, _)| name.clone());
        let mut cursor = Some(step.to_string());
        let mut seen = std::collections::BTreeSet::new();
        while let Some(name) = cursor.take() {
            if !seen.insert(name.clone()) {
                return None;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (api, mut p) = Params::parse(&body)?;
            p.drop_prose();
            cursor = p.take("SubAbility");
            if api == "StoreSVar" {
                // One more who did.
                let name = p.take("SVar")?;
                if p.take("Type").as_deref() != Some("CountSVar")
                    || p.take("Expression") != Some(format!("{name}/Plus.1"))
                    || !p.exhausted()
                    || self.svars.get(&name).map(|def| def.trim()) != Some("Number$0")
                {
                    return None;
                }
                count = Some(name);
                continue;
            }
            // Who owns the tokens is who said yes, which is kept anyway.
            let line = Self::strip_param_key(&body, "SubAbility");
            let line = Self::strip_param_key(&line, "RememberTokens");
            let before = then.effects.len();
            self.chain(&line, then)?;
            // Every step has to be about them, or it would happen once and
            // to you.
            if then.effects[before..]
                .iter()
                .any(|effect| !effect.contains("PlayerRel::RememberedPlayer"))
            {
                return None;
            }
        }
        if then.effects.is_empty() {
            return None;
        }
        // How many cards whoever says yes draws; one, of a number told later.
        let draws = then.effects.iter().filter_map(|effect| {
            let amount = effect.strip_prefix("Effect::DrawCardsFor { amount: ")?;
            let fixed = amount.strip_prefix("Amount::Fixed(");
            let fixed = fixed.and_then(|n| n.split_once(')')?.0.parse::<u8>().ok());
            Some(fixed.unwrap_or(1))
        });
        let needs = draws
            .max()
            .map_or_else(|| "Nothing".to_string(), |n| format!("Draw({n})"));
        self.lane_effects2_yes = count;
        cursor = sub.map(str::to_string);
        while let Some(name) = cursor.take() {
            if !seen.insert(name.clone()) {
                return None;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (api, mut p) = Params::parse(&body)?;
            p.drop_prose();
            cursor = p.take("SubAbility");
            match api.as_str() {
                "Cleanup" => {
                    p.take("ClearRemembered");
                    return (p.exhausted() && cursor.is_none()).then_some(needs);
                }
                // The count goes back to nothing.
                "StoreSVar" => {
                    let same = p.take("SVar") == self.lane_effects2_yes;
                    let none = p.take("Type").as_deref() == Some("Number")
                        && p.take("Expression").as_deref() == Some("0");
                    return (same && none && p.exhausted() && cursor.is_none()).then_some(needs);
                }
                "Effect" => {
                    let restriction = self.lane_effects2_cant_attack_next_turn(&mut p)?;
                    then.effects.push(restriction);
                }
                _ => {
                    let before = then.effects.len();
                    let line = Self::strip_param_key(&body, "SubAbility");
                    self.chain(&line, then)?;
                    // A count this reader does not know would read as the
                    // nothing it starts from.
                    if then.effects[before..]
                        .iter()
                        .any(|effect| effect.contains("Amount::Fixed(0)"))
                    {
                        return None;
                    }
                }
            }
        }
        Some(needs)
    }

    /// "Each opponent who does can't attack you during their next turn": an
    /// effect of those players' own that lasts until the end of their next
    /// turn.
    fn lane_effects2_cant_attack_next_turn(&self, p: &mut Params) -> Option<String> {
        let who = match p.take("EffectOwner")?.as_str() {
            "RememberedOwner.Opponent" => "PlayerRel::RememberedOpponent",
            "RememberedOwner" => "PlayerRel::RememberedPlayer",
            _ => return None,
        };
        if p.take("RememberObjects").as_deref() != Some("You")
            || p.take("Duration").as_deref() != Some("UntilTheEndOfYourNextTurn")
        {
            return None;
        }
        let line = self.svars.get(p.take("StaticAbilities")?.trim())?;
        let (mode, mut st) = Params::parse(line)?;
        st.drop_prose();
        if !p.exhausted()
            || mode != "CantAttack"
            || st.take("ValidCard").as_deref() != Some("Creature.YouCtrl")
            || st.take("Target").as_deref() != Some("Player.IsRemembered")
            || !st.exhausted()
        {
            return None;
        }
        Some(format!(
            "Effect::CantAttackYouNextTurn {{ players: {who} }}"
        ))
    }

    /// "Whenever you cast a prepared spell".
    pub(super) fn lane_effects2_prepared_spell(&mut self, p: &mut Params) -> Option<String> {
        if p.take("ValidActivatingPlayer").as_deref() != Some("You")
            || p.has("ValidSA")
            || p.has("TargetsValid")
            || p.has("ActivatorThisTurnCast")
        {
            return self.deny("a trigger about somebody else's prepared spells".to_string());
        }
        let spell = self.body.filter_static(
            "TRIGGER",
            "Filter::And(&[Filter::PreparedSpell, Filter::ControlledByYou])",
        );
        Some(format!("Trigger::SpellCast(&{spell})"))
    }

    /// "Whenever a spell or ability you control causes one or more cards to be
    /// exiled from an opponent's library".
    pub(super) fn lane_effects2_exiled_from_library(&mut self, p: &mut Params) -> Option<String> {
        if p.peek("Origin") != Some("Library")
            || p.peek("Destination") != Some("Exile")
            || p.peek("ValidCards") != Some("Card.OppOwn")
        {
            return self.deny("cards moved because of a spell or ability".to_string());
        }
        for key in ["ValidCause", "Origin", "Destination", "ValidCards"] {
            p.take(key);
        }
        Some(
            "Trigger::ExiledFromLibraryBy { by: PlayerRel::You, whose: PlayerRel::EachOpponent }"
                .to_string(),
        )
    }

    /// "You may play those cards until the end of your next turn", the cards
    /// being all that the trigger is about.
    pub(super) fn lane_effects2_play_those_cards(
        &mut self,
        body: &str,
        chain: &mut Chain,
    ) -> Option<()> {
        let (api, mut p) = Params::parse(body)?;
        p.drop_prose();
        let those = api == "Effect"
            && p.take("RememberObjects").as_deref() == Some("TriggeredCards")
            && p.take("ForgetOnMoved").as_deref() == Some("Exile");
        let duration = p.take("Duration");
        let Some(play) = p.take("StaticAbilities").filter(|_| those) else {
            return self.deny("what follows cards exiled from a library".to_string());
        };
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Effect.{key}`"));
        }
        let permission = self.parse_exile_play_static(
            &play,
            ExileAffectedMarker::Remembered,
            false,
            duration.as_deref(),
        )?;
        if permission.has_extra_filter() || permission.to_expr().contains("for_player") {
            return self.deny("a permission on some of the cards exiled".to_string());
        }
        chain.effects.push(format!(
            "Effect::GrantFoundExilePermission({})",
            permission.to_expr()
        ));
        Some(())
    }

    /// "Target opponent may draw four cards. If they do, look at that player's
    /// hand and [you may cast a spell from it]. If they don't, [something
    /// else]": the look has the draw as its price, and what it remembers says
    /// which of the two steps after it happens.
    pub(super) fn lane_effects2_may_draw(&mut self, body: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(body)?;
        p.drop_prose();
        let count = p
            .take("UnlessCost")?
            .strip_prefix("Draw<")
            .and_then(|price| price.strip_suffix("/Player.targetedBy>"))
            .and_then(|count| count.parse::<u8>().ok())
            .filter(|&count| count > 0 && api == "RevealHand");
        let offered = [
            ("ValidTgts", "Opponent"),
            ("UnlessPayer", "Player.targetedBy"),
            ("UnlessSwitched", "True"),
            ("Look", "True"),
            ("RememberRevealedPlayer", "True"),
        ]
        .into_iter()
        .all(|(key, value)| p.take(key).as_deref() == Some(value));
        let next = p.take("SubAbility");
        let (Some(count), Some(next), true, true) = (count, next, offered, p.exhausted()) else {
            return self.deny("an offer to draw cards".to_string());
        };
        let (did, next) = self.lane_effects2_one_answer(&next, true)?;
        let (did_not, next) = self.lane_effects2_one_answer(&next?, false)?;
        let (api, mut end) = Params::parse(self.svars.get(next?.trim())?)?;
        if api != "Cleanup" || end.take("ClearRemembered").is_none() || !end.exhausted() {
            return None;
        }
        if !chain.effects.is_empty() {
            return None;
        }
        self.chain("DB$ RevealHand | ValidTgts$ Opponent | Look$ True", chain)?;
        self.chain(
            &did.replace(
                "Card.ControlledBy Player.targetedBy",
                "Card.TargetedPlayerCtrl",
            ),
            chain,
        )?;
        let did = std::mem::take(&mut chain.effects).join(", ");
        self.chain(&did_not, chain)?;
        let did_not = std::mem::take(&mut chain.effects).join(", ");
        chain.effects.push(format!(
            "Effect::CaptureAffected {{ first: &[Effect::AskPlayers {{ \
             players: PlayerRel::Chosen, needs: AskNeeds::Draw({count}) }}], then: &[\
             Effect::DrawCardsFor {{ amount: Amount::Fixed({count}), \
             who: PlayerRel::RememberedPlayer }}, \
             Effect::IfCondition {{ condition: Condition::AmountCompare {{ \
             left: &Amount::Players(PlayerRel::RememberedPlayer), op: AmountCmp::AtLeast, \
             right: &Amount::Fixed(1) }}, then: &[{did}], otherwise: &[{did_not}] }}] }}"
        ));
        Some(())
    }

    /// The step `name` without the condition that it is the one after a yes
    /// (`yes`) or after a no, and the step after it.
    fn lane_effects2_one_answer(&self, name: &str, yes: bool) -> Option<(String, Option<String>)> {
        let body = self.svars.get(name.trim())?;
        let (_, p) = Params::parse(body)?;
        let asked = p.peek("ConditionCheckSVar")?;
        if self.svars.get(asked).map(|def| def.trim()) != Some("Count$RememberedSize")
            || !matches!(
                (yes, p.peek("ConditionSVarCompare")),
                (true, None | Some("GE1")) | (false, Some("EQ0"))
            )
        {
            return None;
        }
        let next = p.peek("SubAbility").map(str::to_string);
        let mut line = body.clone();
        for key in ["SubAbility", "ConditionCheckSVar", "ConditionSVarCompare"] {
            line = Self::strip_param_key(&line, key);
        }
        Some((line, next))
    }
}
