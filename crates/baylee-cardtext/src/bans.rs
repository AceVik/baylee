//! `GET /bans`: what each paper format bans, restricts or has on trial, and
//! what changed (`docs/protocol/bans.md` §"The formats' lists and their
//! changes (GET /bans)").
//!
//! The gateway writes it and everybody reads it: the client's page of ban
//! lists, the website and the runner of the language models. Names, verdicts
//! and days, and no other field of the card feed (`docs/legal/images.md`
//! §3).

use serde::{Deserialize, Serialize};

/// The most changes one answer holds, the newest first.
pub const MAX_CHANGES: usize = 200;

/// @description Every format's list and the newest changes of all of them.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BansBody {
    /// @description 16 hex digits of a hash of the rest, and the `ETag`.
    pub version: String,
    /// @description The formats, in the order to offer them.
    pub formats: Vec<FormatBans>,
    /// @description What changed, the newest first, at most 200.
    pub changes: Vec<BanChange>,
}

/// @description One format's list as it stands.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatBans {
    /// @description The format's key, as a deck names it.
    pub key: String,
    /// @description Its English name.
    pub name: String,
    /// @description The same kind of hash over this format alone.
    pub version: String,
    /// @description Which cards it takes, in one English sentence.
    pub rule: String,
    /// @description The size of its decks, where this gateway checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<DeckSize>,
    /// @description The day of its newest change in `changes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<String>,
    /// @description Who the list was read from.
    pub source: BanSource,
    /// @description The format's own page, where that is another one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official: Option<BanSource>,
    /// @description The day the source was last read and said this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<String>,
    /// @description The first day a change could be seen here. What came
    /// before is not known. Left out where nobody watches yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_from: Option<String>,
    /// @description In no deck.
    pub banned: Vec<BanEntry>,
    /// @description One copy a deck.
    pub restricted: Vec<BanEntry>,
    /// @description In a deck, but not leading it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banned_as_commander: Vec<BanEntry>,
    /// @description Legal for now, with the day the source looks at it again.
    pub trial: Vec<BanEntry>,
}

/// @description The size of a format's decks.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckSize {
    /// @description Cards in the main deck, its commanders among them.
    pub cards: u32,
    /// @description Whether `cards` is the exact size or the least.
    pub exact: bool,
    /// @description Copies of a card without a text of its own about it.
    pub copies: u32,
    /// @description The most cards in the sideboard.
    pub sideboard: u32,
}

/// @description Who a list comes from, to be named and linked beside it.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanSource {
    /// @description Its name.
    pub name: String,
    /// @description Its page.
    pub url: String,
}

/// @description One card on a list.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanEntry {
    /// @description Its English name.
    pub name: String,
    /// @description The number `GET /pool` gives it, where this gateway
    /// plays it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// @description Why it is banned, where the list says so: `dexterity`,
    /// `policy` or `category`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// @description The day the source itself names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// @description The day this gateway first read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<String>,
    /// @description The day a trial ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

/// @description One card whose verdict changed in one format.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanChange {
    /// @description The format's key.
    pub format: String,
    /// @description The card's English name.
    pub name: String,
    /// @description The number `GET /pool` gives it, where this gateway
    /// plays it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// @description What it was: `legal`, `banned`, `restricted`,
    /// `banned_as_commander` or `trial`.
    pub was: String,
    /// @description What it is now, in the same words.
    pub now: String,
    /// @description The day the source itself names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// @description The day a trial ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// @description The day this gateway first read the change.
    pub seen: String,
    /// @description `assistant` where Central's assistant read the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_by: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of the contract: an absent field is left out, and a reader
    /// passes over one it does not know.
    #[test]
    fn the_wire_is_the_contracts() {
        let body = BansBody {
            version: "b768281be93d5f67".into(),
            formats: vec![FormatBans {
                key: "highlander".into(),
                name: "European Highlander".into(),
                version: "03d1c8a94e77b2f0".into(),
                rule: "Every paper card.".into(),
                deck: Some(DeckSize {
                    cards: 100,
                    exact: false,
                    copies: 1,
                    sideboard: 0,
                }),
                source: BanSource {
                    name: "Somebody".into(),
                    url: "https://example.com/".into(),
                },
                history_from: Some("2026-11-15".into()),
                trial: vec![BanEntry {
                    name: "Skullclamp".into(),
                    index: Some(4711),
                    since: Some("2026-11-15".into()),
                    until: Some("2027-02-15".into()),
                    ..BanEntry::default()
                }],
                ..FormatBans::default()
            }],
            changes: vec![BanChange {
                format: "modern".into(),
                name: "Example Card".into(),
                was: "legal".into(),
                now: "banned".into(),
                seen: "2027-01-20".into(),
                ..BanChange::default()
            }],
        };
        let text = serde_json::to_string(&body).unwrap();
        assert_eq!(
            text,
            concat!(
                r#"{"version":"b768281be93d5f67","formats":[{"key":"highlander","#,
                r#""name":"European Highlander","version":"03d1c8a94e77b2f0","#,
                r#""rule":"Every paper card.","#,
                r#""deck":{"cards":100,"exact":false,"copies":1,"sideboard":0},"#,
                r#""source":{"name":"Somebody","url":"https://example.com/"},"#,
                r#""history_from":"2026-11-15","banned":[],"restricted":[],"#,
                r#""trial":[{"name":"Skullclamp","index":4711,"since":"2026-11-15","#,
                r#""until":"2027-02-15"}]}],"changes":[{"format":"modern","#,
                r#""name":"Example Card","was":"legal","now":"banned","#,
                r#""seen":"2027-01-20"}]}"#
            )
        );
        assert_eq!(serde_json::from_str::<BansBody>(&text).unwrap(), body);
        let later = text.replacen('{', r#"{"new":1,"#, 1);
        assert_eq!(serde_json::from_str::<BansBody>(&later).unwrap(), body);
    }
}
