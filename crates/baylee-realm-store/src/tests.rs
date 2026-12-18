//! Every test owns a fresh schema on the local gate's PostgreSQL 18 instance.
mod binary;
mod duel;
mod enemy;
mod exchange;
mod guild;
mod market;
mod roster;

use super::{ConnectionTrait, Error, MAX_PENDING, Store, Uuid, schema::loopback};
use baylee_world_protocol::{Appearance, Character, Item, Outcome, Point, Zone};
use url::Url;

pub(super) fn endpoint() -> String {
    let url = std::env::var("DATABASE_URL").expect("the local PostgreSQL test fixture is required");
    let parsed = Url::parse(&url).unwrap();
    assert!(
        loopback(&parsed) && parsed.query().is_none(),
        "isolated loopback database required"
    );
    url
}

pub(super) async fn isolated<F: Future<Output = ()> + Send + 'static>(
    test: impl FnOnce(Store) -> F,
) {
    let schema = format!("t_realm_{}", Uuid::now_v7().simple());
    let url = endpoint();
    // Two simultaneous first boots must install just one schema history.
    let (a, b) = tokio::join!(Store::open(&url, &schema), Store::open(&url, &schema));
    let db = a.unwrap();
    let other = b.unwrap();
    other.db.close().await.map_err(|_| ()).unwrap();
    let run = tokio::spawn(test(db.clone())).await;
    db.db
        .execute_unprepared(&db.sql("DROP SCHEMA @realm CASCADE"))
        .await
        .map_err(|_| ())
        .unwrap();
    db.db.close().await.map_err(|_| ()).unwrap();
    if let Err(failure) = run {
        std::panic::resume_unwind(failure.into_panic());
    }
}

// Keep the migration history selected by the test and remove all tables
// it describes. The test can then reconstruct the matching old schema.
pub(super) async fn reset_fixture(db: &Store, versions: i32) {
    assert!(db.schema.starts_with("t_realm_"));
    db.db
        .execute_unprepared(&db.sql(
            "DROP TABLE @realm.friends, @realm.market_listings, @realm.market_purses,
                        @realm.guild_members, @realm.guilds, @realm.enemy_claims,
                        @realm.characters, @realm.encounters",
        ))
        .await
        .map_err(|_| ())
        .unwrap();
    db.db
        .execute_raw(db.statement(
            "DELETE FROM @realm.schema_version WHERE version > $1",
            vec![versions.into()],
        ))
        .await
        .map_err(|_| ())
        .unwrap();
}

pub(super) fn character() -> Character {
    Character {
        name: String::new(),
        decks: Default::default(),
        archived_decks: Default::default(),
        met: vec![],
        tale: vec![],
        id: Uuid::now_v7(),
        revision: 1,
        appearance: Appearance::default(),
        starter: 0,
        zone: Zone::Town,
        at: Point { x: 0, z: 40 },
        gold: 9,
        rpg: baylee_world_protocol::rpg::Rpg::default(),
        inventory: vec![Item::Band],
        equipped: vec![Item::Band],
        completed: vec![1],
        active: Some(2),
        won: false,
        earned: false,
        victories: 0,
        cards: vec![],
        bag: vec![],
        drops: vec![],
        portal: None,
    }
}

pub(super) fn next(old: &Character) -> Character {
    Character {
        revision: old.revision + 1,
        ..old.clone()
    }
}

#[tokio::test]
async fn friend_bookmarks_are_private_and_erased_in_both_directions() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = character();
        let second = character();
        db.save(&a, &first).await.unwrap();
        db.save(&b, &second).await.unwrap();
        let (x, y) = (first.id, second.id);
        assert_eq!(
            db.edit_friend(&b, x, y, Some("Rin")).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            db.edit_friend(&a, x, x, Some("Rin")).await,
            Err(Error::Invalid)
        );
        db.edit_friend(&a, x, y, Some("Rin")).await.unwrap();
        assert_eq!(db.friends(&a, x).await.unwrap()[0].id, y);
        assert!(db.friends(&b, x).await.unwrap().is_empty());
        assert!(db.friends(&b, y).await.unwrap().is_empty());
        db.edit_friend(&a, x, y, None).await.unwrap();
        assert!(db.friends(&a, x).await.unwrap().is_empty());
        db.edit_friend(&a, x, y, Some("Rin")).await.unwrap();
        db.edit_friend(&b, y, x, Some("Tom")).await.unwrap();
        db.erase(&b).await.unwrap();
        assert!(db.friends(&a, x).await.unwrap().is_empty());
    })
    .await;
}

