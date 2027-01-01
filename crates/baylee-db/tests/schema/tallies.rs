//! What finished games add up to, and the administration's sums over them.

use super::Sandbox;
use super::administration::{ADA, BEN, account, game, now, run};
use baylee_db::manage::balance::{self, CardShare, Share, ShareOf, Turn};
use baylee_db::manage::card_use::{self, Uses};
use baylee_db::manage::connections::{self, Losses, Step};
use baylee_db::manage::people::{self, Away, Hour};
use baylee_db::manage::tallies::{self, CardTally, SeatTally, Tally};
use baylee_db::manage::{ai_results, modes, players};
use sea_orm::DatabaseConnection;
use time::Duration;
use uuid::Uuid;

/// A chair of `who`, whose deck has sixty cards.
fn chair(who: &'static str, name: Option<&str>) -> SeatTally {
    SeatTally {
        who,
        name: name.map(str::to_owned),
        cards: 60,
        answers: 10,
        ..SeatTally::default()
    }
}

fn card(card: i32, decks: i32, decided: i32, won: i32) -> CardTally {
    CardTally {
        card,
        decks,
        decided,
        won,
        cast: 2,
        used: 1,
    }
}

/// `n` games of today that `person, 'WG', 7` won against `other`.
async fn won(db: &DatabaseConnection, name: &str, n: i32, other: &str) {
    for at in 0..n {
        let rest = "'room', 'standard', '2027-01-15T06:00:00Z', '2027-01-15T06:10:00Z', 6, \
             '{0}', 'LastPlayerStanding'";
        let ada = format!("'{ADA}', 'person', 'WG', 7");
        game(db, &format!("{name}-{at}"), rest, &[&ada, other]).await;
    }
}

#[tokio::test]
async fn a_game_is_added_up_once_and_its_cards_by_the_day() {
    let sandbox = Sandbox::open("tallies_cards").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    won(db, "won", 1, "NULL, 'house', 'B', 9").await;
    let ada = format!("'{ADA}', NULL, 'WG', 7");
    let none = "NULL, NULL, NULL, NULL";
    let begun = |at: &str| format!("'room', NULL, '{at}', {none}");
    game(db, "cut", &begun("2027-01-14T07:00:00Z"), &[&ada]).await;
    game(db, "runs", &begun("2027-01-13T07:00:00Z"), &[&ada]).await;
    game(db, "young", &begun("2027-01-14T09:00:00Z"), &[&ada]).await;
    let running = ["runs".to_owned()];
    assert_eq!(tallies::waiting(db, now(), &running).await, Ok(2));

    let first = tallies::next(db, now(), &running).await.expect("asked");
    let first = first.expect("the newest");
    assert_eq!((&*first.game_id, first.bytes), ("won-0", 0));
    assert!(first.decided && !first.cut_off);
    assert_eq!(
        (first.winners, first.seated),
        (vec![0], vec!["person".into(), "house".into()])
    );
    let tally = Tally {
        began: Some(1),
        acts: true,
        seats: vec![chair("person", None), chair("house", Some("expert"))],
        cards: vec![card(7, 1, 1, 1), card(9, 0, 0, 0)],
        ..Tally::default()
    };
    for _ in 0..2 {
        tallies::keep(db, "won-0", Some(&tally))
            .await
            .expect("kept");
    }

    let second = tallies::next(db, now(), &running).await.expect("asked");
    let second = second.expect("the one that stopped");
    assert_eq!((&*second.game_id, second.cut_off), ("cut", true));
    assert_eq!(second.seated, [""]);
    let tally = Tally {
        seats: vec![chair("person", None)],
        cards: vec![CardTally {
            cast: 0,
            used: 0,
            ..card(7, 1, 0, 0)
        }],
        ..Tally::default()
    };
    tallies::keep(db, "cut", Some(&tally)).await.expect("kept");
    assert_eq!(tallies::next(db, now(), &running).await, Ok(None));
    assert_eq!(tallies::waiting(db, now(), &running).await, Ok(0));

    // Somebody reports a game twice, and one this gateway never had.
    for name in ["won-0", "won-0", "nobody's", "runs"] {
        tallies::reported(db, name).await.expect("noted");
    }
    let reported = tallies::next_reported(db).await.expect("asked");
    assert_eq!(reported.as_deref(), Some("won-0"));
    for _ in 0..2 {
        tallies::keep_reported(db, "won-0", vec![7])
            .await
            .expect("counted");
    }
    assert_eq!(tallies::next_reported(db).await, Ok(None));

    let told = card_use::of(db, now(), 1).await.expect("told");
    let today = Uses {
        card: 7,
        decks: 1,
        decided: 1,
        won: 1,
        cast_times: 2,
        used: 1,
        cut_off: 0,
        reported: 1,
    };
    let of_the_house = Uses {
        card: 9,
        cast_times: 2,
        used: 1,
        ..Uses::default()
    };
    assert_eq!(told.now, [today, of_the_house]);
    let yesterday = Uses {
        card: 7,
        decks: 1,
        cut_off: 1,
        ..Uses::default()
    };
    assert_eq!(told.before, [yesterday]);
    assert_eq!(
        told.ever,
        [7],
        "a card of the house's is not one people played"
    );
    assert_eq!(
        tallies::since(db, "acts").await.expect("asked").as_deref(),
        Some("2027-01-15T06:00:00Z")
    );

    // A record that says nothing is not asked for again.
    tallies::keep(db, "young", None).await.expect("kept");
    let later = now() + Duration::days(2);
    assert_eq!(tallies::waiting(db, later, &running).await, Ok(0));
    sandbox.close().await;
}

