use super::{
    Character, ConnectionTrait, Error, Store, Uuid, Zone, character, endpoint, isolated, next,
};
use baylee_world_protocol::{
    BAG_SIZE, Item, MARKET_LIMIT, MARKET_MAX_PRICE, MARKET_OWN_LIMIT,
    MarketCommand::{self, Browse, Buy, Cancel, Collect, ListCard, ListGear},
    MarketView, Prize, decks,
};

fn goods(price: u16) -> MarketCommand {
    ListGear {
        slot: 0,
        item: Item::Beeswax,
        price,
    }
}

async fn seller(db: &Store, owner: &str, count: usize) -> Character {
    let mut hero = character();
    for _ in 0..count {
        assert!(hero.grant(Item::Beeswax));
    }
    db.save(owner, &hero).await.unwrap();
    hero
}

async fn browse(db: &Store, owner: &str, hero: &Character) -> MarketView {
    let (unchanged, book) = db.market(owner, hero, Browse).await.unwrap();
    assert_eq!(unchanged, *hero);
    assert!(book.valid());
    book
}

#[tokio::test]
async fn both_starhaven_districts_share_the_book_but_outdoor_saves_cannot_trade() {
    isolated(|db| async move {
        let owner = "a".repeat(64);
        let mut hero = seller(&db, &owner, 1).await;
        let (listed, book) = db.market(&owner, &hero, goods(5)).await.unwrap();
        hero = listed;
        for zone in Zone::ALL {
            hero = Character {
                zone,
                ..next(&hero)
            };
            db.save(&owner, &hero).await.unwrap();
            if matches!(zone, Zone::Town | Zone::Capital | Zone::Harbor) {
                assert_eq!(browse(&db, &owner, &hero).await, book);
            } else {
                assert_eq!(db.market(&owner, &hero, Browse).await, Err(Error::Invalid));
                let forged = Character {
                    zone: Zone::Capital,
                    ..hero.clone()
                };
                assert_eq!(
                    db.market(&owner, &forged, Browse).await,
                    Err(Error::Conflict)
                );
            }
        }
    })
    .await;
}

#[tokio::test]
async fn one_purchase_credits_an_offline_frozen_hero_then_collects_exactly_once() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = seller(&db, &a, 2).await;
        let buyer = character();
        db.save(&b, &buyer).await.unwrap();
        let (listed, book) = db.market(&a, &first, goods(7)).await.unwrap();
        assert_eq!(listed.revision, first.revision + 1);
        assert_eq!(listed.bag[0].unwrap().count, 1);
        let offer = book.listings[0];
        assert_eq!(offer.prize, Prize::Gear(Item::Beeswax));
        assert!(offer.mine);
        assert!(!browse(&db, &b, &buyer).await.listings[0].mine);
        assert_eq!(db.market(&a, &first, goods(7)).await, Err(Error::Conflict));
        assert_eq!(
            db.market(&a, &listed, Buy(offer.id)).await,
            Err(Error::Invalid)
        );
        assert_eq!(
            db.market(&b, &buyer, Cancel(offer.id)).await,
            Err(Error::Conflict)
        );

        // A seller may have logged off or already committed their exact
        // snapshot to a duel while another player buys the offer.
        let duel = Uuid::now_v7();
        db.reserve_at(duel, &[(a.clone(), listed.clone())])
            .await
            .unwrap();
        let (paid, after) = db.market(&b, &buyer, Buy(offer.id)).await.unwrap();
        assert!(after.listings.is_empty());
        assert_eq!(after.proceeds, 0);
        assert!(paid.can_give(Item::Beeswax));
        assert_eq!(paid.gold, buyer.gold - 7);
        assert_eq!(
            db.market(&b, &paid, Buy(offer.id)).await,
            Err(Error::Conflict)
        );
        assert_eq!(db.market(&a, &listed, Collect).await, Err(Error::Conflict));
        assert_eq!(db.reserved(&a, duel).await.unwrap(), Some(listed.clone()));
        let settled = next(&listed);
        db.settle(
            duel,
            baylee_world_protocol::Outcome::Aborted,
            &[(a.clone(), settled.clone())],
        )
        .await
        .unwrap();

        let resumed = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(browse(&resumed, &a, &settled).await.proceeds, 7);
        let (rich, collected) = resumed.market(&a, &settled, Collect).await.unwrap();
        assert_eq!(collected.proceeds, 0);
        assert_eq!(rich.gold, settled.gold + 7);
        assert_eq!(
            resumed.market(&a, &settled, Collect).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            resumed.market(&a, &rich, Collect).await,
            Err(Error::Invalid)
        );
        assert_eq!(db.load(&a).await.unwrap(), Some(rich));
    })
    .await;
}

