//! What each format says about each card, taken over from a feed as a whole,
//! and every change of a ban it made.
//!
//! An import collects its verdicts beside the ones in force
//! ([`Catalog::stage_verdicts`]) and puts them in place in one transaction
//! ([`Catalog::settle_verdicts`]). So nobody ever reads a catalog without
//! verdicts, a feed that breaks off changes none, and a feed that is not
//! plausible is refused whole. The same transaction writes what changed.

use crate::rows::{
    LEGALITY_COLUMNS, Verdicts, merge_verdicts, rows_per_statement, staged_statement,
};
use crate::{Catalog, scryfall};
use anyhow::{Context, Result};
use baylee_cardtext::ListStatus;
use sea_orm::{ConnectionTrait, DbBackend, Statement, TransactionTrait, Value};
use std::collections::BTreeMap;

/// The paper formats whose verdict is one per card, in the order a list of
/// formats offers them. Old School is not among them: its verdict hangs on
/// the printing (`rows::VERDICT_ORDER`), so a card has none of its own.
pub const PAPER_FORMATS: [&str; 11] = [
    "standard",
    "pioneer",
    "modern",
    "legacy",
    "vintage",
    "pauper",
    "commander",
    "duel",
    "premodern",
    "oathbreaker",
    "paupercommander",
];

/// Below this many cards a catalog is a test's or a beginning, and no feed is
/// too small for it.
const GROWN: i64 = 1000;
/// The least share of the known cards a feed must name, in percent.
const CARDS_KEPT: i64 = 95;
/// The least share of a format's playable cards that must stay so, in
/// percent. A rotation takes half of Standard; nothing takes more.
const PLAYABLE_KEPT: i64 = 40;
/// The most bans and restrictions of the paper formats that change at once.
/// The largest announcement so far changed a few dozen.
const MOST_CHANGES: i64 = 60;

/// Keys of `catalog_meta`.
const READ_KEY: &str = "verdicts_read";
const FROM_KEY: &str = "history_from";
const REFUSED_KEY: &str = "verdicts_refused";

/// One card whose ban changed in one format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerdictChange {
    /// The format.
    pub format: String,
    /// The card.
    pub oracle_id: String,
    /// The feed's word before.
    pub was: String,
    /// And after.
    pub now: String,
    /// The day the import read it, `YYYY-MM-DD`.
    pub seen: String,
}

/// Every paper format's list with where it stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaperLists {
    /// Format to its banned and restricted cards, by oracle id.
    pub lists: BTreeMap<String, Vec<(String, ListStatus)>>,
    /// The English names of the cards in it and in the changes.
    pub names: BTreeMap<String, String>,
    /// What changed, the newest first.
    pub changes: Vec<VerdictChange>,
    /// The day the feed was last read and said this.
    pub read: Option<String>,
    /// The first day a change could be seen.
    pub history_from: Option<String>,
    /// The oldest and the newest set Standard takes, by name.
    pub standard: Option<(String, String)>,
}

/// How current the verdicts are, for whoever runs the server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VerdictsState {
    /// The day the feed was last read and said what stands.
    pub read: Option<String>,
    /// Why the last feed's verdicts were not taken.
    pub refused: Option<String>,
}

/// An import's verdicts on their way in.
pub(crate) struct Staged {
    run: String,
}

impl Catalog {
    /// Begins to collect an import's verdicts.
    pub(crate) async fn begin_verdicts(&self) -> Result<Staged> {
        // What an import that died left behind. Six hours, because another
        // one may be running.
        self.db
            .execute_unprepared(
                "DELETE FROM card_legalities_next WHERE stored < now() - interval '6 hours'",
            )
            .await
            .context("clearing old staged verdicts")?;
        let row = self
            .db
            .query_one_raw(Statement::from_string(
                DbBackend::Postgres,
                "SELECT uuidv7()::text AS run",
            ))
            .await?
            .context("the server made no id")?;
        Ok(Staged {
            run: row.try_get("", "run")?,
        })
    }

    /// Collects a batch's verdicts: one row a card, its printings merged.
    pub(crate) async fn stage_verdicts(
        &self,
        staged: &Staged,
        cards: &[&scryfall::Card],
    ) -> Result<()> {
        let rows = verdicts_of(cards);
        for chunk in rows.chunks(rows_per_statement(LEGALITY_COLUMNS + 1)) {
            self.execute_chunk(staged_statement(&staged.run, chunk), "staging verdicts")
                .await?;
        }
        Ok(())
    }

