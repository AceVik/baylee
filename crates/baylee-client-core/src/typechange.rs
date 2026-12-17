//! Card types the table gained together (report 01a280a4).
//!
//! A permanent whose card types differ from its print carries a label saying
//! what it is now ("Now: Artifact Creature — Elf", report 01a27b3afa14). That
//! is right for one Vraska returned as a Treasure, and wrong for a Mycosynth
//! Lattice: every permanent on the table gained the same type from the same
//! source, every one of them said so beside its print, and the owner found
//! the table buried under the one sentence thirty times ("überlädt die
//! Ansicht"). What the player must know there is one fact — every permanent
//! is an artifact as well, because of the Lattice — and it is said once, at
//! the table's middle ([`Shared`]). The labels keep what is particular to a
//! card: a permanent whose change the shared gain does not explain whole (a
//! type lost, a type no one else gained) says its whole current line as
//! before, and the one hovered says it too.
//!
//! Decided here from the view alone, with the registry for the sources: the
//! engine sends the projected types and not why. A type counts as gained
//! together where a visible permanent's static ability adds it to more than
//! itself or what it is attached to (Mycosynth Lattice, Living Lands,
//! Opalescence) and at least one permanent gained it, or, with no such
//! source in sight (a one-shot "lands you control become creatures"), where
//! at least [`SHARED_AT`] permanents gained it.

use std::collections::BTreeSet;

use baylee_cards_dsl::{AbilityDef, Filter, Modifier};
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_view::{PlayerView, PublicObject};

/// How many permanents gaining one card type make it a shared change where
/// no visible source says so.
pub const SHARED_AT: usize = 3;

/// The card types a permanent can have and gain (CR 110.4): the order the
/// notices are counted in.
const PERMANENT_TYPES: [TypeSet; 7] = [
    TypeSet::ARTIFACT,
    TypeSet::CREATURE,
    TypeSet::ENCHANTMENT,
    TypeSet::LAND,
    TypeSet::PLANESWALKER,
    TypeSet::BATTLE,
    TypeSet::KINDRED,
];

/// Card types a group of permanents gained together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    /// The card types they gained.
    pub gained: TypeSet,
    /// The permanents that gained them, in the view's order.
    pub objects: Vec<ObjectId>,
    /// Whether every permanent on the battlefield has them now: the notice
    /// then says "every permanent", and no card needs a mark of its own.
    pub everyone: bool,
    /// The visible permanents whose static ability adds them, in the view's
    /// order. Empty where none is in sight.
    pub sources: Vec<ObjectId>,
}

/// The table's shared type changes, and which permanents they explain.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeChanges {
    /// One per group, in [`PERMANENT_TYPES`] order of its first type.
    pub shared: Vec<Shared>,
    /// Permanents whose whole change from their print is a shared gain.
    explained: BTreeSet<ObjectId>,
    /// Of those, the ones a notice does not cover by "every permanent".
    marked: BTreeSet<ObjectId>,
}

impl TypeChanges {
    /// The view's battlefield read for gains it shares.
    #[must_use]
    pub fn of(view: &PlayerView) -> Self {
        let seen: Vec<&PublicObject> = view
            .battlefield
            .iter()
            .filter(|o| !o.status.is_face_down())
            .collect();
        let deltas: Vec<(ObjectId, TypeSet, TypeSet)> = seen
            .iter()
            .filter_map(|o| delta(o).map(|(gained, lost)| (o.id, gained, lost)))
            .collect();
        let mut shared: Vec<Shared> = Vec::new();
        for kind in PERMANENT_TYPES {
            let objects: Vec<ObjectId> = deltas
                .iter()
                .filter(|(_, gained, _)| gained.contains(kind))
                .map(|(id, _, _)| *id)
                .collect();
            if objects.is_empty() {
                continue;
            }
            let sources: Vec<ObjectId> = seen
                .iter()
                .filter(|o| adds_to_others(o, kind))
                .map(|o| o.id)
                .collect();
            if sources.is_empty() && objects.len() < SHARED_AT {
                continue;
            }
            // Two types the same permanents gained from the same sources are
            // one change (Life and Limb's creature and land): one notice.
            if let Some(same) = shared
                .iter_mut()
                .find(|s| s.objects == objects && s.sources == sources)
            {
                same.gained = same.gained.union(kind);
            } else {
                shared.push(Shared {
                    gained: kind,
                    objects,
                    everyone: false,
                    sources,
                });
            }
        }
        for group in &mut shared {
            group.everyone = seen.iter().all(|o| o.types.contains(group.gained));
        }
        let mut explained = BTreeSet::new();
        let mut marked = BTreeSet::new();
        for (id, gained, lost) in deltas {
            if !lost.is_empty() {
                continue;
            }
            let groups: Vec<&Shared> = shared
                .iter()
                .filter(|s| s.objects.contains(&id))
                .collect();
            let covered = groups
                .iter()
                .fold(TypeSet::EMPTY, |all, s| all.union(s.gained));
            if covered.contains(gained) {
                explained.insert(id);
                if groups.iter().any(|s| !s.everyone) {
                    marked.insert(id);
                }
            }
        }
        Self {
            shared,
            explained,
            marked,
        }
    }

