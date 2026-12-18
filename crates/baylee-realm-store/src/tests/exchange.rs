use super::{Character, ConnectionTrait, Error, Store, Uuid, character, isolated, next};
use baylee_world_protocol::{
    Item::{Band, Boots, Charm},
    TradeSide,
};

async fn party(db: &Store) -> [(String, Character); 2] {
    // The proposer sorts last by owner, and has other gear equipped.
    let mut seats = [("d".repeat(64), character()), ("a".repeat(64), character())];
    seats[0].1.inventory.insert(0, Charm);
    seats[1].1.inventory.push(Boots);
    for (owner, c) in &seats {
        db.save(owner, c).await.unwrap();
    }
    seats
}

#[tokio::test]
async fn confirmation_checks_both_snapshots_and_preserves_every_other_field() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        let mut stale = second.clone();
        stale.gold += 1;
        assert_eq!(
            db.exchange((&a, &first), (&b, &stale), Charm, Boots).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            db.exchange((&a, &first), (&a, &first), Charm, Boots).await,
            Err(Error::Invalid)
        );
        assert_eq!(
            db.exchange((&a, &first), (&b, &second), Charm, Charm).await,
            Err(Error::Invalid)
        );
        let mut left = next(&first);
        let mut right = next(&second);
        left.inventory = vec![Boots, Band];
        right.inventory = vec![Band, Charm];
        let result = db.exchange((&a, &first), (&b, &second), Charm, Boots).await;
        assert_eq!(result, Ok((left.clone(), right.clone())));
        assert_eq!(
            db.exchange((&a, &first), (&b, &second), Charm, Boots).await,
            Err(Error::Conflict)
        );
        assert_eq!(db.load(&a).await, Ok(Some(left)));
        assert_eq!(db.load(&b).await, Ok(Some(right)));
    })
    .await;
}

#[tokio::test]
async fn neither_side_can_offer_missing_or_equipped_gear_or_acquire_a_duplicate() {
    isolated(|db| async move {
        let [(a, first), (b, mut second)] = party(&db).await;
        for (inventory, equipped) in [
            (vec![Band], vec![Band]),
            (vec![Band, Boots], vec![Boots]),
            (vec![Band, Boots, Charm], vec![Band]),
        ] {
            second = Character {
                inventory,
                equipped,
                ..next(&second)
            };
            db.save(&b, &second).await.unwrap();
            assert_eq!(
                db.exchange((&a, &first), (&b, &second), Charm, Boots).await,
                Err(Error::Invalid)
            );
            assert_eq!(
                db.exchange((&b, &second), (&a, &first), Boots, Charm).await,
                Err(Error::Invalid)
            );
            assert_eq!(db.load(&a).await, Ok(Some(first.clone())));
            assert_eq!(db.load(&b).await, Ok(Some(second.clone())));
        }
    })
    .await;
}

#[tokio::test]
async fn one_missing_or_reserved_member_blocks_the_whole_exchange() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        db.erase(&b).await.unwrap();
        assert_eq!(
            db.exchange((&a, &first), (&b, &second), Charm, Boots).await,
            Err(Error::Conflict)
        );
        db.save(&b, &second).await.unwrap();
        db.reserve(Uuid::now_v7(), std::slice::from_ref(&b))
            .await
            .unwrap();
        assert_eq!(
            db.exchange((&a, &first), (&b, &second), Charm, Boots).await,
            Err(Error::Conflict)
        );
        assert_eq!(db.load(&a).await, Ok(Some(first)));
        assert_eq!(db.load(&b).await, Ok(Some(second)));
    })
    .await;
}

#[tokio::test]
async fn recipient_write_failure_rolls_back_the_proposers_inventory_and_gold() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        // A temporary constraint on the isolated fixture lets the first
        // UPDATE pass and deliberately rejects the second one.
        db.db
            .execute_unprepared(&db.sql(
                "ALTER TABLE @realm.characters ADD CONSTRAINT fixture_failure
             CHECK (owner <> repeat('a',64) OR revision=1)",
            ))
            .await
            .map_err(|_| ())
            .unwrap();
        let bundle = TradeSide {
            item: Some(Charm),
            gold: 1,
        };
        assert_eq!(
            db.exchange((&a, &first), (&b, &second), bundle, Boots)
                .await,
            Err(Error::Unavailable)
        );
        assert_eq!(db.load(&a).await, Ok(Some(first)));
        assert_eq!(db.load(&b).await, Ok(Some(second)));
    })
    .await;
}

