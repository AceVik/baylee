//! What each AI played last time, on this device: short lists of deck ids
//! for each server and account. A deck that is gone since is passed over by
//! whoever reads the list.

use crate::lobby::LobbyState;
use crate::settings::store;
use baylee_protocol::decksets;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The document's name in the client's store.
const FILE: &str = "ai-decks.json";

/// What one AI is remembered by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    /// The player wants nothing remembered for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    off: bool,
    /// What it was given last, for the next table. Empty: its own deck.
    #[serde(default)]
    decks: Vec<String>,
    /// The last several it drew one of, also while it has a fixed deck.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    several: Vec<String>,
}

/// Server and account, then the AI.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct Memory(BTreeMap<String, BTreeMap<String, Kept>>);

impl Memory {
    /// What this device keeps. What of it does not read is put aside before
    /// the next choice writes the file again.
    pub(super) fn load() -> Self {
        let Ok(Some(value)) = crate::settings::document::<serde_json::Value>(FILE) else {
            return Self::default();
        };
        let (memory, whole) = Self::read(&value.to_string());
        if !whole {
            store::set_aside(FILE);
            memory.save();
        }
        memory
    }

    /// Every AI of the document that reads, and whether that was all of it.
    fn read(text: &str) -> (Self, bool) {
        type Rows<T> = BTreeMap<String, T>;
        let Ok(scopes) = serde_json::from_str::<Rows<serde_json::Value>>(text) else {
            return (Self::default(), false);
        };
        let mut whole = true;
        let mut memory = Self::default();
        for (scope, ais) in scopes {
            let Ok(ais) = serde_json::from_value::<Rows<serde_json::Value>>(ais) else {
                whole = false;
                continue;
            };
            let read: Rows<Kept> = ais
                .into_iter()
                .filter_map(|(ai, kept)| {
                    let kept = serde_json::from_value(kept).ok();
                    whole &= kept.is_some();
                    Some((ai, kept?))
                })
                .collect();
            memory.0.insert(scope, read);
        }
        (memory, whole)
    }

    fn save(&self) {
        if crate::settings::document::<Self>(FILE).is_ok()
            && let Ok(text) = serde_json::to_string(self)
        {
            store::write_named(FILE, &text);
        }
    }

    fn kept(&self, scope: &str, ai: &str) -> Option<&Kept> {
        self.0.get(scope)?.get(ai).filter(|kept| !kept.off)
    }

    /// The decks this AI was given last; empty where nothing is kept.
    pub(super) fn decks(&self, scope: &str, ai: &str) -> &[String] {
        self.kept(scope, ai).map_or(&[], |kept| &kept.decks)
    }

    /// The several decks it drew from last; empty where nothing is kept.
    pub(super) fn several(&self, scope: &str, ai: &str) -> &[String] {
        self.kept(scope, ai).map_or(&[], |kept| &kept.several)
    }

    /// Whether a choice for this AI is kept for the next table.
    pub(super) fn remembers(&self, scope: &str, ai: &str) -> bool {
        self.0
            .get(scope)
            .and_then(|ais| ais.get(ai))
            .is_none_or(|kept| !kept.off)
    }

    /// Keeps a choice; none at all is the AI's own deck.
    pub(super) fn keep(&mut self, scope: &str, ai: &str, mut decks: Vec<String>) {
        if !self.remembers(scope, ai) {
            return;
        }
        decks.truncate(decksets::MAX);
        let ais = self.0.entry(scope.to_owned()).or_default();
        let old = ais.remove(ai).unwrap_or_default();
        let kept = Kept {
            off: false,
            several: if decks.len() > 1 {
                decks.clone()
            } else {
                old.several.clone()
            },
            decks,
        };
        let changed = kept != old;
        if kept != Kept::default() {
            ais.insert(ai.to_owned(), kept);
        }
        if changed {
            self.save();
        }
    }