#[tokio::test]
async fn both_character_identities_and_the_expected_revision_are_required() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = character();
        assert_eq!(db.load(&a).await, Ok(None));
        assert_eq!(db.save("bad", &first).await, Err(Error::Invalid));
        let mut malformed = first.clone();
        malformed.inventory.clear();
        assert_eq!(db.save(&a, &malformed).await, Err(Error::Invalid));
        assert_eq!(db.save(&a, &next(&first)).await, Err(Error::Conflict));
        db.save(&a, &first).await.unwrap();
        assert_eq!(db.save(&b, &first).await, Err(Error::Conflict));
        assert_eq!(db.save(&a, &character()).await, Err(Error::Conflict));
        assert_eq!(db.save(&a, &next(&character())).await, Err(Error::Conflict));
        let left = next(&first);
        let right = Character {
            gold: 18,
            ..next(&first)
        };
        let saves = tokio::join!(db.save(&a, &left), db.save(&a, &right));
        let winner = match saves {
            (Ok(()), Err(Error::Conflict)) => left,
            (Err(Error::Conflict), Ok(())) => right,
            other => panic!("expected exactly one committed write, got {other:?}"),
        };
        assert_eq!(db.load(&a).await.unwrap(), Some(winner));
        db.db
            .execute_unprepared(&db.sql("UPDATE @realm.characters SET revision=7"))
            .await
            .map_err(|_| ())
            .unwrap();
        assert_eq!(db.load(&a).await, Err(Error::Corrupt));
    })
    .await;
}

#[tokio::test]
async fn restart_recovers_the_exact_seats_and_no_unreserved_edits_can_race_a_duel() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let c = "c".repeat(64);
        let first = character();
        db.save(&a, &first).await.unwrap();
        let party = vec![b.clone(), a.clone()];
        let duel = Uuid::now_v7();
        assert_eq!(db.reserve(duel, &party).await, Err(Error::Conflict));
        assert!(db.pending().await.unwrap().is_empty());
        db.save(&b, &character()).await.unwrap();
        db.save(&c, &character()).await.unwrap();
        assert_eq!(
            db.reserve(duel, &[a.clone(), a.clone()]).await,
            Err(Error::Invalid)
        );
        assert_eq!(db.reserve(Uuid::nil(), &party).await, Err(Error::Invalid));
        db.reserve(duel, &party).await.unwrap();
        let restarted = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(restarted.pending().await, Ok(vec![(duel, party.clone())]));
        restarted.reserve(duel, &party).await.unwrap();
        assert_eq!(
            db.reserve(duel, &[a.clone(), b]).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            restarted.save(&a, &next(&first)).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            db.reserve(Uuid::now_v7(), &[a, c.clone()]).await,
            Err(Error::Conflict)
        );
        // A failed party reservation did not immobilize the other player.
        db.reserve(Uuid::now_v7(), &[c]).await.unwrap();
        assert_eq!(restarted.pending().await.unwrap().len(), 2);
    })
    .await;
}

#[tokio::test]
async fn fresh_connection_can_reconcile_lost_acks_and_reject_stale_table_inputs() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = character();
        let second = character();
        let duel = Uuid::now_v7();
        // Simulate losing the insert response. A competing write is rejected,
        // but the caller can reconcile the exact snapshot before continuing.
        db.save(&a, &first).await.unwrap();
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(fresh.save(&a, &first).await, Err(Error::Conflict));
        assert_eq!(fresh.load(&a).await, Ok(Some(first.clone())));
        fresh.save(&b, &second).await.unwrap();
        let mut seats = [(b.clone(), second.clone()), (a.clone(), first.clone())];
        seats[1].1.at.x += 1;
        assert_eq!(db.reserve_at(duel, &seats).await, Err(Error::Conflict));
        assert!(db.pending().await.unwrap().is_empty());
        // The rejected handoff did not leave any player frozen. A new
        // checkpoint can advance and makes the old revision obsolete.
        let newer = next(&second);
        fresh.save(&b, &newer).await.unwrap();
        seats[1].1 = first;
        assert_eq!(db.reserve_at(duel, &seats).await, Err(Error::Conflict));
        seats[0].1 = newer;
        db.reserve_at(duel, &seats).await.unwrap();
        let resumed = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(
            resumed.pending().await,
            Ok(vec![(duel, vec![b, a.clone()])])
        );
        resumed.reserve_at(duel, &seats).await.unwrap();
        seats[1].1.gold += 1;
        assert_eq!(resumed.reserve_at(duel, &seats).await, Err(Error::Conflict));
        seats[1].1.gold -= 1;
        let updates = seats.map(|(owner, c)| (owner, next(&c)));
        db.settle(duel, Outcome::Aborted, &updates).await.unwrap();
        assert!(resumed.pending().await.unwrap().is_empty());
        assert_eq!(resumed.load(&a).await, Ok(Some(updates[1].1.clone())));
    })
    .await;
}

