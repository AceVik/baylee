//! `POST /games/{game}/mana/compare` (`mana_compare_v1`,
//! `MANA-CLIENT-TESTPLAN.md` J6): kept only where the gateway collects,
//! only from the account that sat at the seat, bounded by its check, its
//! body size, its hourly allowance and the seat's share; forgotten with the
//! account; and never in the way of the payment stream beside it.

use crate::common;
use crate::e2e_record_export::{a_finished_game_told, stored};
use baylee_protocol::mana_compare::{MAX_BATCH_BYTES, MAX_SAMPLES_PER_SEAT, encode};
use common::{attach_agent, http, login};

const KEY: &str = "a training key of more than thirty-two characters";

/// A batch of `seat` with `samples` samples of 64 bytes each.
fn batch(seat: i64, samples: usize, mode: &str) -> String {
    let mut sample = b"MCS1".to_vec();
    sample.resize(64, 7);
    serde_json::json!({
        "contract": "mana_compare_v1",
        "client": {"build": "0.3.4 test", "planner": "mana-net", "planner_revision": 1},
        "model": "bmn2-w64r2-41736a02615aed96",
        "mode": mode,
        "format": 0,
        "seat": seat,
        "seats": 2,
        "counts": {
            "decisions": 3, "compared": 3, "disagreements": 1, "played_net": 3,
            "fallbacks": 0, "samples_dropped": 0, "outside": {}
        },
        "samples": vec![encode(&sample); samples],
    })
    .to_string()
}

fn kept(body: &str) -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(body).expect("json")["kept"].clone()
}

/// J6: a gateway without a training key keeps nothing: 404.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gateway_without_a_key_keeps_no_comparison() {
    let gw = common::spawn_gateway("mana-compare-off");
    let session = login(gw.port, "comparer", "Comparer");
    let path = baylee_protocol::mana_compare::path("019b0000-0000-7000-8000-000000000001");
    let (status, body) = http(gw.port, "POST", &path, Some(&session), &batch(0, 1, "net"));
    assert_eq!(status, 404, "{body}");
}

