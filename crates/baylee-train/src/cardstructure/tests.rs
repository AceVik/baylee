use super::*;
use baylee_cards_dsl::Filter;
use baylee_core::types::TypeSet;

/// A face field younger than the frozen catalogs is one more child on the
/// faces that print it, behind the children every face has, and nothing at
/// all on the others: an older export drifts only on the cards that print it.
/// It is so wherever the DSL keeps the field, in `FaceDef` or in `RareFace`.
#[test]
fn a_later_face_field_is_a_child_only_where_it_is_printed() {
    use baylee_cards_dsl::{FaceDef, GiftKind, cost, face, mana};
    let mut f = Forest::new();
    let plain = FaceDef::DEFAULT.tree(&mut f);
    let plain = f.nodes[plain as usize].children.clone();
    for (field, face) in [
        ("buyback", face!(buyback = Some(cost!(TapSelf)))),
        ("multikicker", face!(multikicker = Some(mana!("{1}")))),
        ("madness", face!(madness = Some(cost!(TapSelf)))),
        ("squad", face!(squad = Some(cost!(TapSelf)))),
        ("offspring", face!(offspring = Some(cost!(TapSelf)))),
        ("plot", face!(plot = Some(mana!("{1}{R}")))),
        ("casualty", face!(casualty = Some(2))),
        ("impending", face!(impending = Some((3, mana!("{1}{W}"))))),
        ("gift", face!(gift = Some(GiftKind::Card))),
        ("warp", face!(warp = Some(cost!("{1}{U}")))),
        ("optional_cost", face!(optional_cost = Some(cost!("{2}")))),
        (
            "optional_cost_grants_flash",
            face!(optional_cost_grants_flash = true),
        ),
        ("mayhem", face!(mayhem = Some(mana!("{1}{B}")))),
        ("morph_parts", face!(morph_parts = cost!(TapSelf).parts)),
        ("flip", face!(flip = true)),
        ("omen", face!(omen = true)),
        ("meld_partner", face!(meld_partner = Some("Partner"))),
    ] {
        let id = face.tree(&mut f);
        let children = f.nodes[id as usize].children.clone();
        let (last, before) = children.split_last().expect("a face has children");
        assert_eq!(before, plain, "{field}");
        let tag = f.nodes[*last as usize].tag;
        assert_eq!(f.tags[tag as usize], format!("FaceDef.{field}"));
    }
}

/// Two later fields on one face stand in the order `FACE_LATER` has them, not
/// in the DSL's, where a field of `FaceDef` comes before one of `RareFace`.
#[test]
fn two_later_face_fields_stand_in_the_catalogs_order() {
    use baylee_cards_dsl::{face, mana};
    let mut f = Forest::new();
    let id = face!(flip = true, mayhem = Some(mana!("{1}{B}"))).tree(&mut f);
    let later = f.nodes[id as usize].children[41..].iter();
    let tags: Vec<&str> = later
        .map(|&child| f.tags[f.nodes[child as usize].tag as usize].as_str())
        .collect();
    assert_eq!(tags, ["FaceDef.mayhem", "FaceDef.flip"]);
}

/// A face that prints none of the later optional fields has the 41 children
/// every face had when B-refresh was exported (`v6w-newengine`, catalog
/// 2989…). A field written for every face changes every card in the pool:
/// `madness` did, on 7 November, and every export drifted on all 12,681
/// faces until `build.rs` wrote it only where a card prints it, as it now
/// writes every field `FACE_ALWAYS` does not name (`face_fields.rs`).
#[test]
fn a_plain_face_keeps_its_41_children() {
    let mut f = Forest::new();
    let plain = baylee_cards_dsl::FaceDef::DEFAULT.tree(&mut f);
    assert_eq!(f.nodes[plain as usize].children.len(), 41);
}

