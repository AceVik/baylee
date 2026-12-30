//! An account outlives the client that wrote it. Every document here is what
//! one release stored for a new account, made by that release's own code; this
//! client saves over it and has to read what the account holds then.
//!
//! 0.5.0 renamed a chat setting with a serde alias. The account keeps a key it
//! is not given, so the older name stayed beside the new one, the reader
//! refused both together, and nobody with chat settings from before could sign
//! in a second time (25.12.2026). A release that changes a stored name adds its
//! predecessor's document here and the name to `RETIRED` in `baylee-account`.

use super::Preferences;
use serde_json::Value;

/// These three tags have the same strict account envelope. An optional
/// addition intended for those clients belongs in preferences, whose
/// unknown keys they already carry through a save.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Account052To054 {
    version: u32,
    gateways: Vec<String>,
    preferences: Value,
    legacy: Option<baylee_account::data::LegacyData>,
    #[serde(default)]
    chat: baylee_account::chat::ChatArchive,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deck_library: Option<baylee_account::decks::LibraryRef>,
}

#[test]
fn clients_052_to_054_and_this_client_can_each_save_after_the_other() {
    use baylee_account::data::AccountData;
    let old = Account052To054 {
        version: 1,
        gateways: vec!["https://example.org".into()],
        preferences: serde_json::json!({"reduce_motion":true, "older":[1,2]}),
        legacy: None,
        chat: baylee_account::chat::ChatArchive::default(),
        deck_library: None,
    };
    let mut now = AccountData::read(&serde_json::to_vec(&old).unwrap()).unwrap();
    let mut settings = Preferences::from_account(now.preferences.clone());
    assert!(settings.reduce_motion);
    settings
        .rest
        .insert("newer".into(), serde_json::json!({"choice":42}));
    now.preferences = baylee_account::saved_over(&now.preferences, own(&settings)).unwrap();
    let mut again: Account052To054 = serde_json::from_slice(&now.write().unwrap()).unwrap();
    assert_eq!(again.preferences["older"], old.preferences["older"]);
    assert_eq!(again.gateways, old.gateways);
    again.preferences["reduce_motion"] = false.into();
    let restored = AccountData::read(&serde_json::to_vec(&again).unwrap()).unwrap();
    assert_eq!(restored.preferences["newer"]["choice"], 42);
    assert_eq!(restored.preferences["reduce_motion"], false);
}

const OLDER: [(&str, &str); 2] = [
    ("0.4.4", include_str!("older_documents/0.4.4.json")),
    ("0.5.0", include_str!("older_documents/0.5.0.json")),
];

fn documents() -> impl Iterator<Item = (&'static str, Value)> {
    OLDER.into_iter().map(|(release, text)| {
        (
            release,
            serde_json::from_str(text).expect("a stored document"),
        )
    })
}

fn own(preferences: &Preferences) -> Value {
    serde_json::from_str(&preferences.to_json()).expect("this client's document")
}

/// The strict reader, on purpose: the sign-in's own drops what it cannot read,
/// and a player's settings are not to be lost quietly either.
fn strict(release: &str, stored: Value) -> Preferences {
    serde_json::from_value(stored).unwrap_or_else(|error| panic!("{release}: {error}"))
}

#[test]
fn an_older_releases_account_reads_before_and_after_this_client_saves_over_it() {
    for (release, stored) in documents() {
        let read = strict(release, stored.clone());
        let saved = baylee_account::saved_over(&stored, own(&read)).expect("one device");
        assert_eq!(strict(release, saved.clone()), read, "{release}");
        let again = baylee_account::saved_over(&saved, own(&read)).expect("one device");
        assert_eq!(again, saved, "{release}: a second save changes nothing");
    }
}

/// The document 0.5.0 left behind: 0.4.4's with 0.5.0's own laid over it and
/// nothing taken out.
#[test]
fn an_account_that_0_5_0_saved_over_signs_in_with_its_newer_settings() {
    let [(_, older), (_, newer)] = OLDER;
    let older: Value = serde_json::from_str(older).expect("a stored document");
    let mut stored: Value = serde_json::from_str(newer).expect("a stored document");
    stored["chat"]["history_days"] = 7.into();
    stored["chat"]["notices"]["table_chat"] = "Off".into();
    assert!(older["chat"].get("notices").is_none());
    assert_eq!(older["chat"]["sounds"]["table"], false);
    stored["chat"]["sounds"] = older["chat"]["sounds"].clone();
    let read = Preferences::from_account(stored.clone());
    assert_eq!(read.chat.history_days, 7, "the chat's settings are kept");
    assert_eq!(
        read.chat
            .notices
            .of(baylee_client_core::notices::Kind::TableChat),
        baylee_client_core::notices::Level::Off,
        "the newer name's choice, not Silent, which the older one comes to"
    );
    let saved = baylee_account::saved_over(&stored, own(&read)).expect("one device");
    assert!(saved["chat"].get("sounds").is_none(), "the older name goes");
    assert!(saved["chat"].get("notices").is_some());
}

/// What 0.5.3 and 0.5.4 know of the order of triggers. They have to read an
/// account a newer client saved, and what they do not know of has to be there
/// still once they saved over it.
#[derive(serde::Serialize, serde::Deserialize)]
struct OlderTriggers {
    pairs: Vec<Value>,
    accept_known: bool,
}

#[test]
fn what_this_client_keeps_about_triggers_outlives_an_older_ones_save() {
    use baylee_client_core::triggerorder::{TriggerKey, rule::Reach};
    let kept: Value = serde_json::json!({
        "trigger_order": {
            "pairs": ["c1.0>c2.0"],
            "accept_known": false,
            "rules": ["c1.0>c2.0>c3.1"],
            "reach": "game",
            "unsaid": true,
            "skip_same": true,
        }
    });
    let newer = strict("this", kept);
    assert_eq!(newer.trigger_order.rules.len(), 1);
    assert_eq!(newer.trigger_order.reach, Reach::Game);
    let stored = own(&newer);

    let mut older: OlderTriggers =
        serde_json::from_value(stored["trigger_order"].clone()).expect("an older client reads it");
    assert_eq!(older.pairs.len(), 1);
    older.accept_known = true;
    let mut submitted = stored.clone();
    submitted["trigger_order"] = serde_json::to_value(older).expect("its own document");
    let saved = baylee_account::saved_over(&stored, submitted).expect("one device");
    let read = strict("this", saved);
    let mut expected = newer.trigger_order.clone();
    expected.accept_known = true;
    assert_eq!(read.trigger_order, expected);
    let key = |card| {
        TriggerKey::Card(baylee_core::ids::AbilityRef::new(
            baylee_core::ids::CardIndex::new(card),
            0,
        ))
    };
    assert_eq!(read.trigger_order.knows(key(1), key(2)), Some(true));
}

/// One entry nobody can read costs that entry, never the sign-in.
#[test]
fn an_unreadable_word_about_triggers_is_left_aside() {
    use baylee_client_core::triggerorder::rule::Reach;
    let stored = serde_json::json!({
        "trigger_order": {
            "rules": ["c1.0>c2.0", 7, "c1", {"of": "a later client"}],
            "reach": "the whole tournament",
            "unsaid": "yes",
            "skip_same": [1],
        }
    });
    let read = strict("a later one", stored).trigger_order;
    assert_eq!(read.rules.len(), 1);
    assert_eq!(read.reach, Reach::default());
    assert!(!read.unsaid && !read.skip_same);
}
