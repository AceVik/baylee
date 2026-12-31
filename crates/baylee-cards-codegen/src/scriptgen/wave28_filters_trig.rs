//! Wave 28 Lane 5 readers: `Event$ Moved` replacements, optional trigger
//! deciders relative to the triggering event, and active-comparison triggers.
//!
//! Every rule here targets an existing `baylee-cards-dsl` / `baylee-engine`
//! primitive strictly under CR 614 / CR 603 semantics, leaving unsupported
//! triggers, filters, and custom counters cleanly refused.

use super::{Params, Tx, counter_kind};

/// Origin constraint on a graveyard replacement rule.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GraveyardOrigin {
    Any,
    Battlefield,
}

impl GraveyardOrigin {
    pub(super) const fn as_dsl(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::Battlefield => Some("ZoneRef::Battlefield"),
        }
    }
}

struct ParsedGraveyardAlt {
    cleaned: String,
    owner: Option<&'static str>,
    controller_lki: Option<&'static str>,
    damaged_by: &'static str,
}

/// Parsed graveyard-arrival replacement filter and LKI/damage scoping shared
/// across `ExileInsteadOfGraveyard`, `ExileInsteadOfGraveyardWithRider`, and
/// `RedirectGraveyard`.
pub(super) struct ParsedGraveyardReplacementTarget {
    pub(super) filter_ref: String,
    pub(super) owner: Option<&'static str>,
    pub(super) controller_lki: Option<&'static str>,
    pub(super) damaged_by: &'static str,
    pub(super) link_to_source: bool,
    pub(super) is_self: bool,
}