/// A target requirement whose count does not scale with kicking keeps the six
/// children every frozen catalog wrote; one that does appends the flag.
#[test]
fn a_plain_target_requirement_keeps_its_6_children() {
    use baylee_cards_dsl::{TargetReq, TargetSpec};
    let mut f = Forest::new();
    let plain = TargetReq::one(TargetSpec::AnyTarget);
    let kicked = TargetReq {
        count_is_times_kicked: true,
        ..plain
    };
    let (plain, kicked) = (plain.tree(&mut f), kicked.tree(&mut f));
    let children = |id: u32| f.nodes[id as usize].children.clone();
    assert_eq!(children(plain).len(), 6);
    assert_eq!(children(kicked)[..6], children(plain)[..]);
    let flag = *children(kicked).last().unwrap();
    let tag = f.nodes[flag as usize].tag;
    assert_eq!(f.tags[tag as usize], "TargetReq.count_is_times_kicked");
}

#[test]
fn negation_logic_order_and_large_constants_are_distinct() {
    let mut f = Forest::new();
    let yes = Filter::HasType(TypeSet::CREATURE).tree(&mut f);
    let no = Filter::Not(&Filter::HasType(TypeSet::CREATURE)).tree(&mut f);
    assert_ne!(yes, no);
    let a = Filter::And(&[
        Filter::HasType(TypeSet::CREATURE),
        Filter::HasType(TypeSet::ARTIFACT),
    ])
    .tree(&mut f);
    let o = Filter::Or(&[
        Filter::HasType(TypeSet::CREATURE),
        Filter::HasType(TypeSet::ARTIFACT),
    ])
    .tree(&mut f);
    assert_ne!(a, o);
    assert_ne!([12_u32, 13].tree(&mut f), [13_u32, 12].tree(&mut f));
    assert_ne!(u32::MAX.tree(&mut f), (u32::MAX - 1).tree(&mut f));
}

#[test]
fn known_summary_collisions_and_all_abilities_are_preserved() {
    let cards = ["Mana Leak", "Negate", "Remove Soul"]
        .map(|name| baylee_cards::all().find(|c| c.name() == name).unwrap());
    let f = catalog(&cards.iter().map(|c| c.index.get()).collect::<Vec<_>>()).unwrap();
    let roots = cards.map(|c| f.roots[&format!("c/{}/0", c.index.get())]);
    assert_ne!(roots[0], roots[1]);
    assert_ne!(roots[1], roots[2]);
    assert_ne!(roots[0], roots[2]);
    let mut f = Forest::new();
    let abilities = [cards[0].abilities_for_face(0)[0]; 12];
    let root = abilities.tree(&mut f);
    assert_eq!(f.nodes[root as usize].children.len(), 12);
    assert!(
        f.nodes
            .iter()
            .enumerate()
            .all(|(i, n)| n.children.iter().all(|&c| (c as usize) < i))
    );
}

#[test]
fn public_identity_is_explicit_and_unknown_selects_nothing() {
    use crate::features4::{Candidate4, EncodedState4};
    use refs::{candidate_refs, card_refs};
    assert!(card_refs(crate::carddsl::UNKNOWN_CARD, 0, 0).is_empty());
    assert_ne!(card_refs(0, 0, 0), card_refs(0, 1, 0));
    let state = EncodedState4::default();
    let mut candidate = Candidate4::default();
    assert!(candidate_refs(&candidate, &state).is_empty());
    candidate.card_id = 0;
    assert_eq!(candidate_refs(&candidate, &state), card_refs(0, 0, 0));
}

