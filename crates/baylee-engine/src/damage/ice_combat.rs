//! Combat-only redirection to an exact permanent incarnation.
use super::{DamageEffectKind, GameState, Part};
use crate::prevention::{Shield, ShieldKind, damageable_recipient};

pub(super) fn shield_kind(
    state: &GameState,
    part: &Part,
    shield: Shield,
) -> Option<DamageEffectKind> {
    let ShieldKind::RedirectCombat {
        sources,
        to,
        context,
    } = shield.kind
    else {
        return None;
    };
    if !part.view.is_combat {
        return None;
    }
    let actual = state.damage_source(part.view.source, part.source_version)?;
    let to = super::dealt_instead::recipient(state, to, actual)?;
    if !damageable_recipient(state, to) || part.view.recipient == to {
        return None;
    }
    if !crate::eval::matches_damage_source_with_context(
        sources,
        state,
        actual,
        shield.controller,
        context,
    ) {
        return None;
    }
    Some(DamageEffectKind::Redirect { to })
}
