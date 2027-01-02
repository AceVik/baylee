//! Which cards the decks here wait for: `GET /manage/cards/wanted`
//! (`docs/protocol/orders.md` §"Wanted cards").
//!
//! It is sums over the stored decks, and over the accounts that said what their
//! decks at Baylee Central wait for (`routes/wanted.rs`). Unlike the cards that
//! are in play (`card_use`), one deck is enough for a card to be listed: the
//! point is to see what is missing, the answer names nobody, and a card no game
//! takes says nothing of how somebody plays.

use std::cmp::Reverse;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse as _, Json, Response};
use axum::routing::get;
use baylee_core::ids::CardIndex;
use baylee_db::manage::wanted::{Decks, Sum, Wanted};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::players::MAX_OFFSET;
use crate::admin::db_failed;
use crate::blocks::iso;
use crate::routes::wanted::waits;
use crate::{Shared, err, sets};

/// The cards on a page. A copy of the list is what work is planned by, so one
/// page is nearly always all of it.
const PAGE: usize = 500;
/// Every deck is read for it, so it is kept as long as a long period's sums.
const COUNTED_AS: u16 = 90;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/cards/wanted", get(wanted))
}

/// Which page of `GET /manage/cards/wanted`.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WantedAsked {
    /// @description How many to leave out from the first: at most 100000.
    #[serde(default)]
    offset: u32,
}

/// `GET /manage/cards/wanted`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageWanted {
    /// @description This gateway's clock when it counted.
    /// @openapi format: date-time
    at: String,
    /// @description The decks stored on this gateway.
    stored: DeckSum,
    /// @description Those of them with at least one such card, and every account
    /// with such a card in a deck here or at Baylee Central, each once.
    waiting: DeckSum,
    /// @description The accounts with such a card in a deck at Baylee Central,
    /// as their clients said.
    central: i64,
    /// @description At most 500, those most accounts wait for first.
    cards: Vec<WantedCard>,
    /// @description How many the list has.
    total: usize,
}

/// So many decks of so many accounts.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct DeckSum {
    /// @description The decks.
    decks: i64,
    /// @description The accounts they belong to.
    accounts: i64,
}

impl From<Sum> for DeckSum {
    fn from(sum: Sum) -> Self {
        Self {
            decks: sum.decks,
            accounts: sum.accounts,
        }
    }
}

/// A card that lies in a deck and that no game takes yet.
/// @openapi
#[derive(Clone, Debug, Serialize)]
pub(crate) struct WantedCard {
    /// @description Its `CardIndex`.
    card: u32,
    /// @description Its English name.
    name: &'static str,
    /// @description The set it was first printed in.
    set: &'static str,
    /// @description Scryfall's id of the card, whatever its printing.
    /// @openapi format: uuid
    oracle_id: &'static str,
    /// @description How far this gateway's build plays it.
    /// @openapi enum: [partial, unimplemented, absent]
    coverage: &'static str,
    /// @description Why it stays out; `null` where it can still be written.
    /// @openapi enum: [dexterity, subgame, unset, digital, null]
    never: Option<&'static str>,
    /// @description The decks stored here that it is in.
    decks: i64,
    /// @description The accounts with it in a deck here or at Baylee Central,
    /// each once.
    accounts: i64,
    /// @description The accounts with it in a deck at Baylee Central.
    central: i64,
    /// @description The decks stored here and their accounts for each format it
    /// is played in, those most accounts play it in first.
    formats: Vec<FormatSum>,
}

/// One format's share.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct FormatSum {
    /// @description Scryfall's key.
    format: String,
    /// @description The decks.
    decks: i64,
    /// @description The accounts they belong to.
    accounts: i64,
}

/// All of it, from which each page is taken.
pub(crate) struct Table {
    at: String,
    stored: DeckSum,
    waiting: DeckSum,
    central: i64,
    /// Those most accounts wait for first.
    cards: Vec<WantedCard>,
}

/// The card a deck's row names, where no game takes it. A commander stands by
/// its name alone.
fn missing(row: &str) -> Option<u32> {
    let parsed = baylee_core::deckrow::parse(row);
    let name = parsed.as_ref().map_or(row, |row| &row.name);
    let card = baylee_cards::decks::known_by_name(name)?;
    (!baylee_cards::plays(card)).then(|| card.get())
}

fn tabled(at: String, wanted: Wanted) -> Table {
    let mut cards: Vec<WantedCard> = wanted
        .cards
        .into_iter()
        .filter_map(|(card, held)| {
            let index = CardIndex::new(card);
            let row = &baylee_cards_index::ROWS[usize::try_from(card).ok()?];
            debug_assert_eq!(row.index, index, "the ledger is in its own order");
            let mut formats: Vec<FormatSum> = held
                .formats
                .into_iter()
                .map(|(format, sum)| FormatSum {
                    format,
                    decks: sum.decks,
                    accounts: sum.accounts,
                })
                .collect();
            formats.sort_by_key(|sum| (Reverse(sum.accounts), Reverse(sum.decks)));
            Some(WantedCard {
                card,
                name: row.name,
                set: row.set,
                oracle_id: row.oracle_id,
                coverage: match sets::coverage(card) {
                    "partial" => "partial",
                    "absent" => "absent",
                    _ => "unimplemented",
                },
                never: baylee_cards::pool::row_of(index).and_then(|card| card.never),
                decks: held.all.decks,
                accounts: held.all.accounts,
                central: held.central,
                formats,
            })
        })
        .collect();
    cards.sort_by_key(|card| (Reverse(card.accounts), Reverse(card.decks), card.card));
    Table {
        at,
        stored: wanted.stored.into(),
        waiting: wanted.waiting.into(),
        central: wanted.central,
        cards,
    }
}

