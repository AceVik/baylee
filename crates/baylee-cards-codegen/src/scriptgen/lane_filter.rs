//! Wordings of filters, targets and conditions the card language already
//! says and no older reader knew: each function answers `None` for a
//! wording that is not its own, so the reader that called it goes on.

use super::atoms::{Bound, count_bound};
use super::{Params, Tx};

/// The atoms of one valid-string, alternative by alternative.
fn alternatives(valid: &str) -> Vec<Vec<&str>> {
    valid
        .split(',')
        .map(|alt| {
            alt.split(['.', '+'])
                .map(str::trim)
                .filter(|atom| !atom.is_empty())
                .collect()
        })
        .collect()
}

/// Whether an atom says whose a permanent or a card is.
fn says_whose(atom: &str) -> bool {
    atom.contains("Ctrl") || atom.contains("Own") || atom.contains("ControlledBy")
}

impl Tx<'_> {
    /// A presence clause in the words the older readers know.
    ///
    /// - "in your graveyard" written as a card you *control*: a card there
    ///   has no controller (CR 109.4), so the script means its owner.
    /// - "that player has … cards in hand" on a trigger of a step: the
    ///   player whose step it is (CR 500.1).
    pub(super) fn lane_filter_respell_present(&self, p: &Params, valid: &str) -> Option<String> {
        if p.has("PresentPlayer") || p.has("PresentDefined") {
            return None;
        }
        match p.peek("PresentZone") {
            Some("Graveyard") => alternatives(valid)
                .iter()
                .all(|alt| {
                    alt.contains(&"YouCtrl")
                        && alt.iter().filter(|atom| says_whose(atom)).count() == 1
                })
                .then(|| valid.replace("YouCtrl", "YouOwn")),
            Some("Hand")
                if valid.trim() == "Card.ControlledBy TriggeredPlayer"
                    && self.trigger_mode.as_deref() == Some("Phase")
                    && !self.in_delayed =>
            {
                Some("Card.ActivePlayerCtrl".to_string())
            }
            _ => None,
        }
    }

    /// A presence clause no older reader has a condition for. The outer
    /// `None` leaves `p` as it was; the inner one is a refusal.
    pub(super) fn lane_filter_present(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<Option<String>> {
        if p.has("PresentPlayer") || p.has("PresentDefined") {
            return None;
        }
        let compare = p
            .peek("PresentCompare")
            .map_or_else(|| "GE1".to_string(), str::to_string);
        let read = match p.peek("PresentZone") {
            Some("Exile") => self.lane_filter_opponents_exile(valid, &compare),
            None | Some("Battlefield") => self
                .lane_filter_renowned(valid, &compare)
                .or_else(|| self.lane_filter_compared_with_opponent(valid, &compare))
                .or_else(|| self.lane_filter_relative_count(valid, &compare))
                .or_else(|| self.lane_filter_exact_count(valid, &compare)),
            Some(_) => None,
        }?;
        p.take("PresentZone");
        p.take("PresentCompare");
        Some(read)
    }

    /// "As long as an opponent owns a card in exile".
    fn lane_filter_opponents_exile(
        &mut self,
        valid: &str,
        compare: &str,
    ) -> Option<Option<String>> {
        let whose_is_opponents = alternatives(valid).iter().all(|alt| {
            alt.iter()
                .filter(|atom| says_whose(atom))
                .eq(std::iter::once(&"OppOwn"))
        });
        // Two cards of two opponents are not "an opponent owns two cards":
        // one card and none are the counts that say nothing about it.
        let negated = match compare {
            "GE1" => false,
            "EQ0" => true,
            _ => return None,
        };
        if !whose_is_opponents || valid.contains("Exiled") || valid.contains("Remembered") {
            return None;
        }
        let Some(expr) = self.filter_expr_in_zone(valid, true) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        let one = format!(
            "Condition::AmountAtLeast(Amount::CountOf {{ filter: &{name}, zone: ZoneSel::ExileAll }}, 1)"
        );
        Some(Some(if negated {
            format!("Condition::Not(&{one})")
        } else {
            one
        }))
    }

    /// "If it's renowned" (CR 702.112b).
    fn lane_filter_renowned(&self, valid: &str, compare: &str) -> Option<Option<String>> {
        let _ = self;
        let positive = match valid.trim() {
            "Card.Self+IsRenowned" | "Creature.Self+IsRenowned" => true,
            "Card.Self+!IsRenowned" | "Creature.Self+!IsRenowned" => false,
            _ => return None,
        };
        let positive = match compare {
            "GE1" | "EQ1" => positive,
            "EQ0" => !positive,
            _ => return None,
        };
        Some(Some(
            if positive {
                "Condition::IsRenowned"
            } else {
                "Condition::Not(&Condition::IsRenowned)"
            }
            .to_string(),
        ))
    }

    /// "If an opponent controls more … than you", written as one side's
    /// count against the other's. The script adds up all opponents, the card
    /// asks each of them, so the printed words are the ones that decide.
    fn lane_filter_compared_with_opponent(
        &mut self,
        valid: &str,
        compare: &str,
    ) -> Option<Option<String>> {
        let (this_side, other_side) = match compare.get(..2)? {
            "GT" => ("OppCtrl", "YouCtrl"),
            "LT" => ("YouCtrl", "OppCtrl"),
            _ => return None,
        };
        let counted = self
            .svars
            .get(compare.get(2..)?)?
            .trim()
            .strip_prefix("Count$Valid ")?
            .trim()
            .to_string();
        let neutral = |valid: &str, side: &str| -> Option<String> {
            let (base, rest) = valid.trim().split_once('.')?;
            let atoms: Vec<&str> = rest.split('+').map(str::trim).collect();
            let kept: Vec<&str> = atoms.iter().copied().filter(|a| *a != side).collect();
            if kept.len() + 1 != atoms.len() || kept.iter().any(|a| says_whose(a)) {
                return None;
            }
            Some(if kept.is_empty() {
                base.to_string()
            } else {
                format!("{base}.{}", kept.join("+"))
            })
        };
        let ours = neutral(valid, this_side)?;
        if neutral(&counted, other_side)? != ours
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains("if an opponent controls more ")
        {
            return None;
        }
        let Some(expr) = self.filter_expr(&ours) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        Some(Some(format!("Condition::OpponentControlsMore(&{name})")))
    }

    /// A count of permanents that names this card ("another", "attached to
    /// it") or a side of the table that is not simply yours. The whole
    /// battlefield is walked with this card as the source, so every atom
    /// keeps what it is relative to.
    fn lane_filter_relative_count(&mut self, valid: &str, compare: &str) -> Option<Option<String>> {
        let alts = alternatives(valid);
        let every = |atom: &str| alts.iter().all(|alt| alt.contains(&atom));
        let any = |atoms: &[&str]| alts.iter().flatten().any(|atom| atoms.contains(atom));
        // `StrictlyOther` is older readings' word for "another"; three scripts
        // that no card is built from read it here today, and stay as they are.
        if any(&[
            "Self",
            "StrictlySelf",
            "StrictlyOther",
            "EnchantedBy",
            "EquippedBy",
            "AttachedBy",
        ]) {
            return None;
        }
        let whose: Vec<&str> = alts
            .iter()
            .flatten()
            .copied()
            .filter(|atom| says_whose(atom))
            .collect();
        let bound = count_bound(compare);
        let known = if whose.is_empty() || every("YouCtrl") && whose.len() == alts.len() {
            any(&["Other", "Attached"])
        } else if whose.len() != alts.len() {
            false
        } else if every("DefenderCtrl") {
            self.trigger_about_self_attacking && self.trigger_mode.as_deref() == Some("Attacks")
        } else if every("OppCtrl") {
            // "An opponent controls a …": two permanents of two opponents
            // are not "an opponent controls two".
            matches!(bound, Some(Bound::AtLeast(1) | Bound::AtMost(0)))
        } else {
            every("YourTeamCtrl")
        };
        if !known {
            return None;
        }
        let bound = bound?;
        let Some(expr) = self.filter_expr(valid) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        Some(Some(match bound {
            Bound::AtLeast(n) => format!("Condition::BattlefieldCount(&{name}, {n})"),
            Bound::AtMost(n) => format!("Condition::BattlefieldCountAtMost(&{name}, {n})"),
        }))
    }

    /// "Exactly thirteen permanents": at least and at most that many.
    fn lane_filter_exact_count(&mut self, valid: &str, compare: &str) -> Option<Option<String>> {
        let n: u8 = compare.strip_prefix("EQ")?.parse().ok()?;
        let alts = alternatives(valid);
        let yours = alts.iter().all(|alt| alt.contains(&"YouCtrl"));
        let whose = alts.iter().flatten().filter(|a| says_whose(a)).count();
        let relative = alts.iter().flatten().any(|atom| {
            matches!(
                *atom,
                "Self" | "Other" | "EnchantedBy" | "EquippedBy" | "AttachedBy" | "Attached"
            )
        });
        if n < 2 || relative || whose != if yours { alts.len() } else { 0 } {
            return None;
        }
        let Some(expr) = self.filter_expr(valid) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        let count = if yours { "Control" } else { "Battlefield" };
        Some(Some(format!(
            "Condition::All(&[Condition::{count}Count(&{name}, {n}), Condition::{count}CountAtMost(&{name}, {n})])"
        )))
    }

    /// The alternative cost a card was cast for, as the condition that asks
    /// whether it was paid (CR 118.9, 702.76a, 702.117a, 702.137a, 702.190a).
    fn lane_filter_paid_cost(&self, atom: &str) -> Option<&'static str> {
        let (keyword, cond) = match atom {
            "prowled" => ("prowl", "Condition::AltCostPaid"),
            "surged" => ("surge", "Condition::AltCostPaid"),
            "spectacle" => ("spectacle", "Condition::AltCostPaid"),
            "sneaked" => ("sneak", "Condition::WasSneaked"),
            _ => return None,
        };
        self.oracle
            .to_ascii_lowercase()
            .contains(&format!("{keyword} cost was paid"))
            .then_some(cond)
    }

    /// "When this enters, if its prowl cost was paid": the condition, with
    /// the trigger left as one about this card entering. From the stack or
    /// from anywhere is the same event here, because a card that entered
    /// from anywhere else had no cost paid.
    pub(super) fn lane_filter_self_enters_paid(&self, p: &mut Params) -> Option<&'static str> {
        if p.peek("Destination") != Some("Battlefield")
            || !matches!(p.peek("Origin"), Some("Any" | "Stack"))
        {
            return None;
        }
        let cond = self.lane_filter_paid_cost(p.peek("ValidCard")?.strip_prefix("Card.Self+")?)?;
        p.take("Origin");
        p.entries.push(("Origin".to_string(), "Any".to_string()));
        Some(cond)
    }

    /// "If this spell's prowl cost was paid" on one step of an effect.
    pub(super) fn lane_filter_paid_condition(&mut self, p: &mut Params) -> Option<String> {
        let about_this = match p.peek("ConditionDefined") {
            None | Some("Self") => true,
            Some("TriggeredCard") => {
                self.trigger_is_self && self.trigger_mode.as_deref() == Some("ChangesZone")
            }
            Some(_) => false,
        };
        if !about_this || p.has("PresentPlayer") || p.has("PresentZone") {
            return None;
        }
        let atoms = p.peek("ConditionPresent")?.strip_prefix("Card.")?;
        let (paid, this_turn) = match atoms.strip_prefix("ThisTurnEntered+") {
            Some(rest) => (self.lane_filter_paid_cost(rest)?, true),
            None => (self.lane_filter_paid_cost(atoms)?, false),
        };
        let positive = match p.peek("PresentCompare") {
            None | Some("GE1" | "EQ1") => true,
            Some("EQ0") => false,
            Some(_) => return None,
        };
        p.take("ConditionDefined");
        p.take("ConditionPresent");
        p.take("PresentCompare");
        let paid = if this_turn {
            let entered = self.body.filter_static("CHECK", "Filter::EnteredThisTurn");
            format!("Condition::All(&[Condition::SourceMatches(&{entered}), {paid}])")
        } else {
            paid.to_string()
        };
        Some(if positive {
            paid
        } else {
            format!("Condition::Not(&{paid})")
        })
    }

    /// "Copy target instant or sorcery spell" with no `TargetType$`: only a
    /// spell can be an instant or a sorcery on the stack.
    pub(super) fn lane_filter_copied_spell(&mut self, valid: &str) -> Option<String> {
        let all_spells = alternatives(valid).iter().all(|alt| {
            matches!(alt.first(), Some(&("Instant" | "Sorcery")))
                && alt[1..]
                    .iter()
                    .all(|atom| matches!(*atom, "YouCtrl" | "OppCtrl"))
        });
        if !all_spells {
            return None;
        }
        self.target_spec(valid, "Counter")
    }
}
