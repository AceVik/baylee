//! Public filter semantics and the contexts this preflight still cannot read.

use super::*;
use baylee_client_core::test_support::{target, target_snapshot};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId, TargetRef};
use baylee_view::LogZone;

static FLYING: Filter = Filter::HasKeyword(KeywordSet::FLYING);
static CREATURE_WITH_FLYING: Filter = Filter::And(&[Filter::CREATURE, FLYING]);
static CREATURE_WITHOUT_FLYING: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&FLYING)]);
static TARGETS_MINE: Filter = Filter::TargetsPermanentYouControl;
static TARGETS_MY_LAND: Filter = Filter::TargetsYouControl(&Filter::LAND);
static TARGETS_CREATURE: Filter = Filter::TargetsPermanent(&Filter::CREATURE);
static TARGETS_ME: Filter = Filter::TargetsPlayer(baylee_cards_dsl::PlayerRel::You);
static TARGETS_SOMEONE: Filter = Filter::TargetsPlayer(baylee_cards_dsl::PlayerRel::EachPlayer);
static ABILITY: Filter = Filter::AbilityFrom(&Filter::Any);
static FROM_ARTIFACT: Filter = Filter::AbilityFrom(&Filter::ARTIFACT);
static ACTIVATED_FROM_ARTIFACT: Filter = Filter::ActivatedAbilityFrom(&Filter::ARTIFACT);
static BY_POWER: Filter = Filter::PowerAtMostAmount(&baylee_cards_dsl::Amount::X);

#[test]
fn source_damage_history_stays_unknown_even_with_marked_damage() {
    for damage in [0, 3] {
        let mut object = printed(1, 0, "Damage history fixture", 1);
        object.damage = damage;
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![object.clone()])
            .build();
        for filter in [
            &Filter::DealtDamageToSourceThisTurn,
            &Filter::DealtDamageBySourceThisTurn,
            &Filter::DealtDamageToPlayerThisTurn(baylee_cards_dsl::effect::PlayerRel::You),
        ] {
            assert_eq!(matches(&view, &object, filter), None);
            assert_eq!(matches(&view, &object, &Filter::Not(filter)), None);
            assert_eq!(legal_targets(&view, &TargetSpec::Object(filter)), None);
        }
    }
}

#[test]
fn a_prepared_creature_shows_its_spell_and_an_attack_is_asked_of_the_engine() {
    let plain = printed(1, 0, "Prepared fixture", 1);
    let mut prepared = plain.clone();
    prepared.prepared_spell = Some(baylee_view::RulesFace {
        card: baylee_core::ids::CardIndex::new(1),
        face: 1,
    });
    for (object, expected) in [(plain, false), (prepared, true)] {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![object.clone()])
            .build();
        assert_eq!(matches(&view, &object, &Filter::Prepared), Some(expected));
        for filter in [
            &Filter::AttackingDefender(baylee_cards_dsl::DefenderIs::Monarch),
            &Filter::NthMatchingSpellThisTurn(4, &Filter::NONCREATURE),
        ] {
            assert_eq!(matches(&view, &object, filter), None);
        }
    }
}

fn spell(targets: Vec<TargetRef>) -> PublicObject {
    let mut spell = printed(3, 1, "Stack fixture", 3);
    spell.types = TypeSet::INSTANT;
    spell.stack_item = Some(StackItem::Spell);
    spell.targets = targets;
    spell
}

#[test]
fn targets_my_land_reads_the_current_public_permanent() {
    let mut my_land = printed(1, 0, "My land", 1);
    my_land.types = TypeSet::LAND;
    let my_creature = printed(2, 0, "My creature", 2);
    let mut their_land = printed(4, 1, "Their land", 4);
    their_land.types = TypeSet::LAND;
    for (targeted, expected) in [
        (my_land.id, Some(true)),
        (my_creature.id, Some(false)),
        (their_land.id, Some(false)),
    ] {
        let object = spell(vec![target(targeted)]);
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![my_land.clone(), my_creature.clone()])
            .with_battlefield(1, vec![their_land.clone()])
            .with_stack(vec![object.clone()])
            .build();
        assert_eq!(matches(&view, &object, &TARGETS_MY_LAND), expected);
    }
}

#[test]
fn keywords_read_the_projection_and_match_any_requested_bit() {
    let requested = KeywordSet::FLYING.union(KeywordSet::HASTE);
    let mut object = printed(1, 0, "Keyword fixture", 1);
    let identity = object.card;
    for keywords in [
        KeywordSet::EMPTY,
        KeywordSet::FLYING,
        KeywordSet::HASTE,
        requested,
        KeywordSet::UNCOUNTERABLE,
    ] {
        object.keywords = keywords.bits();
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![object.clone()])
            .build();
        for wanted in [KeywordSet::EMPTY, KeywordSet::FLYING, requested] {
            let filter = Filter::HasKeyword(wanted);
            let expected = keywords.contains(wanted);
            assert_eq!(matches(&view, &object, &filter), Some(expected));
        }
        assert_eq!(
            matches(&view, &object, &Filter::Not(&FLYING)),
            Some(!keywords.contains(KeywordSet::FLYING))
        );
        assert_eq!(
            object.card, identity,
            "grants/removal do not change the card"
        );
    }
}