#[tokio::test]
async fn buying_and_selling_a_loose_item_transfers_exactly_the_price() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        let price = TradeSide::gold(second.gold);
        let (seller, buyer) = db
            .exchange((&a, &first), (&b, &second), Charm, price)
            .await
            .unwrap();
        assert_eq!((seller.gold, buyer.gold), (first.gold + second.gold, 0));
        assert!(!seller.can_give(Charm));
        assert!(buyer.can_give(Charm));
        assert_eq!(seller.equipped, first.equipped);
        assert_eq!(buyer.equipped, second.equipped);
        let (left, right) = db
            .exchange((&a, &seller), (&b, &buyer), price, Charm)
            .await
            .unwrap();
        assert_eq!((left.gold, right.gold), (first.gold, second.gold));
        assert!(left.can_give(Charm));
        assert!(!right.can_give(Charm));
        assert!(right.can_give(Boots));
        assert_eq!(db.load(&a).await, Ok(Some(left)));
        assert_eq!(db.load(&b).await, Ok(Some(right)));
    })
    .await;
}

#[tokio::test]
async fn a_gift_spending_the_entire_balance_can_commit_only_once() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        let gold = TradeSide::gold(first.gold);
        let nothing = TradeSide::default();
        let pair = tokio::join!(
            db.exchange((&a, &first), (&b, &second), gold, nothing),
            db.exchange((&a, &first), (&b, &second), gold, nothing),
        );
        assert!(matches!(
            pair,
            (Ok(_), Err(Error::Conflict)) | (Err(Error::Conflict), Ok(_))
        ));
        let mut left = next(&first);
        let mut right = next(&second);
        right.gold += left.gold;
        left.gold = 0;
        assert_eq!(db.load(&a).await, Ok(Some(left)));
        assert_eq!(db.load(&b).await, Ok(Some(right)));
    })
    .await;
}

#[tokio::test]
async fn malformed_or_unfunded_terms_and_overflow_cannot_change_either_checkpoint() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        let coin = TradeSide::gold(1);
        let nothing = TradeSide::default();
        for (give, receive) in [
            (nothing, nothing),
            (nothing, coin),
            (coin, coin),
            (TradeSide::gold(first.gold + 1), Boots.into()),
            (Charm.into(), TradeSide::gold(second.gold + 1)),
            (
                TradeSide {
                    item: Some(Charm),
                    gold: 1,
                },
                Charm.into(),
            ),
        ] {
            assert_eq!(
                db.exchange((&a, &first), (&b, &second), give, receive)
                    .await,
                Err(Error::Invalid)
            );
        }
        assert_eq!(db.load(&b).await, Ok(Some(second.clone())));
        let full = Character {
            gold: u32::MAX,
            ..next(&second)
        };
        db.save(&b, &full).await.unwrap();
        assert_eq!(
            db.exchange((&a, &first), (&b, &full), coin, Boots).await,
            Err(Error::Invalid)
        );
        assert_eq!(db.load(&a).await, Ok(Some(first)));
        assert_eq!(db.load(&b).await, Ok(Some(full)));
    })
    .await;
}

#[tokio::test]
async fn opposite_confirmations_commit_one_exchange() {
    isolated(|db| async move {
        let [(a, first), (b, second)] = party(&db).await;
        let pair = tokio::join!(
            db.exchange((&a, &first), (&b, &second), Charm, Boots),
            db.exchange((&b, &second), (&a, &first), Boots, Charm),
        );
        let (left, right) = match pair {
            (Ok(states), Err(Error::Conflict)) => states,
            (Err(Error::Conflict), Ok((right, left))) => (left, right),
            other => panic!("expected exactly one committed exchange, got {other:?}"),
        };
        assert_eq!(db.load(&a).await, Ok(Some(left)));
        assert_eq!(db.load(&b).await, Ok(Some(right)));
    })
    .await;
}

#[tokio::test]
async fn table_and_trade_cannot_use_the_same_checkpoint() {
    isolated(|db| async move {
        let seats = party(&db).await;
        let [(a, first), (b, second)] = &seats;
        let duel = Uuid::now_v7();
        let pair = tokio::join!(
            db.reserve_at(duel, &seats),
            db.exchange((a, first), (b, second), Charm, Boots),
        );
        match pair {
            (Ok(()), Err(Error::Conflict)) => {
                assert_eq!(db.load(a).await, Ok(Some(first.clone())));
                assert_eq!(db.load(b).await, Ok(Some(second.clone())));
            }
            (Err(Error::Conflict), Ok((left, right))) => {
                assert!(db.pending().await.unwrap().is_empty());
                assert_eq!(db.load(a).await, Ok(Some(left)));
                assert_eq!(db.load(b).await, Ok(Some(right)));
            }
            other => panic!("expected one successful claim on the checkpoint, got {other:?}"),
        }
    })
    .await;
}
