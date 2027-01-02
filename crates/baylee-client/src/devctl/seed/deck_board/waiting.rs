//! Decks with cards no game takes yet, wherever the builder shows them.

use crate::buildui::{BuildUi, Nav, PoolView};
use crate::lobby::LobbyState;
use baylee_client_core::deckbuilder::transfer::Shown;
use baylee_client_core::deckbuilder::{BuildField, PoolCard};

/// A list as a player pastes it. What is missing from it today may be written
/// tomorrow, so a few names stand in it that never will be.
const LIST: &str = "\
4 Lightning Bolt
4 Thoughtseize
3 Fatal Push
2 Terminate
3 Hellish Rebuke
2 Soul Shatter
4 Dark Confidant
3 Tunnel Ignus
2 Chandra Nalaar
2 Ob Nixilis, the Adversary
2 Chaos Orb
4 Bloodstained Mire
4 Blood Crypt
9 Swamp
8 Mountain
1 Pricnce of Thralls
Sideboard
2 Falling Star
1 Everlasting Torment
3 Pyroblast
4 Duress
";

/// The scenes, each on the same deck.
pub(super) fn open(state: &mut LobbyState, scene: &str) -> Option<serde_json::Value> {
    if !state.lobby.offline() {
        return None;
    }
    let lang = state.lobby.lang();
    let pool: Vec<PoolCard> = baylee_cards::pool::every_row()
        .iter()
        .map(PoolCard::from_registry)
        .collect();
    state.lobby.builder_mut().set_pool(pool, false);
    state.lobby.build_deck();
    state.build = BuildUi::opened();
    let deck = state.lobby.builder_mut();
    deck.localize_types(lang);
    deck.open_import();
    deck.import_paste(LIST);
    let slot = |deck: &baylee_client_core::deckbuilder::DeckBuilder, name| deck.slot_of(name);
    match scene {
        "import" => {}
        "import-waiting" => deck.import_show(Shown::Waiting),
        _ => {
            deck.import_take(lang);
            if scene != "report" {
                deck.close_transfer();
            }
        }
    }
    match scene {
        "search" => {
            deck.set_text("ob nixilis");
        }
        "grid" => {
            deck.set_text("chandra");
            state.build.pool_view = PoolView::Grid;
        }
        "only" => deck.show_only_waiting(true),
        "card" => {
            let first = *deck.waiting_slots().first()?;
            deck.inspect(first);
        }
        "card-never" => {
            let orb = slot(deck, "Chaos Orb")?;
            deck.inspect(orb);
        }
        "replace" => {
            let first = *deck.waiting_slots().first()?;
            deck.replace_open(first);
            deck.focus_on(BuildField::ReplaceSearch);
            state.build.nav = Nav::Field;
        }
        "board" => {
            state.build.board.active = true;
            state.build.nav = Nav::Deck(0);
        }
        "deck" | "import" | "import-waiting" | "report" => {}
        _ => return None,
    }
    let deck = state.lobby.builder();
    Some(serde_json::json!({
        "waiting": deck.waiting_names(),
        "copies": deck.counts().waiting,
    }))
}
