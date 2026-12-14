//! One snapshot per character. The database guards both identities and the
//! compare-and-swap revision independently of the serialized gameplay state.

use super::{
    ConnectionTrait, Error, QueryResult, Statement, Store, Uuid, column, valid_owner, valid_uuid,
};
use baylee_world_protocol::{Character, HERO_LIMIT};

const MAX_SNAPSHOT: usize = 16 * 1024;

pub(super) struct Snapshot<'a> {
    pub owner: &'a str,
    pub bytes: Vec<u8>,
    id: Uuid,
    revision: i64,
    name_key: String,
}

impl<'a> Snapshot<'a> {
    pub fn new(owner: &'a str, character: &Character) -> Result<Self, Error> {
        if !valid_owner(owner) || !valid_uuid(character.id) || !character.valid() {
            return Err(Error::Invalid);
        }
        let revision = i64::try_from(character.revision).map_err(|_| Error::Invalid)?;
        let bytes = serde_json::to_vec(character).map_err(|_| Error::Invalid)?;
        if bytes.len() > MAX_SNAPSHOT {
            return Err(Error::Invalid);
        }
        Ok(Self {
            owner,
            bytes,
            id: character.id,
            revision,
            name_key: character.name.to_lowercase(),
        })
    }

    fn write(self, store: &Store, reservation: Option<Uuid>) -> Statement {
        let mut values = vec![
            self.owner.into(),
            self.id.into(),
            self.revision.into(),
            self.bytes.into(),
            self.name_key.into(),
        ];
        if self.revision == 1 && reservation.is_none() {
            values.push(
                i64::try_from(HERO_LIMIT)
                    .expect("small roster limit")
                    .into(),
            );
            return store.statement(
                "INSERT INTO @realm.characters(owner,id,revision,snapshot,name_key,slot)
                 SELECT $1::text,$2::uuid,$3::bigint,$4::bytea,$5::text,(count(*)+1)::smallint
                 FROM @realm.characters WHERE owner=$1::text
                 HAVING count(*) < $6::bigint AND count(reserved_by)=0
                    AND (count(*)=0 OR $5::text <> '')
                 ON CONFLICT DO NOTHING",
                values,
            );
        }
        values.push(reservation.into());
        store.statement(
            "UPDATE @realm.characters SET revision=$3, snapshot=$4, reserved_by=NULL
             WHERE owner=$1 AND id=$2 AND revision=$3::bigint-1
               AND name_key=$5 AND reserved_by IS NOT DISTINCT FROM $6",
            values,
        )
    }

    pub async fn persist(
        self,
        store: &Store,
        db: &impl ConnectionTrait,
        reservation: Option<Uuid>,
    ) -> Result<(), Error> {
        let changed = db.execute_raw(self.write(store, reservation)).await?;
        if changed.rows_affected() != 1 {
            return Err(Error::Conflict);
        }
        Ok(())
    }
}

pub(super) fn decode(row: &QueryResult) -> Result<Character, Error> {
    let bytes = column::<Vec<u8>>(row, "snapshot")?;
    if bytes.len() > MAX_SNAPSHOT {
        return Err(Error::Corrupt);
    }
    let character: Character = serde_json::from_slice(&bytes).map_err(|_| Error::Corrupt)?;
    if !valid_uuid(character.id)
        || !character.valid()
        || column::<String>(row, "name_key")? != character.name.to_lowercase()
        || column::<Uuid>(row, "id")? != character.id
        || column::<i64>(row, "revision")?
            != i64::try_from(character.revision).map_err(|_| Error::Corrupt)?
    {
        return Err(Error::Corrupt);
    }
    Ok(character)
}

impl Store {
    /// Fetch a single-character owner. Never guess which of several characters
    /// should receive an edit. Use [`Self::roster`] or [`Self::reserved`] instead.
    ///
    /// # Errors
    /// Invalid owner, ambiguous roster, unavailable database or invalid stored state.
    pub async fn load(&self, owner: &str) -> Result<Option<Character>, Error> {
        let mut rows = self.roster(owner).await?;
        if rows.len() > 1 {
            return Err(Error::Conflict);
        }
        Ok(rows.pop())
    }

    /// Read all of one authenticated owner's characters in slot order.
    /// This is private coordinator state, never a public projection.
    ///
    /// # Errors
    /// Invalid owner, unavailable database or inconsistent stored state.
    pub async fn roster(&self, owner: &str) -> Result<Vec<Character>, Error> {
        if !valid_owner(owner) {
            return Err(Error::Invalid);
        }
        let rows = self
            .db
            .query_all_raw(self.statement(
                "SELECT id, revision, snapshot, name_key FROM @realm.characters
             WHERE owner=$1 ORDER BY slot",
                vec![owner.into()],
            ))
            .await?;
        if rows.len() > HERO_LIMIT {
            return Err(Error::Corrupt);
        }
        rows.iter().map(decode).collect()
    }

    /// Recover exactly the character frozen for this owner's seat. The
    /// encounter index alone never confers access to another player's row.
    ///
    /// # Errors
    /// Invalid owner or encounter, unavailable database or invalid stored state.
    pub async fn reserved(&self, owner: &str, encounter: Uuid) -> Result<Option<Character>, Error> {
        if !valid_owner(owner) || !valid_uuid(encounter) {
            return Err(Error::Invalid);
        }
        self.db
            .query_one_raw(self.statement(
                "SELECT id, revision, snapshot, name_key FROM @realm.characters
                 WHERE owner=$1 AND reserved_by=$2",
                vec![owner.into(), encounter.into()],
            ))
            .await?
            .as_ref()
            .map(decode)
            .transpose()
    }

    /// Create at revision one or advance exactly one revision while unreserved.
    /// On an ambiguous failure reload the character before constructing a new edit.
    ///
    /// # Errors
    /// Invalid state, unavailable database, duplicate identity, stale write or active duel.
    pub async fn save(&self, owner: &str, character: &Character) -> Result<(), Error> {
        let snapshot = Snapshot::new(owner, character)?;
        if character.revision != 1 {
            return snapshot.persist(self, &self.db, None).await;
        }
        // Creation and erasure serialize per owner. Ordinary position writes
        // still need only their own row's compare-and-swap.
        let tx = self.transaction().await?;
        self.lock(&tx, &format!("roster/{owner}")).await?;
        snapshot.persist(self, &tx, None).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Remove the whole roster after the operator has revoked access. Repeating
    /// this on a missing roster succeeds. Settled receipts have no roster.
    ///
    /// # Errors
    /// Invalid owner, database failure or a live reservation. Finish or abort
    /// the authenticated encounter before retrying an erasure conflict.
    pub async fn erase(&self, owner: &str) -> Result<(), Error> {
        if !valid_owner(owner) {
            return Err(Error::Invalid);
        }
        let tx = self.transaction().await?;
        self.lock(&tx, &format!("roster/{owner}")).await?;
        self.lock(&tx, "guilds").await?;
        let rows = tx
            .query_all_raw(self.statement(
                "SELECT reserved_by IS NOT NULL AS busy
                 FROM @realm.characters WHERE owner=$1 ORDER BY slot FOR UPDATE",
                vec![owner.into()],
            ))
            .await?;
        for row in &rows {
            if column::<bool>(row, "busy")? {
                return Err(Error::Conflict);
            }
        }
        self.erase_guilds(&tx, owner).await?;
        tx.execute_raw(self.statement(
            "DELETE FROM @realm.characters WHERE owner=$1 AND reserved_by IS NULL",
            vec![owner.into()],
        ))
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
