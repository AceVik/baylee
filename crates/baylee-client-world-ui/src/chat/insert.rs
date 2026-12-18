//! A secondary press borrows only a public catalogue name. No player,
//! slot, quantity, ownership or price crosses the chat boundary.
use baylee_client_core::{Lang, textbuf::TextBuffer};
use baylee_client_table::settings::ClientSettings;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{CHAT_LIMIT, Notice, Prize, decks};
use bevy::{
    picking::{events::PointerClick, pointer::PointerButton},
    prelude::*,
};

use super::{Chat, links};
use crate::hud::inventory::Preview;

fn token(preview: Preview, lang: Lang) -> Option<String> {
    let index = match preview {
        Preview::Card(index) | Preview::Ground(Prize::Card(index)) => index,
        _ => {
            let item = preview.item()?;
            let Some(card) = item.card() else {
                return Some(links::item(item, lang));
            };
            u16::from(card)
        }
    };
    decks::CARDS
        .get(usize::from(index))
        .map(|name| links::card(name))
}

// Unlike keyboard input, a reference is atomic, even at the message limit.
fn insert(field: &mut TextBuffer, token: &str) -> bool {
    let parts = field.segments();
    let prefix = if parts.head.ends_with(']') { " " } else { "" };
    let suffix = if parts.tail.starts_with('[') { " " } else { "" };
    let link = format!("{prefix}{token}{suffix}");
    if parts.head.chars().count() + parts.tail.chars().count() + link.chars().count() > CHAT_LIMIT {
        return false;
    }
    field.replace_selection(&link);
    true
}

pub(super) fn secondary(
    mut event: On<PointerClick>,
    previews: Query<&Preview>,
    mut chat: ResMut<Chat>,
    settings: Res<ClientSettings>,
    client: Option<ResMut<WorldClient>>,
) {
    if event.button == PointerButton::Secondary
        && chat.typing
        && chat.can_write()
        && let Ok(&preview) = previews.get(event.entity)
        && let Some(link) = token(preview, Lang::of(&settings.lang))
    {
        event.propagate(false);
        if !insert(chat.draft_mut(), &link)
            && let Some(mut client) = client
        {
            client.notice = Some(Notice::ChatInvalid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_replace_only_the_selection_and_never_split() {
        let mut field = TextBuffer::new(&"Ä".repeat(CHAT_LIMIT));
        assert!(!insert(&mut field, "[Sol Ring]"));
        assert_eq!(field.text().chars().count(), CHAT_LIMIT);
        field.select_all();
        assert!(insert(&mut field, "[Sol Ring]"));
        assert!(insert(&mut field, "[Island]"));
        assert_eq!(field.text(), "[Sol Ring] [Island]");
        field.place(1, Some(9));
        field.replace_selection("Forest");
        assert_eq!(field.text(), "[Forest] [Island]");
    }
}
