//! Host-side ranked admission and the only supported ranked table configuration.

use baylee_cards::decks::LoadedDeck;
use baylee_cards::ranked::Registration;
use baylee_cardtext::{PoolFacts, RankedCheck};
use baylee_core::ids::CardIndex;
use baylee_core::preset::{FormatId, GamePreset, HouseRules, SeatController};
use central_api::ranked::{Format, PoolEntry};

use crate::{ErrorBody, Json, Shared, StatusCode, db_down, err, err_saying};

type Failure = (StatusCode, Json<ErrorBody>);

async fn catalog_facts(state: &Shared) -> Result<std::sync::Arc<PoolFacts>, Failure> {
    let unavailable = || {
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "ranked legality catalog unavailable",
        )
    };
    let catalog = state.catalog.as_ref().ok_or_else(unavailable)?;
    let held = state
        .pool_facts
        .get(catalog, crate::bans::council(&state.db))
        .await
        .map_err(|e| db_down(&e))?;
    held.table.clone().ok_or_else(unavailable)
}

fn legal(
    blocks: &crate::blocks::Blocks,
    format: Format,
    deck: &LoadedDeck,
    facts: &PoolFacts,
) -> Result<(), Failure> {
    // A blocked card is a `409` elsewhere. Here every fault of the deck is one
    // status: Central's relay hands a player's client the number and no word,
    // and a `409` reads there as "ask again".
    blocks
        .check_loaded(deck, time::OffsetDateTime::now_utc())
        .map_err(|(_, body)| (StatusCode::BAD_REQUEST, body))?;
    baylee_cards::ranked::admit(format.as_str(), deck, facts)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))
}

/// A registered deck, with the proof and the rating pool the host computed
/// from the cards it resolved.
pub(crate) type Registered = (LoadedDeck, [u8; 32], Vec<PoolEntry>);

fn register(
    format: Format,
    [cards, sideboard, commanders]: [&[String]; 3],
) -> Result<Registration, Failure> {
    baylee_cards::ranked::registration(format.as_str(), cards, sideboard, commanders)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))
}

/// Verifies alternate physical printings before accepting even the first
/// seat, and answers what is registered.
async fn registered(state: &Shared, reg: Registration) -> Result<Registered, Failure> {
    let mut single = baylee_cards::decks::preset_for_all(0, &[&reg.deck]);
    crate::routes::hydrate_rules(state, &mut single).await?;
    let pool = baylee_cards::ranked::rating_pool(&reg)
        .into_iter()
        .map(|(card, copies)| PoolEntry { card, copies })
        .collect();
    Ok((reg.deck, reg.digest, pool))
}

/// Reads a deck and holds it to its format's rules and list as they stand
/// now. The refusal names cards: it is for the deck's own player.
pub(crate) async fn validate(
    state: &Shared,
    format: Format,
    cards: &[String],
    sideboard: &[String],
    commanders: &[String],
) -> Result<Registered, Failure> {
    let reg = register(format, [cards, sideboard, commanders])?;
    let facts = catalog_facts(state).await?;
    legal(&state.blocks, format, &reg.deck, &facts)?;
    registered(state, reg).await
}

/// What [`validate`] would answer this deck, before anybody is matched: the
/// same rules, table, blocks and scripts, with every reason typed.
///
/// # Errors
/// Where this gateway cannot tell: no card table, or no database.
pub(super) async fn check(
    state: &Shared,
    format: Format,
    zones: [&[String]; 3],
) -> Result<RankedCheck, Failure> {
    let refused = |reason: String| RankedCheck {
        reason: Some(reason),
        ..RankedCheck::default()
    };
    let facts = catalog_facts(state).await?;
    // Asked first and answered whole: a deck is not registered with a card no
    // game takes, and its player wants all of them and not the first.
    let [cards, sideboard, commanders] = zones;
    if let Ok(read) = baylee_cards::decks::read_lines("", cards, sideboard, commanders) {
        let missing = read.unplayable();
        if let Some(first) = missing.first() {
            return Ok(RankedCheck {
                incomplete: Some(first.get()),
                reason: Some(baylee_cards::decks::unplayable_in_english(&missing)),
                unplayable: missing.into_iter().map(CardIndex::get).collect(),
                ..RankedCheck::default()
            });
        }
    }
    let reg = match register(format, zones) {
        Ok(reg) => reg,
        Err((_, Json(body))) => return Ok(refused(body.error.into_owned())),
    };
    if let Err((_, Json(body))) = legal(&state.blocks, format, &reg.deck, &facts) {
        let report = baylee_cards::formats::validate_loaded(
            &reg.deck,
            baylee_cards::formats::Rules {
                format: format.as_str(),
                facts: Some(&facts),
                list: None,
            },
        );
        return Ok(RankedCheck {
            legal: false,
            problems: report.problems,
            unknown: report.unchecked.cards,
            incomplete: baylee_cards::ranked::incomplete(&reg.deck).map(CardIndex::get),
            unplayable: Vec::new(),
            reason: Some(body.error.into_owned()),
        });
    }
    match registered(state, reg).await {
        Ok(_) => Ok(RankedCheck {
            legal: true,
            ..RankedCheck::default()
        }),
        Err((StatusCode::BAD_REQUEST, Json(body))) => Ok(refused(body.error.into_owned())),
        Err(cannot_tell) => Err(cannot_tell),
    }
}

