//! Which parameter of a line is at fault, where the reader did not say.
//!
//! A silent refusal is located by the parameter looked at last, and that one
//! need not be the one in the way. So the script is read again without one
//! parameter, or with a plain value in its place: the change that lets the
//! line be read names what was not.

use super::super::trace;
use super::super::walk::{Unit, Walk};
use super::super::{CardScript, PROSE_KEYS, Params, SubtypeCatalogs, TokenLookup, Tx};
use super::{Blocker, Evidence, Failure, SVars, linked, names_only_the_effect, read_all, shorten};
use std::collections::BTreeSet;

/// Reasons a reader gives that name no parameter. Two cards with one of
/// them may lack different things, so the parameter is looked for.
const LEAVES_OPEN: &[&str] = &[
    "no reason recorded",
    "`ChangeZone` with neither a target nor `Defined$`",
    "a computed P/T",
    "unsupported copy-on-entry modification",
    "unsupported independent target in one chain",
    "an entry-history activation clause beside another clause",
    "with announced or remembered amount",
    "with unsupported repeat domain",
    "post-condition on multi-step pass",
    "this rule cannot read",
];

/// Whether a reason a reader gave names neither the parameter nor the value
/// it stopped at.
#[must_use]
pub fn leaves_the_parameter_open(why: &str) -> bool {
    names_only_the_effect(why) || LEAVES_OPEN.iter().any(|open| why.ends_with(open))
}

/// Whether a blocker's cause leaves out which parameter is in the way.
pub(super) fn leaves_open(blocker: &Blocker) -> bool {
    blocker.evidence != Evidence::Named || leaves_the_parameter_open(&blocker.cause)
}

/// What a cause says before it comes to the parameter, if it says anything.
fn reason(cause: &str) -> Option<String> {
    let place = "` refused a";
    if names_only_the_effect(cause) || cause == "no reason recorded" {
        return None;
    }
    match cause.split_once(": `") {
        Some((head, rest)) if rest.contains(place) => Some(head.to_string()),
        _ if cause.contains(place) || cause.starts_with("condition `") => None,
        _ => Some(cause.to_string()),
    }
}

/// Parameters that say one thing together: without the first the others are
/// left over, and a line is refused for those.
const TOGETHER: &[&[&str]] = &[
    &["ConditionCheckSVar", "ConditionSVarCompare"],
    &["CheckSVar", "SVarCompare"],
    &["CheckSecondSVar", "SecondSVarCompare"],
    &[
        "ConditionPresent",
        "ConditionCompare",
        "ConditionDefined",
        "ConditionZone",
    ],
    &[
        "ConditionDefined",
        "ConditionPresent",
        "ConditionCompare",
        "ConditionZone",
    ],
    &[
        "IsPresent",
        "PresentCompare",
        "PresentZone",
        "PresentDefined",
        "PresentPlayer",
    ],
    &[
        "UnlessCost",
        "UnlessPayer",
        "UnlessSwitched",
        "UnlessResolveSubs",
    ],
    &["WithCountersType", "WithCountersAmount"],
    &["Optional", "OptionalDecider", "OptionalPrompt"],
    &["OptionalDecider", "OptionalPrompt"],
    &["TargetMin", "TargetMax"],
    &["TargetMax", "TargetMin"],
    &["ValidTgts", "TargetMin", "TargetMax", "TgtZone"],
];

/// The parameters that name another ability. Without one of them everything
/// below it is gone too, so they are tried last.
const LINKS: &[&str] = &["SubAbility", "Execute", "RepeatSubAbility"];

/// Plain values that the rules for a parameter of this name read.
fn plain_values(key: &str) -> &'static [&'static str] {
    match key {
        "Destination" => &["Hand", "Exile", "Battlefield", "Graveyard"],
        "Origin" => &["Battlefield", "Graveyard", "Library", "Hand"],
        "Execute" | "SubAbility" => &[],
        "Defined" => &["Self", "Targeted", "You", "TriggeredCard"],
        "DefinedPlayer" | "Chooser" | "Controller" | "TokenOwner" | "Payer" | "UnlessPayer" => {
            &["You", "Targeted"]
        }
        "ChangeType" | "ChangeValid" | "Choices" | "Affected" => &["Creature", "Card"],
        _ if key.starts_with("Valid") => &["Creature", "Card.Self", "Card", "Player", "You"],
        _ if key.ends_with("Compare") => &["GE1"],
        _ if key.contains("Num") || key.contains("Amount") || key.contains("Power") => &["1"],
        _ if key.contains("Toughness") || key.contains("SVar") => &["1"],
        _ => &[],
    }
}

