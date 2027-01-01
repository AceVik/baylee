//! What wants an administrator now: a closed list of rules with fixed numbers
//! ([`Rule`]), looked at every [`LOOK_EVERY`] whether somebody asks or not, so
//! that a notice knows since when. It ends by itself once what it says is over;
//! nobody dismisses one. What it is about is a word of this program's or a
//! game's id.
//!
//! Something a gateway of this kind need not have is no notice: one that is
//! linked to nobody does without Central, and one whose operator named no file
//! about its backups is told so on the page and not each morning.

use std::collections::BTreeMap;
use std::time::Duration;

use baylee_companions::wire::{Stage, State, Trouble, Update};
use baylee_db::manage::machine;
use parking_lot::Mutex;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::manage::machine::backup::{self, BackupNow};
use crate::metrics::certificate::{Certificate, Verdict};

/// How often the rules are looked at.
const LOOK_EVERY: Duration = Duration::from_secs(30);
/// How many of those rounds lie between two looks at how many errors are usual.
const USUAL_EVERY: u32 = 120;

/// More of a disk or of the memory than this is too much, and more than
/// [`GRAVE`] is grave.
const DISK: f64 = 0.85;
const MEMORY: f64 = 0.90;
const GRAVE: f64 = 0.95;
/// Memory may be full for a moment: for this long it may not, in seconds.
const MEMORY_FOR: u64 = 600;
/// An engine larger than this, in bytes.
const ENGINE: u64 = 1 << 30;
/// Answers slower than this, in milliseconds.
const ANSWERS: f64 = 500.0;
/// So many failed requests an hour are too few to speak of, and so many times
/// the usual are too many.
const ERRORS: u64 = 10;
const USUAL_TIMES: f64 = 3.0;
/// A good backup older than this, in seconds.
const BACKUP: u64 = 26 * 3_600;
/// A certificate that ends within this, in seconds.
const CERTIFICATE: u64 = 14 * 86_400;
/// A card table older than this, in seconds: it is renewed every day.
const CARDS: u64 = 7 * 86_400;

/// What a notice is about.
/// @openapi rename `ManageRule`
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Rule {
    /// A part of the gateway is missing: `object` names it.
    Part,
    /// A disk is nearly full: `object` is a place on it, `value` the share used.
    Disk,
    /// So is memory, for ten minutes: `value` is the share used.
    Memory,
    /// There is no good backup of the last 26 hours: `value` is how old the last
    /// one is, in seconds.
    Backup,
    /// The certificate ends within 14 days, or clients refuse it: `value` is how
    /// long it still holds, in seconds.
    Certificate,
    /// Baylee Central cannot be reached.
    Central,
    /// The last update could not be fetched or started, or gave its place back.
    Update,
    /// Baylee's newer release needs a newer program from the operator:
    /// `object` is its version. Never for one that nobody known signed.
    UpdateProgram,
    /// An update changes the database for good and waits for a yes.
    UpdateAsks,
    /// An administrator holds a release back: `object` is its version, `since`
    /// when they did. It goes by itself once a newer one is out.
    UpdateHeld,
    /// More requests failed in the last hour than usual: `value` is how many.
    Errors,
    /// Games answered slowly over the last minutes: `value` is the mean, in
    /// milliseconds.
    Answers,
    /// An engine is over 1 GiB: `object` is its game, `value` its memory, in
    /// bytes.
    Engine,
    /// The card table has not been renewed for a week: `value` is its age, in
    /// seconds.
    Cards,
}

/// Something that wants an administrator.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Notice {
    pub(crate) rule: Rule,
    /// What it is about, where the rule alone does not say.
    pub(crate) object: Option<String>,
    /// How much.
    pub(crate) value: Option<f64>,
    /// Something fails already, and does not merely threaten to.
    pub(crate) grave: bool,
    /// Since when, in Unix seconds.
    pub(crate) since: u64,
}

/// What a rule found.
#[derive(Debug, PartialEq)]
struct Found {
    rule: Rule,
    object: Option<String>,
    value: Option<f64>,
    grave: bool,
    /// Since when, where that is known and not merely when it was first seen.
    since: Option<u64>,
}

