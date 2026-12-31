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

const CAST: [&str; 6] = ["Juniper", "Laurel", "Mistral", "Нина", "夜明け", "ليلى"];

pub(super) fn cast(index: usize) -> Friend {
    let mut entry = friend(index);
    entry.person.handle = format!("{}#{}", CAST[index], entry.person.tag);
    if index < 3 {
        entry.presence.status = Shown::Online;
    }
    entry
}

/// The same offline disk path as the portrait tests, with the game's own helmets.
pub(super) fn portraits(work: &mut super::Pictures) -> Result<usize, String> {
    use crate::portraits::{Seeded, seed};
    let faces: [(u32, &[u8]); 4] = [
        (
            0x1000,
            include_bytes!("../../../../../art/baylee/ranks/player/gold.png"),
        ),
        (
            0x1002,
            include_bytes!("../../../../../art/baylee/ranks/player/diamant.png"),
        ),
        (
            0x1003,
            include_bytes!("../../../../../art/baylee/ranks/player/platin.png"),
        ),
        (
            0x2000,
            include_bytes!("../../../../../art/baylee/ranks/player/gold.png"),
        ),
    ];
    for (tag, bytes) in faces {
        let face = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
        let mut png = std::io::Cursor::new(Vec::new());
        face.resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
            .write_to(&mut png, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        seed(
            work,
            &[(tag, Seeded::Fixture { moving: false })],
            png.get_ref(),
            &[],
        )?;
    }
    Ok(faces.len())
}

fn introduce(m: &mut super::Social, now: u64) -> baylee_protocol::social::Person {
    use baylee_protocol::social::{GroupInfo, Member, Person, Snapshot};
    let mut rng = crate::social::OsEntropy;
    let me = Person {
        tag: m.me().tag.clone(),
        handle: "Akeleiwind#0001".into(),
        guest: false,
    };
    let _ = m.on_frame(
        Down::Welcome {
            tag: me.tag.clone(),
            handle: me.handle.clone(),
            device: m.device_id().to_owned(),
            guest: false,
        },
        now,
        &mut rng,
    );
    let members = [me.clone(), cast(0).person, cast(1).person, cast(3).person]
        .into_iter()
        .enumerate()
        .map(|(i, person)| Member {
            person,
            owner: i == 0,
        })
        .collect();
    let _ = m.on_frame(
        Down::Snapshot(Snapshot {
            friends: (0..CAST.len()).map(cast).collect(),
            groups: vec![GroupInfo {
                id: super::GROUP_ID.into(),
                name: "Nachtfalter".into(),
                members,
                invited: Vec::new(),
            }],
            ..Snapshot::default()
        }),
        now,
        &mut rng,
    );
    me
}

pub(super) fn album(m: &mut super::Social) -> usize {
    use baylee_protocol::social::Conv;
    let now = crate::social::now_ms();
    let me = introduce(m, now);
    let mut rng = crate::social::OsEntropy;
    let long = "Donaudampfschifffahrtsgesellschaftskapitän".repeat(4);
    let turns = [
        (5, long.as_str()),
        (
            4,
            "このデッキを使うのは初めてだからうまくいくかわからないけどみんなで一緒に遊べたらきっと楽しいと思うよ。",
        ),
        (3, "Сыграем ещё раз?"),
        (
            2,
            "Gern! Ich würde diesmal die Plätze tauschen.\nLaurel spielt neben Нина und ich sitze am Fenster.\nWer hat noch Würfel?",
        ),
        (1, "Ich hab noch sechs. 🎲"),
        (0, "Ist [Counterspell] wieder dabei?"),
        (6, "Nur einer."),
        (6, "Und den ziehe ich nie."),
        (6, "Versprochen!"),
        (2, "Das hast du letzte Woche auch gesagt."),
        (0, "[@Akeleiwind#0001] Kannst du mischen?"),
    ];
    for (i, (who, text)) in turns.into_iter().enumerate() {
        let author = if who == 6 {
            me.clone()
        } else {
            cast(who).person
        };
        let mut body = json!({"text":text});
        if i == 5
            && let Some(card) = baylee_cards::all().find(|def| def.name() == "Counterspell")
        {
            body["links"] = json!([{"at":[4,18],"card":card.index.get(),
                "print":{"scryfall_id":card.scryfall_id,"lang":"en"}}]);
        }
        if i == 9 {
            body["attachment"] = json!({"kind":"reply","id":line_id(60_008)});
        }
        if i == 10 {
            body["mentions"] = json!([{"at":[0,18],"tag":me.tag}]);
        }
        let _ = m.on_frame(
            Down::Global {
                id: line_id(60_000 + i),
                at: now - (20 - u64::try_from(i).unwrap_or_default()) * 12_000,
                from: Sender {
                    handle: author.handle,
                    tag: author.tag,
                    device: "seed".into(),
                    guest: false,
                },
                body: body.to_string(),
            },
            now,
            &mut rng,
        );
    }
    let dm = Conv::dm(&me.tag, "1000").expect("two distinct tags");
    let group = Conv::Group {
        id: super::GROUP_ID.into(),
    };
    for (i, (conv, who, text)) in [
        (&group, 1, "Wir treffen uns um acht. Passt das?"),
        (&group, 3, "Да, я буду!"),
        (&group, 0, "Ich reserviere den Tisch für vier."),
        (&dm, 0, "Hast du morgen Zeit für eine Runde?"),
        (&dm, 0, "Ich würde das neue Deck gern ausprobieren."),
    ]
    .into_iter()
    .enumerate()
    {
        let _ = m.file_seeded_line(
            conv,
            &cast(who).person,
            text,
            false,
            now - 60_000 + u64::try_from(i).unwrap_or_default(),
            &line_id(61_000 + i),
        );
    }
    turns.len() + 7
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
