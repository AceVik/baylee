//! Run with the neighbouring isolated schema tests.
use super::{Account, Sandbox, an_account};
use baylee_db::records::{self, Opening, Seat, SeatFacts, Seated, links, public::Table};
use sea_orm::{ConnectionTrait, EntityTrait};

#[derive(PartialEq, Eq)]
enum Case {
    Open,
    Password,
    Draft,
    Ranked,
    Playing,
    Unfinished,
    Moderated,
    Nonplayer,
    Bridge,
    Private,
    Old,
}

async fn check(case: Case, namespace: &str) {
    let sandbox = Sandbox::open(namespace).await;
    let db = &sandbox.db;
    let account = an_account("one@example.invalid");
    let other = an_account("two@example.invalid");
    let owner = account.id.clone().unwrap();
    let stranger = other.id.clone().unwrap();
    Account::insert(account).exec(db).await.unwrap();
    Account::insert(other).exec(db).await.unwrap();
    let table = Opening {
        kind: Some(match case {
            Case::Draft => "draft",
            Case::Ranked => "ranked",
            _ => "room",
        }),
        allow_spectators: Some(case != Case::Private),
        public: (case != Case::Password).then(|| Table {
            game_type: "Duel".to_owned(),
            modes: Vec::new(),
        }),
        ..Opening::default()
    };
    let seat = if case == Case::Bridge {
        Seat {
            delegated_by: Some(owner),
            account: None,
        }
    } else {
        Seat::played_by(owner)
    };
    let facts = SeatFacts {
        seated: Seated::Person,
        ..SeatFacts::default()
    };
    records::open_with(db, "g", &table, &[(seat, facts)])
        .await
        .unwrap();
    if case != Case::Playing {
        records::append(db, "g", 0, vec![1, 2], true).await.unwrap();
    }
    if case != Case::Unfinished {
        let reason = if case == Case::Moderated {
            "Moderated"
        } else {
            "Conceded"
        };
        records::finish(db, "g", &[0], Some(3), reason)
            .await
            .unwrap();
    }
    if case == Case::Old {
        db.execute_unprepared("UPDATE game_record SET started_at='2000-01-01' WHERE game_id='g'")
            .await
            .unwrap();
    }
    let actor = if case == Case::Nonplayer {
        stranger
    } else {
        owner
    };
    let issued = links::create(db, actor, "g", [1; 32]).await.unwrap();
    if case == Case::Open {
        let id = issued.unwrap();
        assert_eq!(
            links::available(db, owner).await.unwrap(),
            vec![("g".to_owned(), None)]
        );
        assert!(links::available(db, stranger).await.unwrap().is_empty());
        assert!(
            links::create(db, owner, "g", [1; 32])
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(links::list(db, owner).await.unwrap().len(), 1);
        assert!(links::list(db, stranger).await.unwrap().is_empty());
        assert!(links::resolve(db, [2; 32]).await.unwrap().is_none());
        links::revoke(db, stranger, id).await.unwrap();
        assert_eq!(links::resolve(db, [1; 32]).await.unwrap().unwrap().0.id, id);
        links::revoke(db, owner, id).await.unwrap();
        assert!(links::resolve(db, [1; 32]).await.unwrap().is_none());
        assert!(
            links::create(db, owner, "g", [3; 32])
                .await
                .unwrap()
                .is_some()
        );
        Account::delete_by_id(owner).exec(db).await.unwrap();
        assert!(links::resolve(db, [3; 32]).await.unwrap().is_none());
    } else {
        assert_eq!(issued, None);
        assert!(links::available(db, actor).await.unwrap().is_empty());
        assert!(links::resolve(db, [1; 32]).await.unwrap().is_none());
    }
    sandbox.close().await;
}

macro_rules! example {
    ($name:ident,$case:ident) => {
        #[tokio::test]
        async fn $name() {
            check(Case::$case, stringify!($name)).await;
        }
    };
}

example!(link_revoked_or_owner_gone, Open);
example!(link_locked_room_even_when_watchable, Password);
example!(link_draft_pairing, Draft);
example!(link_ranked_pseudonym, Ranked);
example!(link_running_game, Playing);
example!(link_without_game_result, Unfinished);
example!(link_moderation_ending, Moderated);
example!(link_nonplayer, Nonplayer);
example!(link_bridge, Bridge);
example!(link_room_not_open_to_spectators, Private);
example!(link_predates_opening_decision, Old);
