//! Which of several replacements of one token creation comes first, where one
//! of them is an offer ([`ReplacementRule::MayCreateTokensInstead`],
//! CR 614.5, 616.1e).
//!
//! The player who creates the tokens applies the replacements in the order
//! they like. What an offer can be in that order is before the others or after
//! them: "that many Clue tokens instead" and then a Squirrel for each token, or
//! a Squirrel for each token and then as many Clues as all of them. Where the
//! two come to the same tokens the offer is made once. Where they do not it is
//! made before the others, and after a no once more behind them.

use super::super::token_offer::{self, Answer};
use super::{Applied, ProspectiveToken, TokenEntry, apply_rules, token_rule_controller_matches};
use crate::state::GameState;
use baylee_cards_dsl::{ReplacementRule, TokensInstead};
use baylee_core::generated::subtypes::{artifact, enchantment};
use baylee_core::ids::{ObjectId, PlayerId};

/// One offer: where it stands among the rules, and what it offers.
#[derive(Clone, Copy)]
struct Offer {
    key: (ObjectId, usize),
    instead: TokensInstead,
}

/// Applies every replacement of `batch`, offers among them. `None` when it is
/// more tokens than the game can hold.
pub(super) fn apply(
    state: &mut GameState,
    controller: PlayerId,
    batch: &mut Vec<ProspectiveToken>,
    applied: &mut Applied,
) -> Option<()> {
    let mut put_off: smallvec::SmallVec<[(ObjectId, usize); 2]> = smallvec::SmallVec::new();
    loop {
        let mut progressed = false;
        for offer in offers(state, controller, batch, applied) {
            // The one before it may have been taken, and changed the batch.
            if batch.iter().all(|item| item.count() == 0) {
                continue;
            }
            let again = !put_off.contains(&offer.key)
                && order_matters(state, controller, offer, batch, applied);
            let answer = token_offer::answer(state, controller, offer.key.0, offer.instead);
            if answer != Answer::No {
                let original = copied(state, offer, answer);
                *batch = replaced(state, offer.instead, original, batch);
            } else if again {
                put_off.push(offer.key);
                continue;
            }
            #[cfg(any(test, feature = "test-support"))]
            crate::ability_log::replaced(&state.replacement_rules[offer.key.1]);
            applied.rules.push(offer.key);
            progressed = true;
        }
        progressed |= apply_rules(state, controller, batch, applied)?;
        if !progressed {
            return Some(());
        }
    }
}

/// The offers that have not been answered for good and apply to `batch`.
fn offers(
    state: &GameState,
    controller: PlayerId,
    batch: &[ProspectiveToken],
    applied: &Applied,
) -> Vec<Offer> {
    if batch.iter().all(|item| item.count() == 0) {
        return Vec::new();
    }
    let entries = state.replacement_rules.iter().enumerate();
    entries
        .filter_map(|(index, entry)| {
            let ReplacementRule::MayCreateTokensInstead {
                controller_filter,
                instead,
                condition,
            } = entry.rule
            else {
                return None;
            };
            let key = (entry.source, index);
            let applies = !applied.rules.contains(&key)
                && token_rule_controller_matches(
                    state,
                    controller,
                    entry.source,
                    entry.controller,
                    controller_filter,
                    condition,
                )
                && (instead != TokensInstead::CopiesOfAttached
                    || attached(state, entry.source).is_some());
            applies.then_some(Offer { key, instead })
        })
        .collect()
}

fn attached(state: &GameState, source: ObjectId) -> Option<ObjectId> {
    state.object(source).and_then(|object| object.attached_to)
}

/// What the tokens become copies of, unless they are tokens of the rule's own.
fn copied(state: &GameState, offer: Offer, answer: Answer) -> Option<ObjectId> {
    match answer {
        Answer::CopyOf(original) => Some(original),
        Answer::Yes | Answer::No => attached(state, offer.key.0),
    }
}

/// Whether taking the offer before the other replacements comes to other
/// tokens than taking it after them.
fn order_matters(
    state: &mut GameState,
    controller: PlayerId,
    offer: Offer,
    batch: &[ProspectiveToken],
    applied: &Applied,
) -> bool {
    // Any permanent stands for the one that would be chosen.
    let original = match offer.instead {
        TokensInstead::Token(_) => None,
        TokensInstead::CopiesOfAttached => attached(state, offer.key.0),
        TokensInstead::CopiesOfChosen(filter) => {
            token_offer::copyable(state, controller, offer.key.0, filter)
                .first()
                .copied()
        }
    };
    let mut trial = |first: bool| {
        let mut applied = applied.trial();
        applied.rules.push(offer.key);
        let mut batch = batch.to_vec();
        if first {
            batch = replaced(state, offer.instead, original, &batch);
        }
        apply_rules(state, controller, &mut batch, &mut applied)?;
        if !first {
            batch = replaced(state, offer.instead, original, &batch);
            apply_rules(state, controller, &mut batch, &mut applied)?;
        }
        Some(batch)
    };
    match (trial(true), trial(false)) {
        (Some(before), Some(after)) => !same(&before, &after),
        _ => true,
    }
}

/// Whether two batches are the same tokens, in whatever order they are listed.
fn same(one: &[ProspectiveToken], other: &[ProspectiveToken]) -> bool {
    let count = |batch: &[ProspectiveToken], like: &ProspectiveToken| -> u64 {
        let alike = batch.iter().filter(|item| item.is_like(like));
        alike.map(|item| u64::from(item.count())).sum()
    };
    one.iter()
        .chain(other)
        .all(|item| count(one, item) == count(other, item))
}

/// `batch` with a token of `instead` in the place of each of its tokens.
fn replaced(
    state: &GameState,
    instead: TokensInstead,
    original: Option<ObjectId>,
    batch: &[ProspectiveToken],
) -> Vec<ProspectiveToken> {
    let copied = original
        .and_then(|original| state.source_identity(original))
        .and_then(|reference| crate::copiable_abilities::copy_snapshot(state, reference));
    batch
        .iter()
        .map(|item| match (instead, original, &copied) {
            (TokensInstead::Token(token), ..) => ProspectiveToken::Def {
                token,
                size: None,
                text: crate::text_changes::TextChangeMap::IDENTITY,
                entry: entry_of(token, item.entry_state()),
                count: item.count(),
            },
            (_, Some(original), Some((base, _))) => state.object(original).map_or_else(
                || item.clone(),
                |object| ProspectiveToken::copy_of(state, object, base, item.count()),
            ),
            _ => item.clone(),
        })
        .collect()
}

/// How the other token enters: as the first would have, but attached to its
/// host only if it is something that can be (CR 301.5, 303.4).
fn entry_of(token: &baylee_cards_dsl::TokenDef, mut entry: TokenEntry) -> TokenEntry {
    let attaches = [
        enchantment::AURA,
        artifact::EQUIPMENT,
        artifact::FORTIFICATION,
    ];
    if !attaches.iter().any(|kind| token.subtypes.contains(kind)) {
        entry.attach = None;
    }
    entry
}
