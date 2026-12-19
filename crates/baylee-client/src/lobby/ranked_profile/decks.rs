//! The frozen deck a seat brought to the table. A profile's best deck
//! is not a substitute, even if it happens to have the same format.
use crate::lobby::ranked::native::RankedSocket;
use baylee_account::ranked::{DeckPreview, Standing, Track};
use baylee_client_core::lobby::GameSummary;
use bevy::prelude::*;

/// Keep the public room labels when the lobby listing disappears at launch.
/// A local handover has projected game id "local", not its lobby id "offline".
#[derive(Resource, Default)]
pub(crate) struct RoomDecks {
    game: String,
    labels: [Option<(String, String)>; 8],
}

impl RoomDecks {
    fn labels(room: &GameSummary) -> [Option<(&str, &str)>; 8] {
        let mut labels = [None; 8];
        for chair in room.seats.iter().filter(|chair| !chair.open()) {
            if let Ok(index) = usize::try_from(chair.seat)
                && let Some(slot) = labels.get_mut(index)
            {
                *slot = Some((chair.deck.as_str(), chair.format.as_str()));
            }
        }
        labels
    }

    pub(crate) fn matches(&self, game: &str, room: &GameSummary) -> bool {
        self.game == game
            && Self::labels(room)
                .into_iter()
                .zip(&self.labels)
                .all(|(now, saved)| {
                    now == saved
                        .as_ref()
                        .map(|(name, format)| (name.as_str(), format.as_str()))
                })
    }

    pub(crate) fn from_room(game: &str, room: &GameSummary) -> Self {
        Self {
            game: game.to_owned(),
            labels: Self::labels(room)
                .map(|pair| pair.map(|(name, format)| (name.to_owned(), format.to_owned()))),
        }
    }

    pub(crate) fn get(&self, game: &str, seat: u8) -> Option<(&str, &str)> {
        if self.game != game {
            return None;
        }
        let (name, format) = self.labels.get(usize::from(seat))?.as_ref()?;
        Some((name, format))
    }
}

#[test]
fn room_captions_follow_the_projected_game_and_seat_not_the_render_order() {
    use baylee_client_core::lobby::GameSeat;
    let mut room = GameSummary {
        id: "offline".into(),
        seats: [3, 0, 5]
            .map(|seat| GameSeat {
                seat,
                taken: true,
                deck: format!("D{seat}"),
                format: "standard".into(),
                ..default()
            })
            .to_vec(),
        ..default()
    };
    let labels = RoomDecks::from_room("local", &room);
    room.seats.reverse();
    assert!(labels.matches("local", &room));
    assert_eq!(labels.get("local", 3), Some(("D3", "standard")));
    assert!(labels.get("local", 1).is_none());
    assert!(labels.get("local", 8).is_none());
    assert!(labels.get("offline", 3).is_none());
    room.seats[0].deck.clear();
    assert!(!labels.matches("local", &room));
    room.seats[0].deck = "D5".into();
    assert!(labels.matches("local", &room));
    room.seats.pop();
    assert!(!labels.matches("local", &room));
}

/// A borrowed read of exactly one participant. Only the local seat can use
/// the queue's frozen preview while the public exact-pool record is pending.
pub(crate) struct MatchDeck<'a> {
    pub(crate) name: Option<&'a str>,
    pub(crate) standing: Option<&'a Standing>,
    pub(crate) preview: Option<DeckPreview>,
}

impl<'a> MatchDeck<'a> {
    pub(crate) fn read(socket: &'a RankedSocket, seat: u8, preview: Option<DeckPreview>) -> Self {
        let public = socket.deck_details(seat);
        let own = socket.arrival_deck.as_ref().filter(|_| socket.seat == seat);
        let name = public
            .and_then(|d| d.title.as_deref())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| own.map(|d| d.name.as_str()).filter(|s| !s.is_empty()));
        let standing = public
            .and_then(|d| d.standing.as_ref())
            .filter(|s| s.track == Track::Deck && s.format == socket.format);
        let preview = own
            .and_then(|d| d.rating.or(preview))
            .filter(|p| standing.is_none() && p.format == socket.format);
        Self {
            name,
            standing,
            preview,
        }
    }
}
