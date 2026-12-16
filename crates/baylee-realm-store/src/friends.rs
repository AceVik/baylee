//! One-way character bookmarks. Presence is resolved in memory.
use super::{ConnectionTrait, Error, Store, column, valid_owner, valid_uuid};
use baylee_world_protocol::{FRIEND_LIMIT, Friend, valid_chat};
use uuid::Uuid;

impl Store {
    /// Fetch only the authenticated character's private directory.
    ///
    /// # Errors
    /// Invalid identity, damaged rows or database failure.
    pub async fn friends(&self, owner: &str, hero: Uuid) -> Result<Vec<Friend>, Error> {
        if !valid_owner(owner) || !valid_uuid(hero) {
            return Err(Error::Invalid);
        }
        let limit = i64::try_from(FRIEND_LIMIT + 1).map_err(|_| Error::Invalid)?;
        let rows = self
            .db
            .query_all_raw(self.statement(
                "SELECT f.friend, f.name FROM @realm.friends f
                 JOIN @realm.characters c ON c.id=f.hero
                 WHERE c.owner=$1 AND f.hero=$2 ORDER BY f.friend LIMIT $3",
                vec![owner.into(), hero.into(), limit.into()],
            ))
            .await?;
        if rows.len() > FRIEND_LIMIT {
            return Err(Error::Invalid);
        }
        rows.iter()
            .map(|row| {
                let name: String = column(row, "name")?;
                if !valid_chat(&name) {
                    return Err(Error::Invalid);
                }
                Ok(Friend {
                    id: column(row, "friend")?,
                    name,
                    online: false,
                })
            })
            .collect()
    }

    /// Supply a verified public name to add a hero, or None to remove.
    ///
    /// # Errors
    /// Invalid identifiers, reservation, duplicate, full list or storage failure.
    pub async fn edit_friend(
        &self,
        owner: &str,
        hero: Uuid,
        friend: Uuid,
        name: Option<&str>,
    ) -> Result<(), Error> {
        if !valid_owner(owner)
            || !valid_uuid(hero)
            || !valid_uuid(friend)
            || hero == friend
            || name.is_some_and(|s| s.len() > 128 || !valid_chat(s))
        {
            return Err(Error::Invalid);
        }
        let tx = self.transaction().await?;
        let lock = self.statement(
            "SELECT id FROM @realm.characters
             WHERE owner=$1 AND id=$2 AND reserved_by IS NULL FOR UPDATE",
            vec![owner.into(), hero.into()],
        );
        tx.query_one_raw(lock).await?.ok_or(Error::Conflict)?;
        let statement = if let Some(name) = name {
            self.statement(
                "INSERT INTO @realm.friends(hero,friend,name)
                 SELECT $1,id,$3 FROM @realm.characters WHERE id=$2
                 AND (SELECT count(*) FROM @realm.friends WHERE hero=$1)<$4
                 ON CONFLICT DO NOTHING",
                vec![
                    hero.into(),
                    friend.into(),
                    name.into(),
                    i64::try_from(FRIEND_LIMIT)
                        .map_err(|_| Error::Invalid)?
                        .into(),
                ],
            )
        } else {
            self.statement(
                "DELETE FROM @realm.friends WHERE hero=$1 AND friend=$2",
                vec![hero.into(), friend.into()],
            )
        };
        if tx.execute_raw(statement).await?.rows_affected() != 1 {
            return Err(Error::Conflict);
        }
        tx.commit().await?;
        Ok(())
    }
}
