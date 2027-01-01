//! A store with the games of a long time: fills an empty database with them, or
//! says how long each of the administration's questions takes on it
//! (`docs/dev/database.md` §"The administration's questions on a full store").
//!
//! ```sh
//! DATABASE_URL=… cargo run -p baylee-db --example crowd -- fill 172000 730
//! DATABASE_URL=… cargo run -p baylee-db --example crowd -- measure
//! DATABASE_URL=… cargo run -p baylee-db --example crowd -- ranges
//! DATABASE_URL=… cargo run -p baylee-db --example crowd -- tell 2026-12-28T12:00:00Z
//! ```
//!
//! The numbers are the games and the days they are spread over. `fill` refuses a
//! database that holds a game. `tell` prints every sum as of that time, so that
//! two versions of a question can be compared on the same store.

#![forbid(unsafe_code)]

#[path = "../tests/schema/crowd.rs"]
mod crowd;

use std::time::Instant;

use baylee_db::manage::{
    ai_results, balance, card_use, connections, games, modes, people, players, statistics, tallies,
};
use sea_orm::{ConnectionTrait as _, DatabaseConnection, DbErr};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let db = baylee_db::connect(&std::env::var("DATABASE_URL")?, 2).await?;
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["fill", games, days] => fill(&db, games.parse()?, days.parse()?).await,
        ["ranges"] => {
            while baylee_db::manage::fill::step(&db).await? {}
            while baylee_db::manage::range::step(&db).await? {}
            db.execute_unprepared("ANALYZE").await?;
            let until = OffsetDateTime::now_utc().date();
            for days in [1, 30, 365] {
                let from = until - time::Duration::days(days - 1);
                let began = Instant::now();
                let answer = baylee_db::manage::range::compare(&db, from, until, 5, vec![]).await?;
                let elapsed = began.elapsed();
                if answer.missing_returns {
                    return Err(format!("{days} days without return counts").into());
                }
                println!("{days} days, {} rows in {elapsed:?}", answer.rows.len());
            }
            Ok(())
        }
        ["measure"] => {
            measure(&db).await;
            Ok(())
        }
        ["tell", now] => Ok(tell(&db, OffsetDateTime::parse(now, &Rfc3339)?).await?),
        _ => Err("say `fill <games> <days>`, `ranges`, `measure` or `tell <time>`".into()),
    }
}

async fn fill(
    db: &DatabaseConnection,
    games: u32,
    days: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let held = db
        .query_one_raw(sea_orm::Statement::from_string(
            db.get_database_backend(),
            "SELECT EXISTS (SELECT FROM game_record) AS held",
        ))
        .await?
        .map(|row| row.try_get::<bool>("", "held"))
        .transpose()?;
    if held != Some(false) {
        return Err("this database holds games already: name an empty one".into());
    }
    let crowd = crowd::Crowd {
        games,
        accounts: (games / 40).max(20),
        days: days.max(1),
        cards: 2_000,
    };
    crowd::fill(db, OffsetDateTime::now_utc(), crowd).await?;
    println!("{crowd:?}");
    Ok(())
}

/// How long `asked` took, or why it failed.
async fn timed<T>(what: &str, asked: impl Future<Output = Result<T, DbErr>>) {
    let began = Instant::now();
    match asked.await {
        Ok(_) => println!("{:>8.0?} {what}", began.elapsed()),
        Err(e) => println!("{:>8.0?} {what}: {e}", began.elapsed()),
    }
}

async fn tell(db: &DatabaseConnection, now: OffsetDateTime) -> Result<(), DbErr> {
    for days in [7, 30, 90, 365] {
        println!("== {days} days");
        println!("{:#?}", statistics::of(db, now, days, &[], 1).await?);
        println!("{:#?}", card_use::of(db, now, days).await?);
        for among_people in [false, true] {
            println!("{:#?}", balance::of(db, now, days, among_people).await?);
        }
        println!("{:#?}", people::of(db, now, days).await?);
        println!("{:#?}", connections::of(db, now, days).await?);
        println!("{:#?}", ai_results::of(db, now, days).await?);
        println!("{:#?}", modes::of(db, now, days, &[]).await?);
    }
    Ok(())
}

async fn measure(db: &DatabaseConnection) {
    let now = OffsetDateTime::now_utc();
    for days in [7, 30, 90, 365] {
        println!("{days} days");
        timed("statistics", statistics::of(db, now, days, &[], 1)).await;
        timed("cards", card_use::of(db, now, days)).await;
        timed("balance", balance::of(db, now, days, false)).await;
        timed("balance of people", balance::of(db, now, days, true)).await;
        timed("people", people::of(db, now, days)).await;
        timed("connections", connections::of(db, now, days)).await;
        timed("ai", ai_results::of(db, now, days)).await;
        timed("modes", modes::of(db, now, days, &[])).await;
    }
    println!("lists");
    timed("games waiting", tallies::waiting(db, now, &[])).await;
    let someone = players::search(db, &players::Sought::default(), now, 0).await;
    let someone = someone
        .ok()
        .and_then(|(found, _)| found.first().map(|player| player.id));
    let sought = [
        ("all", games::Sought::default()),
        (
            "of a rare kind",
            games::Sought {
                kind: Some("draft".into()),
                ..games::Sought::default()
            },
        ),
        (
            "of a kind there is none of",
            games::Sought {
                kind: Some("tower".into()),
                ..games::Sought::default()
            },
        ),
        (
            "of a format there is none of",
            games::Sought {
                format: Some("vintage".into()),
                ..games::Sought::default()
            },
        ),
        (
            "of an account",
            games::Sought {
                player: someone,
                ..games::Sought::default()
            },
        ),
    ];
    for (what, sought) in sought {
        let mut sought = sought;
        let what = format!("games {what}");
        timed(&what, games::finished(db, &sought, &[], 26)).await;
        // And far down the list.
        for _ in 0..20 {
            let page = games::finished(db, &sought, &[], 26).await;
            let last = page.ok().and_then(|page| page.last().map(|g| g.id.clone()));
            match last {
                Some(last) => sought.before = Some(last),
                None => break,
            }
        }
        timed(
            &format!("{what}, twenty pages on"),
            games::finished(db, &sought, &[], 26),
        )
        .await;
    }
    for text in ["", "crowd 77", "#af03"] {
        let sought = players::Sought::parse(text);
        let what = format!("players {text:?}");
        timed(&what, players::search(db, &sought, now, 0)).await;
    }
    if let Some(someone) = someone {
        timed("a player", players::one(db, someone, now)).await;
    }
}
