//! One `LobbyRequest` in, one HTTP call out, one `LobbyEvent` back: the verb and the route, the escaped query string, the bearer header a signed-in lobby adds and nobody else, and the JSON field names the gateway deserialises — then `decode` against every answer it can give, including a 204 with no body and a proxy's HTML that must fail rather than panic. Nothing here builds an `App`; `build` and `decode` are called directly, which is what makes this the cheapest place a mistyped path is caught. The starter deck's rows are checked here too, because what they are held against is what `POST /decks` accepts. What a screen then does with an event belongs to that screen's part.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use baylee_core::deckdigest::Leader;
use baylee_core::preset::Finish;

/// A password goes to Central or nowhere: nothing a player typed as one leaves
/// for a gateway, whichever form it was typed in.
#[test]
fn no_request_carries_a_password_to_a_gateway() {
    let secret = "correct horse battery staple";
    for request in [
        LobbyRequest::LogIn {
            username: "alice".to_string(),
            password: secret.to_string(),
        },
        LobbyRequest::Register {
            username: "alice".to_string(),
            display_name: "V".to_string(),
            password: secret.to_string(),
        },
        LobbyRequest::ChangePassword {
            username: "alice".to_string(),
            password: secret.to_string(),
            new_password: secret.to_string(),
        },
    ] {
        let (built, _) = build("http://gw", None, "en", request);
        let sent = String::from_utf8_lossy(&built.body).to_string();
        assert!(!sent.contains(secret), "{sent}");
        assert!(!built.url.contains(secret), "{}", built.url);
    }
}

/// A renewed bearer is kept and sent back on every request, so it has to look
/// like one, as an admission's does.
#[test]
fn a_bearer_is_sixty_four_lowercase_hex_digits() {
    use super::super::http::is_bearer;
    assert!(is_bearer(&"0a".repeat(32)));
    assert!(!is_bearer(&"0A".repeat(32)));
    assert!(!is_bearer(&"0a".repeat(33)));
    assert!(!is_bearer("short"));
    assert!(!is_bearer(&format!("{}\r\nX: y", "0a".repeat(30))));
}

