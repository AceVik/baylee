//! A live roster is ordered by seat. After settlement only the digest remains.
use super::{
    ConnectionTrait, DatabaseTransaction, Error, MAX_PENDING, Store, Uuid,
    character::{Snapshot, decode},
    column, valid_owner, valid_uuid,
};
use baylee_world_engine::Loot;
use baylee_world_protocol::{Character, Outcome, PARTY_LIMIT};
use sha2::{Digest, Sha256};

fn valid_party(owners: &[String]) -> bool {
    (1..=PARTY_LIMIT).contains(&owners.len())
        && owners
            .iter()
            .enumerate()
            .all(|(i, owner)| valid_owner(owner) && !owners[..i].contains(owner))
}

impl Store {
    /// Freeze a party before requesting a host. Retries must name the same
    /// encounter and seat order. A resolved encounter cannot be reopened.
    /// Use [`Self::reserve_at`] when table setup depends on character state.
    ///
    /// # Errors
    /// Invalid input, unavailable character, competing duel, reused encounter,
    /// exhausted recovery capacity or database failure.
    pub async fn reserve(&self, encounter: Uuid, members: &[String]) -> Result<(), Error> {
        self.claim(encounter, members, vec![], None, false)
            .await?
            .commit()
            .await?;
        Ok(())
    }

    /// Freeze a party only if every durable snapshot still matches the table
    /// inputs, including position. Flush checkpoints before calling. On a lost
    /// acknowledgement, retry the same ID and inputs or inspect [`Self::pending`]
    /// and [`Self::load`] before proceeding.
    ///
    /// # Errors
    /// All [`Self::reserve`] errors, plus a conflict if any input is stale.
    pub async fn reserve_at(
        &self,
        encounter: Uuid,
        snapshots: &[(String, Character)],
    ) -> Result<(), Error> {
        self.freeze(encounter, snapshots, None, false).await
    }

    /// Reserve exactly two characters for a consensual, unscored practice duel.
    ///
    /// # Errors
    /// As for [`Self::reserve_at`], including a mismatching reservation mode.
    pub async fn reserve_duel_at(
        &self,
        encounter: Uuid,
        snapshots: &[(String, Character)],
    ) -> Result<(), Error> {
        if snapshots.len() != 2 {
            return Err(Error::Invalid);
        }
        self.freeze(encounter, snapshots, None, true).await
    }

    /// Read the durable settlement mode, including after a coordinator restart.
    ///
    /// # Errors
    /// Unknown or closed reservation, corrupt mode or database failure.
    pub async fn is_duel(&self, encounter: Uuid) -> Result<bool, Error> {
        let row = self
            .db
            .query_one_raw(self.statement(
                "SELECT duel FROM @realm.encounters WHERE id=$1 AND receipt IS NULL",
                vec![encounter.into()],
            ))
            .await?
            .ok_or(Error::Conflict)?;
        column(&row, "duel")
    }

    /// Reserve the enemy team, its single reward and all players atomically.
    /// A retry must match both seat orders and the original reward, even
    /// after the world pack is replaced.
    ///
    /// # Errors
    /// All [`Self::reserve_at`] failures, invalid reward or unavailable enemy.
    pub async fn reserve_enemy_at(
        &self,
        encounter: Uuid,
        snapshots: &[(String, Character)],
        loot: Loot,
    ) -> Result<(), Error> {
        if !loot.valid() {
            return Err(Error::Invalid);
        }
        self.freeze(encounter, snapshots, Some(loot), false).await
    }

    async fn freeze(
        &self,
        encounter: Uuid,
        snapshots: &[(String, Character)],
        loot: Option<Loot>,
        duel: bool,
    ) -> Result<(), Error> {
        if !(1..=PARTY_LIMIT).contains(&snapshots.len()) {
            return Err(Error::Invalid);
        }
        // A frozen contact site has no separate region. The characters'
        // common zone determines its bounds, even after a content update.
        if let Some(reward) = loot {
            let zone = snapshots[0].1.zone;
            if snapshots.iter().any(|(_, hero)| hero.zone != zone)
                || reward.site.is_some_and(|at| !at.within(zone.radius()))
            {
                return Err(Error::Invalid);
            }
        }
        let members: Vec<_> = snapshots.iter().map(|(owner, _)| owner.clone()).collect();
        let ids = snapshots.iter().map(|(_, c)| c.id).collect();
        let tx = self.claim(encounter, &members, ids, loot, duel).await?;
        // The claim has locked the characters, or the existing reservation
        // whose row lock excludes settlement. A mismatch rolls back all seats.
        let rows = tx
            .query_all_raw(self.statement(
                "SELECT owner, id, revision, snapshot, name_key FROM @realm.characters
                 WHERE owner=ANY($1::text[]) AND reserved_by=$2
                 ORDER BY array_position($1::text[],owner)",
                vec![members.into(), encounter.into()],
            ))
            .await?;
        if rows.len() != snapshots.len() {
            return Err(Error::Corrupt);
        }
        for (row, (owner, expected)) in rows.iter().zip(snapshots) {
            if column::<String>(row, "owner")? != *owner || decode(row)? != *expected {
                return Err(Error::Conflict);
            }
        }
        tx.commit().await?;
        Ok(())
    }

