//! Every blocker of a script the reader refuses, not only the first.
//!
//! It reads with the reader's own walk ([`super::walk`]). A pass ends at the
//! first unit that does not read; the next pass starts afresh and leaves that
//! unit out, until everything else reads. The first pass is therefore exactly
//! what [`super::transcode`] does, and nothing a failed unit left behind can
//! reach a later one. What the unit stopped at is found afterwards in the
//! log of the reading ([`super::trace`]).

use super::support::is_vanilla;
use super::trace::{self, Event, Reader};
use super::walk::{FaceContext, Unit, Walk, faces, walk_card, walk_face};
use super::{
    CardScript, PROSE_KEYS, Params, SubtypeCatalogs, TokenLookup, Tx, is_optional_cost_static,
};
use std::collections::BTreeMap;
use std::ops::Range;

mod probe;
pub use probe::leaves_the_parameter_open;

type SVars = BTreeMap<String, String>;

/// One thing that keeps a script from being read.
#[derive(Clone, Debug)]
pub struct Blocker {
    /// The line it belongs to, shortened.
    pub unit: String,
    /// The `SVar` below that line it was met in, if it was not the line.
    pub svar: Option<String>,
    /// What kind of thing was not read: a cost, a filter, an effect, ...
    pub class: &'static str,
    /// The gap, worded so that equal gaps on two cards are equal text.
    pub cause: String,
    /// The value the reader stopped at, as the script has it.
    pub value: Option<String>,
    /// What the cause rests on.
    pub evidence: Evidence,
}

/// How a blocker is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Evidence {
    /// A reader said so, or could not read this very value.
    Named,
    /// A silent refusal, right after this parameter was looked at.
    StoppedAt,
    /// A silent refusal, with more looked for after this parameter. The line
    /// as a whole may be at fault.
    StoppedAfter,
}

/// A part of the script no verdict is given on.
#[derive(Clone, Debug)]
pub struct Unjudged {
    /// The line it belongs to, shortened.
    pub unit: String,
    /// The `SVar` below that line, if it is not the line.
    pub svar: Option<String>,
    /// The unread thing it waits for.
    pub behind: String,
}

/// All that is known to keep a script from being read.
#[derive(Clone, Debug, Default)]
pub struct Diagnosis {
    /// Empty exactly when the script reads in full or is vanilla.
    pub blockers: Vec<Blocker>,
    /// What was not reached, or cannot be told, because of them.
    pub unjudged: Vec<Unjudged>,
}

/// Finds every blocker of a script.
///
/// A line stops at its first gap, so what is linked below that gap is
/// [`Unjudged`]. So is a line that fails after one it depends on, and what
/// the lines or the faces do not agree on while some of them are unread.
#[must_use]
pub fn diagnose(
    script: &CardScript,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
) -> Diagnosis {
    let mut walk = Skipping::default();
    if is_vanilla(script) || super::lane_values::form_that_reads(script, cats, tokens).is_some() {
        return walk.found;
    }
    loop {
        walk.at = 0;
        let failed = walk.failed.len();
        read_all(script, cats, tokens, &mut walk);
        if walk.failed.len() == failed {
            break;
        }
    }
    let failed = walk.failed.keys().copied().collect();
    let again = probe::Again {
        script,
        cats,
        tokens,
        failed: &failed,
    };
    for (blocker, suspect) in walk.found.blockers.iter_mut().zip(&walk.suspects) {
        if let Some(suspect) = suspect
            && probe::leaves_open(blocker)
        {
            let before = blocker.cause.clone();
            again.name(blocker, suspect);
            for waits in &mut walk.found.unjudged {
                if waits.behind == before {
                    waits.behind.clone_from(&blocker.cause);
                }
            }
        }
    }
    walk.found
}

/// Walks a whole script. Where the faces do not belong together, each still
/// has its lines.
fn read_all<W: Walk>(
    script: &CardScript,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
    walk: &mut W,
) {
    let Err(why) = faces(script) else {
        walk_card(script, cats, tokens, walk);
        return;
    };
    walk.refuse(why);
    for face in [Some(script), script.alternate.as_deref()]
        .into_iter()
        .flatten()
    {
        if walk_face(face, cats, tokens, FaceContext::default(), walk).is_none() {
            break;
        }
    }
}