    /// Puts the collected verdicts in the place of the stored ones and notes
    /// what changed, in one transaction. A feed that is not plausible changes
    /// nothing, and `Err` holds why; `accept` takes it all the same, for a
    /// person who looked.
    pub(crate) async fn settle_verdicts(
        &self,
        staged: &Staged,
        accept: bool,
    ) -> Result<Result<u64, String>> {
        let run = || vec![Value::from(staged.run.clone())];
        let tx = self.db.begin().await.context("opening the verdicts")?;
        let statement =
            |sql: &str, values| Statement::from_sql_and_values(DbBackend::Postgres, sql, values);
        // One import at a time from here on. Readers are not in its way.
        tx.execute_unprepared("LOCK TABLE card_legalities IN SHARE ROW EXCLUSIVE MODE")
            .await
            .context("holding the verdicts")?;
        let refused = if accept {
            None
        } else {
            implausible(&tx, staged).await?
        };
        if let Some(why) = refused {
            tx.rollback().await.context("leaving the verdicts")?;
            self.drop_staged(staged).await?;
            self.put_meta(REFUSED_KEY, &why).await?;
            return Ok(Err(why));
        }
        let changed = tx
            .execute_raw(statement(CHANGES_SQL, run()))
            .await
            .context("noting what changed")?
            .rows_affected();
        for (sql, what) in [
            (TAKE_SQL, "taking the new verdicts"),
            (DROP_SQL, "dropping the cards the feed no longer has"),
        ] {
            tx.execute_raw(statement(sql, run())).await.context(what)?;
        }
        tx.execute_unprepared(STAMP_SQL)
            .await
            .context("stamping the verdicts")?;
        tx.commit().await.context("committing the verdicts")?;
        self.drop_staged(staged).await?;
        Ok(Ok(changed))
    }

    async fn drop_staged(&self, staged: &Staged) -> Result<()> {
        self.db
            .execute_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "DELETE FROM card_legalities_next WHERE run = $1::uuid",
                [Value::from(staged.run.clone())],
            ))
            .await
            .context("clearing the staged verdicts")?;
        Ok(())
    }

    /// Notes that the feed was looked at today and is the one already stored.
    pub(crate) async fn verdicts_unchanged(&self) -> Result<()> {
        self.db
            .execute_unprepared(STAMP_SQL)
            .await
            .context("stamping the verdicts")?;
        Ok(())
    }

    pub(crate) async fn put_meta(&self, key: &str, value: &str) -> Result<()> {
        self.db
            .execute_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "INSERT INTO catalog_meta (key, value) VALUES ($1, $2) \
                 ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
                [key.into(), value.into()],
            ))
            .await
            .context("writing the catalog's notes")?;
        Ok(())
    }

    pub(crate) async fn meta(&self, key: &str) -> Result<Option<String>> {
        let row = self
            .db
            .query_one_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT value FROM catalog_meta WHERE key = $1",
                [key.into()],
            ))
            .await
            .context("reading the catalog's notes")?;
        row.map(|row| Ok(row.try_get("", "value")?)).transpose()
    }

    /// How current the verdicts are.
    ///
    /// # Errors
    /// When the database fails.
    pub async fn verdicts_state(&self) -> Result<VerdictsState> {
        Ok(VerdictsState {
            read: self.meta(READ_KEY).await?,
            refused: self.meta(REFUSED_KEY).await?,
        })
    }

    /// Every paper format's list, its changes and where they stand: what
    /// `GET /bans` is made of.
    ///
    /// # Errors
    /// When a query fails.
    pub async fn paper_lists(&self) -> Result<PaperLists> {
        let mut out = PaperLists {
            read: self.meta(READ_KEY).await?,
            history_from: self.meta(FROM_KEY).await?,
            ..PaperLists::default()
        };
        for (format, cards) in self.official_lists().await? {
            if PAPER_FORMATS.contains(&format.as_str()) {
                out.lists.insert(format, cards);
            }
        }
        for row in self
            .db
            .query_all_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT format, oracle_id::text AS oracle_id, was, now, seen::text AS seen \
                 FROM legality_changes WHERE format = ANY(string_to_array($1, ',')) \
                 ORDER BY seen DESC, id DESC",
                [PAPER_FORMATS.join(",").into()],
            ))
            .await
            .context("reading the changes")?
        {
            out.changes.push(VerdictChange {
                format: row.try_get("", "format")?,
                oracle_id: row.try_get("", "oracle_id")?,
                was: row.try_get("", "was")?,
                now: row.try_get("", "now")?,
                seen: row.try_get("", "seen")?,
            });
        }
        let mut named: Vec<&str> = out
            .lists
            .values()
            .flatten()
            .map(|(card, _)| card.as_str())
            .chain(out.changes.iter().map(|change| change.oracle_id.as_str()))
            .collect();
        named.sort_unstable();
        named.dedup();
        let named = named.join(",");
        for row in self
            .db
            .query_all_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT oracle_id::text AS oracle_id, names->>'en' AS name FROM card_search \
                 WHERE face_index = 0 AND names ? 'en' \
                   AND oracle_id = ANY(string_to_array($1, ',')::uuid[])",
                [named.into()],
            ))
            .await
            .context("naming the cards")?
        {
            out.names
                .insert(row.try_get("", "oracle_id")?, row.try_get("", "name")?);
        }
        let ends = self
            .db
            .query_all_raw(Statement::from_string(DbBackend::Postgres, STANDARD_SQL))
            .await
            .context("reading Standard's sets")?;
        if let (Some(first), Some(last)) = (ends.first(), ends.last()) {
            out.standard = Some((first.try_get("", "name")?, last.try_get("", "name")?));
        }
        Ok(out)
    }
}

