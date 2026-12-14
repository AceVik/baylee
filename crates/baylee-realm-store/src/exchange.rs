//! A confirmed offer exchanges one unequipped item per player. There is no
//! durable offer state. The coordinator checks consent and party membership.

use super::{
    ConnectionTrait, Error, Store,
    character::{Snapshot, decode},
    column, valid_owner,
};
use baylee_world_protocol::{Character, Item};

impl Store {
    /// Swap gear between the proposer and recipient, returning their next
    /// states in that order. Both inputs must be exact durable checkpoints.
    /// After an ambiguous commit reload both characters before making an offer.
    ///
    /// # Errors
    /// Invalid participants or items, missing or changed character, active
    /// reservation, corrupted snapshot or database failure.
    pub async fn exchange(
        &self,
        proposer: (&str, &Character),
        recipient: (&str, &Character),
        give: Item,
        receive: Item,
    ) -> Result<(Character, Character), Error> {
        if !valid_owner(proposer.0)
            || !valid_owner(recipient.0)
            || proposer.0 == recipient.0
            || proposer.1.id == recipient.1.id
            || give == receive
        {
            return Err(Error::Invalid);
        }

        // All multi-character operations lock in the same bytewise owner
        // order. Simultaneous offers can have opposite proposer order.
        let mut expected = [proposer, recipient];
        expected.sort_unstable_by_key(|(owner, _)| *owner);
        let tx = self.transaction().await?;
        let rows = tx
            .query_all_raw(self.statement(
                "SELECT owner, id, revision, snapshot, name_key FROM @realm.characters
                 WHERE ((owner=$1 AND id=$3) OR (owner=$2 AND id=$4)) AND reserved_by IS NULL
                 ORDER BY owner FOR UPDATE",
                vec![
                    proposer.0.into(),
                    recipient.0.into(),
                    proposer.1.id.into(),
                    recipient.1.id.into(),
                ],
            ))
            .await?;
        if rows.len() != expected.len() {
            return Err(Error::Conflict);
        }
        for (row, (owner, wanted)) in rows.iter().zip(expected) {
            if column::<String>(row, "owner")? != owner || decode(row)? != *wanted {
                return Err(Error::Conflict);
            }
        }
        let left = replace(proposer.1, give, receive)?;
        let right = replace(recipient.1, receive, give)?;
        for (owner, updated) in [(proposer.0, &left), (recipient.0, &right)] {
            Snapshot::new(owner, updated)?
                .persist(self, &tx, None)
                .await?;
        }
        tx.commit().await?;
        Ok((left, right))
    }
}

fn replace(current: &Character, give: Item, receive: Item) -> Result<Character, Error> {
    if current.equipped.contains(&give) || current.inventory.contains(&receive) {
        return Err(Error::Invalid);
    }
    let index = current
        .inventory
        .iter()
        .position(|&i| i == give)
        .ok_or(Error::Invalid)?;
    let mut next = current.clone();
    next.inventory[index] = receive;
    next.revision = current.revision.checked_add(1).ok_or(Error::Invalid)?;
    Ok(next)
}
