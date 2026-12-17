use super::*;
use crate::test_support::{ViewBuilder, token};
use baylee_core::ids::PrintRef;
use baylee_view::{CardIdentity, ObjectStatus, RulesFace};

/// A permanent of the pool's `name`, with its printed card types and
/// subtypes as the engine would project them untouched.
fn card(slot: u32, name: &str) -> PublicObject {
    let index = baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name}"));
    let face = &baylee_cards::by_index(index).unwrap().faces[0];
    let mut o = token(slot, 0, name, 1, 1);
    o.card = Some(CardIdentity {
        index,
        print: PrintRef::new(1),
        face: 0,
    });
    o.rules = o.card.map(RulesFace::from);
    o.types = face.types;
    o.supertypes = face.supertypes;
    o
}

fn id(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

/// `o`, projected with `kind` added (layer 4).
fn plus(mut o: PublicObject, kind: TypeSet) -> PublicObject {
    o.types = o.types.union(kind);
    o
}

fn lattice_table(extra: Vec<PublicObject>) -> PlayerView {
    let a = TypeSet::ARTIFACT;
    let mut mine = vec![
        card(1, "Mycosynth Lattice"),
        plus(card(2, "Forest"), a),
        plus(card(3, "Llanowar Elves"), a),
        plus(card(4, "Savannah"), a),
    ];
    mine.extend(extra);
    ViewBuilder::new(2)
        .with_battlefield(0, mine)
        .with_battlefield(
            1,
            vec![plus(card(10, "Grizzly Bears"), a), card(11, "Sol Ring")],
        )
        .build()
}

/// Report 01a280a4: under a Mycosynth Lattice every permanent is an artifact,
/// and the table says so once, naming the Lattice; no permanent's own label
/// repeats it and none needs a mark.
#[test]
fn a_lattice_is_one_notice_and_no_card_repeats_it() {
    let view = lattice_table(Vec::new());
    let changes = TypeChanges::of(&view);
    assert_eq!(changes.shared.len(), 1, "{changes:?}");
    let shared = &changes.shared[0];
    assert_eq!(shared.gained, TypeSet::ARTIFACT);
    assert!(shared.everyone);
    assert_eq!(shared.sources, vec![id(1)]);
    assert_eq!(
        shared.objects,
        [2, 3, 4, 10].map(id).to_vec(),
        "the Lattice and the Sol Ring printed it"
    );
    for object in [2, 3, 4, 10].map(id) {
        assert!(changes.explained(object));
        assert_eq!(changes.mark(object), None);
    }
}

/// A change particular to one card keeps its label: a creature that lost its
/// creature type (a god below its devotion) under a Lattice gained the shared
/// artifact and lost a type nobody else lost.
#[test]
fn a_card_s_own_change_is_not_explained_away() {
    let mut god = plus(card(5, "Heliod, God of the Sun"), TypeSet::ARTIFACT);
    god.types = god.types.difference(TypeSet::CREATURE);
    let view = lattice_table(vec![god]);
    let changes = TypeChanges::of(&view);
    assert!(!changes.explained(id(5)));
    assert!(changes.explained(id(2)));
}

/// Living Lands makes only the Forests creatures: one notice for them, and
/// each Forest wears a mark, since "every permanent" would not be true.
#[test]
fn a_change_to_some_permanents_marks_each_of_them() {
    let c = TypeSet::CREATURE;
    let view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![
                card(1, "Living Lands"),
                plus(card(2, "Forest"), c),
                plus(card(3, "Forest"), c),
                card(4, "Plains"),
            ],
        )
        .build();
    let changes = TypeChanges::of(&view);
    assert_eq!(changes.shared.len(), 1);
    assert!(!changes.shared[0].everyone);
    assert_eq!(changes.shared[0].sources, vec![id(1)]);
    assert_eq!(changes.mark(id(2)), Some(c));
    assert_eq!(changes.mark(id(4)), None);
}

/// A lone change with no source in sight is that card's (a crewed Vehicle,
/// an animated land, report 01a27b3afa14's Vraska): no notice, and its label
/// stays. Three alike with no source are one change.
#[test]
fn without_a_source_a_change_is_shared_only_by_several() {
    let c = TypeSet::CREATURE;
    let one = ViewBuilder::new(2)
        .with_battlefield(0, vec![plus(card(2, "Forest"), c), card(3, "Forest")])
        .build();
    let changes = TypeChanges::of(&one);
    assert!(changes.shared.is_empty());
    assert!(!changes.explained(id(2)));
    let many = ViewBuilder::new(2)
        .with_battlefield(
            0,
            (2..2 + u32::try_from(SHARED_AT).unwrap())
                .map(|slot| plus(card(slot, "Forest"), c))
                .collect::<Vec<_>>(),
        )
        .build();
    let changes = TypeChanges::of(&many);
    assert_eq!(changes.shared.len(), 1);
    assert!(changes.shared[0].sources.is_empty());
    assert!(changes.shared[0].everyone);
}

/// An Aura's or an Equipment's own host, or the source itself, is one card:
/// a static whose filter reaches only those names no shared change.
#[test]
fn a_static_on_its_own_host_is_no_source() {
    assert!(own_or_host(&Filter::This));
    assert!(own_or_host(&Filter::AttachedToBySource));
    assert!(own_or_host(&Filter::And(&[
        Filter::AttachedToBySource,
        Filter::CREATURE
    ])));
    assert!(!own_or_host(&Filter::InZone(
        baylee_cards_dsl::ZoneRef::Battlefield
    )));
}

/// A permanent that lost every ability (Humility, a Turn to Frog) names
/// nothing as a source.
#[test]
fn a_silenced_permanent_is_no_source() {
    let mut lattice = card(1, "Mycosynth Lattice");
    lattice.status = ObjectStatus::NO_ABILITIES;
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![lattice, plus(card(2, "Forest"), TypeSet::ARTIFACT)])
        .build();
    let changes = TypeChanges::of(&view);
    assert!(changes.shared.is_empty(), "{changes:?}");
    assert!(!changes.explained(id(2)));
}
