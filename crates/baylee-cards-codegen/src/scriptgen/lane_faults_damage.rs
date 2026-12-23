//! Damage a group of creatures deals, damage a target deals to a group, and
//! damage dealt to a player with their creatures: each is one event, written
//! as the one instruction it is (lane "faults").

use super::lane_values::{can_be_dealt_damage, names_the_resolution};
use super::{Params, Tx};

impl Tx<'_> {
    /// `EachDamage`: "each Dragon creature you control deals damage equal to
    /// its power to target player or planeswalker", "each creature deals
    /// damage to itself equal to its power".
    pub(super) fn lane_faults_each_damage(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let dealers = match (p.take("ValidCards"), p.take("DefinedDamagers")) {
            (Some(valid), None) => valid,
            (None, Some(defined)) => match defined.strip_prefix("Valid ") {
                Some(valid) => valid.to_string(),
                None => return self.deny(format!("`EachDamage` dealt by `{defined}`")),
            },
            _ => return None,
        };
        p.take("ValidDescription");
        p.take("DamageDesc");
        let to = if p.take("EachToItself").is_some_and(|each| each == "True") {
            "TargetSpec::EventObject"
        } else {
            match (p.take("Defined").as_deref(), target) {
                (None | Some("Targeted" | "ParentTarget"), Some(target)) if single_target => target,
                (other, _) => {
                    let whom = other.unwrap_or("several targets");
                    return self.deny(format!("`EachDamage` to `{whom}`"));
                }
            }
        };
        let raw = p.take("NumDmg")?;
        let deals = if self.resolves_to_card_power(&raw) {
            format!("Effect::EventObjectDealsDamageEqualToPower {{ target: {to} }}")
        } else if let Ok(n) = raw.trim().parse::<u32>() {
            format!("Effect::EventObjectDealsDamage {{ amount: Amount::Fixed({n}), target: {to} }}")
        } else {
            return self.deny(format!("`EachDamage` of `{raw}`"));
        };
        if names_the_resolution(&dealers) {
            return self.deny(format!("`EachDamage` dealt by `{dealers}`"));
        }
        let expr = self.filter_expr(&dealers)?;
        let filter = self.body.filter_static("DAMAGERS", &expr);
        Some(vec![format!(
            "Effect::ForEachMatching {{ filter: &{filter}, effects: &[{deals}] }}"
        )])
    }

    /// `DamageAll` with a `DamageSource$` of its own: "it deals damage equal
    /// to its power to each other creature and each opponent".
    pub(super) fn lane_faults_group_damage_by(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let source = p.take("DamageSource")?;
        let targeted = matches!(source.as_str(), "ParentTarget" | "Targeted")
            && single_target
            && target.is_some_and(|t| t.starts_with("TargetSpec::Object("));
        let event = matches!(
            source.as_str(),
            "TriggeredSource" | "TriggeredSourceLKICopy"
        ) && target.is_none()
            && self.damage_trigger_binds_source;
        if !targeted && !event {
            return self.deny(format!("`DamageAll` dealt by `{source}`"));
        }
        p.take("ValidDescription");
        let raw = p.take("NumDmg")?;
        let powers = ["ParentTargeted$CardPower", "Targeted$CardPower"];
        let amount = if targeted && self.is_power_of(raw.trim(), &powers) {
            "Amount::TargetPower".to_string()
        } else {
            self.amount_or_count_ext(&raw)?
        };
        let players = match p.take("ValidPlayers").as_deref() {
            None => None,
            Some("OppNonTriggeredTarget") if event && self.damage_trigger_binds_player => {
                Some("PlayerRel::OtherOpponents")
            }
            Some("Opponent" | "Player.Opponent") => Some("PlayerRel::EachOpponent"),
            Some(who) => Some(self.player_rel(Some(who))?),
        };
        let deals = if let Some(valid) = p.take("ValidCards") {
            // The one that deals the damage is not among "each other".
            let others = valid.replace(".NotDefinedTargeted+", ".");
            let others = others.replace(".NotDefinedTargeted", "");
            // Damage passes over an artifact in silence; the sentence must not.
            if names_the_resolution(&others) || !can_be_dealt_damage(&others) {
                return self.deny(format!("`DamageAll` to `{valid}`"));
            }
            let expr = self.filter_expr(&others)?;
            let filter = self.body.filter_static("EACH", &expr);
            let players = players.map_or_else(|| "None".to_string(), |who| format!("Some({who})"));
            format!(
                "Effect::EventObjectDealsDamageEach {{ amount: {amount}, filter: &{filter}, \
                 players: {players}, exclude_event_object: {} }}",
                valid.contains("NotDefinedTargeted")
            )
        } else {
            let who = players?;
            format!(
                "Effect::EventObjectDealsDamage {{ amount: {amount}, target: TargetSpec::Player({who}) }}"
            )
        };
        Some(vec![if targeted {
            format!("Effect::ForEachTarget {{ effects: &[{deals}] }}")
        } else {
            deals
        }])
    }

    /// "Deals 10 damage to target player and each creature and planeswalker
    /// they control": the player's half stands first in the sentence.
    pub(super) fn lane_faults_player_and_theirs(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let mut rest = p.clone();
        if rest.take("ValidPlayers").as_deref() != Some("Targeted") {
            return None;
        }
        let amount = rest.peek("NumDmg")?.to_string();
        let theirs =
            self.wave30_top_targeted_player_damage_all(&mut rest, target, single_target)?;
        let amount = self.amount_or_count_ext(&amount)?;
        *p = rest;
        let player = format!(
            "Effect::DealDamage {{ amount: {amount}, target: TargetSpec::Player(PlayerRel::Chosen) }}"
        );
        Some([vec![player], theirs].concat())
    }
}