impl Tx<'_> {
    /// Whether `trigger` binds `event_object` to the single damage source in
    /// `trigger/events.rs`, so `TriggeredSourceController` unambiguously means
    /// `PlayerRel::ControllerOfEvent`.
    pub(super) fn single_source_damage_trigger_binds_source(trigger: &str) -> bool {
        trigger.starts_with("Trigger::DealsDamageToPlayer {")
            || trigger.starts_with("Trigger::DealsNoncombatDamageToPlayer {")
            || trigger.starts_with("Trigger::DealsCombatDamageToPlayer(")
            || trigger.starts_with("Trigger::DealsCombatDamageToOpponent(")
            || trigger.starts_with("Trigger::DealsDamageToOpponent(")
            || trigger.starts_with("Trigger::DealsCombatDamageToYou(")
            || trigger.starts_with("Trigger::DealsCombatDamage(")
            || trigger.starts_with("Trigger::DealsCombatDamageToPlayerOrPlaneswalker(")
            || trigger.starts_with("Trigger::DealsCombatDamageToPlayerOrBattle(")
    }

    /// Maps an `OptionalDecider$` other than `You` onto the matching
    /// `PlayerRel` bound by `trigger` at resolution time.
    pub(super) fn wave28_optional_decider_rel(
        mode: &str,
        trigger: &str,
        decider: &str,
        trigger_is_self: bool,
    ) -> Option<&'static str> {
        match (mode, decider) {
            ("ChangesZone", "TriggeredCardController")
                if !trigger_is_self && !trigger.starts_with("Trigger::ChangesZoneAll") =>
            {
                Some("PlayerRel::ControllerOfEvent")
            }
            ("ChangesZone", "TriggeredCardOwner")
                if !trigger.starts_with("Trigger::ChangesZoneAll") =>
            {
                Some("PlayerRel::OwnerOfEvent")
            }
            ("DamageDone" | "DamageDoneOnce", "TriggeredSourceController")
                if Self::single_source_damage_trigger_binds_source(trigger) =>
            {
                Some("PlayerRel::ControllerOfEvent")
            }
            ("AttackersDeclared", "TriggeredAttackingPlayer")
                if trigger.starts_with("Trigger::PlayerAttacked(")
                    || trigger.starts_with("Trigger::AttackersNumber {")
                    || trigger.starts_with("Trigger::AttackersDeclaredAgainst {") =>
            {
                Some("PlayerRel::EventPlayer")
            }
            ("SpellCast", "TriggeredActivator") if trigger.starts_with("Trigger::SpellCast(") => {
                Some("PlayerRel::EventPlayer")
            }
            ("Phase", "TriggeredPlayer") if trigger.starts_with("Trigger::StepBegin {") => {
                Some("PlayerRel::ActivePlayer")
            }
            (
                "LifeGained" | "LifeLost" | "Discarded" | "LandPlayed" | "SearchedLibrary"
                | "Drawn" | "Sacrificed",
                "TriggeredPlayer",
            ) => Some("PlayerRel::EventPlayer"),
            ("TapsForMana", "TriggeredCardController" | "TriggeredActivator") => {
                Some("PlayerRel::ControllerOfEvent")
            }
            (_, "EnchantedController") => Some("PlayerRel::ControllerOfAttached"),
            _ => None,
        }
    }

    /// Resolves `(origin_on_r, origin_on_body, is_lki)` into a graveyard
    /// replacement origin requirement (`GraveyardOrigin`).
    pub(super) fn graveyard_replacement_origin(
        r_origin: Option<&str>,
        body_origin: Option<&str>,
        is_lki: bool,
    ) -> Option<GraveyardOrigin> {
        match (r_origin, body_origin) {
            (Some("Battlefield"), None | Some("All" | "Battlefield")) => {
                Some(GraveyardOrigin::Battlefield)
            }
            (None | Some("All"), None | Some("All")) => Some(GraveyardOrigin::Any),
            (None | Some("All"), Some("Battlefield")) if is_lki => {
                Some(GraveyardOrigin::Battlefield)
            }
            _ => None,
        }
    }

    /// Parses comma-separated `ValidCard$` / `ValidLKI$` alternatives on
    /// graveyard replacement rules, factoring shared `owner`, `controller_lki`,
    /// and `damaged_by` relations across all alternatives.
    pub(super) fn parse_graveyard_replacement_spec(
        &mut self,
        valid: &str,
        origin: GraveyardOrigin,
        is_lki: bool,
        static_prefix: &str,
    ) -> Option<ParsedGraveyardReplacementTarget> {
        let mut common_owner: Option<Option<&'static str>> = None;
        let mut common_ctrl: Option<Option<&'static str>> = None;
        let mut common_dmg: Option<&'static str> = None;
        let mut cleaned_alts = Vec::new();
        let aura_enchants_creature = self.body.abilities.iter().any(|a| {
            a.contains("Effect::AttachSelf { target: TargetSpec::Object(&Filter::CREATURE) }")
        });

        for raw_alt in valid.split(',') {
            let parsed =
                Self::parse_graveyard_alt(raw_alt, origin, is_lki, aura_enchants_creature)?;
            match common_owner {
                None => common_owner = Some(parsed.owner),
                Some(prev) if prev != parsed.owner => return None,
                Some(_) => {}
            }
            match common_ctrl {
                None => common_ctrl = Some(parsed.controller_lki),
                Some(prev) if prev != parsed.controller_lki => return None,
                Some(_) => {}
            }
            match common_dmg {
                None => common_dmg = Some(parsed.damaged_by),
                Some(prev) if prev != parsed.damaged_by => return None,
                Some(_) => {}
            }
            cleaned_alts.push(parsed.cleaned);
        }
        let owner = common_owner?;
        let controller_lki = common_ctrl?;
        let damaged_by = common_dmg?;
        let cleaned = cleaned_alts.join(",");
        let is_self = cleaned == "Card.Self";

        let filter_expr = if is_self {
            if owner.is_some() || controller_lki.is_some() || damaged_by != "DamagedByScope::Any" {
                return None;
            }
            "Filter::This".to_string()
        } else if cleaned == "Card"
            || (cleaned == "Permanent" && origin == GraveyardOrigin::Battlefield)
        {
            "Filter::Any".to_string()
        } else {
            self.filter_expr_in_zone(&cleaned, origin == GraveyardOrigin::Any)?
        };
        let filter_ref = match filter_expr.as_str() {
            "Filter::Any" => "&Filter::Any".to_string(),
            "Filter::This" => "&Filter::This".to_string(),
            "Filter::CREATURE" => "&Filter::CREATURE".to_string(),
            "Filter::NONTOKEN_CREATURE" => "&Filter::NONTOKEN_CREATURE".to_string(),
            "Filter::ANOTHER_CREATURE" => "&Filter::ANOTHER_CREATURE".to_string(),
            "Filter::INSTANT_OR_SORCERY" => "&Filter::INSTANT_OR_SORCERY".to_string(),
            "Filter::ARTIFACT" => "&Filter::ARTIFACT".to_string(),
            "Filter::LAND" => "&Filter::LAND".to_string(),
            "Filter::ENCHANTMENT" => "&Filter::ENCHANTMENT".to_string(),
            "Filter::PLANESWALKER" => "&Filter::PLANESWALKER".to_string(),
            _ => format!("&{}", self.body.filter_static(static_prefix, &filter_expr)),
        };

        let link_to_source = !is_self
            && (self.svars.values().any(|v| v.contains("ExiledWith"))
                || self
                    .body
                    .abilities
                    .iter()
                    .any(|a| a.contains("LinkedExile"))
                || self.oracle.to_ascii_lowercase().contains("exiled with"));

        Some(ParsedGraveyardReplacementTarget {
            filter_ref,
            owner,
            controller_lki,
            damaged_by,
            link_to_source,
            is_self,
        })
    }

    fn parse_graveyard_alt(
        raw_alt: &str,
        origin: GraveyardOrigin,
        is_lki: bool,
        aura_enchants_creature: bool,
    ) -> Option<ParsedGraveyardAlt> {
        let alt = raw_alt.trim();
        if alt.is_empty() {
            return None;
        }
        let (base, atoms_raw) = alt.split_once('.').unwrap_or((alt, ""));
        let base = base.trim();
        let mut owner: Option<&'static str> = None;
        let mut controller_lki: Option<&'static str> = None;
        let mut damaged_by: &'static str = "DamagedByScope::Any";
        let mut kept = Vec::new();
        for atom in atoms_raw
            .split('+')
            .map(str::trim)
            .filter(|a| !a.is_empty())
        {
            match atom {
                "DamagedBy"
                    if origin == GraveyardOrigin::Battlefield
                        && is_lki
                        && damaged_by == "DamagedByScope::Any" =>
                {
                    damaged_by = "DamagedByScope::SourceThisTurn";
                }
                "DamagedByCard.YouCtrl;Emblem.YouCtrl" | "DamagedByCard.YouCtrl"
                    if origin == GraveyardOrigin::Battlefield
                        && is_lki
                        && damaged_by == "DamagedByScope::Any" =>
                {
                    damaged_by = "DamagedByScope::SourceControllerThisTurn";
                }
                "DamagedBy Enchanted"
                    if origin == GraveyardOrigin::Battlefield
                        && is_lki
                        && damaged_by == "DamagedByScope::Any"
                        && aura_enchants_creature =>
                {
                    damaged_by = "DamagedByScope::AttachedCreatureThisTurn";
                }
                "OppOwn" if owner.is_none() => owner = Some("PlayerRel::EachOpponent"),
                "YouOwn" if owner.is_none() => owner = Some("PlayerRel::You"),
                "OwnedBy Player.EnchantedBy" | "OwnedBy EnchantedPlayer" if owner.is_none() => {
                    owner = Some("PlayerRel::EnchantedPlayer");
                }
                "OppCtrl" if controller_lki.is_none() => {
                    controller_lki = Some("PlayerRel::EachOpponent");
                }
                "YouCtrl" if controller_lki.is_none() => controller_lki = Some("PlayerRel::You"),
                "YouDontCtrl" if controller_lki.is_none() => {
                    controller_lki = Some("PlayerRel::EachOtherPlayer");
                }
                "ControlledBy Player.EnchantedBy" if controller_lki.is_none() => {
                    controller_lki = Some("PlayerRel::EnchantedPlayer");
                }
                other => {
                    if other.contains("DamagedBy")
                        || other.contains("Ctrl")
                        || other.contains("Own")
                        || other.contains("ControlledBy")
                        || other.contains("OwnedBy")
                        || other.contains("CastSa")
                        || other.contains("MayPlaySource")
                        || other.contains("IsRemembered")
                        || other.contains(';')
                    {
                        return None;
                    }
                    kept.push(other);
                }
            }
        }
        let cleaned = if kept.is_empty() {
            base.to_string()
        } else {
            format!("{base}.{}", kept.join("+"))
        };
        Some(ParsedGraveyardAlt {
            cleaned,
            owner,
            controller_lki,
            damaged_by,
        })
    }

    /// Atomic-rollback entry point for Wave 28 Lane 5 `R: Event$ Moved` rules.
    pub(super) fn wave28_filters_trig_replacement(&mut self, spec: &str) -> Option<()> {
        let saved_statics = self.body.statics.len();
        let saved_enter_mods = self.body.enter_modifiers.len();
        let saved_abilities = self.body.abilities.len();
        let saved_unclaimed = self.unclaimed.borrow().clone();
        let res = self.wave28_filters_trig_replacement_inner(spec);
        if res.is_none() {
            self.body.statics.truncate(saved_statics);
            self.body.enter_modifiers.truncate(saved_enter_mods);
            self.body.abilities.truncate(saved_abilities);
            let keep_token_reason = self.unclaimed.borrow().as_ref().is_some_and(|r| {
                r == "`Token` with no token scripts to read it against"
                    || r.starts_with("token script `")
            });
            if !keep_token_reason {
                *self.unclaimed.borrow_mut() = saved_unclaimed;
            }
        }
        res
    }

    fn wave28_filters_trig_replacement_inner(&mut self, spec: &str) -> Option<()> {
        let (event, p) = Params::parse(spec)?;
        if event != "Moved" {
            return None;
        }
        self.wave28_opponent_discard_to_bf(p.clone())
            .or_else(|| self.wave28_discard_to_library_top(p.clone()))
            .or_else(|| self.wave28_enter_additional_types_pt(p.clone()))
            .or_else(|| self.wave28_redirect_graveyard(p.clone()))
            .or_else(|| self.wave28_exile_instead_of_graveyard_with_rider(p))
    }

    /// `ReplacementRule::PutOntoBattlefieldOnOpponentDiscard` for self
    /// hand-discard replacement into play with optional ETB counters.
    fn wave28_opponent_discard_to_bf(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("ActiveZones").as_deref() != Some("Hand")
            || p.take("ValidCard").as_deref() != Some("Card.Self")
            || p.take("ValidCause").as_deref() != Some("SpellAbility.OppCtrl")
            || p.take("Discard").as_deref() != Some("True")
            || p.take("EffectOnly").as_deref() != Some("True")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
        {
            return None;
        }
        let with = p.take("ReplaceWith")?;
        if !p.exhausted() {
            return None;
        }
        let (api, mut body) = self.svars.get(with.trim()).and_then(|s| Params::parse(s))?;
        body.drop_prose();
        if api != "ChangeZone"
            || body.take("Defined").as_deref() != Some("ReplacedCard")
            || !matches!(body.take("Origin").as_deref(), None | Some("Hand"))
            || body.take("Destination").as_deref() != Some("Battlefield")
            || !matches!(
                body.take("DefinedPlayer").as_deref(),
                None | Some("ReplacedPlayer")
            )
            || !matches!(body.take("Hidden").as_deref(), None | Some("True"))
        {
            return None;
        }
        let (counter_kind_expr, counter_count) = match (
            body.take("WithCountersType"),
            body.take("WithCountersAmount"),
        ) {
            (None, None) => ("None".to_string(), 0_u16),
            (Some(raw_kind), raw_amt) => {
                let kind = counter_kind(raw_kind.trim())?;
                let count: u16 = match raw_amt {
                    None => 1,
                    Some(s) => s.trim().parse().ok()?,
                };
                if count == 0 {
                    return None;
                }
                (format!("Some({kind})"), count)
            }
            (None, Some(_)) => return None,
        };
        if !body.exhausted() {
            return None;
        }
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::PutOntoBattlefieldOnOpponentDiscard {{ \
             counter_kind: {counter_kind_expr}, counter_count: {counter_count} }})"
        ));
        Some(())
    }

    /// `ReplacementRule::MayDiscardToLibraryTop` and
    /// `ReplacementRule::MayRevealOpponentDiscardToLibraryTop` when
    /// `ChangeZone | Destination$ Library` leaves off redundant `NoShuffle$`.
    fn wave28_discard_to_library_top(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("ActiveZones").as_deref() != Some("Battlefield")
            || !matches!(
                p.take("ValidCard").as_deref(),
                Some("Card.YouCtrl" | "Card.YouOwn")
            )
            || p.take("Discard").as_deref() != Some("True")
            || p.take("EffectOnly").as_deref() != Some("True")
            || p.take("Optional").as_deref() != Some("True")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
        {
            return None;
        }
        let opp_cause = match p.take("ValidCause").as_deref() {
            None => false,
            Some("SpellAbility.OppCtrl") => true,
            Some(_) => return None,
        };
        let with = p.take("ReplaceWith")?;
        if !p.exhausted() {
            return None;
        }
        let (api, mut body) = self.svars.get(with.trim()).and_then(|s| Params::parse(s))?;
        body.drop_prose();
        let cz_body = if opp_cause {
            let sub_name = body.take("SubAbility")?;
            if api != "Reveal"
                || !matches!(body.take("Defined").as_deref(), None | Some("You"))
                || body.take("RevealDefined").as_deref() != Some("ReplacedCard")
                || !body.exhausted()
            {
                return None;
            }
            let (sub_api, mut sub) = self
                .svars
                .get(sub_name.trim())
                .and_then(|s| Params::parse(s))?;
            sub.drop_prose();
            if sub_api != "ChangeZone" {
                return None;
            }
            sub
        } else {
            if api != "ChangeZone" {
                return None;
            }
            body
        };
        if !Self::is_top_of_library_change_zone(cz_body) {
            return None;
        }
        let rule = if opp_cause {
            "MayRevealOpponentDiscardToLibraryTop"
        } else {
            "MayDiscardToLibraryTop"
        };
        self.body
            .abilities
            .push(format!("AbilityDef::Replacement(ReplacementRule::{rule})"));
        Some(())
    }

    fn is_top_of_library_change_zone(mut body: Params) -> bool {
        body.take("Defined").as_deref() == Some("ReplacedCard")
            && body.take("Origin").as_deref() == Some("All")
            && body.take("Destination").as_deref() == Some("Library")
            && matches!(body.take("Shuffle").as_deref(), None | Some("False"))
            && matches!(body.take("NoShuffle").as_deref(), None | Some("True"))
            && matches!(body.take("LibraryPosition").as_deref(), None | Some("0"))
            && matches!(body.take("Hidden").as_deref(), None | Some("True"))
            && body.exhausted()
    }

    /// `ReplacementRule::EnterAsAdditionalTypesAndPt` (`Layer$ Copy`,
    /// `ReplacementResult$ Updated`, `Clone` setting P/T and `AddTypes$`).
    fn wave28_enter_additional_types_pt(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("ActiveZones").as_deref() != Some("Battlefield")
            || p.take("Destination").as_deref() != Some("Battlefield")
            || p.take("Layer").as_deref() != Some("Copy")
            || p.take("ReplacementResult").as_deref() != Some("Updated")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
        {
            return None;
        }
        let valid = p.take("ValidCard")?;
        let with = p.take("ReplaceWith")?;
        if !p.exhausted() || valid.contains("Self") {
            return None;
        }
        let (api, mut body) = self.svars.get(with.trim()).and_then(|s| Params::parse(s))?;
        body.drop_prose();
        if api != "Clone"
            || body.take("Defined").as_deref() != Some("ReplacedCard")
            || body.take("CloneTarget").as_deref() != Some("ReplacedCard")
        {
            return None;
        }
        let power: i16 = body.take("SetPower")?.trim().parse().ok()?;
        let toughness: i16 = body.take("SetToughness")?.trim().parse().ok()?;
        let add_types_raw = body.take("AddTypes")?;
        if !body.exhausted() {
            return None;
        }

        let (types_expr, subtypes) = self.parse_additional_types_and_subtypes(&add_types_raw)?;
        let filter_expr = self.filter_expr(&valid)?;
        let filter_ref = if filter_expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("ENTER", &filter_expr))
        };
        let subtypes_expr = subtypes.join(", ");
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::EnterAsAdditionalTypesAndPt {{ \
             filter: {filter_ref}, add_types: {types_expr}, add_subtypes: &[{subtypes_expr}], \
             power: {power}, toughness: {toughness} }})"
        ));
        Some(())
    }

    fn parse_additional_types_and_subtypes(&self, raw: &str) -> Option<(String, Vec<String>)> {
        let mut type_bits = Vec::new();
        let mut subtypes = Vec::new();
        for part in raw
            .split(['&', ','])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(bit) = match part {
                "Artifact" => Some("TypeSet::ARTIFACT"),
                "Battle" => Some("TypeSet::BATTLE"),
                "Creature" => Some("TypeSet::CREATURE"),
                "Enchantment" => Some("TypeSet::ENCHANTMENT"),
                "Land" => Some("TypeSet::LAND"),
                "Planeswalker" => Some("TypeSet::PLANESWALKER"),
                "Kindred" => Some("TypeSet::KINDRED"),
                _ => None,
            } {
                if !type_bits.contains(&bit) {
                    type_bits.push(bit);
                }
            } else {
                let path = self.cats.const_path(part)?;
                subtypes.push(path);
            }
        }
        if type_bits.is_empty() && subtypes.is_empty() {
            return None;
        }
        let types_expr = if type_bits.is_empty() {
            "TypeSet::EMPTY".to_string()
        } else {
            let mut joined = type_bits[0].to_string();
            for bit in &type_bits[1..] {
                joined = format!("{joined}.union({bit})");
            }
            joined
        };
        Some((types_expr, subtypes))
    }

    /// `ReplacementRule::RedirectGraveyard`: non-exile graveyard arrival
    /// redirection to hand, top/bottom of library, or library shuffle.
    fn wave28_redirect_graveyard(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("Destination").as_deref() != Some("Graveyard")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
        {
            return None;
        }
        let active_zones = p.take("ActiveZones");
        let r_origin = p.take("Origin");
        let (valid, is_lki) = match (p.take("ValidCard"), p.take("ValidLKI")) {
            (Some(v), None) => (v, false),
            (None, Some(v)) => (v, true),
            _ => return None,
        };
        let with = p.take("ReplaceWith")?;
        if !p.exhausted() {
            return None;
        }

        let (api, mut body) = self.svars.get(with.trim()).and_then(|s| Params::parse(s))?;
        body.drop_prose();
        if api != "ChangeZone"
            || body.take("Defined").as_deref() != Some("ReplacedCard")
            || !matches!(body.take("Hidden").as_deref(), None | Some("True"))
        {
            return None;
        }
        let body_origin = body.take("Origin");
        let dest_raw = body.take("Destination")?;
        let lib_pos = body.take("LibraryPosition");
        let shuffle = body.take("Shuffle");
        let reveal_raw = body.take("Reveal");
        if !body.exhausted() {
            return None;
        }

        let reveal = match reveal_raw.as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let destination = match dest_raw.as_str() {
            "Hand" if lib_pos.is_none() && !matches!(shuffle.as_deref(), Some("True")) => {
                "GraveyardRedirectDest::Hand"
            }
            "Library" => match (lib_pos.as_deref(), shuffle.as_deref()) {
                (None, Some("True")) => "GraveyardRedirectDest::ShuffleIntoLibrary",
                (Some("0"), None | Some("False")) => "GraveyardRedirectDest::TopOfLibrary",
                (Some("-1"), None | Some("False")) => "GraveyardRedirectDest::BottomOfLibrary",
                _ => return None,
            },
            _ => return None,
        };

        let origin = Self::graveyard_replacement_origin(
            r_origin.as_deref(),
            body_origin.as_deref(),
            is_lki,
        )?;
        let parsed = self.parse_graveyard_replacement_spec(&valid, origin, is_lki, "REPLACE")?;
        if parsed.damaged_by != "DamagedByScope::Any" {
            return None;
        }
        if parsed.is_self {
            if origin != GraveyardOrigin::Battlefield
                || !matches!(active_zones.as_deref(), None | Some("Battlefield"))
            {
                return None;
            }
        } else if active_zones.as_deref() != Some("Battlefield") {
            return None;
        }

        let origin_expr = origin
            .as_dsl()
            .map_or_else(|| "None".to_string(), |z| format!("Some({z})"));
        let owner_expr = parsed
            .owner
            .map_or_else(|| "None".to_string(), |o| format!("Some({o})"));
        let ctrl_expr = parsed
            .controller_lki
            .map_or_else(|| "None".to_string(), |c| format!("Some({c})"));
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::RedirectGraveyard {{ \
             filter: {}, origin: {origin_expr}, owner: {owner_expr}, \
             controller_lki: {ctrl_expr}, destination: {destination}, reveal: {reveal} }})",
            parsed.filter_ref
        ));
        Some(())
    }

    /// `ReplacementRule::ExileInsteadOfGraveyardWithRider`: graveyard-to-exile
    /// replacement with counters on exiled card, token creation, life gain,
    /// or LKI-power counters on source.
    fn wave28_exile_instead_of_graveyard_with_rider(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("ActiveZones").as_deref() != Some("Battlefield")
            || p.take("Destination").as_deref() != Some("Graveyard")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
        {
            return None;
        }
        let r_origin = p.take("Origin");
        let (valid, is_lki) = match (p.take("ValidCard"), p.take("ValidLKI")) {
            (Some(v), None) => (v, false),
            (None, Some(v)) => (v, true),
            _ => return None,
        };
        let with = p.take("ReplaceWith")?;
        if !p.exhausted() {
            return None;
        }

        let (api, mut body) = self.svars.get(with.trim()).and_then(|s| Params::parse(s))?;
        body.drop_prose();
        if api != "ChangeZone"
            || body.take("Defined").as_deref() != Some("ReplacedCard")
            || body.take("Destination").as_deref() != Some("Exile")
            || !matches!(body.take("Hidden").as_deref(), None | Some("True"))
        {
            return None;
        }
        let body_origin = body.take("Origin");
        let origin = Self::graveyard_replacement_origin(
            r_origin.as_deref(),
            body_origin.as_deref(),
            is_lki,
        )?;
        let parsed = self.parse_graveyard_replacement_spec(&valid, origin, is_lki, "REPLACE")?;
        let rider = self.parse_graveyard_exile_rider(&mut body)?;
        if !body.exhausted() {
            return None;
        }

        let origin_expr = origin
            .as_dsl()
            .map_or_else(|| "None".to_string(), |z| format!("Some({z})"));
        let owner_expr = parsed
            .owner
            .map_or_else(|| "None".to_string(), |o| format!("Some({o})"));
        let ctrl_expr = parsed
            .controller_lki
            .map_or_else(|| "None".to_string(), |c| format!("Some({c})"));
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyardWithRider {{ \
             filter: {}, origin: {origin_expr}, owner: {owner_expr}, \
             controller_lki: {ctrl_expr}, damaged_by: {}, \
             link_to_source: {}, rider: {rider} }})",
            parsed.filter_ref, parsed.damaged_by, parsed.link_to_source
        ));
        Some(())
    }

    fn parse_graveyard_exile_rider(&mut self, body: &mut Params) -> Option<String> {
        let counter_raw = body.take("WithCountersType");
        let cnt_amt = body.take("WithCountersAmount");
        let remember_changed = body.take("RememberChanged");
        let sub_name = body.take("SubAbility");

        if let Some(raw_kind) = counter_raw {
            if remember_changed.is_some() || sub_name.is_some() {
                return None;
            }
            let count: u16 = cnt_amt.as_deref()?.trim().parse().ok()?;
            if count <= 1 {
                return None;
            }
            let kind = counter_kind(raw_kind.trim())?;
            return Some(format!(
                "GraveyardExileRider::CountersOnExiled {{ kind: {kind}, count: {count} }}"
            ));
        }
        if cnt_amt.is_some() {
            return None;
        }

        let sub_name = sub_name?;
        let (sub_api, mut sub) = self
            .svars
            .get(sub_name.trim())
            .and_then(|s| Params::parse(s))?;
        sub.drop_prose();

        if remember_changed.as_deref() == Some("True") {
            return self.parse_remembered_exile_counter_rider(&sub_api, &mut sub);
        }
        if remember_changed.is_some() {
            return None;
        }

        match sub_api.as_str() {
            "Token" => self.parse_token_exile_rider(&mut sub),
            "ImmediateTrigger" => {
                let exec = sub.take("Execute")?;
                if !sub.exhausted() {
                    return None;
                }
                let exec_raw = self.svars.get(exec.trim())?.clone();
                if !exec_raw.trim_start().starts_with("DB$") {
                    return None;
                }
                let (trig_api, mut trig_p) = Params::parse(&exec_raw)?;
                trig_p.drop_prose();
                if trig_api != "Token" {
                    return None;
                }
                self.parse_token_exile_rider(&mut trig_p)
            }
            "GainLife" => {
                if !matches!(sub.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let amount: u16 = sub.take("LifeAmount")?.trim().parse().ok()?;
                if amount == 0 || !sub.exhausted() {
                    return None;
                }
                Some(format!("GraveyardExileRider::GainLife({amount})"))
            }
            "PutCounter" => {
                if sub.take("Defined").as_deref() != Some("Self")
                    || !matches!(sub.take("ETB").as_deref(), None | Some("False"))
                {
                    return None;
                }
                let kind = counter_kind(sub.take("CounterType")?.trim())?;
                let num_raw = sub.take("CounterNum")?;
                if !sub.exhausted() {
                    return None;
                }
                let def = self
                    .svars
                    .get(num_raw.trim())
                    .map_or(num_raw.trim(), String::as_str)
                    .trim();
                if def != "ReplacedCardLKI$CardPower" {
                    return None;
                }
                Some(format!(
                    "GraveyardExileRider::PowerCountersOnSource({kind})"
                ))
            }
            _ => None,
        }
    }

    fn parse_remembered_exile_counter_rider(
        &self,
        sub_api: &str,
        sub: &mut Params,
    ) -> Option<String> {
        if sub_api != "PutCounter" || sub.take("Defined").as_deref() != Some("Remembered") {
            return None;
        }
        let kind = counter_kind(sub.take("CounterType")?.trim())?;
        let count: u16 = match sub.take("CounterNum") {
            None => 1,
            Some(raw) => raw.trim().parse().ok()?,
        };
        if count == 0 {
            return None;
        }
        if let Some(cleanup_name) = sub.take("SubAbility") {
            let (c_api, mut c_p) = self
                .svars
                .get(cleanup_name.trim())
                .and_then(|s| Params::parse(s))?;
            c_p.drop_prose();
            if c_api != "Cleanup"
                || c_p.take("ClearRemembered").as_deref() != Some("True")
                || !c_p.exhausted()
            {
                return None;
            }
        }
        if !sub.exhausted() {
            return None;
        }
        Some(format!(
            "GraveyardExileRider::CountersOnExiled {{ kind: {kind}, count: {count} }}"
        ))
    }

    fn parse_token_exile_rider(&mut self, p: &mut Params) -> Option<String> {
        if !matches!(p.take("TokenOwner").as_deref(), None | Some("You")) {
            return None;
        }
        let count: u8 = match p.take("TokenAmount") {
            None => 1,
            Some(raw) => raw.trim().parse().ok()?,
        };
        if count == 0 {
            return None;
        }
        let Some(stem) = p.take("TokenScript") else {
            return self.deny("a `Token` effect naming no `TokenScript$`".to_string());
        };
        if !p.exhausted() {
            return None;
        }
        let Some(tokens) = self.tokens else {
            return self.deny("`Token` with no token scripts to read it against".to_string());
        };
        let Some(tbody) = tokens.body_fixed(stem.trim(), self.cats) else {
            return self.deny(format!("token script `{stem}`"));
        };
        if self
            .oracle
            .to_ascii_lowercase()
            .contains("exile it instead. when you do, create")
        {
            return Some(format!(
                "GraveyardExileRider::WhenExiled(&[Effect::CreateTokenN {{ token: &generated_tokens::{}, amount: Amount::Fixed({count}) }}])",
                tbody.constant
            ));
        }
        Some(format!(
            "GraveyardExileRider::CreateToken {{ token: &generated_tokens::{}, count: {count} }}",
            tbody.constant
        ))
    }

    /// Upkeep triggers choosing an opponent who controls strictly more of a
    /// permanent type than the active player (`OpponentWithMoreThanActivePlayer`).
    pub(super) fn wave28_oath_triggers(
        &mut self,
        mode: &str,
        trigger: &str,
        body: &str,
        zone: &str,
        once_per_turn: &str,
        condition: &str,
    ) -> Option<()> {
        if mode != "Phase"
            || trigger
                != "Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::EachPlayer }"
        {
            return None;
        }
        let (api, mut p) = Params::parse(body)?;
        p.drop_prose();
        match api.as_str() {
            "ChangeZone" => {
                p.claim_label("ChangeTypeDesc", "ChangeType");
                if p.take("TargetingPlayer").as_deref() != Some("TriggeredPlayer")
                    || p.take("ValidTgts").as_deref()
                        != Some("Player.OpponentToActive+withMoreLandsThanActive")
                    || p.take("DefinedPlayer").as_deref() != Some("TriggeredPlayer")
                    || !matches!(p.take("Chooser").as_deref(), None | Some("TriggeredPlayer"))
                    || p.take("Origin").as_deref() != Some("Library")
                    || p.take("Destination").as_deref() != Some("Battlefield")
                    || p.take("ChangeType").as_deref() != Some("Land.Basic")
                    || p.take("Optional").as_deref() != Some("True")
                    || !matches!(
                        p.take("ShuffleNonMandatory").as_deref(),
                        None | Some("True")
                    )
                    || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
                {
                    return None;
                }
                let tapped = match p.take("Tapped").as_deref() {
                    None | Some("False") => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                if !p.exhausted() {
                    return None;
                }
                let eff = if tapped {
                    "Effect::OptionalBasicLandSearchFor { player: PlayerRel::EventPlayer }"
                } else {
                    "Effect::SearchLibraryOf { library: PlayerRel::EventPlayer, \
                     owner_searches: true, filter: &Filter::BASIC_LAND, mana_value: None, \
                     finds: &[Find::BATTLEFIELD], optional: true }"
                };
                self.body.abilities.push(format!(
                    "triggered!({trigger}, &[{eff}]{zone}{once_per_turn}, \
                     targets = Some(TargetReq::one(\
                     TargetSpec::OpponentWithMoreThanActivePlayer(&Filter::LAND))\
                     .chosen_by_event_player()){condition})"
                ));
                Some(())
            }
            "Pump" => {
                if p.take("TargetingPlayer").as_deref() != Some("TriggeredPlayer")
                    || p.take("ValidTgts").as_deref()
                        != Some("Player.OpponentToActive+withMoreCreaturesThanActive")
                    || !matches!(p.take("IsCurse").as_deref(), None | Some("True"))
                {
                    return None;
                }
                let sub_name = p.take("SubAbility")?;
                if !p.exhausted() {
                    return None;
                }
                let (d_api, mut dp) = self
                    .svars
                    .get(sub_name.trim())
                    .and_then(|s| Params::parse(s))?;
                dp.drop_prose();
                dp.claim_label("ValidDescription", "Valid");
                if d_api != "DigUntil"
                    || dp.take("Defined").as_deref() != Some("TriggeredPlayer")
                    || dp.take("Valid").as_deref() != Some("Creature")
                    || dp.take("FoundDestination").as_deref() != Some("Battlefield")
                    || dp.take("RevealedDestination").as_deref() != Some("Graveyard")
                    || dp.take("Optional").as_deref() != Some("True")
                    || !matches!(dp.take("DigNum").as_deref(), None | Some("1"))
                    || !dp.exhausted()
                {
                    return None;
                }
                let inner = "Effect::RevealUntilThen { \
                    library: PlayerRel::EventPlayer, \
                    filter: &Filter::CREATURE, \
                    count: Amount::Fixed(1), \
                    max_revealed: None, \
                    exile_while_revealing: false, \
                    found: RevealUntilFound::Battlefield { tapped: false, under_your_control: false }, \
                    rest: RevealUntilRest::Graveyard, \
                    then: &[] }";
                self.body.abilities.push(format!(
                    "triggered!({trigger}, &[Effect::MayDoFor {{ \
                     player: PlayerRel::EventPlayer, effects: &[{inner}] }}]{zone}{once_per_turn}, \
                     targets = Some(TargetReq::one(\
                     TargetSpec::OpponentWithMoreThanActivePlayer(&Filter::CREATURE))\
                     .chosen_by_event_player()){condition})"
                ));
                Some(())
            }
            _ => None,
        }
    }
}
