//! The database owns elapsed time across coordinator restarts. Only a
//! successful settlement changes the encounter claim to a respawn deadline.
use super::{
    ConnectionTrait, DatabaseTransaction, Error, QueryResult, Store, Uuid, column, record,
    valid_uuid,
};
use baylee_world_engine::Loot;
use baylee_world_protocol::Outcome;
use std::time::Duration;

/// One unresolved enemy team or an individual respawn deadline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnemyClaim {
    /// The original game is still unresolved.
    Fighting {
        /// Idempotency key of the game.
        encounter: Uuid,
        /// Ordered enemy IDs and the primary's frozen reward.
        loot: Loot,
    },
    /// A victory was already paid. No player or game identity remains.
    Respawning {
        /// Stable NPC identifier.
        enemy: u16,
        /// Time still to wait, measured on the database.
        remaining: Duration,
    },
}

fn enemy_id(row: &QueryResult) -> Result<u16, Error> {
    u16::try_from(column::<i32>(row, "enemy")?).map_err(|_| Error::Corrupt)
}

/// Read exactly one encounter in seat order. Every active row carries the
/// same immutable reservation. Even a missing final seat invalidates it.
fn decode_team<'a>(
    encounter: Uuid,
    first: &'a QueryResult,
    rest: &mut impl Iterator<Item = &'a QueryResult>,
) -> Result<Loot, Error> {
    let bytes = column::<Vec<u8>>(first, "loot")?;
    let loot: Loot = record::decode(&bytes)?;
    if !valid_uuid(encounter) || !loot.valid() {
        return Err(Error::Corrupt);
    }
    let mut rows = std::iter::once(first).chain(rest);
    for (seat, enemy) in loot.enemies().enumerate() {
        let row = rows.next().ok_or(Error::Corrupt)?;
        if enemy_id(row)? != enemy
            || column::<Uuid>(row, "encounter")? != encounter
            || usize::try_from(column::<i16>(row, "seat")?).ok() != Some(seat)
            || (seat != 0 && column::<Vec<u8>>(row, "loot")? != bytes)
        {
            return Err(Error::Corrupt);
        }
    }
    Ok(loot)
}

impl Store {
    pub(super) async fn claim_enemy(
        &self,
        tx: &DatabaseTransaction,
        encounter: Uuid,
        loot: Loot,
    ) -> Result<(), Error> {
        let bytes = record::encode(&loot)?;
        let team: Vec<i32> = loot.enemies().map(i32::from).collect();
        let expected = team.len() as u64;
        // A row can only be reused after its deadline. Active reservations
        // have a NULL deadline. A conflict on any seat rolls back all seats.
        let row = tx
            .execute_raw(self.statement(
                "INSERT INTO @realm.enemy_claims AS current_claim (enemy, encounter, loot, seat)
                 SELECT id, $2, $3, (pos - 1)::smallint
                 FROM unnest($1::integer[]) WITH ORDINALITY AS team(id, pos)
                 ON CONFLICT (enemy) DO UPDATE SET encounter=EXCLUDED.encounter,
                     loot=EXCLUDED.loot, seat=EXCLUDED.seat, available_at=NULL
                 WHERE current_claim.available_at <= statement_timestamp()",
                vec![team.into(), encounter.into(), bytes.into()],
            ))
            .await?;
        if row.rows_affected() != expected {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    /// Both callers already hold the encounter row lock.
    pub(super) async fn reserved_loot(
        &self,
        tx: &DatabaseTransaction,
        encounter: Uuid,
    ) -> Result<Option<Loot>, Error> {
        let rows = tx
            .query_all_raw(self.statement(
                "SELECT enemy, encounter, loot, seat FROM @realm.enemy_claims
                 WHERE encounter=$1 ORDER BY seat",
                vec![encounter.into()],
            ))
            .await?;
        let mut rows = rows.iter();
        let Some(first) = rows.next() else {
            return Ok(None);
        };
        let loot = decode_team(encounter, first, &mut rows)?;
        if rows.next().is_some() {
            return Err(Error::Corrupt);
        }
        Ok(Some(loot))
    }

    pub(super) async fn release_enemy(
        &self,
        tx: &DatabaseTransaction,
        encounter: Uuid,
        result: Outcome,
    ) -> Result<(), Error> {
        let Some(loot) = self.reserved_loot(tx, encounter).await? else {
            // Legacy reservations predate enemy ownership.
            return Ok(());
        };
        let release = if result == Outcome::Victory {
            self.statement(
                "UPDATE @realm.enemy_claims SET encounter=NULL, loot=NULL, seat=0,
                     available_at=statement_timestamp()+$2::integer * INTERVAL '1 second'
                 WHERE encounter=$1",
                vec![encounter.into(), i32::from(loot.respawn_secs).into()],
            )
        } else {
            self.statement(
                "DELETE FROM @realm.enemy_claims WHERE encounter=$1",
                vec![encounter.into()],
            )
        };
        if tx.execute_raw(release).await?.rows_affected() != loot.enemies().count() as u64 {
            return Err(Error::Corrupt);
        }
        Ok(())
    }

    /// Recover active fights and unexpired respawn deadlines. The primary
    /// key bounds this table to one row per nonzero 16-bit NPC identifier.
    ///
    /// # Errors
    /// Unavailable database, invalid encounter or corrupt stored reward.
    pub async fn enemy_claims(&self) -> Result<Vec<EnemyClaim>, Error> {
        let rows = self
            .db
            .query_all_raw(self.statement(
                "SELECT enemy, encounter, loot, seat,
                 ceil(extract(epoch FROM available_at - statement_timestamp()) * 1000)::bigint AS ms
             FROM @realm.enemy_claims
             WHERE encounter IS NOT NULL OR available_at > statement_timestamp()
             ORDER BY encounter, seat, enemy",
                vec![],
            ))
            .await?;
        let mut claims = Vec::new();
        let mut rows = rows.iter();
        while let Some(row) = rows.next() {
            if let Some(encounter) = column::<Option<Uuid>>(row, "encounter")? {
                claims.push(EnemyClaim::Fighting {
                    encounter,
                    loot: decode_team(encounter, row, &mut rows)?,
                });
            } else {
                let millis = column::<i64>(row, "ms")?;
                if !(1..=3_600_000).contains(&millis) {
                    return Err(Error::Corrupt);
                }
                claims.push(EnemyClaim::Respawning {
                    enemy: enemy_id(row)?,
                    remaining: Duration::from_millis(
                        u64::try_from(millis).map_err(|_| Error::Corrupt)?,
                    ),
                });
            }
        }
        Ok(claims)
    }
}