#[test]
fn keyword_filters_count_creatures_and_preserve_negation() {
    let mut flying = printed(1, 0, "Flying fixture", 1);
    flying.keywords = KeywordSet::FLYING.bits();
    let grounded = printed(2, 1, "Grounded fixture", 2);
    let mut land = printed(4, 1, "Land fixture", 4);
    land.types = TypeSet::LAND;
    land.keywords = KeywordSet::FLYING.bits();
    for objects in [
        vec![],
        vec![grounded.clone()],
        vec![flying.clone()],
        vec![flying, grounded, land],
    ] {
        let flying_count = objects
            .iter()
            .filter(|o| o.types.intersects(TypeSet::CREATURE) && o.keywords != 0)
            .count();
        let grounded_count = objects
            .iter()
            .filter(|o| o.types.intersects(TypeSet::CREATURE) && o.keywords == 0)
            .count();
        let view = ViewBuilder::new(2).with_battlefield(0, objects).build();
        assert_eq!(
            legal_targets(&view, &TargetSpec::Object(&CREATURE_WITH_FLYING)),
            Some(flying_count)
        );
        assert_eq!(
            legal_targets(&view, &TargetSpec::Object(&CREATURE_WITHOUT_FLYING)),
            Some(grounded_count)
        );
    }
}

#[test]
fn keyword_bits_do_not_bypass_the_hidden_object_guard() {
    for keywords in [0, KeywordSet::FLYING.bits()] {
        let mut hidden = printed(1, 0, "Hidden fixture", 1);
        hidden.card = None;
        hidden.rules = None;
        hidden.token = None;
        hidden.keywords = keywords;
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![hidden.clone()])
            .build();
        assert_eq!(matches(&view, &hidden, &FLYING), None);
        assert_eq!(matches(&view, &hidden, &Filter::Not(&FLYING)), None);
        assert_eq!(
            legal_targets(&view, &TargetSpec::Object(&CREATURE_WITH_FLYING)),
            None
        );
    }
    let mut token = printed(1, 0, "Token fixture", 1);
    token.card = None;
    token.rules = None;
    token.token = Some(0);
    token.keywords = KeywordSet::FLYING.bits();
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![token.clone()])
        .build();
    assert_eq!(matches(&view, &token, &FLYING), Some(true));
}

#[test]
fn rider_derived_uncounterability_is_not_a_proven_keyword_characteristic() {
    static UNCOUNTERABLE: Filter = Filter::HasKeyword(KeywordSet::UNCOUNTERABLE);
    let mut object = spell(vec![]);
    object.keywords = KeywordSet::UNCOUNTERABLE.bits();
    let view = ViewBuilder::new(2).with_stack(vec![object.clone()]).build();
    assert_eq!(matches(&view, &object, &UNCOUNTERABLE), None);
    assert_eq!(matches(&view, &object, &Filter::Not(&UNCOUNTERABLE)), None);
    assert_eq!(matches(&view, &object, &FLYING), Some(false));
    object.keywords |= KeywordSet::FLYING.bits();
    assert_eq!(matches(&view, &object, &FLYING), Some(true));
    assert_eq!(
        matches(
            &view,
            &object,
            &Filter::HasKeyword(KeywordSet::FLYING.union(KeywordSet::UNCOUNTERABLE))
        ),
        Some(true),
        "a genuine projected keyword can establish the any-bit match"
    );
    object.stack_item = None;
    assert_eq!(matches(&view, &object, &UNCOUNTERABLE), Some(true));
}

#[test]
fn targets_mine_checks_objects_not_players_owners_or_the_stack_controller() {
    let mine = printed(1, 0, "My fixture", 1);
    let mut theirs = printed(2, 1, "Their fixture", 2);
    theirs.owner = PlayerId::new(0);
    let missing = target(ObjectId::new(99, 0));
    for (targets, expected) in [
        (vec![], Some(false)),
        (vec![TargetRef::Player(PlayerId::new(0))], Some(false)),
        (vec![target(theirs.id)], Some(false)),
        (vec![target(mine.id)], Some(true)),
        (vec![target(theirs.id), target(mine.id)], Some(true)),
        (vec![missing], None),
        (vec![missing, target(mine.id)], Some(true)),
    ] {
        let object = spell(targets);
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![mine.clone()])
            .with_battlefield(1, vec![theirs.clone()])
            .with_stack(vec![object.clone()])
            .build();
        // ViewBuilder normalizes ownership; restore this control-change case.
        view.battlefield
            .iter_mut()
            .find(|o| o.id == theirs.id)
            .unwrap()
            .owner = view.seat;
        assert_eq!(matches(&view, &object, &TARGETS_MINE), expected);
        assert_eq!(
            matches(&view, &object, &Filter::Not(&TARGETS_MINE)),
            expected.map(|b| !b)
        );
        assert_eq!(
            legal_targets(&view, &TargetSpec::Spell(&TARGETS_MINE)),
            expected.map(usize::from)
        );
    }
}

