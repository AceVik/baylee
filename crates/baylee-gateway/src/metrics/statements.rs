//! How long this gateway's questions at its database take, by what they do and to
//! which tables: `read account, session`. Counted where they are asked (the
//! callback of `sea-orm`), waiting for a free connection among it.
//!
//! A statement's text is looked at and never kept or told: it may hold a value.
//! What is told of it is one of four words and names of the gateway's own tables,
//! which are a closed list the database gave ([`learn`]). A statement about
//! nothing on that list has no name but its word.

use std::collections::{HashMap, HashSet, hash_map::DefaultHasher};
use std::hash::{Hash as _, Hasher as _};
use std::sync::{LazyLock, OnceLock};
use std::time::Duration;

use parking_lot::Mutex;
use time::OffsetDateTime;

use super::answer_times::{Counted, step_of};

/// How long a half of what is told lasts: the answer covers the last half and
/// what there is of this one.
const HALF: Duration = Duration::from_hours(12);
/// The most names; a statement past them is counted under its word alone.
const NAMES: usize = 400;
/// The most tables a name has.
const TABLES: usize = 3;
/// How many texts are remembered with their names, by their hash.
const TEXTS: usize = 4096;
/// The scale begins at a millisecond, and most questions take less: they are
/// counted ten times as long as they were, and told ten times as short.
const FINER: u64 = 10;

/// What a statement does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Does {
    /// It reads.
    Read,
    /// It adds rows.
    Add,
    /// It changes some.
    Change,
    /// It takes some away.
    Delete,
}

