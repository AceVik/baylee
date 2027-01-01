//! A reaction belongs to the source line in the same readable conversation.
//! Count distinct authors. Their names come from authenticated senders.
use super::{ChatUi, LobbyState, SocialHost, window};
use crate::settings::store;
use baylee_client_core::{
    Lang,
    social::{
        Attachment, LineKey, LineKind, LineState, Reaction, Social, compose::faces::Favorites,
    },
};
use bevy::prelude::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Saved {
    account: Option<u64>,
    favorites: Favorites,
    settings: Option<(Lang, bool)>,
}

pub(super) fn settings(
    mut host: ResMut<SocialHost>,
    lobby: Option<Res<LobbyState>>,
    mut saved: Local<Saved>,
) {
    let Some(m) = host.bypass_change_detection().machine.as_mut() else {
        *saved = Saved::default();
        return;
    };
    let account = window::key_of(&(&m.me().gateway, &m.me().tag));
    let local = !m.me().guest && !m.me().gateway.is_empty() && !cfg!(test);
    if saved.account != Some(account) {
        let prefs = if local {
            store::read_named(&format!("chat-faces-{account:016x}.json"))
                .filter(|s| s.len() <= 512)
                .and_then(|s| serde_json::from_str::<Favorites>(&s).ok())
                .unwrap_or_default()
        } else {
            Favorites::default()
        };
        m.composer_mut().load_faces(prefs);
        saved.favorites = m.composer().favorites().clone();
        saved.account = Some(account);
        saved.settings = None;
    }
    let lang = lobby.map_or(Lang::En, |l| l.lobby.lang());
    let enabled = m.prefs().smileys;
    if saved.settings != Some((lang, enabled)) {
        m.composer_mut().face_settings(lang, enabled);
        saved.settings = Some((lang, enabled));
    }
    if saved.favorites != *m.composer().favorites() {
        saved.favorites.clone_from(m.composer().favorites());
        if local && let Ok(json) = serde_json::to_string(&saved.favorites) {
            store::write_named(&format!("chat-faces-{account:016x}.json"), &json);
        }
    }
}

#[derive(Component)]
pub(in crate::social) struct Marks(pub LineKey);

type Voters = BTreeMap<Reaction, BTreeMap<String, String>>;

fn collect(m: &Social, key: &LineKey) -> BTreeMap<String, Voters> {
    let mut groups = BTreeMap::<String, Voters>::new();
    if let Some(conv) = m.conversation(&key.conv) {
        for line in &conv.lines {
            if line.hidden || line.state != LineState::Final {
                continue;
            }
            if let LineKind::Message { body, from, .. } = &line.kind
                && let Some(Attachment::Reaction { id, mark }) = &body.attachment
                && body.text == mark.text()
            {
                groups
                    .entry(id.clone())
                    .or_default()
                    .entry(*mark)
                    .or_default()
                    .insert(from.tag.clone(), m.shown_name(from));
            }
        }
    }
    groups
}

fn summary(marks: &Voters) -> (String, String) {
    use std::fmt::Write as _;
    let mut text = String::new();
    let mut tip = String::new();
    for (mark, users) in marks {
        let glyph = mark.text();
        let _ = write!(text, "  {glyph} {}", users.len());
        let names = users
            .values()
            .take(24)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(tip, "{glyph}  {names}");
    }
    (text, tip)
}

pub(super) fn counts(
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    mut commands: Commands,
    mut labels: Query<(Entity, Ref<Marks>, &mut TextSpan)>,
    mut last: Local<Option<u64>>,
) {
    if !ui.shown() {
        *last = None;
        return;
    }
    let Some(m) = host.machine() else {
        return;
    };
    let changed = *last != Some(m.revision());
    *last = Some(m.revision());
    let mut groups = BTreeMap::new();
    for (id, key, mut span) in &mut labels {
        if !changed && !key.is_added() {
            continue;
        }
        let by_id = groups
            .entry(key.0.conv.clone())
            .or_insert_with(|| collect(m, &key.0));
        if let Some(marks) = by_id.get(&key.0.id) {
            let (text, names) = summary(marks);
            if span.0 != text {
                span.0 = text;
            }
            commands
                .entity(id)
                .insert(crate::social::hint_bundle(names));
        } else if !span.0.is_empty() {
            span.0.clear();
            commands
                .entity(id)
                .remove::<(crate::lobby::HoverHint, crate::hud::Hint)>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_keep_each_sender_once_per_sign() {
        let mut marks = Voters::new();
        let users = marks.entry(Reaction::Yes).or_default();
        users.insert("abcd".to_owned(), "One".to_owned());
        users.insert("abcd".to_owned(), "One".to_owned());
        users.insert("0123".to_owned(), "Two".to_owned());
        marks
            .entry(Reaction::Heart)
            .or_default()
            .insert("abcd".to_owned(), "One".to_owned());
        let (text, tip) = summary(&marks);
        assert!(text.contains("✓ 2") && text.contains("♥ 1"));
        assert!(tip.contains("Two") && tip.contains("One"));
    }
}