#[tokio::test]
async fn invalid_inventory_price_or_checkpoint_cannot_mint_an_offer() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = seller(&db, &a, 1).await;
        assert_eq!(db.market(&b, &first, goods(7)).await, Err(Error::Conflict));
        let changed = Character {
            gold: first.gold + 1,
            ..first.clone()
        };
        assert_eq!(
            db.market(&a, &changed, goods(7)).await,
            Err(Error::Conflict)
        );
        let away = Character {
            zone: Zone::Forest,
            ..character()
        };
        db.save(&b, &away).await.unwrap();
        assert_eq!(db.market(&b, &away, Browse).await, Err(Error::Invalid));
        for request in [
            goods(0),
            goods(MARKET_MAX_PRICE + 1),
            ListGear {
                slot: 1,
                item: Item::Beeswax,
                price: 1,
            },
            ListGear {
                slot: 0,
                item: Item::Band,
                price: 1,
            },
            ListGear {
                slot: 0,
                item: Item::TreetopVillage,
                price: 1,
            },
            ListCard { index: 1, price: 1 },
            ListCard {
                index: u16::MAX,
                price: 1,
            },
            Buy(Uuid::nil()),
            Cancel(Uuid::nil()),
        ] {
            assert_eq!(db.market(&a, &first, request).await, Err(Error::Invalid));
        }
        assert_eq!(browse(&db, &a, &first).await, MarketView::default());
        let (listed, book) = db
            .market(&a, &first, goods(MARKET_MAX_PRICE))
            .await
            .unwrap();
        let id = book.listings[0].id;
        let (recovered, empty) = db.market(&a, &listed, Cancel(id)).await.unwrap();
        assert_eq!(empty, MarketView::default());
        assert_eq!(recovered, next(&next(&first)));
        assert_eq!(
            db.market(&a, &recovered, Cancel(id)).await,
            Err(Error::Conflict)
        );
    })
    .await;
}

#[tokio::test]
async fn losing_a_race_for_the_last_copy_neither_charges_nor_awards_the_loser() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let c = "c".repeat(64);
        let first = seller(&db, &a, 1).await;
        let (seller, book) = db.market(&a, &first, goods(5)).await.unwrap();
        let order = Buy(book.listings[0].id);
        let left = character();
        let right = character();
        db.save(&b, &left).await.unwrap();
        db.save(&c, &right).await.unwrap();
        let both = tokio::join!(db.market(&b, &left, order), db.market(&c, &right, order));
        let (winner, loser) = match both {
            (Ok((won, _)), Err(Error::Conflict)) => (won, (&c, &right)),
            (Err(Error::Conflict), Ok((won, _))) => (won, (&b, &left)),
            other => panic!("only one purchase may commit: {other:?}"),
        };
        assert_eq!(winner.gold, 4);
        assert!(winner.can_give(Item::Beeswax));
        assert_eq!(db.load(loser.0).await.unwrap().as_ref(), Some(loser.1));
        assert_eq!(browse(&db, &a, &seller).await.proceeds, 5);
    })
    .await;
}

#[tokio::test]
async fn failed_payment_delivery_or_character_write_rolls_back_the_whole_transaction() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = seller(&db, &a, 1).await;
        let (seller, book) = db.market(&a, &first, goods(10)).await.unwrap();
        let order = Buy(book.listings[0].id);
        let poor = character();
        db.save(&b, &poor).await.unwrap();
        assert_eq!(db.market(&b, &poor, order).await, Err(Error::Invalid));
        let mut full = next(&poor);
        full.gold = 20;
        for _ in 0..BAG_SIZE {
            assert!(full.grant(Item::Boots));
        }
        db.save(&b, &full).await.unwrap();
        assert_eq!(db.market(&b, &full, order).await, Err(Error::Invalid));
        let mut ready = next(&full);
        assert!(ready.withdraw(0, Item::Boots, 1));
        db.save(&b, &ready).await.unwrap();
        db.db
            .execute_unprepared(
                &db.sql(
                    "ALTER TABLE @realm.characters ADD CONSTRAINT fixture CHECK (revision <= 3)",
                ),
            )
            .await
            .map_err(|_| ())
            .unwrap();
        assert_eq!(db.market(&b, &ready, order).await, Err(Error::Unavailable));
        assert_eq!(browse(&db, &a, &seller).await, book);
        assert_eq!(db.load(&b).await.unwrap(), Some(ready));
    })
    .await;
}