#[tokio::test]
async fn a_share_is_told_of_enough_games_between_two() {
    let sandbox = Sandbox::open("tallies_balance").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben", "2026-10-01T00:00:00Z").await;
    let ben = format!("'{BEN}', 'person', 'U', 9");
    won(db, "house", 12, "NULL, 'house', 'B', NULL").await;
    won(db, "ben", 8, &ben).await;
    // Three at a table are not two sides.
    let rest = "'room', 'standard', '2027-01-15T06:00:00Z', '2027-01-15T06:10:00Z', 99, \
         '{1}', 'Conceded'";
    game(db, "three", rest, &[&ben, &ben, &ben]).await;
    for at in 0..12 {
        let began = Some(i16::from(at > 2));
        let seats = vec![chair("person", None), chair("house", None)];
        let tally = Tally {
            began,
            seats,
            ..Tally::default()
        };
        tallies::keep(db, &format!("house-{at}"), Some(&tally))
            .await
            .expect("kept");
    }

    let [now_told, before] = balance::of(db, now(), 7, false).await.expect("told");
    assert_eq!(before, balance::Balance::default());
    assert_eq!(now_told.games, 20);
    assert_eq!(now_told.began, Share { games: 12, won: 3 });
    assert_eq!(now_told.formats, [], "twelve are too few");
    let share = |what: &str, won| ShareOf {
        what: Some(what.into()),
        games: 20,
        won,
    };
    assert_eq!(now_told.colours, [share("WG", 20)]);
    let ada = CardShare {
        which: 7,
        games: 20,
        won: 20,
    };
    assert_eq!(now_told.commanders, [ada]);
    assert_eq!(
        now_told.sizes,
        [CardShare {
            which: 60,
            games: 24,
            won: 12
        }]
    );
    let turn = |turn, won, given_up| Turn {
        turn,
        won,
        given_up,
        drawn: 0,
        other: 0,
    };
    assert_eq!(
        now_told.turns,
        [turn(6, 20, 0), turn(balance::LAST_TURN + 1, 0, 1)]
    );

    let [people, _] = balance::of(db, now(), 7, true).await.expect("told");
    assert_eq!((people.games, people.began.games), (8, 0));
    assert_eq!(
        people.turns,
        [turn(6, 8, 0), turn(balance::LAST_TURN + 1, 0, 1)]
    );
    sandbox.close().await;
}

/// Two games Ada won against a model, whose program was gone in the first; there
/// her own connection was lost as well.
async fn against_a_model(db: &DatabaseConnection) {
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    won(db, "ada", 2, "NULL, 'model', 'B', NULL").await;
    let seats = vec![
        SeatTally {
            lost: 3,
            back: 1,
            sat_down: 1,
            clocks: 2,
            ..chair("person", None)
        },
        SeatTally {
            stood_in: 4,
            ..chair("model", Some("a model"))
        },
    ];
    let tally = Tally {
        seats,
        ..Tally::default()
    };
    tallies::keep(db, "ada-0", Some(&tally))
        .await
        .expect("kept");
    let mut lost = tally.clone();
    lost.seats[0] = chair("person", None);
    lost.seats[1].stood_in = 0;
    tallies::keep(db, "ada-1", Some(&lost)).await.expect("kept");
}