/// A batch's verdicts, one row a card.
pub(crate) fn verdicts_of<'c>(cards: &[&'c scryfall::Card]) -> Vec<(&'c str, Verdicts)> {
    let mut seen: BTreeMap<&str, Verdicts> = BTreeMap::new();
    for card in cards {
        if let Some(oracle_id) = card.oracle_identity()
            && !card.legalities.is_empty()
        {
            merge_verdicts(seen.entry(oracle_id).or_default(), &card.legalities);
        }
    }
    seen.into_iter().collect()
}

/// Why the staged verdicts are not taken for what the formats say.
async fn implausible(tx: &impl ConnectionTrait, staged: &Staged) -> Result<Option<String>> {
    let ask = |sql: &'static str| {
        Statement::from_sql_and_values(
            DbBackend::Postgres,
            sql,
            [
                Value::from(staged.run.clone()),
                Value::from(PAPER_FORMATS.join(",")),
            ],
        )
    };
    let row = tx
        .query_one_raw(ask(
            "SELECT (SELECT count(*) FROM card_legalities) AS held, \
                    (SELECT count(*) FROM card_legalities_next WHERE run = $1::uuid) AS came, \
                    $2 AS formats",
        ))
        .await?
        .context("counting the verdicts returned no row")?;
    let held: i64 = row.try_get("", "held")?;
    let came: i64 = row.try_get("", "came")?;
    if held < GROWN {
        return Ok(None);
    }
    if came * 100 < held * CARDS_KEPT {
        return Ok(Some(format!(
            "the feed names {came} cards and {held} are known"
        )));
    }
    for row in tx.query_all_raw(ask(PLAYABLE_SQL)).await? {
        let format: String = row.try_get("", "format")?;
        let before: i64 = row.try_get("", "before")?;
        let after: i64 = row.try_get("", "after")?;
        if after * 100 < before * PLAYABLE_KEPT {
            return Ok(Some(format!(
                "{format} would keep {after} of {before} playable cards"
            )));
        }
    }
    let row = tx
        .query_one_raw(ask(COUNT_CHANGES_SQL))
        .await?
        .context("counting the changes returned no row")?;
    let changes: i64 = row.try_get("", "changes")?;
    if changes > MOST_CHANGES {
        return Ok(Some(format!(
            "{changes} bans of the paper formats would change at once"
        )));
    }
    Ok(None)
}

/// The rows where both verdicts are a word about the card and they differ. A
/// card that enters a format or leaves it (`not_legal`) and a card the
/// catalog did not know are no change of a ban.
macro_rules! changed_from {
    () => {
        "FROM card_legalities old \
         JOIN card_legalities_next new ON new.oracle_id = old.oracle_id AND new.run = $1::uuid \
         CROSS JOIN LATERAL jsonb_each_text(old.legalities) was \
         JOIN LATERAL jsonb_each_text(new.legalities) now ON now.key = was.key \
         WHERE old.legalities <> new.legalities AND was.value <> now.value \
           AND was.value IN ('legal', 'banned', 'restricted') \
           AND now.value IN ('legal', 'banned', 'restricted')"
    };
}

