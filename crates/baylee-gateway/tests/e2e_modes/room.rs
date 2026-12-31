use super::cases::{Case, Kind};
use crate::common;
use baylee_cards::draft::{DraftLobby, DraftSet, DraftSets};
use baylee_core::preset::GameType;
use serde_json::{Value, json};

pub(super) struct Game {
    pub id: String,
    pub token: String,
    pub host: String,
}

pub(super) fn post(port: u16, host: &str, path: &str, body: &Value) -> Value {
    let extra = format!(
        "{}: {}\r\n",
        baylee_protocol::GAME_TYPES_HEADER,
        baylee_protocol::GAME_TYPES
    );
    let (status, reply) =
        common::http_with(port, "POST", path, Some(host), &body.to_string(), &extra);
    assert_eq!(status, 200, "{path}: {reply}");
    serde_json::from_str(&reply).unwrap()
}

fn list(case: Case, partner: bool) -> (Vec<String>, Vec<String>) {
    let format = case.format;
    let (cards, commanders) = match (format, partner) {
        ("commander" | "highlander", _) if case.kind == Kind::Official => {
            let commander = format == "commander";
            let cards = json!([
                "51 Forest",
                if commander { "24 Swamp" } else { "25 Swamp" },
                "1 Gigantosaurus",
                "1 Llanowar Elves",
                "1 Elvish Mystic",
                "1 Craw Wurm",
                "1 Centaur Courser",
                "1 Leatherback Baloth",
                "1 Grizzly Bears",
                "1 Runeclaw Bear",
                "1 Kalonian Tusker",
                "1 Colossal Dreadmaw",
                "1 Garruk's Companion",
                "1 Nessian Courser",
                "1 Giant Spider",
                "1 Duskdale Wurm",
                "1 Ancient Brontodon",
                "1 Vorstclaw",
                "1 Alpine Grizzly",
                "1 Quilled Slagwurm",
                "1 Enormous Baloth",
                "1 Fyndhorn Elves",
                "1 Trained Armodon",
                "1 Spined Wurm",
                "1 Terra Stomper",
                "1 Yargle, Glutton of Urborg"
            ]);
            (
                cards,
                if commander {
                    json!(["Yargle and Multani"])
                } else {
                    json!([])
                },
            )
        }
        _ if case.kind == Kind::Official => (
            json!([
                "32 Forest",
                "12 Plains",
                "4 Llanowar Elves",
                "4 Gigantosaurus",
                "4 Savannah Lions",
                "4 Serra Angel"
            ]),
            json!([]),
        ),
        ("commander", _) => (
            json!(["39 Swamp", "60 Rat Colony"]),
            json!(["Yargle, Glutton of Urborg"]),
        ),
        ("highlander", false) => (json!(["40 Swamp", "60 Rat Colony"]), json!([])),
        ("highlander", true) => (json!(["40 Plains", "60 Hare Apparent"]), json!([])),
        ("standard", true) => (
            json!([
                "36 Forest",
                "4 Llanowar Elves",
                "4 Llanowar Stalker",
                "4 Gigantosaurus",
                "4 Elvish Archdruid",
                "4 Dwynen's Elite",
                "4 Elvish Regrower"
            ]),
            json!([]),
        ),
        ("standard", false) | (_, true) => (
            json!([
                "24 Mountain",
                "4 Boltwave",
                "4 Burst Lightning",
                "4 Lightning Strike",
                "4 Courageous Goblin",
                "4 Searslicer Goblin",
                "4 Goblin Boarders",
                "4 Firespitter Whelp",
                "4 Dragon Trainer",
                "4 Fanatical Firebrand"
            ]),
            json!([]),
        ),
        _ => (json!(["24 Swamp", "36 Rat Colony"]), json!([])),
    };
    (
        serde_json::from_value(cards).unwrap(),
        serde_json::from_value(commanders).unwrap(),
    )
}

pub(super) fn host_list(case: Case) -> baylee_cards::decks::LoadedDeck {
    let (main, commanders) = list(case, false);
    baylee_cards::decks::from_lines("First", &main, &[], &commanders).unwrap()
}

fn deck(port: u16, host: &str, case: Case, partner: bool) -> Value {
    let (cards, commanders) = list(case, partner);
    let reply = post(
        port,
        host,
        "/decks",
        &json!({"name":if partner {"Second"} else {"First"},"format":case.format,"cards":cards,"commanders":commanders}),
    );
    reply["deck_id"].clone()
}

