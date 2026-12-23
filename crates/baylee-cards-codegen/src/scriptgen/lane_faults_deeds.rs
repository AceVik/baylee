//! `R:` lines that have a deed done another way: `Modifier::DoesInstead`,
//! and the turns and upkeeps that do not begin.

use super::{Params, Tx};

/// Whose deed a line is about; `None` is everybody's.
fn whose(who: Option<&str>) -> Option<&'static str> {
    Some(match who {
        None | Some("Player") => "PlayerRel::EachPlayer",
        Some("You") => "PlayerRel::You",
        Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
        Some("Player.EnchantedBy") => "PlayerRel::EnchantedPlayer",
        _ => return None,
    })
}

impl Tx<'_> {
    /// A deed done another way as a static ability, with what it holds under.
    pub(super) fn lane_faults_does_instead(&mut self, event: &str, mut p: Params) -> Option<()> {
        let modifier = self.lane_faults_deed_instead(event, &mut p)?;
        let held = [
            ("PlayerTurn", "Condition::YourTurn"),
            ("Monarch", "Condition::IsMonarch(PlayerRel::You)"),
        ]
        .into_iter()
        .find(|(key, _)| p.peek(key) == Some("True"));
        let mut cond = String::new();
        if let Some((key, held)) = held {
            p.take(key);
            cond = format!(", condition = Some({held})");
        }
        let more = self.static_conditions(&mut p, "a deed done instead with `CheckSVar`")?;
        if cond.is_empty() {
            cond = more;
        } else if !more.is_empty() {
            return None;
        }
        let filter = if event == "Explore" {
            "Filter::YOUR_CREATURE"
        } else {
            "Filter::Any"
        };
        p.exhausted()
            .then(|| self.push_static_with_cond(filter, &modifier, &cond))
    }

    /// The modifier of one such line, or `None` where it is another sentence.
    /// The conditions it holds under are left in `p`.
    fn lane_faults_deed_instead(&self, event: &str, p: &mut Params) -> Option<String> {
        let deed = |deed: &str| Some(format!("Modifier::DoesInstead(DeedInstead::{deed})"));
        let who = p.take("ValidPlayer");
        match event {
            "BeginTurn" | "BeginPhase" => {
                let (key, value, modifier) = if event == "BeginTurn" {
                    ("ExtraTurn", "True", "SkipExtraTurns")
                } else {
                    ("Phase", "Upkeep", "SkipUpkeepStep")
                };
                if p.take(key).as_deref() != Some(value)
                    || p.take("Skip").as_deref() != Some("True")
                {
                    return None;
                }
                let who = whose(who.as_deref())?;
                Some(format!("Modifier::{modifier} {{ who: {who} }}"))
            }
            "LifeReduced" if p.take("IsDamage").is_some() => {
                let who = whose(who.as_deref())?;
                (p.take("Layer").as_deref() == Some("CantHappen"))
                    .then(|| deed(&format!("DamageCostsNoLife {{ who: {who} }}")))?
            }
            "LifeReduced" => {
                let who = whose(who.as_deref())?;
                (self.lane_faults_number_becomes(p, "Amount")?.as_str() == "Twice")
                    .then(|| deed(&format!("LoseTwiceTheLife {{ who: {who} }}")))?
            }
            "Explore" => {
                let (api, mut body) = self.lane_faults_step(&p.take("ReplaceWith")?)?;
                (p.take("ValidExplorer").as_deref() == Some("Creature.YouCtrl")
                    && api == "Explore"
                    && body.take("Defined").as_deref() == Some("ReplacedCard")
                    && body.take("Num").as_deref() == Some("2")
                    && body.exhausted())
                .then(|| deed("ExploreTwice"))?
            }
            _ if who.as_deref() != Some("You") => None,
            "Proliferate" => (self.lane_faults_number_becomes(p, "Num")?.as_str() == "Twice")
                .then(|| deed("ProliferateTwice"))?,
            "CopySpell" => (p.take("ValidSpell").as_deref() == Some("Spell")
                && self.lane_faults_number_becomes(p, "Amount")?.as_str() == "Plus.1"
                && self
                    .oracle
                    .contains("choose new targets for the additional copy"))
            .then(|| deed("CopySpellOnceMore"))?,
            "Scry" => {
                if let Some(more) = self.lane_faults_number_becomes(&mut p.clone(), "Num") {
                    p.take("ReplaceWith");
                    let more = more.strip_prefix("Plus.")?.parse::<u8>().ok()?;
                    return deed(&format!("ScryMore({more})"));
                }
                let (api, mut body) = self.lane_faults_step(&p.take("ReplaceWith")?)?;
                let drawn = self.svars.get(body.take("NumCards")?.trim())?;
                (api == "Draw"
                    && drawn.trim() == "ReplaceCount$Num"
                    && matches!(body.take("Defined").as_deref(), None | Some("You"))
                    && body.exhausted())
                .then(|| deed("DrawInsteadOfScry"))?
            }
            _ => None,
        }
    }

    /// What `ReplaceWith$` makes of the event's number `name`: `Twice`,
    /// `Plus.1`.
    fn lane_faults_number_becomes(&self, p: &mut Params, name: &str) -> Option<String> {
        let (api, mut body) = self.lane_faults_step(&p.take("ReplaceWith")?)?;
        if api != "ReplaceEffect" || body.take("VarName").as_deref() != Some(name) {
            return None;
        }
        let value = body.take("VarValue")?;
        let value = self.svars.get(value.trim()).cloned().unwrap_or(value);
        let becomes = value
            .trim()
            .strip_prefix("ReplaceCount$")?
            .strip_prefix(name)?
            .strip_prefix('/')?
            .to_string();
        body.exhausted().then_some(becomes)
    }
}
