//! An evening as it should go, over real sockets.

use crate::common::{Host, begin, next_frame, next_news, next_tell, program, soon};
use baylee_party::Stopped;
use baylee_party_guest::{Outside, look, prove};
use baylee_party_wire::door::Standing;
use baylee_party_wire::host::{Failure, FromParty, News, Order};
use baylee_party_wire::room::{Ask, Bye, Refusal, Sitter, TableState, Tell};
use baylee_party_wire::table::{Player, ToTable};
use futures_util::SinkExt as _;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message as Frame;

#[tokio::test(flavor = "multi_thread")]
async fn a_host_and_a_guest_play_a_game_and_another() {
    let mut host = Host::new().await;
    let mut alva = host.themselves().await;
    let mut mira = host.guest("Mira").await;
    host.order(Order::OpenTable { chairs: 2 }).await.unwrap();
    for guest in [&mut alva, &mut mira] {
        guest.see("a table", |party| party.tables.len() == 1).await;
    }
    let table = mira.party.tables[0].id;
    alva.sit_with_a_deck(table, 0).await;
    mira.sit_with_a_deck(table, 1).await;
    assert!(matches!(
        mira.seat(table).await.map(drop),
        Err(Outside::NoSeat)
    ));
    host.order(Order::Start { table }).await.unwrap();
    mira.see("the game", |party| {
        party.tables[0].state == TableState::Playing
    })
    .await;
    let start = host.told.lock().unwrap()[0]
        .iter()
        .find_map(|told| match told {
            ToTable::Start(start) => Some(start.clone()),
            _ => None,
        })
        .unwrap();
    let players: Vec<_> = start.chairs.into_iter().map(|one| one.player).collect();
    assert_eq!(
        players,
        ["Alva", "Mira"].map(|name| Player::Person(name.into()))
    );

    // Frames go to the engine and back to the one seat they belong to.
    let mut seat = mira.seat(table).await.unwrap();
    let mut other = alva.seat(table).await.unwrap();
    seat.send(Frame::binary(b"mine".to_vec())).await.unwrap();
    other.send(Frame::binary(b"yours".to_vec())).await.unwrap();
    assert_eq!(next_frame(&mut seat).await.unwrap(), b"mine");
    assert_eq!(next_frame(&mut other).await.unwrap(), b"yours");

    // A second connection takes the seat over; the first one ends.
    let mut again = mira.seat(table).await.unwrap();
    assert_eq!(next_frame(&mut seat).await, None);
    again.send(Frame::binary(b"over".to_vec())).await.unwrap();
    // The last word arrives although the game ends with it.
    assert_eq!(next_frame(&mut again).await.unwrap(), b"won");
    assert_eq!(next_frame(&mut again).await, None);
    assert_eq!(host.wait_for_a_record().await, (table, b"the end".to_vec()));
    mira.see("the end", |party| party.tables[0].state == TableState::Over)
        .await;

    // Once more, with the decks they had, on an engine of its own.
    host.order(Order::Again { table }).await.unwrap();
    mira.see("the table again", |party| {
        party.tables[0].state == TableState::Gathering && party.tables[0].id != table
    })
    .await;
    let table = mira.party.tables[0].id;
    for guest in [&mut alva, &mut mira] {
        guest.ask(Ask::Ready { table, ready: true }).await.unwrap();
    }
    host.order(Order::Start { table }).await.unwrap();
    assert_eq!(host.told.lock().unwrap().len(), 2);

    host.order(Order::End).await.unwrap();
    for guest in [&mut alva, &mut mira] {
        loop {
            match next_tell(&mut guest.room).await {
                Some(Tell::Bye(bye)) => break assert_eq!(bye, Bye::Ended),
                Some(_) => {}
                None => panic!("no goodbye"),
            }
        }
    }
    soon("the end", host.ran).await.unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_listens_after_the_host_is_gone_or_before_it_began() {
    let host = Host::new().await;
    let address = host.address;
    let mut mira = host.guest("Mira").await;
    // The client crashed: nobody says anything, the pipes just end.
    host.vanish().await.unwrap();
    while let Some(tell) = next_tell(&mut mira.room).await {
        if let Tell::Bye(bye) = tell {
            assert_eq!(bye, Bye::Ended);
        }
    }
    assert!(TcpStream::connect(address).await.is_err());

    for (begin, why) in [
        (
            baylee_party_wire::host::Begin {
                name: "a\u{202E}b".into(),
                ..begin()
            },
            Failure::Name,
        ),
        (
            baylee_party_wire::host::Begin {
                host: String::new(),
                ..begin()
            },
            Failure::Name,
        ),
        (
            baylee_party_wire::host::Begin {
                versions: baylee_party_wire::Versions::new("0.0.1", 1),
                ..begin()
            },
            Failure::Versions,
        ),
    ] {
        let (orders, mut news, ran, _) = program(&begin).await;
        assert_eq!(
            next_news(&mut news).await,
            Some(FromParty::News(News::Failed(why)))
        );
        assert_eq!(next_news(&mut news).await, None);
        assert_eq!(
            soon("the end", ran).await.unwrap(),
            Err(Stopped::Failed(why))
        );
        drop(orders);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_port_that_is_taken_is_said_so() {
    let host = Host::new().await;
    let begin = baylee_party_wire::host::Begin {
        port: host.address.port(),
        ..begin()
    };
    let (_orders, mut news, _, _) = program(&begin).await;
    assert_eq!(
        next_news(&mut news).await,
        Some(FromParty::News(News::Failed(Failure::Port)))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_locked_party_shows_itself_and_takes_nobody_until_it_has_a_new_code() {
    let mut host = Host::new().await;
    let hello = look(host.address).await.unwrap();
    assert_eq!(
        (hello.standing, &*hello.name, &*hello.host),
        (Standing::Open, "Tuesday", "Alva")
    );
    let old = host.code();
    host.order(Order::Lock).await.unwrap();
    assert!(host.door.locked && !host.door.guessed && host.door.code.is_none());
    assert_eq!(look(host.address).await.unwrap().standing, Standing::Locked);
    let ours = baylee_party::versions();
    let refused = prove(host.address, old, "Mira", &ours).await.unwrap_err();
    assert_eq!(refused, Outside::Closed(Standing::Locked));
    host.order(Order::Unlock).await.unwrap();
    host.wait_for(|door| door.code.is_some()).await;
    host.guest("Mira").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_is_removed_is_out_with_their_pass_and_their_code() {
    let mut host = Host::new().await;
    let old = host.door.code.clone();
    let mut mira = host.guest("Mira").await;
    let person = mira.inside.person;
    assert_eq!(
        host.order(Order::Remove {
            person: host.inside.person
        })
        .await,
        Err(Refusal::NotNow)
    );
    host.order(Order::Remove { person }).await.unwrap();
    loop {
        match next_tell(&mut mira.room).await {
            Some(Tell::Bye(bye)) => break assert_eq!(bye, Bye::Removed),
            Some(_) => {}
            None => panic!("no goodbye"),
        }
    }
    let back = baylee_party_guest::enter(
        host.address,
        &mira.inside,
        baylee_party_wire::opening::Place::Room,
    )
    .await;
    assert_eq!(back.map(drop).unwrap_err(), Outside::Unknown);
    host.wait_for(|door| door.code.is_some()).await;
    // One in a million is the same again.
    assert_ne!(host.door.code, old);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_connection_keeps_the_chair_and_a_lost_pass_gets_it_back_from_the_host() {
    let mut host = Host::new().await;
    host.order(Order::OpenTable { chairs: 2 }).await.unwrap();
    let mut mira = host.guest("Mira").await;
    let table = mira.party.tables[0].id;
    mira.sit_with_a_deck(table, 1).await;
    let (address, inside) = (mira.address, mira.inside.clone());
    drop(mira.room);
    let mut alva = host.themselves().await;
    let person = inside.person;
    alva.see("she is away", |party| {
        party.person(person).is_some_and(|mira| !mira.here)
    })
    .await;
    // The same pass: the same person in the same chair.
    let mut mira = crate::common::Guest::enter(address, inside).await;
    assert_eq!(mira.party.you, person);
    alva.see("she is back", |party| {
        party.person(person).is_some_and(|mira| mira.here)
    })
    .await;
    let chair = &mira.party.tables[0].chairs[1];
    assert_eq!(
        (&chair.sitter, chair.ready),
        (&Sitter::Person(person), true)
    );

    // Her computer started again: no pass. With the code she is somebody new,
    // until the host says who she is. Not while the old one is there.
    let new = host.guest("Mira").await;
    let same = Order::Same {
        person: new.inside.person,
        was: person,
    };
    assert_eq!(host.order(same.clone()).await, Err(Refusal::NotNow));
    drop(mira.room);
    alva.see("she is away again", |party| {
        party.person(person).is_some_and(|mira| !mira.here)
    })
    .await;
    host.order(same).await.unwrap();
    mira = new;
    let person = mira.inside.person;
    mira.see("her chair", |party| {
        party.tables[0].chairs[1].sitter == Sitter::Person(person)
            && party.person(person).is_some_and(|mira| mira.name == "Mira")
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_table_whose_engine_stops_is_broken_and_the_party_goes_on() {
    let mut host = Host::new().await;
    let mut alva = host.themselves().await;
    host.order(Order::OpenTable { chairs: 2 }).await.unwrap();
    alva.see("a table", |party| party.tables.len() == 1).await;
    let table = alva.party.tables[0].id;
    let level = baylee_core::preset::AIProfile::NAMED[0].0;
    host.order(Order::House {
        table,
        chair: 1,
        level: level.into(),
        deck: Some(Box::new(crate::common::deck())),
    })
    .await
    .unwrap();
    alva.sit_with_a_deck(table, 0).await;
    host.order(Order::Start { table }).await.unwrap();
    let mut seat = alva.seat(table).await.unwrap();
    seat.send(Frame::binary(b"break".to_vec())).await.unwrap();
    assert_eq!(next_frame(&mut seat).await, None);
    alva.see("a broken table", |party| {
        party.tables[0].state == TableState::Broken
    })
    .await;
    host.order(Order::Again { table }).await.unwrap();
    alva.see("the table again", |party| {
        party.tables[0].state == TableState::Gathering
    })
    .await;
}

/// Until somebody has done what `docs/lan-party.md` §"To try on Windows" says, a player
/// on Windows opens no party to the network and joins one all the same.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn windows_joins_a_party_but_does_not_host_one_yet() {
    let begin = baylee_party_wire::host::Begin {
        reach: baylee_party_wire::host::Reach::Network,
        ..begin()
    };
    let (_orders, mut news, _, _) = program(&begin).await;
    assert_eq!(
        next_news(&mut news).await,
        Some(FromParty::News(News::Failed(Failure::System)))
    );
    let host = Host::new().await;
    let mira = host.guest("Mira").await;
    assert_ne!(mira.inside.person, host.inside.person);
}