pub(super) fn open(port: u16, case: Case, n: usize) -> Game {
    let host = common::login(port, &format!("matrix{n}"), "Host");
    if case.kind.limited() {
        return limited(port, host, case);
    }
    let (game, first) = waiting(port, case, host);
    let (host, id) = (&game.host, &game.id);
    let ask =
        |door: &str, body: Value| post(port, host, &format!("/lobby/games/{id}/{door}"), &body);
    let setup = case.setup();
    let partner = (setup.two_headed_giant && !setup.modes.same_deck && case.format != "commander")
        .then(|| deck(port, host, case, true));
    for at in 0..case.seats {
        let mut edit = if at == 0 {
            json!({})
        } else {
            json!({"kind":"ai","ai":"steady"})
        };
        if case.kind.game() == GameType::Teams {
            edit["team"] = json!(1 + at % 2);
        } else if at == 0 {
            continue;
        }
        if at > 0 && !setup.modes.same_deck {
            edit["deck_id"] = if at % 2 == 1 {
                partner.as_ref().unwrap_or(&first)
            } else {
                &first
            }
            .clone();
        }
        ask(&format!("seats/{at}"), edit);
    }
    ask("ready", json!({"ready":true}));
    ask("start", json!({}));
    game
}

pub(super) fn waiting(port: u16, case: Case, host: String) -> (Game, Value) {
    let first = deck(port, &host, case, false);
    let create = post(
        port,
        &host,
        "/lobby/games",
        &json!({"mode":"open","seats":case.seats,"deck_id":first}),
    );
    let id = create["game_id"].as_str().unwrap().to_owned();
    let ask =
        |door: &str, body: Value| post(port, &host, &format!("/lobby/games/{id}/{door}"), &body);
    ask(
        "configure",
        json!({"name":"Matrix","chairs":case.seats,"setup":case.setup()}),
    );
    ask(
        "list",
        json!({"rules":{"formats":[{"format":case.format}],"strict":true}}),
    );
    let game = Game {
        id,
        token: create["seat_token"].as_str().unwrap().to_owned(),
        host,
    };
    (game, first)
}

fn limited(port: u16, host: String, case: Case) -> Game {
    let source = if case.kind == Kind::Sealed {
        let (status, body) = common::http(port, "GET", "/lobby/draft/sets", Some(&host), "");
        assert_eq!(status, 200);
        let sets: DraftSets = serde_json::from_str(&body).unwrap();
        let set = sets.sets.into_iter().find(DraftSet::full_size).unwrap();
        json!({"Sealed":{"set":set.code}})
    } else {
        json!({"Booster":{"set":"DRK"}})
    };
    let draft = |cmd: Value| {
        let reply = post(port, &host, "/lobby/draft", &cmd);
        serde_json::from_value::<DraftLobby>(reply)
            .unwrap()
            .current
            .unwrap()
    };
    let pod = draft(json!({"Create":{"name":"Matrix","seats":case.seats,"source":source}}))
        .room
        .id;
    let mut table = draft(json!({"Start":{"id":pod}}));
    while let Some(view) = &table.view
        && !view.pack.is_empty()
    {
        table = draft(
            json!({"Act":{"id":pod,"action":{"Pick":{"round":view.round,"pick":view.pick,"index":0}}}}),
        );
    }
    let table = draft(json!({"Act":{"id":pod,"action":"AutoBuild"}}));
    let id = draft(json!({"Play":{"id":pod,"round":table.round}}))
        .game_id
        .unwrap();
    let seat = post(port, &host, &format!("/lobby/games/{id}/seat"), &json!({}));
    Game {
        id,
        token: seat["seat_token"].as_str().unwrap().to_owned(),
        host,
    }
}

#[test]
fn official_range_checks_only_the_list_that_will_play() {
    let gw = common::spawn_gateway("range");
    let port = gw.port;
    let host = common::login(port, "host", "Host");
    let guest = common::login(port, "guest", "Guest");
    let first = post(
        port,
        &host,
        "/decks",
        &json!({"name":"First","cards":["24 Forest","36 Grizzly Bears"]}),
    );
    let unused = post(
        port,
        &guest,
        "/decks",
        &json!({"name":"Spare","cards":["59 Forest","1 Karn, the Great Creator"]}),
    );
    let create = post(
        port,
        &host,
        "/lobby/games",
        &json!({"mode":"open","seats":6,"deck_id":first["deck_id"]}),
    );
    let id = create["game_id"].as_str().unwrap();
    for (mask, expected) in [(0, 400), (4, 200)] {
        let setup = Case {
            kind: Kind::Official,
            seats: 6,
            mask,
            format: "modern",
        }
        .setup();
        post(
            port,
            &host,
            &format!("/lobby/games/{id}/configure"),
            &json!({"name":"Range","chairs":6,"setup":setup}),
        );
        let extra = format!(
            "{}: {}\r\n",
            baylee_protocol::GAME_TYPES_HEADER,
            baylee_protocol::GAME_TYPES
        );
        let (status, body) = common::http_with(
            port,
            "POST",
            &format!("/lobby/games/{id}/join"),
            Some(&guest),
            &json!({"deck_id":unused["deck_id"]}).to_string(),
            &extra,
        );
        if status == 400 {
            assert!(body.contains("Unavailable in Emperor: Karn"), "{body}");
        }
        assert_eq!(status, expected, "shared deck {}", setup.modes.same_deck);
    }
}