#[test]
fn targets_mine_uses_current_control_at_any_table_size() {
    for seats in [2, 4] {
        for controller in 0..seats {
            let permanent = printed(1, controller, "Control fixture", 1);
            let object = spell(vec![target(permanent.id)]);
            let view = ViewBuilder::new(seats)
                .with_battlefield(controller, vec![permanent])
                .with_stack(vec![object.clone()])
                .build();
            assert_eq!(
                matches(&view, &object, &TARGETS_MINE),
                Some(controller == 0)
            );
        }
    }
}

#[test]
fn targets_mine_requires_a_current_battlefield_incarnation() {
    let permanent = printed(1, 0, "Version fixture", 1);
    let object = spell(vec![target(permanent.id)]);
    for (zone, current) in [
        (LogZone::Battlefield, true),
        (LogZone::Battlefield, false),
        (LogZone::Graveyard, true),
        (LogZone::Exile, true),
        (LogZone::Stack, true),
        (LogZone::Hand, true),
    ] {
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![permanent.clone()])
            .with_stack(vec![object.clone()])
            .build();
        let mut snapshot = target_snapshot(&permanent, zone);
        snapshot.is_current = current;
        view.target_objects = vec![snapshot];
        let expected = Some(current && zone == LogZone::Battlefield);
        assert_eq!(matches(&view, &object, &TARGETS_MINE), expected);
        assert_eq!(
            matches(&view, &object, &Filter::Not(&TARGETS_MINE)),
            expected.map(|b| !b)
        );
    }
}

#[test]
fn a_returned_permanent_cannot_replace_the_original_target() {
    let permanent = printed(1, 0, "Returned fixture", 1);
    let mut old = target_snapshot(&permanent, LogZone::Battlefield);
    old.is_current = false;
    let mut new = old.clone();
    new.source.version += 1;
    new.is_current = true;
    let object = spell(vec![TargetRef::Object(old.source)]);
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![permanent])
        .with_stack(vec![object.clone()])
        .build();
    view.target_objects = vec![new.clone(), old];
    assert_eq!(matches(&view, &object, &TARGETS_MINE), Some(false));
    view.target_objects = vec![new.clone()];
    assert_eq!(
        matches(&view, &object, &TARGETS_MINE),
        None,
        "a missing exact row is unknown, even when its handle is live"
    );
    assert_eq!(matches(&view, &object, &Filter::Not(&TARGETS_MINE)), None);
    let current = spell(vec![TargetRef::Object(new.source)]);
    assert_eq!(matches(&view, &current, &TARGETS_MINE), Some(true));
}

#[test]
fn hidden_target_descriptions_preserve_unknown_under_negation() {
    let permanent = printed(1, 0, "Hidden target fixture", 1);
    let object = spell(vec![target(permanent.id)]);
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![permanent.clone()])
        .with_stack(vec![object.clone()])
        .build();
    let mut snapshot = target_snapshot(&permanent, LogZone::Battlefield);
    snapshot.card = None;
    snapshot.rules = None;
    snapshot.token = None;
    view.target_objects = vec![snapshot];
    assert_eq!(matches(&view, &object, &TARGETS_MINE), None);
    assert_eq!(matches(&view, &object, &Filter::Not(&TARGETS_MINE)), None);
    view.target_objects[0].token = Some(0);
    assert_eq!(matches(&view, &object, &TARGETS_MINE), Some(true));
    let mut hidden_candidate = object;
    hidden_candidate.card = None;
    hidden_candidate.rules = None;
    hidden_candidate.token = None;
    assert_eq!(matches(&view, &hidden_candidate, &TARGETS_MINE), None);
}

/// [`matches`] is asked about costs and sources, which announce no X, and
/// says nothing; the target count asks for some X (CR 601.2b), and any mana
/// value is one, a negated one included, as the engine offers it.
#[test]
fn an_unannounced_x_is_unknown_to_a_cost_and_open_to_a_target() {
    for mana_value in [0, 1, 5, u32::MAX] {
        let mut object = printed(1, 0, "X fixture", 1);
        object.mana_value = mana_value;
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![object.clone()])
            .build();
        assert_eq!(matches(&view, &object, &Filter::CmcExactlyX), None);
        assert_eq!(
            matches(&view, &object, &Filter::Not(&Filter::CmcExactlyX)),
            None
        );
        for filter in [
            &Filter::CmcExactlyX,
            &Filter::CmcAtMostX,
            &Filter::TwiceCmcExactlyX,
            &Filter::Not(&Filter::CmcExactlyX),
        ] {
            assert_eq!(
                legal_targets(&view, &TargetSpec::Object(filter)),
                Some(1),
                "{filter:?}"
            );
            assert!(unreadable_leaf(&view, &object, filter).is_none());
        }
        // The engine asks an amount only whether there is a power at all.
        assert_eq!(matches(&view, &object, &BY_POWER), None);
        assert_eq!(
            legal_targets(&view, &TargetSpec::Object(&BY_POWER)),
            Some(1)
        );
    }
}

