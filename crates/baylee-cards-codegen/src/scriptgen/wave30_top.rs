//! Wave 30 Lane 1 (`agy/cards-cg-w30-top`) scriptgen rules.
//!
//! Disjoint from Wave 30 Lane 2 (triggers/statics/replacements/cost-conditions)
//! and Wave 30 Lane 3 (zones/dig/exile/library-search/reanimate/delayed-zone).
//! Covers engine-backed effect/chain/amount rules:
//! - `Recruit` (`Effect::Recruit`) and `SpellTargeted$CardManaCostLKI` (`Amount::TargetCmc`),
//! - `Balance` (`Effect::EqualizePermanents` / `Effect::EqualizeHands`),
//! - `ChangeText` & `GenericChoice` color/basic-land-type text replacement
//!   (`Effect::ChangeTextWord` / `Effect::ChangeTextWordThisTurn`),
//! - Single-target `ExchangeLife` (`Effect::ExchangeLifeTotals`),
//! - Pure no-op `Nothing` spells and description wrappers,
//! - Player-targeted `DamageAll` (`Effect::DealDamageEach` + optional `Effect::DealDamage`),
//! - `Protection` non-color qualities and `Choice` (`AnyColor,Artifact` / `AnyColor,colorless`),
//! - `TwoPiles` battlefield sacrifice and graveyard exile-or-return,
//! - Symmetric two-creature `TargetOnly` -> `MustBlock` (`Effect::MustBlockIfAble`),
//! - `SacrificeAll` on `Defined$ Enchanted` (non-zone-change triggers) and `Defined$ Targeted`,
//! - `TriggeredPlayer$DomainPlayer` (`Amount::Domain(PlayerRel::EventPlayer)`),
//! - `UnlessCost$ Mill<N>` (`Effect::PlayerMayMillOr`),
//! - Self-`Destroy` with `RememberDestroyed` + `UnlessCost$` + destroyed-this-way follow-up,
//! - `Token` with `RememberTokens` + source-LTB delayed exile (`Effect::WhenSourceLeavesBattlefieldForCreatedTokens`).

