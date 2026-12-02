//! Wave 29 Lane 2 (`Effect` / `Phase` / `DelayedTrigger` / `Static` / `Phases`):
//!
//! 1. **Self-exile delayed return (`DelayedTrigger` + `Effect::ExileSource`)**:
//!    - `RememberObjects$ Remembered` after `Effect::ExileSource` maps to
//!      `TriggerRemember::EachExiledThisWay` (the journal records
//!      `ZoneChanged { to: Zone::Exile, cause: Cause::Effect }`).
//!    - Delayed return `ChangeZone | Defined$ DelayTriggerRememberedLKI |
//!      Origin$ Exile[,Command] | Destination$ Battlefield` (with optional
//!      `Tapped$`, `GainControl$`, and permanent `Haste` follow-up `Pump`) lowers
//!      to `Effect::MoveAndModify` with `expected_origin: Some(ZoneRef::Exile)`.
//! 2. **`Effect` API & Emblem subfamilies (`wave29_effects_effect_api`,
//!    `wave29_effects_static_effect_line`, `wave29_effects_collect_emblem_replacements`)**:
//!    - Attached-host full damage redirection to the host for you and permanents
//!      you control (`Modifier::RedirectDamageToAffected` with
//!      `DamageRecipients::PlayersOrTheirPermanents(PlayerRel::You)`).
//!    - Temporary graveyard spell-casting paired with graveyard-to-exile
//!      replacement for nonland spells (`Modifier::CastSpellsFromGraveyard` +
//!      `Modifier::ExileInsteadOfYourGraveyard`).
//!    - `Mode$ Continuous | AddHiddenKeyword$` attack/block locks in `Effect`
//!      (`Modifier::CantBlock(&Filter::Any)`, `Modifier::CantAttack`).
//!    - `Mode$ CantAttack,CantBlock,CantBeActivated` without `ValidSA$`
//!      (all activated abilities via `Modifier::CantActivate`).
//!    - Damage-multiplier source/recipient aliases (`Card.YouCtrl,Emblem.YouCtrl`
//!      and `Permanent.OppCtrl,Opponent`).
//!    - Inert AI-hint keys on `Triggers$` `Effect` lines.
//!    - Command-zone emblem `ReplacementEffects$` for `GameLoss`/`GameWin`
//!      (`Layer$ CantHappen`) and `LifeReduced` damage-floor replacements.
//! 3. **Computed P/T, Amounts, & `CheckSVar` conditions**:
//!    - Opponent total poison counters (`Amount::PlayerCounters`).
//!    - Binary sum of two static P/T `SVars` (`Amount::Sum`).
//!    - `PlayerCountPropertyYou$OpponentsAttackedThisTurn`
//!      (`Amount::OpponentsAttackedThisTurn`).
//!    - Opponent empty hand (`Condition::OpponentHasNoCardsInHand`).
//!    - Any player at or below half starting life
//!      (`Condition::AnyPlayerLifeAtMostHalfStarting`).
//!    - Distinct card types among cards exiled with source
//!      (`Amount::DistinctCardTypesInZone` in `ZoneSel::Exile`).
//!    - Day / Night named conditions (`Condition::IsDay`, `Condition::IsNight`).
//! 4. **Static ability, `Phases`, `AddTurn`, & Bookkeeping extensions**:
//!    - Self-scoped `CantPreventDamage` (`Modifier::DamageCantBePrevented` on `Filter::This`).
//!    - Self-scoped instant-speed loyalty activation (`Modifier::MayActivateLoyaltyAsInstant`).
//!    - Multi-turn self `AddTurn` (`NumTurns$ 2..=4`).
//!    - Self phase-out after an earlier targeted step in the same chain,
//!      land-group phase-out (`Defined$ Valid Land.YouCtrl`), and
//!      `Defined$ Targeted | RememberAffected$ True` phase-out until source leaves.
//!    - Idle-last-turn attack restriction bookkeeping idiom
//!      (`Modifier::CantAttackPlayerIdleLastTurn`).