/// The reader's walk without the units known to fail.
#[derive(Default)]
struct Skipping {
    /// The place in the walk of each failed unit, and its text.
    failed: BTreeMap<usize, String>,
    at: usize,
    found: Diagnosis,
    /// Per blocker, what it takes to read its line again.
    suspects: Vec<Option<probe::Suspect>>,
}

/// The place of what is not a unit: the checks on the whole card.
const CARD: usize = usize::MAX;

impl Walk for Skipping {
    fn step(
        &mut self,
        tx: &mut Tx<'_>,
        unit: Unit<'_>,
        read: impl FnOnce(&mut Tx<'_>) -> Option<()>,
    ) -> Option<()> {
        self.at += 1;
        let at = self.at;
        if self.failed.contains_key(&at) {
            return Some(());
        }
        let before = tx.unclaimed.borrow().clone();
        let (out, log) = trace::listen(|| read(tx));
        if out.is_some() {
            return out;
        }
        // A note an earlier line left behind says nothing about this one.
        let kept = tx.unclaimed.borrow().clone().filter(|_| before.is_none());
        let line = unit.line();
        let below = reachable(&line, tx.svars, |_| true)
            .into_iter()
            .map(|name| tx.svars[name].as_str());
        let text = std::iter::once(line.as_str())
            .chain(below)
            .collect::<Vec<_>>()
            .join("\n");
        let label = shorten(&line);
        if let Some(first) = self.found.blockers.first()
            && matches!(unit, Unit::Closing)
        {
            // What was read does not go together. What was not may be why.
            let why = log.iter().rev().find_map(|event| match event {
                Event::Note(why) => Some(why.as_str()),
                _ => None,
            });
            self.found.unjudged.push(Unjudged {
                unit: format!(
                    "{label}: {}",
                    why.unwrap_or("lines that do not go together")
                ),
                svar: None,
                behind: first.cause.clone(),
            });
        } else if let Some(earlier) = self.failed.values().find(|e| depends_on(&text, e)) {
            self.found.unjudged.push(Unjudged {
                unit: label,
                svar: None,
                behind: shorten(earlier),
            });
        } else {
            let failure = Failure {
                log: &log,
                unit,
                svars: tx.svars,
            };
            let blocker = failure.blocker(kept, label);
            self.found.unjudged.extend(failure.unjudged(&blocker));
            self.suspects.push(failure.suspect(at, &blocker));
            self.found.blockers.push(blocker);
        }
        self.failed.insert(at, text);
        None
    }

    fn refuse(&mut self, why: String) -> Option<()> {
        if self.failed.contains_key(&CARD) {
            return Some(());
        }
        if let Some(first) = self.found.blockers.first() {
            self.found.unjudged.push(Unjudged {
                unit: format!("card: {why}"),
                svar: None,
                behind: first.cause.clone(),
            });
        } else {
            self.found.blockers.push(Blocker {
                unit: "card".to_string(),
                svar: None,
                class: "card",
                cause: why,
                value: None,
                evidence: Evidence::Named,
            });
            self.suspects.push(None);
        }
        self.failed.insert(CARD, String::new());
        None
    }

    fn whole(&self) -> bool {
        self.failed.is_empty()
    }
}

impl Unit<'_> {
    /// The line the unit is read from.
    fn line(self) -> String {
        match self {
            Self::Unknown(line) => line.to_string(),
            Self::Keyword(line) => format!("K:{line}"),
            Self::Chapter(name, chapters) => format!("K:Chapter {chapters:?} {name}"),
            Self::Rule(kind, spec) => format!("{kind}:{spec}"),
            Self::Face(what) => what.to_string(),
            Self::Closing => "face".to_string(),
        }
    }
}

fn shorten(line: &str) -> String {
    let line = line.lines().next().unwrap_or_default();
    match line.char_indices().nth(72) {
        Some((cut, _)) => format!("{}...", &line[..cut]),
        None => line.to_string(),
    }
}