/// One line that did not read, for reading the script again.
pub(super) struct Suspect {
    /// The place of its unit in the walk.
    pub(super) at: usize,
    /// The line the reader stopped on, as the script has it.
    pub(super) spec: String,
    /// The parameter it looked at last.
    pub(super) looked_at: Option<String>,
}

/// What reading the script again comes to.
enum Outcome {
    Read,
    /// It stopped at this `SVar`, `None` for the unit's own line.
    Stopped(Option<String>),
}

/// The reader's walk up to one unit, without the units known to fail.
struct Upto<'a> {
    at: usize,
    until: usize,
    skipped: &'a BTreeSet<usize>,
    outcome: Option<Outcome>,
}

impl Walk for Upto<'_> {
    fn step(
        &mut self,
        tx: &mut Tx<'_>,
        unit: Unit<'_>,
        read: impl FnOnce(&mut Tx<'_>) -> Option<()>,
    ) -> Option<()> {
        self.at += 1;
        if self.at < self.until {
            return if self.skipped.contains(&self.at) {
                Some(())
            } else {
                read(tx)
            };
        }
        let before = tx.unclaimed.borrow().clone();
        let (out, log) = trace::listen(|| read(tx));
        self.outcome = Some(if out.is_some() {
            Outcome::Read
        } else {
            let kept = tx.unclaimed.borrow().clone().filter(|_| before.is_none());
            let failure = Failure {
                log: &log,
                unit,
                svars: tx.svars,
            };
            Outcome::Stopped(failure.blocker(kept, shorten(&unit.line())).svar)
        });
        None
    }

    fn refuse(&mut self, _: String) -> Option<()> {
        self.skipped.contains(&super::CARD).then_some(())
    }

    fn whole(&self) -> bool {
        self.skipped.is_empty()
    }
}

/// The script a blocker belongs to, and what it is read with.
pub(super) struct Again<'a> {
    pub(super) script: &'a CardScript,
    pub(super) cats: &'a SubtypeCatalogs,
    pub(super) tokens: Option<&'a TokenLookup>,
    pub(super) failed: &'a BTreeSet<usize>,
}