    /// Whether `object`'s whole change from its print is said by a notice,
    /// so its own label need not repeat it.
    #[must_use]
    pub fn explained(&self, object: ObjectId) -> bool {
        self.explained.contains(&object)
    }

    /// The types a notice that does not cover every permanent says `object`
    /// gained with others: what its mark names. `None` where the object's
    /// change is its own or "every permanent" already says it.
    #[must_use]
    pub fn mark(&self, object: ObjectId) -> Option<TypeSet> {
        self.marked.contains(&object).then(|| {
            self.shared
                .iter()
                .filter(|s| !s.everyone && s.objects.contains(&object))
                .fold(TypeSet::EMPTY, |all, s| all.union(s.gained))
        })
    }
}

/// The card types `object` gained and lost against the face its rules come
/// from (its own card's, or for a copy the copied card's, CR 707.2); `None`
/// where they are its print's or the registry has no face to ask.
fn delta(object: &PublicObject) -> Option<(TypeSet, TypeSet)> {
    let rules = object
        .rules
        .or(object.card.map(baylee_view::RulesFace::from))?;
    let printed = baylee_cards::by_index(rules.card)?
        .faces
        .get(usize::from(rules.face))?
        .types;
    (object.types != printed).then(|| {
        (
            object.types.difference(printed),
            printed.difference(object.types),
        )
    })
}

/// Whether `object` has a static ability that adds `kind` to permanents other
/// than itself and what it is attached to: the source a notice names.
fn adds_to_others(object: &PublicObject, kind: TypeSet) -> bool {
    if object.status.has_no_abilities() {
        return false;
    }
    let Some(rules) = object
        .rules
        .or(object.card.map(baylee_view::RulesFace::from))
    else {
        return false;
    };
    let Some(def) = baylee_cards::by_index(rules.card) else {
        return false;
    };
    def.abilities_for_face(usize::from(rules.face))
        .iter()
        .any(|ability| match ability {
            AbilityDef::Static(s) => {
                added_types(&s.modifier).contains(kind) && !own_or_host(&s.filter)
            }
            _ => false,
        })
}

/// The card types a static ability's modifier adds in layer 4.
fn added_types(modifier: &Modifier) -> TypeSet {
    match modifier {
        Modifier::AddType(types)
        | Modifier::AddTypeIfCountersAtLeast { types, .. }
        | Modifier::BecomeType { types, .. }
        | Modifier::BecomeTypes { types, .. } => *types,
        Modifier::AnimateNoncreatureArtifact
        | Modifier::AnimateNoncreatureArtifactWithoutAbilitiesUntilEndOfTurnAfterDeparture => {
            TypeSet::ARTIFACT.union(TypeSet::CREATURE)
        }
        Modifier::CreatureWithManaValuePT => TypeSet::CREATURE,
        _ => TypeSet::EMPTY,
    }
}

/// Whether a filter reaches only its source or what the source is attached
/// to: an animated self, an Aura's or an Equipment's host. Such a change is
/// one card's, and its label says it.
fn own_or_host(filter: &Filter) -> bool {
    match filter {
        Filter::This | Filter::AttachedToBySource => true,
        Filter::And(all) => all.iter().any(own_or_host),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