#[tokio::test]
async fn a_card_in_an_inactive_deck_is_protected_then_traded_as_one_extra_copy() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let mut hero = character();
        assert!(hero.grant_card(1));
        hero.decks[2] = decks::starter(0, false).unwrap().to_vec();
        hero.decks[2][1] += 1;
        db.save(&a, &hero).await.unwrap();
        let request = ListCard { index: 1, price: 2 };
        assert_eq!(db.market(&a, &hero, request).await, Err(Error::Invalid));
        let mut available = next(&hero);
        available.decks[2].clear();
        db.save(&a, &available).await.unwrap();
        let (listed, book) = db.market(&a, &available, request).await.unwrap();
        assert_eq!(book.listings[0].prize, Prize::Card(1));
        let buyer = character();
        db.save(&b, &buyer).await.unwrap();
        let (mut bought, _) = db
            .market(&b, &buyer, Buy(book.listings[0].id))
            .await
            .unwrap();
        assert_eq!(bought.gold, buyer.gold - 2);
        assert!(bought.sell_card(1));
        assert!(!bought.sell_card(1));
        assert_eq!(browse(&db, &a, &listed).await.proceeds, 2);
    })
    .await;
}

#[tokio::test]
async fn old_listings_remain_cancellable_and_erase_removes_goods_and_proceeds() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let mut hero = seller(&db, &a, MARKET_OWN_LIMIT + 1).await;
        for _ in 0..MARKET_OWN_LIMIT {
            hero = db.market(&a, &hero, goods(4)).await.unwrap().0;
        }
        assert_eq!(db.market(&a, &hero, goods(4)).await, Err(Error::Capacity));
        let owner_ids = browse(&db, &a, &hero).await.listings;
        // Fill the public window. The seller must still see older goods.
        let prize = serde_json::to_vec(&Prize::Gear(Item::Boots)).unwrap();
        let mut recent = Vec::new();
        for n in 0..(MARKET_LIMIT / MARKET_OWN_LIMIT) {
            let owner = format!("{n:064x}");
            let other = character();
            db.save(&owner, &other).await.unwrap();
            db.db
                .execute_raw(db.statement(
                    "INSERT INTO @realm.market_purses(hero) VALUES ($1)",
                    vec![other.id.into()],
                ))
                .await
                .map_err(|_| ())
                .unwrap();
            db.db
                .execute_raw(db.statement(
                    "INSERT INTO @realm.market_listings(id,seller,slot,prize,price)
                     SELECT pg_catalog.uuidv7(), $1, n, $2, 1
                     FROM pg_catalog.generate_series(1,5) AS s(n)",
                    vec![other.id.into(), prize.clone().into()],
                ))
                .await
                .map_err(|_| ())
                .unwrap();
            recent.push((owner, other));
        }
        let visible = browse(&db, &a, &hero).await.listings;
        assert_eq!(visible.len(), MARKET_LIMIT + MARKET_OWN_LIMIT);
        assert_eq!(visible[MARKET_LIMIT..], owner_ids);
        let (owner, customer) = recent.first().unwrap();
        let (buyer, _) = db
            .market(owner, customer, Buy(owner_ids[0].id))
            .await
            .unwrap();
        assert_eq!(browse(&db, &a, &hero).await.proceeds, 4);
        let (restored, _) = db.market(&a, &hero, Cancel(owner_ids[1].id)).await.unwrap();
        assert_eq!(restored.bag[0].unwrap().count, 2);
        db.erase(&a).await.unwrap();
        let query = db.statement(
            "SELECT hero FROM @realm.market_purses WHERE hero=$1",
            vec![hero.id.into()],
        );
        let row = db.db.query_one_raw(query).await.map_err(|_| ()).unwrap();
        assert!(row.is_none());
        assert_eq!(
            browse(&db, owner, &buyer).await.listings.len(),
            MARKET_LIMIT
        );
        assert_eq!(
            db.market(owner, &buyer, Buy(owner_ids[2].id)).await,
            Err(Error::Conflict)
        );
    })
    .await;
}