#[tokio::test]
async fn an_ai_is_counted_against_people_and_against_ais() {
    let sandbox = Sandbox::open("tallies_ais").await;
    let db = &sandbox.db;
    against_a_model(db).await;

    // Among themselves the model beats the house, and one game is drawn.
    let chairs = ["NULL, 'model', 'B', NULL", "NULL, 'house', 'B', NULL"];
    let ended = |winners: &str, why: &str| {
        format!(
            "'lab', NULL, '2027-01-15T05:00:00Z', '2027-01-15T05:02:00Z', 9, '{winners}', '{why}'"
        )
    };
    game(db, "lab-0", &ended("{0}", "Conceded"), &chairs).await;
    game(db, "lab-1", &ended("{}", "Draw"), &chairs).await;
    game(db, "lab-2", &ended("{}", "closed by an admin"), &chairs).await;
    let seats = vec![
        chair("model", Some("a model")),
        chair("house", Some("expert")),
    ];
    let tally = Tally {
        seats,
        ..Tally::default()
    };
    for name in ["lab-0", "lab-1", "lab-2"] {
        tallies::keep(db, name, Some(&tally)).await.expect("kept");
    }

    let [told, before] = ai_results::of(db, now(), 7).await.expect("told");
    assert_eq!(before, []);
    let model = &told[0];
    assert_eq!(
        (&*model.who, model.name.as_deref()),
        ("model", Some("a model"))
    );
    assert_eq!(
        (model.people, model.people_won, model.people_drawn),
        (2, 0, 0)
    );
    assert_eq!((model.ais, model.ais_won, model.ais_drawn), (2, 1, 1));
    assert_eq!(
        (model.answers, model.stood_in, model.games_stood_in),
        (40, 4, 1)
    );
    assert_eq!(
        (model.median_secs, model.median_turns),
        (Some(120), Some(6))
    );
    let house = &told[1];
    assert_eq!((&*house.who, house.ais, house.ais_won), ("house", 2, 0));
    sandbox.close().await;
}

#[tokio::test]
async fn connections_and_answers_are_added_up() {
    let sandbox = Sandbox::open("tallies_connections").await;
    let db = &sandbox.db;
    against_a_model(db).await;
    // Only people's connections are counted.
    tallies::answered(db, now(), &[(4, 2), (9, 1)])
        .await
        .expect("kept");
    tallies::answered(db, now() + Duration::MINUTE, &[(4, 5)])
        .await
        .expect("kept");
    let told = connections::of(db, now(), 7).await.expect("told");
    let losses = Losses {
        games: 2,
        games_with_a_loss: 1,
        lost: 3,
        back: 1,
        sat_down: 1,
        games_lost: 0,
        clocks: 2,
        games_with_a_clock: 1,
    };
    assert_eq!(told.now, losses);
    let step = |step, answers| Step {
        hour: 8,
        step,
        answers,
    };
    assert_eq!(told.answers, [step(4, 7), step(9, 1)]);
    assert!(told.answers_since.is_some());

    let [kinds, _] = modes::of(db, now(), 7, &[]).await.expect("told");
    assert_eq!(kinds.len(), 1);
    assert_eq!(
        (&*kinds[0].kind, kinds[0].begun, kinds[0].won),
        ("room", 2, 2)
    );
    assert_eq!(kinds[0].median_secs, Some(600));
    sandbox.close().await;
}

#[tokio::test]
async fn who_comes_back_is_counted_and_who_stays_away() {
    let sandbox = Sandbox::open("tallies_people").await;
    let db = &sandbox.db;
    account(db, ADA, "ada", "2026-10-01T00:00:00Z").await;
    account(db, BEN, "ben", "2027-01-10T00:00:00Z").await;
    let both: Vec<Uuid> = [ADA, BEN].map(|who| who.parse().expect("an id")).to_vec();
    let here = async |days: i64, who: &[Uuid]| {
        players::are_here(db, who.to_vec(), now() - Duration::days(days))
            .await
            .expect("noted");
    };
    let away = async || people::of(db, now(), 7).await.expect("told").away;
    assert_eq!(
        away().await,
        Away {
            accounts: 2,
            away_unknown: 2,
            ..Away::default()
        }
    );
    here(31, &both).await;
    assert_eq!((away().await.away_14, away().await.away_30), (2, 2));
    // Fifteen days later is back; the day after is not, nor is a guest.
    here(16, &both[..1]).await;
    assert_eq!((away().await.away_14, away().await.away_30), (2, 1));
    here(15, &both[..1]).await;
    run(
        db,
        &format!(
            "UPDATE account SET guest = true, username = NULL, username_key = NULL, \
             email = NULL WHERE id = '{BEN}'"
        ),
    )
    .await;
    here(0, &both).await;
    here(0, &both).await;
    won(db, "ada", 2, "NULL, 'house', 'B', NULL").await;
    let rest = "'lab', NULL, '2027-01-15T06:00:00Z', NULL, NULL, NULL, NULL";
    game(db, "nobody", rest, &["NULL, 'house', 'B', NULL"]).await;

    let told = people::of(db, now(), 14).await.expect("told");
    assert_eq!((told.now.back, told.before.back), (1, 1));
    assert_eq!((told.now.players, told.before.players), (1, 0));
    assert_eq!((told.now.accounts, told.now.guests), (0, 1));
    let hour = Hour {
        weekday: 5,
        hour: 6,
        games: 2,
    };
    assert_eq!(
        told.now.hours,
        [hour],
        "a Friday, and only games with a person"
    );
    assert_eq!(
        told.away,
        Away {
            accounts: 1,
            ..Away::default()
        }
    );
    assert!(told.back_since.is_some());
    sandbox.close().await;
}
