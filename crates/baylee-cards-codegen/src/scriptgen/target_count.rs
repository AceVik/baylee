//! `TargetMin$` and `TargetMax$` that name a count: "up to X target
//! creatures, where X is …", "if the gift was promised, instead two target
//! cards" (`TargetReq::counted`).
//!
//! The engine reads such a number while the targets are being chosen, before
//! any cost is paid (CR 601.2c). An amount that has no answer until the
//! resolution, or until something is sacrificed, would read 0 there, so it
//! is refused here by name; the constructor refuses it once more when the
//! card compiles.

use super::{Params, Tx};

/// Marks a chain's constraint as the two bounds of a counted requirement.
/// The text after it is the pair of arguments, each an `&Amount`.
const COUNTED: &str = "counted: ";

/// What a reader of a chain may take a counted requirement for.
#[derive(Clone, Copy)]
pub(super) struct CountPolicy {
    /// Every target the line names is acted on.
    pub(super) many: bool,
    /// The line works with one target or none.
    pub(super) up_to_one: bool,
}

/// One bound: the `Amount` it reads as, and the most it can come to, where
/// `u8::MAX` is "not limited".
struct Bound {
    amount: String,
    most: u8,
}

/// The names behind each `<path>::` a bound may use. All of them have an
/// answer while targets are chosen; the DSL holds the same list as
/// `Amount::known_when_targets_are_chosen`.
const KNOWN: &[(&str, &[&str])] = &[
    (
        "Amount::",
        &[
            "Fixed",
            "X",
            "DoubleX",
            "EventAmount",
            "CountersOnSource",
            "TotalCountersOnSource",
            "DistinctColorsAmong",
            "OpponentsAttackedThisTurn",
            "CreaturesDiedThisTurn",
            "CountOf",
            "ControlledCount",
            "Devotion",
            "Players",
            "HandSize",
            "LifeGainedThisTurn",
            "Times",
            "Half",
            "Plus",
            "Sum",
            "IfCondition",
        ],
    ),
    (
        "Condition::",
        &[
            "GiftWasPromised",
            "Bargained",
            "YourTurn",
            "DuringStep",
            "Not",
            "All",
            "Any",
        ],
    ),
    (
        "PlayerRel::",
        &[
            "You",
            "Opponent",
            "EachOpponent",
            "EachPlayer",
            "EachOtherPlayer",
        ],
    ),
    (
        "ZoneSel::",
        &[
            "Battlefield",
            "LibraryYou",
            "GraveyardYou",
            "GraveyardOpponents",
            "GraveyardAll",
            "HandYou",
            "ExileAll",
            "GraveyardOf",
            "HandOf",
            "LibraryOf",
        ],
    ),
];

fn known_when_targets_are_chosen(expr: &str) -> bool {
    KNOWN.iter().all(|(path, names)| {
        expr.match_indices(path).all(|(at, _)| {
            let rest = &expr[at + path.len()..];
            let end = rest
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            names.contains(&&rest[..end])
        })
    })
}

/// Whether the total of a divided damage may be `expr`: the reader's half of
/// `Amount::known_when_damage_is_divided`. What the source last was is known
/// then, and an event has no amount for it.
pub(super) fn known_when_damage_is_divided(expr: &str) -> bool {
    matches!(expr, "Amount::SourcePower" | "Amount::SourceToughness")
        || expr.starts_with("Amount::GreatestPowerAmong(")
        || (known_when_targets_are_chosen(expr) && !expr.contains("Amount::EventAmount"))
}

fn reads_x(expr: &str) -> bool {
    expr.contains("Amount::DoubleX")
        || expr
            .match_indices("Amount::X")
            .any(|(at, path)| !expr[at + path.len()..].starts_with(char::is_alphanumeric))
}

/// `TargetReq::…` for `spec` when `constraint` holds counted bounds.
pub(super) fn counted_req(spec: &str, constraint: Option<&str>) -> Option<String> {
    let bounds = constraint?.strip_prefix(COUNTED)?;
    let (min, max) = bounds.split_once("; ")?;
    Some(if min == "&Amount::Fixed(0)" {
        format!("TargetReq::up_to_amount({spec}, {max})")
    } else if min == max {
        format!("TargetReq::exactly_amount({spec}, {max})")
    } else {
        format!("TargetReq::counted({spec}, {min}, {max})")
    })
}

