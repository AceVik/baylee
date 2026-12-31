//! End-to-end tests for what a host lets a table admit
//! (`docs/protocol/bans.md` §"Ban lists"): several formats, a list for one of
//! them or for all, bans that must be kept or only warn, and what a client
//! before 0.5.0 reads of it.
//!
//! How a deck finds its format and its bans is the gateway's own unit tests
//! (`lobby/rules/tests.rs`); what only this can see is that every door, the
//! listing and the start agree on it.

use crate::common;
use crate::e2e_banlists::{id_of, new_list, oracle_of, write_cards};
use baylee_catalog::{Catalog, scryfall};
use common::{attach_agent, http, json_field, login, spawn_gateway};
use serde_json::{Value, json};

/// A table and the two at it.
struct Two {
    port: u16,
    host: String,
    guest: String,
    game: String,
}

impl Two {
    fn open(port: u16) -> Self {
        let host = login(port, "host", "Host");
        let guest = login(port, "guest", "Guest");
        let (status, body) = http(port, "POST", "/lobby/games", Some(&host), r#"{"seats":2}"#);
        assert_eq!(status, 200, "open room: {body}");
        Self {
            port,
            host,
            guest,
            game: json_field(&body, "game_id").to_string(),
        }
    }

    fn ask(&self, who: &str, method: &str, door: &str, body: &Value) -> (u16, Value) {
        let path = format!("/lobby/games/{}/{door}", self.game);
        let text = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (status, answer) = http(self.port, method, &path, Some(who), &text);
        (status, serde_json::from_str(&answer).unwrap_or(Value::Null))
    }

    /// The host's choice, which has to be taken.
    fn rule(&self, rules: &Value) {
        let (status, answer) = self.ask(&self.host, "POST", "list", &json!({"rules": rules}));
        assert_eq!(status, 200, "{answer}");
    }

    /// The table as `who` sees it.
    fn row(&self, who: &str) -> Value {
        let (status, body) = http(self.port, "GET", "/lobby/games", Some(who), "");
        assert_eq!(status, 200, "{body}");
        let page: Value = serde_json::from_str(&body).expect("a page");
        let rows = page["games"].as_array().expect("games");
        let found = rows.iter().find(|row| row["id"] == *self.game);
        found.expect("the table is listed").clone()
    }

    fn deck(&self, who: &str, name: &str, rows: &[&str], format: &str) -> Value {
        let body = json!({"name": name, "cards": rows, "format": format}).to_string();
        let (status, body) = http(self.port, "POST", "/decks", Some(who), &body);
        assert_eq!(status, 200, "create deck: {body}");
        json!({"deck_id": json_field(&body, "deck_id")})
    }
}

/// A catalog in which Modern bans Sol Ring and Legacy does not.
async fn catalog(url: &str) {
    let card = |n: u32, name: &str, modern: &str| scryfall::Card {
        id: format!("00000000-0000-4000-8000-{n:012}"),
        oracle_id: Some(oracle_of(name).to_owned()),
        lang: "en".to_owned(),
        set: "abc".to_owned(),
        set_name: Some("Set abc".to_owned()),
        collector_number: n.to_string(),
        released_at: Some("2020-01-01".to_owned()),
        rarity: Some("rare".to_owned()),
        name: name.to_owned(),
        type_line: Some("Artifact".to_owned()),
        legalities: [("modern", modern), ("legacy", "legal")]
            .map(|(format, word)| (format.to_owned(), word.to_owned()))
            .into(),
        ..scryfall::Card::default()
    };
    let catalog = Catalog::connect(url).await.unwrap();
    catalog
        .upsert(&[card(1, "Sol Ring", "banned"), card(2, "Forest", "legal")])
        .await
        .unwrap();
    catalog.bump_data_version().await.unwrap();
}

const RINGED: [&str; 2] = ["59 Forest", "1 Sol Ring"];

/// Two formats and only a warning: the deck sits, its chair says why, and the
/// game starts. The same table made strict turns it away at every door.
#[tokio::test(flavor = "multi_thread")]
async fn a_table_of_two_formats_warns_or_refuses_as_its_host_says() {
    let gw = spawn_gateway("rules_two_formats");
    let _agent = attach_agent(&gw).await;
    catalog(&gw.database_url()).await;
    let two = Two::open(gw.port);
    let formats = json!([{"format": "modern"}, {"format": "legacy"}]);
    two.rule(&json!({"formats": formats, "strict": false}));
    let row = two.row(&two.guest);
    assert_eq!(row["rules"]["terms"]["formats"], formats);
    assert_eq!(row["rules"]["terms"]["strict"], false);
    assert_eq!(row["rules"]["terms"]["bans"], "format");
    assert_eq!(row["rules"]["format"], Value::Null, "an old client: any");
    assert_eq!(row["rules"]["list"], Value::Null, "and nothing refused");

    let modern = two.deck(&two.guest, "Modern", &RINGED, "modern");
    let legacy = two.deck(&two.guest, "Legacy", &RINGED, "legacy");
    let (status, answer) = two.ask(&two.guest, "POST", "join", &modern);
    assert_eq!(status, 200, "{answer}");
    let chair = &two.row(&two.guest)["seats"][1];
    assert_eq!(chair["deck_warning"]["format"], "modern");
    assert_eq!(chair["deck_warning"]["problems"][0]["kind"], "banned");
    assert_eq!(chair["off_list"], false, "nobody turns it away");

    // Must be kept: seated it is marked, and refused at its next ready.
    two.rule(&json!({"formats": formats, "strict": true}));
    let chair = &two.row(&two.guest)["seats"][1];
    assert_eq!(chair["off_list"], true, "{chair}");
    let (status, answer) = two.ask(&two.guest, "POST", "ready", &json!({}));
    assert_eq!(status, 409, "{answer}");
    assert_eq!(answer["refused"]["format"], "modern");
    assert_eq!(answer["refused"]["problems"][0]["kind"], "list_banned");
    assert!(answer["error"].as_str().expect("words").contains("Choose"));
    // The same cards as a Legacy deck keep to Legacy.
    let (status, answer) = two.ask(&two.guest, "POST", "seats/1", &legacy);
    assert_eq!(status, 200, "{answer}");
    assert!(two.row(&two.guest)["seats"][1]["deck_warning"].is_null());
    let (status, answer) = two.ask(&two.guest, "POST", "seats/1", &modern);
    assert_eq!(status, 409, "the chair's door: {answer}");

    // And as a warning again it plays.
    two.rule(&json!({"formats": formats, "strict": false}));
    let forest = two.deck(&two.host, "Forests", &["60 Forest"], "modern");
    for (who, door, body) in [
        (&two.guest, "seats/1", &modern),
        (&two.host, "seats/0", &forest),
        (&two.guest, "ready", &json!({"ready": true})),
        (&two.host, "ready", &json!({"ready": true})),
        (&two.host, "start", &Value::Null),
    ] {
        let (status, answer) = two.ask(who, "POST", door, body);
        assert_eq!(status, 200, "{door}: {answer}");
    }
    let row = two.row(&two.host);
    assert_eq!(row["state"], "playing");
    assert_eq!(row["rules"]["terms"]["formats"], formats);
}

/// A list of the host's own for one of two formats, and another for all: who
/// reads what of them, and that a private one names nothing to the host.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_of_its_own_holds_for_the_format_it_was_given() {
    let gw = spawn_gateway("rules_own_lists");
    let two = Two::open(gw.port);
    let passer = login(gw.port, "passer", "Passer");
    let ring = oracle_of("Sol Ring");
    let all = new_list(gw.port, &two.host, "House rules", "freeform");
    let ours = new_list(gw.port, &two.host, "No rings", "modern");
    write_cards(gw.port, &two.host, id_of(&ours), &[(ring, "banned")]);
    two.rule(&json!({
        "formats": [
            {"format": "modern", "bans": "list", "list_id": id_of(&ours)},
            {"format": "legacy"},
            {"format": "pauper", "bans": "none"}
        ],
        "bans": "list", "list_id": id_of(&all), "strict": false
    }));

