//! A resolved effect that sends damage to somebody else (CR 614.9).

use super::{DamageEffectKind, DamageTarget, GameState, Part};
use crate::prevention::{
    RedirectDestination, Shield, ShieldKind, ShieldSourceFilter, damageable_recipient,
};

/// Who is dealt the damage of `source` in the place of the first recipient. A
/// permanent that is gone or phased out is dealt none.
pub(super) fn recipient(
    state: &GameState,
    to: RedirectDestination,
    source: &crate::object::GameObject,
) -> Option<DamageTarget> {
    match to {
        RedirectDestination::Object(reference) => state
            .object(reference.object)
            .filter(|object| {
                object.version == reference.version
                    && !object.status.contains(crate::object::Status::PHASED_OUT)
            })
            .map(|object| DamageTarget::Object(object.id)),
        RedirectDestination::SourceController => Some(DamageTarget::Player(source.controller)),
        RedirectDestination::Player(player) => Some(DamageTarget::Player(player)),
    }
}

pub(super) fn shield_kind(
    state: &GameState,
    part: &Part,
    shield: Shield,
) -> Option<DamageEffectKind> {
    let ShieldKind::DealtInstead {
        source,
        combat_only,
        to,
        ..
    } = shield.kind
    else {
        return None;
    };
    if combat_only && !part.view.is_combat {
        return None;
    }
    let actual = || state.damage_source(part.view.source, part.source_version);
    let dealt = match source {
        None => true,
        Some(ShieldSourceFilter::Exact(source)) => source.deals_as(state, actual()?),
        Some(ShieldSourceFilter::Matching {
            sources,
            chosen_color,
            chosen_subtype,
            text,
            this,
        }) => crate::eval::matches_damage_source_with_choices(
            sources,
            state,
            actual()?,
            shield.controller,
            crate::text_changes::RuleContext {
                source: this,
                text,
                resolved_name: None,
                resolved_subtype: chosen_subtype,
                reference: None,
                event_mana_value: None,
            },
            chosen_color,
            chosen_subtype,
        ),
    };
    if !dealt {
        return None;
    }
    let to = recipient(state, to, actual()?)?;
    (to != part.view.recipient
        && damageable_recipient(state, part.view.recipient)
        && damageable_recipient(state, to))
    .then_some(DamageEffectKind::Redirect { to })
}