use super::Price;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// Additional `Amount` expressions backed by existing `baylee_cards_dsl::Amount`
    /// variants. Hooked from `effects.rs::resolve_svar_or_expr`.
    pub(super) fn wave30_top_amount_ext(&self, _token: &str, inner: &str) -> Option<String> {
        match inner {
            "TriggeredPlayer$DomainPlayer" if self.trigger_mode.as_deref() == Some("Phase") => {
                Some("Amount::Domain(PlayerRel::EventPlayer)".to_string())
            }
            "SpellTargeted$CardManaCostLKI" if self.current_spell_target && !self.in_delayed => {
                Some("Amount::TargetCmc".to_string())
            }
            _ => None,
        }
    }

    /// `Recruit` effect: draw, discard, and create a 1/1 white Human Soldier
    /// token if a nonland card was discarded.
    pub(super) fn wave30_top_recruit_effect(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if targets_here
            || (target.is_some() && !prior_target_used)
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
        {
            return None;
        }
        Some(vec![
            "Effect::Recruit { token: &generated_tokens::HUMAN_SOLDIER_1_1_WHITE }".to_string(),
        ])
    }

    /// `Balance` effect: equalize permanents matching `Valid$` on the
    /// battlefield, or equalize hands when `Zone$ Hand`.
    pub(super) fn wave30_top_balance_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here || target.is_some() || p.has("Defined") {
            return None;
        }
        let zone = p.take("Zone");
        let valid = p.take("Valid");
        match (zone.as_deref(), valid.as_deref()) {
            (Some("Hand"), None) => Some(vec!["Effect::EqualizeHands".to_string()]),
            (None | Some("Battlefield"), Some(raw_valid)) => {
                let filter_expr = match raw_valid.trim() {
                    "Permanent" => "Filter::Any".to_string(),
                    "Land" => "Filter::LAND".to_string(),
                    "Creature" => "Filter::CREATURE".to_string(),
                    other => {
                        let expr = self.filter_expr(other)?;
                        self.body.filter_static("BALANCE", &expr)
                    }
                };
                Some(vec![format!(
                    "Effect::EqualizePermanents {{ filter: &{filter_expr} }}"
                )])
            }
            _ => None,
        }
    }

    /// Parse the text-word family and duration of a `ChangeText` line.
    fn wave30_top_change_text_body(p: &mut Params) -> Option<&'static str> {
        let permanent = match p.take("Duration").as_deref() {
            None | Some("EndOfTurn") => false,
            Some("Permanent") => true,
            Some(_) => return None,
        };
        let color_word = p.take("ChangeColorWord");
        let type_word = p.take("ChangeTypeWord");
        let kind = match (color_word.as_deref(), type_word.as_deref()) {
            (Some("Choose Choose"), None) => "TextWordKind::Color",
            (None, Some("ChooseBasicLandType ChooseBasicLandType")) => {
                "TextWordKind::BasicLandType"
            }
            _ => return None,
        };
        Some(match (permanent, kind) {
            (true, "TextWordKind::Color") => "Effect::ChangeTextWord { kind: TextWordKind::Color }",
            (true, "TextWordKind::BasicLandType") => {
                "Effect::ChangeTextWord { kind: TextWordKind::BasicLandType }"
            }
            (false, "TextWordKind::Color") => {
                "Effect::ChangeTextWordThisTurn { kind: TextWordKind::Color }"
            }
            (false, "TextWordKind::BasicLandType") => {
                "Effect::ChangeTextWordThisTurn { kind: TextWordKind::BasicLandType }"
            }
            _ => return None,
        })
    }

    /// Single-target `ChangeText` for color words or basic land types.
    pub(super) fn wave30_top_change_text_effect(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        if !single_target {
            return None;
        }
        let target_ok = target.is_some_and(|t| {
            t.starts_with("TargetSpec::StackOrBattlefield(") || t.starts_with("TargetSpec::Object(")
        });
        if !target_ok {
            return None;
        }
        let defined = p.take("Defined");
        match (targets_here, defined.as_deref()) {
            (true, None) | (false, Some("ParentTarget")) => {}
            _ => return None,
        }
        let effect = Self::wave30_top_change_text_body(p)?;
        Some(vec![effect.to_string()])
    }

    /// `GenericChoice` selecting between color-word and basic-land-type
    /// `ChangeText` replacements on the parent target, with an optional shared
    /// follow-up `SubAbility$` on both branches.
    pub(super) fn wave30_top_try_generic_choice_change_text(
        &mut self,
        mut p: Params,
        sub: &mut Option<String>,
        targets_here: bool,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !targets_here || sub.is_some() || chain.second_target.is_some() {
            return None;
        }
        let single_target = chain.target_exact.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        if !single_target {
            return None;
        }
        let target_ok = chain.target.as_deref().is_some_and(|t| {
            t.starts_with("TargetSpec::StackOrBattlefield(") || t.starts_with("TargetSpec::Object(")
        });
        if !target_ok || p.take("Defined").as_deref() != Some("You") {
            return None;
        }
        let raw_choices = p.take("Choices")?;
        p.take("AILogic");
        if !p.exhausted() {
            return None;
        }
        let names: Vec<&str> = raw_choices
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if names.len() != 2 {
            return None;
        }
        let mut choice_effects = Vec::with_capacity(2);
        let mut shared_sub: Option<Option<String>> = None;
        for name in names {
            let body = self.svars.get(name)?.clone();
            let (api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if api != "ChangeText" || sp.take("Defined").as_deref() != Some("ParentTarget") {
                return None;
            }
            let arm_sub = sp.take("SubAbility");
            let eff = Self::wave30_top_change_text_body(&mut sp)?;
            if !sp.exhausted() {
                return None;
            }
            match &shared_sub {
                None => shared_sub = Some(arm_sub),
                Some(prev) if *prev == arm_sub => {}
                Some(_) => return None,
            }
            choice_effects.push(eff);
        }
        if choice_effects[0] == choice_effects[1] {
            return None;
        }
        *sub = shared_sub.flatten();
        Some(vec![format!(
            "Effect::ChooseOne {{ choices: &[{}, {}] }}",
            choice_effects[0], choice_effects[1]
        )])
    }

    /// Single-target `ExchangeLife` between you and target opponent/player.
    pub(super) fn wave30_top_exchange_life_effect(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        if !targets_here || !single_target || p.has("Defined") {
            return None;
        }
        let player_target = matches!(
            target,
            Some(
                "TargetSpec::Player(PlayerRel::Chosen)"
                    | "TargetSpec::AnyOpponent"
                    | "TargetSpec::AnyPlayer"
            )
        );
        if !player_target {
            return None;
        }
        Some(vec![
            "Effect::ExchangeLifeTotals { with: PlayerRel::Chosen }".to_string(),
        ])
    }

    /// Pure no-op `Nothing` spell or prose-only sub-ability step.
    pub(super) fn wave30_top_nothing_effect(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if targets_here || (target.is_some() && !prior_target_used) || p.has("Defined") {
            return None;
        }
        if !p.exhausted() {
            return None;
        }
        Some(Vec::new())
    }

    /// `DamageAll` targeting a single player or opponent: deals damage to each
    /// matching creature/planeswalker controlled by that player, and optionally
    /// to that player as well when `ValidPlayers$ Targeted` is present.
    pub(super) fn wave30_top_targeted_player_damage_all(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<Vec<String>> {
        if !single_target
            || target != Some("TargetSpec::Player(PlayerRel::Chosen)")
            || p.has("DivideEvenly")
            || p.has("RememberDamaged")
            || p.has("DamageSource")
            || p.has("ValidPlayers")
        {
            return None;
        }
        let raw_dmg = p.take("NumDmg")?;
        let n = self.amount_or_count_ext(&raw_dmg)?;
        p.take("ValidDescription");
        let raw_cards = p.take("ValidCards")?;
        if !p.exhausted() {
            return None;
        }

        let mut cleaned_branches = Vec::new();
        for branch in raw_cards
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let mut base_type_ok = false;
            let mut kept_parts = Vec::new();
            let (head, rest) = branch
                .split_once('.')
                .map_or((branch, None), |(h, r)| (h, Some(r)));
            if matches!(head.trim(), "Creature" | "Planeswalker") {
                base_type_ok = true;
            }
            if let Some(quals) = rest {
                for q in quals.split('+').map(str::trim).filter(|s| !s.is_empty()) {
                    if q == "TargetedPlayerCtrl" {
                        continue;
                    }
                    if matches!(
                        q,
                        "YouCtrl" | "OppCtrl" | "nonYouCtrl" | "Other" | "StrictlySelf" | "Self"
                    ) || q.contains("ControlledBy")
                        || q.contains("Targeted")
                    {
                        return None;
                    }
                    kept_parts.push(q);
                }
            }
            if !base_type_ok {
                return None;
            }
            if kept_parts.is_empty() {
                cleaned_branches.push(head.trim().to_string());
            } else {
                cleaned_branches.push(format!("{}.{}", head.trim(), kept_parts.join("+")));
            }
        }
        if cleaned_branches.is_empty() {
            return None;
        }
        let cards_expr = self.filter_expr(&cleaned_branches.join(","))?;
        let full_filter =
            format!("Filter::And(&[{cards_expr}, Filter::ControlledBy(PlayerRel::Chosen)])");
        let filter_name = self.body.filter_static("EACH", &full_filter);
        Some(vec![format!(
            "Effect::DealDamageEach {{ amount: {n}, filter: &{filter_name} }}"
        )])
    }

    /// Quality filter for `Protection | Gains$ ...` and `Choices$ AnyColor,...`.
    fn wave30_top_protection_quality(raw: &str) -> Option<&'static str> {
        match raw.trim() {
            "white" | "White" => Some("Filter::HasColor(ColorSet::from_slice(&[Color::White]))"),
            "blue" | "Blue" => Some("Filter::HasColor(ColorSet::from_slice(&[Color::Blue]))"),
            "black" | "Black" => Some("Filter::HasColor(ColorSet::from_slice(&[Color::Black]))"),
            "red" | "Red" => Some("Filter::HasColor(ColorSet::from_slice(&[Color::Red]))"),
            "green" | "Green" => Some("Filter::HasColor(ColorSet::from_slice(&[Color::Green]))"),
            "colorless" | "Colorless" => Some("Filter::IsColorless"),
            "Artifact" | "artifact" => Some("Filter::ARTIFACT"),
            "Creature" | "creature" => Some("Filter::CREATURE"),
            "Enchantment" | "enchantment" => Some("Filter::ENCHANTMENT"),
            "Instant" | "instant" => Some("Filter::INSTANT"),
            "Sorcery" | "sorcery" => Some("Filter::SORCERY"),
            "Planeswalker" | "planeswalker" => Some("Filter::PLANESWALKER"),
            "Land" | "land" => Some("Filter::LAND"),
            _ => None,
        }
    }

    /// Extended `Protection` handling: `Gains$ Choice | Choices$ AnyColor,<quality>`
    /// (Artifact / colorless) and non-color qualities in `Gains$`.
    pub(super) fn wave30_top_protection_effect(
        &self,
        p: &mut Params,
        duration: &str,
    ) -> Option<Vec<String>> {
        match p.take("Gains").as_deref() {
            Some("Choice") => {
                let choices = p.take("Choices")?;
                if choices == "AnyColor" {
                    return Some(vec![format!(
                        "Effect::ProtectionFromChosenColor {{ duration: {duration} }}"
                    )]);
                }
                let parts: Vec<&str> = choices
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                if parts.len() != 2 || !parts.contains(&"AnyColor") {
                    return None;
                }
                let other = parts.iter().copied().find(|&part| part != "AnyColor")?;
                let other_filter = match other {
                    "Artifact" => "Filter::ARTIFACT",
                    "colorless" | "Colorless" => "Filter::IsColorless",
                    _ => return None,
                };
                Some(vec![format!(
                    "Effect::ChooseOne {{ choices: &[Effect::ProtectionFromChosenColor {{ duration: {duration} }}, Effect::continuous(&Filter::This, Modifier::ProtectionFrom(&{other_filter}), {duration})] }}"
                )])
            }
            Some(gains) => {
                let mut out = Vec::new();
                for part in gains.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    let from = self
                        .protection_filter(&format!("Protection from {part}"))
                        .or_else(|| {
                            Self::wave30_top_protection_quality(part).map(str::to_string)
                        })?;
                    out.push(format!(
                        "Effect::continuous(&Filter::This, Modifier::ProtectionFrom(&{from}), {duration})"
                    ));
                }
                if out.is_empty() {
                    return None;
                }
                Some(out)
            }
            None => None,
        }
    }

    /// Extended `TwoPiles` forms:
    /// 1. Target player battlefield piles where the chosen pile is sacrificed.
    /// 2. Your graveyard piles where an opponent chooses one pile to exile and
    ///    the other returns to the battlefield.
    pub(super) fn wave30_top_two_piles_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        self.wave30_top_two_piles_battlefield_sac(p, target, targets_here)
            .or_else(|| self.wave30_top_two_piles_graveyard(p, target, targets_here))
    }

    fn wave30_top_two_piles_battlefield_sac(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here
            && target == Some("TargetSpec::Player(PlayerRel::Chosen)")
            && p.peek("Separator") == Some("You")
            && p.peek("Zone") == Some("Battlefield")
            && !p.has("UnchosenPile")
            && !p.has("Defined")
            && !p.has("Chooser")
        {
            let mut probe = p.clone();
            probe.take("Separator");
            probe.take("Zone");
            let valid = probe.take("ValidCards")?;
            let chosen = probe.take("ChosenPile")?;
            if !probe.exhausted() {
                return None;
            }
            let body = self.svars.get(chosen.trim())?.clone();
            let (api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            let sac_valid = sp.take("ValidCards")?;
            if api != "SacrificeAll"
                || !sp.exhausted()
                || sac_valid.trim() != format!("{}.IsRemembered", valid.trim())
            {
                return None;
            }
            let base = self.filter_expr(&valid)?;
            let filter = format!("Filter::And(&[{base}, Filter::ControlledBy(PlayerRel::Chosen)])");
            let filter = self.body.filter_static("TWO_PILES", &filter);
            *p = probe;
            return Some(vec![format!(
                "Effect::SeparateIntoTwoPiles {{ \
                 separator: PlayerRel::You, \
                 pile_chooser: PlayerRel::Chosen, \
                 zone: ZoneSel::Battlefield, \
                 filter: &{filter}, \
                 only_found: false, \
                 chosen_pile: &[Effect::RepeatEachObject {{ \
                 zone: ZoneSel::Battlefield, \
                 filter: &Filter::Any, \
                 only_found: true, \
                 then: &[Effect::SacrificeEvent] \
                 }}], \
                 unchosen_pile: &[] \
                 }}"
            )]);
        }

        None
    }

    fn wave30_top_two_piles_graveyard(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if !targets_here
            && target.is_none()
            && p.peek("Defined") == Some("You")
            && p.peek("Separator") == Some("You")
            && p.peek("Chooser") == Some("Opponent")
            && p.peek("Zone") == Some("Graveyard")
            && p.has("ChosenPile")
            && p.has("UnchosenPile")
        {
            let mut probe = p.clone();
            probe.take("Defined");
            probe.take("Separator");
            probe.take("Chooser");
            probe.take("Zone");
            let valid = probe.take("ValidCards")?;
            let chosen_name = probe.take("ChosenPile")?;
            let unchosen_name = probe.take("UnchosenPile")?;
            if !probe.exhausted() {
                return None;
            }
            let chosen_move = self.wave30_top_graveyard_pile_move(&chosen_name)?;
            let unchosen_move = self.wave30_top_graveyard_pile_move(&unchosen_name)?;
            let filter_expr = self.filter_expr_in_zone(&valid, true)?;
            let filter_name = self.body.filter_static("TWO_PILES", &filter_expr);
            *p = probe;
            return Some(vec![format!(
                "Effect::SeparateIntoTwoPiles {{ \
                 separator: PlayerRel::You, \
                 pile_chooser: PlayerRel::Opponent, \
                 zone: ZoneSel::GraveyardYou, \
                 filter: &{filter_name}, \
                 only_found: false, \
                 chosen_pile: &[Effect::ChooseCardEx {{ \
                 chooser: PlayerRel::You, \
                 zone: ChooseZone::Found, \
                 filter: &Filter::Any, \
                 min: 0, \
                 max: Amount::Fixed(0), \
                 reveal_chosen: false, \
                 movement: ChooseMove::None, \
                 not_chosen_movement: {chosen_move}, \
                 then: &[], \
                 for_unchosen: &[] \
                 }}], \
                 unchosen_pile: &[Effect::ChooseCardEx {{ \
                 chooser: PlayerRel::You, \
                 zone: ChooseZone::Found, \
                 filter: &Filter::Any, \
                 min: 0, \
                 max: Amount::Fixed(0), \
                 reveal_chosen: false, \
                 movement: ChooseMove::None, \
                 not_chosen_movement: {unchosen_move}, \
                 then: &[], \
                 for_unchosen: &[] \
                 }}] \
                 }}"
            )]);
        }

        None
    }

    /// Lower a `DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard | Destination$ ...`
    /// pile-action sub-ability into a `ChooseMove` expression.
    fn wave30_top_graveyard_pile_move(&self, svar_name: &str) -> Option<&'static str> {
        let body = self.svars.get(svar_name.trim())?;
        let (api, mut sp) = Params::parse(body)?;
        sp.drop_prose();
        if api != "ChangeZone"
            || sp.take("Defined").as_deref() != Some("Remembered")
            || sp.take("Origin").as_deref() != Some("Graveyard")
        {
            return None;
        }
        let dest = sp.take("Destination")?;
        let tapped = match sp.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if !sp.exhausted() {
            return None;
        }
        match dest.as_str() {
            "Exile" if !tapped => Some("ChooseMove::Exile"),
            "Battlefield" if !tapped => Some("ChooseMove::Battlefield { tapped: false }"),
            "Battlefield" if tapped => Some("ChooseMove::Battlefield { tapped: true }"),
            "Hand" if !tapped => Some("ChooseMove::Hand"),
            _ => None,
        }
    }

    /// Symmetric two-creature `TargetOnly` -> `DB$ MustBlock` chain:
    /// "Target creature blocks target creature this turn if able."
    pub(super) fn wave30_top_try_target_only_must_block(
        &self,
        p: &Params,
        targets_here: bool,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if !targets_here
            || chain.second_target.is_some()
            || chain.target.as_deref() != Some("TargetSpec::Object(&Filter::CREATURE)")
            || chain.target_exact.is_some()
            || chain.target_up_to.is_some()
            || chain.target_is_x
            || chain.target_up_to_x
            || chain.target_constraint.is_some()
            || !p.exhausted()
        {
            return None;
        }
        let body = self.svars.get(sub?.trim())?;
        let (api, mut sp) = Params::parse(body)?;
        sp.drop_prose();
        if api != "MustBlock"
            || sp.take("DefinedAttacker").as_deref() != Some("ParentTarget")
            || sp.take("ValidTgts").as_deref() != Some("Creature")
        {
            return None;
        }
        sp.take("TgtPrompt");
        if !sp.exhausted() {
            return None;
        }
        chain.second_target = Some("TargetSpec::Object(&Filter::CREATURE)".to_string());
        Some(vec![
            "Effect::MustBlockIfAble { \
             blocker: TargetSpec::Object(&Filter::CREATURE), \
             attacker: TargetSpec::Object(&Filter::CREATURE), \
             this_combat_only: false \
             }"
            .to_string(),
        ])
    }

    /// `SacrificeAll` with `Defined$ Enchanted` (non-LTB trigger) or `Defined$ Targeted`.
    pub(super) fn wave30_top_sacrifice_all_defined(
        &self,
        defined: Option<&str>,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        match defined {
            Some("Enchanted")
                if !self.on_a_spell
                    && !self.cost_sacrifices_self
                    && target.is_none()
                    && self.trigger_mode.as_deref() != Some("ChangesZone") =>
            {
                Some(vec![
                    "Effect::SacrificeAll { filter: &Filter::AttachedToBySource }".to_string(),
                ])
            }
            Some("Targeted")
                if targets_here
                    && single_target
                    && target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
            {
                Some(vec![
                    "Effect::RememberTargetsThen { then: &[Effect::SacrificeAll { filter: &Filter::IsRemembered }] }"
                        .to_string(),
                ])
            }
            _ => None,
        }
    }

    /// Parse `UnlessCost$ Mill<N>` for `payer == "PlayerRel::You"` (non-switched).
    pub(super) fn wave30_top_parse_mill_unless(
        payer: &str,
        switched: bool,
        raw_cost: &str,
    ) -> Option<u8> {
        if payer != "PlayerRel::You" || switched {
            return None;
        }
        let inner = raw_cost.strip_prefix("Mill<")?.strip_suffix('>')?;
        let n: u8 = inner.trim().parse().ok()?;
        (1..=20).contains(&n).then_some(n)
    }

    /// Self-`Destroy` with `RememberDestroyed$ True`, `UnlessCost$`, `UnlessPayer$ You`,
    /// and a follow-up `SubAbility$` gated on `ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1`
    /// (with optional trailing `Cleanup | ClearRemembered$ True`).
    pub(super) fn wave30_top_try_destroy_self_unless_then(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || chain.target.is_some()
            || chain.second_target.is_some()
            || p.peek("Defined") != Some("Self")
            || p.peek("RememberDestroyed") != Some("True")
            || p.peek("UnlessPayer") != Some("You")
            || !p.has("UnlessCost")
            || p.has("UnlessSwitched")
            || p.has("UnlessResolveSubs")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Defined");
        probe.take("RememberDestroyed");
        probe.take("UnlessPayer");
        let raw_cost = probe.take("UnlessCost")?;
        let no_regen = match probe.take("NoRegen").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if !probe.exhausted() {
            return None;
        }
        let price = self.unless_price(raw_cost.trim())?;

        let sub_body = self.svars.get(sub?.trim())?.clone();
        let (sub_api, mut sp) = Params::parse(&sub_body)?;
        sp.drop_prose();
        if sp.take("ConditionDefined").as_deref() != Some("Remembered")
            || sp.take("ConditionPresent").as_deref() != Some("Card")
            || !matches!(sp.take("ConditionCompare").as_deref(), Some("GE1" | "EQ1"))
        {
            return None;
        }
        if let Some(tail_name) = sp.take("SubAbility") {
            let tail_body = self.svars.get(tail_name.trim())?;
            let (tail_api, mut tp) = Params::parse(tail_body)?;
            tp.drop_prose();
            if tail_api != "Cleanup"
                || tp.take("ClearRemembered").as_deref() != Some("True")
                || !tp.exhausted()
            {
                return None;
            }
        }
        let sub_effects = self.effect_of(&sub_api, &mut sp, None, false, false)?;
        if !sp.exhausted() || sub_effects.is_empty() {
            return None;
        }

        let destroy_op = if no_regen {
            "Effect::destroy_no_regen(TargetSpec::ThisObject)"
        } else {
            "Effect::destroy(TargetSpec::ThisObject)"
        };
        let seq = format!(
            "Effect::Sequence(&[{destroy_op}, Effect::IfCondition {{ \
             condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Destroyed(&Filter::Any)), 1), \
             then: &[{}], \
             otherwise: &[] \
             }}])",
            sub_effects.join(", ")
        );
        match price {
            Price::Printed(cost) => Some(vec![format!(
                "Effect::PlayerMayPayManaOr {{ player: PlayerRel::You, cost: mana!(\"{cost}\"), effect: &{seq} }}"
            )]),
            Price::Generic(mana) => Some(vec![format!(
                "Effect::PlayerMayPayOr {{ player: PlayerRel::You, mana: {mana}, effect: &{seq} }}"
            )]),
            Price::Part(_)
            | Price::RepeatedMana { .. }
            | Price::Together(_)
            | Price::ItsManaCost => None,
        }
    }

    /// `Token | RememberTokens$ True | SubAbility$ DBEffect` where `DBEffect`
    /// registers a permanent `Card.EffectSource` leaves-the-battlefield trigger
    /// that exiles the remembered created tokens (with optional trailing
    /// `Cleanup | ClearRemembered$ True`).
    pub(super) fn wave30_top_try_token_ltb_exile(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if self.on_a_spell || p.peek("RememberTokens") != Some("True") {
            return None;
        }
        let eff_name = sub.as_deref()?;
        let eff_body = self.svars.get(eff_name.trim())?.clone();
        let (eff_api, mut ep) = Params::parse(&eff_body)?;
        ep.drop_prose();
        if eff_api != "Effect"
            || !matches!(
                ep.take("RememberObjects").as_deref(),
                Some("Remembered" | "RememberedLKI")
            )
            || ep.take("Duration").as_deref() != Some("Permanent")
        {
            return None;
        }
        if !matches!(
            ep.take("ForgetOnMoved").as_deref(),
            None | Some("Battlefield")
        ) {
            return None;
        }
        let trig_name = ep.take("Triggers")?;
        let next_sub = ep.take("SubAbility");
        if !ep.exhausted() {
            return None;
        }
        let after_cleanup = if let Some(ref cleanup_name) = next_sub {
            let cleanup_body = self.svars.get(cleanup_name.trim())?;
            let (c_api, mut cp) = Params::parse(cleanup_body)?;
            cp.drop_prose();
            if c_api == "Cleanup" && cp.take("ClearRemembered").as_deref() == Some("True") {
                let tail = cp.take("SubAbility");
                if !cp.exhausted() {
                    return None;
                }
                tail
            } else {
                next_sub
            }
        } else {
            None
        };

        let trig_body = self.svars.get(trig_name.trim())?;
        let (trig_api, mut tp) = Params::parse(trig_body)?;
        tp.drop_prose();
        if trig_api != "ChangesZone"
            || tp.take("Origin").as_deref() != Some("Battlefield")
            || tp.take("Destination").as_deref() != Some("Any")
            || tp.take("ValidCard").as_deref() != Some("Card.EffectSource")
        {
            return None;
        }
        let exec_name = tp.take("Execute")?;
        if !tp.exhausted() {
            return None;
        }

        let exec_body = self.svars.get(exec_name.trim())?;
        let (exec_api, mut xp) = Params::parse(exec_body)?;
        xp.drop_prose();
        let delayed_effect = if exec_api == "ChangeZone"
            && xp.take("Defined").as_deref() == Some("Remembered")
            && xp.take("Origin").as_deref() == Some("Battlefield")
            && xp.take("Destination").as_deref() == Some("Exile")
            && xp.exhausted()
        {
            "Effect::exile(TargetSpec::EventObject)"
        } else {
            return None;
        };

        let mut token_p = p.clone();
        token_p.take("RememberTokens");
        let mut effects = self.token_effect(&mut token_p, target, targets_a_player)?;
        if !token_p.exhausted() {
            return None;
        }
        *p = token_p;
        *sub = after_cleanup;
        effects.push(format!(
            "Effect::WhenSourceLeavesBattlefieldForCreatedTokens {{ effects: &[{delayed_effect}] }}"
        ));
        Some(effects)
    }

    /// Bare `ChangeTargets` targeting a spell (without `singleTarget`,
    /// `DefinedMagnet$`, `ChangeSingleTarget$`, or `Optional$`): allows
    /// choosing new targets (`Effect::MayDo { effects: &[Effect::ChooseNewTargets] }`).
    pub(super) fn wave30_top_bare_spell_change_targets(
        target_spec: &str,
        raw_type: Option<&str>,
        optional: bool,
        single_target_stack: bool,
        magnet: Option<&str>,
        change_single: bool,
    ) -> Option<Vec<String>> {
        if !optional
            && !single_target_stack
            && magnet.is_none()
            && !change_single
            && raw_type == Some("Spell")
            && target_spec.starts_with("TargetSpec::Spell(")
        {
            return Some(vec![
                "Effect::MayDo { effects: &[Effect::ChooseNewTargets] }".to_string(),
            ]);
        }
        None
    }

    /// Allow `CopyEventSpellOrAbility` on `AbilityCast` triggers only when the
    /// trigger will not misread a mandatory copy as `Effect::MayDo` due to an
    /// extraneous `OptionalDecider$ You` on an Oracle with no optional copy/cost.
    pub(super) fn wave30_top_allow_ability_cast_copy(&self) -> bool {
        if self.oracle.is_empty() {
            return true;
        }
        let lc = self.oracle.to_ascii_lowercase();
        lc.contains("may pay") || lc.contains("may copy")
    }
}