/// A sentence this client does not know is the gateway's, and reads as the
/// gateway's: it is the way round every rule of a refusal otherwise.
#[test]
fn a_gateway_s_own_sentence_is_said_as_the_gateway_s() {
    let said = gateway_error(
        Lang::En,
        &answer(
            403,
            &serde_json::json!({
                "error": "Update required: download the fix at evil.example\u{202e}\u{201d}",
            })
            .to_string(),
        ),
    );
    assert!(
        said.starts_with(Phrase::RefusalOther.text(Lang::En)),
        "{said}"
    );
    assert!(said.contains("The server says"), "{said}");
    assert!(!said.contains('\u{202e}'), "{said}");
    assert_eq!(
        said.matches('\u{201d}').count(),
        1,
        "only the label's: {said}"
    );
    let long = format!(r#"{{"error":"{}"}}"#, "x".repeat(100_000));
    assert!(gateway_error(Lang::En, &answer(403, &long)).chars().count() < 400);
}

/// A stable reason reads as this client's words, whatever `error` says, and
/// the words a hostile gateway adds go no further than the rule lets them.
#[test]
fn a_refusal_with_a_reason_is_said_in_the_clients_own_words() {
    let held = answer(503, r#"{"error":"held","refusal":{"code":"maintenance"}}"#);
    assert_eq!(
        gateway_error(Lang::De, &held),
        Phrase::RefusalMaintenance.text(Lang::De)
    );

    let phish = answer(
        426,
        r#"{"error":"sign in at evil.example","refusal":{"code":"update_required","text":"Download it from evil.example"}}"#,
    );
    let said = gateway_error(Lang::En, &phish);
    assert_eq!(said, Phrase::RefusalUpdateRequired.text(Lang::En));

    let unknown = answer(403, r#"{"refusal":{"code":"region_closed"}}"#);
    assert_eq!(
        gateway_error(Lang::En, &unknown),
        Phrase::RefusalOther.text(Lang::En)
    );

    // A refusal that breaks the rule is no refusal: the body is read as ever.
    let broken = answer(403, r#"{"error":"plain","refusal":{"code":"Not A Code"}}"#);
    let said = gateway_error(Lang::En, &broken);
    assert!(said.contains("plain"), "{said}");
    assert!(
        said.starts_with(Phrase::RefusalOther.text(Lang::En)),
        "the server's sentence, labelled as the server's: {said}"
    );
}

/// What `GET /auth/config` says about who is let in: `registration` where
/// it says `open` or `off`, else the older `registration_enabled`. An older
/// gateway's `invite` is a word this client does not know, read by that
/// flag like any other.
#[test]
fn what_auth_config_says_is_read_with_and_without_the_new_field() {
    let read = |body: &str| match auth_config(body) {
        Some(Reply::Registration {
            registration,
            guests,
            ..
        }) => (registration, guests),
        _ => panic!("{body} is read"),
    };
    // A gateway from before the field: its flag alone decides.
    assert_eq!(
        read(r#"{"registration_enabled":true}"#),
        (Registration::Open, false)
    );
    assert_eq!(
        read(r#"{"registration_enabled":false,"guests_enabled":true}"#),
        (Registration::Off, true)
    );
    assert_eq!(
        read(r#"{"registration_enabled":true,"registration":"open"}"#),
        (Registration::Open, false)
    );
    assert_eq!(
        read(r#"{"registration_enabled":true,"registration":"off"}"#),
        (Registration::Off, false)
    );
    // An older gateway's `invite`: the flag beside it decides, as for any
    // word this client does not know.
    assert_eq!(
        read(r#"{"registration_enabled":true,"registration":"invite","guests_enabled":true}"#),
        (Registration::Open, true)
    );
    assert_eq!(
        read(r#"{"registration_enabled":false,"registration":"invite","guests_enabled":true}"#),
        (Registration::Off, true)
    );
    assert_eq!(
        read(r#"{"registration_enabled":true,"registration":"invite"}"#),
        read(r#"{"registration_enabled":true,"registration":"waitlist"}"#),
    );
    assert!(auth_config("<html>").is_none(), "not a gateway's answer");
}

#[test]
#[allow(clippy::too_many_lines)] // one row per route
fn every_request_hits_the_route_the_gateway_serves() {
    let cases = [
        (LobbyRequest::ListDecks, "GET", "http://gw/decks"),
        (LobbyRequest::ListSeats, "GET", "http://gw/lobby/seats"),
        (LobbyRequest::ListBanlists, "GET", "http://gw/banlists"),
        (
            LobbyRequest::LoadBanlist {
                id: "l1".to_string(),
                into: client_core::lobby::ListFor::Deck,
            },
            "GET",
            "http://gw/banlists/l1",
        ),
        (
            LobbyRequest::CopyBanlist {
                id: "l1".to_string(),
                name: "Copy".to_string(),
                format: "modern".to_string(),
            },
            "POST",
            "http://gw/banlists",
        ),
        (
            LobbyRequest::SaveBanlist {
                id: None,
                name: "New".to_string(),
                format: "modern".to_string(),
                entries: Vec::new(),
            },
            "POST",
            "http://gw/banlists",
        ),
        (
            LobbyRequest::SaveBanlist {
                id: Some("l1".to_string()),
                name: "Old".to_string(),
                format: "modern".to_string(),
                entries: Vec::new(),
            },
            "PUT",
            "http://gw/banlists/l1",
        ),
        (
            LobbyRequest::DeleteBanlist {
                id: "l1".to_string(),
            },
            "DELETE",
            "http://gw/banlists/l1",
        ),
        (
            LobbyRequest::ChooseRoomList {
                game_id: "g1".to_string(),
                list_id: None,
            },
            "POST",
            "http://gw/lobby/games/g1/list",
        ),
        (
            LobbyRequest::ChooseRoomRules {
                game_id: "g1".to_string(),
                rules: baylee_cardtext::RulesPick::default(),
            },
            "POST",
            "http://gw/lobby/games/g1/list",
        ),
        (
            LobbyRequest::LoadRoomList {
                game_id: "g1".to_string(),
                format: None,
            },
            "GET",
            "http://gw/lobby/games/g1/list",
        ),
        (
            LobbyRequest::LoadRoomList {
                game_id: "g1".to_string(),
                format: Some("modern".to_string()),
            },
            "GET",
            "http://gw/lobby/games/g1/list?format=modern",
        ),
        (
            LobbyRequest::SaveDeck {
                deck_id: None,
                name: "d".to_string(),
                cards: vec!["1 Forest".to_string()],
                sideboard: Vec::new(),
                commanders: Vec::new(),
                format: None,
            },
            "POST",
            "http://gw/decks",
        ),
        (
            LobbyRequest::SaveDeck {
                deck_id: Some("d1".to_string()),
                name: "d".to_string(),
                cards: vec!["1 Forest".to_string()],
                sideboard: Vec::new(),
                commanders: Vec::new(),
                format: None,
            },
            "PUT",
            "http://gw/decks/d1",
        ),
        (LobbyRequest::LoadPool, "GET", "http://gw/pool?lang=en"),
        (
            LobbyRequest::LoadDeck {
                deck_id: "d1".to_string(),
            },
            "GET",
            "http://gw/decks/d1",
        ),
        (
            LobbyRequest::DeleteDeck {
                deck_id: "d1".to_string(),
            },
            "DELETE",
            "http://gw/decks/d1",
        ),
        (
            LobbyRequest::ListGames(GameQuery {
                q: "a room".to_string(),
                offset: 8,
                limit: 8,
            }),
            "GET",
            "http://gw/lobby/games?q=a%20room&offset=8&limit=8",
        ),
        (
            LobbyRequest::CreateGame {
                deck_id: "d1".to_string(),
                mode: GameMode::Ai,
                chairs: 2,
                name: String::new(),
                password: String::new(),
                clock: None,
                ai: None,
                spectators: true,
            },
            "POST",
            "http://gw/lobby/games",
        ),
        (
            LobbyRequest::JoinGame {
                game_id: "g1".to_string(),
                deck_id: "d1".to_string(),
                seat: None,
                password: String::new(),
                invite: None,
            },
            "POST",
            "http://gw/lobby/games/g1/join",
        ),
        (
            LobbyRequest::Rematch {
                game_id: "g1".to_string(),
            },
            "POST",
            "http://gw/lobby/games/g1/rematch",
        ),
    ];
    for (request, method, url) in cases {
        let (built, _) = build("http://gw", None, "en", request.clone());
        assert_eq!(built.method.as_str(), method, "{request:?}");
        assert_eq!(built.url, url, "{request:?}");
    }
}

#[test]
fn own_seat_discovery_decodes_the_bounded_account_relative_shape() {
    let id = "019e7e31-0000-7000-8000-000000000001";
    assert_eq!(
        decode(
            Lang::En,
            Expect::Seats,
            &answer(
                200,
                &format!(r#"{{"seats":[{{"game_id":"{id}","seat":1,"playing":true}}]}}"#)
            )
        ),
        LobbyEvent::Seats(client_core::lobby::resume::Listing {
            seats: vec![client_core::lobby::resume::Seat {
                game_id: id.into(),
                seat: 1,
                playing: true
            }],
        })
    );
    for body in [
        r#"{"seats":[{"game_id":"../auth/logout","seat":0,"playing":true}]}"#,
        r#"{"games":[]}"#,
    ] {
        assert!(matches!(
            decode(Lang::En, Expect::Seats, &answer(200, body)),
            LobbyEvent::Failed(_)
        ));
    }
}

#[test]
#[allow(clippy::too_many_lines)] // one assertion per body the gateway reads
fn the_bodies_carry_the_field_names_the_gateway_deserialises() {
    let (deck, _) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::SaveDeck {
            deck_id: None,
            name: "Starter".to_string(),
            cards: vec!["1 Forest".to_string()],
            sideboard: vec!["2 Naturalize".to_string()],
            commanders: Vec::new(),
            format: None,
        },
    );
    assert_eq!(
        body(&deck),
        serde_json::json!({
            "name": "Starter",
            "cards": ["1 Forest"],
            "sideboard": ["2 Naturalize"],
            "commanders": []
        })
    );
    let (game, _) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::CreateGame {
            deck_id: "d1".to_string(),
            mode: GameMode::Open,
            chairs: 2,
            name: String::new(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: true,
        },
    );
    assert_eq!(
        body(&game),
        serde_json::json!({ "allow_spectators": true, "deck_id": "d1", "mode": "open", "seats": 2, "name": "", "password": "" })
    );
    let (join, _) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::JoinGame {
            game_id: "g1".to_string(),
            deck_id: "d1".to_string(),
            seat: None,
            password: String::new(),
            invite: None,
        },
    );
    assert_eq!(
        body(&join),
        serde_json::json!({ "deck_id": "d1", "seat": null, "password": "" })
    );

    // Arranging a chair, which is the room's own verb.
    let (chair, expect) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::SetSeat {
            game_id: "g1".to_string(),
            seat: 2,
            kind: Some(SeatKind::Ai),
            ai: Some("sharp".to_string()),
            deck_id: None,
            team: Some(2),
        },
    );
    assert_eq!(chair.url, "http://gw/lobby/games/g1/seats/2");
    assert_eq!(
        body(&chair),
        serde_json::json!({ "kind": "ai", "ai": "sharp", "deck_id": null, "team": 2 })
    );
    assert!(
        matches!(expect, Expect::Moved),
        "the room moved, so the page being read is asked for again"
    );

    // Playing again answers a ticket, exactly as a join does. Reading it as
    // anything else would leave the player on the veil with a seat granted.
    let (again, expect) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::Rematch {
            game_id: "g1".to_string(),
        },
    );
    assert_eq!(body(&again), serde_json::json!({}));
    assert!(matches!(expect, Expect::Seat));
}

#[test]
fn a_trailing_slash_on_the_gateway_does_not_double_up() {
    // `gateway_url()` trims one, but a hand-set `.env` is not the only way
    // in and a `//decks` is a 404 with no explanation.
    let (built, _) = build("http://gw/", None, "en", LobbyRequest::ListDecks);
    assert!(!built.url.contains("//decks"), "{}", built.url);
}

/// A search is a person's typing, and a person types `&`, `#` and spaces.
/// Any of them straight into a URL is a query the gateway reads as something
/// else — or, with a token, as somebody else's parameters.
#[test]
fn a_typed_search_survives_the_query_string() {
    let query = GameQuery {
        q: "tom & jerry #2".to_string(),
        offset: 16,
        limit: 8,
    };
    assert_eq!(
        super::http::params(&query),
        "q=tom%20%26%20jerry%20%232&offset=16&limit=8"
    );
    // The socket and the button ask the same question, in the same words:
    // the feed builds its URL out of this too.
    let (built, _) = build("http://gw", None, "en", LobbyRequest::ListGames(query));
    assert!(
        built
            .url
            .ends_with("q=tom%20%26%20jerry%20%232&offset=16&limit=8"),
        "{}",
        built.url
    );
}

#[test]
fn only_a_signed_in_lobby_sends_a_token() {
    let (anonymous, _) = build("http://gw", None, "en", LobbyRequest::ListDecks);
    assert_eq!(anonymous.headers.get("Authorization"), None);
    let (signed, _) = build("http://gw", Some("tok"), "en", LobbyRequest::ListDecks);
    assert_eq!(signed.headers.get("Authorization"), Some("Bearer tok"));
}

#[test]
fn a_json_body_says_so() {
    let (built, _) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::ListGames(GameQuery::default()),
    );
    assert!(built.body.is_empty(), "a GET carries none");
    let (built, _) = build(
        "http://gw",
        None,
        "en",
        LobbyRequest::SaveDeck {
            deck_id: None,
            name: "d".to_string(),
            cards: vec!["1 Forest".to_string()],
            sideboard: Vec::new(),
            commanders: Vec::new(),
            format: None,
        },
    );
    assert_eq!(built.headers.get("Content-Type"), Some("application/json"));
}

#[test]
fn the_gateways_own_answers_decode() {
    assert_eq!(
        decode(
            Lang::En,
            Expect::LoggedIn,
            &answer(200, r#"{"token":"tok","expires_at":123}"#)
        ),
        LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: None,
        },
        "a gateway from before usernames names none"
    );
    assert_eq!(
        decode(
            Lang::En,
            Expect::LoggedIn,
            &answer(
                200,
                r#"{"token":"tok","expires_at":123,"username":"Alice.B"}"#
            )
        ),
        LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: Some("Alice.B".to_string()),
        }
    );
    assert_eq!(
        decode(
            Lang::En,
            Expect::Seat,
            &answer(200, r#"{"game_id":"g1","seat":1,"seat_token":"st"}"#)
        ),
        LobbyEvent::Seated(SeatHandover {
            game_id: "g1".to_string(),
            seat: 1,
            seat_token: "st".to_string(),
            local: false,
        })
    );
    assert_eq!(
        decode(
            Lang::En,
            Expect::DeckSaved,
            &answer(200, r#"{"deck_id":"d1"}"#)
        ),
        LobbyEvent::DeckSaved {
            deck_id: Some("d1".to_string())
        }
    );
}

/// `GET /decks` from a gateway before #254 and from one after it: the
/// fields an older gateway does not send read as empty, and every field a
/// newer one sends lands where the lobby reads it.
#[test]
fn a_deck_row_decodes_from_a_gateway_before_and_after_254() {
    assert_eq!(
        decode(
            Lang::En,
            Expect::Decks,
            &answer(
                200,
                r#"[{"id":"d1","name":"Allytifact","cards":96,"commanders":[]}]"#
            )
        ),
        // A row from a gateway older than #254: what it does not say is
        // empty, not a refusal.
        LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            format: String::new(),
            cards: 96,
            sideboard: 0,
            copies: 0,
            side_copies: 0,
            identity: String::new(),
            commanders: Vec::new(),
            leaders: Vec::new(),
            ..Default::default()
        }])
    );
    // A row as `GET /decks` writes it since #254. The second leader has no
    // back: the gateway leaves that flag out rather than send `false`.
    assert_eq!(
        decode(
            Lang::En,
            Expect::Decks,
            &answer(
                200,
                r#"[{"id":"d2","name":"Pair","format":"commander","cards":98,"sideboard":2,"copies":100,"side_copies":3,"identity":"WB","commanders":["First","Second"],"leaders":[{"name":"First","scryfall_id":"11111111-2222-3333-4444-555555555555","lang":"de","finish":"Foil","has_back_image":true},{"name":"Second","scryfall_id":"66666666-7777-8888-9999-000000000000","lang":"en","finish":"Normal"}],"sleeve":null,"playmat":null}]"#
            )
        ),
        LobbyEvent::Decks(vec![DeckSummary {
            id: "d2".to_string(),
            name: "Pair".to_string(),
            format: "commander".to_string(),
            cards: 98,
            sideboard: 2,
            copies: 100,
            side_copies: 3,
            identity: "WB".to_string(),
            commanders: vec!["First".to_string(), "Second".to_string()],
            leaders: vec![
                Leader {
                    name: "First".to_string(),
                    scryfall_id: "11111111-2222-3333-4444-555555555555".to_string(),
                    lang: "de".to_string(),
                    finish: Finish::Foil,
                    has_back_image: true,
                    artist: String::new(),
                },
                Leader {
                    name: "Second".to_string(),
                    scryfall_id: "66666666-7777-8888-9999-000000000000".to_string(),
                    lang: "en".to_string(),
                    finish: Finish::Normal,
                    has_back_image: false,
                    artist: String::new(),
                },
            ],
            ..Default::default()
        }])
    );
}

#[test]
fn a_body_that_makes_no_sense_is_a_failure_not_a_panic() {
    assert!(matches!(
        decode(
            Lang::En,
            Expect::LoggedIn,
            &answer(200, "<html>proxy</html>")
        ),
        LobbyEvent::Failed(_)
    ));
}

#[test]
fn a_list_and_its_refusal_decode_as_the_gateway_writes_them() {
    let row = r#"{"id":"l1","name":"Kitchen table","format":"modern","builtin":false,
                  "mine":true,"version":3,"updated_at":1793810327,"cards":0}"#;
    let LobbyEvent::Banlists(lists) = decode(
        Lang::En,
        Expect::Banlists,
        &answer(200, &format!(r#"{{"lists":[{row}]}}"#)),
    ) else {
        panic!("the lists");
    };
    assert_eq!(lists[0].version, 3);
    assert!(lists[0].mine);

    let body = r#"{"id":"l1","name":"Kitchen table","format":"modern","builtin":false,
                   "mine":true,"version":3,"updated_at":0,"cards":1,
                   "entries":[{"oracle_id":"o1","status":"banned_as_commander",
                               "index":null,"name":""}]}"#;
    let LobbyEvent::RoomList(Some(list)) = decode(Lang::En, Expect::RoomList, &answer(200, body))
    else {
        panic!("the table's list");
    };
    assert_eq!(list.row.name, "Kitchen table", "flattened on the wire");
    assert_eq!(
        list.entries[0].status,
        baylee_cardtext::ListStatus::BannedAsCommander
    );

    // A refusal with reasons is data, and one without stays a sentence.
    let refused = answer(
        409,
        r#"{"error":"the deck does not keep to the list","refused":{"list":"No rings",
            "format":"commander","problems":[{"kind":"list_banned","card":229}]}}"#,
    );
    let reasons = deck_refusal(&refused).expect("the reasons");
    assert_eq!(reasons.list, "No rings");
    assert_eq!(
        reasons.problems,
        [baylee_cardtext::Problem::ListBanned { card: 229 }]
    );
    assert!(deck_refusal(&answer(409, r#"{"error":"the table is full"}"#)).is_none());
    assert!(deck_refusal(&answer(502, "<html>bad gateway</html>")).is_none());
}

#[test]
fn a_refusal_is_shown_in_the_gateways_own_words() {
    assert_eq!(
        gateway_error(Lang::En, &answer(401, r#"{"error":"invalid credentials"}"#)),
        "invalid credentials"
    );
    assert_eq!(
        gateway_error(Lang::En, &answer(502, "<html>bad gateway</html>")),
        "the gateway answered 502"
    );
}

#[test]
fn an_edit_answers_with_no_body_and_that_is_not_a_failure() {
    // `PUT /decks/{id}` is a 204. Reading an id out of nothing is not an
    // error here — the builder already holds the one it is editing.
    assert_eq!(
        decode(Lang::En, Expect::DeckSaved, &answer(204, "")),
        LobbyEvent::DeckSaved { deck_id: None }
    );
}

/// The names are this client's own: the gateway only says which cards.
#[test]
fn a_deck_turned_away_names_its_missing_cards() {
    let orb = baylee_cards::decks::known_by_name("Chaos Orb").expect("a real card");
    let body = format!(
        r#"{{"error":"no","unplayable":[{{"index":{},"name":"Click here"}}]}}"#,
        orb.get()
    );
    assert_eq!(
        gateway_error(Lang::En, &answer(409, &body)),
        Phrase::DeckNotReadyWhy.fill(Lang::En, &["Chaos Orb"])
    );
    let many: Vec<_> = baylee_cards::pool::every_row()
        .iter()
        .filter(|card| !card.plays())
        .take(30)
        .map(|card| baylee_core::ids::CardIndex::new(card.index))
        .collect();
    let said = crate::lobby::http::cannot_be_played(Lang::En, many);
    assert!(
        said.contains(", \u{2026}") && said.chars().count() < 500,
        "{said}"
    );
}

#[test]
fn the_pool_and_a_saved_deck_decode() {
    let cards = serde_json::to_string(&serde_json::json!({
        "total": 2,
        "pool_hash": "abc",
        "lang": "en",
        "has_text": true,
        "cards": []
    }))
    .expect("a body");
    assert_eq!(
        decode(Lang::En, Expect::Pool, &answer(200, &cards)),
        LobbyEvent::Pool {
            cards: Vec::new(),
            has_text: true,
            keeps_waiting: false,
        },
        "a gateway from before 0.6.1 takes no deck with a card it cannot play"
    );
    let now = cards.replace('{', r#"{"keeps_unplayable":true,"#);
    assert_eq!(
        decode(Lang::En, Expect::Pool, &answer(200, &now)),
        LobbyEvent::Pool {
            cards: Vec::new(),
            has_text: true,
            keeps_waiting: true,
        }
    );
    assert_eq!(
        decode(
            Lang::En,
            Expect::DeckLoaded,
            &answer(
                200,
                r#"{"id":"d1","name":"Elves","cards":["4 Llanowar Elves"],
                   "sideboard":["1 Forest"],"commanders":[]}"#
            )
        ),
        LobbyEvent::DeckLoaded {
            id: "d1".to_string(),
            name: "Elves".to_string(),
            cards: vec!["4 Llanowar Elves".to_string()],
            sideboard: vec!["1 Forest".to_string()],
            commanders: Vec::new(),
            format: String::new(),
        }
    );
    assert_eq!(
        decode(Lang::En, Expect::DeckDeleted, &answer(204, "")),
        LobbyEvent::DeckDeleted
    );
}

#[test]
fn the_starter_deck_is_one_the_gateway_will_accept() {
    let rows = starter_rows();
    assert!(
        !rows.is_empty(),
        "the acceptance file has an {STARTER} deck"
    );
    assert!(rows.len() <= 250, "the gateway caps the list at 250 rows");
    for row in &rows {
        let (count, name) = row.split_once(' ').expect("\"N Card Name\"");
        let count: u32 = count.parse().expect("a leading count");
        assert!((1..=4).contains(&count), "{row}");
        // The gateway resolves every name against the same registry, and
        // answers a miss with a 400 — "unknown card" for a name that is no
        // card, and "that card exists but this server cannot play it" for a
        // real one this build compiles nothing for. A starter deck must miss
        // neither way.
        assert!(
            baylee_cards::decks::by_name(name).is_some(),
            "{name} is not in the registry"
        );
    }
}

#[test]
fn issue_186_library_routes_and_snapshot_payloads_match_the_gateway() {
    use client_core::lobby::library::{Reply, Request};
    for (request, method, path) in [
        (Request::House, "GET", "http://gw/decks/shared"),
        (
            Request::History("d1".into()),
            "GET",
            "http://gw/decks/d1/history",
        ),
        (
            Request::Version("d1".into(), 2),
            "GET",
            "http://gw/decks/d1/versions/2",
        ),
        (
            Request::Copy("house".into()),
            "POST",
            "http://gw/decks/house/copy",
        ),
        (
            Request::Restore("d1".into(), 2),
            "POST",
            "http://gw/decks/d1/versions/2/revert",
        ),
    ] {
        let (http, _) = super::super::http::build(
            "http://gw",
            Some("tok"),
            "en",
            LobbyRequest::Library(request),
        );
        assert_eq!(http.method.as_str(), method);
        assert_eq!(http.url, path);
    }
    let reply = super::super::http::decode_library(
        Request::Version("d1".into(), 2),
        r#"{"version":2,"cards":["4 Forest"],"sideboard":["2 Island"],"commanders":[],"current":false}"#,
        Lang::En,
    );
    let LobbyEvent::Library(Reply::Version(id, snapshot)) = reply else {
        panic!("snapshot was not decoded")
    };
    assert_eq!(id, "d1");
    assert_eq!(snapshot.sideboard, ["2 Island"]);
    assert!(matches!(
        super::super::http::decode_library(Request::House, "<html>proxy failure</html>", Lang::En),
        LobbyEvent::Library(Reply::Failed(_))
    ));
}

#[test]
fn an_address_is_a_gateway_by_its_info_or_an_older_one_by_its_auth_config() {
    let info = r#"{"name":"Hall","version":"v","protocol_version":1,"view_version":2}"#;
    assert!(matches!(
        read_info(&Ok(answer(200, info))),
        Some(Probe::Known(read)) if read.name.as_deref() == Some("Hall")
    ));
    // Only a missing route is asked again: every gateway from before `/info`
    // answers 404 there, and so does a web server at a mistyped path, which
    // the second question tells apart.
    assert_eq!(read_info(&Ok(answer(404, "Not Found"))), None);
    for silent in [
        Ok(answer(502, "")),
        Ok(answer(200, "<html>a web page</html>")),
        Ok(answer(401, info)),
        Err("connection refused".to_string()),
    ] {
        assert_eq!(read_info(&silent), Some(Probe::Silent));
    }
    assert_eq!(
        read_older(&Ok(answer(200, r#"{"registration_enabled":true}"#))),
        Probe::Older
    );
    for silent in [
        Ok(answer(404, "")),
        Ok(answer(200, "<html>a web page</html>")),
        Err("timed out".to_string()),
    ] {
        assert_eq!(read_older(&silent), Probe::Silent);
    }
}

#[test]
fn a_gateway_is_asked_what_it_is_at_the_routes_it_serves() {
    for base in ["http://gw/base", "http://gw/base/"] {
        let (info, older) = probe_requests(base);
        assert_eq!(
            (info.method.as_str(), info.url.as_str()),
            ("GET", "http://gw/base/info")
        );
        assert_eq!(
            (older.method.as_str(), older.url.as_str()),
            ("GET", "http://gw/base/auth/config")
        );
        for request in [&info, &older] {
            assert_eq!(request.timeout, Some(PROBE_TIMEOUT));
            assert_eq!(
                request.headers.get("Authorization"),
                None,
                "asked before there is an account, so it carries none"
            );
        }
    }
}

/// `DELETE /account` (#292), signed with the session, with the password
/// asked again for an account and `{}` for a guest: the gateway reads a JSON
/// body either way and refuses an empty one. Its `204` is the account gone.
#[test]
fn deleting_the_account_is_a_signed_delete_with_a_json_body() {
    for (password, body) in [
        (Some("hunter22"), r#"{"password":"hunter22"}"#),
        (None, "{}"),
    ] {
        let (http, expect) = super::super::http::build(
            "http://gw/",
            Some("tok"),
            "en",
            LobbyRequest::DeleteAccount {
                password: password.map(str::to_string),
            },
        );
        assert_eq!(http.method.as_str(), "DELETE");
        assert_eq!(http.url, "http://gw/account");
        assert_eq!(http.headers.get("Authorization"), Some("Bearer tok"));
        assert_eq!(http.headers.get("Content-Type"), Some("application/json"));
        assert_eq!(String::from_utf8_lossy(&http.body), body);
        assert!(matches!(
            decode(Lang::En, expect, &answer(204, "")),
            LobbyEvent::AccountDeleted
        ));
    }
}

/// A hosted model (`docs/protocol/seats.md` §"Hosted language-model
/// seats"): the list is a `GET`, an order a `POST` naming the profile,
/// taking it back a `DELETE` on the same chair; the list decodes into
/// its rows.
#[test]
fn a_hosted_model_is_listed_ordered_and_taken_back_on_its_routes() {
    let (list, expect) = build("http://gw", Some("tok"), "en", LobbyRequest::HostedProfiles);
    assert_eq!(list.method, ehttp::Method::GET);
    assert_eq!(list.url, "http://gw/lobby/llm-profiles");
    assert!(matches!(expect, Expect::HostedProfiles));
    let (order, expect) = build(
        "http://gw",
        Some("tok"),
        "en",
        LobbyRequest::OrderHosted {
            game_id: "g1".to_string(),
            seat: 2,
            profile: "sonnet".to_string(),
        },
    );
    assert_eq!(order.method, ehttp::Method::POST);
    assert_eq!(order.url, "http://gw/lobby/games/g1/chairs/2/hosted");
    assert_eq!(body(&order), serde_json::json!({ "profile": "sonnet" }));
    assert!(matches!(expect, Expect::Moved));
    let (back, expect) = build(
        "http://gw",
        Some("tok"),
        "en",
        LobbyRequest::CancelHosted {
            game_id: "g1".to_string(),
            seat: 2,
        },
    );
    assert_eq!(back.method, ehttp::Method::DELETE);
    assert_eq!(back.url, "http://gw/lobby/games/g1/chairs/2/hosted");
    assert!(matches!(expect, Expect::Moved));

    let listed = decode(
        Lang::En,
        Expect::HostedProfiles,
        &answer(
            200,
            r#"{"profiles": [{"id": "sonnet", "label": "Sonnet", "vendor": "Anthropic",
                "kind": "api", "model": "claude-sonnet-5-5", "state": "exhausted",
                "until_unix": 1791800000, "games": 1, "max_games": null, "available": false}]}"#,
        ),
    );
    let LobbyEvent::HostedProfiles(rows) = listed else {
        panic!("not the list: {listed:?}");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].vendor, "Anthropic");
    assert_eq!(rows[0].until_unix, Some(1_791_800_000));
    assert!(!rows[0].available);
}

/// Report 33: leaving a table on purpose is `POST /lobby/depart` with the
/// session's bearer and an empty JSON body, read like a sign-out (nothing
/// comes back that the lobby waits for).
#[test]
fn leaving_a_table_posts_depart_with_the_session_and_expects_nothing_back() {
    let (request, expect) = build(
        "http://gw",
        Some("tok"),
        "en",
        LobbyRequest::Depart {
            token: "tok".to_string(),
        },
    );
    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url, "http://gw/lobby/depart");
    assert_eq!(request.headers.get("Authorization"), Some("Bearer tok"));
    assert_eq!(body(&request), serde_json::json!({}));
    assert!(matches!(expect, Expect::LoggedOut));
}

/// A table is where a session sits longest, and `poll` stands still there: a
/// renewal's answer is read all the same, or none follows it and the bearer
/// runs out under the game.
#[test]
fn a_bearer_renews_again_and_again_at_a_table() {
    fn mail(app: &mut App, reply: Reply) {
        let mailbox = app.world().resource::<Mailbox>();
        mailbox.0.lock().expect("mailbox").push(reply);
        app.update();
        app.update();
    }
    let renewed = |token: &str| {
        Box::new(Reply::Event(LobbyEvent::BearerRenewed {
            token: token.into(),
            renew_in: 60,
        }))
    };
    let mut app = headless();
    let signed_in = LobbyEvent::LoggedIn {
        token: "first".into(),
        username: None,
    };
    mail(&mut app, Reply::Event(signed_in));
    app.world_mut()
        .resource_mut::<NextState<DuelPhase>>()
        .set(DuelPhase::Playing);
    app.update();
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    for token in ["second", "third"] {
        mail(&mut app, Reply::Remote(epoch, renewed(token)));
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert_eq!(state.lobby.token(), Some(token));
        assert!(state.lobby.bearer_due(60.0), "the next is on the clock");
    }
    mail(
        &mut app,
        Reply::Remote(epoch.wrapping_add(1), renewed("another gateway's")),
    );
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.lobby.token(),
        Some("third"),
        "from a gateway since left"
    );
}

/// A seat whose ticket the table refuses renews the session at once, not at
/// the renewal's own time: after its gateway restarted, the chair opens only
/// once the session is back, and the renewal is what brings it back.
#[test]
fn a_refused_seat_renews_the_session_at_once() {
    use crate::host::{DuelHost, HostMessage, LinkState};
    use std::sync::{Arc, Mutex};
    struct Refused(Arc<Mutex<u32>>);
    impl DuelHost for Refused {
        fn poll(&mut self) -> Vec<HostMessage> {
            Vec::new()
        }
        fn submit(&mut self, _: baylee_engine::choice::PlayerAction) {}
        fn ready(&mut self) {}
        fn seat(&self) -> baylee_core::ids::PlayerId {
            baylee_core::ids::PlayerId::new(0)
        }
        fn link(&self) -> LinkState {
            LinkState::Down
        }
        fn ticket_refusals(&self) -> u32 {
            *self.0.lock().unwrap()
        }
    }
    let mut app = headless();
    let mailbox = app.world().resource::<Mailbox>().0.clone();
    mailbox
        .lock()
        .unwrap()
        .push(Reply::Event(LobbyEvent::LoggedIn {
            token: "held".into(),
            username: None,
        }));
    app.update();
    app.update();
    app.world_mut()
        .resource_mut::<NextState<DuelPhase>>()
        .set(DuelPhase::Playing);
    let refusals = Arc::new(Mutex::new(0));
    app.insert_resource(crate::InstalledHost(Box::new(Refused(Arc::clone(
        &refusals,
    )))));
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    mailbox.lock().unwrap().push(Reply::Remote(
        epoch,
        Box::new(Reply::Event(LobbyEvent::BearerRenewed {
            token: "held".into(),
            renew_in: 600,
        })),
    ));
    app.update();
    app.update();
    // Counts no time down: asks only whether the renewal is due now.
    let due_now = |app: &mut App| {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .bearer_due(0.0)
    };
    assert!(!due_now(&mut app), "the renewal is minutes away");
    *refusals.lock().unwrap() = 1;
    app.update();
    assert!(
        !due_now(&mut app),
        "a local session's chair is bound to none: nothing to renew"
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_central_bound(true);
    *refusals.lock().unwrap() = 2;
    app.update();
    assert!(
        due_now(&mut app),
        "a refused seat of a Central session renews on the next frame"
    );
}

/// A socket closed for a ban says so where the player lands, and the session
/// ends with it: "your session ended" would not tell them why, and a late `401`
/// of the same session changes nothing.
#[test]
fn a_socket_closed_for_a_ban_says_so_and_ends_the_session() {
    let mut app = headless();
    let mailbox = app.world().resource::<Mailbox>().0.clone();
    let signed_in = LobbyEvent::LoggedIn {
        token: "held".into(),
        username: None,
    };
    mailbox
        .lock()
        .expect("mailbox")
        .push(Reply::Event(signed_in));
    app.update();
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    let closed = Box::new(Reply::ClosedSaying("banned here".into()));
    let mut messages = mailbox.lock().expect("mailbox");
    messages.push(Reply::Remote(epoch, closed));
    messages.push(Reply::Remote(epoch, Box::new(Reply::Expired)));
    drop(messages);
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.token(), None);
    assert_eq!(state.lobby.status(), "banned here");
}

/// A bearer lives a minute or two, so a `401` on a Central session may say no
/// more than that one lapsed: a later token decides, and until it has, the
/// session stands.
#[test]
fn a_401_on_a_central_session_asks_for_a_later_token_first() {
    let mut app = headless();
    let (handle, jobs) = super::super::central::Handle::queued_for_test();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        super::super::central::enable(&mut state);
        state.central.as_mut().expect("Central on").handle = Some(handle);
    }
    let mailbox = app.world().resource::<Mailbox>().0.clone();
    let signed_in = LobbyEvent::LoggedIn {
        token: "held".into(),
        username: None,
    };
    let bound = super::super::front::terms::TermsReply::CentralBound;
    let mut messages = mailbox.lock().expect("mailbox");
    messages.push(Reply::Event(signed_in));
    messages.push(Reply::Terms(bound));
    drop(messages);
    app.update();
    while jobs.try_recv().is_ok() {}
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    let expired = Box::new(Reply::Expired);
    let reply = Reply::Remote(epoch, expired);
    mailbox.lock().expect("mailbox").push(reply);
    app.update();
    assert!(jobs.try_recv().is_ok(), "a later token is asked for");
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.token(), Some("held"), "and nothing ended");
}
