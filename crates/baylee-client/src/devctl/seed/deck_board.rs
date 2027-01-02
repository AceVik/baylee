//! Offline editor fixtures. Take real pool rows, including their reference
//! printings, and keep the open deck separate from the saved library.
use crate::{
    buildui::{BuildUi, Nav},
    lobby::LobbyState,
};
use baylee_client_core::deckbuilder::{BuildField, Draft, PoolCard};

mod waiting;

pub(super) fn answer(lobby: Option<&mut LobbyState>, kind: &str) -> String {
    lobby
        .and_then(|state| match kind.strip_prefix("waiting-") {
            Some(scene) => waiting::open(state, scene),
            None => open(state, kind),
        })
        .unwrap_or_else(|| serde_json::json!({"error":"Choose an offline deck board scene"}))
        .to_string()
}

fn open(state: &mut LobbyState, kind: &str) -> Option<serde_json::Value> {
    if !state.lobby.offline() || !matches!(kind, "commander" | "constructed" | "large") {
        return None;
    }
    let commander = kind == "commander";
    let large = kind == "large";
    let cards: Vec<_> = baylee_cards::pool::rows()
        .iter()
        .map(PoolCard::from_registry)
        .collect();
    let mut pool = cards.iter().filter(|c| {
        c.coverage.trustworthy() && !c.scryfall_id.is_empty() && c.english_name != "Cryptic Spires"
    });
    let mut draft = Draft::default();
    if commander {
        let leader = pool
            .clone()
            .find(|c| c.commander && "WUBRG".chars().all(|l| c.identity.contains(l)))?;
        draft.name.clone_from(&leader.name);
        draft.commanders.push(leader.english_name.clone());
        draft.main.push(format!("1 {}", leader.english_name));
        draft.format = "commander".into();
    } else {
        draft.format = "vintage".into();
    }
    let mut take = |n: usize, count: u8, lands: bool, rows: &mut Vec<String>| {
        let mut found = 0;
        for card in pool.by_ref() {
            if card.is("Land") != lands || draft.commanders.contains(&card.english_name) {
                continue;
            }
            if draft.name.is_empty() {
                draft.name.clone_from(&card.name);
            }
            rows.push(format!("{count} {}", card.english_name));
            found += 1;
            if found == n {
                return Some(());
            }
        }
        None
    };
    if commander {
        take(64, 1, false, &mut draft.main)?;
        take(35, 1, true, &mut draft.main)?;
    } else if large {
        take(170, 1, false, &mut draft.main)?;
        take(80, 1, true, &mut draft.main)?;
    } else {
        take(9, 4, false, &mut draft.main)?;
        take(6, 4, true, &mut draft.main)?;
        take(15, 1, false, &mut draft.side)?;
    }
    state.lobby.builder_mut().set_pool(cards, false);
    state.lobby.build_deck();
    let deck = state.lobby.builder_mut();
    deck.restore(&draft);
    deck.saved(None);
    deck.clear_filters();
    deck.focus_on(BuildField::Search);
    let counts = deck.counts();
    state.build = BuildUi::opened();
    state.build.board.active = true;
    state.build.nav = Nav::Deck(0);
    Some(serde_json::json!({"main":counts.main,"side":counts.side}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deck_board_seeds_open_complete_offline_decks() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        assert!(open(&mut state, "commander").is_none());
        state.lobby.play_offline();
        for (kind, main, side) in [
            ("commander", 100, 0),
            ("constructed", 60, 15),
            ("large", 250, 0),
        ] {
            let response = open(&mut state, kind).unwrap();
            assert_eq!(response["main"], main);
            assert_eq!(response["side"], side);
            assert!(state.lobby.builder().missing().is_empty());
            assert_eq!(
                state.lobby.builder().commanders().len(),
                usize::from(kind == "commander")
            );
            assert!(state.build.board.active);
            if kind == "commander" {
                use baylee_client_core::deckbuilder::board::{Area, Order};
                let columns = state.lobby.builder().board_columns(Order::Mana);
                let space = Area {
                    width: 1512.,
                    height: 640.,
                    bar: 24.,
                    size: None,
                };
                let layout = space.layout(&columns);
                assert_eq!(layout.places.len(), 100);
                assert!(layout.height <= space.height, "{} high", layout.height);
            }
        }
    }

    #[test]
    fn every_scene_of_a_deck_with_missing_cards_opens() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        assert!(waiting::open(&mut state, "deck").is_none(), "offline only");
        state.lobby.play_offline();
        for scene in [
            "deck",
            "search",
            "grid",
            "only",
            "card",
            "card-never",
            "replace",
            "board",
            "import",
            "import-waiting",
            "report",
        ] {
            let answer = waiting::open(&mut state, scene).expect(scene);
            if !scene.starts_with("import") {
                assert!(answer["copies"].as_u64() >= Some(4), "{scene}: {answer}");
            }
        }
    }
}
