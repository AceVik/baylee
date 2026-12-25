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
