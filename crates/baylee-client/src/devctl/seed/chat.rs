//! A deterministic offline chat scene. It enters through the normal public
//! chat decoder and has no access to the user's account or conversation keys.

use super::{Down, Friend, SEEDED_AT_MS, Sender, Shown, friend, line_id};
use serde_json::json;

const NAMES: [&str; 4] = ["Mira#1000", "Jonas#1001", "Juni#1002", "Seeded#0001"];
const BASE: usize = 40_000;

pub(super) fn friends() -> Vec<Friend> {
    NAMES[..3]
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut item = friend(i);
            (*name).clone_into(&mut item.person.handle);
            if i == 1 {
                item.presence.status = Shown::Online;
            }
            item
        })
        .collect()
}

pub(super) fn lines() -> Vec<Down> {
    let turns = [
        (0, "Heute wieder Commander? Uns fehlt noch ein Platz.", None),
        (3, "Ich bin dabei! Ich teste meine Katzen.", None),
        (1, "Hast du [Ajani's Pridemate] im Deck?", None),
        (3, "Ja, und [Soul Warden] für den frühen Start.", Some(2)),
        (0, "♥", Some(3)),
        (1, "Dann kommt [Swords to Plowshares] wieder rein.", None),
        (2, "Guter Plan. Ich nehme das blaue Deck.", None),
        (1, "Mit [Counterspell]?", Some(6)),
        (2, "Das verrate ich erst am Tisch.", Some(7)),
        (0, "Tisch ist offen. Wer mischt?", None),
    ];
    turns
        .iter()
        .enumerate()
        .map(|(i, &(author, text, reply))| {
            let handle = NAMES[author];
            let mut body = json!({ "text": text });
            if let Some((before, rest)) = text.split_once('[')
                && let Some((name, _)) = rest.split_once(']')
                && let Some(card) = baylee_cards::all().find(|def| def.name() == name)
            {
                let start = before.chars().count();
                body["links"] = json!([{
                    "at": [start, start + name.chars().count() + 2],
                    "card": card.index.get(),
                    "print": { "scryfall_id": card.scryfall_id, "lang": "en" }
                }]);
            }
            if let Some(parent) = reply {
                let id = line_id(BASE + parent);
                body["attachment"] = if text == "♥" {
                    json!({ "kind": "reaction", "id": id, "mark": "heart" })
                } else {
                    json!({ "kind": "reply", "id": id })
                };
            }
            Down::Global {
                id: line_id(BASE + i),
                at: SEEDED_AT_MS + i as u64 * 32_000,
                from: Sender {
                    handle: handle.to_owned(),
                    tag: handle.rsplit_once('#').expect("fixture tag").1.to_owned(),
                    device: "seed".to_owned(),
                    guest: false,
                },
                body: body.to_string(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{LobbyState, SocialHost, answer};
    use baylee_protocol::social::Conv;

    #[test]
    fn preview_requires_offline_and_uses_real_chat_lines() {
        let mut lobby = LobbyState::new();
        let mut host = SocialHost::default();
        let seed = r#"{"chat_preview":true}"#;
        assert!(answer(seed, Some(&mut host), Some(&mut lobby), None, None).contains("error"));
        assert!(host.machine().is_none());
        let _ = lobby.lobby.play_offline();
        assert!(
            answer(seed, Some(&mut host), Some(&mut lobby), None, None).contains("\"ok\":true")
        );
        let machine = host.machine().unwrap();
        assert!(machine.me().gateway.is_empty());
        let chat = machine.conversation(&Conv::Global).unwrap();
        assert_eq!(chat.lines.len(), 10);
        assert!(
            chat.lines
                .iter()
                .filter_map(|line| line.body())
                .any(|body| !body.links.is_empty())
        );
    }
}