/// Whether a line reads something an earlier line, itself unread, provides:
/// a kicker, another optional cost, the level below, or a choice made as the
/// permanent enters. Both texts carry what the line links to.
fn depends_on(line: &str, earlier: &str) -> bool {
    let provides = |head: &str| earlier.starts_with(head);
    let optional_cost = || {
        let own = earlier.lines().next().unwrap_or_default();
        provides("K:MayFlashCost")
            || provides("K:Teamwork")
            || own.strip_prefix("S:").is_some_and(is_optional_cost_static)
    };
    // How the readers of an optional cost spell that it was paid, or what
    // was revealed for it.
    let asks_for_it = [
        "OptionalCost",
        "OptionalGenericCostPaid",
        "Collected",
        "Beheld",
        "Count$Presence_",
        "RevealedCards$",
        "Revealed$",
    ];
    (provides("K:Kicker") || provides("K:Multikicker")) && line.contains("icked")
        || optional_cost() && asks_for_it.iter().any(|word| line.contains(word))
        || provides("K:Class:") && line.starts_with("K:Class:")
        || (provides("K:ETBReplacement") || provides("R:Event$ Moved"))
            && (line.contains("Chosen") || line.contains("NamedCard"))
}

/// The abilities a line links to, nearest first.
fn linked<'s>(line: &str, svars: &'s SVars) -> Vec<&'s str> {
    reachable(line, svars, is_ability)
}

/// The `SVar`s of one kind a line links to through others of that kind,
/// nearest first.
fn reachable<'s>(line: &str, svars: &'s SVars, kind: impl Fn(&str) -> bool) -> Vec<&'s str> {
    let mut found: Vec<&str> = Vec::new();
    let mut lines = vec![line];
    let mut next = 0;
    while let Some(line) = lines.get(next) {
        next += 1;
        let words = line
            .split(" | ")
            .filter(|part| {
                let key = part.split_once('$').map(|(key, _)| key.trim());
                key.is_none_or(|key| !PROSE_KEYS.contains(&key))
            })
            .flat_map(|part| part.split(|c: char| !c.is_alphanumeric() && c != '_'));
        for (name, body) in words.filter_map(|word| svars.get_key_value(word)) {
            if kind(body) && !found.contains(&name.as_str()) {
                found.push(name);
            }
        }
        lines.truncate(1);
        lines.extend(found.iter().map(|name| svars[*name].as_str()));
    }
    found
}

fn is_ability(body: &str) -> bool {
    matches!(
        body.split_once('$').map(|(head, _)| head.trim()),
        Some("AB" | "DB" | "SP" | "ST" | "Mode" | "Event")
    )
}

/// A reason in the wording that equal gaps share. The script writes "blocks
/// or becomes blocked by" as two lines that mirror each other, and one
/// missing relation keeps both from being read.
#[must_use]
pub fn shared_wording(why: String) -> String {
    let sides = why
        .strip_prefix("a block between `")
        .and_then(|rest| rest.strip_suffix('`')?.split_once("` and `"));
    match sides {
        Some((one, other)) if other < one => format!("a block between `{other}` and `{one}`"),
        _ => why,
    }
}

/// Whether a reason says that something was not read and leaves out what.
fn is_generic(why: &str) -> bool {
    names_only_the_effect(why)
        || why.starts_with("keyword `")
        || why.ends_with("this rule cannot read")
}

/// A reason that a found gap replaces; the other generic ones it completes.
fn names_only_the_effect(why: &str) -> bool {
    why.starts_with("unreadable value in `") || why.starts_with("an unreadable `")
}

/// One unit that did not read, and what was done to it.
struct Failure<'a> {
    log: &'a [Event],
    unit: Unit<'a>,
    svars: &'a SVars,
}

/// Where a reading stopped, and what that says.
struct Stop {
    at: usize,
    cause: Option<String>,
    value: Option<String>,
    evidence: Evidence,
}

impl Stop {
    fn at(at: usize) -> Self {
        Self {
            at,
            cause: None,
            value: None,
            evidence: Evidence::Named,
        }
    }
}

