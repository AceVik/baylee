//! An ordinary client can use the same protocol as a specialized one.
//! Require the named game at the room and again at the actual socket.
use crate::{ErrorBody, HeaderMap, Json, LobbyGame, Shared, StatusCode, err};
use baylee_core::preset::SpecialGameType;

pub(crate) const UPGRADE: &str = "Update your client to play or watch this game type.";

fn knows(list: &str, kind: Option<&SpecialGameType>) -> bool {
    let name = match kind {
        None => return true,
        Some(SpecialGameType::Star) => "Star",
        Some(SpecialGameType::Traitor(_)) => "Traitor",
        Some(SpecialGameType::HiddenTeams(_)) => "HiddenTeams",
        Some(_) => return false,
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
        assert!(!knows("Starfish", Some(&star)));
        assert!(!knows("Emperor", Some(&SpecialGameType::Emperor)));
    }
}