#[tokio::test]
async fn settlement_is_all_or_nothing_and_only_the_same_payout_can_be_retried() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = character();
        let second = character();
        db.save(&a, &first).await.unwrap();
        db.save(&b, &second).await.unwrap();
        let party = vec![b.clone(), a.clone()];
        let duel = Uuid::now_v7();
        db.reserve(duel, &party).await.unwrap();
        let mut paid = vec![(a.clone(), next(&first)), (b.clone(), next(&second))];
        paid[0].1.gold += 12;
        paid[1].1.gold += 12;
        assert_eq!(
            db.settle(duel, Outcome::Active, &paid).await,
            Err(Error::Invalid)
        );
        assert_eq!(
            db.settle(duel, Outcome::Victory, &paid[..1]).await,
            Err(Error::Conflict)
        );
        let mut invalid = paid.clone();
        invalid[1].1.id = first.id;
        assert_eq!(
            db.settle(duel, Outcome::Victory, &invalid).await,
            Err(Error::Conflict)
        );
        assert_eq!(db.load(&a).await, Ok(Some(first)));
        assert_eq!(db.load(&b).await, Ok(Some(second)));
        assert_eq!(db.pending().await, Ok(vec![(duel, party.clone())]));
        let (one, two) = tokio::join!(
            db.settle(duel, Outcome::Victory, &paid),
            db.settle(duel, Outcome::Victory, &paid),
        );
        assert_eq!((one, two), (Ok(()), Ok(())));
        assert!(db.pending().await.unwrap().is_empty());
        let later = next(&paid[0].1);
        db.save(&a, &later).await.unwrap();
        paid.reverse();
        db.settle(duel, Outcome::Victory, &paid).await.unwrap();
        assert_eq!(db.load(&a).await, Ok(Some(later)));
        assert_eq!(db.load(&b).await, Ok(Some(paid[0].1.clone())));
        assert_eq!(db.reserve(duel, &party).await, Err(Error::Conflict));
        assert_eq!(
            db.settle(duel, Outcome::Draw, &paid).await,
            Err(Error::Conflict)
        );
        paid[0].1.gold += 1;
        assert_eq!(
            db.settle(duel, Outcome::Victory, &paid).await,
            Err(Error::Conflict)
        );
    })
    .await;
}

#[tokio::test]
async fn migration_detects_changed_history() {
    isolated(|db| async move {
        let corrupt = "UPDATE @realm.schema_version
                       SET digest=pg_catalog.decode(pg_catalog.repeat('aa',32),'hex')";
        db.db
            .execute_unprepared(&db.sql(corrupt))
            .await
            .map_err(|_| ())
            .unwrap();
        assert!(matches!(
            Store::open(&endpoint(), &db.schema).await,
            Err(Error::Schema)
        ));
    })
    .await;
}