/// J6: who may send, what is refused, the seat's share of samples, the
/// account's hour, the account's deletion, and the payment stream beside
/// it all the while.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::too_many_lines, reason = "One table, its batches in order")]
async fn a_comparison_is_kept_for_its_seat_within_its_bounds() {
    let gw = common::spawn_gateway_with("mana-compare", &[("BAYLEE_TRAINING_KEY", KEY.to_owned())]);
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let session = login(port, "comparer", "ComparerOfMana");
    let other = login(port, "bystander", "NotSeated");
    let (game, _) = a_finished_game_told(port, &session).await;
    stored(&gw, &game).await;
    let seat = gw.scalar(&format!(
        "SELECT s.seat::bigint FROM game_record_seat s JOIN account a ON a.id = s.account_id \
         WHERE s.game_id = '{game}' AND a.username = 'comparer'"
    ));
    let path = baylee_protocol::mana_compare::path(&game);
    let rows = || {
        gw.scalar(&format!(
            "SELECT count(*) FROM mana_compare WHERE game_id = '{game}'"
        ))
    };
    // Every batch the seated account sends below counts against its 30 an
    // hour, the refused ones included (the allowance is asked first). The
    // body over 48 KiB may be refused before the allowance is asked (axum's
    // body limit), so another account sends it.
    let mut sent = 0;

    let (status, _) = http(port, "POST", &path, None, &batch(seat, 1, "net"));
    assert_eq!(status, 401, "no session, no comparison");
    let (status, body) = http(port, "POST", &path, Some(&other), &batch(seat, 1, "net"));
    assert_eq!(status, 403, "an account that sat nowhere: {body}");
    let (status, body) = http(
        port,
        "POST",
        &path,
        Some(&session),
        &batch(1 - seat, 1, "net"),
    );
    sent += 1;
    assert_eq!(status, 403, "a seat the account did not sit at: {body}");
    let (status, body) = http(
        port,
        "POST",
        &path,
        Some(&session),
        &batch(seat, 1, "planner"),
    );
    sent += 1;
    assert_eq!(status, 400, "a mode of none: {body}");
    let extra = batch(seat, 1, "net").replacen('{', r#"{"account":"comparer","#, 1);
    let (status, body) = http(port, "POST", &path, Some(&session), &extra);
    sent += 1;
    assert_eq!(status, 400, "a field the contract does not name: {body}");
    let unreadable = batch(seat, 1, "net").replacen("TUNTM", "!!!!!", 1);
    assert_ne!(unreadable, batch(seat, 1, "net"), "the sample was spoilt");
    let (status, body) = http(port, "POST", &path, Some(&session), &unreadable);
    sent += 1;
    assert_eq!(status, 400, "a sample that is not base64: {body}");
    let mut big = batch(seat, 8, "net");
    big.insert_str(1, &format!(r#""pad":"{}","#, "x".repeat(MAX_BATCH_BYTES)));
    let (status, _) = http(port, "POST", &path, Some(&other), &big);
    assert_eq!(status, 413, "over 48 KiB");
    assert_eq!(rows(), 0, "nothing refused was kept");

    // A refusal here leaves the payment stream alone.
    let payment = format!(
        r#"{{"contract":"mana_payment_v1","seat":{seat},"from":0,
            "client":{{"build":"0.3.4 test","planner":"mana-net","planner_revision":1}},
            "lines":[{{"kind":"stray","t":10,"source":7,"tap":"intrinsic","color":null,"second":null,"n":null}}]}}"#
    );
    let (status, body) = http(
        port,
        "POST",
        &baylee_protocol::mana::path(&game),
        Some(&session),
        &payment,
    );
    assert_eq!(
        status, 200,
        "the payment stream after refused comparisons: {body}"
    );

    // Kept, to the seat's share of samples: 25 batches of 8 are 200.
    let per_batch = 8;
    let batches = usize::try_from(MAX_SAMPLES_PER_SEAT).expect("a count") / per_batch;
    for at in 0..batches {
        let (status, body) = http(
            port,
            "POST",
            &path,
            Some(&session),
            &batch(seat, per_batch, "net"),
        );
        sent += 1;
        assert_eq!(
            (status, kept(&body)),
            (200, per_batch.into()),
            "batch {at}: {body}"
        );
    }
    assert_eq!(rows(), i64::try_from(batches).expect("a few"));
    let key = gw.text(&format!(
        "SELECT player_key FROM mana_compare WHERE game_id = '{game}' LIMIT 1"
    ));
    assert_eq!(key.len(), 64, "a pseudonymous key: {key}");
    let account_id = gw.text("SELECT id::text FROM account WHERE username = 'comparer'");
    assert!(!key.contains(&account_id));
    // The 201st sample of the seat.
    let (status, body) = http(
        port,
        "POST",
        &path,
        Some(&session),
        &batch(seat, 1, "heuristic"),
    );
    sent += 1;
    assert_eq!(status, 409, "the seat's share is full: {body}");
    assert_eq!(rows(), i64::try_from(batches).expect("a few"));
    // The account's 30 of the hour are spent: the 31st is refused before
    // anything is read.
    assert_eq!(sent, 30);
    let (status, body) = http(port, "POST", &path, Some(&session), &batch(seat, 0, "net"));
    assert_eq!(status, 429, "the 31st batch of the hour: {body}");
    // And still the payment stream takes the account's next batch.
    let next = payment.replacen("\"from\":0", "\"from\":1", 1);
    let (status, body) = http(
        port,
        "POST",
        &baylee_protocol::mana::path(&game),
        Some(&session),
        &next,
    );
    assert_eq!(
        status, 200,
        "the payment stream after the comparison's 429: {body}"
    );

    // The deleted account's key leaves its comparisons.
    let (status, body) = http(port, "DELETE", "/account", Some(&session), "{}");
    assert!(
        (200..300).contains(&status),
        "the account is deleted: {status} {body}"
    );
    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM mana_compare WHERE game_id = '{game}' AND player_key IS NOT NULL"
        )),
        0,
        "a deleted account's key is forgotten"
    );
    assert_eq!(
        rows(),
        i64::try_from(batches).expect("a few"),
        "the rows stay, keyless"
    );
}

/// J6: the seat's share of batches (`MAX_BATCHES_PER_SEAT`): the 41st is
/// full. Over HTTP the account's 30 an hour come first, so the store is
/// asked directly, with the caps the route hands it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seats_share_of_batches_is_forty() {
    use baylee_db::mana_compare::{Kept, Row, keep};
    use baylee_protocol::mana_compare::{MAX_BATCHES_PER_SEAT, MAX_SAMPLES_PER_SEAT};
    let gw = common::spawn_gateway_with(
        "mana-compare-cap",
        &[("BAYLEE_TRAINING_KEY", KEY.to_owned())],
    );
    let _agent = attach_agent(&gw).await;
    let session = login(gw.port, "capped", "CappedSeat");
    let (game, _) = a_finished_game_told(gw.port, &session).await;
    stored(&gw, &game).await;
    let db = sea_orm::Database::connect(gw.database_url())
        .await
        .expect("the gateway's database");
    let row = Row {
        seat: 0,
        player_key: "0".repeat(64),
        terms: None,
        client: r#"{"build":"t","planner":"mana-net","planner_revision":1}"#.into(),
        model: "bmn2-w64r2-41736a02615aed96".into(),
        mode: "net".into(),
        format: Some(0),
        seats: 2,
        counts: r#"{"decisions":1}"#.into(),
        samples: "[]".into(),
        n_samples: 0,
    };
    for at in 0..MAX_BATCHES_PER_SEAT {
        let kept = keep(&db, &game, &row, MAX_BATCHES_PER_SEAT, MAX_SAMPLES_PER_SEAT)
            .await
            .expect("the store answers");
        assert_eq!(kept, Kept::Kept, "batch {at}");
    }
    let kept = keep(&db, &game, &row, MAX_BATCHES_PER_SEAT, MAX_SAMPLES_PER_SEAT)
        .await
        .expect("the store answers");
    assert_eq!(kept, Kept::Full, "the 41st batch of the seat");
}