impl Again<'_> {
    /// Names the parameter of a blocker that leaves it open, if reading the
    /// script without it gets further.
    pub(super) fn name(&self, blocker: &mut Blocker, suspect: &Suspect) {
        let svars = self.svars_of(&suspect.spec);
        let failure = Failure {
            log: &[],
            unit: Unit::Closing,
            svars,
        };
        let culprit = self.culprit(blocker, suspect, svars);
        let proven = culprit.is_some();
        let head = reason(&blocker.cause);
        // What it looked at last says nothing about a reason of its own.
        let looked_at = || {
            let key = suspect.looked_at.clone().filter(|_| head.is_none())?;
            Some((suspect.spec.as_str(), key))
        };
        let Some((line, key)) = culprit.or_else(looked_at) else {
            if head.as_deref() == Some(blocker.cause.as_str())
                && let Some((_, params)) = Params::parse(&suspect.spec)
                && let (Some(from), Some(to)) = (
                    value_of(&params, "Origin"),
                    value_of(&params, "Destination"),
                )
            {
                blocker.cause = format!("{}, {from} to {to}", blocker.cause);
            }
            return;
        };
        let Some((api, params)) = Params::parse(line) else {
            return;
        };
        let Some(value) = value_of(&params, &key) else {
            return;
        };
        // A condition is named for what it counts, and that stays.
        let counted = blocker.cause.starts_with("condition `")
            && (!proven || key.ends_with("CheckSVar") || key.ends_with("SVarCompare"));
        if !counted {
            let place = if proven || blocker.evidence != Evidence::StoppedAfter {
                "at"
            } else {
                "after"
            };
            let detail = format!("`{api}` refused {place} `{key}$ {}`", failure.gist(value));
            blocker.cause = match head {
                Some(head) => format!("{head}: {detail}"),
                None => detail,
            };
            blocker.value = Some(format!("{key}$ {}", failure.spelled_out(value)))
                .filter(|value| !blocker.cause.contains(value.as_str()));
        }
        if proven {
            blocker.evidence = Evidence::Named;
        }
    }

    /// The line and its parameter without which, or with a plain value for
    /// which, the reader gets past the line it stopped on: that line's own
    /// first, then those of the abilities below it, nearest first. A link
    /// takes everything below it away with it and is tried last.
    fn culprit<'s>(
        &self,
        blocker: &Blocker,
        suspect: &'s Suspect,
        svars: &'s SVars,
    ) -> Option<(&'s str, String)> {
        let below = linked(&suspect.spec, svars);
        let further = |line: &str, new: &str| match self.outcome(suspect, line, new) {
            Some(Outcome::Read) => true,
            Some(Outcome::Stopped(Some(svar))) => {
                blocker.svar.as_ref() != Some(&svar) && below.contains(&svar.as_str())
            }
            _ => false,
        };
        let lines = || {
            std::iter::once(suspect.spec.as_str())
                .chain(below.iter().map(|name| svars[*name].as_str()))
        };
        [false, true].into_iter().find_map(|links| {
            lines().find_map(|line| {
                let (_, params) = Params::parse(line)?;
                let mut keys: Vec<&str> = params
                    .entries
                    .iter()
                    .map(|(key, _)| key.as_str())
                    .filter(|key| !PROSE_KEYS.contains(key) && LINKS.contains(key) == links)
                    .collect();
                keys.sort_by_key(|key| suspect.looked_at.as_deref() != Some(key));
                let key = keys
                    .into_iter()
                    .find(|key| changed(line, key).any(|new| new != line && further(line, &new)))?;
                Some((line, key.to_string()))
            })
        })
    }

    fn outcome(&self, suspect: &Suspect, line: &str, new: &str) -> Option<Outcome> {
        let mut script = self.script.clone();
        replace(&mut script, line, new);
        let mut walk = Upto {
            at: 0,
            until: suspect.at,
            skipped: self.failed,
            outcome: None,
        };
        read_all(&script, self.cats, self.tokens, &mut walk);
        walk.outcome
    }

    /// The `SVar`s of the face that has this line.
    fn svars_of(&self, spec: &str) -> &SVars {
        let has = |face: &CardScript| {
            face.rules.iter().any(|(_, rule)| rule == spec)
                || face.svars.values().any(|body| body == spec)
        };
        match self.script.alternate.as_deref() {
            Some(back) if !has(self.script) && has(back) => &back.svars,
            _ => &self.script.svars,
        }
    }
}

fn value_of<'p>(params: &'p Params, key: &str) -> Option<&'p str> {
    let entry = params.entries.iter().find(|(k, _)| k == key);
    entry.map(|(_, value)| value.as_str())
}

/// The changes of a line that take one of its parameters out of the way.
fn changed(line: &str, key: &str) -> impl Iterator<Item = String> {
    let alone = std::iter::once(without(line, &[key]));
    let together = TOGETHER.iter().filter(move |group| group[0] == key);
    let plain = plain_values(key).iter();
    alone
        .chain(together.map(move |group| without(line, group)))
        .chain(plain.map(move |plain| with(line, key, plain)))
}

/// A line without some of its parameters.
fn without(spec: &str, keys: &[&str]) -> String {
    let kept = |part: &&str| {
        let key = part.split_once('$').map(|(key, _)| key.trim());
        !key.is_some_and(|key| keys.contains(&key))
    };
    let mut parts = spec.split(" | ");
    let head = parts.next().unwrap_or_default();
    std::iter::once(head)
        .chain(parts.filter(kept))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// A line with another value for one of its parameters.
fn with(spec: &str, key: &str, value: &str) -> String {
    spec.split(" | ")
        .enumerate()
        .map(|(i, part)| match part.split_once('$') {
            Some((name, _)) if i > 0 && name.trim() == key => format!("{key}$ {value}"),
            _ => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn replace(script: &mut CardScript, old: &str, new: &str) {
    let rules = script.rules.iter_mut().map(|(_, rule)| rule);
    for line in rules.chain(script.svars.values_mut()) {
        if line == old {
            *line = new.to_string();
        }
    }
    if let Some(back) = script.alternate.as_deref_mut() {
        replace(back, old, new);
    }
}