#[test]
fn room_active_list_indices_resolve_to_the_printed_door() {
    use crate::features4::{Candidate4, ENTITY_FEAT_WIDTH, EncodedState4};
    let def = baylee_cards::all()
        .find(|c| c.name() == "Walk-In Closet")
        .unwrap();
    let cid = def.index.get();
    let catalog = catalog(&[cid]).unwrap();
    let mut state = EncodedState4 {
        entity_feat: vec![vec![0.0; ENTITY_FEAT_WIDTH]],
        entity_card_ids: vec![cid],
        entity_face_ids: vec![0],
        entity_token_ids: vec![0],
        entity_rule_refs: vec![refs::card_refs(cid, 0, 0)],
        ..Default::default()
    };
    let mut candidate = Candidate4 {
        entity_idx: 0,
        ability_idx: 0,
        ..Default::default()
    };
    for (left, right, active_index, face, index) in [
        (true, false, 0, 0, 0),
        (false, true, 0, 1, 0),
        (true, true, 1, 1, 0),
    ] {
        state.entity_feat[0][39] = f32::from(left);
        state.entity_feat[0][40] = f32::from(right);
        candidate.ability_idx = active_index;
        let selected = refs::candidate_refs(&candidate, &state)
            .into_iter()
            .find(|r| r.role == 7)
            .unwrap();
        assert_eq!(selected.key, format!("a/{cid}/{face}/{index}"));
        assert!(catalog.roots.contains_key(&selected.key));
    }
    // CardDef's static slice is intentional. This tiny test fixture models a
    // future Room whose left door is blank, with rules only on its right.
    let faces = Box::leak(Box::new([
        baylee_cards_dsl::FaceDef {
            abilities: &[],
            ..def.faces[0]
        },
        baylee_cards_dsl::FaceDef { ..def.faces[1] },
    ]));
    let blank_left = baylee_cards_dsl::CardDef { faces, ..*def };
    assert!(!blank_left.abilities_for_face(0).is_empty());
    assert!(super::catalog::face_abilities(&blank_left, 0).is_empty());
    assert!(!super::catalog::face_abilities(&blank_left, 1).is_empty());
}