/// The number once it stands on the dial: each X leaf compares, and the
/// reader of an amount puts the same number in its place.
#[test]
fn a_dialled_x_is_compared_as_the_engine_compares_it() {
    let mut object = printed(1, 0, "X fixture", 1);
    object.mana_value = 3;
    object.power = Some(2);
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![object.clone()])
        .build();
    let at = |filter: &Filter| -> Vec<u32> {
        (0..=8)
            .filter(|x| matches_at(&view, &object, filter, Walk::at(*x)) == Some(true))
            .collect()
    };
    assert_eq!(at(&Filter::CmcExactlyX), [3]);
    assert_eq!(at(&Filter::CmcAtMostX), [3, 4, 5, 6, 7, 8]);
    assert_eq!(at(&Filter::TwiceCmcExactlyX), [6]);
    assert_eq!(at(&BY_POWER), [2, 3, 4, 5, 6, 7, 8]);
}

/// An alternative that holds is enough, whatever cannot be read beside it:
/// with the unread one first the whole filter said nothing, and a legal
/// target stayed dark. Only where none holds does the unread one decide.
#[test]
fn a_readable_alternative_that_holds_is_enough() {
    static EITHER_WAY: [Filter; 2] = [
        Filter::Or(&[Filter::DealtDamageThisTurn, Filter::CREATURE]),
        Filter::Or(&[Filter::CREATURE, Filter::DealtDamageThisTurn]),
    ];
    static GIFT: Filter = Filter::ByGift {
        ordinary: &Filter::DealtDamageThisTurn,
        promised: &Filter::CREATURE,
    };
    let mut creature = printed(1, 1, "Alternative fixture", 1);
    creature.types = TypeSet::CREATURE;
    let mut land = printed(2, 1, "Alternative fixture", 1);
    land.types = TypeSet::LAND;
    let view = ViewBuilder::new(2)
        .with_battlefield(1, vec![creature.clone(), land.clone()])
        .build();
    for filter in EITHER_WAY.iter().chain([&GIFT]) {
        assert_eq!(matches(&view, &creature, filter), Some(true), "{filter:?}");
        assert_eq!(matches(&view, &land, filter), None, "{filter:?}");
        let refused = Filter::Not(match filter {
            Filter::Or(_) => &EITHER_WAY[0],
            _ => &GIFT,
        });
        assert_eq!(matches(&view, &creature, &refused), Some(false));
    }
    let known = Filter::Or(&[Filter::CREATURE, Filter::ARTIFACT]);
    assert_eq!(matches(&view, &land, &known), Some(false));
}

/// "An opponent's graveyard" is no teammate's (CR 102.3), and the view names
/// no teams: the caller who has them says so. The proof that a spell has no
/// target is made without them and counts the teammate's card, which only
/// offers a spell too many.
#[test]
fn a_teammates_graveyard_is_no_opponents() {
    let card = |slot, owner| {
        let mut o = printed(slot, owner, "Graveyard fixture", 1);
        o.types = TypeSet::CREATURE;
        o.mana_value = 2;
        o
    };
    let view = ViewBuilder::new(4)
        .with_graveyard(0, vec![card(40, 0)])
        .with_graveyard(1, vec![card(41, 1)])
        .with_graveyard(2, vec![card(42, 2)])
        .with_graveyard(3, vec![card(43, 3)])
        .build();
    // Seats 0 and 2 against 1 and 3.
    let teams = |a: PlayerId, b: PlayerId| a.get() % 2 == b.get() % 2;
    for rel in [PlayerRel::Opponent, PlayerRel::EachOpponent] {
        let spec = TargetSpec::CardInGraveyard(&Filter::CmcExactlyX, rel);
        let lit = |friends: &dyn Fn(PlayerId, PlayerId) -> bool| -> Vec<u32> {
            targets_at_x(&view, &spec, ObjectId::new(90, 0), 2, friends)
                .into_iter()
                .map(ObjectId::slot)
                .collect()
        };
        assert_eq!(lit(&teams), [41, 43], "{rel:?}");
        assert_eq!(lit(&|_, _| false), [41, 42, 43], "{rel:?}");
        assert_eq!(legal_targets(&view, &spec), Some(3), "{rel:?}");
    }
    let spec = TargetSpec::ObjectOfEachOpponent(&Filter::CmcExactlyX);
    let felt = ViewBuilder::new(4)
        .with_battlefield(1, vec![card(51, 1)])
        .with_battlefield(2, vec![card(52, 2)])
        .build();
    let lit = targets_at_x(&felt, &spec, ObjectId::new(90, 0), 2, &teams);
    assert_eq!(lit, [ObjectId::new(51, 0)]);
}