use super::effects::EffectSubject;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// Recognizes `RememberObjects$ Remembered` following `Effect::ExileSource`
    /// as `TriggerRemember::EachExiledThisWay`.
    pub(super) fn wave29_effects_self_blink_remember(
        raw_rem: Option<&str>,
        chain: &Chain,
    ) -> Option<&'static str> {
        if raw_rem == Some("Remembered") && chain.effects.iter().any(|e| e == "Effect::ExileSource")
        {
            Some("TriggerRemember::EachExiledThisWay")
        } else {
            None
        }
    }

    /// Delayed-trigger return from exile (`Defined$ DelayTriggerRememberedLKI |
    /// Origin$ Exile[,Command] | Destination$ Battlefield`) to the battlefield,
    /// including optional `Tapped$`, `GainControl$`, and a permanent `Haste`
    /// follow-up `Pump` on `Defined$ Remembered`.
    pub(super) fn wave29_effects_delayed_exile_return(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if !self.in_delayed {
            return None;
        }
        p.drop_prose();
        if !matches!(
            p.take("Defined").as_deref(),
            Some("DelayTriggerRememberedLKI" | "DelayTriggerRemembered")
        ) || !matches!(p.take("Origin").as_deref(), Some("Exile" | "Exile,Command"))
            || p.take("Destination").as_deref() != Some("Battlefield")
        {
            return None;
        }
        let owner_control = match p.take("GainControl").as_deref() {
            None | Some("False") => true,
            Some("True") => false,
            Some(other) => {
                return self.deny(format!(
                    "a delayed exile return with `GainControl$ {other}`"
                ));
            }
        };
        // Guard against scripts that omit `GainControl$ True` when the printed
        // text returns the card under your control rather than its owner's.
        if owner_control {
            let lower = self.oracle.to_ascii_lowercase();
            if lower.contains("under your control") && !lower.contains("owner's control") {
                return self.deny(
                    "a delayed exile return omitting `GainControl$ True` against `under your control` text"
                        .to_string(),
                );
            }
        }
        let tapped = match p.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(other) => {
                return self.deny(format!("a delayed exile return with `Tapped$ {other}`"));
            }
        };
        if !p.exhausted() {
            return None;
        }
        let mut modifiers = Vec::new();
        if let Some(sub_name) = sub.as_deref()
            && let Some(sub_body) = self.svars.get(sub_name.trim()).cloned()
            && let Some((sub_api, mut sp)) = Params::parse(&sub_body)
        {
            sp.drop_prose();
            if sub_api == "Pump"
                && sp.take("Defined").as_deref() == Some("Remembered")
                && sp.take("KW").as_deref() == Some("Haste")
                && sp.take("Duration").as_deref() == Some("Permanent")
            {
                let next = sp.take("SubAbility");
                if sp.exhausted() {
                    modifiers.push("Modifier::GrantKeyword(Keyword::Haste)".to_string());
                    *sub = next;
                }
            }
        }
        Some(vec![Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::EventObject)",
            Some("ZoneRef::Exile"),
            false,
            owner_control,
            tapped,
            None,
            None,
            &modifiers,
            "Duration::Indefinitely",
        )])
    }

    /// Normalizes combined card-or-emblem source strings for `Effect` damage
    /// multipliers/adders (`eval::matches_damage_source` checks both cards and
    /// emblems under `Filter::ControlledByYou`).
    pub(super) fn wave29_effects_normalize_damage_source(raw: &str) -> &str {
        match raw.trim() {
            "Card.YouCtrl,Emblem.YouCtrl" | "Emblem.YouCtrl,Card.YouCtrl" => "Card.YouCtrl",
            "Card.OppCtrl,Emblem.OppCtrl" | "Emblem.OppCtrl,Card.OppCtrl" => "Card.OppCtrl",
            other => other,
        }
    }

    /// Reads safe command-zone emblem `ReplacementEffects$` `SVars` (`GameLoss` /
    /// `GameWin` with `Layer$ CantHappen`, and `LifeReduced` damage-floor
    /// shields) into emblem `AbilityDef::Static` abilities.
    pub(super) fn wave29_effects_collect_emblem_replacements(
        &mut self,
        svar_list: &str,
        saved_enter_len: usize,
        out: &mut Vec<String>,
    ) -> Option<()> {
        for svar_name in svar_list
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let body = self.svars.get(svar_name)?.clone();
            if body.contains("Card.Self")
                || body.contains("EffectSource")
                || body.contains("IsRemembered")
                || body.contains("Enchanted")
                || body.contains("Equipped")
                || body.contains("RememberedPlayer")
                || body.contains("ChosenCard")
                || body.contains("Imprinted")
            {
                return None;
            }
            let (event, probe) = Params::parse(&body)?;
            let supported = match event.as_str() {
                "GameLoss" | "GameWin" => {
                    probe.peek("Layer") == Some("CantHappen") && !probe.has("ReplaceWith")
                }
                "LifeReduced" => probe.peek("IsDamage") == Some("True") && probe.has("ReplaceWith"),
                _ => false,
            };
            if !supported {
                return None;
            }
            let mut parts: Vec<&str> = body
                .split('|')
                .map(str::trim)
                .filter(|part| {
                    !part.is_empty()
                        && *part != "ActiveZones$ Command"
                        && *part != "ActiveZones$ Battlefield"
                })
                .collect();
            parts.push("ActiveZones$ Battlefield");
            let normalized = parts.join(" | ");

            let prev_len = self.body.abilities.len();
            let saved_on_spell = std::mem::replace(&mut self.on_a_spell, false);
            let ok = if event == "LifeReduced" {
                Params::parse(&normalized).and_then(|(_, np)| self.replace_life_reduced(np))
            } else {
                self.replacement(&normalized)
            };
            self.on_a_spell = saved_on_spell;
            ok?;
            if self.body.enter_modifiers.len() != saved_enter_len
                || self.body.abilities.len() <= prev_len
            {
                self.body.abilities.truncate(prev_len);
                self.body.enter_modifiers.truncate(saved_enter_len);
                return None;
            }
            let emitted: Vec<String> = self
                .body
                .abilities
                .drain(prev_len..)
                .map(|a| {
                    // `Modifier::DamageLifeLossFloor` ignores `filter` and reads
                    // `controller`/`players` directly; rewrite `Filter::This`
                    // to `Filter::Any` so command-zone emblem checks pass cleanly.
                    a.replace(
                        "static_ability!(Filter::This, Modifier::DamageLifeLossFloor",
                        "static_ability!(Filter::Any, Modifier::DamageLifeLossFloor",
                    )
                })
                .collect();
            if emitted
                .iter()
                .any(|a| !a.starts_with("static_ability!(") || a.contains("Filter::This"))
            {
                return None;
            }
            out.extend(emitted);
        }
        Some(())
    }

    /// Recognizes the four-rule idle-last-turn attack-lock bookkeeping idiom
    /// (`S:Mode$ CantAttack | ValidCard$ Creature | Target$ Player.!IsRemembered`
    /// paired with the active-player spell-cast, nontoken-ETB, and turn-begin
    /// cleanup static triggers) and lowers it to
    /// `Modifier::CantAttackPlayerIdleLastTurn`.
    pub(super) fn wave29_effects_try_idle_last_turn_rules(
        &mut self,
        rules: &[(char, String)],
    ) -> bool {
        if rules.len() != 4 {
            return false;
        }
        let mut saw_static = false;
        let mut saw_cast = false;
        let mut saw_etb = false;
        let mut saw_turn_begin = false;
        for (kind, spec) in rules {
            let Some((mode, mut p)) = Params::parse(spec) else {
                return false;
            };
            p.drop_prose();
            match (*kind, mode.as_str()) {
                ('S', "CantAttack")
                    if !saw_static
                        && p.take("ValidCard").as_deref() == Some("Creature")
                        && p.take("Target").as_deref() == Some("Player.!IsRemembered")
                        && p.exhausted() =>
                {
                    saw_static = true;
                }
                ('T', "SpellCast")
                    if !saw_cast
                        && p.take("ValidCard").as_deref() == Some("Card")
                        && p.take("ValidActivatingPlayer").as_deref()
                            == Some("Player.Active+!IsRemembered")
                        && p.take("Static").as_deref() == Some("True")
                        && matches!(
                            p.take("TriggerZones").as_deref(),
                            None | Some("Battlefield")
                        ) =>
                {
                    let Some(exec) = p.take("Execute") else {
                        return false;
                    };
                    if !p.exhausted() || !self.is_remember_triggered_controller(&exec) {
                        return false;
                    }
                    saw_cast = true;
                }
                ('T', "ChangesZone")
                    if !saw_etb
                        && p.take("Origin").as_deref() == Some("Any")
                        && p.take("Destination").as_deref() == Some("Battlefield")
                        && p.take("ValidCard").as_deref()
                            == Some("Card.ActivePlayerCtrl+!token")
                        && p.take("Static").as_deref() == Some("True")
                        && matches!(
                            p.take("TriggerZones").as_deref(),
                            None | Some("Battlefield")
                        ) =>
                {
                    let Some(exec) = p.take("Execute") else {
                        return false;
                    };
                    if !p.exhausted() || !self.is_remember_triggered_controller(&exec) {
                        return false;
                    }
                    saw_etb = true;
                }
                ('T', "TurnBegin")
                    if !saw_turn_begin
                        && p.take("ValidPlayer").as_deref() == Some("Player")
                        && p.take("Static").as_deref() == Some("True")
                        && matches!(
                            p.take("TriggerZones").as_deref(),
                            None | Some("Battlefield")
                        ) =>
                {
                    let Some(exec) = p.take("Execute") else {
                        return false;
                    };
                    let Some(body) = self.svars.get(exec.trim()).cloned() else {
                        return false;
                    };
                    let Some((api, mut ep)) = Params::parse(&body) else {
                        return false;
                    };
                    ep.drop_prose();
                    if !p.exhausted()
                        || api != "Cleanup"
                        || ep.take("ForgetDefined").as_deref() != Some("ActivePlayer")
                        || !ep.exhausted()
                    {
                        return false;
                    }
                    saw_turn_begin = true;
                }
                _ => return false,
            }
        }
        if saw_static && saw_cast && saw_etb && saw_turn_begin {
            self.body.abilities.push(
                "static_ability!(Filter::CREATURE, Modifier::CantAttackPlayerIdleLastTurn)"
                    .to_string(),
            );
            true
        } else {
            false
        }
    }

    fn is_remember_triggered_controller(&self, exec: &str) -> bool {
        let Some(body) = self.svars.get(exec.trim()) else {
            return false;
        };
        let Some((api, mut ep)) = Params::parse(body) else {
            return false;
        };
        ep.drop_prose();
        matches!(api.as_str(), "Bookkeeping" | "Pump")
            && ep.take("Defined").as_deref() == Some("TriggeredCardController")
            && ep.take("RememberObjects").as_deref() == Some("TriggeredCardController")
            && ep.exhausted()
    }

    /// Wave 29 Lane 2 `SP$/AB$/DB$ Effect` patterns probed at the start of
    /// `wave3_effect_api`.
    pub(super) fn wave29_effects_effect_api(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if let Some(fx) = self.wave29_effects_attached_redirect_all(p, target) {
            return Some(fx);
        }
        if let Some(fx) = self.wave29_effects_graveyard_nonland_exile(p, target) {
            return Some(fx);
        }
        None
    }

    /// `DB$ Effect | RememberObjects$ Enchanted/Equipped | Duration$ EndOfTurn |
    /// ReplacementEffects$ <R>` where `<R>` redirects all damage that would be
    /// dealt to you and permanents you control to the attached host.
    fn wave29_effects_attached_redirect_all(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell || target.is_some() || p.has("StaticAbilities") || p.has("Triggers") {
            return None;
        }
        if !matches!(
            p.peek("RememberObjects"),
            Some("Enchanted" | "Equipped" | "Attached")
        ) {
            return None;
        }
        let mut probe = p.clone();
        let _rem = probe.take("RememberObjects")?;
        let duration = match probe.take("Duration").as_deref() {
            None | Some("EndOfTurn" | "UntilEndOfTurn" | "End of Turn") => {
                "Duration::UntilEndOfTurn"
            }
            Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
            Some(_) => return None,
        };
        let repl_name = probe.take("ReplacementEffects")?;
        if repl_name.contains(',') {
            return None;
        }
        if let Some(ex) = probe.take("ExileOnMoved")
            && ex != "Battlefield"
        {
            return None;
        }
        if let Some(fg) = probe.take("ForgetOnMoved")
            && fg != "Battlefield"
        {
            return None;
        }
        if !probe.exhausted() {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (event, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        if event != "DamageDone"
            || !matches!(
                rp.take("ActiveZones").as_deref(),
                None | Some("Command" | "Battlefield")
            )
            || rp.has("IsCombat")
            || rp.has("ValidSource")
            || rp.has("PreventionEffect")
            || rp.has("Prevent")
        {
            return None;
        }
        let valid_target = rp.take("ValidTarget")?;
        if !matches!(
            valid_target.trim(),
            "You,Permanent.YouCtrl" | "Permanent.YouCtrl,You"
        ) {
            return None;
        }
        if rp.take("DamageTarget").as_deref() != Some("Remembered") {
            return None;
        }
        let replace_with = rp.take("ReplaceWith")?;
        if !rp.exhausted() {
            return None;
        }
        let rw_body = self.svars.get(replace_with.trim())?.clone();
        let (rw_api, mut rwp) = Params::parse(&rw_body)?;
        rwp.drop_prose();
        if rw_api != "ReplaceEffect"
            || rwp.take("VarName").as_deref() != Some("Affected")
            || rwp.take("VarValue").as_deref() != Some("Remembered")
            || !matches!(rwp.take("VarType").as_deref(), None | Some("Card"))
            || rwp.has("SubAbility")
            || !rwp.exhausted()
        {
            return None;
        }
        *p = probe;
        Some(vec![format!(
            "Effect::AddGlobalTempModifier {{ filter: &Filter::AttachedToBySource, \
             modifier: Modifier::RedirectDamageToAffected {{ \
             recipients: DamageRecipients::PlayersOrTheirPermanents(PlayerRel::You), \
             combat_only: false }}, duration: {duration} }}"
        )])
    }

    /// `DB$ Effect | StaticAbilities$ <PlayGy> | ReplacementEffects$ <GyToExile>`
    /// granting `CastSpellsFromGraveyard` + `ExileInsteadOfYourGraveyard` this turn.
    fn wave29_effects_graveyard_nonland_exile(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target.is_some()
            || p.has("Triggers")
            || p.has("RememberObjects")
            || p.has("ExileOnMoved")
            || p.has("ForgetOnMoved")
        {
            return None;
        }
        let mut probe = p.clone();
        let duration = match probe.take("Duration").as_deref() {
            None | Some("EndOfTurn" | "UntilEndOfTurn" | "End of Turn") => {
                "Duration::UntilEndOfTurn"
            }
            Some(_) => return None,
        };
        let st_name = probe.take("StaticAbilities")?;
        let repl_name = probe.take("ReplacementEffects")?;
        if st_name.contains(',') || repl_name.contains(',') {
            return None;
        }
        probe.take("AINoRecursiveCheck");
        if !probe.exhausted() {
            return None;
        }
        let st_body = self.svars.get(st_name.trim())?.clone();
        let (st_mode, mut st) = Params::parse(&st_body)?;
        st.drop_prose();
        if st_mode != "Continuous"
            || !matches!(
                st.take("Affected").as_deref(),
                Some("Card.YouCtrl+nonLand" | "Card.YouOwn+nonLand" | "Card.nonLand+YouOwn")
            )
            || st.take("AffectedZone").as_deref() != Some("Graveyard")
            || st.take("MayPlay").as_deref() != Some("True")
            || !st.exhausted()
        {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (event, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        if event != "Moved"
            || !matches!(rp.take("ActiveZones").as_deref(), None | Some("Command"))
            || rp.take("Destination").as_deref() != Some("Graveyard")
            || !matches!(
                rp.take("ValidCard").as_deref(),
                Some("Card.!token+YouOwn" | "Card.YouOwn+!token" | "Card.YouOwn")
            )
        {
            return None;
        }
        let rw_name = rp.take("ReplaceWith")?;
        if !rp.exhausted() {
            return None;
        }
        let rw_body = self.svars.get(rw_name.trim())?.clone();
        let (rw_api, mut rwp) = Params::parse(&rw_body)?;
        rwp.drop_prose();
        if rw_api != "ChangeZone"
            || !matches!(rwp.take("Hidden").as_deref(), None | Some("True"))
            || !matches!(rwp.take("Origin").as_deref(), None | Some("All"))
            || rwp.take("Destination").as_deref() != Some("Exile")
            || rwp.take("Defined").as_deref() != Some("ReplacedCard")
            || !rwp.exhausted()
        {
            return None;
        }
        *p = probe;
        Some(vec![
            format!(
                "Effect::AddGlobalTempModifier {{ filter: &Filter::Any, \
                 modifier: Modifier::CastSpellsFromGraveyard, duration: {duration} }}"
            ),
            format!(
                "Effect::AddGlobalTempModifier {{ filter: &Filter::Any, \
                 modifier: Modifier::ExileInsteadOfYourGraveyard, duration: {duration} }}"
            ),
        ])
    }

    /// Emits `mods` onto either the remembered target(s) (`EffectSubject::Targets`
    /// with `Card.IsRemembered` / `Permanent.IsRemembered`) or via `emit_effect_modifiers`.
    fn emit_wave29_effect_mods(
        &mut self,
        subject: EffectSubject,
        affected: &str,
        mods: &[&str],
        target: Option<&str>,
        duration: &str,
    ) -> Option<Vec<String>> {
        if matches!(
            (subject, affected),
            (
                EffectSubject::Targets,
                "Card.IsRemembered" | "Permanent.IsRemembered"
            )
        ) {
            let tgt = target
                .filter(|t| t.starts_with("TargetSpec::Object("))
                .unwrap_or("TargetSpec::Object(&Filter::Any)");
            Some(
                mods.iter()
                    .map(|m| {
                        format!(
                            "Effect::AddTempModifier {{ target: {tgt}, modifier: {m},                              duration: {duration} }}"
                        )
                    })
                    .collect(),
            )
        } else {
            let mod_vec: Vec<String> = mods.iter().map(|m| (*m).to_string()).collect();
            self.emit_effect_modifiers(subject, affected, &mod_vec, duration)
        }
    }

    /// Additional `StaticAbilities$` line shapes inside `SP$/AB$/DB$ Effect`:
    /// - `Mode$ Continuous | Affected$ ... | AddHiddenKeyword$ CARDNAME can't block/attack.`
    /// - `Mode$ CantAttack,CantBlock,CantBeActivated | ValidCard$ ...` (no `ValidSA$`)
    pub(super) fn wave29_effects_static_effect_line(
        &mut self,
        mode: &str,
        st: &mut Params,
        subject: EffectSubject,
        target: Option<&str>,
        duration: &str,
    ) -> Option<Vec<String>> {
        if mode == "Continuous"
            && st.has("AddHiddenKeyword")
            && !st.has("AddKeyword")
            && !st.has("AddPower")
            && !st.has("AddToughness")
            && !st.has("SetPower")
            && !st.has("SetToughness")
            && !st.has("AddAbility")
            && !st.has("AddTrigger")
            && !st.has("RemoveAllAbilities")
        {
            let mut probe = st.clone();
            if !matches!(
                probe.take("AffectedZone").as_deref(),
                None | Some("Battlefield")
            ) {
                return None;
            }
            let affected = probe.take("Affected")?;
            let hidden = probe.take("AddHiddenKeyword")?;
            if !probe.exhausted() {
                return None;
            }
            let mut mods = Vec::new();
            for part in hidden.split('&').map(str::trim).filter(|s| !s.is_empty()) {
                match part {
                    "CARDNAME can't block." => mods.push("Modifier::CantBlock(&Filter::Any)"),
                    "CARDNAME can't attack." => mods.push("Modifier::CantAttack"),
                    _ => return None,
                }
            }
            if mods.is_empty() {
                return None;
            }
            let effects =
                self.emit_wave29_effect_mods(subject, &affected, &mods, target, duration)?;
            *st = probe;
            return Some(effects);
        }

        if mode == "CantAttack,CantBlock,CantBeActivated" && !st.has("ValidSA") {
            let mut probe = st.clone();
            if !matches!(
                probe.take("AffectedZone").as_deref(),
                None | Some("Battlefield")
            ) {
                return None;
            }
            let valid = probe.take("ValidCard")?;
            if !probe.exhausted() {
                return None;
            }
            let mods = [
                "Modifier::CantAttack",
                "Modifier::CantBlock(&Filter::Any)",
                "Modifier::CantActivate",
            ];
            let effects = self.emit_wave29_effect_mods(subject, &valid, &mods, target, duration)?;
            *st = probe;
            return Some(effects);
        }

        None
    }

    /// Strips inert AI-hint copy-paste fields on `Triggers$`-only `Effect` lines
    /// before `delayed_triggers_effect_api` checks for unclaimed parameters.
    pub(super) fn wave29_effects_preprocess_effect_triggers(&self, p: &mut Params) {
        if p.has("Triggers")
            && !p.has("StaticAbilities")
            && !p.has("ReplacementEffects")
            && p.peek("CounterType") == Some("P1P1")
            && p.peek("CounterNum") == Some("3")
            && p.peek("AddSVar").is_some_and(|s| {
                self.svars
                    .get(s.trim())
                    .is_some_and(|body| body.trim() == "SVar:HasAttackEffect:TRUE")
            })
        {
            p.take("CounterType");
            p.take("CounterNum");
            p.take("AddSVar");
        }
    }

    /// Computed P/T amounts for static `Continuous` abilities (`static_pt_amount`).
    pub(super) fn wave29_effects_static_pt_amount(&mut self, body: &str) -> Option<String> {
        let trimmed = body.trim();
        if trimmed == "Count$TotalOppPoisonCounters" {
            return Some(
                "Amount::PlayerCounters { player: PlayerRel::EachOpponent, \
                 kind: CounterKind::Poison }"
                    .to_string(),
            );
        }
        if let Some(rest) = trimmed.strip_prefix("SVar$")
            && let Some((lhs_var, rhs_var)) = rest.split_once("/Plus.")
            && !lhs_var.is_empty()
            && !rhs_var.is_empty()
            && !rhs_var.contains('/')
            && rhs_var.parse::<u32>().is_err()
        {
            let lhs_body = self.svars.get(lhs_var.trim())?.clone();
            let rhs_body = self.svars.get(rhs_var.trim())?.clone();
            let a = self
                .static_count_expr_ext(&lhs_body)
                .or_else(|| self.wave14_non_power_amount(&lhs_body))
                .or_else(|| self.wave29_effects_static_pt_amount(&lhs_body))?;
            let b = self
                .static_count_expr_ext(&rhs_body)
                .or_else(|| self.wave14_non_power_amount(&rhs_body))
                .or_else(|| self.wave29_effects_static_pt_amount(&rhs_body))?;
            return Some(format!("Amount::Sum {{ a: &{a}, b: &{b} }}"));
        }
        None
    }

    /// Wave 29 Lane 2 `CheckSVar$` conditions shared by static abilities,
    /// `ReduceCost`, and `Phase` triggers.
    pub(super) fn wave29_effects_svar_condition(&mut self, raw: &str, cmp: &str) -> Option<String> {
        let raw = raw.trim();
        let cmp = cmp.trim();
        if raw == "PlayerCountOpponents$LowestCardsInHand" {
            return match cmp {
                "EQ0" | "LE0" | "LT1" => Some("Condition::OpponentHasNoCardsInHand".to_string()),
                "GE1" | "GT0" => {
                    Some("Condition::Not(&Condition::OpponentHasNoCardsInHand)".to_string())
                }
                _ => None,
            };
        }
        if let Some(rest) = raw.strip_prefix("PlayerCountPlayers$ConditionLE")
            && let Some(half_var) = rest.strip_suffix(" LifeTotal")
            && self.svars.get(half_var.trim()).is_some_and(|s| {
                s.trim()
                    == "PlayerCountDefinedPlayer.PlayerUID_RelativePlayerUID$StartingLife/HalfDown"
            })
        {
            return match cmp {
                "GE1" | "GT0" => Some("Condition::AnyPlayerLifeAtMostHalfStarting".to_string()),
                "EQ0" | "LE0" | "LT1" => {
                    Some("Condition::Not(&Condition::AnyPlayerLifeAtMostHalfStarting)".to_string())
                }
                _ => None,
            };
        }
        if raw == "Count$ValidExile Card.ExiledWithSource$CardTypes" && !self.on_a_spell {
            return Self::wave15_amount_cmp(
                "Amount::DistinctCardTypesInZone { zone: ZoneSel::Exile, \
                 filter: &Filter::ExiledWithSource }",
                cmp,
            );
        }
        None
    }
}
