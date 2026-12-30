//! One private deal, one conversation. The gateway checks the submitted
//! copies again and keeps the unused cards as this seat's sideboard.

use crate::llm::{Credentials, Settings, deckchat::DeckChat};
use baylee_cards::draft::{
    BASICS, DraftAction, DraftPhase, DraftRequest, DraftTable, MAX_MAIN, MIN_MAIN, ProductKind,
};
use baylee_core::ids::CardIndex;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fmt::Write, time::Duration};

fn opening(pool: &[CardIndex]) -> anyhow::Result<String> {
    let mut text = format!(
        "In Sealed your private pool is all the cards from six boosters. There are no picks \
         or passes. Build a main deck of {MIN_MAIN} to {MAX_MAIN} cards, usually 40 including \
         about 17 lands. Use at most the copies shown, plus any number of the five listed \
         basic lands. Unused pool cards become your sideboard. Return one numeric card ID \
         per main deck copy, including lands.\n\nUnlimited basic lands\n"
    );
    for id in BASICS {
        let card = baylee_cards::by_index(id).ok_or_else(|| anyhow::anyhow!("unknown land"))?;
        writeln!(text, "{} {}", id.get(), card.name())?;
    }
    let mut counts = BTreeMap::new();
    for &card in pool {
        *counts.entry(card).or_insert(0_usize) += 1;
    }
    writeln!(text, "\nYour pool")?;
    for (id, count) in counts {
        let card = crate::narrator::card_text(id, 0)
            .ok_or_else(|| anyhow::anyhow!("unknown pool card"))?;
        writeln!(text, "{} {count}× {}", id.get(), card.trim())?;
    }
    Ok(text)
}

fn answer(pool: &[CardIndex], value: &Value) -> anyhow::Result<DraftAction> {
    let ids = value["main"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("missing main deck"))?;
    anyhow::ensure!(
        (MIN_MAIN..=MAX_MAIN).contains(&ids.len()),
        "invalid main deck size"
    );
    let mut unused = pool.to_vec();
    let mut main = Vec::with_capacity(ids.len());
    for id in ids {
        let card = CardIndex::new(serde_json::from_value(id.clone())?);
        if !BASICS.contains(&card) {
            let Some(at) = unused.iter().position(|&copy| copy == card) else {
                anyhow::bail!("a requested copy is outside this pool");
            };
            unused.swap_remove(at);
        }
        main.push(card);
    }
    Ok(DraftAction::Submit { main })
}

/// Ask the model for this seat's Sealed registration. Only the private
/// projection belonging to the current session may go into the prompt.
///
/// # Errors
/// Refuses a different product or phase, a closed seat, a failed call or
/// an answer outside the pool.
pub async fn build(
    table: &DraftTable,
    settings: Settings,
    credentials: Credentials,
    budget: Duration,
) -> anyhow::Result<DraftRequest> {
    anyhow::ensure!(
        table
            .room
            .product
            .as_ref()
            .is_some_and(|p| p.kind == ProductKind::Sealed),
        "this table is not Sealed"
    );
    let view = table
        .view
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("no deal yet"))?;
    anyhow::ensure!(
        view.phase == DraftPhase::Building && view.ready.get(view.seat) == Some(&false),
        "this seat is not building"
    );
    let schema = json!({
        "type":"object", "additionalProperties":false, "required":["main"],
        "properties":{"main":{"type":"array","items":{"type":"integer"},
                              "minItems":MIN_MAIN,"maxItems":MAX_MAIN}}
    });
    let chat = DeckChat::new(settings, credentials, opening(&view.pool)?, schema);
    let said = chat
        .send("", "Register your main deck.", budget)
        .await
        .map_err(|_| anyhow::anyhow!("model did not register a deck"))?;
    let action = answer(&view.pool, &said.value.unwrap_or_default())?;
    Ok(DraftRequest::Act {
        id: table.room.id.clone(),
        action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_explains_the_deal_and_counts_every_nonbasic_copy() {
        let spell = baylee_cards::decks::by_name("Serra Angel").unwrap();
        let pool = [spell, spell];
        let text = opening(&pool).unwrap();
        assert!(text.contains("private pool") && text.contains("six boosters"));
        assert!(text.contains("2× Serra Angel"));
        let mut main = vec![BASICS[0].get(); MIN_MAIN];
        main[..2].fill(spell.get());
        assert!(answer(&pool, &json!({"main":main})).is_ok());
        main[2] = spell.get();
        assert!(answer(&pool, &json!({"main":main})).is_err());
        assert!(answer(&pool, &json!({"main":[]})).is_err());
    }
}
