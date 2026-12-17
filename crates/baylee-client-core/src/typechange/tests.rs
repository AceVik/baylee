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
    o.subtypes = baylee_core::types::SubtypeSet::EMPTY;
    for subtype in face.subtypes {
        o.subtypes.insert(*subtype);
    }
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

/// With no source in sight a change is the card's own (a crewed Vehicle, an
/// animated land, a one-shot "lands become creatures" whose spell is gone,
/// report 01a27b3afa14's Vraska): no notice, and every label stays, however
/// many alike there are.
#[test]
fn without_a_source_every_change_stays_the_card_s_own() {
    let c = TypeSet::CREATURE;
    let many = ViewBuilder::new(2)
        .with_battlefield(
            0,
            (2..6)
                .map(|slot| plus(card(slot, "Forest"), c))
                .collect::<Vec<_>>(),
        )
        .build();
    let changes = TypeChanges::of(&many);
    assert!(changes.shared.is_empty());
    assert!((2..6).all(|slot| !changes.explained(id(slot))));
}

/// A source speaks only for what its own filter takes in: a crewed Vehicle
/// beside Living Lands gained its creature type from its crew, not from the
/// Forests' enchantment, and keeps its label while the Forests are marked.
#[test]
fn a_source_speaks_only_for_what_its_filter_takes_in() {
    let c = TypeSet::CREATURE;
    let view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![
                card(1, "Living Lands"),
                plus(card(2, "Forest"), c),
                plus(card(3, "Smuggler's Copter"), c),
            ],
        )
        .build();
    let changes = TypeChanges::of(&view);
    assert_eq!(changes.shared.len(), 1);
    assert_eq!(changes.shared[0].objects, vec![id(2)]);
    assert!(changes.explained(id(2)));
    assert!(!changes.explained(id(3)), "the Vehicle's change is its own");
}

/// A notice that found no place says nothing, so the permanents it spoke
/// for say their own lines again.
#[test]
fn an_unsaid_notice_gives_its_permanents_their_lines_back() {
    let mut changes = TypeChanges::of(&lattice_table(Vec::new()));
    assert!(changes.explained(id(2)));
    changes.unsay(0);
    assert!(!changes.explained(id(2)) && changes.mark(id(2)).is_none());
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
    // A filter this reading does not know answers nothing, and nothing it
    // takes in loses its label; one that asks for what the effect changed
    // answers no.
    let forest = plus(card(2, "Forest"), TypeSet::CREATURE);
    let lands = card(1, "Living Lands");
    assert_eq!(reaches(&Filter::Enchanted, &forest, &lands), None);
    assert_eq!(
        reaches(
            &Filter::And(&[Filter::Enchanted, Filter::LAND]),
            &forest,
            &lands
        ),
        None
    );
    assert_eq!(
        reaches(&Filter::LacksType(TypeSet::CREATURE), &forest, &lands),
        Some(false)
    );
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
