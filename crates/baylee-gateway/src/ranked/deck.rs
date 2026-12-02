//! Host-side ranked admission and the only supported ranked table configuration.

use baylee_cards::decks::LoadedDeck;
use baylee_core::preset::{FormatId, GamePreset, HouseRules, SeatController};
use central_api::ranked::{Format, PoolEntry};

use crate::{ErrorBody, Json, Shared, StatusCode, db_down, err, err_saying};

type Failure = (StatusCode, Json<ErrorBody>);

async fn legal(state: &Shared, format: Format, deck: &LoadedDeck) -> Result<(), Failure> {
    state
        .blocks
        .check_loaded(deck, time::OffsetDateTime::now_utc())?;
    let unavailable = || {
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "ranked legality catalog unavailable",
        )
    };
    let catalog = state.catalog.as_ref().ok_or_else(unavailable)?;
    let held = state
        .pool_facts
        .get(catalog)
        .await
        .map_err(|e| db_down(&e))?;
    let facts = held.table.as_deref().ok_or_else(unavailable)?;
    baylee_cards::ranked::admit(format.as_str(), deck, facts)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))
}

/// The host computes both proof and rating pool from the cards it resolved.
pub(super) async fn validate(
    state: &Shared,
    format: Format,
    cards: &[String],
    sideboard: &[String],
    commanders: &[String],
) -> Result<(LoadedDeck, [u8; 32], Vec<PoolEntry>), Failure> {
    let reg = baylee_cards::ranked::registration(format.as_str(), cards, sideboard, commanders)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
    legal(state, format, &reg.deck).await?;
    // Verify alternate physical printings before accepting even the first seat.
    let mut single = baylee_cards::decks::preset_for_all(0, &[&reg.deck]);
    crate::routes::hydrate_rules(state, &mut single).await?;
    let pool = baylee_cards::ranked::rating_pool(&reg)
        .into_iter()
        .map(|(card, copies)| PoolEntry { card, copies })
        .collect();
    Ok((reg.deck, reg.digest, pool))
}

fn mode(format: Format) -> (FormatId, i32) {
    match format {
        Format::Standard => (FormatId::Freeform, 20),
        Format::Highlander => (FormatId::Highlander, 20),
        Format::Commander => (FormatId::Commander, 40),
    }
}

pub(super) fn safe_setup(format: Format, preset: &GamePreset) -> bool {
    let (expected, life) = mode(format);
    preset.format == expected
        && preset.house_rules == HouseRules::ranked()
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

pub(super) async fn preset(
    state: &Shared,
    format: Format,
    decks: [&LoadedDeck; 2],
    seed: u64,
    ai_seats: u8,
) -> Result<GamePreset, Failure> {
    // Recheck both registrations after the second player arrives. A catalog
    // revision or a gateway block may have changed while the first waited.
    for deck in decks {
        legal(state, format, deck).await?;
    }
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
            assert_eq!(preset.house_rules.free_mulligan_count(), 0);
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