/// Reads a deck that was registered before, without asking whether its format
/// still takes it: [`preset`] asks that of a duel that has not begun.
pub(super) async fn resolve(
    state: &Shared,
    format: Format,
    zones: [&[String]; 3],
) -> Result<Registered, Failure> {
    registered(state, register(format, zones)?).await
}

pub(crate) fn mode(format: Format) -> (FormatId, i32) {
    match format {
        Format::Standard => (FormatId::Freeform, 20),
        Format::Highlander => (FormatId::Highlander, 20),
        Format::Commander => (FormatId::Commander, 40),
    }
}

pub(super) fn safe_setup(format: Format, preset: &GamePreset) -> bool {
    let (expected, life) = mode(format);
    preset.format == expected
        && preset.house_rules.is_ranked()
        && preset.modifiers.is_empty()
        && preset.seats.len() == 2
        && preset.seats.iter().all(|s| {
            matches!(s.controller, SeatController::Open)
                && s.capabilities == baylee_core::preset::SeatCapabilities::default()
                && s.starting_life == Some(life)
                && s.starting_hand.is_none()
                && s.starting_battlefield.is_empty()
                && s.team.is_none()
                && s.emblems.is_empty()
        })
        && preset.validate().is_ok()
}

/// The ranked table for `decks`. `ai_seats` names the seats Baylee Central
/// assigned to AI accounts (`HostRequest::AiSeats`, bit 0 for seat 0):
/// a person facing one plays on the idle guard instead of the decision
/// clock (owner, 02.12.2026). A replicated duel passes zero, which is what
/// [`safe_setup`] holds its engines to.
pub(super) fn duel(format: Format, decks: [&LoadedDeck; 2], seed: u64, ai_seats: u8) -> GamePreset {
    let mut preset = baylee_cards::decks::preset_for_all(seed, &decks);
    let (engine_format, life) = mode(format);
    preset.format = engine_format;
    preset.house_rules = HouseRules::ranked_with_ai_seats(ai_seats);
    for seat in &mut preset.seats {
        seat.controller = SeatController::Open;
        seat.starting_life = Some(life);
    }
    preset
}

/// Both seats must pass against the same snapshot. Either caller may
/// trigger launch, so only single-seat registration may name rejected cards.
fn check_pair(
    blocks: &crate::blocks::Blocks,
    format: Format,
    decks: [&LoadedDeck; 2],
    facts: &PoolFacts,
) -> Result<(), Failure> {
    for deck in decks {
        legal(blocks, format, deck, facts)
            .map_err(|(code, _)| err(code, "ranked registration no longer valid"))?;
    }
    Ok(())
}

pub(super) async fn preset(
    state: &Shared,
    format: Format,
    decks: [&LoadedDeck; 2],
    seed: u64,
    ai_seats: u8,
) -> Result<GamePreset, Failure> {
    // Recheck both registrations after the second player arrives. A catalog
    // revision, a ban or a gateway block may have come while the first waited.
    let facts = catalog_facts(state).await?;
    check_pair(&state.blocks, format, decks, &facts)?;
    begun(state, format, decks, seed, ai_seats).await
}

