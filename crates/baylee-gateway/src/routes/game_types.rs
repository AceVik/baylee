//! An ordinary client can use the same protocol as a specialized one.
//! Require the named game at the room and again at the actual socket.
use crate::{ErrorBody, HeaderMap, Json, LobbyGame, Shared, StatusCode, err};
use baylee_core::preset::SpecialGameType;

pub(crate) const UPGRADE: &str = "Update your client to play or watch this game type.";

/// Check a private submission only on a request from its supplier.
/// A different player (including the host) must never see the name.
pub(crate) fn check_deck(
    setup: &baylee_core::preset::RoomSetup,
    deck: &crate::store::Deck,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if setup
        .game_type
        .as_ref()
        .is_some_and(SpecialGameType::limits_range)
    {
        check_emperor_deck(&super::tables::loaded_deck(deck)?)?;
    }
    Ok(())
}

pub(crate) fn check_emperor_deck(
    deck: &baylee_cards::decks::LoadedDeck,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    check_emperor_cards(
        deck.main
            .iter()
            .chain(&deck.commanders)
            .chain(&deck.sideboard)
            .map(|c| c.index),
    )
}

/// Only public cards and lists submitted by the caller may be named.
pub(crate) fn check_emperor_cards(
    cards: impl IntoIterator<Item = baylee_core::ids::CardIndex>,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if let Some(name) = baylee_engine::emperor::unavailable(cards, baylee_cards::by_index) {
        return Err(crate::err_saying(
            StatusCode::BAD_REQUEST,
            format!("Unavailable in Emperor: {name}"),
        ));
    }
    Ok(())
}

fn knows(list: &str, kind: Option<&SpecialGameType>) -> bool {
    let name = match kind {
        None => return true,
        Some(SpecialGameType::Star) => "Star",
        Some(SpecialGameType::Traitor(_)) => "Traitor",
        Some(SpecialGameType::HiddenTeams(_)) => "HiddenTeams",
        Some(SpecialGameType::Emperor(_)) => "Emperor",
        Some(SpecialGameType::Archenemy(_)) => "Archenemy",
    };
    list.split(',').any(|entry| entry.trim() == name)
}

fn kind(game: &LobbyGame) -> Option<&SpecialGameType> {
    game.preset
        .as_ref()
        .and_then(|p| p.house_rules.game_type.as_ref())
        .or(game.setup.game_type.as_ref())
}

pub(crate) fn require(
    headers: &HeaderMap,
    game: Option<&SpecialGameType>,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let list = headers
        .get(baylee_protocol::GAME_TYPES_HEADER)
        .and_then(|s| s.to_str().ok())
        .unwrap_or_default();
    if knows(list, game) {
        Ok(())
    } else {
        Err(err(StatusCode::UPGRADE_REQUIRED, UPGRADE))
    }
}

pub(crate) fn admit(
    headers: &HeaderMap,
    game: &LobbyGame,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    require(headers, kind(game))
}

pub(super) fn socket_refusal(state: &Shared, id: &str, list: &str) -> Option<String> {
    let lobby = state.lobby.lock();
    let game = lobby.games.get(id)?;
    (!knows(list, kind(game))).then(|| UPGRADE.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emperor_checks_the_entire_submitted_list() {
        use baylee_cards::decks::{DeckCard, LoadedDeck};
        use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS, KARN_THE_GREAT_CREATOR};
        let mut deck = LoadedDeck {
            name: "Guard".into(),
            main: vec![DeckCard::plain(FOREST), DeckCard::plain(GRIZZLY_BEARS)],
            commanders: Vec::new(),
            sideboard: Vec::new(),
        };
        assert!(check_emperor_deck(&deck).is_ok());
        deck.sideboard.push(DeckCard::plain(KARN_THE_GREAT_CREATOR));
        let (status, Json(error)) = check_emperor_deck(&deck).unwrap_err();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            error.error,
            "Unavailable in Emperor: Karn, the Great Creator"
        );
    }

    #[test]
    fn permission_names_the_game_and_missing_means_ordinary_only() {
        let star = SpecialGameType::Star;
        let traitor = SpecialGameType::Traitor(baylee_core::preset::TraitorSettings::default());
        let mut headers = HeaderMap::new();
        assert!(require(&headers, None).is_ok());
        assert_eq!(
            require(&headers, Some(&star)).unwrap_err().0,
            StatusCode::UPGRADE_REQUIRED
        );
        headers.insert(baylee_protocol::GAME_TYPES_HEADER, "Star".parse().unwrap());
        assert!(require(&headers, Some(&star)).is_ok());
        assert!(require(&headers, Some(&traitor)).is_err());
        assert!(knows(baylee_protocol::GAME_TYPES, Some(&traitor)));
        let hidden = SpecialGameType::HiddenTeams(baylee_core::preset::HiddenTeamsSettings {
            sizes: vec![2, 2],
            top_cards: 10,
        });
        assert!(!knows("Star,Traitor", Some(&hidden)));
        assert!(knows(baylee_protocol::GAME_TYPES, Some(&hidden)));
        let boss = SpecialGameType::Archenemy(baylee_core::preset::ArchenemySettings::default());
        assert!(!knows("Star,Traitor,HiddenTeams,Emperor", Some(&boss)));
        assert!(knows(baylee_protocol::GAME_TYPES, Some(&boss)));
        assert!(!knows("Starfish", Some(&star)));
        let emperor = SpecialGameType::Emperor(baylee_core::preset::EmperorSettings::default());
        assert!(!knows("Star,Traitor", Some(&emperor)));
        assert!(knows(baylee_protocol::GAME_TYPES, Some(&emperor)));
    }
}
