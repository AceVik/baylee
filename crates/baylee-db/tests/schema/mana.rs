//! The mana streams of recorded games (`mana_stream`, `mana_line`,
//! migration 37): a stream is kept by line index without holes or doubles,
//! only for a seat its account sat at, goes with its record, and the
//! player's key is emptied by `forget_player`.
use super::{Account, EntityTrait, Sandbox, Set, Uuid, an_account};
use baylee_db::{mana, records};
use sea_orm::{ConnectionTrait, Statement};

fn opening(key: char) -> mana::Opening {
    let player_key: String = std::iter::repeat_n(key, 64).collect();
    mana::Opening {
        head: format!(
            r#"{{"contract":"mana_payment_v1","seat":1,"player":{{"key":"{player_key}","games_before":0,"seat_kind":"human"}}}}"#
        ),
        player_key,
    }
}

fn lines(range: std::ops::Range<u32>) -> Vec<String> {
    range
        .map(|i| format!(r#"{{"kind":"stray","t":{i},"source":{i},"tap":"intrinsic","color":null,"second":null,"n":{i}}}"#))
        .collect()
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // one stream through every case, top to bottom
async fn a_stream_is_kept_by_index_without_holes_or_doubles() {
    let sandbox = Sandbox::open("mana_streams").await;
    let db = &sandbox.db;
    let account = an_account("mana@example.invalid");
    let Set(account_id) = account.id else {
        unreachable!()
    };
    Account::insert(account).exec(db).await.unwrap();
    let earlier = Uuid::now_v7().to_string();
    records::open(db, &earlier, &[records::Seat::played_by(account_id)])
        .await
        .unwrap();
    let game = Uuid::now_v7().to_string();
    records::open(
        db,
        &game,
        &[
            records::Seat::default(),
            records::Seat::played_by(account_id),
        ],
    )
    .await
    .unwrap();

    assert!(mana::seated(db, &game, 1, account_id).await.unwrap());
    assert!(!mana::seated(db, &game, 0, account_id).await.unwrap());
    assert!(!mana::seated(db, &game, 1, Uuid::now_v7()).await.unwrap());
    assert_eq!(mana::games_before(db, &game, account_id).await.unwrap(), 1);
    assert_eq!(
        mana::games_before(db, &earlier, account_id).await.unwrap(),
        0
    );

    assert_eq!(mana::kept(db, &game, 1).await.unwrap(), None);
    assert_eq!(
        mana::keep(db, &game, 1, None, 0, &lines(0..2))
            .await
            .unwrap(),
        mana::Kept::NoStream,
        "no line without a head"
    );
    let open = opening('a');
    assert_eq!(
        mana::keep(db, &game, 1, Some(&open), 0, &lines(0..2))
            .await
            .unwrap(),
        mana::Kept::Lines(2)
    );
    assert_eq!(
        mana::keep(db, &game, 1, Some(&opening('b')), 1, &lines(1..4))
            .await
            .unwrap(),
        mana::Kept::Lines(4),
        "a batch overlapping the kept lines adds only the new ones, and a second opening changes nothing"
    );
    assert_eq!(
        mana::keep(db, &game, 1, None, 6, &lines(6..7))
            .await
            .unwrap(),
        mana::Kept::Gap(4),
        "a batch past the end is refused whole"
    );
    assert_eq!(
        mana::keep(db, &game, 1, None, 0, &lines(0..4))
            .await
            .unwrap(),
        mana::Kept::Lines(4),
        "a batch sent again keeps nothing twice"
    );
    assert!(
        mana::keep(db, &game, 1, None, 4, &["not json".to_owned()])
            .await
            .is_err(),
        "a line is JSON or nothing"
    );
    assert_eq!(mana::kept(db, &game, 1).await.unwrap(), Some(4));

    let streams = mana::streams_of(db, &game).await.unwrap();
    assert_eq!(streams.len(), 1);
    assert_eq!(streams[0].seat, 1);
    assert_eq!(streams[0].lines.len(), 4);
    assert!(
        streams[0].lines[3].contains(r#""t": 3"#),
        "{:?}",
        streams[0].lines
    );
    assert!(
        streams[0].head.contains(&"a".repeat(64)),
        "the first opening holds"
    );

    assert_eq!(mana::forget_player(db, &"a".repeat(64)).await.unwrap(), 1);
    let head = &mana::streams_of(db, &game).await.unwrap()[0].head;
    assert!(!head.contains(&"a".repeat(64)), "{head}");
    assert!(head.contains(r#""key": null"#), "{head}");

    let columns: Vec<String> = db
        .query_all_raw(Statement::from_string(
            db.get_database_backend(),
            format!(
                "SELECT column_name FROM information_schema.columns \
                 WHERE table_schema = '{}' AND table_name IN ('mana_stream', 'mana_line') \
                 ORDER BY table_name, ordinal_position",
                sandbox.schema
            ),
        ))
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get::<String>("", "column_name").unwrap())
        .collect();
    assert_eq!(
        columns,
        [
            "game_id",
            "seat",
            "idx",
            "line",
            "game_id",
            "seat",
            "player_key",
            "head",
            "lines",
            "started_at"
        ],
        "no column names an account"
    );
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "DELETE FROM game_record WHERE game_id = $1",
        [game.clone().into()],
    ))
    .await
    .unwrap();
    assert!(
        mana::streams_of(db, &game).await.unwrap().is_empty(),
        "the stream goes with its record"
    );
    sandbox.close().await;
}