impl Tx<'_> {
    /// What the ordinary readers left of `TargetMin$`/`TargetMax$`, as a
    /// counted requirement: the widest maximum, for `target_up_to`, and the
    /// bounds, for `target_constraint`. The two keys are claimed with it.
    ///
    /// `None` leaves them unclaimed, and the line is refused for them.
    pub(super) fn counted_target_bounds(
        &mut self,
        p: &mut Params,
        spec: &str,
        policy: CountPolicy,
    ) -> Option<(u8, &'static str)> {
        if !(p.has("TargetMin") || p.has("TargetMax"))
            || !policy.up_to_one
            || p.has("DividedAsYouChoose")
            // Damage to the target and to each creature at once: the engine
            // pairs those only without a target.
            || p.has("DamageMap")
        {
            return None;
        }
        let min = p.peek("TargetMin").unwrap_or("1").to_string();
        let max = p.peek("TargetMax").unwrap_or("1").to_string();
        // Two plain numbers are not a count: a range the ordinary readers
        // refused stays refused.
        if [&min, &max]
            .iter()
            .all(|raw| raw.trim().parse::<u32>().is_ok())
        {
            return None;
        }
        let many =
            policy.many && !matches!(spec, "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent");
        let unclaimed = self.unclaimed.borrow().clone();
        let statics = self.body.statics.len();
        let bounds = self
            .target_bound(&min)
            .and_then(|min| Some((min, self.target_bound(&max)?)))
            .filter(|(_, max)| many || max.most <= 1);
        let Some((min, max)) = bounds else {
            *self.unclaimed.borrow_mut() = unclaimed;
            self.body.statics.truncate(statics);
            return None;
        };
        p.take("TargetMin");
        p.take("TargetMax");
        // A chain carries its constraint as static text and compares it by
        // value. A few dozen of these are made in a run of the reader.
        let text = format!("{COUNTED}&{}; &{}", min.amount, max.amount);
        Some((max.most.max(1), Box::leak(text.into_boxed_str())))
    }

    fn target_bound(&mut self, raw: &str) -> Option<Bound> {
        let raw = raw.trim();
        if let Ok(n) = raw.parse::<u8>() {
            return (n < u8::MAX).then(|| Bound {
                amount: format!("Amount::Fixed({n})"),
                most: n,
            });
        }
        let def = self.svars.get(raw)?.trim().to_string();
        if let Some(done) = def.strip_prefix("TriggerRemembered$Valid ") {
            // "When you discard one or more nonland cards this way, … up to
            // that many": the trigger carries the number.
            return (self.reflexive_counts_this_way.as_deref() == Some(done.trim())).then(|| {
                Bound {
                    amount: "Amount::EventAmount".to_string(),
                    most: u8::MAX,
                }
            });
        }
        if def == "TriggerRemembered$Amount"
            && self.reflexive_counts_this_way.as_deref() == Some("Card")
        {
            // "You may discard any number of cards. When you do, up to that
            // many": every card counts.
            return Some(Bound {
                amount: "Amount::EventAmount".to_string(),
                most: u8::MAX,
            });
        }
        for (head, condition) in [
            ("Count$PromisedGift.", "Condition::GiftWasPromised"),
            ("Count$Bargained.", "Condition::Bargained"),
            // "If you cast this spell during your main phase": it is being
            // cast by whoever chooses its targets, so only the turn is asked.
            (
                "Count$IfCastInOwnMainPhase.",
                "Condition::All(&[Condition::YourTurn, Condition::Any(&[\
                 Condition::DuringStep(StepKind::FirstMain), \
                 Condition::DuringStep(StepKind::PostcombatMain)])])",
            ),
        ] {
            let Some(arms) = def.strip_prefix(head) else {
                continue;
            };
            if !self.on_a_spell {
                return None;
            }
            let (then, otherwise) = arms.split_once('.')?;
            let (then, otherwise) = (then.parse::<u8>().ok()?, otherwise.parse::<u8>().ok()?);
            return Some(Bound {
                amount: format!(
                    "Amount::IfCondition {{ condition: &{condition}, \
                     then: &Amount::Fixed({then}), otherwise: &Amount::Fixed({otherwise}) }}"
                ),
                most: then.max(otherwise),
            });
        }
        let amount = match self.lane_group_as_cast(&def) {
            Some(counted) => self.amount_or_count_ext(&counted)?,
            None => self.amount_or_count_ext(raw)?,
        };
        // Only an enters trigger has an X when its targets are chosen; every
        // other trigger, a delayed or a reflexive one of a spell with an X
        // among them, would count 0.
        if reads_x(&amount)
            && (self.in_delayed || (self.trigger_mode.is_some() && !self.is_etb_self_trigger))
        {
            return None;
        }
        (known_when_targets_are_chosen(&amount)
            && !super::several_players::filter_asks_them(&self.body.statics, &amount))
        .then_some(Bound {
            amount,
            most: u8::MAX,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::known_when_targets_are_chosen as known;

    #[test]
    fn a_bound_uses_only_amounts_that_are_known_in_time() {
        for yes in [
            "Amount::Fixed(3)",
            "Amount::Times { base: &Amount::X, factor: 2 }",
            "Amount::CountersOnSource(CounterKind::Verse)",
            "Amount::Players(PlayerRel::EachOpponent)",
            "Amount::CountOf { filter: &COUNT, zone: ZoneSel::GraveyardYou }",
        ] {
            assert!(known(yes), "{yes}");
        }
        for no in [
            "Amount::SourcePower",
            "Amount::SacrificedPower",
            "Amount::Plus { base: &Amount::ThisWay(ThisWay::Destroyed), offset: 1 }",
            "Amount::HandSize(PlayerRel::Chosen)",
            "Amount::CountOf { filter: &COUNT, zone: ZoneSel::LinkedExile }",
            "Amount::IfCondition { condition: &Condition::KickedWith(0), \
             then: &Amount::Fixed(2), otherwise: &Amount::Fixed(1) }",
        ] {
            assert!(!known(no), "{no}");
        }
    }
}