impl Failure<'_> {
    fn blocker(&self, kept: Option<String>, unit: String) -> Blocker {
        let noted = kept.as_deref().and_then(|why| {
            self.log
                .iter()
                .rposition(|e| matches!(e, Event::Note(n) if n == why))
        });
        let stop = match (noted, &kept) {
            (Some(at), Some(why)) if !is_generic(why) => Stop {
                value: self.last_value(at),
                ..Stop::at(at)
            },
            _ => self.silent_stop(noted.unwrap_or(self.log.len())),
        };
        let cause = match (kept, stop.cause) {
            (Some(why), Some(detail)) if names_only_the_effect(&why) => detail,
            (Some(why), Some(detail)) => format!("{why}: {detail}"),
            (Some(why), None) | (None, Some(why)) => why,
            (None, None) => "no reason recorded".to_string(),
        };
        let cause = shared_wording(cause);
        Blocker {
            class: self.class(stop.at, &cause),
            svar: self.svar_at(stop.at),
            value: stop.value.filter(|value| !cause.contains(value.as_str())),
            evidence: stop.evidence,
            unit,
            cause,
        }
    }

    /// What it takes to read the line of a blocker again.
    fn suspect(&self, at: usize, blocker: &Blocker) -> Option<probe::Suspect> {
        let spec = match (&blocker.svar, self.unit) {
            (Some(svar), _) => self.svars.get(svar)?.clone(),
            (None, Unit::Rule(_, spec)) => spec.to_string(),
            _ => return None,
        };
        // The value is left out where the cause has it.
        let place = ["refused at `", "refused after `"];
        let named = place
            .iter()
            .find_map(|place| blocker.cause.split_once(place));
        let looked_at = blocker.value.as_deref().or(named.map(|(_, rest)| rest));
        let key = looked_at.and_then(|v| v.split(['$', '`']).next());
        Some(probe::Suspect {
            at,
            spec,
            looked_at: key.map(str::to_string),
        })
    }

    /// The readers still at work at a place in the log, outermost first.
    fn open(&self, at: usize) -> Vec<usize> {
        let mut open = Vec::new();
        for (i, event) in self.log.iter().take(at).enumerate() {
            match event {
                Event::Enter(..) => open.push(i),
                Event::Exit { .. } => {
                    open.pop();
                }
                _ => {}
            }
        }
        open
    }

    fn chain_at(&self, enter: usize) -> Option<&str> {
        match &self.log[enter] {
            Event::Enter(Reader::Chain, spec) => Some(spec),
            _ => None,
        }
    }

    fn svar(&self, body: &str) -> Option<&str> {
        let named = |(name, b): (_, &String)| (b == body).then_some(name);
        self.svars.iter().find_map(named).map(String::as_str)
    }

    /// The line an event is about.
    fn line_of(&self, event: &Event) -> Option<&str> {
        let (Event::Key { line, .. } | Event::Unclaimed { line, .. }) = event else {
            return None;
        };
        match self.log.get(line - 1) {
            Some(Event::Line(spec)) => Some(spec),
            _ => None,
        }
    }

    /// The `SVar` being read at a place in the log, `None` for the unit's own
    /// line: the line a parameter was last looked at on, abilities that were
    /// finished by then left out.
    fn svar_at(&self, at: usize) -> Option<String> {
        let mut at = (at + 1).min(self.log.len());
        while at > 0 {
            at -= 1;
            let spec = match &self.log[at] {
                Event::Exit { enter, .. } if self.chain_at(*enter).is_some() => {
                    at = *enter;
                    continue;
                }
                Event::Enter(Reader::Chain, spec) => Some(spec.as_str()),
                event => self.line_of(event),
            };
            let own = matches!(self.unit, Unit::Rule(_, own) if Some(own) == spec);
            let svar = spec.and_then(|spec| self.svar(spec));
            if own || svar.is_some() {
                return svar.map(str::to_string);
            }
        }
        None
    }

    /// The last parameter read before a place in the log.
    fn last_value(&self, at: usize) -> Option<String> {
        self.log[..at].iter().rev().find_map(|event| match event {
            Event::Key {
                key,
                value: Some(value),
                ..
            } => Some(format!("{key}$ {value}")),
            _ => None,
        })
    }

    /// Where a reading stopped that gave no reason of its own by `end`.
    ///
    /// It descends to the innermost linked ability that was not read, takes
    /// the attempt at it that claimed the most, and names what that attempt
    /// looked at last.
    fn silent_stop(&self, end: usize) -> Stop {
        let mut range = 0..end;
        let mut spec = match self.unit {
            Unit::Rule(_, spec) => Some(spec),
            _ => None,
        };
        if let Some(enter) = self
            .open(end)
            .into_iter()
            .rev()
            .find(|i| self.chain_at(*i).is_some())
        {
            range.start = enter + 1;
            spec = self.chain_at(enter);
        }
        while let Some(inner) = self.unread_chain(range.clone()) {
            spec = self.chain_at(inner.start);
            range = inner.start + 1..inner.end;
        }
        let last = range.end.saturating_sub(1);
        let looked = self.last_look(self.best_attempt(range, spec));
        match looked {
            Some(stop) if stop.evidence != Evidence::StoppedAfter => stop,
            looked => spec
                .and_then(|spec| self.never_looked_at(spec))
                .map(|cause| Stop {
                    cause: Some(cause),
                    ..Stop::at(last)
                })
                .or(looked)
                .unwrap_or(Stop::at(last)),
        }
    }

    /// The first parameter of a line that no rule asked for.
    fn never_looked_at(&self, spec: &str) -> Option<String> {
        let (api, params) = Params::parse(spec)?;
        let asked = |name: &str| {
            self.log.iter().any(|event| {
                matches!(event, Event::Key { key, .. } if key == name)
                    && self.line_of(event) == Some(spec)
            })
        };
        let mut keys = params.entries.iter().map(|(key, _)| key.as_str());
        let key = keys.find(|key| !PROSE_KEYS.contains(key) && !asked(key))?;
        Some(format!("unclaimed parameter `{api}.{key}`"))
    }

    /// The last linked ability read in vain in this part of the log.
    fn unread_chain(&self, range: Range<usize>) -> Option<Range<usize>> {
        let mut at = range.end;
        while at > range.start {
            at -= 1;
            if let Event::Exit { enter, read } = self.log[at]
                && enter >= range.start
                && let Some(spec) = self.chain_at(enter)
            {
                let written = self.svar(spec).is_some()
                    || matches!(self.unit, Unit::Rule(_, own) if own == spec);
                if !read && written {
                    return Some(enter..at);
                }
                at = enter;
            }
        }
        None
    }

    /// The part of the log in which the fewest parameters of a line were
    /// left unread. A reader that tries several rules on one line starts
    /// each from the full line, which shows as the count going up.
    fn best_attempt(&self, range: Range<usize>, spec: Option<&str>) -> Range<usize> {
        let mut attempts: Vec<(usize, usize)> = Vec::new();
        for at in range.clone() {
            let event = &self.log[at];
            if let Event::Key { left, .. } | Event::Unclaimed { left, .. } = event
                && self.line_of(event) == spec
            {
                match attempts.last_mut() {
                    Some((_, before)) if left <= before => *before = *left,
                    _ => attempts.push((at, *left)),
                }
            }
        }
        // Of equals the last one, which is the more specific rule.
        let best = (0..attempts.len()).rev().min_by_key(|i| attempts[*i].1);
        best.map_or(range.clone(), |i| {
            attempts[i].0..attempts.get(i + 1).map_or(range.end, |next| next.0)
        })
    }

    /// What was looked at last in this part of the log.
    fn last_look(&self, range: Range<usize>) -> Option<Stop> {
        let mut at = range.end;
        let mut evidence = Evidence::StoppedAt;
        let mut unread: Option<Stop> = None;
        while at > range.start {
            at -= 1;
            let event = &self.log[at];
            match event {
                Event::Note(why) if !is_generic(why) => {
                    return Some(Stop {
                        cause: Some(why.clone()),
                        value: self.last_value(at),
                        ..Stop::at(at)
                    });
                }
                Event::Exit { enter, read: false } => {
                    // The innermost of several is the one to name.
                    if let Event::Enter(reader, what) = &self.log[*enter]
                        && let Some(cause) = self.unread_value(*reader, what)
                    {
                        unread = Some(Stop {
                            cause: Some(cause),
                            value: Some(self.spelled_out(what)),
                            ..Stop::at(at)
                        });
                    }
                }
                _ if unread.is_some() => return unread,
                Event::Exit { enter, .. } => {
                    at = *enter;
                    evidence = Evidence::StoppedAfter;
                }
                Event::Key { value: None, .. } => evidence = Evidence::StoppedAfter,
                Event::Unclaimed { key, .. } => {
                    let (api, _) = Params::parse(self.line_of(event)?)?;
                    return Some(Stop {
                        cause: Some(format!("unclaimed parameter `{api}.{key}`")),
                        ..Stop::at(at)
                    });
                }
                Event::Key {
                    key,
                    value: Some(value),
                    ..
                } => {
                    let (api, params) = Params::parse(self.line_of(event)?)?;
                    let mut cause = if evidence == Evidence::StoppedAt {
                        format!("`{api}` refused at `{key}$ {}`", self.gist(value))
                    } else {
                        format!("`{api}` refused after `{key}`")
                    };
                    let mut value = format!("{key}$ {}", self.spelled_out(value));
                    // A comparison is refused for what it compares.
                    if let Some(checked) = key.strip_suffix("SVarCompare")
                        && let Some(svar) = params.peek(&format!("{checked}CheckSVar"))
                    {
                        cause = format!("condition `{}`", self.head_of(svar));
                        value = self.spelled_out(svar);
                    }
                    return Some(Stop {
                        at,
                        cause: Some(cause),
                        value: Some(value),
                        evidence,
                    });
                }
                _ => {}
            }
        }
        unread
    }

    /// A value, with the definition of the number it names.
    fn spelled_out(&self, value: &str) -> String {
        match self.svars.get(value.trim_start_matches(['+', '-'])) {
            Some(body) if !is_ability(body) => format!("{value} = {body}"),
            _ => value.to_string(),
        }
    }

    /// A value in words that do not depend on how the script names things.
    fn gist(&self, value: &str) -> String {
        match self.svars.get(value.trim_start_matches(['+', '-'])) {
            Some(body) if is_ability(body) => {
                Params::parse(body).map_or_else(|| value.to_string(), |(api, _)| api)
            }
            Some(_) => self.head_of(value),
            None => value.to_string(),
        }
    }

    /// What a number counts, without what it is counted over.
    fn head_of(&self, number: &str) -> String {
        let body = self.svars.get(number.trim_start_matches(['+', '-']));
        let body = body.map_or(number, String::as_str);
        body.split([' ', '.', '/'])
            .next()
            .unwrap_or(body)
            .to_string()
    }

    /// A value one of the guarded readers could not read, in words that are
    /// equal for equal gaps.
    fn unread_value(&self, reader: Reader, what: &str) -> Option<String> {
        let what = what.trim();
        Some(match reader {
            Reader::Chain | Reader::Condition => return None,
            Reader::Cost => format!("cost `{what}`"),
            Reader::Filter => format!("filter `{what}`"),
            Reader::Target => format!("target `{what}`"),
            Reader::Counter => format!("counter kind `{what}`"),
            Reader::Amount => format!("amount `{}`", self.head_of(what)),
        })
    }

    fn class(&self, at: usize, cause: &str) -> &'static str {
        for (head, class) in [
            ("unclaimed parameter", "parameter"),
            ("effect `", "unknown effect"),
            ("filter ", "filter"),
            ("target `", "target"),
            ("cost `", "cost"),
            ("amount `", "amount/condition"),
            ("condition `", "amount/condition"),
            ("counter kind `", "amount/condition"),
        ] {
            if cause.starts_with(head) {
                return class;
            }
        }
        let reader = self
            .open(at)
            .into_iter()
            .rev()
            .find_map(|i| match &self.log[i] {
                Event::Enter(reader, _) => Some(*reader),
                _ => None,
            });
        match (reader, self.unit) {
            (Some(Reader::Cost), _) => "cost",
            (Some(Reader::Filter), _) => "filter",
            (Some(Reader::Target), _) => "target",
            (Some(Reader::Amount | Reader::Condition | Reader::Counter), _) => "amount/condition",
            (Some(Reader::Chain), _) | (_, Unit::Rule('A', _)) => "effect",
            (_, Unit::Keyword(_) | Unit::Chapter(..)) => "keyword",
            (_, Unit::Rule('T', _)) => "trigger",
            (_, Unit::Rule('S', _)) => "static",
            (_, Unit::Rule('R', _)) => "replacement",
            _ => "card",
        }
    }

    /// The abilities linked below this unit that nothing is known of: those
    /// below the gap, and those the reader never came to.
    fn unjudged(&self, blocker: &Blocker) -> Vec<Unjudged> {
        let below = |name: &str| linked(&self.svars[name], self.svars);
        let gap = blocker.svar.as_deref();
        let behind = gap.map_or_else(Vec::new, below);
        let judged = |name: &str| {
            let body = self.svars[name].as_str();
            self.log.iter().any(|event| match event {
                Event::Exit { enter, read: true } => self.chain_at(*enter) == Some(body),
                Event::Line(spec) => gap.is_some() && !behind.contains(&name) && spec == body,
                _ => false,
            }) || gap.is_some_and(|gap| gap == name || below(name).contains(&gap))
        };
        linked(&self.unit.line(), self.svars)
            .into_iter()
            .filter(|name| !judged(name))
            .map(|name| Unjudged {
                unit: blocker.unit.clone(),
                svar: Some(name.to_string()),
                behind: blocker.cause.clone(),
            })
            .collect()
    }
}