#[tokio::test]
async fn full_queue_refuses_new_work_until_a_reservation_closes() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = character();
        db.save(&a, &first).await.unwrap();
        db.save(&b, &character()).await.unwrap();
        let duel = Uuid::now_v7();
        db.reserve(duel, std::slice::from_ref(&a)).await.unwrap();
        // Synthetic backlog, no gameplay activity needed to fill it.
        db.db
            .execute_raw(db.statement(
                "INSERT INTO @realm.encounters(id,members)
                 SELECT uuidv7(), ARRAY[lpad(i::text,64,'0')]
                 FROM generate_series(1,$1::integer) AS i",
                vec![i32::try_from(MAX_PENDING - 1).unwrap().into()],
            ))
            .await
            .map_err(|_| ())
            .unwrap();
        let another = Uuid::now_v7();
        assert_eq!(db.pending().await.unwrap().len(), MAX_PENDING);
        assert_eq!(
            db.reserve(another, std::slice::from_ref(&b)).await,
            Err(Error::Capacity)
        );
        db.settle(duel, Outcome::Aborted, &[(a, next(&first))])
            .await
            .unwrap();
        db.reserve(another, &[b]).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn erasure_respects_a_live_party_and_removes_only_the_requested_owner() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = character();
        let second = character();
        db.save(&a, &first).await.unwrap();
        db.save(&b, &second).await.unwrap();
        let encounter = Uuid::now_v7();
        db.reserve(encounter, &[a.clone(), b.clone()])
            .await
            .unwrap();
        assert_eq!(db.erase(&a).await, Err(Error::Conflict));
        assert_eq!(db.erase("not-an-owner").await, Err(Error::Invalid));
        assert_eq!(db.load(&a).await, Ok(Some(first.clone())));
        let updates = [(a.clone(), next(&first)), (b.clone(), next(&second))];
        db.settle(encounter, Outcome::Aborted, &updates)
            .await
            .unwrap();
        db.erase(&a).await.unwrap();
        db.erase(&a).await.unwrap();
        db.settle(encounter, Outcome::Aborted, &updates)
            .await
            .unwrap();
        assert_eq!(db.load(&a).await, Ok(None));
        assert_eq!(db.load(&b).await, Ok(Some(next(&second))));
        assert_eq!(db.save(&a, &next(&first)).await, Err(Error::Conflict));
    })
    .await;
}

#[tokio::test]
async fn four_seat_admission_and_a_competing_checkpoint_cannot_both_win() {
    isolated(|db| async move {
        let mut seats = ["d", "c", "a", "b"].map(|prefix| (prefix.repeat(64), character()));
        for (owner, c) in &seats {
            db.save(owner, c).await.unwrap();
        }
        let duel = Uuid::now_v7();
        let mut overfull = seats.to_vec();
        overfull.push(("e".repeat(64), character()));
        assert_eq!(db.reserve_at(duel, &overfull).await, Err(Error::Invalid));
        let checkpoint = next(&seats[2].1);
        let race = tokio::join!(
            db.reserve_at(duel, &seats),
            db.save(&seats[2].0, &checkpoint),
        );
        match race {
            (Ok(()), Err(Error::Conflict)) => {}
            (Err(Error::Conflict), Ok(())) => {
                assert!(db.pending().await.unwrap().is_empty());
                seats[2].1 = checkpoint;
                db.reserve_at(duel, &seats).await.unwrap();
            }
            other => panic!("expected exactly one committed write, got {other:?}"),
        }
        let updates = seats.map(|(owner, c)| (owner, next(&c)));
        let mut duplicated = updates.clone();
        duplicated[3] = updates[0].clone();
        assert_eq!(
            db.settle(duel, Outcome::Draw, &duplicated).await,
            Err(Error::Conflict)
        );
        db.settle(duel, Outcome::Draw, &updates).await.unwrap();
        for (owner, c) in updates {
            assert_eq!(db.load(&owner).await, Ok(Some(c)));
        }
    })
    .await;
}

#[tokio::test]
async fn competing_encounters_cannot_both_claim_an_owner() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let c = "c".repeat(64);
        for owner in [&a, &b, &c] {
            db.save(owner, &character()).await.unwrap();
        }
        let left = (Uuid::now_v7(), vec![a.clone(), b]);
        let right = (Uuid::now_v7(), vec![c, a]);
        let pair = tokio::join!(db.reserve(left.0, &left.1), db.reserve(right.0, &right.1));
        let winner = match pair {
            (Ok(()), Err(Error::Conflict)) => left,
            (Err(Error::Conflict), Ok(())) => right,
            other => panic!("expected exactly one reservation, got {other:?}"),
        };
        assert_eq!(db.pending().await, Ok(vec![winner]));
    })
    .await;
}
