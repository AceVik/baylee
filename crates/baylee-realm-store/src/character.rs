//! One snapshot per owner. The database guards both identities and the
//! compare-and-swap revision independently of the serialized gameplay state.

use super::{
    ConnectionTrait, Error, QueryResult, Statement, Store, Uuid, column, valid_owner, valid_uuid,
};
use baylee_world_protocol::Character;

const MAX_SNAPSHOT: usize = 16 * 1024;

pub(super) struct Snapshot<'a> {
    pub owner: &'a str,
    pub bytes: Vec<u8>,
    id: Uuid,
    revision: i64,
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
        })
    }

    fn write(self, store: &Store, reservation: Option<Uuid>) -> Statement {
        let mut values = vec![
            self.owner.into(),
            self.id.into(),
            self.revision.into(),
            self.bytes.into(),
        ];
        if self.revision == 1 && reservation.is_none() {
            return store.statement(
                "INSERT INTO @realm.characters(owner,id,revision,snapshot)
                 VALUES($1,$2,$3,$4) ON CONFLICT DO NOTHING",
                values,
            );
        }
        values.push(reservation.into());
        store.statement(
            "UPDATE @realm.characters SET revision=$3, snapshot=$4, reserved_by=NULL
             WHERE owner=$1 AND id=$2 AND revision=$3::bigint-1
               AND reserved_by IS NOT DISTINCT FROM $5",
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
        || column::<Uuid>(row, "id")? != character.id
        || column::<i64>(row, "revision")?
            != i64::try_from(character.revision).map_err(|_| Error::Corrupt)?
    {
        return Err(Error::Corrupt);
    }
    Ok(character)
}

impl Store {
    /// Fetch the latest committed private snapshot, including during a duel.
    ///
    /// # Errors
    /// Invalid owner, unavailable database or invalid stored state.
    pub async fn load(&self, owner: &str) -> Result<Option<Character>, Error> {
        if !valid_owner(owner) {
            return Err(Error::Invalid);
        }
        self.db
            .query_one_raw(self.statement(
                "SELECT id, revision, snapshot FROM @realm.characters WHERE owner=$1",
                vec![owner.into()],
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
        Snapshot::new(owner, character)?
            .persist(self, &self.db, None)
            .await
    }

    /// Remove one character after the operator has revoked access. Repeating
    /// this on a missing character succeeds. Settled receipts have no roster.
    ///
    /// # Errors
    /// Invalid owner, database failure or a live reservation. Finish or abort
    /// the authenticated encounter before retrying an erasure conflict.
    pub async fn erase(&self, owner: &str) -> Result<(), Error> {
        if !valid_owner(owner) {
            return Err(Error::Invalid);
        }
        let tx = self.transaction().await?;
        let row = tx
            .query_one_raw(self.statement(
                "SELECT reserved_by IS NOT NULL AS busy
                 FROM @realm.characters WHERE owner=$1 FOR UPDATE",
                vec![owner.into()],
            ))
            .await?;
        if let Some(row) = row {
            if column::<bool>(&row, "busy")? {
                return Err(Error::Conflict);
            }
            tx.execute_raw(self.statement(
                "DELETE FROM @realm.characters WHERE owner=$1 AND reserved_by IS NULL",
                vec![owner.into()],
            ))
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