#[test]
fn ability_origin_stays_unknown_without_authoritative_kind_and_source_version() {
    let mut source = printed(1, 0, "Ability source fixture", 1);
    source.types = TypeSet::ARTIFACT;
    let mut object = spell(vec![]);
    object.stack_item = Some(StackItem::Ability {
        source: source.id,
        ability: None,
        rules: None,
        token: None,
        text: None,
    });
    for live_source in [true, false] {
        let mut view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                if live_source {
                    vec![source.clone()]
                } else {
                    vec![]
                },
            )
            .with_stack(vec![object.clone()])
            .build();
        // Even a source-choice LKI row is not an activated/triggered tag.
        let mut lki = target_snapshot(&source, LogZone::Battlefield);
        lki.source = DamageSourceRef {
            object: source.id,
            version: 1,
        };
        lki.is_current = live_source;
        lki.referenced_by = vec![object.id];
        view.damage_sources = vec![lki];
        assert_eq!(matches(&view, &object, &ACTIVATED_FROM_ARTIFACT), None);
        assert_eq!(
            matches(&view, &object, &Filter::Not(&ACTIVATED_FROM_ARTIFACT)),
            None
        );
        assert_eq!(
            legal_targets(&view, &TargetSpec::AbilityOnStack(&ACTIVATED_FROM_ARTIFACT)),
            None
        );
        assert!(matches!(
            unreadable_leaf(&view, &object, &ACTIVATED_FROM_ARTIFACT),
            Some(Filter::ActivatedAbilityFrom(_))
        ));
    }
}

#[test]
fn in_zone_reads_public_zones_and_leaves_hidden_zones_unknown() {
    let mut artifact = printed(1, 1, "Sol Ring", 2);
    artifact.types = TypeSet::ARTIFACT;
    let artifact_only = ViewBuilder::new(2)
        .with_battlefield(1, vec![artifact])
        .build();
    assert!(provably_targetless(
        &artifact_only,
        in_hand("Unsubstantiate")
    ));

    let with_creature = ViewBuilder::new(2)
        .with_battlefield(1, vec![printed(2, 1, "Grizzly Bears", 2)])
        .build();
    assert!(!provably_targetless(
        &with_creature,
        in_hand("Unsubstantiate")
    ));

    let with_stack_spell = ViewBuilder::new(2).with_stack(vec![spell(vec![])]).build();
    assert!(!provably_targetless(
        &with_stack_spell,
        in_hand("Unsubstantiate")
    ));
    let exiled = printed(4, 1, "Exiled card", 4);
    assert_eq!(
        matches(
            &with_stack_spell,
            &exiled,
            &Filter::InZone(baylee_cards_dsl::ZoneRef::Exile)
        ),
        None
    );
}

#[test]
fn enchanted_and_equipped_read_non_phased_battlefield_attachments() {
    use baylee_core::generated::subtypes::{artifact::EQUIPMENT, enchantment::AURA};
    use baylee_core::types::SubtypeSet;
    use baylee_view::ObjectStatus;

    let bear = printed(1, 0, "Grizzly Bears", 2);
    let mut aura = printed(2, 1, "Unholy Strength", 1);
    aura.types = TypeSet::ENCHANTMENT;
    aura.subtypes = SubtypeSet::from_slice(&[AURA]);
    aura.attached_to = Some(bear.id);

    let mut equip = printed(3, 0, "Short Sword", 1);
    equip.types = TypeSet::ARTIFACT;
    equip.subtypes = SubtypeSet::from_slice(&[EQUIPMENT]);
    equip.attached_to = Some(bear.id);

    // Unenchanted creature: targetless for Cut the Earthly Bond, legal for Brainspoil.
    let plain = ViewBuilder::new(2)
        .with_battlefield(0, vec![bear.clone()])
        .build();
    assert_eq!(matches(&plain, &bear, &Filter::Enchanted), Some(false));
    assert_eq!(matches(&plain, &bear, &Filter::Equipped), Some(false));
    assert!(provably_targetless(&plain, in_hand("Cut the Earthly Bond")));
    assert!(!provably_targetless(&plain, in_hand("Brainspoil")));

    // Equipped only is not enchanted.
    let equipped_only = ViewBuilder::new(2)
        .with_battlefield(0, vec![bear.clone(), equip.clone()])
        .build();
    assert_eq!(
        matches(&equipped_only, &bear, &Filter::Equipped),
        Some(true)
    );
    assert_eq!(
        matches(&equipped_only, &bear, &Filter::Enchanted),
        Some(false)
    );
    assert!(provably_targetless(
        &equipped_only,
        in_hand("Cut the Earthly Bond")
    ));

    // Attached Aura (even from opponent) satisfies Enchanted and flips both spells.
    let enchanted = ViewBuilder::new(2)
        .with_battlefield(0, vec![bear.clone()])
        .with_battlefield(1, vec![aura.clone()])
        .build();
    assert_eq!(matches(&enchanted, &bear, &Filter::Enchanted), Some(true));
    assert!(!provably_targetless(
        &enchanted,
        in_hand("Cut the Earthly Bond")
    ));
    assert!(provably_targetless(&enchanted, in_hand("Brainspoil")));

    // Phased-out Aura does not count as enchanting the permanent.
    let mut phased_aura = aura;
    phased_aura.status = ObjectStatus::PHASED_OUT;
    let phased = ViewBuilder::new(2)
        .with_battlefield(0, vec![bear.clone()])
        .with_battlefield(1, vec![phased_aura])
        .build();
    assert_eq!(matches(&phased, &bear, &Filter::Enchanted), Some(false));
    assert!(provably_targetless(
        &phased,
        in_hand("Cut the Earthly Bond")
    ));
}