impl Found {
    const fn of(rule: Rule) -> Self {
        Self {
            rule,
            object: None,
            value: None,
            grave: false,
            since: None,
        }
    }

    /// How long it must have been so before anybody is told, in seconds.
    const fn patience(&self) -> u64 {
        match self.rule {
            Rule::Memory => MEMORY_FOR,
            _ => 0,
        }
    }
}

/// What the rules look at.
#[derive(Debug, Default)]
struct Facts {
    /// How full each disk is, with a place on it.
    disks: Vec<(&'static str, f64)>,
    memory: Option<f64>,
    /// The largest engine: its game and its bytes.
    engine: Option<(String, u64)>,
    answer_ms: Option<f64>,
    /// The failed requests of the last hour, and of a usual one.
    errors: u64,
    usual: f64,
    missing: Vec<String>,
    /// Whether anybody tells of backups, and of the last.
    backups: bool,
    backup: Option<BackupNow>,
    certificate: Option<Certificate>,
    update: Option<Update>,
    /// How old the card table is, in seconds.
    cards: Option<u64>,
    /// Whether this gateway is linked to Central and does not reach it.
    unreached: bool,
}

#[expect(clippy::cast_precision_loss, reason = "seconds, bytes and counts")]
fn found(facts: &Facts, now: u64) -> Vec<Found> {
    let mut found: Vec<Found> = facts
        .missing
        .iter()
        .map(|part| Found {
            object: Some(part.clone()),
            grave: part == "agent" || part == "who-comes-in",
            ..Found::of(Rule::Part)
        })
        .collect();
    let over = |rule, object: Option<&str>, used: f64| Found {
        object: object.map(str::to_owned),
        value: Some(used),
        grave: used >= GRAVE,
        ..Found::of(rule)
    };
    let disks = facts.disks.iter().filter(|(_, used)| *used > DISK);
    found.extend(disks.map(|(place, used)| over(Rule::Disk, Some(place), *used)));
    let memory = facts.memory.filter(|used| *used > MEMORY);
    found.extend(memory.map(|used| over(Rule::Memory, None, used)));
    if facts.backups {
        let good = facts.backup.as_ref().and_then(|of| of.good_at.as_deref());
        let good = good.and_then(seconds);
        let age = good.map(|at| now.saturating_sub(at));
        if age.is_none_or(|age| age > BACKUP) {
            found.push(Found {
                value: age.map(|age| age as f64),
                grave: true,
                since: good.map(|at| at + BACKUP),
                ..Found::of(Rule::Backup)
            });
        }
    }
    if let Some(of) = facts.certificate {
        let left = of.until.map(|until| until.saturating_sub(now));
        let refused = matches!(of.verdict, Verdict::Over | Verdict::Name | Verdict::Refused);
        if of.verdict != Verdict::Good || left.is_some_and(|left| left < CERTIFICATE) {
            found.push(Found {
                value: left.map(|left| left as f64),
                grave: refused,
                ..Found::of(Rule::Certificate)
            });
        }
    }
    if facts.unreached {
        found.push(Found::of(Rule::Central));
    }
    if let Some(update) = &facts.update {
        if update.failed || update.remedy.is_some() {
            found.push(Found::of(Rule::Update));
        }
        if update.trouble == Some(Trouble::Program) {
            found.push(Found {
                object: update.available.clone(),
                ..Found::of(Rule::UpdateProgram)
            });
        }
        if update.stage == Stage::Asks {
            found.push(Found::of(Rule::UpdateAsks));
        }
        if let Some(held) = &update.held {
            found.push(Found {
                object: Some(held.version.clone()),
                since: Some(held.since),
                ..Found::of(Rule::UpdateHeld)
            });
        }
    }
    if facts.errors > ERRORS && facts.errors as f64 > facts.usual * USUAL_TIMES {
        found.push(Found {
            value: Some(facts.errors as f64),
            ..Found::of(Rule::Errors)
        });
    }
    if let Some(ms) = facts.answer_ms.filter(|ms| *ms > ANSWERS) {
        found.push(Found {
            value: Some(ms),
            ..Found::of(Rule::Answers)
        });
    }
    if let Some((game, bytes)) = facts.engine.as_ref().filter(|of| of.1 > ENGINE) {
        found.push(Found {
            object: Some(game.clone()),
            value: Some(*bytes as f64),
            ..Found::of(Rule::Engine)
        });
    }
    if let Some(age) = facts.cards.filter(|age| *age > CARDS) {
        found.push(Found {
            value: Some(age as f64),
            since: Some(now.saturating_sub(age - CARDS)),
            ..Found::of(Rule::Cards)
        });
    }
    found
}

fn seconds(moment: &str) -> Option<u64> {
    let at = OffsetDateTime::parse(moment, &Rfc3339).ok()?;
    u64::try_from(at.unix_timestamp()).ok()
}

/// The notices as they stand.
#[derive(Default)]
pub(crate) struct Alerts(Mutex<Standing>);

#[derive(Default)]
struct Standing {
    /// When each was first found, in Unix seconds.
    first: BTreeMap<(Rule, Option<String>), u64>,
    notices: Vec<Notice>,
}

impl Standing {
    fn look(&mut self, found: Vec<Found>, now: u64) {
        let mut first = BTreeMap::new();
        self.notices.clear();
        for of in found {
            let key = (of.rule, of.object.clone());
            let seen = self.first.get(&key).copied().unwrap_or(now);
            first.insert(key, seen);
            if now.saturating_sub(seen) >= of.patience() {
                self.notices.push(Notice {
                    since: of.since.unwrap_or(seen),
                    rule: of.rule,
                    object: of.object,
                    value: of.value,
                    grave: of.grave,
                });
            }
        }
        self.first = first;
        // What fails before what threatens to, in the order of the rules.
        self.notices.sort_by_key(|of| (!of.grave, of.rule));
    }
}

impl Alerts {
    /// The notices now, the gravest first.
    pub(crate) fn now(&self) -> Vec<Notice> {
        self.0.lock().notices.clone()
    }
}

/// Looks at the rules for as long as the process runs.
pub(crate) fn spawn(state: crate::Shared) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(LOOK_EVERY);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut usual = 0.0;
        let mut round: u32 = 0;
        loop {
            interval.tick().await;
            if round.is_multiple_of(USUAL_EVERY)
                && let Some(errors) = an_hour(&state).await
            {
                usual = errors;
            }
            round = round.wrapping_add(1);
            let facts = facts(&state, usual).await;
            let now = crate::auth::now_secs();
            state.manage.alerts.0.lock().look(found(&facts, now), now);
        }
    });
}