    async fn claim(
        &self,
        encounter: Uuid,
        members: &[String],
        ids: Vec<Uuid>,
        loot: Option<Loot>,
        duel: bool,
    ) -> Result<DatabaseTransaction, Error> {
        if !valid_uuid(encounter) || !valid_party(members) {
            return Err(Error::Invalid);
        }
        let tx = self.transaction().await?;
        // Only admissions share this lock. Saves, settlement and recovery
        // proceed independently, even on a different coordinator connection.
        self.lock(&tx, "admit").await?;
        if let Some(row) = tx
            .query_one_raw(self.statement(
                "SELECT members, duel FROM @realm.encounters WHERE id=$1 FOR UPDATE",
                vec![encounter.into()],
            ))
            .await?
        {
            if column::<Option<Vec<String>>>(&row, "members")?.as_deref() != Some(members)
                || column::<bool>(&row, "duel")? != duel
                || self.reserved_loot(&tx, encounter).await? != loot
            {
                return Err(Error::Conflict);
            }
            return Ok(tx);
        }

        let limit = i64::try_from(MAX_PENDING).map_err(|_| Error::Schema)?;
        let admitted = tx
            .execute_raw(self.statement(
                "INSERT INTO @realm.encounters(id,members,duel)
                 SELECT $1,$2,$4 WHERE
                   (SELECT COUNT(*) FROM @realm.encounters WHERE receipt IS NULL) < $3",
                vec![
                    encounter.into(),
                    members.to_vec().into(),
                    limit.into(),
                    duel.into(),
                ],
            ))
            .await?;
        if admitted.rows_affected() != 1 {
            return Err(Error::Capacity);
        }
        if let Some(loot) = loot {
            self.claim_enemy(&tx, encounter, loot).await?;
        }
        // Lock in the same order as exchanges, independent of seat order.
        // Match the exact UUID at the owner's seat. The legacy owner-only
        // API is safe only when each owner has exactly one character.
        let claimed = tx
            .execute_raw(self.statement(
                "WITH available AS (
                     SELECT c.id FROM @realm.characters c
                     WHERE c.owner=ANY($2::text[]) AND c.reserved_by IS NULL
                       AND NOT EXISTS (
                           SELECT FROM @realm.characters other
                           WHERE other.owner=c.owner AND other.id<>c.id
                             AND (other.reserved_by IS NOT NULL OR cardinality($3::uuid[])=0)
                       )
                       AND (cardinality($3::uuid[])=0 OR
                            c.id=($3::uuid[])[array_position($2::text[], c.owner)])
                     ORDER BY c.owner FOR UPDATE
                 )
                 UPDATE @realm.characters c SET reserved_by=$1
                 FROM available a WHERE c.id=a.id",
                vec![encounter.into(), members.to_vec().into(), ids.into()],
            ))
            .await?;
        if claimed.rows_affected() != members.len() as u64 {
            return Err(Error::Conflict);
        }
        Ok(tx)
    }

    /// All unfinished encounters in UUID order, with their original seat order.
    ///
    /// # Errors
    /// Database failure or corrupt/oversized backlog. Never returns a truncated list.
    pub async fn pending(&self) -> Result<Vec<(Uuid, Vec<String>)>, Error> {
        let limit = i64::try_from(MAX_PENDING + 1).map_err(|_| Error::Schema)?;
        let rows = self
            .db
            .query_all_raw(self.statement(
                "SELECT id, members FROM @realm.encounters
                 WHERE receipt IS NULL ORDER BY id LIMIT $1",
                vec![limit.into()],
            ))
            .await?;
        if rows.len() > MAX_PENDING {
            return Err(Error::Corrupt);
        }
        rows.iter()
            .map(|row| {
                let id = column(row, "id")?;
                let members = column::<Vec<String>>(row, "members")?;
                if !valid_uuid(id) || !valid_party(&members) {
                    return Err(Error::Corrupt);
                }
                Ok((id, members))
            })
            .collect()
    }

    /// Commit a terminal outcome and the matching party's next snapshots in one
    /// transaction. The trusted coordinator computes rewards. Every owner must
    /// advance one revision, including on an abort with no gameplay changes.
    /// Retrying identical updates in any order succeeds without applying them twice.
    ///
    /// # Errors
    /// Active outcome, invalid snapshots, reused or missing encounter, incorrect
    /// membership, stale revision, conflicting receipt or database failure.
    pub async fn settle(
        &self,
        encounter: Uuid,
        result: Outcome,
        updates: &[(String, Character)],
    ) -> Result<(), Error> {
        if !valid_uuid(encounter) || !(1..=PARTY_LIMIT).contains(&updates.len()) {
            return Err(Error::Invalid);
        }
        let mut snapshots = updates
            .iter()
            .map(|(owner, character)| Snapshot::new(owner, character))
            .collect::<Result<Vec<_>, _>>()?;
        snapshots.sort_unstable_by_key(|s| s.owner);
        let receipt = settlement_digest(encounter, result, &snapshots, Receipt::Binary)?;
        let tx = self.transaction().await?;
        let row = tx
            .query_one_raw(self.statement(
                "SELECT members, receipt, duel FROM @realm.encounters WHERE id=$1 FOR UPDATE",
                vec![encounter.into()],
            ))
            .await?
            .ok_or(Error::Conflict)?;
        if let Some(stored) = column::<Option<Vec<u8>>>(&row, "receipt")? {
            // COMPAT(realm JSON records): old receipts cannot be rewritten
            // because the roster is erased on settlement. Check the original
            // hash only on a retry that failed the current digest check.
            if stored != receipt
                && stored != settlement_digest(encounter, result, &snapshots, Receipt::LegacyJson)?
            {
                return Err(Error::Conflict);
            }
            tx.commit().await?;
            return Ok(());
        }
        let mut members = column::<Vec<String>>(&row, "members")?;
        if !valid_party(&members) {
            return Err(Error::Corrupt);
        }
        members.sort_unstable();
        if !members
            .iter()
            .map(String::as_str)
            .eq(snapshots.iter().map(|s| s.owner))
        {
            return Err(Error::Conflict);
        }
        if column::<bool>(&row, "duel")? {
            self.check_duel(&tx, encounter, &snapshots).await?;
        }
        for snapshot in snapshots {
            snapshot.persist(self, &tx, Some(encounter)).await?;
        }
        self.release_enemy(&tx, encounter, result).await?;
        tx.execute_raw(self.statement(
            "UPDATE @realm.encounters SET receipt=$2, members=NULL, duel=false WHERE id=$1",
            vec![encounter.into(), receipt.into()],
        ))
        .await?;
        tx.commit().await?;
        Ok(())
    }

    // The coordinator cannot accidentally apply a future PvE reward or
    // penalty to either reserved player. Only the revision may advance.
    async fn check_duel(
        &self,
        tx: &DatabaseTransaction,
        encounter: Uuid,
        snapshots: &[Snapshot<'_>],
    ) -> Result<(), Error> {
        let rows = tx
            .query_all_raw(self.statement(
                "SELECT owner, id, revision, snapshot, name_key FROM @realm.characters
                 WHERE reserved_by=$1 ORDER BY owner",
                vec![encounter.into()],
            ))
            .await?;
        if rows.len() != 2 || snapshots.len() != 2 {
            return Err(Error::Corrupt);
        }
        for (row, next) in rows.iter().zip(snapshots) {
            let mut original = decode(row)?;
            original.revision = original.revision.checked_add(1).ok_or(Error::Invalid)?;
            if column::<String>(row, "owner")? != next.owner || &original != next.character {
                return Err(Error::Conflict);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Receipt {
    LegacyJson,
    Binary,
}

fn settlement_digest(
    encounter: Uuid,
    result: Outcome,
    snapshots: &[Snapshot<'_>],
    format: Receipt,
) -> Result<Vec<u8>, Error> {
    let tag = match result {
        Outcome::Active => return Err(Error::Invalid),
        Outcome::Victory => 1,
        Outcome::Defeat => 2,
        Outcome::Draw => 3,
        Outcome::Aborted => 4,
    };
    let mut digest = Sha256::new();
    digest.update(match format {
        Receipt::LegacyJson => b"baylee/realm/settle/v1",
        Receipt::Binary => b"baylee/realm/settle/v2",
    });
    digest.update(encounter.as_bytes());
    digest.update([tag]);
    for snapshot in snapshots {
        // Fixed-width owner digest and fixed-width snapshot digest.
        digest.update(snapshot.owner.as_bytes());
        digest.update(match format {
            Receipt::Binary => Sha256::digest(&snapshot.bytes),
            Receipt::LegacyJson => {
                Sha256::digest(serde_json::to_vec(snapshot.character).map_err(|_| Error::Invalid)?)
            }
        });
    }
    Ok(digest.finalize().to_vec())
}