#[test]
fn has_any_counter_reads_wire_counters() {
    use baylee_view::{CounterEntry, CounterKind};

    let mut plain = printed(1, 0, "Bear", 2);
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![plain.clone()])
        .build();
    assert_eq!(matches(&view, &plain, &Filter::HasAnyCounter), Some(false));

    plain.counters.push(CounterEntry {
        kind: CounterKind::PLUS_ONE,
        count: 1,
    });
    assert_eq!(matches(&view, &plain, &Filter::HasAnyCounter), Some(true));
}

#[test]
fn dynamic_amount_filters_read_life_total_and_public_zone_counts() {
    use baylee_core::generated::subtypes::land::PLAINS;
    use baylee_core::types::SubtypeSet;

    // Blazing Hope: creature power >= your life total (ViewBuilder defaults to 40).
    let mut small = printed(1, 1, "Hill Giant", 4);
    small.power = Some(3);
    let mut big = printed(2, 1, "Colossus", 6);
    big.power = Some(40);

    let no_big = ViewBuilder::new(2)
        .with_battlefield(1, vec![small.clone()])
        .build();
    assert!(provably_targetless(&no_big, in_hand("Blazing Hope")));

    let with_big = ViewBuilder::new(2).with_battlefield(1, vec![big]).build();
    assert!(!provably_targetless(&with_big, in_hand("Blazing Hope")));

    // Lay Down Arms: creature MV <= Plains you control.
    let mut one_drop = printed(3, 1, "Llanowar Elves", 1);
    one_drop.mana_value = 1;
    let mut plains = printed(4, 0, "Plains", 0);
    plains.types = TypeSet::LAND;
    plains.subtypes = SubtypeSet::from_slice(&[PLAINS]);

    let zero_plains = ViewBuilder::new(2)
        .with_battlefield(1, vec![one_drop.clone()])
        .build();
    assert!(provably_targetless(&zero_plains, in_hand("Lay Down Arms")));

    let one_plains = ViewBuilder::new(2)
        .with_battlefield(0, vec![plains])
        .with_battlefield(1, vec![one_drop])
        .build();
    assert!(!provably_targetless(&one_plains, in_hand("Lay Down Arms")));

    // Squirming Emergence: nonland permanent card in your GY with MV <= permanent cards in your GY.
    let mut two_drop = printed(5, 0, "Grizzly Bears", 2);
    two_drop.mana_value = 2;
    let one_perm_in_gy = ViewBuilder::new(2)
        .with_graveyard(0, vec![two_drop.clone()])
        .build();
    assert!(provably_targetless(
        &one_perm_in_gy,
        in_hand("Squirming Emergence")
    ));

    let extra_land = {
        let mut l = printed(6, 0, "Forest", 0);
        l.types = TypeSet::LAND;
        l
    };
    let two_perms_in_gy = ViewBuilder::new(2)
        .with_graveyard(0, vec![two_drop, extra_land])
        .build();
    assert!(!provably_targetless(
        &two_perms_in_gy,
        in_hand("Squirming Emergence")
    ));
}

#[test]
fn owned_by_and_combat_defending_filters_read_public_view() {
    use baylee_core::ids::{Defender, PlayerId};
    use baylee_view::AttackerView;

    let mut stolen = printed(1, 0, "Savannah Lions", 1);
    stolen.controller = PlayerId::new(1);
    stolen.owner = PlayerId::new(0);

    let mut op_own = printed(2, 1, "Grizzly Bears", 2);
    op_own.controller = PlayerId::new(0);
    op_own.owner = PlayerId::new(1);

    let mut my_pw = printed(3, 0, "Jace Beleren", 3);
    my_pw.types = TypeSet::PLANESWALKER;

    let mut op_pw = printed(4, 1, "Chandra Nalaar", 5);
    op_pw.types = TypeSet::PLANESWALKER;

    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![op_own.clone(), my_pw.clone()])
        .with_battlefield(1, vec![stolen.clone(), op_pw.clone()])
        .build();

    assert_eq!(
        matches(
            &view,
            &stolen,
            &Filter::OwnedBy(baylee_cards_dsl::PlayerRel::You)
        ),
        Some(true)
    );
    assert_eq!(
        matches(
            &view,
            &op_own,
            &Filter::OwnedBy(baylee_cards_dsl::PlayerRel::You)
        ),
        Some(false)
    );
    assert_eq!(
        matches(
            &view,
            &op_own,
            &Filter::OwnedBy(baylee_cards_dsl::PlayerRel::Opponent)
        ),
        Some(true)
    );

    view.combat.attackers = vec![
        AttackerView {
            creature: stolen.id,
            defending: Defender::Planeswalker(my_pw.id),
            blocked: false,
        },
        AttackerView {
            creature: op_own.id,
            defending: Defender::Planeswalker(op_pw.id),
            blocked: false,
        },
    ];
    assert_eq!(
        matches(&view, &stolen, &Filter::AttackingYouOrYourPlaneswalker),
        Some(true)
    );
    assert_eq!(
        matches(&view, &stolen, &Filter::DefendingPlayerIsYou),
        Some(true)
    );
    assert_eq!(
        matches(&view, &op_own, &Filter::AttackingYouOrYourPlaneswalker),
        Some(false)
    );
    assert_eq!(
        matches(&view, &op_own, &Filter::DefendingPlayerIsYou),
        Some(false)
    );
}

