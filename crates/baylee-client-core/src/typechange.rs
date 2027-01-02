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
//! engine sends the projected types and not why. A permanent's gained type
//! is shared where a visible permanent's static ability adds it to more than
//! itself or what it is attached to (Mycosynth Lattice, Living Lands,
//! Opalescence) and that ability's filter provably takes the permanent in,
//! read against what the view shows ([`reaches`]). Where that cannot be
//! shown — a filter this reading does not know, a one-shot effect whose
//! source is gone, a crewed Vehicle beside a Living Lands — the permanent
//! keeps its own label: a label too many costs room, a fact missing costs
//! the game.

use std::collections::BTreeSet;

use baylee_cards_dsl::{AbilityDef, Filter, Modifier, ZoneRef};
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_view::{PlayerView, PublicObject};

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
        let deltas: Vec<(&PublicObject, TypeSet, TypeSet)> = seen
            .iter()
            .filter_map(|o| delta(o).map(|(gained, lost)| (*o, gained, lost)))
            .collect();
        let mut shared: Vec<Shared> = Vec::new();
        for kind in PERMANENT_TYPES {
            // Each source with the filters its statics adding `kind` reach.
            let adders: Vec<(&PublicObject, Vec<&'static Filter>)> = seen
                .iter()
                .map(|o| (*o, filters_adding(o, kind)))
                .filter(|(_, filters)| !filters.is_empty())
                .collect();
            let mut sources: Vec<ObjectId> = Vec::new();
            let mut objects: Vec<ObjectId> = Vec::new();
            for (object, gained, _) in &deltas {
                if !gained.contains(kind) {
                    continue;
                }
                // Only where the source's own filter provably takes this
                // permanent in: a crewed Vehicle beside Living Lands gained
                // its creature type from its crew, not from the Forests'.
                let from: Vec<ObjectId> = adders
                    .iter()
                    .filter(|(source, filters)| {
                        filters
                            .iter()
                            .any(|filter| reaches(filter, object, source) == Some(true))
                    })
                    .map(|(source, _)| source.id)
                    .collect();
                if from.is_empty() {
                    continue;
                }
                objects.push(object.id);
                for id in from {
                    if !sources.contains(&id) {
                        sources.push(id);
                    }
                }
            }
            if objects.is_empty() {
                continue;
            }
            sources.sort_by_key(|id| seen.iter().position(|o| o.id == *id));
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
        let mut changes = Self {
            shared,
            explained: BTreeSet::new(),
            marked: BTreeSet::new(),
        };
        changes.explain(
            deltas
                .iter()
                .map(|(o, gained, lost)| (o.id, *gained, *lost)),
        );
        changes
    }

    /// Files as explained each permanent whose whole change is gains its
    /// groups say, and as marked those a group says of only some.
    fn explain(&mut self, deltas: impl Iterator<Item = (ObjectId, TypeSet, TypeSet)>) {
        for (id, gained, lost) in deltas {
            if !lost.is_empty() {
                continue;
            }
            let groups: Vec<&Shared> = self
                .shared
                .iter()
                .filter(|s| s.objects.contains(&id))
                .collect();
            let covered = groups
                .iter()
                .fold(TypeSet::EMPTY, |all, s| all.union(s.gained));
            if !groups.is_empty() && covered.contains(gained) {
                self.explained.insert(id);
                if groups.iter().any(|s| !s.everyone) {
                    self.marked.insert(id);
                }
            }
        }
    }

    /// The `index`-th notice found no place on the table, so it says
    /// nothing: every permanent it spoke for says its own line again.
    pub fn unsay(&mut self, index: usize) {
        if let Some(group) = self.shared.get(index) {
            for id in &group.objects {
                self.explained.remove(id);
                self.marked.remove(id);
            }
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

/// The filters of `object`'s static abilities that add `kind` to permanents
/// other than itself and what it is attached to: what a notice's source
/// reaches. Empty for a permanent that lost its abilities. A static with a
/// condition (a station striation) is left out: the view does not say whether
/// it holds, and a source that may be inactive names nothing.
fn filters_adding(object: &PublicObject, kind: TypeSet) -> Vec<&'static Filter> {
    if object.status.has_no_abilities() {
        return Vec::new();
    }
    let Some(def) = object
        .rules
        .or(object.card.map(baylee_view::RulesFace::from))
        .and_then(|rules| {
            baylee_cards::by_index(rules.card).map(|def| (def, usize::from(rules.face)))
        })
    else {
        return Vec::new();
    };
    def.0
        .abilities_for_face(def.1)
        .iter()
        .filter_map(|ability| match ability {
            AbilityDef::Static(s)
                if s.condition.is_none()
                    && added_types(&s.modifier).contains(kind)
                    && !own_or_host(&s.filter) =>
            {
                Some(&s.filter)
            }
            _ => None,
        })
        .collect()
}

/// Whether `filter`, written on `source`, takes `object` on the battlefield
/// in, as far as the view can say: `None` for anything this reading does not
/// know, which keeps the permanent's own label. Read against the types the
/// object has now: a filter that asks for what the effect itself changes
/// ("noncreature artifacts") answers no, and the label stays.
fn reaches(filter: &Filter, object: &PublicObject, source: &PublicObject) -> Option<bool> {
    let all = |parts: &[Filter]| {
        let mut known = true;
        for part in parts {
            match reaches(part, object, source) {
                Some(false) => return Some(false),
                None => known = false,
                Some(true) => {}
            }
        }
        known.then_some(true)
    };
    let any = |parts: &[Filter]| {
        let mut known = true;
        for part in parts {
            match reaches(part, object, source) {
                Some(true) => return Some(true),
                None => known = false,
                Some(false) => {}
            }
        }
        known.then_some(false)
    };
    match filter {
        Filter::Any | Filter::InZone(ZoneRef::Battlefield) => Some(true),
        Filter::This => Some(object.id == source.id),
        Filter::Another => Some(object.id != source.id),
        Filter::And(parts) => all(parts),
        Filter::Or(parts) => any(parts),
        Filter::Not(inner) => reaches(inner, object, source).map(|yes| !yes),
        Filter::HasType(types) => Some(object.types.intersects(*types)),
        Filter::LacksType(types) => Some(!object.types.intersects(*types)),
        Filter::HasSupertype(types) => Some(object.supertypes.contains(*types)),
        Filter::HasSubtype(subtype) => Some(object.subtypes.contains(*subtype)),
        Filter::HasNonbasicLandType => Some(
            object
                .subtypes
                .intersects(baylee_core::types::SubtypeSet::NONBASIC_LANDS),
        ),
        // CR 109.5: "you" is the source's controller.
        Filter::ControlledByYou => Some(object.controller == source.controller),
        _ => None,
    }
}

/// The card types a static ability's modifier adds in layer 4.
fn added_types(modifier: &Modifier) -> TypeSet {
    match modifier {
        Modifier::AddType(types)
        | Modifier::AddTypeIfCountersAtLeast { types, .. }
        | Modifier::BecomeType { types, .. }
        | Modifier::BecomeTypes { types, .. }
        | Modifier::BecomeOnly { types, .. } => *types,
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
