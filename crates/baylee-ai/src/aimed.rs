//! What a spell or an ability on the stack targets, asked of it by a filter
//! ("target spell that targets a creature"). The view lists every target of
//! every instance of the word.

use baylee_cards_dsl::ZoneRef;
use baylee_core::ids::{PlayerId, TargetRef};
use baylee_view::{LogZone, PlayerView, PublicObject};

/// Whether a target of `spell` is a player `wanted` says yes to.
pub(crate) fn at_player(
    spell: &PublicObject,
    zone: ZoneRef,
    wanted: impl Fn(PlayerId) -> Option<bool>,
) -> Option<bool> {
    if zone != ZoneRef::Stack {
        return Some(false);
    }
    any(spell.targets.iter().filter_map(|target| match target {
        TargetRef::Player(player) => Some(wanted(*player)),
        TargetRef::Object(_) => None,
    }))
}

/// Whether a target of `spell` is a permanent, still the one it was chosen
/// as, that `wanted` says yes to.
pub(crate) fn at_permanent(
    view: &PlayerView,
    spell: &PublicObject,
    zone: ZoneRef,
    wanted: impl Fn(&PublicObject) -> Option<bool>,
) -> Option<bool> {
    if zone != ZoneRef::Stack {
        return Some(false);
    }
    any(spell.targets.iter().filter_map(|target| {
        let TargetRef::Object(target) = target else {
            return None;
        };
        let Some(known) = view.target_object(*target) else {
            return Some(None);
        };
        (known.is_current && known.zone == LogZone::Battlefield)
            .then(|| view.object(target.object).and_then(&wanted))
    }))
}

/// Yes if one is, no if none is, and nothing where one could not be read.
fn any(answers: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut unread = false;
    for answer in answers {
        match answer {
            Some(true) => return Some(true),
            Some(false) => {}
            None => unread = true,
        }
    }
    (!unread).then_some(false)
}