#[test]
fn greatest_power_among_reads_battlefield_and_refuses_hidden_or_off_battlefield() {
    use baylee_cards_dsl::Amount;
    use baylee_view::ObjectStatus;

    static GY_FILTER: Filter = Filter::PowerEqualsAmount(&Amount::GreatestPowerAmong(
        &Filter::InZone(baylee_cards_dsl::ZoneRef::Graveyard),
    ));
    static FILTER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::PowerEqualsAmount(&Amount::GreatestPowerAmong(&Filter::CREATURE)),
    ]);

    let mut small = printed(1, 0, "Savannah Lions", 1);
    small.power = Some(2);
    let mut big = printed(2, 1, "Craw Wurm", 2);
    big.power = Some(6);
    let mut phased = printed(3, 1, "Phased Giant", 3);
    phased.power = Some(10);
    phased.status = ObjectStatus::PHASED_OUT;

    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![small.clone()])
        .with_battlefield(1, vec![big.clone(), phased.clone()])
        .build();

    assert_eq!(matches(&view, &small, &FILTER), Some(false));
    assert_eq!(matches(&view, &big, &FILTER), Some(true));

    // A face-down permanent on the battlefield hides its identity, so greatest
    // power cannot be settled from the view alone.
    let mut face_down = printed(4, 1, "", 0);
    face_down.card = None;
    face_down.token = None;
    face_down.power = Some(2);
    face_down.toughness = Some(2);
    face_down.status = ObjectStatus::FACE_DOWN;
    let hidden_view = ViewBuilder::new(2)
        .with_battlefield(0, vec![small.clone()])
        .with_battlefield(1, vec![big.clone(), face_down])
        .build();
    assert_eq!(matches(&hidden_view, &big, &FILTER), None);

    // Off-battlefield zone filters stay refused even when the battlefield is empty.
    let empty_view = ViewBuilder::new(2)
        .with_battlefield(0, vec![small.clone()])
        .build();
    assert_eq!(matches(&empty_view, &small, &GY_FILTER), None);
}

/// Below zero the answer turns on the rules revision of the game, which the
/// view does not name (before 6 nobody had the greatest power), so the client
/// leaves it to the engine and withholds no cast.
#[test]
fn a_greatest_power_below_zero_is_left_to_the_engine() {
    use baylee_cards_dsl::Amount;

    static FILTER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::PowerEqualsAmount(&Amount::GreatestPowerAmong(&Filter::CREATURE)),
    ]);
    let mut husk = printed(1, 1, "Husk", 1);
    husk.power = Some(-1);
    let mut bear = printed(2, 0, "Bear", 2);
    bear.power = Some(2);
    let alone = ViewBuilder::new(2)
        .with_battlefield(1, vec![husk.clone()])
        .build();
    assert_eq!(matches(&alone, &husk, &FILTER), None);
    assert_eq!(legal_targets(&alone, &TargetSpec::Object(&FILTER)), None);
    let with_bear = ViewBuilder::new(2)
        .with_battlefield(0, vec![bear.clone()])
        .with_battlefield(1, vec![husk.clone()])
        .build();
    assert_eq!(matches(&with_bear, &husk, &FILTER), Some(false));
    assert_eq!(matches(&with_bear, &bear, &FILTER), Some(true));
}

/// What the view says is answered, what only the engine keeps is unknown:
/// a goaded, renowned or transformed permanent carries no mark there.
#[test]
fn parity_and_suspension_are_read_and_unmarked_states_stay_unknown() {
    let mut even = printed(1, 0, "Even", 1);
    even.mana_value = 2;
    let mut odd = printed(2, 0, "Odd", 2);
    odd.mana_value = 3;
    odd.suspended = true;
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![even.clone(), odd.clone()])
        .build();
    assert_eq!(
        matches(&view, &even, &Filter::ManaValueParity { odd: false }),
        Some(true)
    );
    assert_eq!(
        matches(&view, &odd, &Filter::ManaValueParity { odd: false }),
        Some(false)
    );
    assert_eq!(matches(&view, &even, &Filter::Suspended), Some(false));
    assert_eq!(matches(&view, &odd, &Filter::Suspended), Some(true));
    for filter in [
        &Filter::Goaded,
        &Filter::Renowned,
        &Filter::Transformed,
        &Filter::Not(&Filter::Goaded),
    ] {
        assert_eq!(matches(&view, &even, filter), None, "{filter:?}");
    }
}

