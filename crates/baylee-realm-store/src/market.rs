//! An offer escrows a single copy. A purchase debits the buyer's checkpoint
//! and credits a separate purse so it never rewrites an offline seller or a
//! character frozen in an encounter. Only collection changes the seller's gold.

use super::{
    ConnectionTrait, DatabaseTransaction, Error, QueryResult, Store, Uuid,
    character::{Snapshot, decode},
    column, valid_owner, valid_uuid,
};
use baylee_world_protocol::{
    Character, Listing, MARKET_LIMIT, MARKET_MAX_PRICE, MARKET_OWN_LIMIT, MarketCommand,
    MarketView, Prize, Zone, decks,
};

fn listing(row: &QueryResult, hero: Uuid) -> Result<Listing, Error> {
    let bytes = column::<Vec<u8>>(row, "prize")?;
    let item = Listing {
        id: column(row, "id")?,
        mine: column::<Uuid>(row, "seller")? == hero,
        price: u16::try_from(column::<i32>(row, "price")?).map_err(|_| Error::Corrupt)?,
        prize: serde_json::from_slice(&bytes).map_err(|_| Error::Corrupt)?,
    };
    let valid_prize = match item.prize {
        Prize::Gear(item) => item.card().is_none(),
        Prize::Card(index) => usize::from(index) < decks::CARDS.len(),
    };
    if !valid_uuid(item.id) || !valid_prize || !(1..=MARKET_MAX_PRICE).contains(&item.price) {
        return Err(Error::Corrupt);
    }
    Ok(item)
}

impl Store {
    /// Apply one authenticated town market request against an exact checkpoint.
    /// Browsing leaves the character untouched. Each successful mutation
    /// advances the revision once. Reload on an uncertain commit before retrying.
    ///
    /// # Errors
    /// Invalid request or insufficient funds or space, full listing allowance,
    /// stale character or offer, active encounter, corruption or storage failure.
    pub async fn market(
        &self,
        owner: &str,
        current: &Character,
        command: MarketCommand,
    ) -> Result<(Character, MarketView), Error> {
        if current.zone != Zone::Town || !valid_owner(owner) || !valid_uuid(current.id) {
            return Err(Error::Invalid);
        }
        let tx = self.transaction().await?;
        let row = tx
            .query_one_raw(self.statement(
                "SELECT id, revision, snapshot, name_key FROM @realm.characters
             WHERE owner=$1 AND id=$2 AND reserved_by IS NULL FOR UPDATE",
                vec![owner.into(), current.id.into()],
            ))
            .await?
            .ok_or(Error::Conflict)?;
        let mut next = decode(&row)?;
        if next != *current {
            return Err(Error::Conflict);
        }
        let browse = matches!(command, MarketCommand::Browse);
        match command {
            MarketCommand::Browse => {}
            MarketCommand::ListGear { slot, item, price } => {
                if item.card().is_some() || !next.withdraw(slot, item, 1) {
                    return Err(Error::Invalid);
                }
                self.list_one(&tx, next.id, Prize::Gear(item), price)
                    .await?;
            }
            MarketCommand::ListCard { index, price } => {
                if !next.sell_card(index) {
                    return Err(Error::Invalid);
                }
                self.list_one(&tx, next.id, Prize::Card(index), price)
                    .await?;
            }
            MarketCommand::Buy(id) => self.take_listing(&tx, &mut next, id, true).await?,
            MarketCommand::Cancel(id) => self.take_listing(&tx, &mut next, id, false).await?,
            MarketCommand::Collect => self.collect_gold(&tx, &mut next).await?,
        }
        if !browse {
            next.revision = next.revision.checked_add(1).ok_or(Error::Invalid)?;
            Snapshot::new(owner, &next)?
                .persist(self, &tx, None)
                .await?;
        }
        let view = self.market_view(&tx, next.id).await?;
        tx.commit().await?;
        Ok((next, view))
    }

    async fn list_one(
        &self,
        tx: &DatabaseTransaction,
        hero: Uuid,
        prize: Prize,
        price: u16,
    ) -> Result<(), Error> {
        if !(1..=MARKET_MAX_PRICE).contains(&price) {
            return Err(Error::Invalid);
        }
        tx.execute_raw(self.statement(
            "INSERT INTO @realm.market_purses(hero) VALUES ($1) ON CONFLICT (hero) DO NOTHING",
            vec![hero.into()],
        ))
        .await?;
        // Only this character's owner can insert, serialized on the snapshot.
        // A concurrent purchase can only make an additional slot available.
        let slots = i32::try_from(MARKET_OWN_LIMIT).map_err(|_| Error::Invalid)?;
        let bytes = serde_json::to_vec(&prize).map_err(|_| Error::Invalid)?;
        let inserted = tx
            .execute_raw(self.statement(
                "INSERT INTO @realm.market_listings(id, seller, slot, prize, price)
                 SELECT $1, $2, n, $3, $4
                 FROM pg_catalog.generate_series(1, $5::integer) AS slots(n)
                 WHERE NOT EXISTS (
                    SELECT 1 FROM @realm.market_listings WHERE seller=$2 AND slot=n
                 )
                 ORDER BY n LIMIT 1",
                vec![
                    Uuid::now_v7().into(),
                    hero.into(),
                    bytes.into(),
                    i32::from(price).into(),
                    slots.into(),
                ],
            ))
            .await?;
        if inserted.rows_affected() != 1 {
            return Err(Error::Capacity);
        }
        Ok(())
    }