const CHANGES_SQL: &str = concat!(
    "INSERT INTO legality_changes (seen, format, oracle_id, was, now) \
     SELECT (now() AT TIME ZONE 'UTC')::date, was.key, old.oracle_id, was.value, now.value ",
    changed_from!(),
    " ORDER BY was.key, old.oracle_id"
);

const COUNT_CHANGES_SQL: &str = concat!(
    "SELECT count(*) AS changes ",
    changed_from!(),
    " AND was.key = ANY(string_to_array($2, ','))"
);

/// Each paper format's playable cards before and after.
const PLAYABLE_SQL: &str = "\
    SELECT format, \
           (SELECT count(*) FROM card_legalities \
             WHERE legalities->>format IN ('legal', 'restricted')) AS before, \
           (SELECT count(*) FROM card_legalities_next \
             WHERE run = $1::uuid AND legalities->>format IN ('legal', 'restricted')) AS after \
    FROM unnest(string_to_array($2, ',')) AS format";

const TAKE_SQL: &str = "\
    INSERT INTO card_legalities (oracle_id, legalities) \
    SELECT oracle_id, legalities FROM card_legalities_next WHERE run = $1::uuid \
    ON CONFLICT (oracle_id) DO UPDATE SET legalities = EXCLUDED.legalities \
    WHERE card_legalities.legalities <> EXCLUDED.legalities";

const DROP_SQL: &str = "\
    DELETE FROM card_legalities old WHERE NOT EXISTS \
    (SELECT 1 FROM card_legalities_next new \
      WHERE new.run = $1::uuid AND new.oracle_id = old.oracle_id)";

/// The day the feed was read, and the first day of the history where there is
/// none yet; a refusal before it is over.
const STAMP_SQL: &str = "\
    WITH day AS (SELECT (now() AT TIME ZONE 'UTC')::date::text AS today), \
    read AS (INSERT INTO catalog_meta (key, value) SELECT 'verdicts_read', today FROM day \
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value), \
    at AS (INSERT INTO catalog_meta (key, value) \
           VALUES ('verdicts_read_at', extract(epoch FROM now())::bigint::text) \
           ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value), \
    first AS (INSERT INTO catalog_meta (key, value) SELECT 'history_from', today FROM day \
              ON CONFLICT (key) DO NOTHING) \
    DELETE FROM catalog_meta WHERE key = 'verdicts_refused'";

/// The sets Standard takes, oldest first: expansions and core sets nearly all
/// of whose cards it takes. A reprint alone brings no set in.
const STANDARD_SQL: &str = "\
    SELECT max(c.set_name) AS name \
    FROM (SELECT DISTINCT oracle_id, set_code, set_name, released_at FROM cards \
           WHERE lang = 'en' AND NOT digital AND set_type IN ('expansion', 'core') \
             AND released_at > current_date - 2000 AND released_at <= current_date) c \
    JOIN card_legalities l USING (oracle_id) \
    GROUP BY c.set_code \
    HAVING avg(CASE WHEN l.legalities->>'standard' IN ('legal', 'banned') THEN 1.0 ELSE 0 END) \
           > 0.9 \
    ORDER BY min(c.released_at), c.set_code";

/// The tables of this file, and the first day of the history of a catalog
/// that was filled before there was one: a change is seen from here on.
pub(crate) fn schema() -> [&'static str; 4] {
    [
        "CREATE TABLE IF NOT EXISTS card_legalities_next (
            run        uuid NOT NULL,
            oracle_id  uuid NOT NULL,
            legalities jsonb NOT NULL,
            stored     timestamptz NOT NULL DEFAULT now(),
            PRIMARY KEY (run, oracle_id)
        )",
        "CREATE TABLE IF NOT EXISTS legality_changes (
            id        uuid PRIMARY KEY DEFAULT uuidv7(),
            seen      date NOT NULL,
            format    text NOT NULL,
            oracle_id uuid NOT NULL,
            was       text NOT NULL,
            now       text NOT NULL
        )",
        "CREATE INDEX IF NOT EXISTS legality_changes_newest \
             ON legality_changes (seen DESC, id DESC)",
        "INSERT INTO catalog_meta (key, value) \
         SELECT 'history_from', (now() AT TIME ZONE 'UTC')::date::text \
         WHERE EXISTS (SELECT 1 FROM card_legalities) \
         ON CONFLICT (key) DO NOTHING",
    ]
}