#[test]
fn a_toughness_bound_counts_what_the_board_shows() {
    use baylee_cards_dsl::{Amount, ZoneSel};

    static LANDS: Amount = Amount::CountOf {
        filter: &Filter::YOUR_LAND,
        zone: ZoneSel::Battlefield,
    };
    static AT_MOST: Filter = Filter::ToughnessAtMostAmount(&LANDS);
    static LESS: Filter = Filter::Not(&Filter::ToughnessAtLeastAmount(&LANDS));
    static OWN: Filter = Filter::ToughnessAtMostAmount(&Amount::SourceToughness);

    let land = |id| {
        let mut land = printed(id, 0, "Land", 1);
        land.types = TypeSet::LAND;
        land.power = None;
        land.toughness = None;
        land
    };
    let mut even = printed(3, 1, "Even", 2);
    even.toughness = Some(2);
    let mut high = printed(4, 1, "High", 3);
    high.toughness = Some(3);
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![land(1), land(2)])
        .with_battlefield(1, vec![even.clone(), high.clone()])
        .build();
    assert_eq!(matches(&view, &even, &AT_MOST), Some(true));
    assert_eq!(matches(&view, &even, &LESS), Some(false));
    assert_eq!(matches(&view, &high, &AT_MOST), Some(false));
    assert_eq!(matches(&view, &land(1), &AT_MOST), Some(false));
    // Whose toughness that is, the filter alone does not say.
    assert_eq!(matches(&view, &even, &OWN), None);
}

#[test]
fn a_mana_value_is_measured_by_its_controllers_graveyard() {
    let body = |id, seat| {
        let mut body = printed(id, seat, "Grizzly Bears", id);
        body.mana_value = 2;
        body
    };
    let (mine, theirs) = (body(1, 0), body(2, 1));
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![mine.clone()])
        .with_battlefield(1, vec![theirs.clone()])
        .with_graveyard(0, vec![body(3, 0)])
        .with_graveyard(1, vec![body(4, 1), body(5, 1)])
        .build();
    let measured = &Filter::CmcAtMostControllersGraveyard;
    assert_eq!(matches(&view, &mine, measured), Some(false));
    assert_eq!(matches(&view, &theirs, measured), Some(true));
}

/// "Target spell that targets a creature", "… that targets you": whoever
/// controls the creature, and a permanent of another kind is none.
#[test]
fn a_spell_is_lit_for_what_it_targets() {
    let theirs = printed(1, 1, "Their creature", 1);
    let mut land = printed(2, 0, "My land", 2);
    land.types = TypeSet::LAND;
    for (aim, creature, me, someone) in [
        (target(theirs.id), true, false, false),
        (target(land.id), false, false, false),
        (TargetRef::Player(PlayerId::new(0)), false, true, true),
        (TargetRef::Player(PlayerId::new(1)), false, false, true),
    ] {
        let object = spell(vec![aim]);
        let view = ViewBuilder::new(3)
            .with_battlefield(0, vec![land.clone()])
            .with_battlefield(1, vec![theirs.clone()])
            .with_stack(vec![object.clone()])
            .build();
        for (filter, expected) in [
            (&TARGETS_CREATURE, creature),
            (&TARGETS_ME, me),
            (&TARGETS_SOMEONE, someone),
        ] {
            assert_eq!(
                matches(&view, &object, filter),
                Some(expected),
                "{filter:?}"
            );
            assert_eq!(
                legal_targets(&view, &TargetSpec::Spell(filter)),
                Some(usize::from(expected))
            );
        }
    }
    // A creature that has died is no creature it targets.
    let object = spell(vec![target(theirs.id)]);
    let mut view = ViewBuilder::new(2)
        .with_battlefield(1, vec![theirs.clone()])
        .with_stack(vec![object.clone()])
        .build();
    view.target_objects = vec![target_snapshot(&theirs, LogZone::Graveyard)];
    assert_eq!(matches(&view, &object, &TARGETS_CREATURE), Some(false));
}

/// An ability on the stack is told from a spell, so "target activated or
/// triggered ability, or legendary spell" offers no plain spell.
#[test]
fn an_ability_on_the_stack_is_told_from_a_spell() {
    let source = printed(1, 1, "Source", 1);
    let mut ability = printed(5, 1, "Ability", 1);
    ability.stack_item = Some(StackItem::Ability {
        source: source.id,
        ability: None,
        rules: None,
        token: None,
        text: None,
    });
    let plain = spell(Vec::new());
    let view = ViewBuilder::new(2)
        .with_battlefield(1, vec![source.clone()])
        .with_stack(vec![plain.clone(), ability.clone()])
        .build();
    for (object, any, from_an_artifact) in [
        (&ability, Some(true), None),
        (&plain, Some(false), Some(false)),
        (&source, Some(false), Some(false)),
    ] {
        assert_eq!(matches(&view, object, &ABILITY), any);
        assert_eq!(matches(&view, object, &FROM_ARTIFACT), from_an_artifact);
    }
}
