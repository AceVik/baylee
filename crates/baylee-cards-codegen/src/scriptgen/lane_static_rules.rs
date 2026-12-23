//! Lane "statics": sentences that change one rule of the game
//! (`Modifier::Rule`, `StaticRule` in the DSL).
//!
//! One reader for all of them ([`Tx::lane_rule_static`]): the mode says which
//! rule, its own parameters say of whom, and what every static ability may carry
//! besides (zone, condition, prose) is read once at the end. A form an older
//! reader has stays there, so no card that was read changes its words.

use super::lane_static::LaneRead;
use super::{Params, Tx};

/// The players a rule is said of.
fn players_named(raw: &str) -> Option<&'static str> {
    Some(match raw {
        "You" => "PlayerRel::You",
        "Player" => "PlayerRel::EachPlayer",
        "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
        _ => return None,
    })
}

/// The player-scoped rule `rule { who, .. }` for the players in `raw`.
pub(super) fn rule_for_players(rule: &str, raw: &str, more: &str) -> Option<String> {
    let who = players_named(raw)?;
    Some(format!(
        "Modifier::Rule(StaticRule::{rule} {{ who: {who}{more} }})"
    ))
}

/// Whether the mode with these parameters is read here.
fn is_rule(mode: &str, p: &Params) -> bool {
    match mode {
        "IgnoreLegendRule" => !matches!(
            p.peek("ValidCard"),
            Some("Permanent.YouCtrl" | "Card.YouCtrl")
        ),
        "CantAttach" => matches!(p.peek("ValidCard"), Some("Card.Self" | "Card.Equipment")),
        "CanBlockIfShadow"
        | "CanBlockIfReach"
        | "ActivateAbilityAsIfHaste"
        // Lane "mixed2".
        | "IgnorePlaneswalkerZeroLoyaltyRule"
        | "CombatDamageNegatePower" => true,
        // With `ValidSA$` it is said of one card's own grant (`zone_grants`).
        "CantBeBeamedUp" => !p.has("ValidSA"),
        // Lane "mixed2".
        "TapPowerValue" => !super::lane_mixed2::is_crew_and_saddle_bonus(p),
        _ => false,
    }
}

impl Tx<'_> {
    /// A static ability that changes one rule of the game for what it names.
    pub(super) fn lane_rule_static(&mut self, mode: &str, p: &Params) -> LaneRead<()> {
        if !is_rule(mode, p) {
            return LaneRead::NotMine;
        }
        LaneRead::Mine(self.read_rule_static(mode, p.clone()))
    }

    fn read_rule_static(&mut self, mode: &str, mut p: Params) -> Option<()> {
        let refusal = format!("static ability `S: Mode$ {mode}`");
        p.drop_prose();
        if !matches!(p.take("Secondary").as_deref(), None | Some("True")) {
            return self.deny(refusal);
        }
        let zone = self.take_static_effect_zone(&mut p, mode)?;
        let Some((filter, rule)) = self.rule_and_subject(mode, &mut p) else {
            return self.deny(refusal);
        };
        let condition = self.static_conditions(&mut p, &refusal)?;
        if !p.exhausted() {
            return self.deny(refusal);
        }
        self.body.abilities.push(Self::format_static_expr(
            &filter,
            &format!("Modifier::Rule(StaticRule::{rule})"),
            zone,
            &condition,
        ));
        Some(())
    }

    /// Whom the ability is about, as its filter, and the rule it changes.
    fn rule_and_subject(&mut self, mode: &str, p: &mut Params) -> Option<(String, String)> {
        Some(match mode {
            // "The legend rule doesn't apply", of everything when it names nothing.
            "IgnoreLegendRule" => (
                match p.take("ValidCard") {
                    Some(valid) => self.filter_expr(&valid)?,
                    None => "Filter::Any".to_string(),
                },
                "NoLegendRule".to_string(),
            ),
            // Both wordings, "as though it had shadow" and "as though they
            // didn't have shadow": what a blocker with shadow of its own loses
            // by the second is another line of the same card.
            "CanBlockIfShadow" => {
                if p.take("ValidAttacker").as_deref() != Some("Creature.withShadow") {
                    return None;
                }
                let blocker = p.take("ValidBlocker")?;
                (
                    self.filter_expr(&blocker)?,
                    "BlocksDespiteShadow".to_string(),
                )
            }
            "CanBlockIfReach" => {
                let attackers = p.take("ValidAttacker")?;
                let blocker = p.take("ValidBlocker")?;
                (
                    self.filter_expr(&blocker)?,
                    self.rule_with_filter("BlocksAsThoughWithReach", &attackers)?,
                )
            }
            // "Can be attached only to a legendary creature" is said about the
            // creatures it can't be attached to; "can't be equipped" about
            // every Equipment.
            "CantAttach" => {
                let attachments = p.take("ValidCard")?;
                let hosts = p.take("Target")?;
                (
                    self.filter_expr(&attachments)?,
                    self.rule_with_filter("CantBeAttachedTo", &hosts)?,
                )
            }
            "CantBeBeamedUp" => (
                self.filter_expr(&p.take("ValidCard")?)?,
                "CantBeBeamedUp".to_string(),
            ),
            "ActivateAbilityAsIfHaste" => {
                let valid = p.take("ValidCard")?;
                // The zone is the static's own: a permanent's abilities.
                let valid = valid.replace("+inZoneBattlefield", "");
                (
                    self.filter_expr(&valid)?,
                    "ActivatesAsThoughWithHaste".to_string(),
                )
            }
            // Lane "mixed2".
            "IgnorePlaneswalkerZeroLoyaltyRule" | "CombatDamageNegatePower" | "TapPowerValue" => {
                self.lane_mixed2_rule_and_subject(mode, p)?
            }
            _ => return None,
        })
    }

    fn rule_with_filter(&mut self, rule: &str, valid: &str) -> Option<String> {
        let expr = self.filter_expr(valid)?;
        let name = self.body.filter_static("RULE", &expr);
        Some(format!("{rule}(&{name})"))
    }
}