/// `GET /manage/cards/wanted`: the cards decks here wait for.
///
/// @route GET /manage/cards/wanted
/// @scope public
/// @operation-id `manage_wanted_cards`
/// @summary The cards the stored decks wait for, for a gateway's administrator
/// @description Every card that lies in a stored deck and that no game takes
/// yet: in how many decks, of how many accounts and in which formats, those most
/// accounts wait for first, 500 a page. Sums alone: no account, no deck and no
/// title is in it. Decks kept at Baylee Central are encrypted, so they count by
/// account and not by deck: the account's client says which cards they wait
/// for. Counted at most once every ten minutes. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$WantedAsked`
/// @return 400: `$ErrorBody` "An offset over 100000"
/// @return 500: `$ErrorBody` "It could not be counted"
/// @return 503: `$ErrorBody` "It is still being counted: ask again after `Retry-After` seconds"
/// @insert `ManageRefusals`
async fn wanted(
    State(state): State<Shared>,
    Query(asked): Query<WantedAsked>,
) -> Result<Json<ManageWanted>, Response> {
    if asked.offset > MAX_OFFSET {
        return Err(err(StatusCode::BAD_REQUEST, "not a page").into_response());
    }
    let counting = Arc::clone(&state);
    let make = async move {
        let now = OffsetDateTime::now_utc();
        let failed = |e: sea_orm::DbErr| db_failed(&e);
        let decks = Decks::read(&counting.db, now).await.map_err(failed)?;
        let rows = decks.rows().await.map_err(failed)?;
        let mut told = decks.told().await.map_err(failed)?;
        // One may play since its account said it.
        told.retain(|card| waits(*card));
        // Reading a name out of every row is work, and no connection's.
        let found = tokio::task::spawn_blocking(move || -> Vec<(String, u32)> {
            rows.into_iter()
                .filter_map(|row| missing(&row).map(|card| (row, card)))
                .collect()
        });
        let found = found.await.map_err(|_| {
            err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the decks could not be read",
            )
        })?;
        let wanted = decks.count(found, &told).await.map_err(failed)?;
        Ok(tabled(iso(now), wanted))
    };
    let table = state
        .manage
        .sums
        .wanted
        .or(&state.manage.turns, (), COUNTED_AS, make)
        .await?;
    let offset = usize::try_from(asked.offset).unwrap_or(usize::MAX);
    Ok(Json(ManageWanted {
        at: table.at.clone(),
        stored: table.stored,
        waiting: table.waiting,
        central: table.central,
        total: table.cards.len(),
        cards: table
            .cards
            .iter()
            .skip(offset)
            .take(PAGE)
            .cloned()
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_db::manage::wanted::Held;

    fn index(name: &str) -> u32 {
        baylee_cards::decks::known_by_name(name).unwrap().get()
    }

    fn held(formats: &[(&str, i64, i64)]) -> Held {
        let sum = |decks, accounts| Sum { decks, accounts };
        Held {
            all: sum(
                formats.iter().map(|f| f.1).sum(),
                formats.iter().map(|f| f.2).sum(),
            ),
            central: 0,
            formats: formats
                .iter()
                .map(|(name, decks, accounts)| ((*name).to_string(), sum(*decks, *accounts)))
                .collect(),
        }
    }

    fn partial() -> &'static str {
        baylee_cards::all()
            .find(|def| matches!(def.coverage, baylee_cards::dsl::Coverage::Partial(_)))
            .expect("a card that is only partly read")
            .name()
    }

    fn table() -> Table {
        tabled(
            "now".into(),
            Wanted {
                cards: [
                    (index("Chaos Orb"), held(&[("vintage", 9, 2)])),
                    (index("Falling Star"), held(&[("vintage", 3, 3)])),
                    (
                        index(partial()),
                        held(&[("commander", 2, 1), ("vintage", 4, 4)]),
                    ),
                ]
                .into(),
                ..Wanted::default()
            },
        )
    }

    #[test]
    fn a_row_names_the_card_it_waits_for() {
        for row in [
            "4 Chaos Orb",
            "1 Chaos Orb (LEA) 236 *F*",
            "Chaos Orb",
            "2 Chaos Orb # lent to a friend",
        ] {
            assert_eq!(missing(row), Some(index("Chaos Orb")), "{row}");
        }
        for row in ["4 Forest", "Forest", "4 No Such Card", ""] {
            assert_eq!(missing(row), None, "{row}");
        }
    }

    #[test]
    fn the_cards_most_people_wait_for_come_first() {
        let table = table();
        let part = baylee_cards_index::ROWS[index(partial()) as usize].name;
        let rows: Vec<_> = table
            .cards
            .iter()
            .map(|card| (card.name, card.accounts, card.decks, card.never))
            .collect();
        assert_eq!(
            rows,
            [
                (part, 5, 6, None),
                ("Falling Star", 3, 3, Some("dexterity")),
                ("Chaos Orb", 2, 9, Some("dexterity")),
            ]
        );
        let first = &table.cards[0];
        assert_eq!((first.coverage, first.oracle_id.len()), ("partial", 36));
        let formats: Vec<_> = first.formats.iter().map(|sum| &*sum.format).collect();
        assert_eq!(formats, ["vintage", "commander"]);
        assert_eq!(table.cards[2].coverage, "absent", "it has no file");
    }
}
