//! Tier-3 Engine Rank #1 Slice A: unified resolution-scoped `CaptureAffected`
//! event producers (`DealDamage`, `DamageAll`, `Manifest`, `ManifestDread`,
//! `TapAll`, `Discard.RememberDiscardingPlayers`, `ChoosePlayer`, `TargetOnly`),
//! player memory (`PlayerRel::{RememberedPlayer, RememberedOwner}`),
//! `Filter::BlockedByRemembered`, and remembered follow-ups (`Attach`, `Debuff`,
//! filtered `Defined$ Remembered.<Sub>`, and `ChangeZone` with `AtEOT$`).

use super::chains::LineFlags;
use super::constants::keyword_const;
use super::{Params, Tx};

impl Tx<'_> {
    /// Additional filter atoms available inside `Effect::CaptureAffected::then`.
    pub(super) fn goal_mem_a_remembered_filter_atom(&self, atom: &str) -> Option<&'static str> {
        self.capture_scope.as_ref()?;
        Some(match atom {
            "ControlledBy RememberedOwner" => "Filter::ControlledBy(PlayerRel::RememberedOwner)",
            "OwnedBy RememberedOwner" => "Filter::OwnedBy(PlayerRel::RememberedOwner)",
            "OwnedBy RememberedController" => "Filter::OwnedBy(PlayerRel::RememberedController)",
            "RememberedPlayerCtrl" | "ControlledBy RememberedPlayer" => {
                "Filter::ControlledBy(PlayerRel::RememberedPlayer)"
            }
            "RememberedPlayerOwn" | "OwnedBy RememberedPlayer" => {
                "Filter::OwnedBy(PlayerRel::RememberedPlayer)"
            }
            "BlockedByRemembered" | "blockedBy Remembered" => "Filter::BlockedByRemembered",
            _ => return None,
        })
    }

    /// Additional `PlayerRel` forms available inside `Effect::CaptureAffected::then`.
    pub(super) fn goal_mem_a_remembered_player_rel(&self, defined: &str) -> Option<&'static str> {
        self.capture_scope.as_ref()?;
        match defined {
            "RememberedOwner" | "Player.RememberedOwner" => Some("PlayerRel::RememberedOwner"),
            "RememberedPlayer" | "Player.RememberedPlayer" | "Player.IsRemembered" => {
                Some("PlayerRel::RememberedPlayer")
            }
            _ => None,
        }
    }

    /// Lower `ChoosePlayer` inside `CaptureAffected::first` (when `RememberChosen$ True`
    /// has already been consumed by `wave27c_capture_affected_chain`).
    pub(super) fn goal_mem_a_choose_player_first(p: &mut Params) -> Option<Vec<String>> {
        if !matches!(p.peek("Defined"), None | Some("You")) {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Defined");
        probe.take("ChoiceTitle");
        let random = match probe.take("Random").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let among = match probe.take("Choices").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some("Player.Other") => "PlayerRel::EachOtherPlayer",
            Some(_) => return None,
        };
        if !probe.exhausted() {
            return None;
        }
        *p = probe;
        let eff = if random {
            format!("Effect::ChoosePlayerAtRandom {{ among: {among} }}")
        } else {
            format!("Effect::ChoosePlayerFrom {{ among: {among} }}")
        };
        Some(vec![eff])
    }

    /// Lower Slice A `Defined$ Remembered[.<Sub>]` follow-ups inside `CaptureAffected::then`:
    /// - `Attach | Defined$ Remembered` -> `ForEachRemembered { AttachSelf { EventObject } }`
    /// - `Debuff | Defined$ Remembered[.<Sub>]` -> `ForEachRemembered { Modify(RemoveKeyword) }`
    /// - `ChangeZone | Origin$ Graveyard/Exile/Hand | Destination$ Battlefield | Defined$ Remembered | AtEOT$ ...`
    #[allow(clippy::too_many_lines)]
    pub(super) fn goal_mem_a_remembered_step(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        self.capture_scope.as_ref()?;
        if flags.targets_here {
            return None;
        }
        // Case A: `TapAll` / `UntapAll` with `ValidCards$ <F>.IsRemembered` (*Pathway Arrows*).
        if matches!(api, "TapAll" | "UntapAll")
            && p.peek("ValidCards")
                .is_some_and(|v| v.contains("IsRemembered") && !v.contains("!IsRemembered"))
        {
            let mut probe = p.clone();
            let valid = probe.take("ValidCards")?;
            probe.take("IsCurse");
            if !Self::only_condition_keys_left(&probe) {
                return None;
            }
            let stripped = Self::strip_is_remembered_all_alts(&valid)?;
            let expr = self.filter_expr(&stripped)?;
            let combined = format!("Filter::And(&[Filter::IsRemembered, {expr}])");
            let filter_name = self.body.filter_static("REMEMBERED", &combined);
            *p = probe;
            let eff = if api == "TapAll" {
                format!("Effect::TapAll {{ filter: &{filter_name} }}")
            } else {
                format!("Effect::UntapAll {{ filter: &{filter_name} }}")
            };
            return Some(vec![eff]);
        }

        // Case B: `ChangeZoneAll | ChangeType$ <F>.IsRemembered | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True`
        // (*Sorin, Lord of Innistrad* ultimate).
        if api == "ChangeZoneAll"
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Battlefield")
            && p.peek("GainControl") == Some("True")
            && p.peek("ChangeType")
                .is_some_and(|v| v.contains("IsRemembered") && !v.contains("!IsRemembered"))
        {
            let mut probe = p.clone();
            let ct = probe.take("ChangeType")?;
            probe.take("Origin");
            probe.take("Destination");
            probe.take("IsCurse");
            let gain = match probe.take("GainControl").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let tapped = match probe.take("Tapped").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            if !Self::only_condition_keys_left(&probe) {
                return None;
            }
            let stripped = Self::strip_is_remembered_all_alts(&ct)?;
            let expr = self.filter_expr_in_zone(&stripped, true)?;
            let filter_name = self.body.filter_static("REMEMBERED", &expr);
            let owner_control = !gain;
            *p = probe;
            return Some(vec![format!(
                "Effect::ForEachRemembered {{ filter: &{filter_name}, effects: &[                 Effect::MoveAndModify {{ subject: MoveSubject::Target(TargetSpec::EventObject),                  expected_origin: Some(ZoneRef::Graveyard), blink: false,                  owner_control: {owner_control}, tapped: {tapped}, face: None, counters: None,                  modifiers: &[], duration: Duration::Indefinitely, attach_source: false,                  when_source_leaves: None }}] }}"
            )]);
        }

        let defined = p.peek("Defined")?.trim().to_string();
        let sub_filter = if matches!(
            defined.as_str(),
            "Remembered" | "RememberedLKI" | "RememberedCard"
        ) {
            None
        } else {
            let rest = defined
                .strip_prefix("Remembered.")
                .or_else(|| defined.strip_prefix("RememberedLKI."))
                .or_else(|| defined.strip_prefix("RememberedCard."))?;
            Some(rest.to_string())
        };

        let loop_filter = if let Some(sub) = sub_filter.as_deref() {
            let expr = self.filter_expr(sub)?;
            format!("&{}", self.body.filter_static("REMEMBERED", &expr))
        } else {
            "&Filter::Any".to_string()
        };

        match api {
            "Attach" if !self.on_a_spell => {
                let mut probe = p.clone();
                probe.take("Defined");
                if probe.has("Object") && probe.peek("Object") != Some("Self") {
                    return None;
                }
                probe.take("Object");
                if !Self::only_condition_keys_left(&probe) {
                    return None;
                }
                *p = probe;
                Some(vec![format!(
                    "Effect::ForEachRemembered {{ filter: {loop_filter}, \
                     effects: &[Effect::AttachSelf {{ target: TargetSpec::EventObject }}] }}"
                )])
            }
            "Debuff" => {
                let mut probe = p.clone();
                probe.take("Defined");
                probe.take("IsCurse");
                let duration = match probe.take("Duration").as_deref() {
                    None => "Duration::UntilEndOfTurn",
                    Some("UntilEndOfCombat") => "Duration::UntilEndOfCombat",
                    Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
                    Some("Permanent") => "Duration::Indefinitely",
                    Some(_) => return None,
                };
                let kw = probe.take("Keywords")?;
                let mut inner_effs = Vec::new();
                for part in kw.split('&').map(str::trim).filter(|s| !s.is_empty()) {
                    let modifier = if part == "Bands with other" {
                        "Modifier::LoseAllBandsWithOther".to_string()
                    } else {
                        let bit = keyword_const(part)?;
                        format!("Modifier::RemoveKeyword({bit})")
                    };
                    inner_effs.push(format!(
                        "Effect::ModifyEvent {{ modifier: {modifier}, duration: {duration} }}"
                    ));
                }
                if inner_effs.is_empty() || !Self::only_condition_keys_left(&probe) {
                    return None;
                }
                *p = probe;
                Some(vec![format!(
                    "Effect::ForEachRemembered {{ filter: {loop_filter}, effects: &[{}] }}",
                    inner_effs.join(", ")
                )])
            }
            "ChangeZone"
                if matches!(p.peek("Origin"), Some("Graveyard" | "Exile" | "Hand"))
                    && p.peek("Destination") == Some("Battlefield")
                    && p.has("AtEOT") =>
            {
                let mut probe = p.clone();
                probe.take("Defined");
                probe.take("IsCurse");
                let origin = probe.take("Origin")?;
                probe.take("Destination");
                let at_eot = probe.take("AtEOT")?;
                let (whose, delayed_eff) = match at_eot.as_str() {
                    "YourSacrifice" => ("Some(PlayerRel::You)", super::lane_values::SACRIFICE_IT),
                    "Sacrifice" => ("None", super::lane_values::SACRIFICE_IT),
                    "YourExile" => (
                        "Some(PlayerRel::You)",
                        "Effect::exile(TargetSpec::EventObject)",
                    ),
                    "Exile" => ("None", "Effect::exile(TargetSpec::EventObject)"),
                    _ => return None,
                };
                let tapped = match probe.take("Tapped").as_deref() {
                    None | Some("False") => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                let gain = match probe.take("GainControl").as_deref() {
                    None | Some("False") => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                let owner_control = !gain;
                let origin_ref = match origin.as_str() {
                    "Graveyard" => "Some(ZoneRef::Graveyard)",
                    "Exile" => "Some(ZoneRef::Exile)",
                    "Hand" => "Some(ZoneRef::Hand)",
                    _ => return None,
                };
                if !Self::only_condition_keys_left(&probe) {
                    return None;
                }
                *p = probe;
                Some(vec![format!(
                    "Effect::ForEachRemembered {{ filter: {loop_filter}, effects: &[\
                     Effect::MoveAndModify {{ subject: MoveSubject::Target(TargetSpec::EventObject), \
                     expected_origin: {origin_ref}, blink: false, owner_control: {owner_control}, \
                     tapped: {tapped}, face: None, counters: None, modifiers: &[], \
                     duration: Duration::Indefinitely, attach_source: false, when_source_leaves: None }}, \
                     Effect::RegisterDelayedTrigger {{ \
                     when: DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, whose: {whose}, \
                     this_turn_only: false, recurring: false }}, condition: None, targets: None, \
                     remember: TriggerRemember::EventObject, effects: &[{delayed_eff}] }}] }}"
                )])
            }
            // "If a creature is dealt damage this way, it gets +5/+0": a pump of
            // the captured objects of one kind, which is what `PumpAll` over
            // them says.
            "Pump" if !p.has("ValidCards") => {
                let sub = sub_filter.as_deref().filter(|sub| !sub.contains(','))?;
                let mut probe = p.clone();
                probe.take("Defined");
                let joint = if sub.contains('.') { '+' } else { '.' };
                probe.entries.push((
                    "ValidCards".to_string(),
                    format!("{sub}{joint}IsRemembered"),
                ));
                let effects = self.wave27c_remembered_step("PumpAll", &mut probe, target, flags)?;
                *p = probe;
                Some(effects)
            }
            "Tap" | "Untap" if sub_filter.is_some() => {
                let mut probe = p.clone();
                probe.take("Defined");
                probe.take("IsCurse");
                if !Self::only_condition_keys_left(&probe) {
                    return None;
                }
                let sub = sub_filter.as_deref()?;
                let expr = self.filter_expr(sub)?;
                let combined = format!("Filter::And(&[Filter::IsRemembered, {expr}])");
                let filter_name = self.body.filter_static("REMEMBERED", &combined);
                *p = probe;
                let eff = if api == "Tap" {
                    format!("Effect::TapAll {{ filter: &{filter_name} }}")
                } else {
                    format!("Effect::UntapAll {{ filter: &{filter_name} }}")
                };
                Some(vec![eff])
            }
            _ => None,
        }
    }
}
