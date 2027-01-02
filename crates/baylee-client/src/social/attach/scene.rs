//! Offline states for the composer plates. No live session accepts a scene.
use super::{ChatUi, Kind, LobbyState, SocialHost, loading::Status, open, window};
use baylee_client_core::social::{ChatTab, ChatView, Intent};
use bevy::prelude::*;

#[derive(serde::Deserialize)]
struct Scene {
    chat_links: String,
    #[serde(default)]
    query: String,
    #[serde(default)]
    state: String,
}

fn tab(name: &str) -> Option<Kind> {
    Some(match name {
        "card" => Kind::Card,
        "face" | "reaction" => Kind::Face,
        "sticker" => Kind::Sticker,
        "player" => Kind::Player,
        "deck" => Kind::Deck,
        "replay" => Kind::Replay,
        "invitation" => Kind::Invitation,
        _ => return None,
    })
}

fn nearby() -> baylee_client_core::social::compose::Nearby {
    let mut near = baylee_client_core::social::compose::Nearby::default();
    for (name, group) in [
        ("Counterspell", 0),
        ("Island", 0),
        ("Serra Angel", 0),
        ("Lightning Bolt", 1),
        ("Black Lotus", 1),
        ("Plains", 2),
        ("Soul Warden", 2),
        ("Disenchant", 2),
    ] {
        if let Some(card) = baylee_cards::decks::by_name(name) {
            match group {
                0 => near.table.push(card.get()),
                1 => near.remember(card.get()),
                _ => near.deck.push(card.get()),
            }
        }
    }
    near
}

pub(crate) fn stage(body: &str, commands: &mut Commands) {
    let Ok(scene) = serde_json::from_str::<Scene>(body) else {
        return;
    };
    let Some(kind) = tab(&scene.chat_links) else {
        return;
    };
    commands.queue(move |world: &mut World| {
        if !world
            .get_resource::<LobbyState>()
            .is_some_and(|l| l.lobby.offline())
            || !world
                .get_resource::<SocialHost>()
                .and_then(SocialHost::machine)
                .is_some_and(|m| m.me().gateway.is_empty())
        {
            return;
        }
        world.resource_scope(|world, mut host: Mut<SocialHost>| {
            let lang = world.resource::<LobbyState>().lobby.lang();
            {
                let mut ui = world.resource_mut::<ChatUi>();
                host.act(Intent::NoticeSeen);
                ui.open = true;
                ui.minimised = false;
                ui.drawer = false;
                ui.sheet = None;
                window::select(&mut host, &mut ui, ChatView::Fixed(ChatTab::Global));
            }
            let results = !matches!(
                scene.state.as_str(),
                "loading" | "error" | "empty" | "message" | "legacy" | "waiting"
            );
            let deck = if results && kind == Kind::Deck {
                host.machine()
                    .and_then(|m| super::decks::Book::open(m, world.resource::<LobbyState>(), None))
            } else {
                None
            };
            let replay = if results && kind == Kind::Replay {
                host.machine().and_then(|m| {
                    super::replays::Selection::stage(
                        m,
                        world.resource::<LobbyState>(),
                        &scene.state,
                    )
                })
            } else {
                None
            };
            let mut ui = world.resource_mut::<ChatUi>();
            if matches!(scene.state.as_str(), "message" | "legacy" | "waiting") {
                ui.follow = true;
                ui.typing = false;
                return;
            }
            open(&mut host, &mut ui, None, kind);
            let Some(m) = host.machine.as_mut() else {
                return;
            };
            if let Some(mut book) = deck {
                book.stage(&scene.state);
                book.show(m);
                m.composer_mut().typed(&scene.query);
                ui.decks = Some(book);
                return;
            }
            let c = m.composer_mut();
            if let Some(replay) = replay {
                if scene.state == "preview" {
                    c.preview(kind, replay.labels());
                } else {
                    c.replace_choices(replay.labels());
                }
                ui.share = Some(replay);
            }
            if kind == Kind::Card && scene.state == "recent" {
                c.set_nearby(nearby());
            }
            if matches!(scene.state.as_str(), "loading" | "error" | "empty") {
                ui.links.status = match scene.state.as_str() {
                    "loading" => Status::Skeleton,
                    "error" => Status::Failed,
                    _ => Status::Empty,
                };
            } else if kind == Kind::Invitation {
                c.replace_choices(vec!["Jonas#1001".to_owned()]);
            } else if kind == Kind::Sticker {
                let shelf = super::stickers::Shelf::open(m, lang);
                m.composer_mut().shelve(shelf.choices());
                ui.stickers = Some(shelf);
            }
            m.composer_mut().typed(&scene.query);
        });
    });
}
