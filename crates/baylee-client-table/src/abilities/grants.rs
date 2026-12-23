//! Which of the abilities a permanent was granted are the same ability.
//!
//! Three Great Divide Guides grant a land the same `{T}: Add one mana of any
//! color` three times. The engine rightly offers three (each lives as long as
//! its own Guide), and a player has one button to press. Equal is what the
//! abilities **do**, read off the cards that grant them, and never what their
//! sentences or names say. What cannot be compared stays apart: a card that
//! writes two grants the view cannot tell between, and a grantor this seat
//! may not see. Plain mana is the exception to the last: the view states its
//! colours and amount whoever grants it, so nothing about it is unknown.
//!
//! An ability on the stack is independent of its source (CR 113.7a) and a
//! mana ability never waits there (CR 605.3b), so of two equal grants
//! neither is the safer one to use. What the grantor *is* matters only to an
//! ability that reads it (Deconstruction Hammer's "Sacrifice Deconstruction
//! Hammer"), and those are never equal ([`reads_its_grantor`]).

use baylee_cards_dsl::{AbilityDef, AttachmentSource, Cost, CostDeed, CostPart, Effect, Modifier};
use baylee_view::{GrantSource, PlayerView};

use baylee_core::ids::ObjectId;
use baylee_engine::choice::PlayerAction;

/// Whether `a` and `b` are one ability to the player who has both.
#[must_use]
pub fn same(a: &GrantSource, b: &GrantSource) -> bool {
    if a.mana_ability != b.mana_ability || a.taps != b.taps {
        return false;
    }
    match (&a.mana, &b.mana) {
        // The host fills this only for a tap and nothing else that adds
        // unrestricted mana and does nothing else, so colours and amount are
        // the whole ability.
        (Some(a), Some(b)) => {
            a.amount == b.amount
                && a.colors.len() == b.colors.len()
                && a.colors.iter().all(|color| b.colors.contains(color))
        }
        (None, None) => match (written(a), written(b)) {
            (Some(a), Some(b)) => a == b && !a.reads_its_grantor(),
            _ => false,
        },
        _ => false,
    }
}

/// `grants` in groups of equal ones, in the order each is first granted.
#[must_use]
pub fn grouped(grants: &[GrantSource]) -> Vec<Vec<&GrantSource>> {
    let mut out: Vec<Vec<&GrantSource>> = Vec::new();
    for grant in grants {
        match out.iter_mut().find(|group| same(group[0], grant)) {
            Some(group) => group.push(grant),
            None => out.push(vec![grant]),
        }
    }
    out
}

/// Drops from a permanent's list every granted ability an earlier row
/// already offers.
pub(super) fn drop_repeats(
    view: &PlayerView,
    object: ObjectId,
    rows: &mut Vec<super::AbilityOption>,
) {
    let Some(object) = view.object(object).filter(|o| o.grants.len() > 1) else {
        return;
    };
    let mut kept: Vec<&GrantSource> = Vec::new();
    rows.retain(|row| {
        let Some(grant) = slot_of(&row.action).and_then(|slot| object.grant(slot)) else {
            return true;
        };
        let new = !kept.iter().any(|earlier| same(earlier, grant));
        if new {
            kept.push(grant);
        }
        new
    });
}

fn slot_of(action: &PlayerAction) -> Option<u32> {
    match *action {
        PlayerAction::ActivateAbility { ability_index, .. } => {
            baylee_engine::choice::granted_slot(ability_index)
        }
        _ => None,
    }
}

/// The index `object`'s granted ability `index` is offered under in `next`,
/// once the permanent that granted it in `last` is gone and an equal grant
/// stays: what the player chose, armed or lit is still there to do.
///
/// `None` where nothing has to change (not a grant, or still granted) and
/// where no equal grant is left.
#[must_use]
pub fn moved(last: &PlayerView, next: &PlayerView, object: ObjectId, index: u32) -> Option<u32> {
    let slot = baylee_engine::choice::granted_slot(index)?;
    let now = next.object(object)?;
    if now.grant(slot).is_some() {
        return None;
    }
    let was = last.object(object)?.grant(slot)?;
    now.grants
        .iter()
        .find(|grant| same(was, grant))
        .map(|grant| baylee_engine::choice::granted_ability(grant.slot))
}