#[test]
fn changing_opponents_hidden_deal_cannot_change_actor_inputs() {
    use crate::{features4::encode_state4, housedeck::HouseDeck, selfplay::table_for};
    use baylee_core::{ids::PlayerId, preset::AIProfile};
    use baylee_gamehost::Session;
    let deck = HouseDeck::named("victory").unwrap();
    let original = table_for(99, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    let mut changed = original.clone();
    changed.seats[1].deck.reverse();
    let left = Session::new(&original).unwrap();
    let right = Session::new(&changed).unwrap();
    assert_ne!(left.snapshot_hash(), right.snapshot_hash());
    let a = left.observe_view(PlayerId::new(0));
    let b = right.observe_view(PlayerId::new(0));
    let a = encode_state4(&a, None, None, &[]);
    let b = encode_state4(&b, None, None, &[]);
    assert_eq!(
        serde_json::to_value(a).unwrap(),
        serde_json::to_value(b).unwrap()
    );
}

#[test]
fn copy_exceptions_resolve_their_definition_not_the_primary_face_index() {
    use crate::features4::{Candidate4, ENTITY_FEAT_WIDTH, EncodedState4};
    let effigy = baylee_cards::all()
        .find(|c| c.name() == "Machine God's Effigy")
        .unwrap();
    let cards = ["Goblin Striker", "Thrun, Breaker of Silence"]
        .map(|name| baylee_cards::all().find(|c| c.name() == name).unwrap());
    let mut forest = catalog(&[
        effigy.index.get(),
        cards[0].index.get(),
        cards[1].index.get(),
    ])
    .unwrap();
    let baylee_cards_dsl::AbilityDef::CopyOnEnter { mods, .. } = effigy.abilities[0] else {
        panic!("copy clause")
    };
    let baylee_cards_dsl::CopyMod::GrantAbility(blue) = mods[2] else {
        panic!("quoted blue ability")
    };
    let key = format!("a/{}/0/0/copy/2", effigy.index.get());
    let expected = blue.tree(&mut forest);
    assert_eq!(forest.roots[&key], expected);
    assert_ne!(
        forest.roots[&key],
        forest.roots[&format!("a/{}/0/0", effigy.index.get())]
    );
    for card in cards {
        let index = u32::try_from(card.abilities.len()).unwrap();
        let mut references = refs::card_refs(card.index.get(), 0, 0);
        references.push(refs::RuleRef {
            key: key.clone(),
            role: 6,
            slot: None,
            ability: Some(index),
        });
        let state = EncodedState4 {
            entity_feat: vec![vec![0.0; ENTITY_FEAT_WIDTH]],
            entity_card_ids: vec![card.index.get()],
            entity_face_ids: vec![0],
            entity_token_ids: vec![0],
            entity_rule_refs: vec![references],
            ..Default::default()
        };
        let candidate = Candidate4 {
            entity_idx: 0,
            ability_idx: i64::from(index),
            ..Default::default()
        };
        let selected = refs::candidate_refs(&candidate, &state)
            .into_iter()
            .find(|r| r.role == 7)
            .unwrap();
        assert_eq!(selected.key, key);
        assert!(forest.roots.contains_key(&selected.key));
        assert!(
            !forest
                .roots
                .contains_key(&format!("a/{}/0/{index}", card.index.get()))
        );
    }
}

/// Effect families are classes of DSL variant names: a counterspell is not a
/// +1/+1 counter, a drawn game is not a drawn card, and one variant may sit in
/// two families.
#[test]
fn effect_families_read_variant_names() {
    use super::labels::families;
    assert_eq!(families("CounterTargetSpell"), ["counter_spell"]);
    assert_eq!(families("AddCounter"), ["counters"]);
    assert_eq!(families("DrawGame"), ["turns_and_game"]);
    assert_eq!(families("DealDamage"), ["damage"]);
    assert_eq!(families("CreateTokenCopyOfTarget"), ["token", "copy"]);
    assert!(families("Sequence").is_empty());
}

/// Labels come from the definitions the catalog encodes, keyed by its face
/// roots, and reading a face's abilities adds no node to the catalog.
#[test]
fn labels_say_what_a_face_is_costs_and_does() {
    use super::labels::{FAMILIES, labels};
    use baylee_core::types::TypeSet;
    let names = ["Mana Drain", "Lightning Bolt", "Grizzly Bears"];
    let cards = names.map(|name| baylee_cards::all().find(|c| c.name() == name).unwrap());
    let ids = cards.map(|c| c.index.get());
    let mut forest = catalog(&ids).unwrap();
    let nodes = forest.nodes.len();
    let out = labels(&mut forest, &ids).unwrap();
    assert_eq!(forest.nodes.len(), nodes);
    assert_eq!(out.catalog_sha256, digest(&forest).unwrap());
    let face = |id: u32| {
        out.faces
            .iter()
            .find(|f| f.root == format!("c/{id}/0"))
            .unwrap()
    };
    let family = |name: &str| FAMILIES.iter().position(|f| *f == name).unwrap() as u16;
    let drain = face(ids[0]);
    assert_eq!((drain.mana_value, drain.cost.blue), (2, 2));
    assert_eq!(drain.types, TypeSet::INSTANT.bits());
    assert!(drain.families.contains(&family("counter_spell")));
    assert!(drain.families.contains(&family("mana")));
    let bolt = face(ids[1]);
    assert_eq!((bolt.mana_value, bolt.cost.red), (1, 1));
    assert!(bolt.families.contains(&family("damage")));
    let bears = face(ids[2]);
    assert_eq!((bears.power, bears.toughness), (Some(2), Some(2)));
    assert_eq!(bears.types, TypeSet::CREATURE.bits());
    assert!(bears.families.is_empty());
}

#[test]
fn ability_without_third_targets_keeps_frozen_child_count() {
    use baylee_cards_dsl::{TargetReq, TargetSpec, spell};
    let children = |f: &Forest, id: u32| f.nodes[id as usize].children.len();
    let mut f = Forest::new();
    let plain = spell!(&[]).tree(&mut f);
    let with_third = spell!(
        &[],
        third_targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    )
    .tree(&mut f);
    assert_eq!(children(&f, plain), 4);
    assert_eq!(children(&f, with_third), 5);
}
