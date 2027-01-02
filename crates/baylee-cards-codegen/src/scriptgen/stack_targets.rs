//! "Target activated or triggered ability, or noncreature spell": a target on
//! the stack that is one of several kinds.

use super::Tx;

const ACTIVATED: &str = "Filter::ActivatedAbilityFrom(&Filter::Any)";
const TRIGGERED: &str = "Filter::TriggeredAbilityFrom(&Filter::Any)";

impl Tx<'_> {
    /// `TargetType$ Activated,Triggered,Spell.Legendary` and its like: the
    /// spell with what is said of it, and the abilities said without more.
    pub(super) fn stack_target_of_kinds(&mut self, valid: &str, kinds: &str) -> Option<String> {
        if !matches!(valid, "Card" | "Card,Emblem" | "Emblem,Card") {
            return None;
        }
        let (mut spells, mut activated, mut triggered) = (Vec::new(), false, false);
        for kind in kinds.split(',').map(str::trim) {
            match kind {
                "Activated" => activated = true,
                "Triggered" => triggered = true,
                "Instant" | "Sorcery" => spells.push(self.filter_expr_in_zone(kind, true)?),
                _ => {
                    // Whose each kind has to be is `counter_or_stack_target`'s.
                    let said = kind
                        .strip_prefix("Spell.")
                        .filter(|said| !said.contains("Ctrl"))?;
                    spells.push(self.filter_expr_in_zone(&format!("Card.{said}"), true)?);
                }
            }
        }
        if spells.is_empty() || !(activated || triggered) {
            return None;
        }
        // An ability has neither colour nor card type, so "colorless" or
        // "noncreature" is true of one and has to leave out the kind the card
        // does not name.
        let spells = match spells.as_slice() {
            [one] => one.clone(),
            many => format!("Filter::Or(&[{}])", many.join(", ")),
        };
        let expr = match (activated, triggered) {
            (true, true) => format!("Filter::Or(&[{ACTIVATED}, {TRIGGERED}, {spells}])"),
            (false, true) => format!(
                "Filter::Or(&[{TRIGGERED}, Filter::And(&[{spells}, Filter::Not(&{ACTIVATED})])])"
            ),
            _ => format!(
                "Filter::Or(&[{ACTIVATED}, Filter::And(&[{spells}, Filter::Not(&{TRIGGERED})])])"
            ),
        };
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::SpellOrAbility(&{name})"))
    }

    /// "Another target player", "target player who lost life this turn": what
    /// is said of a target player beyond that (`PlayerTest`).
    pub(super) fn player_test_of(&self, valid: &str) -> Option<&'static str> {
        Some(match valid.strip_prefix("Player.")? {
            "Other" => "PlayerTest::OtherThan(PlayerRel::You)",
            "!CardOwner" => "PlayerTest::OtherThan(PlayerRel::OwnerOfSource)",
            "!EnchantedBy" => "PlayerTest::OtherThan(PlayerRel::EnchantedPlayer)",
            "!TriggeredActivator" if self.trigger_mode.as_deref() == Some("SpellCast") => {
                "PlayerTest::OtherThan(PlayerRel::EventPlayer)"
            }
            "LostLifeThisTurn" => "PlayerTest::LostLifeThisTurn",
            "wasDealtDamageThisTurnBySource" => "PlayerTest::DealtDamageBySource { combat: false }",
            "wasDealtCombatDamageThisTurnBySource" => {
                "PlayerTest::DealtDamageBySource { combat: true }"
            }
            _ => return None,
        })
    }

    /// "That targets you", alone or beside "or a permanent you control".
    pub(super) fn targets_you_or_yours(&mut self, whom: &str) -> Option<String> {
        let (you, yours): (Vec<&str>, Vec<&str>) = whom
            .split(',')
            .map(str::trim)
            .partition(|who| *who == "You");
        if you.is_empty() {
            return self.targets_you_control_filter(whom);
        }
        if yours.is_empty() {
            return Some("Filter::TargetsYou".to_string());
        }
        let yours = self.targets_you_control_filter(&yours.join(","))?;
        Some(format!("Filter::Or(&[Filter::TargetsYou, {yours}])"))
    }

    /// "Target permanent or suspended card". What is said of the permanent is
    /// asked of the card in exile too, so only what holds of every suspended
    /// card may be said: a time counter (CR 702.62b), no land, and whose it is.
    pub(super) fn permanent_or_suspended_target(&mut self, valid: &str) -> Option<String> {
        let (permanent, card) = valid.split_once(',')?;
        let words: Vec<&str> = permanent
            .trim()
            .strip_prefix("Permanent.")?
            .split('+')
            .collect();
        let card = card.trim().strip_prefix("Card.suspended")?;
        let yours = words.contains(&"YouCtrl");
        let said: Vec<&str> = words
            .iter()
            .copied()
            .filter(|word| *word != "inZoneBattlefield")
            .collect();
        if said.len() + 1 != words.len()
            || card != if yours { "+YouOwn" } else { "" }
            || !said
                .iter()
                .all(|word| matches!(*word, "counters_GE1_TIME" | "nonLand" | "YouCtrl"))
        {
            return self.deny(format!("a permanent or suspended card `{valid}`"));
        }
        if said.is_empty() {
            return Some("TargetSpec::PermanentOrSuspended(&Filter::Any)".to_string());
        }
        let filter = self.filter_expr(&format!("Card.{}", said.join("+")))?;
        let name = self.body.filter_static("TARGET", &filter);
        Some(format!("TargetSpec::PermanentOrSuspended(&{name})"))
    }
}
