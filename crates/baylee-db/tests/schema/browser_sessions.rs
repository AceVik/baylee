//! The browser client's sign-ins (`browser_session`, migration 42): a secret
//! used once, the one before it once more, and a copy that ends the session.
use super::{Account, DatabaseConnection, EntityTrait, Sandbox, Set, Uuid, an_account};
use baylee_db::browser_sessions::{Digest, Turned, end, keep, stands, sweep, turn};
use sea_orm::ConnectionTrait;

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

/// The secret a first one turns into, as a gateway makes it: from the one
/// before and the number of turns, and from something only it knows.
fn after(before: u8) -> impl Fn(i64) -> Digest {
    move |turns| {
        [before
            .wrapping_mul(7)
            .wrapping_add(u8::try_from(turns).unwrap()); 32]
    }
}

/// The last turn was longer ago than two answers of one page are apart.
async fn a_while_passes(db: &DatabaseConnection) {
    db.execute_unprepared("UPDATE browser_session SET turned_at = turned_at - interval '11 s'")
        .await
        .unwrap();
}

#[tokio::test]
async fn a_secret_turns_and_a_replaced_one_is_refused() {
    let sandbox = Sandbox::open("browser_turn").await;
    let db = &sandbox.db;
    let account = ida(db).await.to_string();
    let later = time::OffsetDateTime::now_utc().unix_timestamp() + 3600;
    keep(db, &ID, &secret(10), &account, "sid-1", later)
        .await
        .unwrap();
    let good = |turns| Turned::Good {
        turns,
        sid: "sid-1".into(),
        account: account.clone(),
        ends_at: later,
    };
    let first = after(10)(1);
    assert_eq!(
        turn(db, &ID, &secret(10), after(10), |_| true)
            .await
            .unwrap(),
        good(1)
    );
    // The answer that brought the first was lost: 10 is taken once more, and
    // the first is then nobody's.
    a_while_passes(db).await;
    assert_eq!(
        turn(db, &ID, &secret(10), after(10), |_| true)
            .await
            .unwrap(),
        good(2)
    );
    assert_eq!(
        turn(db, &ID, &first, after(first[0]), |_| true)
            .await
            .unwrap(),
        Turned::Stale
    );
    let second = after(10)(2);
    assert_eq!(
        turn(db, &[2; 32], &second, after(second[0]), |_| true)
            .await
            .unwrap(),
        Turned::Unknown
    );
    assert_eq!(
        turn(db, &ID, &second, after(second[0]), |_| true)
            .await
            .unwrap(),
        good(3),
        "the holder of the current one goes on"
    );
    sandbox.close().await;
}

/// Two answers to one secret may reach the browser in either order, and it
/// keeps the cookie of the last: both have to name the same one.
#[tokio::test]
async fn a_secret_brought_twice_at_once_turns_once() {
    let sandbox = Sandbox::open("browser_twice").await;
    let db = &sandbox.db;
    let account = ida(db).await.to_string();
    let later = time::OffsetDateTime::now_utc().unix_timestamp() + 3600;
    keep(db, &ID, &secret(10), &account, "sid-1", later)
        .await
        .unwrap();
    let ten = secret(10);
    let (one, other) = tokio::join!(
        turn(db, &ID, &ten, after(10), |_| true),
        turn(db, &ID, &ten, after(10), |_| true)
    );
    let (one, other) = (one.unwrap(), other.unwrap());
    assert!(matches!(one, Turned::Good { turns: 1, .. }), "{one:?}");
    assert_eq!(one, other);
    // Once somebody used what the answer brought, whoever comes with the old
    // secret is a second holder, however soon.
    assert!(matches!(
        turn(db, &ID, &ten, after(10), |_| false).await.unwrap(),
        Turned::Good { turns: 2, .. }
    ));
    // A gateway that started since makes another secret of it, and says which.
    assert!(matches!(
        turn(db, &ID, &ten, after(11), |_| true).await.unwrap(),
        Turned::Good { turns: 3, .. }
    ));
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
        turn(db, &ID, &secret(10), after(10), |_| true)
            .await
            .unwrap(),
        Turned::Unknown,
        "a later sign-in took its place"
    );
    assert_eq!(end(db, &ID).await.unwrap(), None);
    assert!(stands(db, &[2; 32]).await.unwrap());
    assert_eq!(end(db, &[2; 32]).await.unwrap().as_deref(), Some("sid-2"));
    assert!(!stands(db, &[2; 32]).await.unwrap());
    keep(db, &ID, &secret(10), &name, "sid-3", now - 1)
        .await
        .unwrap();
    assert_eq!(
        turn(db, &ID, &secret(10), after(10), |_| true)
            .await
            .unwrap(),
        Turned::Unknown,
        "run out"
    );
    assert_eq!(sweep(db).await.unwrap(), 1);
    keep(db, &ID, &secret(10), &name, "sid-4", now + 3600)
        .await
        .unwrap();
    Account::delete_by_id(account).exec(db).await.unwrap();
    assert_eq!(end(db, &ID).await.unwrap(), None);
    sandbox.close().await;
}