    async fn take_listing(
        &self,
        tx: &DatabaseTransaction,
        hero: &mut Character,
        id: Uuid,
        buy: bool,
    ) -> Result<(), Error> {
        if !valid_uuid(id) {
            return Err(Error::Invalid);
        }
        // Lock the purse before its listing, in the same order as erasure.
        // No seller checkpoint is needed. A second buyer sees no row at
        // DELETE even if their first statement saw the offer before a wait.
        let seller = if buy {
            let row = tx
                .query_one_raw(self.statement(
                    "SELECT hero FROM @realm.market_purses WHERE hero=(
                    SELECT seller FROM @realm.market_listings WHERE id=$1
                 ) FOR UPDATE",
                    vec![id.into()],
                ))
                .await?
                .ok_or(Error::Conflict)?;
            let seller: Uuid = column(&row, "hero")?;
            if seller == hero.id {
                return Err(Error::Invalid);
            }
            seller
        } else {
            hero.id
        };
        let row = tx
            .query_one_raw(self.statement(
                "DELETE FROM @realm.market_listings WHERE id=$1 AND seller=$2
             RETURNING id, seller, prize, price",
                vec![id.into(), seller.into()],
            ))
            .await?
            .ok_or(Error::Conflict)?;
        let offer = listing(&row, hero.id)?;
        let accepted = match offer.prize {
            Prize::Gear(item) => hero.grant(item),
            Prize::Card(index) => hero.grant_card(index),
        };
        if !accepted {
            return Err(Error::Invalid);
        }
        if buy {
            hero.gold = hero
                .gold
                .checked_sub(u32::from(offer.price))
                .ok_or(Error::Invalid)?;
            let sent = tx
                .execute_raw(self.statement(
                    "UPDATE @realm.market_purses SET proceeds=proceeds+$2::bigint
                 WHERE hero=$1 AND proceeds+$2::bigint <= 4294967295",
                    vec![seller.into(), i64::from(offer.price).into()],
                ))
                .await?;
            if sent.rows_affected() != 1 {
                return Err(Error::Invalid);
            }
        }
        Ok(())
    }

    async fn collect_gold(
        &self,
        tx: &DatabaseTransaction,
        hero: &mut Character,
    ) -> Result<(), Error> {
        let row = tx
            .query_one_raw(self.statement(
                "SELECT proceeds FROM @realm.market_purses WHERE hero=$1 AND proceeds>0 FOR UPDATE",
                vec![hero.id.into()],
            ))
            .await?
            .ok_or(Error::Invalid)?;
        let credit = u32::try_from(column::<i64>(&row, "proceeds")?).map_err(|_| Error::Corrupt)?;
        hero.gold = hero.gold.checked_add(credit).ok_or(Error::Invalid)?;
        tx.execute_raw(self.statement(
            "UPDATE @realm.market_purses SET proceeds=0 WHERE hero=$1",
            vec![hero.id.into()],
        ))
        .await?;
        Ok(())
    }

    async fn market_view(&self, tx: &DatabaseTransaction, hero: Uuid) -> Result<MarketView, Error> {
        // A single statement keeps proceeds and offers on the same side of
        // any simultaneous purchase. The union removes duplicates and keeps
        // the seller's oldest outstanding offers accessible for cancellation.
        let limit = i64::try_from(MARKET_LIMIT).map_err(|_| Error::Invalid)?;
        let rows = tx
            .query_all_raw(self.statement(
                "WITH offers AS (
                    (SELECT * FROM @realm.market_listings ORDER BY listed DESC LIMIT $2)
                    UNION
                    (SELECT * FROM @realm.market_listings WHERE seller=$1)
                 )
                 SELECT id, seller, prize, price, proceeds FROM (
                    SELECT COALESCE(
                        (SELECT proceeds FROM @realm.market_purses WHERE hero=$1), 0
                    ) AS proceeds
                 ) AS purse LEFT JOIN offers ON true ORDER BY listed DESC",
                vec![hero.into(), limit.into()],
            ))
            .await?;
        let first = rows.first().ok_or(Error::Corrupt)?;
        let mut view = MarketView {
            proceeds: u32::try_from(column::<i64>(first, "proceeds")?)
                .map_err(|_| Error::Corrupt)?,
            listings: Vec::with_capacity(rows.len()),
        };
        for row in &rows {
            if column::<Option<Uuid>>(row, "id")?.is_some() {
                view.listings.push(listing(row, hero)?);
            }
        }
        if !view.valid() {
            return Err(Error::Corrupt);
        }
        Ok(view)
    }
}