/// How many requests failed in a usual hour of the last week; the last hour is
/// not among them.
async fn an_hour(state: &crate::Shared) -> Option<f64> {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let week = (now - 7 * 86_400, now - 3_600);
    // Kept as so many a minute.
    match machine::mean(&state.db, "errors", week).await {
        Ok(errors) => Some(errors.unwrap_or(0.0) * 60.0),
        Err(why) => {
            tracing::debug!("how many errors are usual could not be read: {why}");
            None
        }
    }
}

#[expect(clippy::cast_precision_loss, reason = "shares of bytes")]
async fn facts(state: &crate::Shared, usual: f64) -> Facts {
    let machine = state.metrics.machine();
    let share = |used: u64, total: u64| used as f64 / total.max(1) as f64;
    let lately = state.metrics.lately(crate::auth::now_secs());
    let linked = state.connected();
    let rows = crate::parts::rows(state).await;
    // What a gateway nobody linked does without.
    let needs = |part: &str| {
        linked || !matches!(part, "central" | "address" | "ranked") || {
            part == "central" && state.auth_mode().central()
        }
    };
    let cards = crate::cardtable::console(state).await;
    let known = backup::known().await;
    Facts {
        disks: machine
            .disks
            .iter()
            .filter_map(|disk| {
                let place = disk.places.first()?.word();
                Some((place, share(disk.used, disk.total)))
            })
            .collect(),
        memory: state
            .metrics
            .memory()
            .map(|(total, used)| share(used, total)),
        engine: state
            .metrics
            .engines()
            .into_iter()
            .map(|engine| (engine.game_id, engine.rss))
            .max_by_key(|(_, bytes)| *bytes),
        answer_ms: lately.answer_ms,
        errors: lately.errors,
        usual,
        missing: rows
            .into_iter()
            .filter(|row| row.state == State::Missing && needs(&row.part))
            .map(|row| row.part)
            .collect(),
        backups: known.told_of,
        backup: known.last,
        certificate: machine.certificate,
        update: crate::parts::update(state),
        cards: cards
            .filter(crate::cardtable::ConsoleCardTable::kept)
            .and_then(|table| table.age()),
        unreached: state
            .central
            .get()
            .is_some_and(|bridge| bridge.unreached(Duration::from_secs(600))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::iso;
    use baylee_companions::wire::HeldBack;

    const NOW: u64 = 1_800_000_000;

    fn rules(facts: &Facts) -> Vec<(Rule, bool)> {
        let found = found(facts, NOW);
        found.iter().map(|of| (of.rule, of.grave)).collect()
    }

    fn moment(secs: u64) -> String {
        let secs = i64::try_from(secs).unwrap();
        iso(OffsetDateTime::from_unix_timestamp(secs).unwrap())
    }

    fn backup(good_at: Option<u64>) -> Facts {
        Facts {
            backups: true,
            backup: Some(BackupNow {
                at: moment(NOW - 60),
                ok: false,
                good_at: good_at.map(moment),
                bytes: None,
                secs: None,
                tested_at: None,
                drill_ok: None,
            }),
            ..Facts::default()
        }
    }

    #[test]
    fn a_gateway_that_is_well_wants_nobody() {
        assert_eq!(rules(&Facts::default()), []);
        let facts = Facts {
            disks: vec![("system", 0.85)],
            memory: Some(0.90),
            engine: Some(("g".into(), ENGINE)),
            answer_ms: Some(500.0),
            errors: 10,
            certificate: Some(Certificate {
                verdict: Verdict::Good,
                until: Some(NOW + CERTIFICATE),
                at: NOW,
            }),
            update: Some(Update::default()),
            cards: Some(CARDS),
            ..backup(Some(NOW - BACKUP))
        };
        assert_eq!(rules(&facts), [], "each at its limit and not over");
    }

    #[test]
    fn each_rule_speaks_over_its_number() {
        let facts = Facts {
            disks: vec![("system", 0.5), ("pictures", 0.86), ("art", 0.95)],
            memory: Some(0.91),
            engine: Some(("g".into(), ENGINE + 1)),
            answer_ms: Some(501.0),
            errors: 31,
            usual: 10.0,
            missing: vec!["agent".into(), "ranked".into()],
            certificate: Some(Certificate {
                verdict: Verdict::Good,
                until: Some(NOW + CERTIFICATE - 1),
                at: NOW,
            }),
            update: Some(Update {
                failed: true,
                stage: Stage::Asks,
                held: Some(HeldBack {
                    version: "0.6.1".into(),
                    since: NOW - 60,
                }),
                ..Update::default()
            }),
            cards: Some(CARDS + 1),
            unreached: true,
            ..backup(Some(NOW - BACKUP - 1))
        };
        assert_eq!(
            rules(&facts),
            [
                (Rule::Part, true),
                (Rule::Part, false),
                (Rule::Disk, false),
                (Rule::Disk, true),
                (Rule::Memory, false),
                (Rule::Backup, true),
                (Rule::Certificate, false),
                (Rule::Central, false),
                (Rule::Update, false),
                (Rule::UpdateAsks, false),
                (Rule::UpdateHeld, false),
                (Rule::Errors, false),
                (Rule::Answers, false),
                (Rule::Engine, false),
                (Rule::Cards, false),
            ]
        );
    }

    /// Anybody can publish a release that nobody known signed, so nobody is
    /// called for it; for one of Baylee's the operator has something to do.
    #[test]
    fn only_a_release_of_baylee_s_calls_for_another_program() {
        let of = |trouble| {
            let facts = Facts {
                update: Some(Update {
                    trouble,
                    available: Some("0.6.1".into()),
                    ..Update::default()
                }),
                ..Facts::default()
            };
            let found = found(&facts, NOW);
            found
                .into_iter()
                .map(|of| (of.rule, of.object))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            of(Some(Trouble::Program)),
            [(Rule::UpdateProgram, Some("0.6.1".into()))]
        );
        assert_eq!(of(Some(Trouble::Unsigned)), []);
        assert_eq!(of(None), []);
    }

    #[test]
    fn a_choice_of_updates_that_cannot_be_read_wants_somebody() {
        let of = |remedy: Option<&str>| {
            rules(&Facts {
                update: Some(Update {
                    remedy: remedy.map(Into::into),
                    ..Update::default()
                }),
                ..Facts::default()
            })
        };
        assert_eq!(of(Some("choose again")), [(Rule::Update, false)]);
        assert_eq!(of(None), []);
    }

    #[test]
    fn many_errors_are_too_many_where_few_are_usual() {
        let of = |errors, usual| {
            rules(&Facts {
                errors,
                usual,
                ..Facts::default()
            })
        };
        assert_eq!(of(11, 0.0), [(Rule::Errors, false)]);
        assert_eq!(of(11, 4.0), []);
        assert_eq!(of(13, 4.0), [(Rule::Errors, false)]);
        assert_eq!(of(9, 0.0), []);
    }

    #[test]
    fn a_backup_is_missed_where_somebody_was_to_tell_of_one() {
        assert_eq!(rules(&backup(Some(NOW - 60))), []);
        assert_eq!(rules(&backup(None)), [(Rule::Backup, true)]);
        let gone = Facts {
            backups: true,
            ..Facts::default()
        };
        assert_eq!(rules(&gone), [(Rule::Backup, true)], "the file is gone");
        let late = found(&backup(Some(NOW - BACKUP - 100)), NOW);
        assert_eq!(late[0].since, Some(NOW - 100));
    }

    #[test]
    fn a_certificate_clients_refuse_is_grave_and_one_nobody_sees_is_not() {
        let of = |verdict| {
            rules(&Facts {
                certificate: Some(Certificate {
                    verdict,
                    until: None,
                    at: NOW,
                }),
                ..Facts::default()
            })
        };
        assert_eq!(of(Verdict::Good), []);
        for verdict in [Verdict::Over, Verdict::Name, Verdict::Refused] {
            assert_eq!(of(verdict), [(Rule::Certificate, true)]);
        }
        assert_eq!(of(Verdict::Unreachable), [(Rule::Certificate, false)]);
    }

    /// It keeps the moment it was first seen, waits where a moment is no
    /// trouble, ends by itself and begins anew.
    #[test]
    fn a_notice_knows_since_when_and_ends_by_itself() {
        let mut standing = Standing::default();
        let full = |used| Facts {
            memory: Some(used),
            missing: vec!["agent".into()],
            ..Facts::default()
        };
        let mut look = |used: f64, now: u64| -> Vec<(Rule, u64)> {
            standing.look(found(&full(used), now), now);
            let told = standing.notices.iter();
            told.map(|of| (of.rule, of.since)).collect()
        };
        assert_eq!(look(0.95, NOW), [(Rule::Part, NOW)]);
        assert_eq!(look(0.95, NOW + 599), [(Rule::Part, NOW)]);
        let both = [(Rule::Part, NOW), (Rule::Memory, NOW)];
        assert_eq!(look(0.95, NOW + 600), both);
        assert_eq!(look(0.80, NOW + 630), [(Rule::Part, NOW)]);
        assert_eq!(look(0.95, NOW + 660), [(Rule::Part, NOW)], "anew");
    }
}
