//! Rules an effect states about a creature, told from abilities it gives.
//!
//! "Enchanted creature can't attack" gives the creature no ability: it is a
//! rule about the creature, applied after every characteristic is settled
//! (CR 613.11), so a creature that loses all its abilities still can't
//! attack. The engine writes the rule as a bit of the keyword set, where
//! combat, the view and every seat read it, and an effect that empties the
//! set took the rule with it.

use crate::{effects::ContinuousEffect, object::GameObject, state::GameState};
use baylee_cards_dsl::{Duration, KeywordSet, Layer, Modifier};

/// The bits that are sentences about a creature or a spell and no keyword.
const RULES: KeywordSet = KeywordSet::CANT_ATTACK
    .union(KeywordSet::CANT_BLOCK)
    .union(KeywordSet::UNBLOCKABLE)
    .union(KeywordSet::UNCOUNTERABLE);

/// The rules `fx` states about `obj`, which it applies to: nothing that
/// takes abilities away takes them.
///
/// Two kinds of effect give the sentence as an ability instead. A static
/// ability of the object itself ("This creature can't block unless …") is
/// gone with the object's abilities, and so is what the object gains for
/// good (Surge Engine: "loses defender and gains 'This creature can't be
/// blocked.'"); a rule a permanent states about itself ends with the turn or
/// with something it names. A sentence gained for a turn (Ogre Marauder) is
/// written `Modifier::GrantStatic`, whose effect is a static ability of the
/// object that gained it.
pub(super) fn stated(
    state: &GameState,
    fx: &ContinuousEffect,
    obj: &GameObject,
    layer: Layer,
) -> KeywordSet {
    // COMPAT(rules_revision 6): below it an effect that took a creature's
    // abilities took these rules too.
    if layer != Layer::Ability || state.rules_revision < 6 {
        return KeywordSet::EMPTY;
    }
    let (Modifier::AddKeyword(keywords) | Modifier::AddKeywordIfCountersAtLeast { keywords, .. }) =
        fx.modifier
    else {
        return KeywordSet::EMPTY;
    };
    // What is left of `keywords` without everything that is no rule.
    let rules = keywords.difference(keywords.difference(RULES));
    if rules.is_empty()
        || (fx.source == Some(obj.id)
            && (fx.origin.is_static() || fx.duration == Duration::Indefinitely))
    {
        return KeywordSet::EMPTY;
    }
    if let Modifier::AddKeywordIfCountersAtLeast { kind, at_least, .. } = fx.modifier
        && obj.counters.get(kind) < u16::from(at_least)
    {
        return KeywordSet::EMPTY;
    }
    rules
}
