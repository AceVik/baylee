//! The administration's sums over a store with many games in it.

use baylee_db::manage::statistics::Sum;
use baylee_db::manage::{ai_results, balance, card_use, connections, modes, people, statistics};
use time::{Duration, OffsetDateTime};

use super::Sandbox;
use super::crowd::{Crowd, fill};

/// Both periods come from one pass over the games, so each game must fall in the
/// right one, with all of its chairs: the period before today's is the one a
/// question asked that long ago would have been told, number for number.
#[tokio::test]
async fn the_period_before_is_what_was_told_then() {
    let sandbox = Sandbox::open("full_store").await;
    let db = &sandbox.db;
    let now = OffsetDateTime::from_unix_timestamp(1_800_000_000).expect("a time");
    let crowd = Crowd {
        games: 600,
        accounts: 40,
        days: 60,
        cards: 30,
    };
    fill(db, now, crowd).await.expect("a store");

    for days in [7, 30] {
        let then = now - Duration::days(days.into());
        let told = statistics::of(db, now, days, &[], 1).await.expect("sums");
        let was = statistics::of(db, then, days, &[], 1).await.expect("sums");
        assert_eq!(told.before.accounts, was.accounts, "{days} days");
        assert_eq!(told.before.lengths, was.lengths);
        assert_eq!(told.before.ends, was.ends);
        assert_eq!(told.before.against, was.against);
        let by_day: i64 = was.kinds.iter().map(|of| of.n).sum();
        let at_once = |sums: &[Sum]| sums.iter().map(|sum| sum.n).sum::<i64>();
        assert_eq!(at_once(&told.before.kinds), by_day);
        assert_eq!(
            (at_once(&was.ends), at_once(&was.against)),
            (by_day, by_day)
        );
        assert!(by_day > 20, "{by_day} games are not enough to say anything");

        for of_people in [false, true] {
            let [_, before] = balance::of(db, now, days, of_people).await.expect("sums");
            let [was, _] = balance::of(db, then, days, of_people).await.expect("sums");
            assert!(was.games > 0 && !was.turns.is_empty());
            assert_eq!(before, was, "{days} days, only people: {of_people}");
        }
        let [_, before] = modes::of(db, now, days, &[]).await.expect("sums");
        let [was, _] = modes::of(db, then, days, &[]).await.expect("sums");
        assert_eq!(before, was);
        let [_, before] = ai_results::of(db, now, days).await.expect("sums");
        let [was, _] = ai_results::of(db, then, days).await.expect("sums");
        assert_eq!(before, was);
        let told = people::of(db, now, days).await.expect("sums");
        let was = people::of(db, then, days).await.expect("sums");
        assert_eq!(told.before, was.now);
        let told = connections::of(db, now, days).await.expect("sums");
        let was = connections::of(db, then, days).await.expect("sums");
        assert_eq!((told.before, told.answers_before), (was.now, was.answers));
        let told = card_use::of(db, now, days).await.expect("sums");
        let was = card_use::of(db, then, days).await.expect("sums");
        assert_eq!(told.before, was.now);
    }
    sandbox.close().await;
}