    /// Switches remembering on or off. Off forgets what was kept.
    pub(super) fn switch(&mut self, scope: &str, ai: &str, on: bool) {
        let ais = self.0.entry(scope.to_owned()).or_default();
        if on {
            ais.remove(ai);
        } else {
            let off = Kept {
                off: true,
                ..Kept::default()
            };
            ais.insert(ai.to_owned(), off);
        }
        self.save();
    }
}

/// Whose memory this is: the account signed in, and the server, whose decks
/// the ids are of. `None` until the server has said who is signed in:
/// nothing is remembered for nobody in particular, or every account of one
/// device would find what the others chose.
pub(super) fn scope(state: &LobbyState) -> Option<String> {
    if state.offline.is_some() {
        return Some("offline".into());
    }
    // PLATFORM(browser): the account code is not in the page, which knows the
    // account by the name the server gives it.
    let account = state
        .central_handle()
        .and_then(|handle| handle.public_id)
        .map(|id| uuid::Uuid::from_bytes(id).to_string());
    // PLATFORM(browser): as above.
    let account = account.or_else(|| {
        let me = state.lobby.me()?;
        (!me.handle.is_empty()).then(|| me.handle.clone())
    })?;
    Some(format!("{account}@{}", state.gateway.trim_end_matches('/')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn each_ai_keeps_its_own_choice_on_each_server() {
        let mut memory = Memory::default();
        memory.keep("me@one", "house:steady", ids(&["a", "b", "c"]));
        memory.keep("me@one", "house:expert", ids(&["d"]));
        assert_eq!(
            memory.decks("me@one", "house:steady"),
            ids(&["a", "b", "c"])
        );
        assert_eq!(memory.decks("me@one", "house:expert"), ids(&["d"]));
        assert!(memory.decks("me@two", "house:steady").is_empty());
        assert!(memory.decks("you@one", "house:steady").is_empty());
    }

    /// A file of another version, half of it, or none at all: what reads is
    /// kept, and the rest is known to be missing, so that it is put aside
    /// and not written over.
    #[test]
    fn what_does_not_read_costs_nothing_else_and_is_noticed() {
        let mut memory = Memory::default();
        memory.keep("me@one", "house:steady", ids(&["a", "b"]));
        let text = serde_json::to_string(&memory).expect("json");
        assert_eq!(Memory::read(&text), (memory.clone(), true));
        assert_eq!(Memory::read("{}"), (Memory::default(), true));

        for broken in ["", "[]", "not json", &text[..text.len() / 2]] {
            assert_eq!(Memory::read(broken), (Memory::default(), false), "{broken}");
        }
        let odd = format!(
            r#"{{"other": 7, "me@one": {{"house:steady": {}, "house:expert": {{"decks": 3}}}}}}"#,
            r#"{"decks": ["a", "b"], "several": ["a", "b"]}"#
        );
        assert_eq!(Memory::read(&odd), (memory, false));
    }

    #[test]
    fn a_fixed_deck_does_not_forget_the_several_before_it() {
        let mut memory = Memory::default();
        memory.keep("s", "ai", ids(&["a", "b"]));
        memory.keep("s", "ai", ids(&["b"]));
        assert_eq!(memory.decks("s", "ai"), ids(&["b"]));
        assert_eq!(memory.several("s", "ai"), ids(&["a", "b"]));
        memory.keep("s", "ai", Vec::new());
        assert!(memory.decks("s", "ai").is_empty(), "back to its own deck");
        assert_eq!(memory.several("s", "ai"), ids(&["a", "b"]));
    }

    #[test]
    fn switched_off_it_forgets_and_keeps_nothing_until_switched_on() {
        let mut memory = Memory::default();
        memory.keep("s", "ai", ids(&["a", "b"]));
        memory.switch("s", "ai", false);
        assert!(memory.several("s", "ai").is_empty());
        memory.keep("s", "ai", ids(&["a"]));
        assert!(memory.decks("s", "ai").is_empty());
        assert!(!memory.remembers("s", "ai"));
        memory.switch("s", "ai", true);
        memory.keep("s", "ai", ids(&["a"]));
        assert_eq!(memory.decks("s", "ai"), ids(&["a"]));
    }
}
