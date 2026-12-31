//! Wave 28 Lane 2 pure-`scriptgen` lowerings for `ChangeZone`, `ChangeZoneAll`,
//! `RememberChanged`, and `PeekAndReveal`.
//!
//! All rules lower strictly into existing `baylee-cards-dsl` / `baylee-engine`
//! primitives without approximating hidden-information, multi-owner ordering
//! (CR 401.4), or zone-identity (CR 400.7) rules.

use super::chains::LineFlags;
use super::{Params, Tx};

impl Tx<'_> {
    // =========================================================================
    // 1. `ChangeZoneAll` orthogonal rules (`wave28_zones_change_zone_all`)
    // =========================================================================

    #[allow(clippy::too_many_lines)]
    pub(super) fn wave28_zones_change_zone_all(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if let Some(effs) = self.wave28_zones_cza_battlefield_return_owned(
            p,
            target,
            targets_a_player,
            prior_target_used,
        ) {
            return Some(effs);
        }
        if let Some(effs) = self.wave28_zones_cza_battlefield_attached_to_target(
            p,
            target,
            targets_a_player,
            prior_target_used,
        ) {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave28_zones_cza_dynamic_stat_sweep(p, target, targets_a_player, prior_target_used)
        {
            return Some(effs);
        }
        if let Some(effs) = self.wave28_zones_cza_target_same_name_or_mv(
            p,
            target,
            targets_a_player,
            prior_target_used,
        ) {
            return Some(effs);
        }
        if let Some(effs) = Self::lane_mixed2_library_exile_all_but_bottom(p) {
            return Some(effs);
        }
        if let Some(effs) =
            Self::wave28_zones_cza_library_to_exile(p, target, targets_a_player, prior_target_used)
        {
            return Some(effs);
        }
        if let Some(effs) = Self::wave28_zones_cza_hand_shuffle_targeted(
            p,
            target,
            targets_a_player,
            prior_target_used,
        ) {
            return Some(effs);
        }
        if let Some(effs) = self.wave28_zones_cza_linked_exile_return(p, target, prior_target_used)
        {
            return Some(effs);
        }
        if let Some(effs) =
            Self::wave28_zones_cza_graveyard_shuffle_you(p, target, prior_target_used)
        {
            return Some(effs);
        }
        if let Some(effs) =
            self.wave28_zones_cza_linked_hand_exile(p, target, targets_a_player, prior_target_used)
        {
            return Some(effs);
        }
        None
    }

    fn wave28_zones_only_condition_keys_left(p: &Params) -> bool {
        p.entries.iter().all(|(k, _)| {
            matches!(
                k.as_str(),
                "Condition"
                    | "ConditionCheckSVar"
                    | "ConditionSVarCompare"
                    | "ConditionDefined"
                    | "ConditionPresent"
                    | "ConditionCompare"
                    | "ConditionZone"
                    | "ConditionDescription"
            )
        })
    }

    /// `Origin$ Battlefield | Destination$ Hand | ValidTgts$ Player |
    /// ChangeType$ <F>.TargetedPlayerOwn` (optionally with vacuous
    /// `UseAllOriginZones$ True` on single origin `Battlefield`) ->
    /// `Effect::ReturnAllOwnedToHand { owner: PlayerRel::Chosen, filter }`.
    fn wave28_zones_cza_battlefield_return_owned(
        &mut self,
        p: &mut Params,
        _target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if !targets_a_player
            || prior_target_used
            || p.peek("Origin") != Some("Battlefield")
            || p.peek("Destination") != Some("Hand")
            || p.has("Defined")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        if let Some(u) = probe.take("UseAllOriginZones")
            && u != "True"
        {
            return None;
        }
        let valid = probe.take("ChangeType")?;
        if valid.contains(',') || !Self::wave28_zones_only_condition_keys_left(&probe) {
            return None;
        }
        let (base, rest) = valid.split_once('.')?;
        let mut saw_owned = false;
        let mut kept = Vec::new();
        for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            if matches!(
                atom,
                "TargetedPlayerOwn" | "OwnedBy TargetedPlayer" | "OwnedBy Targeted"
            ) {
                saw_owned = true;
            } else if atom.contains("Targeted") || atom.contains("Remembered") {
                return None;
            } else {
                kept.push(atom);
            }
        }
        if !saw_owned {
            return None;
        }
        let stripped = if kept.is_empty() {
            base.trim().to_string()
        } else {
            format!("{}.{}", base.trim(), kept.join("+"))
        };
        let expr = self.filter_expr(&stripped)?;
        let filter_ref = if expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("RETURN_OWNED", &expr))
        };
        *p = probe;
        Some(vec![format!(
            "Effect::ReturnAllOwnedToHand {{ owner: PlayerRel::Chosen, filter: {filter_ref} }}"
        )])
    }

    /// `Origin$ Battlefield | Destination$ Hand | ValidTgts$ <Permanent> |
    /// ChangeType$ <F>.AttachedTo Targeted` (optionally with vacuous
    /// `UseAllOriginZones$ True`) ->
    /// `Effect::ReturnAllToHand { filter: &Filter::And(&[<F>, Filter::AttachedTo(&Filter::Reference)]), opponents_only: false }`.
    fn wave28_zones_cza_battlefield_attached_to_target(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if targets_a_player
            || prior_target_used
            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || p.peek("Origin") != Some("Battlefield")
            || p.peek("Destination") != Some("Hand")
            || p.has("Defined")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        if let Some(u) = probe.take("UseAllOriginZones")
            && u != "True"
        {
            return None;
        }
        let valid = probe.take("ChangeType")?;
        if valid.contains(',') || !Self::wave28_zones_only_condition_keys_left(&probe) {
            return None;
        }
        let (base, rest) = valid.split_once('.')?;
        let mut saw_attached = false;
        let mut kept = Vec::new();
        for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            if matches!(atom, "AttachedTo Targeted" | "AttachedTo TargetedCard") {
                saw_attached = true;
            } else if atom.contains("Targeted") || atom.contains("Remembered") {
                return None;
            } else {
                kept.push(atom);
            }
        }
        if !saw_attached {
            return None;
        }
        let stripped = if kept.is_empty() {
            base.trim().to_string()
        } else {
            format!("{}.{}", base.trim(), kept.join("+"))
        };
        let att_base = self.filter_expr(&stripped)?;
        let full_expr = if att_base == "Filter::Any" {
            "Filter::AttachedTo(&Filter::Reference)".to_string()
        } else {
            format!("Filter::And(&[{att_base}, Filter::AttachedTo(&Filter::Reference)])")
        };
        let name = self.body.filter_static("BOUNCE_ATTACHED", &full_expr);
        *p = probe;
        Some(vec![format!(
            "Effect::ReturnAllToHand {{ filter: &{name}, opponents_only: false }}"
        )])
    }

    /// `Origin$ Battlefield | Destination$ Hand | Exile` with a dynamic stat or
    /// mana-value comparison atom backed by a readable `SVar` (`powerGT/LT/LE/GE/EQ`,
    /// `cmcLE/GT/EQ`, `toughnessEQ`).
    fn wave28_zones_cza_dynamic_stat_sweep(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        let origin = p.peek("Origin")?.to_string();
        let dest = p.peek("Destination")?.to_string();
        if origin != "Battlefield"
            || !matches!(dest.as_str(), "Hand" | "Exile")
            || p.has("Defined")
            || p.has("RememberChanged")
            || p.has("ExileFaceDown")
            || p.has("Duration")
            || (target.is_some() && !prior_target_used && !targets_a_player)
        {
            return None;
        }
        if dest == "Exile" && self.has_linked_exile_reader() {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        if let Some(u) = probe.take("UseAllOriginZones")
            && u != "True"
        {
            return None;
        }
        let valid = probe.take("ChangeType")?;
        if !Self::wave28_zones_only_condition_keys_left(&probe) {
            return None;
        }
        let mut alts = Vec::new();
        let mut saw_dynamic = false;
        for alt in valid.split(',').map(str::trim).filter(|a| !a.is_empty()) {
            let (expr, is_dyn) = self.wave28_zones_parse_dynamic_stat_alt(alt, targets_a_player)?;
            saw_dynamic |= is_dyn;
            alts.push(expr);
        }
        if !saw_dynamic || alts.is_empty() {
            return None;
        }
        let full_expr = if alts.len() == 1 {
            alts.pop()?
        } else {
            format!("Filter::Or(&[{}])", alts.join(", "))
        };
        let static_prefix = if dest == "Hand" { "BOUNCE" } else { "EXILE" };
        let name = self.body.filter_static(static_prefix, &full_expr);
        *p = probe;
        Some(vec![if dest == "Hand" {
            format!("Effect::ReturnAllToHand {{ filter: &{name}, opponents_only: false }}")
        } else {
            format!("Effect::ExileAll {{ filter: &{name}, linked: false }}")
        }])
    }

    fn wave28_zones_parse_dynamic_stat_alt(
        &mut self,
        alt: &str,
        targets_a_player: bool,
    ) -> Option<(String, bool)> {
        let Some((base, rest)) = alt.split_once('.') else {
            return Some((self.filter_expr(alt)?, false));
        };
        let mut kept_atoms = Vec::new();
        let mut extra_clauses = Vec::new();
        let mut saw_dynamic = false;
        for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            if let Some(clause) = self.wave28_zones_dynamic_stat_atom(atom) {
                saw_dynamic = true;
                extra_clauses.push(clause);
            } else if targets_a_player && atom == "TargetedPlayerCtrl" {
                extra_clauses.push("Filter::ControlledBy(PlayerRel::Chosen)".to_string());
            } else if atom.contains("Targeted") || atom.contains("Remembered") {
                return None;
            } else {
                kept_atoms.push(atom);
            }
        }
        let mut clauses = Vec::new();
        let stripped = if kept_atoms.is_empty() {
            base.trim().to_string()
        } else {
            format!("{}.{}", base.trim(), kept_atoms.join("+"))
        };
        let base_expr = self.filter_expr(&stripped)?;
        if base_expr != "Filter::Any" {
            clauses.push(base_expr);
        }
        clauses.extend(extra_clauses);
        let expr = if clauses.is_empty() {
            "Filter::Any".to_string()
        } else if clauses.len() == 1 {
            clauses.pop()?
        } else {
            format!("Filter::And(&[{}])", clauses.join(", "))
        };
        Some((expr, saw_dynamic))
    }

    fn wave28_zones_dynamic_stat_atom(&mut self, atom: &str) -> Option<String> {
        let patterns: [(&str, &str, bool); 9] = [
            ("powerGT", "Filter::PowerAtMostAmount", true),
            ("powerLT", "Filter::PowerAtLeastAmount", true),
            ("powerLE", "Filter::PowerAtMostAmount", false),
            ("powerGE", "Filter::PowerAtLeastAmount", false),
            ("powerEQ", "Filter::PowerEqualsAmount", false),
            ("cmcLE", "Filter::CmcAtMostAmount", false),
            ("cmcGT", "Filter::CmcAtMostAmount", true),
            ("cmcEQ", "Filter::CmcEqualsAmount", false),
            ("toughnessEQ", "Filter::ToughnessEqualsAmount", false),
        ];
        for (prefix, variant, negated) in patterns {
            let Some(rhs) = atom.strip_prefix(prefix) else {
                continue;
            };
            if rhs.is_empty() || rhs.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let amt = self.wave28_zones_resolve_stat_amount(rhs)?;
            let inner = format!("{variant}(&{amt})");
            return Some(if negated {
                format!("Filter::Not(&{inner})")
            } else {
                inner
            });
        }
        None
    }

    fn wave28_zones_resolve_stat_amount(&mut self, var: &str) -> Option<String> {
        let trimmed = var.trim();
        if let Some(body) = self.svars.get(trimmed).cloned() {
            let b = body.trim();
            if b == "Count$ValidHand Card.ActivePlayerCtrl"
                || b == "ActivePlayer$CardsInHand"
                || (self.trigger_mode.as_deref() == Some("Phase")
                    && b == "TriggeredPlayer$CardsInHand")
            {
                return Some("Amount::HandSize(PlayerRel::ActivePlayer)".to_string());
            }
            if b == "Count$ValidHand Card.YouOwn" || b == "Count$ValidHand Card.YouCtrl" {
                return Some("Amount::HandSize(PlayerRel::You)".to_string());
            }
        }
        self.amount_or_count_ext(trimmed)
    }

    /// Empty target-holder `Pump` -> `ChangeZoneAll` same-name or same-MV
    /// sweep on `Battlefield -> Hand | Exile`:
    /// `TargetedCard.Self,<T>.NotDefinedTargeted+sharesNameWith Targeted[+ControlledBy TargetedController]`
    /// or `TargetedCard.Self,<T>.NotDefinedTargeted+cmcEQ<X>` (`X = Targeted$CardManaCost`).
    /// Lowers via `Effect::RememberTargetsThen { then: &[ReturnAllToHand / ExileAll] }`.
    #[allow(clippy::too_many_lines)]
    fn wave28_zones_cza_target_same_name_or_mv(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if targets_a_player
            || prior_target_used
            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || p.has("Defined")
            || p.has("RememberChanged")
            || p.has("ExileFaceDown")
            || p.has("Duration")
            || p.has("Shuffle")
            || p.has("UseAllOriginZones")
        {
            return None;
        }
        let origin = p.peek("Origin")?.to_string();
        let dest = p.peek("Destination")?.to_string();
        if origin != "Battlefield" || !matches!(dest.as_str(), "Hand" | "Exile") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        if let Some(u) = probe.take("UseAllOriginZones")
            && u != "True"
        {
            return None;
        }
        let valid = probe.take("ChangeType")?;
        if !Self::wave28_zones_only_condition_keys_left(&probe) {
            return None;
        }
        let (first_alt, rest_alt) = valid.split_once(',')?;
        if !matches!(first_alt.trim(), "TargetedCard.Self" | "Targeted.Self")
            || rest_alt.contains(',')
        {
            return None;
        }
        let (base, attrs) = rest_alt.trim().split_once('.')?;
        let base = base.trim();
        if !matches!(base, "Permanent" | "Creature" | "Card" | "Targeted") {
            return None;
        }
        let mut saw_same_name = false;
        let mut saw_same_mv = false;
        let mut saw_ctrl_tgt = false;
        let mut kept_atoms = Vec::new();
        for atom in attrs.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            match atom {
                "sharesNameWith TargetedCard" | "sharesNameWith Targeted" | "sameName" => {
                    saw_same_name = true;
                }
                "NotDefinedTargeted" | "!IsTargeted" => {}
                "ControlledBy TargetedController" => saw_ctrl_tgt = true,
                other if other.starts_with("cmcEQ") => {
                    let var = other.strip_prefix("cmcEQ")?.trim();
                    let body = self.svars.get(var).map(String::as_str).map(str::trim);
                    if matches!(
                        body,
                        Some("Targeted$CardManaCost" | "Targeted$CardManaCostLKI")
                    ) {
                        saw_same_mv = true;
                    } else {
                        return None;
                    }
                }
                other if !other.contains("Targeted") && !other.contains("Remembered") => {
                    kept_atoms.push(other);
                }
                _ => return None,
            }
        }
        if !saw_same_name && !saw_same_mv {
            return None;
        }
        let normalized_base = if base == "Targeted" {
            "Permanent"
        } else {
            base
        };
        let mut clauses = Vec::new();
        if !matches!(normalized_base, "Card" | "Permanent") || !kept_atoms.is_empty() {
            let valid_str = if kept_atoms.is_empty() {
                normalized_base.to_string()
            } else {
                format!("{normalized_base}.{}", kept_atoms.join("+"))
            };
            let expr = self.filter_expr(&valid_str)?;
            if expr != "Filter::Any" {
                clauses.push(expr);
            }
        }
        if saw_ctrl_tgt {
            clauses.push("Filter::ControlledBy(PlayerRel::ControllerOfTarget)".to_string());
        }
        if saw_same_name {
            clauses.push("Filter::SharesNameWithRemembered".to_string());
        }
        if saw_same_mv {
            clauses.push("Filter::CmcEqualsAmount(&Amount::RememberedManaValue)".to_string());
        }
        let second_expr = if clauses.len() == 1 {
            clauses.pop()?
        } else {
            format!("Filter::And(&[{}])", clauses.join(", "))
        };
        let full_expr = format!("Filter::Or(&[Filter::IsRemembered, {second_expr}])");
        let inner_effect = match dest.as_str() {
            "Hand" => {
                if saw_ctrl_tgt {
                    return None;
                }
                let name = self.body.filter_static("SAME_NAME", &full_expr);
                format!("Effect::ReturnAllToHand {{ filter: &{name}, opponents_only: false }}")
            }
            "Exile" => {
                let linked = if self.wave28_zones_only_linked_exile_all_returns() {
                    true
                } else if !self.has_linked_exile_reader() {
                    false
                } else {
                    return None;
                };
                let name = self.body.filter_static("SAME_NAME", &full_expr);
                format!("Effect::ExileAll {{ filter: &{name}, linked: {linked} }}")
            }
            _ => return None,
        };
        *p = probe;
        Some(vec![format!(
            "Effect::RememberTargetsThen {{ then: &[{inner_effect}] }}"
        )])
    }

    fn wave28_zones_only_linked_exile_all_returns(&self) -> bool {
        if self.oracle.to_ascii_lowercase().contains("exiled with ") {
            return false;
        }
        let mut readers = 0usize;
        for body in self.svars.values() {
            if !body.contains("ExiledWith") {
                continue;
            }
            readers += 1;
            let Some((api, mut rp)) = Params::parse(body) else {
                return false;
            };
            rp.drop_prose();
            if api != "ChangeZoneAll"
                || rp.take("ChangeType").as_deref() != Some("Card.ExiledWithSource")
                || rp.take("Origin").as_deref() != Some("Exile")
                || rp.take("Destination").as_deref() != Some("Battlefield")
                || !rp.exhausted()
            {
                return false;
            }
        }
        readers > 0
    }

    /// `Origin$ Library | Destination$ Exile` (with or without `ChangeType$ Card[.YouOwn]`)
    /// for `Defined$ You` or `ValidTgts$ Player` ->
    /// `Effect::ExileTop { who, count: Amount::LibrarySize(who) }`.
    fn wave28_zones_cza_library_to_exile(
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if p.peek("Origin") != Some("Library")
            || p.peek("Destination") != Some("Exile")
            || p.has("ExileFaceDown")
            || p.has("RememberChanged")
            || p.has("Duration")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        let defined = probe.take("Defined");
        let change_type = probe.take("ChangeType");
        if !Self::wave28_zones_only_condition_keys_left(&probe) {
            return None;
        }
        let no_open_target = target.is_none() || prior_target_used;
        let who = match (defined.as_deref(), targets_a_player, change_type.as_deref()) {
            (Some("You"), false, None | Some("Card" | "Card.YouOwn")) if no_open_target => {
                "PlayerRel::You"
            }
            (None | Some("Targeted"), true, None | Some("Card")) => "PlayerRel::Chosen",
            _ => return None,
        };
        *p = probe;
        Some(vec![format!(
            "Effect::ExileTop {{ who: {who}, count: Amount::LibrarySize({who}) }}"
        )])
    }

    /// `Origin$ Hand | Destination$ Library | Shuffle$ True | Defined$ Targeted |
    /// ChangeType$ Card` following a targeted player step ->
    /// `Effect::ShuffleIntoLibrary { who: PlayerRel::Chosen, hand: true, graveyard: false }`.
    fn wave28_zones_cza_hand_shuffle_targeted(
        p: &mut Params,
        target: Option<&str>,
        _targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if !prior_target_used
            || target != Some("TargetSpec::Player(PlayerRel::Chosen)")
            || p.peek("Origin") != Some("Hand")
            || p.peek("Destination") != Some("Library")
            || p.peek("Shuffle") != Some("True")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("Shuffle");
        probe.take("IsCurse");
        if !matches!(
            probe.take("Defined").as_deref(),
            Some("Targeted" | "ParentTarget")
        ) || !matches!(probe.take("ChangeType").as_deref(), None | Some("Card"))
            || !Self::wave28_zones_only_condition_keys_left(&probe)
        {
            return None;
        }
        *p = probe;
        Some(vec![
            "Effect::ShuffleIntoLibrary { who: PlayerRel::Chosen, hand: true, graveyard: false }"
                .to_string(),
        ])
    }

    /// `Origin$ Exile | Destination$ Hand | Graveyard | Battlefield |
    /// ChangeType$ Card.ExiledWithSource` -> `Effect::ReturnLinkedExile` /
    /// `Effect::ReturnLinkedToBattlefield`.
    fn wave28_zones_cza_linked_exile_return(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || (target.is_some() && !prior_target_used)
            || p.peek("Origin") != Some("Exile")
            || p.has("Defined")
            || p.has("RememberChanged")
        {
            return None;
        }
        let dest = p.peek("Destination")?.to_string();
        if !matches!(dest.as_str(), "Hand" | "Graveyard" | "Battlefield") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        if probe.take("ChangeType").as_deref() != Some("Card.ExiledWithSource")
            || !Self::wave28_zones_only_condition_keys_left(&probe)
        {
            return None;
        }
        *p = probe;
        Some(vec![match dest.as_str() {
            "Battlefield" => "Effect::ReturnLinkedToBattlefield".to_string(),
            "Hand" => "Effect::ReturnLinkedExile { to: ZoneRef::Hand }".to_string(),
            "Graveyard" => "Effect::ReturnLinkedExile { to: ZoneRef::Graveyard }".to_string(),
            _ => unreachable!(),
        }])
    }

    /// `Origin$ Graveyard | Destination$ Library | Shuffle$ True |
    /// ChangeType$ Card.YouOwn` -> `Effect::ShuffleGraveyardIntoLibrary`.
    fn wave28_zones_cza_graveyard_shuffle_you(
        p: &mut Params,
        target: Option<&str>,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if (target.is_some() && !prior_target_used)
            || p.peek("Origin") != Some("Graveyard")
            || p.peek("Destination") != Some("Library")
            || p.peek("Shuffle") != Some("True")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("Shuffle");
        probe.take("IsCurse");
        if !matches!(probe.take("Defined").as_deref(), None | Some("You"))
            || !matches!(
                probe.take("ChangeType").as_deref(),
                Some("Card.YouOwn" | "Card.YouCtrl")
            )
            || !Self::wave28_zones_only_condition_keys_left(&probe)
        {
            return None;
        }
        *p = probe;
        Some(vec!["Effect::ShuffleGraveyardIntoLibrary".to_string()])
    }

    /// Linked-exile opponent hand exile on a permanent (`ChangeZoneAll |
    /// ValidTgts$ Opponent | Origin$ Hand | Destination$ Exile |
    /// ChangeType$ Card.TargetedPlayerCtrl | RememberChanged$ True`) paired
    /// with an LTB `ChangeZone | Origin$ Exile | Destination$ Hand |
    /// Defined$ Remembered` return trigger.
    fn wave28_zones_cza_linked_hand_exile(
        &mut self,
        p: &mut Params,
        _target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || !targets_a_player
            || prior_target_used
            || p.peek("Origin") != Some("Hand")
            || p.peek("Destination") != Some("Exile")
            || p.peek("RememberChanged") != Some("True")
            || p.has("ExileFaceDown")
            || p.has("Duration")
            || !self.wave28_zones_has_linked_remembered_return_pair()
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        if !matches!(probe.take("Defined").as_deref(), None | Some("Targeted"))
            || !matches!(
                probe.take("ChangeType").as_deref(),
                Some("Card" | "Card.TargetedPlayerCtrl" | "Card.TargetedPlayerOwn")
            )
            || !Self::wave28_zones_only_condition_keys_left(&probe)
        {
            return None;
        }
        *p = probe;
        Some(vec![
            "Effect::ChooseCardEx { chooser: PlayerRel::You, \
             zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &Filter::Any, min: 0, \
             max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: ChooseMove::ExileLinked, then: &[], for_unchosen: &[] }"
                .to_string(),
        ])
    }

    /// True when this permanent has an exile-to-hand/graveyard/battlefield
    /// `ChangeZone | Defined$ Remembered` return trigger (with optional
    /// `ClearRemembered` cleanup) and no other ability reads `Remembered`
    /// in any incompatible way.
    pub(super) fn wave28_zones_has_linked_remembered_return_pair(&self) -> bool {
        if self.on_a_spell {
            return false;
        }
        let mut saw_hand_producer = false;
        let mut saw_bf_producer = false;
        let mut saw_return_bf = false;
        let mut saw_return_other = false;
        for body in self.svars.values() {
            let Some((api, mut rp)) = Params::parse(body) else {
                continue;
            };
            rp.drop_prose();
            if matches!(api.as_str(), "ChangeZone" | "ChangeZoneAll")
                && rp.peek("Origin") == Some("Hand")
                && rp.peek("Destination") == Some("Exile")
                && rp.peek("RememberChanged") == Some("True")
                && !rp.has("ExileFaceDown")
                && !rp.has("Duration")
                && !rp.has("SubAbility")
            {
                saw_hand_producer = true;
                continue;
            }
            if api == "ChangeZone"
                && rp.peek("Origin") == Some("Battlefield")
                && rp.peek("Destination") == Some("Exile")
                && (rp.peek("RememberChanged") == Some("True")
                    || rp.peek("RememberTargets") == Some("True"))
                && !rp.has("ExileFaceDown")
                && !rp.has("Duration")
                && !rp.has("SubAbility")
            {
                saw_bf_producer = true;
                continue;
            }
            if api == "ChangeZone"
                && rp.peek("Origin") == Some("Exile")
                && matches!(
                    rp.peek("Destination"),
                    Some("Hand" | "Graveyard" | "Battlefield")
                )
                && matches!(rp.peek("Defined"), Some("Remembered" | "DirectRemembered"))
            {
                let sub = rp.take("SubAbility");
                if sub
                    .as_deref()
                    .is_some_and(|s| !self.is_wave8_cleanup_svar(s, false))
                {
                    return false;
                }
                let dest = rp.take("Destination");
                rp.take("Origin");
                rp.take("Defined");
                rp.take("IsCurse");
                if !rp.exhausted() {
                    return false;
                }
                if dest.as_deref() == Some("Battlefield") {
                    saw_return_bf = true;
                } else {
                    saw_return_other = true;
                }
                continue;
            }
            if api == "Cleanup" && rp.peek("ClearRemembered") == Some("True") {
                continue;
            }
            if body.contains("Remembered") {
                return false;
            }
        }
        if saw_bf_producer && saw_return_other {
            return false;
        }
        (saw_hand_producer || saw_bf_producer) && (saw_return_bf || saw_return_other)
    }

    pub(super) fn wave28_zones_change_zone_no_target(
        &mut self,
        p: &mut Params,
        origin: &str,
        destination: &str,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here || target != Some("TargetSpec::AnyPlayer") {
            return None;
        }
        // 2a. Put N cards from your hand both on top or both on the bottom of your library
        // (`Origin$ Hand | Destination$ Library | DestinationAlternative$ Library |
        // LibraryPositionAlternative$ -1 | Mandatory$ True | ChangeNum$ N`).
        if origin == "Hand"
            && destination == "Library"
            && p.peek("DestinationAlternative") == Some("Library")
            && p.peek("LibraryPositionAlternative") == Some("-1")
            && matches!(p.peek("LibraryPosition"), None | Some("0"))
            && p.peek("Mandatory") == Some("True")
            && !p.has("ChangeType")
            && !p.has("DefinedPlayer")
            && !p.has("Chooser")
            && !p.has("AlternativeDecider")
            && !p.has("DestAltSVar")
            && !p.has("Shuffle")
        {
            let mut probe = p.clone();
            probe.take("DestinationAlternative");
            probe.take("LibraryPositionAlternative");
            probe.take("LibraryPosition");
            probe.take("Mandatory");
            probe.take("IsCurse");
            if let Some(raw_n) = probe.take("ChangeNum")
                && let Ok(n) = raw_n.trim().parse::<u8>()
                && n > 0
                && probe.exhausted()
            {
                *p = probe;
                return Some(vec![format!(
                    "Effect::ChooseOne {{ choices: &[Effect::PutFromHandOnTop {{ count: {n} }},                      Effect::ChooseCardEx {{ chooser: PlayerRel::You,                      zone: ChooseZone::Hand(PlayerRel::You), filter: &Filter::Any,                      min: {n}, max: Amount::Fixed({n}), reveal_chosen: false,                      movement: ChooseMove::BottomOfLibraryChosenOrder,                      not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }}] }}"
                )]);
            }
        }
        // 2b. Mandatory fixed-count exile from your graveyard without an explicit
        // `Mandatory$ True` key (when Oracle states an unconditional count).
        if origin == "Graveyard"
            && destination == "Exile"
            && p.peek("Hidden") == Some("True")
            && !p.has("Mandatory")
            && !p.has("Optional")
            && !p.has("AtRandom")
            && !p.has("DifferentNames")
            && !p.has("RememberChanged")
            && !p.has("ExileFaceDown")
        {
            let lower = self.oracle.to_ascii_lowercase();
            if !lower.contains("may ")
                && !lower.contains("up to ")
                && !lower.contains("any number")
                && lower.contains("exile ")
                && lower.contains("from your graveyard")
            {
                let mut probe = p.clone();
                probe.take("Hidden");
                probe.take("IsCurse");
                probe.take("SelectPrompt");
                if !matches!(probe.take("DefinedPlayer").as_deref(), None | Some("You"))
                    || !matches!(probe.take("Chooser").as_deref(), None | Some("You"))
                {
                    return None;
                }
                let raw_num = probe.take("ChangeNum")?;
                let n: u8 = raw_num.trim().parse().ok()?;
                if n == 0 {
                    return None;
                }
                let raw_ct = probe.take("ChangeType")?;
                let stripped = match raw_ct.as_str() {
                    "Card.YouCtrl" | "Card.YouOwn" => "Card".to_string(),
                    other => other
                        .strip_suffix("+YouCtrl")
                        .or_else(|| other.strip_suffix("+YouOwn"))
                        .or_else(|| other.strip_suffix(".YouCtrl"))
                        .or_else(|| other.strip_suffix(".YouOwn"))?
                        .to_string(),
                };
                if !probe.exhausted() {
                    return None;
                }
                let expr = self.filter_expr_in_zone(&stripped, true)?;
                let filter_ref = if expr == "Filter::Any" {
                    "&Filter::Any".to_string()
                } else {
                    format!("&{}", self.body.filter_static("GY_EXILE", &expr))
                };
                *p = probe;
                return Some(vec![format!(
                    "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                     zone: ChooseZone::Graveyard(PlayerRel::You), filter: {filter_ref}, \
                     min: {n}, max: Amount::Fixed({n}), reveal_chosen: false, \
                     movement: ChooseMove::Exile, not_chosen_movement: ChooseMove::None, \
                     then: &[], for_unchosen: &[] }}"
                )]);
            }
        }
        None
    }

    /// Extra arms at the end of `change_zone_with_prior`'s `(origin, destination, itself)`
    /// match (before the final `deny`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wave28_zones_change_zone_extra(
        &mut self,
        p: &mut Params,
        origin: &str,
        destination: &str,
        target: &str,
        itself: bool,
        _targets_here: bool,
        _single_target: bool,
    ) -> Option<Vec<String>> {
        // 2d. Linked-exile opponent hand pick (`Origin$ Hand | Destination$ Exile |
        // ValidTgts$ Opponent | DefinedPlayer$ Targeted | Chooser$ You |
        // ChangeNum$ 1 | RememberChanged$ True`) paired with an LTB
        // `Origin$ Exile | Destination$ Hand | Defined$ Remembered` return.
        if !itself
            && !self.on_a_spell
            && origin == "Hand"
            && destination == "Exile"
            && target == "TargetSpec::Player(PlayerRel::Chosen)"
            && p.peek("RememberChanged") == Some("True")
            && !p.has("ExileFaceDown")
            && !p.has("Duration")
            && self.wave28_zones_has_linked_remembered_return_pair()
        {
            let mut probe = p.clone();
            probe.take("RememberChanged");
            probe.take("IsCurse");
            probe.take("SelectPrompt");
            if !matches!(
                probe.take("DefinedPlayer").as_deref(),
                None | Some("Targeted")
            ) || probe.take("Chooser").as_deref() != Some("You")
                || !matches!(probe.take("ChangeNum").as_deref(), None | Some("1"))
            {
                return None;
            }
            let optional = match (
                probe.take("Optional").as_deref(),
                probe.take("Mandatory").as_deref(),
            ) {
                (Some("True"), None | Some("False")) => true,
                (None | Some("False"), None | Some("True")) => {
                    self.oracle.to_ascii_lowercase().contains("you may exile")
                }
                _ => return None,
            };
            let valid = probe.take("ChangeType")?;
            if !probe.exhausted() {
                return None;
            }
            let expr = self.filter_expr_in_zone(&valid, true)?;
            let filter_ref = if expr == "Filter::Any" {
                "&Filter::Any".to_string()
            } else {
                format!("&{}", self.body.filter_static("HAND_EXILE", &expr))
            };
            let min = u8::from(!optional);
            let mut out = Vec::new();
            let lower = self.oracle.to_ascii_lowercase();
            if lower.contains("reveals their hand") {
                out.push("Effect::RevealHand { who: PlayerRel::Chosen }".to_string());
            } else if lower.contains("look at target opponent's hand")
                || lower.contains("look at target player's hand")
            {
                out.push("Effect::LookAtChosenHand".to_string());
            }
            out.push(format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: {filter_ref}, \
                 min: {min}, max: Amount::Fixed(1), reveal_chosen: false, \
                 movement: ChooseMove::ExileLinked, not_chosen_movement: ChooseMove::None, \
                 then: &[], for_unchosen: &[] }}"
            ));
            *p = probe;
            return Some(out);
        }
        None
    }

    /// `Defined$ Remembered` on a permanent's `Origin$ Exile | Destination$ Hand |
    /// Graveyard | Battlefield` return trigger paired with a linked-exile producer.
    pub(super) fn wave28_zones_defined_remembered_return(
        &mut self,
        p: &mut Params,
        origin: &str,
        destination: &str,
        target: &str,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || origin != "Exile"
            || target != "TargetSpec::AnyPlayer"
            || !matches!(destination, "Hand" | "Graveyard" | "Battlefield")
            || !self.wave28_zones_has_linked_remembered_return_pair()
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("IsCurse");
        if !probe.exhausted() {
            return None;
        }
        *p = probe;
        Some(vec![match destination {
            "Battlefield" => "Effect::ReturnLinkedToBattlefield".to_string(),
            "Hand" => "Effect::ReturnLinkedExile { to: ZoneRef::Hand }".to_string(),
            "Graveyard" => "Effect::ReturnLinkedExile { to: ZoneRef::Graveyard }".to_string(),
            _ => unreachable!(),
        }])
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn wave28_zones_remembered_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if api == "ChangeZone"
            && targets_here
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && let Some(effs) = self.wave28_zones_exile_and_cast_copies_self_linked(p, sub, target)
        {
            return Some(effs);
        }
        if api == "ChangeZoneAll"
            && targets_here
            && flags.targets_a_player
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && let Some(effs) = self.wave28_zones_exile_attacking_basic_land_search(p, sub)
        {
            return Some(effs);
        }
        if api == "ChangeZone"
            && targets_here
            && single_target
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Battlefield")
            && p.peek("RememberChanged") == Some("True")
            && let Some(effs) = self.wave28_zones_reanimate_conditional_counter(p, sub, target)
        {
            return Some(effs);
        }
        if api == "ChangeZone"
            && !targets_here
            && target.is_none()
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Hand")
            && p.peek("RememberChanged") == Some("True")
            && let Some(effs) = self.wave28_zones_search_hand_or_fallback(p, sub)
        {
            return Some(effs);
        }
        None
    }

    /// True if any `SVar` other than `exclude_svar` (or the oracle text) reads
    /// linked exile.
    fn wave28_zones_has_other_linked_exile_reader(&self, exclude_svar: &str) -> bool {
        if self.oracle.to_ascii_lowercase().contains("exiled with ") {
            return true;
        }
        self.svars.iter().any(|(k, s)| {
            k != exclude_svar
                && (s.contains("Defined$ ExiledWith")
                    || s.contains(".ExiledWithSource")
                    || s.contains("+ExiledWithSource"))
        })
    }

    /// Handles `ChangeZone (Graveyard -> Exile | RememberChanged$ True)` ->
    /// `Play (Valid$ Card.IsRemembered+ExiledWithSource | CopyCard$ True |
    /// WithoutManaCost$ True | Optional$ True)` when `DBPlay` itself is the
    /// only `SVar` mentioning `ExiledWithSource` (so it is not an external
    /// linked-exile reader).
    fn wave28_zones_exile_and_cast_copies_self_linked(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let tgt = target.filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        let filter_expr = tgt
            .strip_prefix("TargetSpec::CardInGraveyard(")?
            .rsplit_once(',')?
            .0
            .trim();
        if !Self::filter_excludes_lands(filter_expr, &self.body.statics, 0) {
            return None;
        }
        let next_name = sub.as_deref()?.trim().to_string();
        if self.overload_cost.is_some()
            || p.has("Hidden")
            || self.wave28_zones_has_other_linked_exile_reader(&next_name)
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        if let Some(dp) = probe.take("DefinedPlayer")
            && dp != "You"
        {
            return None;
        }
        if let Some(forget) = probe.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        if !matches!(probe.take("ChangeNum").as_deref(), None | Some("1")) {
            return None;
        }
        if let Some(mandatory) = probe.take("Mandatory")
            && mandatory != "True"
        {
            return None;
        }
        if !probe.exhausted() {
            return None;
        }
        let next_body = self.svars.get(&next_name)?.clone();
        let (next_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        if next_api != "Play" {
            return None;
        }
        let valid_ok = matches!(
            (sp.take("Valid").as_deref(), sp.take("Defined").as_deref()),
            (Some("Card.IsRemembered+ExiledWithSource"), None) | (None, Some("Remembered"))
        );
        if !valid_ok
            || !matches!(sp.take("ValidSA").as_deref(), None | Some("Spell"))
            || !matches!(sp.take("ValidZone").as_deref(), None | Some("Exile"))
            || !matches!(sp.take("Controller").as_deref(), None | Some("You"))
            || !matches!(sp.take("Amount").as_deref(), None | Some("1" | "All"))
            || sp.take("CopyCard").as_deref() != Some("True")
            || sp.take("WithoutManaCost").as_deref() != Some("True")
            || sp.take("Optional").as_deref() != Some("True")
        {
            return None;
        }
        if let Some(show) = sp.take("ShowCard")
            && show != "True"
        {
            return None;
        }
        if let Some(copy_opt) = sp.take("CopyIsOptional")
            && copy_opt != "True"
        {
            return None;
        }
        let after = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }
        *p = probe;
        *sub = None;
        if let Some(aname) = after {
            if self.sub_is_api(Some(&aname), "Cleanup") {
                self.consume_optional_remember_cleanup(aname, sub)?;
            } else {
                *sub = Some(aname);
            }
        }
        Some(vec![
            "Effect::ExileAndCastCopies { graveyard: None }".to_string(),
        ])
    }

    /// `ChangeZoneAll | ValidTgts$ Player | Origin$ Battlefield |
    /// Destination$ Exile | ChangeType$ Creature.attacking | RememberChanged$ True`
    /// -> optional basic land search onto battlefield tapped for
    /// `Count$RememberedSize` by `TargetedPlayer` ->
    /// `Effect::ExileAttackingForThenMaySearchBasicLands { player: PlayerRel::Chosen }`.
    fn wave28_zones_exile_attacking_basic_land_search(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if self.has_linked_exile_reader() {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        if probe.take("ChangeType").as_deref() != Some("Creature.attacking") || !probe.exhausted() {
            return None;
        }
        let next_name = sub.as_deref()?.trim().to_string();
        let next_body = self.svars.get(&next_name)?.clone();
        let (next_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        sp.claim_label("ChangeTypeDesc", "ChangeType");
        if next_api != "ChangeZone"
            || sp.take("Origin").as_deref() != Some("Library")
            || sp.take("Destination").as_deref() != Some("Battlefield")
            || sp.take("Tapped").as_deref() != Some("True")
            || sp.take("Optional").as_deref() != Some("True")
            || !matches!(
                sp.take("DefinedPlayer").as_deref(),
                Some("TargetedPlayer" | "Targeted")
            )
            || sp.take("ChangeType").as_deref() != Some("Land.Basic")
        {
            return None;
        }
        if let Some(snm) = sp.take("ShuffleNonMandatory")
            && snm != "True"
        {
            return None;
        }
        let num_var = sp.take("ChangeNum")?;
        if self
            .svars
            .get(num_var.trim())
            .map(String::as_str)
            .map(str::trim)
            != Some("Count$RememberedSize")
        {
            return None;
        }
        let after = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }
        *p = probe;
        *sub = None;
        if let Some(aname) = after {
            self.consume_optional_remember_cleanup(aname, sub)?;
        }
        Some(vec![
            "Effect::ExileAttackingForThenMaySearchBasicLands { player: PlayerRel::Chosen }"
                .to_string(),
        ])
    }

    /// `ChangeZone (Graveyard -> Battlefield, single target, RememberChanged$ True)`
    /// -> `PutCounter | Defined$ Remembered | ConditionDefined$ Remembered |
    /// ConditionPresent$ <F>` -> `Effect::CaptureAffected { first: &[GraveyardToBattlefield],
    /// then: &[ForEachRemembered { filter: &<F>, effects: &[AddCounter] }] }`.
    pub(super) fn wave28_zones_reanimate_conditional_counter(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let tgt = target.filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        let next_name = sub.as_deref()?.trim().to_string();
        let next_body = self.svars.get(&next_name)?.clone();
        let (next_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        if next_api != "PutCounter"
            || sp.take("Defined").as_deref() != Some("Remembered")
            || sp.take("ConditionDefined").as_deref() != Some("Remembered")
            || !matches!(
                sp.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            )
        {
            return None;
        }
        sp.take("ConditionDescription");
        let cond_present = sp.take("ConditionPresent")?;
        let ctype = sp.take("CounterType")?;
        let kind = super::counter_kind(&ctype)?;
        let raw_num = sp.take("CounterNum").unwrap_or_else(|| "1".to_string());
        let amount = self.amount_or_count_ext(&raw_num)?;
        let after = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }

        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        let owner_control = match probe.take("GainControl").as_deref() {
            None | Some("True") => false,
            Some("False") => true,
            Some(_) => return None,
        };
        let tapped = match probe.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if !matches!(probe.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(probe.take("Mandatory").as_deref(), None | Some("True"))
            || !probe.exhausted()
        {
            return None;
        }

        let cond_expr = self.filter_expr(&cond_present)?;
        let returned = if cond_expr == "Filter::Any" {
            "Filter::IsRemembered".to_string()
        } else {
            self.body.filter_static(
                "REANIMATE_COND",
                &format!("Filter::And(&[Filter::IsRemembered, {cond_expr}])"),
            )
        };
        let move_eff = if tapped {
            format!(
                "Effect::GraveyardToBattlefieldModified {{ target: {tgt}, \
                 owner_control: {owner_control}, tapped: true, counters: None, modifiers: &[] }}"
            )
        } else {
            format!(
                "Effect::GraveyardToBattlefield {{ target: {tgt}, \
                 owner_control: {owner_control}, counters: None }}"
            )
        };
        *p = probe;
        *sub = None;
        if let Some(aname) = after {
            if self.sub_is_api(Some(&aname), "Cleanup") {
                self.consume_optional_remember_cleanup(aname, sub)?;
            } else {
                *sub = Some(aname);
            }
        }
        Some(vec![format!(
            "Effect::CaptureAffected {{ \
             first: &[{move_eff}], \
             then: &[Effect::AddCounterFilter {{ filter: &{returned}, \
             kind: {kind}, amount: {amount} }}] }}"
        )])
    }

    /// `ChangeZone (Library -> Hand, optional, RememberChanged$ True)` ->
    /// fallback step gated on `ConditionDefined$ Remembered | ConditionPresent$ Card |
    /// ConditionCompare$ EQ0` ("If you don't put a card into your hand this way, …").
    fn wave28_zones_search_hand_or_fallback(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.has("Defined") || p.has("DefinedPlayer") || p.has("Chooser") {
            return None;
        }
        let next_name = sub.as_deref()?.trim().to_string();
        let next_body = self.svars.get(&next_name)?.clone();
        let (next_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        if sp.take("ConditionDefined").as_deref() != Some("Remembered")
            || sp.take("ConditionPresent").as_deref() != Some("Card")
            || !matches!(
                sp.take("ConditionCompare").as_deref(),
                Some("EQ0" | "LT1" | "LE0")
            )
        {
            return None;
        }
        sp.take("ConditionDescription");
        let after = sp.take("SubAbility");
        if sp.entries.iter().any(|(_, v)| v.contains("Remembered")) {
            return None;
        }
        let fallback_effs = self.effect_of_followup(&next_api, &mut sp, None)?;
        if !sp.exhausted() || fallback_effs.is_empty() {
            return None;
        }

        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberChanged");
        probe.take("IsCurse");
        probe.claim_label("ChangeTypeDesc", "ChangeType");
        if !matches!(probe.take("ChangeNum").as_deref(), None | Some("1")) {
            return None;
        }
        let optional = match (
            probe.take("Optional").as_deref(),
            probe.take("Mandatory").as_deref(),
            probe.take("ShuffleNonMandatory").as_deref(),
        ) {
            (Some("True"), None | Some("False"), _)
            | (None | Some("False"), None | Some("False"), Some("True")) => true,
            _ => return None,
        };
        if let Some(shuf) = probe.take("Shuffle")
            && shuf != "True"
        {
            return None;
        }
        if let Some(h) = probe.take("Hidden")
            && h != "True"
        {
            return None;
        }
        let valid = probe.take("ChangeType")?;
        if valid.contains("Ctrl") || valid.contains("Own") || !probe.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter_ref = if expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("SEARCH", &expr))
        };
        *p = probe;
        *sub = None;
        if let Some(aname) = after {
            if self.sub_is_api(Some(&aname), "Cleanup") {
                self.consume_optional_remember_cleanup(aname, sub)?;
            } else {
                *sub = Some(aname);
            }
        }
        Some(vec![format!(
            "Effect::CaptureAffected {{ \
             first: &[Effect::SearchLibrary {{ filter: {filter_ref}, finds: &[Find::HAND], \
             optional: {optional} }}], \
             then: &[Effect::IfCondition {{ \
             condition: Condition::Not(&Condition::AmountAtLeast(Amount::RememberedCount, 1)), \
             then: &[{}], otherwise: &[] }}] }}",
            fallback_effs.join(", ")
        )])
    }

    // =========================================================================
    // 4. `PeekAndReveal` orthogonal rules (`wave28_zones_peek_and_reveal`)
    // =========================================================================

    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
    pub(super) fn wave28_zones_peek_and_reveal(
        &mut self,
        library: &str,
        count: &str,
        no_peek: bool,
        no_reveal: bool,
        reveal_optional: bool,
        reveal_valid: Option<&str>,
        remember_revealed: bool,
        remember_peeked: bool,
        imprint_revealed: bool,
        sub: Option<&str>,
    ) -> Option<(String, Option<String>)> {
        let sub_name = sub?.trim();

        // 4a. Public reveal (RememberRevealed or ImprintRevealed) -> DB$ Play -> optional rest.
        if !no_reveal
            && matches!(reveal_valid, None | Some("Card"))
            && !remember_peeked
            && (remember_revealed || imprint_revealed)
            && let Some(res) = self.wave28_zones_peek_public_play(
                library,
                count,
                reveal_optional,
                remember_revealed,
                imprint_revealed,
                sub_name,
            )
        {
            return Some(res);
        }

        // 4b. Private multi-card peek (`NoReveal$ True | RememberPeeked$ True`)
        // -> `ChooseCard` -> bifurcated/conditional `ChangeZone` + rest.
        if no_reveal
            && !no_peek
            && !reveal_optional
            && !remember_revealed
            && !imprint_revealed
            && remember_peeked
            && reveal_valid.is_none()
            && library == "PlayerRel::You"
            && let Some(res) = self.wave28_zones_peek_private_choose(count, sub_name)
        {
            return Some(res);
        }

        // 4c. Top-1 private check (`NoPeek$ True | NoReveal$ True | RememberPeeked$ True`)
        // -> conditional branch(es).
        if no_reveal
            && no_peek
            && !reveal_optional
            && !remember_revealed
            && !imprint_revealed
            && remember_peeked
            && reveal_valid.is_none()
            && count == "Amount::Fixed(1)"
            && library == "PlayerRel::You"
            && let Some(res) = self.wave28_zones_peek_top1_conditional_branches(sub_name)
        {
            return Some(res);
        }

        // 4d. Top-1 optional reveal (`RevealValid$ <F> | RevealOptional$ True |
        // RememberRevealed$ True`) -> `ChangeZone | Defined$ Remembered |
        // Origin$ Library | Destination$ Hand` (+ optional trailing step).
        if !no_peek
            && !no_reveal
            && reveal_optional
            && remember_revealed
            && !remember_peeked
            && !imprint_revealed
            && count == "Amount::Fixed(1)"
            && let Some(res) =
                self.wave28_zones_peek_optional_top1_to_hand(library, reveal_valid, sub_name)
        {
            return Some(res);
        }

        None
    }

    #[allow(
        clippy::too_many_lines,
        clippy::too_many_arguments,
        clippy::fn_params_excessive_bools
    )]
    fn wave28_zones_peek_public_play(
        &mut self,
        library: &str,
        count: &str,
        reveal_optional: bool,
        remember_revealed: bool,
        imprint_revealed: bool,
        sub_name: &str,
    ) -> Option<(String, Option<String>)> {
        let body = self.svars.get(sub_name)?.clone();
        let (api, mut sp) = Params::parse(&body)?;
        sp.drop_prose();
        if api != "Play" {
            return None;
        }
        let valid_zone = sp.take("ValidZone");
        if !matches!(valid_zone.as_deref(), None | Some("Library")) {
            return None;
        }
        let controller = sp.take("Controller");
        if !matches!(controller.as_deref(), None | Some("You")) {
            return None;
        }
        if sp.take("WithoutManaCost").as_deref() != Some("True")
            || sp.take("Optional").as_deref() != Some("True")
        {
            return None;
        }
        sp.take("ShowCards");
        let forget_rem = sp.take("ForgetRemembered");
        let forget_played = sp.take("ForgetPlayed");
        let remember_played = sp.take("RememberPlayed");
        if forget_rem.as_deref().is_some_and(|v| v != "True")
            || forget_played.as_deref().is_some_and(|v| v != "True")
            || remember_played.as_deref().is_some_and(|v| v != "True")
        {
            return None;
        }

        let defined = sp.take("Defined");
        let valid = sp.take("Valid");
        let mut play_clauses: Vec<String> = Vec::new();
        let uses_single_top = match (defined.as_deref(), valid.as_deref()) {
            (Some("Remembered"), None) if remember_revealed && count == "Amount::Fixed(1)" => true,
            (Some("Imprinted"), None) if imprint_revealed && count == "Amount::Fixed(1)" => true,
            (None, Some(v)) if remember_revealed => {
                let stripped = Self::wave28_zones_strip_remembered_atom(v)?;
                if stripped != "Card" {
                    let expr = self.filter_expr_in_zone(&stripped, true)?;
                    if expr != "Filter::Any" {
                        play_clauses.push(expr);
                    }
                }
                false
            }
            _ => return None,
        };

        let valid_sa = sp.take("ValidSA");
        let cast_only = match valid_sa.as_deref() {
            None => false,
            Some(sa) => {
                let (sa_owner, sa_filter) = self.wave28_zones_parse_play_sa(sa)?;
                if sa_owner.is_some() {
                    return None;
                }
                if let Some(f) = sa_filter
                    && f != "Filter::Any"
                    && !play_clauses.contains(&f)
                {
                    play_clauses.push(f);
                }
                true
            }
        };

        let mut extra_if_cond: Option<String> = None;
        if let Some(cdef) = sp.take("ConditionDefined") {
            let matches_tag = (cdef == "Remembered" && remember_revealed)
                || (cdef == "Imprinted" && imprint_revealed);
            if !matches_tag {
                return None;
            }
            let cpres = sp.take("ConditionPresent")?;
            if !matches!(
                sp.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            ) {
                return None;
            }
            sp.take("ConditionDescription");
            if uses_single_top && cpres.trim() == "Card.cmcOdd" {
                if extra_if_cond.is_some() {
                    return None;
                }
                extra_if_cond = Some(
                    "Condition::Not(&Condition::AmountIsEven(Amount::RememberedManaValue))"
                        .to_string(),
                );
            } else if uses_single_top && cpres.trim() == "Card.cmcEven" {
                if extra_if_cond.is_some() {
                    return None;
                }
                extra_if_cond =
                    Some("Condition::AmountIsEven(Amount::RememberedManaValue)".to_string());
            } else {
                let cexpr = self.filter_expr_in_zone(&cpres, true)?;
                if cexpr != "Filter::Any" && !play_clauses.contains(&cexpr) {
                    play_clauses.push(cexpr);
                }
            }
        }
        if let Some(cvar) = sp.take("ConditionCheckSVar") {
            let ccmp = sp.take("ConditionSVarCompare")?;
            extra_if_cond = Some(self.wave7_svar_condition(&cvar, &ccmp)?);
        }

        let play_amount_spec = match sp.take("Amount").as_deref() {
            None | Some("1") => Wave28PlayAmount::One,
            Some(raw) => self.wave28_zones_parse_play_amount(raw)?,
        };

        let rest_sub = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }

        let (rest_eff, trailing) = self.wave28_zones_parse_peek_play_rest(
            library,
            uses_single_top,
            remember_revealed,
            imprint_revealed,
            remember_played.as_deref() == Some("True"),
            rest_sub,
        )?;

        if !uses_single_top
            && !play_clauses
                .iter()
                .any(|c| c == "Filter::InZone(ZoneRef::Library)")
        {
            play_clauses.push("Filter::InZone(ZoneRef::Library)".to_string());
        }
        let play_filter_ref = if play_clauses.is_empty() {
            "&Filter::Any".to_string()
        } else if play_clauses.len() == 1 {
            format!("&{}", self.body.filter_static("PLAY", &play_clauses[0]))
        } else {
            let joined = format!("Filter::And(&[{}])", play_clauses.join(", "));
            format!("&{}", self.body.filter_static("PLAY", &joined))
        };

        let make_play_choose = |max_expr: &str| -> String {
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Remembered, filter: {play_filter_ref}, \
                 min: 0, max: {max_expr}, reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, \
                 then: &[Effect::Play {{ source: PlaySource::Subject(TargetSpec::EventObject), \
                 filter: &Filter::Any, controller: PlayerRel::You, count: PlayCount::One, \
                 cost: PlayCostMode::WithoutPayingManaCost, cast_only: {cast_only}, \
                 copy: false, exile_instead_of_graveyard: false, optional: true }}], \
                 for_unchosen: &[] }}"
            )
        };

        let play_step = match play_amount_spec {
            Wave28PlayAmount::One => {
                if uses_single_top {
                    format!(
                        "Effect::ForEachRemembered {{ filter: {play_filter_ref}, \
                         effects: &[Effect::Play {{ source: PlaySource::Subject(TargetSpec::EventObject), \
                         filter: &Filter::Any, controller: PlayerRel::You, count: PlayCount::One, \
                         cost: PlayCostMode::WithoutPayingManaCost, cast_only: {cast_only}, \
                         copy: false, exile_instead_of_graveyard: false, optional: true }}] }}"
                    )
                } else {
                    make_play_choose("Amount::Fixed(1)")
                }
            }
            Wave28PlayAmount::Conditional {
                cond,
                if_true,
                if_false,
            } => {
                let then_step = if if_true == 2 {
                    let one = make_play_choose("Amount::Fixed(1)");
                    format!("{one}, {one}")
                } else {
                    make_play_choose(&format!("Amount::Fixed({if_true})"))
                };
                let else_step = make_play_choose(&format!("Amount::Fixed({if_false})"));
                format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{then_step}], otherwise: &[{else_step}] }}"
                )
            }
        };

        let play_step = match extra_if_cond {
            Some(c) => format!(
                "Effect::IfCondition {{ condition: {c}, then: &[{play_step}], otherwise: &[] }}"
            ),
            None => play_step,
        };

        let mut then_steps = vec![play_step];
        if let Some(re) = rest_eff {
            then_steps.push(re);
        }

        let first_eff = format!(
            "Effect::PeekAndReveal {{ library: {library}, count: {count}, \
             reveal_all: true, reveal_chosen: false, filter: &Filter::Any, \
             min_pick: 0, max_pick: 0, picked: PeekPickDest::StayOnTop, \
             rest: PeekRestDest::StayInOrder, if_picked: &[] }}"
        );
        let core = format!(
            "Effect::CaptureAffected {{ first: &[{first_eff}], then: &[{}] }}",
            then_steps.join(", ")
        );
        let wrapped = if reveal_optional {
            format!("Effect::MayDo {{ effects: &[{core}] }}")
        } else {
            core
        };
        Some((wrapped, trailing))
    }

    fn wave28_zones_parse_play_sa(
        &mut self,
        raw: &str,
    ) -> Option<(Option<&'static str>, Option<String>)> {
        if let Some(var) = raw.strip_prefix("Spell.cmcEQ") {
            let body = self
                .svars
                .get(var.trim())
                .map(String::as_str)
                .map(str::trim);
            if matches!(
                body,
                Some("TriggeredSpellAbility$CardManaCostLKI" | "TriggeredCard$CardManaCost")
            ) {
                return Some((
                    None,
                    Some(
                        "Filter::And(&[Filter::NONLAND, Filter::CmcEqualsAmount(&Amount::EventManaValue)])"
                            .to_string(),
                    ),
                ));
            }
        }
        if let Some(var) = raw.strip_prefix("Spell.cmcLE") {
            let body = self
                .svars
                .get(var.trim())
                .map(String::as_str)
                .map(str::trim);
            if matches!(
                body,
                Some("TriggeredSpellAbility$CardManaCostLKI" | "TriggeredCard$CardManaCost")
            ) {
                return Some((
                    None,
                    Some(
                        "Filter::And(&[Filter::NONLAND, Filter::CmcAtMostAmount(&Amount::EventManaValue)])"
                            .to_string(),
                    ),
                ));
            }
        }
        self.parse_play_sa_filter(raw)
    }

    fn wave28_zones_parse_play_amount(&mut self, raw: &str) -> Option<Wave28PlayAmount> {
        let body = self.svars.get(raw.trim())?.trim().to_string();
        let rest = body.strip_prefix("Count$Compare ")?;
        let (var_cmp, branches) = rest.split_once('.')?;
        let (true_str, false_str) = branches.split_once('.')?;
        let if_true: u8 = true_str.trim().parse().ok()?;
        let if_false: u8 = false_str.trim().parse().ok()?;
        if if_true > 2 || if_false != 1 {
            return None;
        }
        let (var, cmp) = var_cmp.trim().split_once(' ')?;
        let cond = self.wave7_svar_condition(var.trim(), cmp.trim()).or_else(|| {
            let amt = self.amount_or_count_ext(var.trim())?;
            let (op, rhs_str) = if let Some(r) = cmp.trim().strip_prefix("GE") {
                ("AmountCmp::AtLeast", r)
            } else if let Some(r) = cmp.trim().strip_prefix("LE") {
                ("AmountCmp::AtMost", r)
            } else if let Some(r) = cmp.trim().strip_prefix("EQ") {
                ("AmountCmp::Equal", r)
            } else if let Some(r) = cmp.trim().strip_prefix("GT") {
                ("AmountCmp::GreaterThan", r)
            } else {
                ("AmountCmp::LessThan", cmp.trim().strip_prefix("LT")?)
            };
            let n: u32 = rhs_str.trim().parse().ok()?;
            Some(format!(
                "Condition::AmountCompare {{ left: &{amt}, op: {op}, right: &Amount::Fixed({n}) }}"
            ))
        })?;
        Some(Wave28PlayAmount::Conditional {
            cond,
            if_true,
            if_false,
        })
    }

    #[allow(clippy::too_many_lines, clippy::fn_params_excessive_bools)]
    fn wave28_zones_parse_peek_play_rest(
        &mut self,
        library: &str,
        uses_single_top: bool,
        remember_revealed: bool,
        imprint_revealed: bool,
        remember_played: bool,
        rest_sub: Option<String>,
    ) -> Option<(Option<String>, Option<String>)> {
        let Some(name) = rest_sub else {
            return Some((None, None));
        };
        if self.is_wave8_cleanup_svar(&name, false)
            || self.wave28_zones_is_cleanup_with_imprint(&name)
        {
            return Some((None, self.wave28_zones_cleanup_next(&name)));
        }
        let body = self.svars.get(name.trim())?.clone();
        let (api, mut rp) = Params::parse(&body)?;
        rp.drop_prose();
        let next = rp.take("SubAbility");

        if api == "ChangeZoneAll"
            && rp.take("Origin").as_deref() == Some("Library")
            && rp.take("ChangeType").as_deref() == Some("Card.IsRemembered")
            && remember_revealed
        {
            let dest = rp.take("Destination")?;
            let move_expr = match dest.as_str() {
                "Library"
                    if rp.take("LibraryPosition").as_deref() == Some("-1")
                        && rp.take("RandomOrder").as_deref() == Some("True") =>
                {
                    "ChooseMove::BottomOfLibraryRandom"
                }
                "Graveyard" => "ChooseMove::Graveyard",
                "Exile" if !self.has_linked_exile_reader() => "ChooseMove::Exile",
                _ => return None,
            };
            if let Some(s) = rp.take("Shuffle")
                && s != "False"
            {
                return None;
            }
            if !rp.exhausted() {
                return None;
            }
            let trailing = self.wave28_zones_consume_tail_cleanup(next);
            let eff = format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Remembered, filter: &Filter::InZone(ZoneRef::Library), \
                 min: 0, max: Amount::Fixed(0), reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: {move_expr}, \
                 then: &[], for_unchosen: &[] }}"
            );
            return Some((Some(eff), trailing));
        }

        if api == "ChangeZone" && rp.take("Origin").as_deref() == Some("Library") {
            let def = rp.take("Defined")?;
            let tag_ok = (def == "Remembered" && remember_revealed)
                || (def == "Imprinted" && imprint_revealed);
            if !tag_ok {
                return None;
            }
            if let Some(dp) = rp.take("DefinedPlayer")
                && dp != "You"
            {
                return None;
            }
            if let Some(s) = rp.take("Shuffle")
                && s != "False"
            {
                return None;
            }
            if let Some(ns) = rp.take("NoShuffle")
                && ns != "True"
            {
                return None;
            }
            if let Some(fc) = rp.take("ForgetChanged")
                && fc != "True"
            {
                return None;
            }
            if let Some(cdef) = rp.take("ConditionDefined")
                && (!remember_played
                    || cdef != "Remembered"
                    || rp.take("ConditionPresent").as_deref() != Some("Card")
                    || !matches!(
                        rp.take("ConditionCompare").as_deref(),
                        Some("EQ0" | "LT1" | "LE0")
                    ))
            {
                return None;
            }
            let dest = rp.take("Destination")?;
            let move_expr = match dest.as_str() {
                "Library" if rp.take("LibraryPosition").as_deref() == Some("-1") => {
                    if uses_single_top {
                        "ChooseMove::BottomOfLibrary"
                    } else if rp.take("RandomOrder").as_deref() == Some("True") {
                        "ChooseMove::BottomOfLibraryRandom"
                    } else {
                        return None;
                    }
                }
                "Graveyard" => "ChooseMove::Graveyard",
                "Hand" => "ChooseMove::Hand",
                "Exile" if !self.has_linked_exile_reader() => "ChooseMove::Exile",
                _ => return None,
            };
            if !rp.exhausted() {
                return None;
            }
            let trailing = self.wave28_zones_consume_tail_cleanup(next);
            let eff = format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Remembered, filter: &Filter::InZone(ZoneRef::Library), \
                 min: 0, max: Amount::Fixed(0), reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: {move_expr}, \
                 then: &[], for_unchosen: &[] }}"
            );
            return Some((Some(eff), trailing));
        }

        if api == "Draw"
            && uses_single_top
            && library == "PlayerRel::You"
            && remember_revealed
            && rp.take("ConditionDefined").as_deref() == Some("Remembered")
            && rp.take("ConditionPresent").as_deref() == Some("Card")
            && matches!(
                rp.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            )
            && matches!(rp.take("Defined").as_deref(), None | Some("You"))
            && matches!(rp.take("NumCards").as_deref(), None | Some("1"))
            && rp.exhausted()
        {
            let trailing = self.wave28_zones_consume_tail_cleanup(next);
            let fallback = Self::not_cast_from("LibraryYou");
            let eff = format!(
                "Effect::IfCondition {{ condition: {fallback}, \
                then: &[Effect::draw(1)], otherwise: &[] }}"
            );
            return Some((Some(eff), trailing));
        }

        None
    }

    #[allow(clippy::too_many_lines)]
    fn wave28_zones_peek_private_choose(
        &mut self,
        count: &str,
        sub_name: &str,
    ) -> Option<(String, Option<String>)> {
        let body = self.svars.get(sub_name)?.clone();
        let (api, mut cp) = Params::parse(&body)?;
        cp.drop_prose();
        if api != "ChooseCard"
            || cp.take("ChoiceZone").as_deref() != Some("Library")
            || !matches!(cp.take("Defined").as_deref(), None | Some("You"))
        {
            return None;
        }
        cp.take("ChoiceTitle");
        cp.take("ChoiceDesc");
        let mandatory = match cp.take("Mandatory").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let reveal_flag = match cp.take("Reveal").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let max_pick: u8 = cp
            .take("Amount")
            .as_deref()
            .unwrap_or("1")
            .trim()
            .parse()
            .ok()?;
        if max_pick == 0 {
            return None;
        }
        let choices_raw = cp.take("Choices")?;
        let stripped = Self::wave28_zones_strip_remembered_atom(&choices_raw)?;
        let next_svar = cp.take("SubAbility")?;
        if !cp.exhausted() {
            return None;
        }
        let filter_expr = self.filter_expr_in_zone(&stripped, true)?;
        let filter_ref = if filter_expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("PEEK", &filter_expr))
        };
        let min_pick = if mandatory { max_pick } else { 0 };
        let reveal_chosen = reveal_flag || filter_ref != "&Filter::Any";

        let s1_body = self.svars.get(next_svar.trim())?.clone();
        let (s1_api, mut s1) = Params::parse(&s1_body)?;
        s1.drop_prose();

        // Shape 1: Bargain / Condition split -> Battlefield vs Hand + Shuffle.
        if s1_api == "ChangeZoneAll"
            && s1.peek("Condition") == Some("Bargain")
            && s1.peek("Origin") == Some("Library")
            && s1.peek("Destination") == Some("Battlefield")
            && s1.peek("ChangeType") == Some("Card.ChosenCard")
        {
            s1.take("Condition");
            s1.take("Origin");
            s1.take("Destination");
            s1.take("ChangeType");
            let tapped = matches!(s1.take("Tapped").as_deref(), Some("True"));
            let s2_name = s1.take("SubAbility")?;
            if !s1.exhausted() {
                return None;
            }
            let s2_body = self.svars.get(s2_name.trim())?.clone();
            let (s2_api, mut s2) = Params::parse(&s2_body)?;
            s2.drop_prose();
            if s2_api != "ChangeZoneAll"
                || s2.take("Origin").as_deref() != Some("Library")
                || s2.take("Destination").as_deref() != Some("Hand")
                || s2.take("ChangeType").as_deref() != Some("Card.ChosenCard")
            {
                return None;
            }
            let s3_name = s2.take("SubAbility")?;
            if !s2.exhausted() {
                return None;
            }
            let s3_body = self.svars.get(s3_name.trim())?.clone();
            let (s3_api, mut s3) = Params::parse(&s3_body)?;
            s3.drop_prose();
            if s3_api != "Shuffle" || !matches!(s3.take("Defined").as_deref(), None | Some("You")) {
                return None;
            }
            let tail = s3.take("SubAbility");
            if !s3.exhausted() {
                return None;
            }
            let trailing = self.wave28_zones_consume_tail_cleanup(tail);
            let bf_peek = format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: false, reveal_chosen: {reveal_chosen}, filter: {filter_ref}, \
                 min_pick: {min_pick}, max_pick: {max_pick}, \
                 picked: PeekPickDest::Battlefield {{ tapped: {tapped} }}, \
                 rest: PeekRestDest::StayInOrder, if_picked: &[] }}"
            );
            let hand_peek = format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: false, reveal_chosen: {reveal_chosen}, filter: {filter_ref}, \
                 min_pick: {min_pick}, max_pick: {max_pick}, picked: PeekPickDest::Hand, \
                 rest: PeekRestDest::StayInOrder, if_picked: &[] }}"
            );
            let eff = format!(
                "Effect::IfCondition {{ condition: Condition::Bargained, \
                 then: &[{bf_peek}, Effect::ShuffleLibrary {{ who: PlayerRel::You }}], \
                 otherwise: &[{hand_peek}, Effect::ShuffleLibrary {{ who: PlayerRel::You }}] }}"
            );
            return Some((eff, trailing));
        }

        // Shape 2: Unchosen to bottom random -> type-split `ChangeZoneAll` steps.
        if s1_api == "ChangeZoneAll"
            && s1.peek("Origin") == Some("Library")
            && s1.peek("Destination") == Some("Library")
            && s1.peek("LibraryPosition") == Some("-1")
            && s1.peek("RandomOrder") == Some("True")
            && s1.peek("ChangeType") == Some("Card.IsRemembered+!ChosenCard")
        {
            s1.take("Origin");
            s1.take("Destination");
            s1.take("LibraryPosition");
            s1.take("RandomOrder");
            s1.take("ChangeType");
            let mut cur = s1.take("SubAbility");
            if !s1.exhausted() {
                return None;
            }
            let mut then_effs = Vec::new();
            let mut trailing = None;
            while let Some(step_name) = cur.take() {
                if self.is_wave8_cleanup_svar(&step_name, true)
                    || self.wave28_zones_is_cleanup_with_imprint(&step_name)
                {
                    trailing = self.wave28_zones_cleanup_next(&step_name);
                    break;
                }
                let sb = self.svars.get(step_name.trim())?.clone();
                let (sa, mut sp) = Params::parse(&sb)?;
                sp.drop_prose();
                if sa != "ChangeZoneAll" || sp.take("Origin").as_deref() != Some("Library") {
                    return None;
                }
                let dest = sp.take("Destination")?;
                let ct = sp.take("ChangeType")?;
                let base_ct = ct.strip_suffix(".ChosenCard")?;
                let move_expr = match dest.as_str() {
                    "Battlefield" => {
                        let tapped = match sp.take("Tapped").as_deref() {
                            None | Some("False") => false,
                            Some("True") => true,
                            Some(_) => return None,
                        };
                        format!("ChooseMove::Battlefield {{ tapped: {tapped} }}")
                    }
                    "Hand" => "ChooseMove::Hand".to_string(),
                    "Graveyard" => "ChooseMove::Graveyard".to_string(),
                    "Exile" if !self.has_linked_exile_reader() => "ChooseMove::Exile".to_string(),
                    _ => return None,
                };
                cur = sp.take("SubAbility");
                if !sp.exhausted() {
                    return None;
                }
                let base_expr = self.filter_expr_in_zone(base_ct, true)?;
                let in_lib = if base_expr == "Filter::Any" {
                    "Filter::InZone(ZoneRef::Library)".to_string()
                } else {
                    format!("Filter::And(&[{base_expr}, Filter::InZone(ZoneRef::Library)])")
                };
                let fname = self.body.filter_static("PEEK_SPLIT", &in_lib);
                then_effs.push(format!(
                    "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                     zone: ChooseZone::Remembered, filter: &{fname}, min: 0, \
                     max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, \
                     not_chosen_movement: {move_expr}, then: &[], for_unchosen: &[] }}"
                ));
            }
            if then_effs.is_empty() {
                return None;
            }
            let first = format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: false, reveal_chosen: {reveal_chosen}, filter: {filter_ref}, \
                 min_pick: {min_pick}, max_pick: {max_pick}, \
                 picked: PeekPickDest::StayOnTop, \
                 rest: PeekRestDest::BottomOfLibrary {{ random: true }}, if_picked: &[] }}"
            );
            return Some((
                format!(
                    "Effect::CaptureAffected {{ first: &[{first}], then: &[{}] }}",
                    then_effs.join(", ")
                ),
                trailing,
            ));
        }

        // Shape 3: Single optionally revealed chosen card -> optional conditional
        // battlefield (+ optional haste) -> else hand -> rest bottom random.
        if max_pick == 1
            && reveal_flag
            && !mandatory
            && s1_api == "ChangeZone"
            && s1.peek("Origin") == Some("Library")
            && s1.peek("Destination") == Some("Battlefield")
            && s1.peek("Defined") == Some("ChosenCard")
            && s1.peek("Optional") == Some("True")
            && s1.peek("ConditionDefined") == Some("Remembered")
        {
            s1.take("Origin");
            s1.take("Destination");
            s1.take("Defined");
            s1.take("Optional");
            s1.take("ConditionDefined");
            if !matches!(
                s1.take("ConditionCompare").as_deref(),
                None | Some("EQ1" | "GE1")
            ) {
                return None;
            }
            let bf_tapped = match s1.take("Tapped").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let imprinted_bf = matches!(s1.take("Imprint").as_deref(), Some("True"));
            let cond_pres = s1.take("ConditionPresent")?;
            let bf_cond_stripped = Self::wave28_zones_strip_chosen_card_atom(&cond_pres)?;
            let bf_cond_expr = self.filter_expr_in_zone(&bf_cond_stripped, true)?;
            let bf_cond_ref = if bf_cond_expr == "Filter::Any" {
                "&Filter::Any".to_string()
            } else {
                format!("&{}", self.body.filter_static("PEEK_BF", &bf_cond_expr))
            };
            let mut cur_name = s1.take("SubAbility")?;
            if !s1.exhausted() {
                return None;
            }

            let mut bf_mods = Vec::new();
            let cur_body = self.svars.get(cur_name.trim())?.clone();
            let (cur_api, mut cur_p) = Params::parse(&cur_body)?;
            cur_p.drop_prose();
            if cur_api == "Pump"
                && imprinted_bf
                && cur_p.take("Defined").as_deref() == Some("Imprinted")
                && cur_p.take("ConditionDefined").as_deref() == Some("Remembered")
                && cur_p
                    .take("ConditionPresent")
                    .as_deref()
                    .is_some_and(|v| v.contains("IsImprinted") && v.contains("inZoneBattlefield"))
                && matches!(
                    cur_p.take("ConditionCompare").as_deref(),
                    None | Some("EQ1" | "GE1")
                )
                && cur_p.take("KW").as_deref() == Some("Haste")
            {
                cur_name = cur_p.take("SubAbility")?;
                if !cur_p.exhausted() {
                    return None;
                }
                bf_mods.push("Modifier::AddKeyword(KeywordSet::HASTE)".to_string());
            }

            let hand_body = self.svars.get(cur_name.trim())?.clone();
            let (hand_api, mut hp) = Params::parse(&hand_body)?;
            hp.drop_prose();
            if hand_api != "ChangeZone"
                || hp.take("Defined").as_deref() != Some("ChosenCard")
                || hp.take("Origin").as_deref() != Some("Library")
                || hp.take("Destination").as_deref() != Some("Hand")
                || hp.take("ConditionDefined").as_deref() != Some("Remembered")
                || !hp
                    .take("ConditionPresent")
                    .as_deref()
                    .is_some_and(|v| v.contains("ChosenCard") && v.contains("inZoneBattlefield"))
                || !matches!(
                    hp.take("ConditionCompare").as_deref(),
                    Some("EQ0" | "LT1" | "LE0")
                )
            {
                return None;
            }
            let rest_name = hp.take("SubAbility")?;
            if !hp.exhausted() {
                return None;
            }
            let rest_body = self.svars.get(rest_name.trim())?.clone();
            let (rest_api, mut rp) = Params::parse(&rest_body)?;
            rp.drop_prose();
            if rest_api != "ChangeZoneAll"
                || rp.take("Origin").as_deref() != Some("Library")
                || rp.take("Destination").as_deref() != Some("Library")
                || rp.take("LibraryPosition").as_deref() != Some("-1")
                || rp.take("RandomOrder").as_deref() != Some("True")
                || rp.take("ChangeType").as_deref() != Some("Card.IsRemembered")
            {
                return None;
            }
            let tail = rp.take("SubAbility");
            if !rp.exhausted() {
                return None;
            }
            let trailing = self.wave28_zones_consume_tail_cleanup(tail);

            let move_bf = Self::format_move_and_modify(
                "MoveSubject::Target(TargetSpec::EventObject)",
                Some("ZoneRef::Library"),
                false,
                false,
                bf_tapped,
                None,
                None,
                &bf_mods,
                if bf_mods.is_empty() {
                    "Duration::Indefinitely"
                } else {
                    "Duration::UntilEndOfTurn"
                },
            );
            let first = format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: false, reveal_chosen: {reveal_chosen}, filter: {filter_ref}, \
                 min_pick: {min_pick}, max_pick: 1, picked: PeekPickDest::StayOnTop, \
                 rest: PeekRestDest::BottomOfLibrary {{ random: true }}, if_picked: &[] }}"
            );
            let then_bf = format!(
                "Effect::ForEachRemembered {{ filter: {bf_cond_ref}, \
                 effects: &[Effect::MayDo {{ effects: &[{move_bf}] }}] }}"
            );
            let then_hand = "Effect::ChooseCardEx { chooser: PlayerRel::You, \
                 zone: ChooseZone::Remembered, filter: &Filter::InZone(ZoneRef::Library), \
                 min: 0, max: Amount::Fixed(0), reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: ChooseMove::Hand, \
                 then: &[], for_unchosen: &[] }";
            return Some((
                format!(
                    "Effect::CaptureAffected {{ first: &[{first}], then: &[{then_bf}, {then_hand}] }}"
                ),
                trailing,
            ));
        }

        None
    }

    fn wave28_zones_peek_top1_conditional_branches(
        &mut self,
        sub_name: &str,
    ) -> Option<(String, Option<String>)> {
        let mut cursor = Some(sub_name.to_string());
        let mut branches = Vec::new();
        let mut trailing = None;
        let mut steps = 0usize;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 6 {
                return None;
            }
            if self.is_wave8_cleanup_svar(&name, false) {
                trailing = self.wave28_zones_cleanup_next(&name);
                break;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if sp.take("ConditionDefined").as_deref() != Some("Remembered") {
                return None;
            }
            let present = sp.take("ConditionPresent")?;
            if !matches!(
                sp.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            ) {
                return None;
            }
            sp.take("ConditionDescription");
            let next = sp.take("SubAbility");
            if sp.entries.iter().any(|(_, v)| v.contains("Remembered")) {
                return None;
            }
            let filter_expr = self.filter_expr_in_zone(&present, true)?;
            let filter_ref = if filter_expr == "Filter::Any" {
                "&Filter::Any".to_string()
            } else {
                format!("&{}", self.body.filter_static("PEEK_COND", &filter_expr))
            };
            let effs = self.effect_of_followup(&api, &mut sp, None)?;
            if !sp.exhausted() || effs.is_empty() {
                return None;
            }
            branches.push(format!(
                "Effect::ForEachRemembered {{ filter: {filter_ref}, effects: &[{}] }}",
                effs.join(", ")
            ));
            cursor = next;
        }
        if branches.is_empty() {
            return None;
        }
        let first = "Effect::PeekAndReveal { library: PlayerRel::You, count: Amount::Fixed(1), \
                     reveal_all: false, reveal_chosen: false, filter: &Filter::Any, \
                     min_pick: 1, max_pick: 1, picked: PeekPickDest::StayOnTop, \
                     rest: PeekRestDest::StayInOrder, if_picked: &[] }";
        Some((
            format!(
                "Effect::CaptureAffected {{ first: &[{first}], then: &[{}] }}",
                branches.join(", ")
            ),
            trailing,
        ))
    }

    fn wave28_zones_peek_optional_top1_to_hand(
        &mut self,
        library: &str,
        reveal_valid: Option<&str>,
        sub_name: &str,
    ) -> Option<(String, Option<String>)> {
        let body = self.svars.get(sub_name)?.clone();
        let (api, mut sp) = Params::parse(&body)?;
        sp.drop_prose();
        if api != "ChangeZone"
            || sp.take("Defined").as_deref() != Some("Remembered")
            || sp.take("Origin").as_deref() != Some("Library")
            || sp.take("Destination").as_deref() != Some("Hand")
            || sp.has("ConditionDefined")
        {
            return None;
        }
        let next = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }
        let mut if_picked = Vec::new();
        let trailing = if let Some(next_name) = next {
            if self.is_wave8_cleanup_svar(&next_name, false) {
                self.wave28_zones_cleanup_next(&next_name)
            } else {
                let nb = self.svars.get(next_name.trim())?.clone();
                let (na, mut np) = Params::parse(&nb)?;
                np.drop_prose();
                if np.entries.iter().any(|(_, v)| v.contains("Remembered")) {
                    return None;
                }
                let after = np.take("SubAbility");
                let effs = self.effect_of_followup(&na, &mut np, None)?;
                if !np.exhausted() || effs.is_empty() {
                    return None;
                }
                if_picked = effs;
                self.wave28_zones_consume_tail_cleanup(after)
            }
        } else {
            None
        };
        let filter_ref = match reveal_valid {
            None | Some("Card") => "&Filter::Any".to_string(),
            Some(v) => {
                let expr = self.filter_expr_in_zone(v, true)?;
                format!("&{}", self.body.filter_static("PEEK", &expr))
            }
        };
        let eff = format!(
            "Effect::PeekAndReveal {{ library: {library}, count: Amount::Fixed(1), \
             reveal_all: false, reveal_chosen: true, filter: {filter_ref}, \
             min_pick: 0, max_pick: 1, picked: PeekPickDest::Hand, \
             rest: PeekRestDest::StayInOrder, if_picked: &[{}] }}",
            if_picked.join(", ")
        );
        Some((eff, trailing))
    }

    fn wave28_zones_strip_remembered_atom(raw: &str) -> Option<String> {
        let mut alts = Vec::new();
        for alt in raw.split(',').map(str::trim).filter(|a| !a.is_empty()) {
            let (base, rest) = alt.split_once('.')?;
            let mut saw = false;
            let mut kept = Vec::new();
            for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
                if atom == "IsRemembered" {
                    saw = true;
                } else {
                    kept.push(atom);
                }
            }
            if !saw {
                return None;
            }
            if kept.is_empty() {
                alts.push(base.trim().to_string());
            } else {
                alts.push(format!("{}.{}", base.trim(), kept.join("+")));
            }
        }
        (!alts.is_empty()).then(|| alts.join(","))
    }

    fn wave28_zones_strip_chosen_card_atom(raw: &str) -> Option<String> {
        let (base, rest) = raw.trim().split_once('.')?;
        let mut saw = false;
        let mut kept = Vec::new();
        for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            if atom == "ChosenCard" {
                saw = true;
            } else {
                kept.push(atom);
            }
        }
        if !saw {
            return None;
        }
        if kept.is_empty() {
            Some(base.trim().to_string())
        } else {
            Some(format!("{}.{}", base.trim(), kept.join("+")))
        }
    }

    fn wave28_zones_is_cleanup_with_imprint(&self, name: &str) -> bool {
        let Some(body) = self.svars.get(name.trim()) else {
            return false;
        };
        let Some((api, mut cp)) = Params::parse(body) else {
            return false;
        };
        cp.drop_prose();
        if api != "Cleanup" {
            return false;
        }
        cp.take("ClearRemembered");
        cp.take("ClearImprinted");
        cp.take("ClearChosenCard");
        cp.take("SubAbility");
        cp.exhausted()
    }

    fn wave28_zones_cleanup_next(&self, name: &str) -> Option<String> {
        let body = self.svars.get(name.trim())?;
        let (api, mut cp) = Params::parse(body)?;
        cp.drop_prose();
        if api != "Cleanup" {
            return None;
        }
        cp.take("SubAbility")
    }

    fn wave28_zones_consume_tail_cleanup(&self, sub: Option<String>) -> Option<String> {
        let name = sub?;
        if self.is_wave8_cleanup_svar(&name, true)
            || self.wave28_zones_is_cleanup_with_imprint(&name)
        {
            self.wave28_zones_cleanup_next(&name)
        } else {
            Some(name)
        }
    }
    /// Extra library-search shapes before `search_library`:
    /// 1. Unfiltered `Library -> Hand | ChangeType$ Card | NoReveal$ True`
    ///    (CR 701.23 already omits revealing unfiltered searches).
    /// 2. Mandatory `DestinationAlternative$ Battlefield | DestAltSVar$ MANDATORY X`
    ///    where `X` is `Count$wasCastFromGraveyard.1.0`.
    pub(super) fn wave28_zones_search_library_extra(
        &mut self,
        p: &mut Params,
        destination: &str,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if destination == "Hand"
            && p.peek("NoReveal") == Some("True")
            && matches!(p.peek("ChangeType"), Some("Card" | "Card.YouOwn"))
            && !p.has("DestinationAlternative")
            && !p.has("Reveal")
        {
            p.take("NoReveal");
            return self.search_library(p, destination, target, targets_here);
        }
        if destination == "Hand"
            && !targets_here
            && p.peek("DestinationAlternative") == Some("Battlefield")
            && !p.has("LibraryPositionAlternative")
            && !p.has("AlternativeDecider")
            && let Some(raw_alt) = p.peek("DestAltSVar").map(str::to_string)
            && let Some(var) = raw_alt.trim().strip_prefix("MANDATORY ")
            && self
                .svars
                .get(var.trim())
                .map(String::as_str)
                .map(str::trim)
                == Some("Count$wasCastFromGraveyard.1.0")
        {
            let mut probe = p.clone();
            probe.take("DestinationAlternative");
            probe.take("DestAltSVar");
            let mut probe_bf = probe.clone();
            let hand_effs = self.search_library(&mut probe, "Hand", target, targets_here)?;
            let bf_effs =
                self.search_library(&mut probe_bf, "Battlefield", target, targets_here)?;
            if !probe.exhausted() || !probe_bf.exhausted() {
                return None;
            }
            *p = probe;
            return Some(vec![format!(
                "Effect::IfCondition {{ condition: Condition::SourceCastFromZone(ZoneRef::Graveyard),                  then: &[{}], otherwise: &[{}] }}",
                bf_effs.join(", "),
                hand_effs.join(", ")
            )]);
        }
        None
    }

    /// Targeted `ChangeZone` with `DestinationAlternative$`:
    /// 1. `Graveyard -> Library | DestinationAlternative$ Library | LibraryPositionAlternative$ -1`
    ///    (controller chooses top or bottom of owner's library).
    /// 2. `Graveyard -> Hand | DestinationAlternative$ Battlefield | DestAltSVar$ MANDATORY X`
    ///    where `X = Count$Kicked.1.0` -> `Effect::IfKicked`.
    /// 3. `Graveyard -> Hand | DestinationAlternative$ Battlefield | DestAltSVar$ TriggeredCard$Valid <Subtype>`
    ///    -> `Effect::IfCondition(ObjectMatches(EventObject, <Subtype>), ChooseOne([Battlefield, Hand]), Hand)`.
    pub(super) fn wave28_zones_destination_alt(
        &mut self,
        p: &mut Params,
        origin: &str,
        destination: &str,
        target: &str,
        single_target: bool,
    ) -> Option<Vec<String>> {
        if !single_target || !target.starts_with("TargetSpec::CardInGraveyard") {
            return None;
        }
        if origin == "Graveyard"
            && destination == "Hand"
            && p.peek("DestinationAlternative") == Some("Battlefield")
            && !p.has("AlternativeDecider")
            && !p.has("LibraryPositionAlternative")
            && let Some(raw_alt) = p.peek("DestAltSVar").map(str::to_string)
        {
            let mut probe = p.clone();
            probe.take("DestinationAlternative");
            probe.take("DestAltSVar");
            probe.take("IsCurse");
            let tapped = match probe.take("Tapped").as_deref() {
                None | Some("False") => false,
                Some("True") => true,
                Some(_) => return None,
            };
            if !matches!(probe.take("ChangeNum").as_deref(), None | Some("1"))
                || !matches!(probe.take("GainControl").as_deref(), None | Some("True"))
                || !probe.exhausted()
            {
                return None;
            }
            let bf_eff = if tapped {
                format!(
                    "Effect::GraveyardToBattlefieldModified {{ target: {target},                      owner_control: false, tapped: true, counters: None, modifiers: &[] }}"
                )
            } else {
                format!(
                    "Effect::GraveyardToBattlefield {{ target: {target},                      owner_control: false, counters: None }}"
                )
            };
            if let Some(var) = raw_alt.trim().strip_prefix("MANDATORY ")
                && self
                    .svars
                    .get(var.trim())
                    .map(String::as_str)
                    .map(str::trim)
                    == Some("Count$Kicked.1.0")
            {
                *p = probe;
                return Some(vec![format!(
                    "Effect::IfKicked {{                      then: &[{bf_eff}],                      otherwise: &[Effect::GraveyardToHand {{ target: {target} }}] }}"
                )]);
            }
            if let Some(valid) = raw_alt.trim().strip_prefix("TriggeredCard$Valid ")
                && self.trigger_mode.as_deref() == Some("ChangesZone")
            {
                let cond_expr = self.filter_expr(valid.trim())?;
                let cond_ref = if cond_expr == "Filter::Any" {
                    "&Filter::Any".to_string()
                } else {
                    format!("&{}", self.body.filter_static("DEST_ALT", &cond_expr))
                };
                *p = probe;
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: Condition::ObjectMatches {{ what: &TargetSpec::EventObject, filter: {cond_ref} }},                      then: &[Effect::ChooseOne {{ choices: &[                     Effect::GraveyardToBattlefield {{ target: {target}, owner_control: false, counters: None }},                      Effect::GraveyardToHand {{ target: {target} }}] }}],                      otherwise: &[Effect::GraveyardToHand {{ target: {target} }}] }}"
                )]);
            }
        }
        None
    }

    /// Event-object `Graveyard -> Library | DestinationAlternative$ Library |
    /// LibraryPositionAlternative$ -1` ("put it on the top or bottom of its owner's library").
    pub(super) fn wave28_zones_event_graveyard_library_alt(p: &mut Params) -> Option<Vec<String>> {
        if p.peek("DestinationAlternative") == Some("Library")
            && p.peek("LibraryPositionAlternative") == Some("-1")
            && matches!(p.peek("LibraryPosition"), None | Some("0"))
            && !p.has("AlternativeDecider")
            && !p.has("DestAltSVar")
            && !p.has("Shuffle")
        {
            let mut probe = p.clone();
            probe.take("DestinationAlternative");
            probe.take("LibraryPositionAlternative");
            probe.take("LibraryPosition");
            probe.take("IsCurse");
            if probe.exhausted() {
                *p = probe;
                return Some(vec![
                    "Effect::ChooseOne { choices: &[                     Effect::GraveyardToTop { target: TargetSpec::EventObject },                      Effect::PutOnBottomOfLibraryFromGraveyard { target: TargetSpec::EventObject }] }"
                        .to_string(),
                ]);
            }
        }
        None
    }
}

enum Wave28PlayAmount {
    One,
    Conditional {
        cond: String,
        if_true: u8,
        if_false: u8,
    },
}