/// A granted ability as a card writes it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Written {
    /// `Modifier::GrantActivated`'s own cost and effects.
    Plain {
        cost: Cost,
        effects: &'static [Effect],
        mana_ability: bool,
    },
    /// A whole definition: targets, timing and conditions with it.
    Whole(&'static AbilityDef),
}

impl Written {
    fn of(modifier: &'static Modifier) -> Option<Self> {
        match modifier {
            Modifier::GrantActivated {
                cost,
                effects,
                mana_ability,
            } => Some(Self::Plain {
                cost: *cost,
                effects,
                mana_ability: *mana_ability,
            }),
            Modifier::GrantActivatedDefinition(definition) => Some(Self::Whole(definition)),
            _ => None,
        }
    }

    fn cost(&self) -> Option<&Cost> {
        match self {
            Self::Plain { cost, .. }
            | Self::Whole(
                AbilityDef::Activated { cost, .. }
                | AbilityDef::ActivatedConditional { cost, .. }
                | AbilityDef::ModalActivated { cost, .. },
            ) => Some(cost),
            Self::Whole(_) => None,
        }
    }

    /// Whether this can be the ability the view describes: a mana ability or
    /// not, and with `{T}` in its cost or without.
    fn fits(&self, grant: &GrantSource) -> bool {
        let mana = match self {
            Self::Plain { mana_ability, .. } => *mana_ability,
            Self::Whole(definition) => definition.is_mana_ability(),
        };
        let taps = self
            .cost()
            .is_some_and(|cost| cost.parts.contains(&CostPart::TapSelf));
        mana == grant.mana_ability && taps == grant.taps
    }

    /// Whether what it does depends on which permanent granted it.
    fn reads_its_grantor(&self) -> bool {
        let Some(cost) = self.cost() else {
            // A definition this side does not take apart (a loyalty ability):
            // not known to be independent of its source.
            return true;
        };
        if cost.parts.iter().any(|part| {
            matches!(
                part,
                CostPart::SacrificeGrantor | CostPart::Do(CostDeed::UnattachGrantor)
            )
        }) {
            return true;
        }
        let lists: Vec<&'static [Effect]> = match self {
            Self::Plain { effects, .. }
            | Self::Whole(
                AbilityDef::Activated { effects, .. }
                | AbilityDef::ActivatedConditional { effects, .. },
            ) => vec![effects],
            Self::Whole(AbilityDef::ModalActivated { modes, .. }) => {
                modes.iter().map(|mode| mode.effects).collect()
            }
            Self::Whole(_) => return true,
        };
        let mut reads = false;
        for effects in lists {
            Effect::walk(effects, &mut 0, &mut |effect| {
                reads |= matches!(
                    effect,
                    Effect::GrantorDealsDamage { .. }
                        | Effect::SacrificeGrantor
                        | Effect::RelocateAttachment {
                            attachment: AttachmentSource::GrantedSource,
                            ..
                        }
                );
            });
        }
        reads
    }
}

/// The ability `grant` is, as the card that grants it writes it: the one
/// grant of the sentence the view names, or of the whole face where it names
/// none, that fits what the view says of it.
///
/// `None` where that is not exactly one, and for an ability inherited from
/// another card (`GrantSource::ability`: "has all activated abilities of
/// …"), whose linked "exiled with" card may differ between two equal texts
/// (CR 607.5).
fn written(grant: &GrantSource) -> Option<Written> {
    if grant.ability.is_some() {
        return None;
    }
    let rules = grant.rules?;
    let face = usize::from(rules.face);
    let abilities = baylee_cards::by_index(rules.card)?.abilities_for_face(face);
    let mut found: Option<Written> = None;
    for (index, ability) in abilities.iter().enumerate() {
        let elsewhere = grant.text.is_some_and(|at| {
            u32::try_from(index)
                .ok()
                .and_then(|index| baylee_cards::lines::ability_line(rules.card, face, index))
                .is_none_or(|line| line.line != at.line)
        });
        if elsewhere {
            continue;
        }
        let grants = baylee_cards::lines::grants_matching(ability, &mut 0, |modifier| {
            matches!(
                modifier,
                Modifier::GrantActivated { .. } | Modifier::GrantActivatedDefinition(_)
            )
        });
        for written in grants
            .into_iter()
            .filter_map(|(_, modifier)| Written::of(modifier))
            .filter(|written| written.fits(grant))
        {
            match found {
                Some(one) if one != written => return None,
                _ => found = Some(written),
            }
        }
    }
    found
}

#[cfg(test)]
mod tests;
