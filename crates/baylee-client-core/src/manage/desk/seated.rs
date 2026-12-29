//! Who sits in a ranked game. Its gateway has a pseudonym for each player and no
//! name; Baylee Central has the names and tells them to its own administrators,
//! by the game's id. So a page asks for the games it shows, once each, and says
//! what it knows without them.

use central_api::admin::games::MAX_SEATED;

use super::sheet::{Block, Tone};
use super::wanted::{AtCentral, Wanted};
use super::{Cx, say};
use crate::i18n::{Lang, Phrase};
use crate::manage::answers::Seat;
use crate::manage::central::{Id, Rated, SeatedPlayer, handle};
use crate::ranks::rank_name;

fn id(game: &str) -> Option<Id> {
    Some(*uuid::Uuid::parse_str(game).ok()?.as_bytes())
}

impl<'a> Cx<'a> {
    /// Asks Central who sits in those of the ranked `games` that are not named
    /// yet.
    pub(super) fn asks_who_sits<'b>(&self, games: impl IntoIterator<Item = &'b str>) {
        if self.desk.rights.central != Some(true) {
            return;
        }
        let mut unknown: Vec<Id> = games
            .into_iter()
            .filter_map(id)
            .filter(|game| self.desk.answers.seated(*game).is_none())
            .collect();
        unknown.sort_unstable();
        unknown.dedup();
        for games in unknown.chunks(MAX_SEATED) {
            self.wants(&Wanted::Central(AtCentral::Seated(games.to_vec())));
        }
    }

    /// Why the players of ranked games have no names on this page, where that is
    /// somebody's doing.
    pub(super) fn why_nameless(&self) -> Option<Block> {
        let why = if self.desk.rights.central != Some(true) {
            Phrase::ManageRankedNoNames
        } else if self.desk.answers.seated_kept_back() {
            Phrase::ManageRankedNamesOff
        } else {
            return None;
        };
        Some(Block::Note(self.text(why), Tone::Quiet))
    }

    /// Who sits in the chair `seat` of the ranked `game`, where Central said.
    pub(super) fn seated(&self, game: &str, seat: usize) -> Option<&'a SeatedPlayer> {
        self.desk.answers.seated(id(game)?)?.players.get(seat)
    }

    /// Who sits in the chair `at` of a table: by name, also in a ranked game
    /// Central named.
    pub(super) fn sitter(&self, game: &str, at: usize, seat: &Seat) -> String {
        self.seated(game, at).map_or_else(
            || say::sitter(self.lang, seat),
            |player| named(self.lang, player),
        )
    }
}

/// A ranked player's `Name#Tag`.
pub(super) fn named(lang: Lang, player: &SeatedPlayer) -> String {
    handle(player.display_name.as_deref(), player.tag)
        .or_else(|| player.ai.as_ref().map(|ai| ai.label.clone()))
        .unwrap_or_else(|| Phrase::ManageUnnamed.text(lang).to_owned())
}

/// The same with the rating they came with: `Ada#af03 (1512)`.
pub(super) fn with_rating(lang: Lang, player: &SeatedPlayer) -> String {
    let name = named(lang, player);
    match player.rating {
        Some(rating) => format!("{name} ({})", rating.elo),
        None => name,
    }
}

/// A rating in words: `1512 · Gold II`.
pub(super) fn rated(lang: Lang, rating: Rated) -> String {
    match rating.rank {
        Some(rank) => format!("{} · {}", rating.elo, rank_name(rank, lang)),
        None => rating.elo.to_string(),
    }
}
