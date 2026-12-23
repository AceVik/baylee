//! A creature token of the chosen color and creature type
//! (`Effect::CreateTokenOfChosen`).

use super::{ProspectiveToken, apply_token_replacements, materialize_token_batch};
use crate::resolve::{Resolution, amount2};
use crate::state::GameState;
use baylee_cards_dsl::{Amount, TokenDef};
use baylee_core::color::{Color, ColorSet};
use baylee_core::mana::ManaColor;
use baylee_core::types::TypeSet;

/// What such a token is before the choices are read into it.
static CREATURE: TokenDef = TokenDef {
    types: TypeSet::CREATURE,
    ..TokenDef::DEFAULT
};

pub(super) fn create(
    state: &mut GameState,
    res: &mut Resolution,
    power: Amount,
    toughness: Amount,
) {
    res.subject.found.clear();
    let you = res.controller;
    // Nothing is created for a player who has left the game (CR 800.4b).
    if state.has_left(you) {
        return;
    }
    let read =
        |amount: &Amount| i16::try_from(amount2(amount, state, you, res)).unwrap_or(i16::MAX);
    let size = (read(&power), read(&toughness));
    let color = res.source_chosen_color(state);
    let subtype = res.source_chosen_subtype(state);
    let name = subtype
        .and_then(baylee_core::generated::subtypes::name)
        .map(|name| state.names.intern(name));
    let mut base = state.token_base_pt(&CREATURE, Some(size));
    let token = std::sync::Arc::make_mut(&mut base);
    if let Some(color) = color {
        token.colors = Color::ALL
            .into_iter()
            .filter(|one| ManaColor::from_color(*one) == color)
            .fold(ColorSet::EMPTY, |set, one| {
                set.union(ColorSet::from_slice(&[one]))
            });
    }
    if let Some(subtype) = subtype {
        token.subtypes.insert(subtype);
    }
    if let Some(name) = name {
        token.name = name;
    }
    let batch = vec![ProspectiveToken::Copy {
        base,
        own: None,
        token: None,
        token_face: 0,
        face: None,
        count: 1,
    }];
    let Some((controller, batch)) = apply_token_replacements(state, you, batch) else {
        state.numeric_failure = Some("token creation exceeds u32 objects");
        return;
    };
    let made = materialize_token_batch(state, controller, batch);
    super::remember_created_tokens(state, res, &made);
}
