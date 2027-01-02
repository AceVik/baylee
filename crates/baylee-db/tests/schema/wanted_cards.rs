//! What an account's decks at Central wait for: one row an account.
use super::{Account, Sandbox, an_account, count};
use baylee_db::wanted::{KEPT_DAYS, MOST, sweep, tell};
use sea_orm::{ConnectionTrait, EntityTrait};
use time::{Date, Duration, Month};

#[tokio::test]
async fn an_account_has_one_list_that_is_replaced_and_ends() {
    let sandbox = Sandbox::open("wanted_cards").await;
    let db = &sandbox.db;
    let account = an_account("one@example.invalid");
    let other = an_account("two@example.invalid");
    let (one, two) = (account.id.clone().unwrap(), other.id.clone().unwrap());
    Account::insert(account).exec(db).await.unwrap();
    Account::insert(other).exec(db).await.unwrap();
    let today = Date::from_calendar_date(2027, Month::January, 2).unwrap();
    let holds = async |what: &str| {
        count(
            db,
            &format!("SELECT 1 FROM wanted_cards WHERE account_id = '{one}' AND cards = '{what}'"),
        )
        .await
    };

    tell(db, one, &[7, 9], today).await.unwrap();
    assert_eq!(holds("{7,9}").await, 1);
    tell(db, one, &[9], today).await.unwrap();
    assert_eq!(
        holds("{9}").await,
        1,
        "the new list takes the old one's place"
    );
    assert_eq!(count(db, "SELECT 1 FROM wanted_cards").await, 1);

    // The store holds the bound even if a route forgets it.
    let many: Vec<u32> = (0..=u32::try_from(MOST).unwrap()).collect();
    assert!(tell(db, one, &many, today).await.is_err());
    assert!(tell(db, one, &[u32::MAX], today).await.is_err());
    assert_eq!(holds("{9}").await, 1, "a refused list changes nothing");
    tell(db, one, &many[1..], today).await.unwrap();

    tell(db, one, &[], today).await.unwrap();
    assert_eq!(count(db, "SELECT 1 FROM wanted_cards").await, 0);
    tell(db, one, &[], today).await.unwrap();

    // Renewed in time it stays, however old its first day is.
    tell(db, one, &[9], today).await.unwrap();
    tell(db, two, &[9], today).await.unwrap();
    let later = today + Duration::days(KEPT_DAYS);
    tell(db, two, &[9], later).await.unwrap();
    assert_eq!(sweep(db, later).await.unwrap(), 0);
    assert_eq!(sweep(db, later + Duration::days(1)).await.unwrap(), 1);
    assert_eq!(holds("{9}").await, 0);

    db.execute_unprepared(&format!("DELETE FROM account WHERE id = '{two}'"))
        .await
        .unwrap();
    assert_eq!(
        count(db, "SELECT 1 FROM wanted_cards").await,
        0,
        "it goes with its account"
    );
    sandbox.close().await;
}
