//! Guilds change infrequently. Serialize admission, succession and erasure
//! together, independently of position saves and encounter settlements.
use super::{ConnectionTrait, DatabaseTransaction, Error, Store, column, valid_owner, valid_uuid};
use baylee_world_protocol::{GUILD_LIMIT, Guild, GuildMember, valid_guild_name, valid_name};
use uuid::Uuid;

impl Store {
    /// Resolve a roster for one authenticated hero, in join order.
    /// Presence is assigned by the coordinator and never stored here.
    ///
    /// # Errors
    /// Invalid owner or character, corrupt membership or database failure.
    pub async fn guild(&self, owner: &str, hero: Uuid) -> Result<Option<Guild>, Error> {
        if !valid_owner(owner) || !valid_uuid(hero) {
            return Err(Error::Invalid);
        }
        let limit = i64::try_from(GUILD_LIMIT + 1).map_err(|_| Error::Invalid)?;
        let query = self.statement(
            "SELECT g.id, g.name, m.hero, m.name AS member_name
             FROM @realm.characters c JOIN @realm.guild_members mine ON c.id=mine.hero
             JOIN @realm.guilds g ON mine.guild=g.id JOIN @realm.guild_members m ON m.guild=g.id
             WHERE c.owner=$1 AND c.id=$2 ORDER BY m.joined LIMIT $3",
            vec![owner.into(), hero.into(), limit.into()],
        );
        let rows = self.db.query_all_raw(query).await?;
        let Some(first) = rows.first() else {
            return Ok(None);
        };
        let mut guild = Guild {
            id: column(first, "id")?,
            name: column(first, "name")?,
            members: Vec::with_capacity(rows.len()),
        };
        for row in &rows {
            guild.members.push(GuildMember {
                id: column(row, "hero")?,
                name: column(row, "member_name")?,
                online: false,
            });
        }
        if !guild.valid() || !guild.contains(hero) {
            return Err(Error::Corrupt);
        }
        Ok(Some(guild))
    }

    async fn guild_write(&self, owner: &str, hero: Uuid) -> Result<DatabaseTransaction, Error> {
        if !valid_owner(owner) || !valid_uuid(hero) {
            return Err(Error::Invalid);
        }
        let tx = self.transaction().await?;
        self.lock(&tx, "guilds").await?;
        tx.query_one_raw(self.statement(
            "SELECT id FROM @realm.characters
             WHERE owner=$1 AND id=$2 AND reserved_by IS NULL FOR UPDATE",
            vec![owner.into(), hero.into()],
        ))
        .await?
        .ok_or(Error::Conflict)?;
        Ok(tx)
    }

    async fn admit(
        &self,
        tx: &DatabaseTransaction,
        guild: Uuid,
        hero: Uuid,
        name: &str,
    ) -> Result<(), Error> {
        if !valid_name(name) {
            return Err(Error::Invalid);
        }
        let inserted = tx
            .execute_raw(self.statement(
                "INSERT INTO @realm.guild_members (hero,guild,name)
             VALUES ($1,$2,$3) ON CONFLICT DO NOTHING",
                vec![hero.into(), guild.into(), name.into()],
            ))
            .await?;
        if inserted.rows_affected() != 1 {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    /// Reserve a case-insensitive name and sign its first member atomically.
    ///
    /// # Errors
    /// Invalid names, taken name, prior membership, stale ownership or storage failure.
    pub async fn found_guild(
        &self,
        owner: &str,
        hero: Uuid,
        name: &str,
        title: &str,
    ) -> Result<Uuid, Error> {
        if !valid_guild_name(title) {
            return Err(Error::Invalid);
        }
        let tx = self.guild_write(owner, hero).await?;
        let id = Uuid::now_v7();
        let inserted = tx
            .execute_raw(self.statement(
                "INSERT INTO @realm.guilds (id,name,name_key)
             VALUES ($1,$2,$3) ON CONFLICT DO NOTHING",
                vec![id.into(), title.into(), title.to_lowercase().into()],
            ))
            .await?;
        if inserted.rows_affected() != 1 {
            return Err(Error::Conflict);
        }
        self.admit(&tx, id, hero, name).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Redeem a coordinator-verified invitation. The keeper must still hold the seal.
    ///
    /// # Errors
    /// Stale invitation, full guild, prior membership, invalid identity or storage failure.
    pub async fn join_guild(
        &self,
        owner: &str,
        hero: Uuid,
        name: &str,
        guild: Uuid,
        keeper: Uuid,
    ) -> Result<(), Error> {
        if !valid_uuid(guild) || !valid_uuid(keeper) {
            return Err(Error::Invalid);
        }
        let tx = self.guild_write(owner, hero).await?;
        let row = tx
            .query_one_raw(self.statement(
                "SELECT hero, count(*) OVER () AS members
             FROM @realm.guild_members WHERE guild=$1 ORDER BY joined LIMIT 1",
                vec![guild.into()],
            ))
            .await?
            .ok_or(Error::Conflict)?;
        if column::<Uuid>(&row, "hero")? != keeper {
            return Err(Error::Conflict);
        }
        if column::<i64>(&row, "members")?
            >= i64::try_from(GUILD_LIMIT).map_err(|_| Error::Invalid)?
        {
            return Err(Error::Capacity);
        }
        self.admit(&tx, guild, hero, name).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Relinquish this exact membership. The next oldest member succeeds.
    ///
    /// # Errors
    /// Invalid identity, stale membership, reservation or storage failure.
    pub async fn leave_guild(&self, owner: &str, hero: Uuid, guild: Uuid) -> Result<(), Error> {
        if !valid_uuid(guild) {
            return Err(Error::Invalid);
        }
        let tx = self.guild_write(owner, hero).await?;
        let deleted = tx
            .execute_raw(self.statement(
                "DELETE FROM @realm.guild_members WHERE hero=$1 AND guild=$2",
                vec![hero.into(), guild.into()],
            ))
            .await?;
        if deleted.rows_affected() != 1 {
            return Err(Error::Conflict);
        }
        tx.execute_raw(self.statement(
            "DELETE FROM @realm.guilds WHERE id=$1 AND NOT EXISTS
             (SELECT 1 FROM @realm.guild_members WHERE guild=$1)",
            vec![guild.into()],
        ))
        .await?;
        tx.commit().await?;
        Ok(())
    }

    // Character deletion cascades membership. First release any names
    // whose last surviving signatures all belong to the erased owner.
    pub(super) async fn erase_guilds(
        &self,
        tx: &DatabaseTransaction,
        owner: &str,
    ) -> Result<(), Error> {
        tx.execute_raw(self.statement(
            "DELETE FROM @realm.guilds g WHERE g.id IN
              (SELECT m.guild FROM @realm.guild_members m JOIN @realm.characters c ON c.id=m.hero WHERE c.owner=$1)
             AND NOT EXISTS (SELECT 1 FROM @realm.guild_members m JOIN @realm.characters c ON c.id=m.hero
                             WHERE m.guild=g.id AND c.owner<>$1)",
            vec![owner.into()],
        )).await?;
        Ok(())
    }
}