/// What is told of a statement.
type Name = (Does, Vec<&'static str>);

/// The names of the gateway's tables, for as long as the process runs.
static KNOWN: OnceLock<HashSet<&'static str>> = OnceLock::new();
static ASKED: LazyLock<Mutex<Asked>> = LazyLock::new(|| Mutex::new(Asked::new(now())));

fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

/// Learns the names of the gateway's tables, once.
pub fn learn(tables: Vec<String>) {
    KNOWN.get_or_init(|| {
        tables
            .into_iter()
            .map(|name| &*Box::leak(name.into_boxed_str()))
            .collect()
    });
}

/// Counts every question asked at `db` from here on.
pub fn listen(db: &mut sea_orm::DatabaseConnection) {
    db.set_metric_callback(|asked| {
        if let Some(known) = KNOWN.get() {
            ASKED
                .lock()
                .add(&asked.statement.sql, known, asked.elapsed, asked.failed);
        }
    });
}

/// What was counted of one name.
#[derive(Clone, Debug, Default)]
struct Count {
    steps: Counted,
    failed: u64,
    slowest: Duration,
    total: Duration,
}

impl Count {
    fn add(&mut self, elapsed: Duration, failed: bool) {
        let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        let step = step_of(nanos.saturating_mul(FINER));
        self.steps.add(i16::try_from(step).unwrap_or(i16::MAX), 1);
        self.failed += u64::from(failed);
        self.slowest = self.slowest.max(elapsed);
        self.total = self.total.saturating_add(elapsed);
    }

    fn join(&mut self, other: &Self) {
        self.steps.join(&other.steps);
        self.failed += other.failed;
        self.slowest = self.slowest.max(other.slowest);
        self.total = self.total.saturating_add(other.total);
    }
}

/// Everything that was counted.
struct Asked {
    names: HashMap<Name, usize>,
    /// Each name's, the half before and this one.
    counts: Vec<[Count; 2]>,
    /// Which name a text has, by its hash.
    texts: HashMap<u64, usize>,
    /// When the half before began, and this one.
    began: [OffsetDateTime; 2],
}

/// What is told of one name.
/// @openapi
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Timed {
    /// @description What the statements do: `read`, `add`, `change` or `delete`.
    /// @openapi type: string
    pub does: Does,
    /// @description To which tables, three at most; none for a statement about
    /// no table of the gateway's.
    pub tables: Vec<&'static str>,
    /// @description How often.
    pub times: u64,
    /// @description How often the database refused.
    pub failed: u64,
    /// @description Half of them took no longer, in milliseconds.
    pub median_ms: f64,
    /// @description 95 of 100 took no longer.
    pub p95_ms: f64,
    /// @description The longest took so long.
    pub slowest_ms: f64,
    /// @description All of them together.
    pub total_ms: f64,
}

/// The `most` names that took the longest altogether, and since when they are
/// counted.
pub fn told(most: usize) -> (OffsetDateTime, Vec<Timed>) {
    let mut asked = ASKED.lock();
    asked.turn(now());
    asked.told(most)
}

impl Asked {
    fn new(now: OffsetDateTime) -> Self {
        Self {
            names: HashMap::new(),
            counts: Vec::new(),
            texts: HashMap::new(),
            began: [now; 2],
        }
    }

    fn add(&mut self, sql: &str, known: &HashSet<&'static str>, elapsed: Duration, failed: bool) {
        let mut hash = DefaultHasher::new();
        sql.hash(&mut hash);
        let hash = hash.finish();
        let at = self.texts.get(&hash).copied().unwrap_or_else(|| {
            let at = self.place(name(sql, known));
            if self.texts.len() >= TEXTS {
                self.texts.clear();
            }
            self.texts.insert(hash, at);
            at
        });
        self.turn(now());
        if let Some([_, count]) = self.counts.get_mut(at) {
            count.add(elapsed, failed);
        }
    }

    /// The place of `name` among the counts.
    fn place(&mut self, mut name: Name) -> usize {
        if self.names.len() >= NAMES && !self.names.contains_key(&name) {
            name.1.clear();
        }
        *self.names.entry(name).or_insert_with(|| {
            self.counts.push(Default::default());
            self.counts.len() - 1
        })
    }

    /// Begins another half once this one is over.
    fn turn(&mut self, now: OffsetDateTime) {
        if now - self.began[1] < HALF {
            return;
        }
        self.began = [self.began[1], now];
        for [before, this] in &mut self.counts {
            *before = std::mem::take(this);
        }
    }

    fn told(&self, most: usize) -> (OffsetDateTime, Vec<Timed>) {
        let millis = |of: Duration| of.as_secs_f64() * 1000.0;
        let within = |count: &Count, percent| {
            let micros = count.steps.within_micros(percent).unwrap_or(0) / FINER;
            millis(Duration::from_micros(micros))
        };
        let mut told: Vec<Timed> = self
            .names
            .iter()
            .filter_map(|((does, tables), at)| {
                let [before, this] = self.counts.get(*at)?;
                let mut count = before.clone();
                count.join(this);
                let times = u64::try_from(count.steps.all()).ok()?;
                (times > 0).then(|| {
                    let slowest = millis(count.slowest);
                    Timed {
                        does: *does,
                        tables: tables.clone(),
                        times,
                        failed: count.failed,
                        // The end of a step may lie behind the slowest of all.
                        median_ms: within(&count, 50).min(slowest),
                        p95_ms: within(&count, 95).min(slowest),
                        slowest_ms: slowest,
                        total_ms: millis(count.total),
                    }
                })
            })
            .collect();
        told.sort_by(|a, b| {
            b.total_ms
                .total_cmp(&a.total_ms)
                .then_with(|| (a.does, &a.tables).cmp(&(b.does, &b.tables)))
        });
        told.truncate(most);
        (self.began[0], told)
    }
}

/// The name of the statement `sql`: what it does most of, and to which of the
/// `known` tables, in their order there.
fn name(sql: &str, known: &HashSet<&'static str>) -> Name {
    let mut does = Does::Read;
    let mut tables: Vec<&'static str> = Vec::new();
    // The two words before, for `FOR UPDATE` and `ON CONFLICT … DO UPDATE` are
    // no change of their own, and a table stands behind one of a few words.
    let (mut before, mut last) = (String::new(), String::new());
    let words = sql
        .split(|sign: char| !sign.is_alphanumeric() && !matches!(sign, '_' | '"'))
        .filter(|word| !word.is_empty());
    for word in words {
        let quoted = word.trim_matches('"');
        let word = quoted.to_ascii_lowercase();
        let done = match &*word {
            "into" if last == "insert" => Some(Does::Add),
            "from" if last == "delete" => Some(Does::Delete),
            "update" if !matches!(&*last, "for" | "do" | "key") => Some(Does::Change),
            _ => None,
        };
        does = done.map_or(does, |done| does.max(done));
        let named = matches!(&*last, "from" | "join" | "into" | "update")
            || (last == "only" && matches!(&*before, "from" | "join" | "update"));
        if named
            && tables.len() < TABLES
            && let Some(table) = known.get(quoted)
            && !tables.contains(table)
        {
            tables.push(table);
        }
        before = std::mem::replace(&mut last, word);
    }
    (does, tables)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> HashSet<&'static str> {
        ["account", "session", "deck", "audit", "upload"].into()
    }

    #[test]
    fn a_statement_is_named_by_what_it_does_and_to_which_tables() {
        let named = |sql: &str| name(sql, &known());
        for (sql, does, tables) in [
            (
                r#"SELECT "account"."id" FROM "account" LEFT JOIN "session" ON 1=1"#,
                Does::Read,
                &["account", "session"][..],
            ),
            ("SELECT 1 FROM account FOR UPDATE", Does::Read, &["account"]),
            (
                "SELECT 1 FROM account FOR NO KEY UPDATE",
                Does::Read,
                &["account"],
            ),
            (
                "insert into deck (id) values ($1) on conflict (id) do update set id = $1",
                Does::Add,
                &["deck"],
            ),
            ("UPDATE session SET x = 1", Does::Change, &["session"]),
            (
                "WITH gone AS (DELETE FROM account a WHERE a.id = $1 RETURNING a.id), \
                 told AS (UPDATE audit SET object = NULL) \
                 SELECT g.id FROM gone g LEFT JOIN upload u ON true",
                Does::Delete,
                &["account", "audit", "upload"],
            ),
            ("SELECT 1", Does::Read, &[]),
            ("", Does::Read, &[]),
        ] {
            assert_eq!(named(sql), (does, tables.to_vec()), "{sql}");
        }
    }

    /// Whatever stands in a statement, nothing of it is told but the names of
    /// tables that are there.
    #[test]
    fn no_word_of_a_statement_gets_out() {
        let mut asked = Asked::new(now());
        let ms = Duration::from_millis(1);
        for sql in [
            "SELECT * FROM secrets WHERE name = 'Ada' AND token = 'bgt_1'",
            "SELECT 'from account' FROM \"ACCOUNT\", hidden",
            "UPDATE only_this SET x = 'into deck'",
        ] {
            asked.add(sql, &known(), ms, false);
        }
        let (_, told) = asked.told(10);
        let text = serde_json::to_string(&told).unwrap();
        for word in ["secrets", "Ada", "bgt_1", "hidden", "ACCOUNT", "only_this"] {
            assert!(!text.contains(word), "{word}: {text}");
        }
        let tables: Vec<_> = told.iter().flat_map(|one| &one.tables).collect();
        assert!(
            tables.iter().all(|table| known().contains(**table)),
            "{tables:?}"
        );
    }

    #[test]
    fn times_are_told_finer_than_a_millisecond_and_the_dearest_first() {
        let mut asked = Asked::new(now());
        let micros = Duration::from_micros;
        for _ in 0..99 {
            asked.add("SELECT 1 FROM account", &known(), micros(200), false);
        }
        asked.add("SELECT 2 FROM account", &known(), micros(50_000), true);
        asked.add("DELETE FROM deck", &known(), micros(900_000), false);
        let (_, told) = asked.told(10);
        assert_eq!(told.len(), 2, "two texts of one name are one");
        assert_eq!(
            (told[0].does, &*told[0].tables),
            (Does::Delete, &["deck"][..])
        );
        let read = &told[1];
        assert_eq!((read.times, read.failed), (100, 1));
        assert!((read.median_ms - 0.24).abs() < 0.05, "{read:?}");
        assert!((read.p95_ms - 0.24).abs() < 0.05, "{read:?}");
        assert!((read.slowest_ms - 50.0).abs() < 1e-9, "{read:?}");
        assert!((told[0].median_ms - 900.0).abs() < 1e-9, "{told:?}");
        assert_eq!(asked.told(1).1.len(), 1);
    }

    #[test]
    fn what_is_told_is_the_half_before_and_this_one() {
        let start = now();
        let mut asked = Asked::new(start);
        asked.add("SELECT 1 FROM deck", &known(), HALF / 1000, false);
        let times = |asked: &Asked| asked.told(9).1.first().map_or(0, |one| one.times);
        asked.turn(start + HALF);
        assert_eq!((times(&asked), asked.told(9).0), (1, start));
        asked.turn(start + HALF * 2);
        assert_eq!((times(&asked), asked.told(9).0), (0, start + HALF));
    }

    #[test]
    fn names_past_the_most_are_counted_by_their_word() {
        let mut asked = Asked::new(now());
        for at in 0..NAMES {
            asked.names.insert((Does::Change, Vec::new()), 0);
            let made: &'static str = Box::leak(format!("t{at}").into_boxed_str());
            asked.place((Does::Read, vec![made]));
        }
        let before = asked.names.len();
        let one = asked.place((Does::Add, vec!["deck"]));
        assert_eq!(asked.place((Does::Add, vec!["session"])), one);
        assert_eq!(asked.names.len(), before + 1);
    }
}