    let terms = |who: &str| two.row(who)["rules"]["terms"].clone();
    let mine = terms(&two.host);
    assert_eq!(mine["formats"][0]["list"]["id"], ours["id"]);
    assert_eq!(mine["list"]["name"], "House rules");
    let theirs = terms(&passer);
    assert_eq!(theirs["formats"][0]["bans"], "list");
    assert_eq!(theirs["formats"][0]["list"], json!({"builtin": false}));
    assert_eq!(theirs["formats"][2]["bans"], "none");

    let ringed = two.deck(&two.guest, "Ringed", &RINGED, "modern");
    let (status, answer) = two.ask(&two.guest, "POST", "join", &ringed);
    assert_eq!(status, 200, "{answer}");
    assert_eq!(terms(&two.guest)["formats"][0]["list"]["name"], "No rings");
    assert!(terms(&two.guest)["formats"][0]["list"]["id"].is_null());
    let warned = |who: &str| two.row(who)["seats"][1]["deck_warning"].clone();
    assert_eq!(warned(&two.guest)["problems"][0]["kind"], "list_banned");
    assert_eq!(warned(&two.host)["problems"], json!([]));
    assert_eq!(warned(&two.host)["hidden"], json!(["room_list"]));

    // Each list is read by the format it holds for.
    let read = |format: &str| {
        let (status, list) = two.ask(
            &two.guest,
            "GET",
            &format!("list?format={format}"),
            &Value::Null,
        );
        (status, list["name"].clone())
    };
    assert_eq!(read("modern"), (200, json!("No rings")));
    assert_eq!(read("legacy"), (200, json!("House rules")));
    assert_eq!(read("pauper").0, 404, "no list holds there");

