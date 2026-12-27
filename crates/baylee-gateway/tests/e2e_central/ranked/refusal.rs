//! A host that does not take a deck: asked beforehand it says why, and asked
//! with the match in hand it refuses it before a game exists. Nobody is rated.
use super::{Player, Registered, common, consent, replication};
use baylee_account::{
    SeatRefusal,
    ranked::{QueueState, Request, Response},
};
use baylee_cardtext::{Problem, RankedCheck};
use std::time::{Duration, Instant};
use uuid::Uuid;

fn asked(gateway: &Registered, player: &Player) -> (u16, String) {
    let deck = serde_json::to_string(&player.deck).unwrap();
    common::http(gateway.gateway.port, "POST", "/ranked/check", None, &deck)
}

fn said(gateway: &Registered, player: &Player) -> RankedCheck {
    // What the real client uses, against the origin it was given.
    player
        .account
        .check_ranked_deck(&gateway.origin, &player.deck)
        .unwrap()
}

/// The home gateway has no card table and says so; the host knows the deck.
pub(super) fn before(home: &Registered, host: &Registered, players: &[Player; 2]) {
    for player in players {
        assert_eq!(asked(home, player).0, 503);
        assert!(said(host, player).legal);
    }
}

fn standings(player: &Player) -> Response {
    player
        .account
        .ranked(Request::OwnProfile { season: None })
        .unwrap()
}

fn queue(player: &Player, request: Request) -> QueueState {
    let Response::Queue { state } = player.account.ranked(request).unwrap() else {
        panic!("expected the queue")
    };
    state
}

/// The first player's client let a deck through that the host refuses.
pub(super) fn round(host: &Registered, players: &mut [Player; 2]) {
    let standing = players.each_ref().map(standings);
    for player in players.iter_mut() {
        player.key = *Uuid::now_v7().as_bytes();
    }
    let broken = &mut players[0];
    broken.deck.cards = vec!["59 Forest".into()];
    broken.commitment =
        baylee_cards::ranked::registration("standard", &broken.deck.cards, &[], &[])
            .unwrap()
            .digest;
    assert_eq!(
        said(host, &players[0]).problems,
        [Problem::TooFew { have: 59, need: 60 }]
    );

    let seats = replication::join(players);
    assert_eq!(seats[0].match_id, seats[1].match_id);
    consent::approve(players, seats[0].match_id, &[host], |_| {});
    let play = |player: &Player| {
        let route = replication::status(player, seats[0].match_id);
        player.account.play_ranked_replica(
            player.key,
            &route,
            Some((player.commitment, &player.deck)),
            &mut None,
        )
    };
    let until = Instant::now() + Duration::from_secs(30);
    let refused = loop {
        match play(&players[0]) {
            Err(SeatRefusal::Error(baylee_account::Error::Unavailable)) | Ok(None)
                if Instant::now() < until =>
            {
                std::thread::sleep(Duration::from_millis(350));
            }
            other => break other,
        }
    };
    assert!(
        matches!(refused, Err(SeatRefusal::Deck)),
        "the host's no is told apart: {:?}",
        refused.err()
    );

    // The match is given back: no game, no result, and the other is free.
    let key = players[0].key;
    assert!(matches!(
        queue(&players[0], Request::Cancel { key }),
        QueueState::Idle
    ));
    let left = queue(&players[1], Request::Status);
    assert!(
        !matches!(
            left,
            QueueState::Assigned { .. } | QueueState::Finished { .. }
        ),
        "{left:?}"
    );
    if let QueueState::Waiting { key, .. } = left {
        queue(&players[1], Request::Cancel { key });
    }
    assert_eq!(players.each_ref().map(standings), standing, "nothing rated");
}
