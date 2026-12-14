//! The database owns elapsed time across coordinator restarts. Only a
//! successful settlement changes the encounter claim to a respawn deadline.
use super::{
    ConnectionTrait, DatabaseTransaction, Error, QueryResult, Store, Uuid, column, valid_uuid,
};
use baylee_world_engine::Loot;
use baylee_world_protocol::Outcome;
use std::time::Duration;

/// Recovered unavailability for one globally unique enemy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnemyClaim {
    /// The original game is still unresolved.
    Fighting {
        /// Idempotency key of the game.
        encounter: Uuid,
        /// Authored reward frozen before handing seats to the gateway.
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

fn decode(row: &QueryResult) -> Result<Loot, Error> {
    let bytes = column::<Vec<u8>>(row, "loot")?;
    let loot: Loot = serde_json::from_slice(&bytes).map_err(|_| Error::Corrupt)?;
    if !loot.valid() || loot.id != enemy_id(row)? {
        return Err(Error::Corrupt);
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
        let bytes = serde_json::to_vec(&loot).map_err(|_| Error::Invalid)?;
        // A row can only be reused after its deadline. Active reservations
        // have a NULL deadline and stay locked until an authenticated outcome.
        let row = tx
            .execute_raw(self.statement(
                "INSERT INTO @realm.enemy_claims AS current_claim (enemy, encounter, loot)
             VALUES ($1, $2, $3)
             ON CONFLICT (enemy) DO UPDATE SET encounter=EXCLUDED.encounter,
                 loot=EXCLUDED.loot, available_at=NULL
             WHERE current_claim.available_at <= clock_timestamp()",
                vec![i32::from(loot.id).into(), encounter.into(), bytes.into()],
            ))
            .await?;
        if row.rows_affected() != 1 {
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
        tx.query_one_raw(self.statement(
            "SELECT enemy, loot FROM @realm.enemy_claims WHERE encounter=$1",
            vec![encounter.into()],
        ))
        .await?
        .as_ref()
        .map(decode)
        .transpose()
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
                "UPDATE @realm.enemy_claims SET encounter=NULL, loot=NULL,
                     available_at=clock_timestamp()+$2::integer * INTERVAL '1 second'
                 WHERE encounter=$1",
                vec![encounter.into(), i32::from(loot.respawn_secs).into()],
            )
        } else {
            self.statement(
                "DELETE FROM @realm.enemy_claims WHERE encounter=$1",
                vec![encounter.into()],
            )
        };
        if tx.execute_raw(release).await?.rows_affected() != 1 {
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
                "SELECT enemy, encounter, loot,
                 ceil(extract(epoch FROM available_at - statement_timestamp()) * 1000)::bigint AS ms
             FROM @realm.enemy_claims
             WHERE encounter IS NOT NULL OR available_at > statement_timestamp()
             ORDER BY enemy",
                vec![],
            ))
            .await?;
        rows.iter()
            .map(|row| {
                if let Some(encounter) = column::<Option<Uuid>>(row, "encounter")? {
                    if !valid_uuid(encounter) {
                        return Err(Error::Corrupt);
                    }
                    Ok(EnemyClaim::Fighting {
                        encounter,
                        loot: decode(row)?,
                    })
                } else {
                    let millis = column::<i64>(row, "ms")?;
                    if !(1..=3_600_000).contains(&millis) {
                        return Err(Error::Corrupt);
                    }
                    Ok(EnemyClaim::Respawning {
                        enemy: enemy_id(row)?,
                        remaining: Duration::from_millis(
                            u64::try_from(millis).map_err(|_| Error::Corrupt)?,
                        ),
                    })
                }
            })
            .collect()
    }
}
