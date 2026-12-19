//! The browser client's sign-ins (`browser_session`, migration 42): a secret
//! used once, the one before it once more, and a copy that ends the session.
use super::{Account, DatabaseConnection, EntityTrait, Sandbox, Set, Uuid, an_account};
use baylee_db::browser_sessions::{Turned, end, keep, sweep, turn};

const ID: [u8; 32] = [1; 32];

fn secret(n: u8) -> [u8; 32] {
    [n; 32]
}

async fn ida(db: &DatabaseConnection) -> Uuid {
    let account = an_account("ida@example.invalid");
    let Set(id) = account.id else { unreachable!() };
    Account::insert(account).exec(db).await.unwrap();
    id
}

#[tokio::test]
async fn a_secret_turns_and_a_replaced_one_ends_the_session() {
    let sandbox = Sandbox::open("browser_turn").await;
    let db = &sandbox.db;
    let account = ida(db).await.to_string();
    let later = time::OffsetDateTime::now_utc().unix_timestamp() + 3600;
    keep(db, &ID, &secret(10), &account, "sid-1", later)
        .await
        .unwrap();
    let good = Turned::Good {
        sid: "sid-1".into(),
        account: account.clone(),
        ends_at: later,
    };
    assert_eq!(turn(db, &ID, &secret(10), &secret(11)).await.unwrap(), good);
    // The answer that brought 11 was lost: 10 is taken once more, and 11 is
    // then nobody's.
    assert_eq!(turn(db, &ID, &secret(10), &secret(12)).await.unwrap(), good);
    assert_eq!(turn(db, &ID, &secret(12), &secret(13)).await.unwrap(), good);
    assert_eq!(
        turn(db, &[2; 32], &secret(13), &secret(14)).await.unwrap(),
        Turned::Unknown
    );
    assert_eq!(
        turn(db, &ID, &secret(11), &secret(14)).await.unwrap(),
        Turned::Reused {
            sid: "sid-1".into()
        }
    );
    assert_eq!(
        turn(db, &ID, &secret(13), &secret(14)).await.unwrap(),
        Turned::Unknown,
        "gone for the rightful holder too"
    );
    sandbox.close().await;
}

#[tokio::test]
async fn an_account_has_one_and_it_ends_with_time_sign_out_or_the_account() {
    let sandbox = Sandbox::open("browser_end").await;
    let db = &sandbox.db;
    let account = ida(db).await;
    let name = account.to_string();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    keep(db, &ID, &secret(10), &name, "sid-1", now + 3600)
        .await
        .unwrap();
    keep(db, &[2; 32], &secret(20), &name, "sid-2", now + 3600)
        .await
        .unwrap();
    assert_eq!(
        turn(db, &ID, &secret(10), &secret(11)).await.unwrap(),
        Turned::Unknown,
        "a later sign-in took its place"
    );
    assert_eq!(end(db, &[2; 32], &secret(99)).await.unwrap(), None);
    assert_eq!(
        end(db, &[2; 32], &secret(20)).await.unwrap().as_deref(),
        Some("sid-2")
    );
    keep(db, &ID, &secret(10), &name, "sid-3", now - 1)
        .await
        .unwrap();
    assert_eq!(
        turn(db, &ID, &secret(10), &secret(11)).await.unwrap(),
        Turned::Unknown,
        "run out"
    );
    assert_eq!(sweep(db).await.unwrap(), 1);
    keep(db, &ID, &secret(10), &name, "sid-4", now + 3600)
        .await
        .unwrap();
    Account::delete_by_id(account).exec(db).await.unwrap();
    assert_eq!(end(db, &ID, &secret(10)).await.unwrap(), None);
    sandbox.close().await;
}