/// The table of a duel that has begun, for an engine that takes it over. A
/// ban that came since touches no game that is being played.
pub(super) async fn begun(
    state: &Shared,
    format: Format,
    decks: [&LoadedDeck; 2],
    seed: u64,
    ai_seats: u8,
) -> Result<GamePreset, Failure> {
    let mut preset = duel(format, decks, seed, ai_seats);
    crate::routes::hydrate_rules(state, &mut preset).await?;
    preset
        .validate()
        .map_err(|_| err(StatusCode::BAD_REQUEST, "invalid ranked table"))?;
    Ok(preset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::preset::LoopPolicy;

    #[test]
    fn a_new_sideboard_ban_stops_either_seat_without_disclosing_the_card() {
        use baylee_cardtext::{CardLine, Legality, PoolFactsBody};
        let deck = |side: &[String]| {
            baylee_cards::ranked::registration("standard", &["60 Forest".into()], side, &[])
                .unwrap()
                .deck
        };
        let first = deck(&[]);
        let second = deck(&["1 Sol Ring".into()]);
        let blocks = crate::blocks::Blocks::default();
        let table = |status| {
            let rows = [("Forest", Legality::Legal), ("Sol Ring", status)]
                .into_iter()
                .map(|(name, verdict)| CardLine {
                    index: baylee_cards::decks::by_name(name).unwrap().get(),
                    legalities: [("standard".to_owned(), verdict.word().to_owned())].into(),
                    printed: Vec::new(),
                })
                .collect();
            PoolFacts::from(PoolFactsBody::assemble(Vec::new(), rows))
        };
        for pair in [[&first, &second], [&second, &first]] {
            assert!(check_pair(&blocks, Format::Standard, pair, &table(Legality::Legal)).is_ok());
            let (code, Json(body)) =
                check_pair(&blocks, Format::Standard, pair, &table(Legality::Banned)).unwrap_err();
            assert_eq!(code, StatusCode::BAD_REQUEST);
            assert_eq!(body.error, "ranked registration no longer valid");
            assert!(body.refused.is_none());
            assert!(check_pair(&blocks, Format::Standard, pair, &PoolFacts::default()).is_err());
        }
    }

    /// A card the council bans while the first player waits. Both decks were
    /// fine at registration; the start refuses the pair and names no card,
    /// because either player may be the one who reads it.
    #[test]
    fn a_council_ban_that_came_meanwhile_stops_the_start() {
        use baylee_cardtext::{CardLine, Legality, PoolFactsBody};
        let index = |name: &str| baylee_cards::decks::by_name(name).unwrap().get();
        let table = |council: Legality| {
            let rows = [("Forest", Legality::Legal), ("Skullclamp", council)]
                .into_iter()
                .map(|(name, verdict)| CardLine {
                    index: index(name),
                    legalities: [
                        ("vintage".to_owned(), "legal".to_owned()),
                        ("highlander".to_owned(), verdict.word().to_owned()),
                    ]
                    .into(),
                    printed: Vec::new(),
                })
                .collect();
            PoolFacts::from(PoolFactsBody::assemble(Vec::new(), rows))
        };
        let read = |rows: &[&str]| {
            let rows: Vec<String> = rows.iter().map(|row| (*row).to_owned()).collect();
            baylee_cards::ranked::registration("highlander", &rows, &[], &[])
                .unwrap()
                .deck
        };
        let plain = read(&["100 Forest"]);
        let clamped = read(&["100 Forest", "1 Skullclamp"]);
        let blocks = crate::blocks::Blocks::default();
        let pair = [&plain, &clamped];
        assert!(check_pair(&blocks, Format::Highlander, pair, &table(Legality::Legal)).is_ok());
        let (code, Json(body)) =
            check_pair(&blocks, Format::Highlander, pair, &table(Legality::Banned)).unwrap_err();
        assert_eq!(code, StatusCode::BAD_REQUEST);
        assert_eq!(body.error, "ranked registration no longer valid");
        let (_, Json(body)) = legal(
            &blocks,
            Format::Highlander,
            &clamped,
            &table(Legality::Banned),
        )
        .unwrap_err();
        assert_eq!(
            body.error,
            "the deck does not fit European Highlander: Skullclamp is banned"
        );
    }

    #[test]
    fn ranked_duels_have_two_ordinary_human_seats_and_immutable_rules() {
        let deck = baylee_cards::ranked::registration("standard", &["60 Forest".into()], &[], &[])
            .unwrap()
            .deck;
        for (format, engine_format, life) in [
            (Format::Standard, FormatId::Freeform, 20),
            (Format::Highlander, FormatId::Highlander, 20),
            (Format::Commander, FormatId::Commander, 40),
        ] {
            let preset = duel(format, [&deck, &deck], 789, 0);
            assert_eq!(preset.format, engine_format);
            assert_eq!(preset.seats.len(), 2);
            for seat in &preset.seats {
                assert!(matches!(seat.controller, SeatController::Open));
                assert_eq!(seat.starting_life, Some(life));
                assert!(seat.team.is_none());
                assert!(!seat.capabilities.see_hidden && !seat.capabilities.dev_commands);
                assert!(seat.starting_hand.is_none() && seat.starting_battlefield.is_empty());
            }
            assert!(preset.house_rules.ranked_duel);
            assert!(preset.house_rules.starting_player.is_none());
            assert_eq!(preset.house_rules.free_mulligan_count(), 1);
            assert_eq!(preset.house_rules.loop_policy, LoopPolicy::CompRulesDraw);
            assert!(!preset.house_rules.takebacks && !preset.house_rules.time_extension_votes);
        }
    }

    /// A person facing an AI account plays on the idle guard (owner,
    /// 02.12.2026). Two people pass zero and keep the plain ranked rules,
    /// which are the only ones a replicated table admits.
    #[test]
    fn a_person_facing_an_ai_plays_on_the_idle_guard() {
        let deck = baylee_cards::ranked::registration("standard", &["60 Forest".into()], &[], &[])
            .unwrap()
            .deck;
        let people = duel(Format::Standard, [&deck, &deck], 7, 0);
        assert!(people.house_rules.idle_guard_seats.is_empty());
        assert!(safe_setup(Format::Standard, &people));
        let facing_ai = duel(Format::Standard, [&deck, &deck], 7, 2);
        assert_eq!(facing_ai.house_rules.idle_guard_seats, [0]);
        assert!(facing_ai.validate().is_ok());
        assert!(!safe_setup(Format::Standard, &facing_ai));
    }
}