    // An edit reaches the waiting table's warnings at the next door.
    write_cards(gw.port, &two.host, id_of(&ours), &[]);
    let (status, _) = two.ask(&two.guest, "POST", "ready", &json!({}));
    assert_eq!(status, 200);
    let left = warned(&two.guest);
    assert!(
        left["problems"].as_array().is_none_or(Vec::is_empty),
        "{left}"
    );
}

/// What a choice may not be, each with words that say what to do.
#[tokio::test(flavor = "multi_thread")]
async fn a_choice_that_cannot_be_read_changes_nothing() {
    let gw = spawn_gateway("rules_refused");
    let two = Two::open(gw.port);
    let modern = new_list(gw.port, &two.host, "Ours", "modern");
    let theirs = new_list(gw.port, &two.guest, "Theirs", "freeform");
    let nine: Vec<Value> = (0..9).map(|n| json!({"format": format!("f{n}")})).collect();
    let refused = |body: Value| two.ask(&two.host, "POST", "list", &body).0;
    for (rules, status) in [
        (json!({"formats": nine}), 400),
        (
            json!({"formats": [{"format": "modern"}, {"format": "modern"}]}),
            400,
        ),
        (json!({"formats": [{"format": "No key"}]}), 400),
        (json!({"bans": "list"}), 400),
        (json!({"bans": "none", "list_id": id_of(&modern)}), 400),
        (
            json!({"formats": [
                {"format": "legacy", "bans": "list", "list_id": id_of(&modern)}
            ]}),
            400,
        ),
        (json!({"bans": "list", "list_id": id_of(&theirs)}), 404),
    ] {
        assert_eq!(refused(json!({"rules": rules})), status, "{rules}");
    }
    assert_eq!(
        refused(json!({"rules": {"strict": true}, "format": "modern"})),
        400,
        "one way of saying it"
    );
    let row = two.row(&two.host);
    assert_eq!(
        row["rules"]["terms"],
        json!({"bans": "format", "strict": false})
    );
    let (status, _) = two.ask(&two.guest, "POST", "list", &json!({"rules": {}}));
    assert_eq!(status, 403, "the host's alone");
}

/// A client before 0.5.0 picks a list or a format and reads both back, and
/// the whole of it says the same.
#[tokio::test(flavor = "multi_thread")]
async fn an_older_clients_choice_reads_the_same_in_both_shapes() {
    let gw = spawn_gateway("rules_old_client");
    catalog(&gw.database_url()).await;
    let two = Two::open(gw.port);
    let lists = lists_of(gw.port, &two.host);
    let modern = lists
        .iter()
        .find(|list| list["builtin"] == true && list["format"] == "modern")
        .expect("the official list");
    let (status, _) = two.ask(&two.host, "POST", "list", &json!({"list_id": modern["id"]}));
    assert_eq!(status, 200);
    let old = two.row(&two.host)["rules"].clone();
    assert_eq!(old["format"], "modern");
    assert_eq!(old["list"]["name"], "modern");
    assert_eq!(
        old["terms"],
        json!({"formats": [{"format": "modern"}], "bans": "format", "strict": true})
    );
    // The new shape of the same choice reads the same to an old client.
    two.rule(&json!({"formats": [{"format": "modern"}], "strict": true}));
    assert_eq!(two.row(&two.host)["rules"], old);
    let (status, list) = two.ask(&two.host, "GET", "list", &Value::Null);
    assert_eq!((status, &list["name"]), (200, &json!("modern")));
    // Only a warning has no list an old client would call binding.
    two.rule(&json!({"formats": [{"format": "modern"}], "strict": false}));
    let warned = two.row(&two.host)["rules"].clone();
    assert_eq!(
        (&warned["format"], &warned["list"]),
        (&json!("modern"), &Value::Null)
    );
}

/// Every list `token` may read.
fn lists_of(port: u16, token: &str) -> Vec<Value> {
    let (status, body) = http(port, "GET", "/banlists", Some(token), "");
    assert_eq!(status, 200, "{body}");
    let body: Value = serde_json::from_str(&body).expect("lists");
    let rows = body.as_array().or_else(|| body["lists"].as_array());
    rows.expect("lists").clone()
}
