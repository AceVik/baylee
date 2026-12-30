//! General animation changes and source-relative temporary static grants.

use super::*;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn contains(body: &CardBody, expected: &str) {
    let rendered = format!("{} {}", body.statics, body.abilities.join(" "));
    assert!(
        compact(&rendered).contains(&compact(expected)),
        "expected {expected:?}, got {rendered}"
    );
}

fn land_animation(changes: &str) -> String {
    format!(
        "Name:Carved Observatory\nTypes:Land\n\
         A:AB$ Animate | Cost$ 2 U | Defined$ Self | {changes}"
    )
}

#[test]
fn printed_type_change_replaces_only_the_named_set() {
    let change = |words| {
        read(&land_animation(&format!(
            "Types$ Goblin,Wizard | SpellDescription$ {words}"
        )))
    };
    contains(
        &change("It becomes a Goblin Wizard."),
        "Modifier::ReplaceCreatureTypes(subtypes::creature::GOBLIN)",
    );
    contains(
        &change("It becomes a Goblin Wizard in addition to its other types."),
        "Modifier::AddSubtype(subtypes::creature::GOBLIN)",
    );
    let aura = read(
        "Name:Deep Water\nTypes:Enchantment\nS:Mode$ Continuous | Affected$ Creature | AddType$ Creature & Wizard | RemoveCreatureTypes$ True | RemoveCardTypes$ True | Description$ Each creature is a blue Wizard.",
    );
    contains(
        &aura,
        "Modifier::ReplaceCreatureTypes(subtypes::creature::WIZARD)",
    );
    assert!(!aura.abilities.join(" ").contains("BecomeType"));
}

#[test]
fn a_card_type_replaces_other_types_but_retains_its_own_subtypes() {
    let enchantment = read(
        "Name:Still Life\nTypes:Enchantment\nS:Mode$ Continuous | Affected$ Artifact | AddType$ Enchantment | RemoveCardTypes$ True | Description$ Each artifact is an enchantment and loses all other card types.",
    );
    contains(
        &enchantment,
        "Modifier::BecomeOnly { types: TypeSet::ENCHANTMENT, subtypes: &[] }",
    );
    let creature = read(&land_animation(
        "Types$ Legendary,Creature,Wizard | RemoveCreatureTypes$ True | SpellDescription$ It becomes a legendary Wizard creature.",
    ));
    contains(
        &creature,
        "Modifier::BecomeTypes { types: TypeSet::CREATURE, subtypes: &[subtypes::creature::WIZARD] }",
    );
}

#[test]
fn still_a_land_keeps_types_but_does_not_keep_colours() {
    let green = read(&land_animation(
        "Types$ Creature | Colors$ Green | SpellDescription$ It becomes a green creature that's still a land.",
    ));
    contains(&green, "Modifier::SetColor(");
    contains(&green, "Modifier::AddType(");
}

fn source_grant(key: &str, cost: &str, extra: &str, rule: &str) -> String {
    format!(
        "Name:Ember Cartographer\nManaCost:2 G\nTypes:Creature Wizard\nPT:2/2\n\
         A:AB$ Animate | Cost$ {cost} | Defined$ Self | {key}$ MarkedRule{extra}\n\
         SVar:MarkedRule:{rule}"
    )
}

const DAMAGE_RULE: &str = "Mode$ CantRegenerate | ValidCard$ Creature.DamagedBy";
const GRANT: &str = "Modifier::GrantStatic { filter: &Filter::And(&[Filter::CREATURE, \
    Filter::DealtDamageBySourceThisTurn]), modifier: &Modifier::CantBeRegenerated }";

#[test]
fn animation_adds_each_recognized_supertype_instead_of_a_subtype() {
    for (word, constant) in [
        ("Basic", "BASIC"),
        ("Legendary", "LEGENDARY"),
        ("Snow", "SNOW"),
    ] {
        let body = read(&land_animation(&format!("Types$ {word}")));
        assert_eq!(body.abilities.len(), 1);
        contains(
            &body,
            &format!(
                "Effect::continuous(&Filter::This, Modifier::AddSupertype(SupertypeSet::{constant}), \
                 Duration::UntilEndOfTurn)"
            ),
        );
        assert!(!body.abilities[0].contains("AddSubtype"));
        assert!(!body.abilities[0].contains("AddType("));
    }
}

#[test]
fn animation_does_not_claim_unsupported_world_tenure_tracking() {
    for change in ["Types$ World", "RemoveTypes$ World"] {
        for duration in [
            "",
            " | Duration$ Permanent",
            " | Duration$ UntilEndOfCombat",
        ] {
            assert!(refused(&land_animation(&format!("{change}{duration}"))));
        }
    }
}

#[test]
fn animation_removes_each_recognized_supertype_without_changing_card_types() {
    for (word, constant) in [
        ("Basic", "BASIC"),
        ("Legendary", "LEGENDARY"),
        ("Snow", "SNOW"),
    ] {
        let body = read(&land_animation(&format!("RemoveTypes$ {word}")));
        assert_eq!(body.abilities.len(), 1);
        contains(
            &body,
            &format!(
                "Effect::continuous(&Filter::This, Modifier::RemoveSupertype(SupertypeSet::{constant}), \
                 Duration::UntilEndOfTurn)"
            ),
        );
        assert!(!body.abilities[0].contains("RemoveType("));
    }
}

#[test]
fn mixed_animation_keeps_card_subtype_and_supertype_changes() {
    let body = read(&land_animation(
        "Types$ Creature,Goblin,Legendary | RemoveTypes$ Snow",
    ));
    for modifier in [
        "Modifier::AddType(TypeSet::CREATURE)",
        "Modifier::AddSubtype(subtypes::creature::GOBLIN)",
        "Modifier::AddSupertype(SupertypeSet::LEGENDARY)",
        "Modifier::RemoveSupertype(SupertypeSet::SNOW)",
    ] {
        contains(&body, modifier);
    }
    assert_eq!(body.abilities[0].matches("Effect::continuous(").count(), 4);
}

#[test]
fn snow_and_nonsnow_target_filters_retain_their_distinct_restrictions() {
    for (valid, change, expected_filter, modifier) in [
        (
            "Land.Snow",
            "RemoveTypes$ Snow",
            "Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::SNOW)])",
            "Modifier::RemoveSupertype(SupertypeSet::SNOW)",
        ),
        (
            "Land.nonSnow",
            "Types$ Snow",
            "Filter::And(&[Filter::LAND, Filter::Not(&Filter::HasSupertype(SupertypeSet::SNOW))])",
            "Modifier::AddSupertype(SupertypeSet::SNOW)",
        ),
    ] {
        let body = read(&format!(
            "Name:Seasonal Survey\nManaCost:1 R\nTypes:Instant\n\
             A:SP$ Animate | ValidTgts$ {valid} | {change}"
        ));
        contains(&body, expected_filter);
        contains(&body, modifier);
        assert!(body.abilities[0].contains("targets = Some(TargetReq::one("));
    }
}

#[test]
fn supertype_animation_honors_each_existing_explicit_duration() {
    for (duration, expected) in [
        ("Permanent", "Duration::Indefinitely"),
        ("UntilEndOfCombat", "Duration::UntilEndOfCombat"),
        ("UntilHostLeavesPlay", "Duration::WhileSourceOnBattlefield"),
    ] {
        let body = read(&land_animation(&format!(
            "Types$ Snow | Duration$ {duration}"
        )));
        contains(
            &body,
            &format!(
                "Effect::continuous(&Filter::This, Modifier::AddSupertype(SupertypeSet::SNOW), {expected})"
            ),
        );
    }
}

#[test]
fn remove_types_lowers_card_types_and_refuses_subtypes_and_unread_semantics() {
    let lose_creature = read(&land_animation("RemoveTypes$ Creature"));
    contains(
        &lose_creature,
        "Effect::continuous(&Filter::This, Modifier::RemoveType(TypeSet::CREATURE), Duration::UntilEndOfTurn)",
    );
    let lose_legendary_artifact = read(&land_animation("RemoveTypes$ Legendary,Artifact"));
    contains(
        &lose_legendary_artifact,
        "Effect::continuous(&Filter::This, Modifier::RemoveSupertype(SupertypeSet::LEGENDARY), Duration::UntilEndOfTurn)",
    );
    contains(
        &lose_legendary_artifact,
        "Effect::continuous(&Filter::This, Modifier::RemoveType(TypeSet::ARTIFACT), Duration::UntilEndOfTurn)",
    );
    for change in [
        "RemoveTypes$ Goblin",
        "RemoveTypes$ Snow,Goblin",
        "RemoveTypes$ Equipment",
        "RemoveTypes$ UnknownSupertype",
        "Types$ Snow,UnknownType",
        "Types$ Snow | Duration$ NextUpkeep",
        "Types$ Snow | RememberObjects$ Self",
        "RemoveTypes$ Snow | SetName$ Foo",
        "RemoveTypes$ Snow | RemoveAllAbilities$ False",
    ] {
        assert!(refused(&land_animation(change)), "accepted {change}");
    }
}

#[test]
fn either_static_reference_spelling_grants_source_relative_regeneration_prevention() {
    for (key, cost) in [("staticAbilities", "1 U"), ("StaticAbilities", "2 G")] {
        let body = read(&source_grant(key, cost, "", DAMAGE_RULE));
        assert_eq!(body.abilities.len(), 1);
        contains(
            &body,
            &format!("Effect::continuous(&Filter::This, {GRANT}, Duration::UntilEndOfTurn)"),
        );
        assert_eq!(body.abilities[0].matches("Effect::continuous(").count(), 1);
        assert!(!body.abilities[0].contains("DamagedThisWayCantBeRegenerated"));
        assert!(!body.abilities[0].contains("TargetDamagedCreatures"));
        assert!(!body.abilities[0].contains("GrantTriggered"));
        assert!(!body.abilities[0].contains("targets ="));
    }
}

#[test]
fn a_temporary_static_grant_composes_with_an_ordinary_supertype_change() {
    let body = read(&source_grant(
        "StaticAbilities",
        "R T",
        " | Types$ Snow",
        DAMAGE_RULE,
    ));
    contains(&body, GRANT);
    contains(&body, "Modifier::AddSupertype(SupertypeSet::SNOW)");
    assert_eq!(body.abilities[0].matches("Effect::continuous(").count(), 2);
}

#[test]
fn source_static_grants_preserve_supported_duration_and_refuse_unknown_duration() {
    for (duration, expected) in [
        ("Permanent", "Duration::Indefinitely"),
        ("UntilEndOfCombat", "Duration::UntilEndOfCombat"),
    ] {
        let body = read(&source_grant(
            "StaticAbilities",
            "3 W",
            &format!(" | Duration$ {duration}"),
            DAMAGE_RULE,
        ));
        contains(
            &body,
            &format!("Effect::continuous(&Filter::This, {GRANT}, {expected})"),
        );
    }
    assert!(refused(&source_grant(
        "StaticAbilities",
        "U",
        " | Duration$ UntilNextTurn",
        DAMAGE_RULE,
    )));
}

#[test]
fn damage_static_grants_refuse_other_subjects_and_independent_target_questions() {
    let source = source_grant("StaticAbilities", "1 W", "", DAMAGE_RULE);
    for (from, to) in [
        ("Defined$ Self", "Defined$ Enchanted"),
        ("Defined$ Self", "Defined$ Equipped"),
        ("Defined$ Self", "Defined$ Targeted | ValidTgts$ Creature"),
        ("Defined$ Self", "ValidTgts$ Creature"),
        ("Defined$ Self", "Defined$ Self | ValidTgts$ Artifact"),
    ] {
        assert!(refused(&source.replace(from, to)), "accepted {to}");
    }
}

#[test]
fn damage_static_grants_require_exactly_one_unambiguous_reference() {
    for extra in [
        " | StaticAbilities$ MarkedRule",
        " | staticAbilities$ MarkedRule",
    ] {
        assert!(
            refused(&source_grant("StaticAbilities", "2 R", extra, DAMAGE_RULE,)),
            "accepted duplicate {extra}"
        );
    }
    for key in ["StaticAbilities", "staticAbilities"] {
        let source = source_grant(key, "G", "", DAMAGE_RULE);
        for references in [
            "MarkedRule & SecondRule",
            "MarkedRule,SecondRule",
            "MissingRule",
        ] {
            let script = format!(
                "{}\nSVar:SecondRule:{DAMAGE_RULE}",
                source.replace("$ MarkedRule\n", &format!("$ {references}\n"))
            );
            assert!(refused(&script), "accepted {references}");
        }
    }
    assert!(refused(&source_grant(
        "staticAbilities",
        "B",
        " | StaticAbilities$ MarkedRule",
        DAMAGE_RULE,
    )));
}

#[test]
fn damage_static_grants_refuse_changed_child_meaning_or_unclaimed_parameters() {
    for rule in [
        "Mode$ CantBlock | ValidCard$ Creature.DamagedBy",
        "Mode$ CantRegenerate | ValidCard$ Card.DamagedBy",
        "Mode$ CantRegenerate | ValidCard$ Creature.DamagedBy+YouCtrl",
        "Mode$ CantRegenerate | ValidCard$ Creature.IsRemembered",
        "Mode$ CantRegenerate | ValidCard$ Card.Self",
        "Mode$ CantRegenerate | ValidCard$ Creature.DamagedBy | EffectZone$ Command",
        "Mode$ CantRegenerate | ValidCard$ Creature.DamagedBy | Affected$ Creature",
    ] {
        assert!(
            refused(&source_grant("StaticAbilities", "1 B", "", rule)),
            "accepted {rule}"
        );
    }
    for extra in [
        " | RememberObjects$ Self",
        " | ForgetOnMoved$ Battlefield",
        " | OverwriteAbilities$ True",
    ] {
        assert!(
            refused(&source_grant("staticAbilities", "3 G", extra, DAMAGE_RULE,)),
            "accepted {extra}"
        );
    }
}

#[test]
fn the_grant_only_damage_filter_is_not_accepted_as_an_incidental_spell_target() {
    assert!(refused(
        "Name:Measure the Ash\nManaCost:U\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature.DamagedBy | NumDmg$ 2"
    ));
}

#[test]
fn animate_remove_card_types_emits_become_types_and_preserves_cr_guards() {
    let witness = read(
        "Name:Starbound Witness\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Enchantment | \
         RemoveCardTypes$ True | RemoveCreatureTypes$ True | RemoveAllAbilities$ True",
    );
    contains(
        &witness,
        "Effect::continuous(&Filter::This, Modifier::BecomeTypes { types: TypeSet::ENCHANTMENT, subtypes: &[] }, Duration::UntilEndOfTurn)",
    );
    contains(&witness, "Modifier::LoseAllAbilities");

    let twotype = read(
        "Name:Arcane Forging\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Permanent | Types$ Creature,Goblin,Wizard | \
         RemoveCardTypes$ True | RemoveCreatureTypes$ True | Power$ 3 | Toughness$ 3",
    );
    contains(
        &twotype,
        "Modifier::BecomeTypes { types: TypeSet::CREATURE, subtypes: &[subtypes::creature::GOBLIN, subtypes::creature::WIZARD] }",
    );
    contains(&twotype, "Modifier::SetPT(3, 3)");

    let legend_goblin = read(
        "Name:Royal Crown\nManaCost:3 R\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Creature,Legendary,Goblin | \
         RemoveCardTypes$ True | RemoveCreatureTypes$ True | Power$ 4 | Toughness$ 4",
    );
    contains(
        &legend_goblin,
        "Modifier::BecomeTypes { types: TypeSet::CREATURE, subtypes: &[subtypes::creature::GOBLIN] }",
    );
    contains(
        &legend_goblin,
        "Modifier::AddSupertype(SupertypeSet::LEGENDARY)",
    );

    let clue = read(
        "Name:Clue Transmute\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Permanent | Types$ Artifact,Clue | RemoveCardTypes$ True",
    );
    contains(
        &clue,
        "Modifier::BecomeTypes { types: TypeSet::ARTIFACT, subtypes: &[subtypes::artifact::CLUE] }",
    );

    let full_strip = read(
        "Name:Animated Evidence\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Permanent | Types$ Artifact,Creature,Clue | \
         RemoveCardTypes$ True | RemoveSubTypes$ True | Power$ 2 | Toughness$ 2",
    );
    contains(
        &full_strip,
        "Modifier::BecomeTypes { types: TypeSet::ARTIFACT.union(TypeSet::CREATURE), subtypes: &[subtypes::artifact::CLUE] }",
    );

    for bad in [
        "Name:MixedNoStrip\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Artifact,Creature,Goblin | \
         RemoveCardTypes$ True | RemoveCreatureTypes$ True",
        "Name:NoCardType\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Goblin | RemoveCardTypes$ True",
        "Name:MismatchedSubtype\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Enchantment,Goblin | \
         RemoveCardTypes$ True | RemoveSubTypes$ True",
        "Name:DropSuper\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Enchantment | \
         RemoveCardTypes$ True | RemoveSupertypes$ True",
        "Name:KeepSuperFalse\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Enchantment | \
         RemoveCardTypes$ True | KeepSupertypes$ False",
        "Name:RemoveAllPlusRemoveKw\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Enchantment | \
         RemoveCardTypes$ True | RemoveAllAbilities$ True | RemoveKeywords$ Flying",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }

    let strip_then_grant = read(
        "Name:RemoveAllThenGrant\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Types$ Enchantment | \
         RemoveCardTypes$ True | RemoveAllAbilities$ True | Keywords$ Flying",
    );
    let lose_pos = strip_then_grant.abilities[0]
        .find("Modifier::LoseAllAbilities")
        .expect("LoseAllAbilities emitted");
    let kw_pos = strip_then_grant.abilities[0]
        .find("Modifier::AddKeyword(KeywordSet::FLYING)")
        .expect("AddKeyword emitted");
    assert!(
        lose_pos < kw_pos,
        "LoseAllAbilities must precede granted keywords (CR 613.7): {}",
        strip_then_grant.abilities[0]
    );
}

#[test]
fn wave22d_animate_durations_flags_dynamic_pt_player_all_and_static_grants() {
    let flags_and_durations = read(
        "Name:Shifting Relic\nManaCost:2 U\nTypes:Artifact\n\
         A:AB$ Animate | Cost$ 1 | ValidTgts$ Creature | IsCurse$ True | Optional$ True | OptionQuestion$ Shrink? | \
         Duration$ UntilYourNextTurn | Power$ 1 | HiddenKeywords$ CARDNAME can't block.\n\
         A:AB$ Animate | Cost$ 2 T | ValidTgts$ Artifact.YouCtrl | Duration$ UntilUntaps | Toughness$ 5 | AddAllCreatureTypes$ True\n\
         A:AB$ Animate | Cost$ 3 | ValidTgts$ Land.YouCtrl | Duration$ AsLongAsControl | Types$ Creature | Power$ 2 | Toughness$ 2\n\
         A:AB$ Animate | Cost$ 4 | ValidTgts$ Land.YouCtrl | Duration$ AsLongAsInPlay | Types$ Creature | Power$ 3 | Toughness$ 3",
    );
    assert!(
        flags_and_durations.abilities[0].contains("Effect::MayDo { effects: &[")
            && flags_and_durations.abilities[0].contains("Duration::UntilYourNextTurn")
            && flags_and_durations.abilities[0].contains("Modifier::SetPower(1)")
            && flags_and_durations.abilities[0]
                .contains("Modifier::AddKeyword(KeywordSet::CANT_BLOCK)"),
        "{:?}",
        flags_and_durations.abilities[0]
    );
    assert!(
        flags_and_durations.abilities[1]
            .contains("Duration::WhileSourceTapped { control: false, power_limited: false }")
            && flags_and_durations.abilities[1].contains("Modifier::SetToughness(5)")
            && flags_and_durations.abilities[1].contains("Modifier::AllCreatureTypes"),
        "{:?}",
        flags_and_durations.abilities[1]
    );
    assert!(
        flags_and_durations.abilities[2].contains("Duration::WhileYouControlSource"),
        "{:?}",
        flags_and_durations.abilities[2]
    );
    assert!(
        flags_and_durations.abilities[3].contains("Duration::WhileSourceOnBattlefield"),
        "{:?}",
        flags_and_durations.abilities[3]
    );

    let dynamic_pt = read(
        "Name:Adaptive Golem\nManaCost:3\nTypes:Artifact\n\
         A:AB$ Animate | Cost$ X | Defined$ Self | Types$ Creature | Power$ X | Toughness$ Y\n\
         A:AB$ Animate | Cost$ 2 | ValidTgts$ Artifact | Types$ Creature | Power$ P | Toughness$ P\n\
         SVar:X:Count$xPaid\n\
         SVar:Y:SVar$X/Plus.1\n\
         SVar:P:Targeted$CardManaCost",
    );
    assert!(
        dynamic_pt.abilities[0].contains(
            "Effect::SetPTFilter { filter: &Filter::This, power: Amount::X, toughness: Amount::Plus { base: &Amount::X, offset: 1 }, duration: Duration::UntilEndOfTurn }"
        ),
        "{:?}",
        dynamic_pt.abilities[0]
    );
    assert!(
        dynamic_pt.abilities[1].contains(
            "Effect::SetPTFilter { filter: &Filter::This, power: Amount::TargetCmc, toughness: Amount::TargetCmc, duration: Duration::UntilEndOfTurn }"
        ),
        "{:?}",
        dynamic_pt.abilities[1]
    );

    let player_sweep = read(
        "Name:Mass Metamorph\nManaCost:1 U U\nTypes:Instant\n\
         A:SP$ AnimateAll | ValidTgts$ Player | ValidCards$ Creature.TargetedPlayerCtrl | \
         Types$ Goblin | RemoveCreatureTypes$ True | RemoveAllAbilities$ True | Colors$ Blue | OverwriteColors$ True | Power$ 1 | Toughness$ 1",
    );
    assert!(
        player_sweep.abilities[0].contains(
            "Effect::ModifyFilter { filter: &Filter::CREATURE, controlled_by: Some(PlayerRel::Chosen), modifier: Modifier::LoseAllAbilities, duration: Duration::UntilEndOfTurn }"
        ) && player_sweep.abilities[0].contains(
            "Effect::ModifyFilter { filter: &Filter::CREATURE, controlled_by: Some(PlayerRel::Chosen), modifier: Modifier::SetPT(1, 1), duration: Duration::UntilEndOfTurn }"
        ),
        "{:?}",
        player_sweep.abilities[0]
    );

    let player_sweep_implicit = read(
        "Name:Sudden Shrink\nManaCost:1 B B\nTypes:Instant\n\
         A:SP$ AnimateAll | ValidTgts$ Player | ValidCards$ Creature | \
         RemoveAllAbilities$ True | Power$ 0 | Toughness$ 2",
    );
    assert!(
        player_sweep_implicit.abilities[0].contains(
            "Effect::ModifyFilter { filter: &Filter::CREATURE, controlled_by: Some(PlayerRel::Chosen), modifier: Modifier::LoseAllAbilities, duration: Duration::UntilEndOfTurn }"
        ) && player_sweep_implicit.abilities[0].contains(
            "Effect::ModifyFilter { filter: &Filter::CREATURE, controlled_by: Some(PlayerRel::Chosen), modifier: Modifier::SetPT(0, 2), duration: Duration::UntilEndOfTurn }"
        ),
        "{:?}",
        player_sweep_implicit.abilities[0]
    );
}

#[test]
fn wave22d_animate_static_grants_and_refusals() {
    let granted_statics = read(
        "Name:Living Engine\nManaCost:2 U\nTypes:Artifact\n\
         A:AB$ Animate | Cost$ 1 | Defined$ Self | Types$ Creature | staticAbilities$ UnblockableST\n\
         A:AB$ Animate | Cost$ 2 | Defined$ Self | Types$ Creature | Power$ 4 | Toughness$ 4 | staticAbilities$ IslandhomeST\n\
         A:AB$ Animate | Cost$ 3 | Defined$ Self | Types$ Creature | staticAbilities$ CounterPtST\n\
         A:AB$ Animate | Cost$ 4 | Defined$ Self | Types$ Creature | Power$ 2 | Toughness$ 2 | staticAbilities$ AuraTapST\n\
         SVar:UnblockableST:Mode$ CantBlockBy | ValidAttacker$ Creature.Self\n\
         SVar:IslandhomeST:Mode$ CantAttack | ValidCard$ Card.Self | UnlessDefender$ controlsIsland\n\
         SVar:CounterPtST:Mode$ Continuous | AffectedDefined$ Self | SetPower$ C | SetToughness$ C\n\
         SVar:C:Count$CardCounters.CHARGE\n\
         SVar:AuraTapST:Mode$ Continuous | Affected$ Goblin.YouCtrl | AddAbility$ TapPing\n\
         SVar:TapPing:AB$ Mana | Cost$ T | Produced$ R",
    );
    assert!(
        granted_statics.abilities[0].contains("Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)"),
        "{:?}",
        granted_statics.abilities[0]
    );
    assert!(
        granted_statics.abilities[1].contains("Modifier::CantAttackUnlessDefenderControls(&"),
        "{:?}",
        granted_statics.abilities[1]
    );
    assert!(
        granted_statics.abilities[2]
            .contains("Modifier::SetPTToCount(PtCount::CountersOnThis(CounterKind::Charge))"),
        "{:?}",
        granted_statics.abilities[2]
    );
    assert!(
        granted_statics.abilities[3].contains("Modifier::GrantStatic { filter: &GRANTED_STATIC")
            && granted_statics.abilities[3].contains("Modifier::GrantActivated"),
        "{:?}",
        granted_statics.abilities[3]
    );

    let single_dynamic = read(
        "Name:SingleDynamic\nManaCost:X U\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Creature | Power$ X\nSVar:X:Count$xPaid",
    );
    assert!(
        single_dynamic.abilities[0].contains(
            "Effect::SetDynamicPT { subject: TargetSpec::Object(&Filter::CREATURE), power: Some(Amount::X), toughness: None, power_offset: 0, toughness_offset: 0, duration: Duration::UntilEndOfTurn }"
        ),
        "{:?}",
        single_dynamic.abilities[0]
    );

    for bad in [
        "Name:BadSingleDynamicMissingSVar\nManaCost:1 U\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Creature | Power$ X\nSVar:X:Count$UnknownMetric",
        "Name:BadHiddenAlone\nManaCost:1 R\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Creature | HiddenKeywords$ CARDNAME can't attack alone.",
        "Name:BadSweepMixedCtrl\nManaCost:2 U\nTypes:Instant\nA:SP$ AnimateAll | ValidTgts$ Player | ValidCards$ Creature.TargetedPlayerCtrl,Artifact | Power$ 1 | Toughness$ 1",
        "Name:BadSweepWrongCtrl\nManaCost:2 U\nTypes:Instant\nA:SP$ AnimateAll | ValidTgts$ Player | ValidCards$ Creature.YouCtrl | Power$ 1 | Toughness$ 1",
        "Name:BadTargetedStaticGrant\nManaCost:1 U\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Creature | staticAbilities$ U\nSVar:U:Mode$ CantBlockBy | ValidAttacker$ Creature.Self | ValidDefender$ Player.isMonarch",
        "Name:BadUnlessMonarch\nManaCost:2 U\nTypes:Artifact\nA:AB$ Animate | Cost$ 1 | Defined$ Self | Types$ Creature | Power$ 2 | Toughness$ 2 | staticAbilities$ M\nSVar:M:Mode$ CantAttack | ValidCard$ Card.Self | UnlessDefender$ isMonarch",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave23d_animate_qualified_subjects_valid_filter_and_general_static_grants() {
    let conditional_target = read(
        "Name:Shaping Binder\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
         A:AB$ Animate | Cost$ 1 U | ValidTgts$ Artifact,Creature | RemoveAllAbilities$ True | Duration$ UntilYourNextTurn | SubAbility$ DBShrink\n\
         A:AB$ Animate | Cost$ 2 U | ValidTgts$ Artifact.YouCtrl | Types$ Artifact,Creature | SubAbility$ DBNonGoblin\n\
         SVar:DBShrink:DB$ Animate | Defined$ Targeted.Creature | Power$ 2 | Toughness$ 2 | Duration$ UntilYourNextTurn\n\
         SVar:DBNonGoblin:DB$ Animate | Defined$ Targeted.nonCreature+nonGoblin | Power$ 1 | Toughness$ 1 | IfDesc$ True",
    );
    assert!(
        conditional_target.abilities[0].contains(
            "Effect::IfTargetMatches { filter: &Filter::CREATURE, then: &[Effect::continuous(&Filter::This, Modifier::SetPT(2, 2), Duration::UntilYourNextTurn)] }"
        ),
        "{:?}",
        conditional_target.abilities[0]
    );
    assert!(
        conditional_target.abilities[1].contains(
            "Effect::IfTargetMatches { filter: &ANIMATE_CHECK1, then: &[Effect::continuous(&Filter::This, Modifier::SetPT(1, 1), Duration::UntilEndOfTurn)] }"
        ),
        "{:?}\n{}",
        conditional_target.abilities[1],
        conditional_target.statics
    );

    let conditional_self_and_statics = read(
        "Name:Living Plate\nManaCost:3\nTypes:Artifact\n\
         A:AB$ Animate | Cost$ 2 | Defined$ Self.nonCreature | Power$ 0 | Toughness$ 0 | Types$ Creature,Artifact,Goblin | RemoveCreatureTypes$ True | Keywords$ Flying | staticAbilities$ StaticPump\n\
         A:AB$ Animate | Cost$ 3 | Defined$ Self | Types$ Creature,Wizard | staticAbilities$ GravePt\n\
         A:AB$ Animate | Cost$ 1 | Defined$ Self | staticAbilities$ CanAttack | Duration$ Permanent\n\
         A:AB$ AnimateAll | Cost$ 4 | ValidCards$ Creature.YouCtrl | staticAbilities$ Unblocked\n\
         A:AB$ PutCounter | Cost$ 2 G | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | SubAbility$ DBMatchPower\n\
         SVar:StaticPump:Mode$ Continuous | Affected$ Card.Self | AddPower$ X | AddToughness$ X\n\
         SVar:GravePt:Mode$ Continuous | Affected$ Card.Self | EffectZone$ Battlefield | SetPower$ Y | SetToughness$ Y\n\
         SVar:CanAttack:Mode$ CanAttackDefender | ValidCard$ Card.Self\n\
         SVar:Unblocked:Mode$ AssignCombatDamageAsUnblocked | ValidCard$ Card.Self | Optional$ True\n\
         SVar:DBMatchPower:DB$ Animate | Power$ P | Toughness$ P | Defined$ Valid Creature.YouCtrl+Other | Optional$ True\n\
         SVar:X:Count$Valid Artifact.YouCtrl\n\
         SVar:Y:Count$ValidGraveyard Creature.YouOwn\n\
         SVar:P:Count$CardPower",
    );
    assert!(
        conditional_self_and_statics.abilities[0]
            .contains("Effect::IfCondition { condition: Condition::SourceMatches(&Filter::NONCREATURE), then: &[")
            && conditional_self_and_statics.abilities[0].contains(
                "Modifier::GrantStatic { filter: &Filter::This, modifier: &Modifier::ModifyPTByCount(PtCount::YouControl(&Filter::YOUR_ARTIFACT)) }"
            ),
        "{:?}",
        conditional_self_and_statics.abilities[0]
    );
    assert!(
        conditional_self_and_statics.abilities[1].contains(
            "Modifier::GrantStatic { filter: &Filter::This, modifier: &Modifier::SetPTToCount(PtCount::InGraveyards { who: PlayerRel::You, filter: &Filter::CREATURE }) }"
        ),
        "{:?}",
        conditional_self_and_statics.abilities[1]
    );
    assert!(
        conditional_self_and_statics.abilities[2].contains(
            "Modifier::GrantStatic { filter: &Filter::This, modifier: &Modifier::AttacksDespiteDefender }"
        ),
        "{:?}",
        conditional_self_and_statics.abilities[2]
    );
    assert!(
        conditional_self_and_statics.abilities[3].contains(
            "Modifier::GrantStatic { filter: &Filter::This, modifier: &Modifier::MayAssignCombatDamageAsThoughUnblocked }"
        ),
        "{:?}",
        conditional_self_and_statics.abilities[3]
    );
    assert!(
        conditional_self_and_statics.abilities[4]
            .contains("Effect::MayDo { effects: &[Effect::SetPTFilter { filter: &ANIMATE_ALL")
            && conditional_self_and_statics.abilities[4]
                .contains("power: Amount::SourcePower, toughness: Amount::SourcePower"),
        "{:?}",
        conditional_self_and_statics.abilities[4]
    );

    for bad in [
        "Name:BadPlayerQual\nManaCost:1 U\nTypes:Instant\nA:SP$ Draw | ValidTgts$ Player | NumCards$ 1 | SubAbility$ DBAnim\nSVar:DBAnim:DB$ Animate | Defined$ Targeted.Creature | Power$ 2 | Toughness$ 2",
        "Name:BadUntargetedQual\nManaCost:1 U\nTypes:Artifact\nA:AB$ Animate | Cost$ 1 | Defined$ Targeted.Creature | Power$ 2 | Toughness$ 2",
        "Name:BadRelativeQual\nManaCost:1 U\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Creature | Keywords$ Flying | SubAbility$ DBAnim\nSVar:DBAnim:DB$ Animate | Defined$ Targeted.Other | Power$ 2 | Toughness$ 2",
        "Name:BadSelfQualOnSpell\nManaCost:1 U\nTypes:Instant\nA:SP$ Animate | Defined$ Self.nonCreature | Power$ 2 | Toughness$ 2",
        "Name:BadIfDescFalse\nManaCost:1 U\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Artifact | Keywords$ Flying | SubAbility$ DBAnim\nSVar:DBAnim:DB$ Animate | Defined$ Targeted.nonCreature | Power$ 1 | Toughness$ 1 | IfDesc$ False",
        "Name:BadConditionalStaticGrant\nManaCost:2 R\nTypes:Land\nA:AB$ Animate | Cost$ 1 R | Defined$ Self | Power$ 2 | Toughness$ 1 | Types$ Creature | staticAbilities$ ST\nSVar:ST:Mode$ Continuous | Affected$ Card.Self | AddKeyword$ First Strike | Condition$ PlayerTurn",
        "Name:BadValidGraveyard\nManaCost:2 B\nTypes:Artifact\nA:AB$ Animate | Cost$ 1 | Defined$ ValidGraveyard Creature.YouOwn | staticAbilities$ Play\nSVar:Play:Mode$ Continuous | Affected$ Card.Self | AffectedZone$ Graveyard | EffectZone$ Graveyard | MayPlay$ True",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn licid_become_aura_transformation_and_refusals() {
    let mut aura_cats = cats();
    aura_cats.enchantment.push("Aura".into());
    aura_cats.creature.push("Licid".into());
    aura_cats.normalize();
    let read_aura = |text: &str| -> CardBody {
        let parsed = parse(text);
        transcode(&parsed, &aura_cats, None).unwrap_or_else(|| {
            panic!(
                "should be read in full, refused: {:?}",
                refusal_reason(&parsed, &aura_cats, None)
            )
        })
    };
    let refused_aura = |text: &str| transcode(&parse(text), &aura_cats, None).is_none();
    let calming = read_aura(
        "Name:Calming Licid\nManaCost:2 W\nTypes:Creature Licid\nPT:2/2\n\
         A:AB$ Animate | Cost$ W T | Defined$ Self | RemoveThisAbility$ True | Duration$ Permanent | RevertCost$ W | Keywords$ Enchant:Creature | Types$ Enchantment,Aura | RemoveCardTypes$ True | RemoveEnchantmentTypes$ True | SubAbility$ DBAttach\n\
         SVar:DBAttach:DB$ Attach | ValidTgts$ Creature\n\
         S:Mode$ CantAttack | ValidCard$ Creature.EnchantedBy",
    );
    assert!(
        calming.abilities[0].contains("Effect::BecomeAura { target: TargetSpec::Object(&Filter::CREATURE), enchant: TargetSpec::Object(&Filter::CREATURE), lose_this_ability: true, revert_cost: Some(ManaCost::parse(\"{W}\")) }"),
        "{:?}",
        calming.abilities[0]
    );
    assert!(!calming.abilities[0].contains("Effect::AttachSelf"));

    for bad in [
        "Name:BadExtraType\nManaCost:1 U\nTypes:Creature\nPT:1/1\nA:AB$ Animate | Cost$ U T | Defined$ Self | RemoveThisAbility$ True | Duration$ Permanent | RevertCost$ U | Keywords$ Enchant:Creature | Types$ Artifact,Enchantment,Aura | RemoveCardTypes$ True | RemoveEnchantmentTypes$ True | SubAbility$ DBAttach\nSVar:DBAttach:DB$ Attach | ValidTgts$ Creature",
        "Name:BadRevertX\nManaCost:1 U\nTypes:Creature\nPT:1/1\nA:AB$ Animate | Cost$ U T | Defined$ Self | RemoveThisAbility$ True | Duration$ Permanent | RevertCost$ X | Keywords$ Enchant:Creature | Types$ Enchantment,Aura | RemoveCardTypes$ True | RemoveEnchantmentTypes$ True | SubAbility$ DBAttach\nSVar:DBAttach:DB$ Attach | ValidTgts$ Creature",
    ] {
        assert!(refused_aura(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn set_dynamic_pt_and_new_amounts() {
    let halfdane = read(
        "Name:Halfdane\nManaCost:1 W U B\nTypes:Legendary Creature Shapeshifter\nPT:3/3\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigAnimate\n\
         SVar:TrigAnimate:DB$ TargetOnly | ValidTgts$ Creature.Other | SubAbility$ DBAnimate\n\
         SVar:DBAnimate:DB$ Animate | Defined$ Self | Power$ X | Toughness$ Y | Duration$ UntilTheEndOfYourNextUpkeep\n\
         SVar:X:Targeted$CardPower\n\
         SVar:Y:Targeted$CardToughness",
    );
    assert!(
        halfdane.abilities[0].contains("Effect::SetDynamicPT { subject: TargetSpec::ThisObject, power: Some(Amount::TargetPower), toughness: Some(Amount::TargetToughness), power_offset: 0, toughness_offset: 0, duration: Duration::UntilEndOfYourNextUpkeep }"),
        "{:?}",
        halfdane.abilities[0]
    );

    let defender = read(
        "Name:Sworn Defender\nManaCost:2 W W\nTypes:Creature Human Knight\nPT:1/3\n\
         A:AB$ TargetOnly | Cost$ 1 | ValidTgts$ Creature | SubAbility$ DBAnimate\n\
         SVar:DBAnimate:DB$ Animate | Defined$ Self | Power$ X | Toughness$ Y\n\
         SVar:X:Targeted$CardToughness/Minus.1\n\
         SVar:Y:Targeted$CardPower/Plus.1",
    );
    assert!(
        defender.abilities[0].contains("Effect::SetDynamicPT { subject: TargetSpec::ThisObject, power: Some(Amount::TargetToughness), toughness: Some(Amount::TargetPower), power_offset: -1, toughness_offset: 1, duration: Duration::UntilEndOfTurn }"),
        "{:?}",
        defender.abilities[0]
    );

    let arni = read(
        "Name:Arni Brokenbrow\nManaCost:2 R\nTypes:Legendary Creature Human Berserker\nPT:3/3\n\
         A:AB$ Animate | Cost$ 1 | Power$ Y | Boast$ True\n\
         SVar:Y:SVar$X/Plus.1\n\
         SVar:X:Count$Valid Creature.Other+YouCtrl$GreatestCardPower",
    );
    assert!(
        arni.abilities[0].contains("Effect::SetDynamicPT { subject: TargetSpec::ThisObject, power: Some(Amount::GreatestPowerAmong(")
            && arni.abilities[0].contains("toughness: None, power_offset: 1, toughness_offset: 0, duration: Duration::UntilEndOfTurn }"),
        "{:?}",
        arni.abilities[0]
    );

    let tomb = read(
        "Name:Wall of Tombstones\nManaCost:1 B\nTypes:Creature Wall\nPT:0/1\nK:Defender\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigTough\n\
         SVar:TrigTough:DB$ Animate | Toughness$ X | Duration$ Permanent\n\
         SVar:X:Count$ValidGraveyard Creature.YouOwn/Plus.1",
    );
    assert!(
        tomb.abilities[0].contains("Effect::SetDynamicPT { subject: TargetSpec::ThisObject, power: None, toughness: Some(Amount::CountOf { filter: &Filter::CREATURE, zone: ZoneSel::GraveyardOf(PlayerRel::You) }), power_offset: 0, toughness_offset: 1, duration: Duration::Indefinitely }"),
        "{:?}",
        tomb.abilities[0]
    );

    let wolfbear = read(
        "Name:Exuberant Wolfbear\nManaCost:3 G\nTypes:Creature Wolf Bear\nPT:4/4\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigAnimate | TriggerZones$ Battlefield | OptionalDecider$ You\n\
         SVar:TrigAnimate:DB$ Animate | ValidTgts$ Creature.YouCtrl | Power$ X | Toughness$ Y\n\
         SVar:X:Count$CardPower\n\
         SVar:Y:Count$CardToughness",
    );
    assert!(
        wolfbear.abilities[0]
            .contains("power: Amount::SourcePower, toughness: Amount::SourceToughness"),
        "{:?}",
        wolfbear.abilities[0]
    );

    let tora = read(
        "Name:Slumbering Tora\nManaCost:3\nTypes:Artifact\n\
         A:AB$ Animate | Cost$ 2 Discard<1/Creature/creature card> | Defined$ Self | Power$ X | Toughness$ X | Types$ Creature,Goblin\n\
         SVar:X:Discarded$CardManaCost",
    );
    assert!(
        tora.abilities[0]
            .contains("power: Amount::DiscardedManaValue, toughness: Amount::DiscardedManaValue"),
        "{:?}",
        tora.abilities[0]
    );

    assert!(refused(
        "Name:BadSelfTargetedWithTypes\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         A:AB$ TargetOnly | Cost$ 1 | ValidTgts$ Creature | SubAbility$ DBAnimate\n\
         SVar:DBAnimate:DB$ Animate | Defined$ Self | Power$ X | Types$ Goblin\n\
         SVar:X:Targeted$CardPower",
    ));
}

#[test]
fn spellcast_grant_bloodthirst_sunburst_and_set_name() {
    let bloodlord = read(
        "Name:Bloodlord of Vaasgoth\nManaCost:3 B B\nTypes:Creature Vampire Warrior\nPT:3/3\nK:Bloodthirst:3\n\
         T:Mode$ SpellCast | ValidCard$ Creature.Goblin | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ BloodPump\n\
         SVar:BloodPump:DB$ Animate | Defined$ TriggeredCardLKICopy | Keywords$ Bloodthirst:3 | Duration$ Permanent",
    );
    assert!(
        bloodlord.abilities[0].contains("Effect::ModifyEvent { modifier: Modifier::GrantBloodthirst(3), duration: Duration::Indefinitely }"),
        "{:?}",
        bloodlord.abilities[0]
    );

    let sunburst_grant = read(
        "Name:Sunburst Maker\nManaCost:4\nTypes:Artifact\n\
         T:Mode$ SpellCast | ValidCard$ Artifact.Creature | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigAnimate\n\
         SVar:TrigAnimate:DB$ Animate | Keywords$ Sunburst | Defined$ TriggeredCardLKICopy | Duration$ Permanent",
    );
    assert!(
        sunburst_grant.abilities[0].contains("Effect::ModifyEvent { modifier: Modifier::GrantSunburst, duration: Duration::Indefinitely }"),
        "{:?}",
        sunburst_grant.abilities[0]
    );

    let awakening = read(
        "Name:Awakening of Vitu-Ghazi\nManaCost:3 G G\nTypes:Instant\n\
         A:SP$ PutCounter | ValidTgts$ Land.YouCtrl | CounterType$ P1P1 | CounterNum$ 9 | SubAbility$ DBAnimate\n\
         SVar:DBAnimate:DB$ Animate | Defined$ Targeted | Power$ 0 | Toughness$ 0 | Types$ Legendary,Creature,Goblin | Keywords$ Haste | Name$ Vitu-Ghazi | Duration$ Permanent",
    );
    assert!(
        awakening.abilities[0].contains(r#"Modifier::SetName("Vitu-Ghazi")"#),
        "{:?}",
        awakening.abilities[0]
    );

    let witness = read(
        "Name:Witness Protection\nManaCost:U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         S:Mode$ Continuous | AffectedDefined$ Enchanted | Affected$ Creature | SetPower$ 1 | SetToughness$ 1 | SetColor$ Green & White | RemoveAllAbilities$ True | AddType$ Creature & Goblin | SetName$ Legitimate Businessperson | RemoveCardTypes$ True | RemoveCreatureTypes$ True",
    );
    assert!(
        witness
            .abilities
            .iter()
            .any(|a| a.contains(r#"Modifier::SetName("Legitimate Businessperson")"#)),
        "{:?}",
        witness.abilities
    );

    for bad in [
        "Name:BadNonSpellCastBloodthirst\nManaCost:2 B\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Creature | Keywords$ Bloodthirst:3 | Duration$ Permanent",
        "Name:BadDynamicName\nManaCost:2 G\nTypes:Instant\nA:SP$ Animate | ValidTgts$ Land | Name$ $Dynamic",
        "Name:BadContinuousDynamicName\nManaCost:U\nTypes:Enchantment Aura\nK:Enchant:Creature\nS:Mode$ Continuous | AffectedDefined$ Enchanted | AddType$ Creature & Goblin | SetName$ {X} | RemoveCardTypes$ True | RemoveCreatureTypes$ True",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave28_lane3_animate_colors_keywords_types_replacements_and_dynamic_pt() {
    // Colors$ All and Colors$ Colorless (with or without OverwriteColors$ True),
    // plus TargetType$ Spell on stack targets and AITgtsStrict$ True.
    let all_colors = read(
        "Name:ChromaTotem\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Animate | Cost$ 1 | Defined$ Self | Colors$ All",
    );
    contains(
        &all_colors,
        "Modifier::SetColor(ColorSet::from_slice(&[Color::White, Color::Blue, Color::Black, Color::Red, Color::Green]))",
    );

    let colorless_spell = read(
        "Name:NullSpinner\nManaCost:3\nTypes:Artifact Creature\nPT:1/1\n\
         A:AB$ Animate | Cost$ T | Colors$ Colorless | ValidTgts$ Card | TargetType$ Spell | TgtZone$ Stack | Duration$ Permanent",
    );
    contains(
        &colorless_spell,
        "Effect::continuous(&Filter::This, Modifier::SetColor(ColorSet::EMPTY), Duration::Indefinitely)",
    );
    contains(&colorless_spell, "TargetSpec::Spell(&Filter::Any)");

    let ai_strict = read(
        "Name:StrictSculptor\nManaCost:2 U\nTypes:Creature Wizard\nPT:1/1\n\
         A:AB$ Animate | Cost$ T | ValidTgts$ Artifact | AITgtsStrict$ True | Types$ Creature | Power$ 4 | Toughness$ 4 | Duration$ Permanent",
    );
    contains(&ai_strict, "Modifier::AddType(TypeSet::CREATURE)");
    contains(&ai_strict, "Modifier::SetPT(4, 4)");

    // Parameterized Animate Keywords$: Ward:N, Crew:N, Equip:<cost>, Protection from <color>.
    let mut equip_cats = cats();
    equip_cats.artifact.push("Equipment".into());
    equip_cats.normalize();
    let ward_equip = transcode(
        &parse(
            "Name:StormRelic\nManaCost:2\nTypes:Artifact\n\
             A:AB$ Animate | Cost$ 3 | Defined$ Self | Power$ 5 | Toughness$ 5 | Types$ Creature,Goblin | Keywords$ Ward:3 & Protection from red\n\
             A:AB$ Animate | Cost$ 2 | Defined$ Self | Types$ Artifact,Equipment | Keywords$ Equip:2",
        ),
        &equip_cats,
        None,
    )
    .expect("StormRelic reads in full");
    assert!(
        ward_equip.abilities[0].contains("Modifier::GrantTriggered { trigger: Trigger::Ward,")
            && ward_equip.abilities[0].contains("mana: Amount::Fixed(3)")
            && ward_equip.abilities[0].contains("Modifier::ProtectionFrom(&PROT"),
        "{:?}",
        ward_equip.abilities
    );
    assert!(
        ward_equip.statics.contains(r#"equip!(cost!("{2}"))"#)
            && ward_equip.abilities[1]
                .contains("Modifier::GrantActivatedDefinition(&GRANTED_EQUIP_"),
        "{}\n{:?}",
        ward_equip.statics,
        ward_equip.abilities
    );

    // Space-separated creature subtypes on Animate Types$.
    let two_subtypes = read(
        "Name:DualInitiate\nManaCost:1 B\nTypes:Creature\nPT:2/2\n\
         A:AB$ Animate | Cost$ 2 | Defined$ Self | Types$ Goblin Wizard | RemoveCreatureTypes$ True | Duration$ Permanent",
    );
    contains(
        &two_subtypes,
        "Modifier::ReplaceCreatureTypes(subtypes::creature::GOBLIN)",
    );
    contains(
        &two_subtypes,
        "Modifier::AddSubtype(subtypes::creature::WIZARD)",
    );

    // Leave-battlefield exile Replacements$ on battlefield-targeted Animate.
    let leave_exile = read(
        "Name:SparkShaper\nManaCost:2 U R\nTypes:Creature Wizard\nPT:3/3\n\
         A:AB$ Animate | Cost$ T | ValidTgts$ Creature.YouCtrl | Replacements$ RLeave\n\
         SVar:RLeave:Event$ Moved | ValidCard$ Card.Self | ActiveZones$ Battlefield | Origin$ Battlefield | ExcludeDestination$ Exile | ReplaceWith$ DBExile\n\
         SVar:DBExile:DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Battlefield | Destination$ Exile",
    );
    contains(
        &leave_exile,
        "Effect::continuous(&Filter::This, Modifier::ExileInsteadOfLeavingBattlefield, Duration::UntilEndOfTurn)",
    );
}

#[test]
fn wave28_lane3_animate_dynamic_pt_and_reanimate_grants() {
    // Single-sided dynamic power from Count$Valid <filter>, conditional Count$Compare P/T,
    // and multi-zone Exile+Graveyard YouOwn count on AnimateAll.
    let dynamic_pow = read(
        "Name:SkyCraft\nManaCost:2\nTypes:Artifact Creature\nPT:0/4\n\
         A:AB$ Animate | Cost$ 3 | Power$ X\n\
         SVar:X:Count$Valid Forest.YouCtrl",
    );
    contains(
        &dynamic_pow,
        "Effect::SetDynamicPT { subject: TargetSpec::ThisObject, power: Some(Amount::CountOf { filter: &ANIMATE_PT1, zone: ZoneSel::Battlefield }), toughness: None",
    );

    let compare_pt = read(
        "Name:LandShifter\nManaCost:G U\nTypes:Creature\nPT:1/3\n\
         A:AB$ Animate | Cost$ T | ValidTgts$ Creature | Power$ Y | Toughness$ Y\n\
         SVar:X:Count$Valid Land.YouCtrl\n\
         SVar:Y:Count$Compare X GE6.6.3",
    );
    contains(
        &compare_pt,
        "Condition::BattlefieldCount(&Filter::YOUR_LAND, 6)",
    );
    contains(&compare_pt, "Modifier::SetPT(6, 6)");
    contains(&compare_pt, "Modifier::SetPT(3, 3)");

    let exile_gy_pt = read(
        "Name:ArchiveSurge\nManaCost:4 U\nTypes:Sorcery\n\
         A:SP$ AnimateAll | ValidCards$ Creature.YouCtrl | Power$ X | Toughness$ X\n\
         SVar:X:Count$ValidExile,Graveyard Instant.YouOwn,Sorcery.YouOwn,Card.AdventureCard+YouOwn",
    );
    assert!(
        exile_gy_pt.abilities[0].contains("Amount::Sum {")
            && exile_gy_pt.abilities[0].contains("zone: ZoneSel::ExileAll")
            && exile_gy_pt.abilities[0].contains("zone: ZoneSel::GraveyardYou")
            && exile_gy_pt.statics.contains("Filter::HasAdventure")
            && exile_gy_pt.statics.contains("Filter::OwnedByYou"),
        "{}\n{:?}",
        exile_gy_pt.statics,
        exile_gy_pt.abilities
    );

    // Reanimation with RemoveAllAbilities$, staticAbilities$, and Triggers$ on Remembered Animate.
    let reanim_stripped = read(
        "Name:HollowReturner\nManaCost:2 B\nTypes:Creature Goblin\nPT:4/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self+counters_GE1_M1M1 | Execute$ TrigRet\n\
         SVar:TrigRet:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | Defined$ TriggeredNewCardLKICopy | RememberChanged$ True | SubAbility$ DBAnim\n\
         SVar:DBAnim:DB$ Animate | Defined$ Remembered | RemoveAllAbilities$ True | Duration$ Permanent | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    contains(
        &reanim_stripped,
        "Effect::GraveyardToBattlefieldModified { target: TargetSpec::EventObject, owner_control: true, tapped: false, counters: None, modifiers: &[Modifier::LoseAllAbilities] }",
    );

    let reanim_grants = read(
        "Name:FrenziedCaller\nManaCost:2 B R\nTypes:Creature\nPT:4/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigRet\n\
         SVar:TrigRet:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn+cmcLE3 | RememberChanged$ True | SubAbility$ DBAnim\n\
         SVar:DBAnim:DB$ Animate | Defined$ Remembered | Duration$ Permanent | staticAbilities$ MustAtk | Triggers$ DmgSac | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:MustAtk:Mode$ MustAttack | ValidCreature$ Card.Self\n\
         SVar:DmgSac:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | SacValid$ Self",
    );
    assert!(
        reanim_grants.abilities[0].contains("Effect::GraveyardToBattlefieldModified {")
            && reanim_grants.abilities[0].contains("Modifier::AttacksEachCombat")
            && reanim_grants.abilities[0]
                .contains("Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_"),
        "{:?}",
        reanim_grants.abilities
    );
}

#[test]
fn wave28_lane3_copy_clone_attach_and_pump_rules() {
    // CopyPermanent: WithCountersType$, AddTriggers$, AddStaticAbilities$, AddSVars$,
    // default Controller$ = PlayerRel::You on ValidTgts$ Player, and ConditionManaNotSpent$.
    let copy_mods = read(
        "Name:MirrorForge\nManaCost:2 G U\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature.YouCtrl | WithCountersType$ P1P1 | WithCountersAmount$ 2 | AddKeywords$ Haste & Toxic:1 | AddTriggers$ ETBDraw | AddSVars$ ETBDraw,TrigDraw\n\
         SVar:ETBDraw:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        copy_mods.abilities[0].contains("CopyMod::AddKeyword(KeywordSet::HASTE)")
            && copy_mods.abilities[0].contains("CopyMod::GrantAbility(&COPY_TOXIC_")
            && copy_mods.abilities[0].contains("CopyMod::AddCounter(CounterKind::P1P1, 2)")
            && copy_mods.abilities[0].contains("CopyMod::GrantAbility(&COPY_TRIG_"),
        "{}\n{:?}",
        copy_mods.statics,
        copy_mods.abilities
    );

    let copy_player_you = read(
        "Name:LegionEcho\nManaCost:5 R R\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | ValidTgts$ Player | Defined$ Valid Creature.TargetedPlayerCtrl | AddKeywords$ Haste",
    );
    assert!(
        copy_player_you.abilities[0].contains("controller: PlayerRel::You")
            && copy_player_you
                .statics
                .contains("Filter::ControlledBy(PlayerRel::Chosen)"),
        "{}\n{:?}",
        copy_player_you.statics,
        copy_player_you.abilities
    );

    let copy_mana_cond = read(
        "Name:DualMythos\nManaCost:2 U U\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature | ConditionManaNotSpent$ R G | SubAbility$ CopyHaste\n\
         SVar:CopyHaste:DB$ CopyPermanent | Defined$ Targeted | ConditionManaSpent$ R G | AddKeywords$ Haste",
    );
    assert!(
        copy_mana_cond.abilities[0].contains("Condition::Not(&MANA_COND")
            && copy_mana_cond.statics.contains("ManaColorSpentToCast(ManaColor::Red)")
            && copy_mana_cond.statics.contains("ManaColorSpentToCast(ManaColor::Green)")
            && copy_mana_cond.abilities[0].contains("Condition::All(&[Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Red), 1), Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Green), 1)])"),
        "{}\n{:?}",
        copy_mana_cond.statics,
        copy_mana_cond.abilities
    );

    // Clone with ExcludeChosen$ True + CloneTarget$ Valid <filter> + AddStaticAbilities$.
    let clone_all_other_tokens = read(
        "Name:TokenArtificer\nManaCost:4 U R\nTypes:Artifact Creature\nPT:4/4\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigClone\n\
         SVar:TrigClone:DB$ Clone | Choices$ Card.token+YouCtrl | ChoiceOptional$ True | ExcludeChosen$ True | CloneTarget$ Valid Card.token+YouCtrl",
    );
    assert!(
        clone_all_other_tokens.abilities[0].contains("Effect::ChooseCardEx {")
            && clone_all_other_tokens.abilities[0].contains("subject_filter: Some(&COPY_SUBJ"),
        "{:?}",
        clone_all_other_tokens.abilities
    );

    let clone_static = read(
        "Name:SilentShifter\nManaCost:2 U\nTypes:Creature\nPT:1/4\n\
         A:AB$ Clone | Cost$ 1 U | ValidTgts$ Creature.Other | SetPower$ 1 | SetToughness$ 4 | Duration$ UntilEndOfTurn | AddStaticAbilities$ Unblk\n\
         SVar:Unblk:Mode$ CantBlockBy | ValidAttacker$ Creature.Self",
    );
    assert!(
        clone_static.abilities[0].contains("CopyMod::SetPT(1, 4)")
            && clone_static.abilities[0].contains("CopyMod::GrantAbility(&COPY_STATIC_")
            && clone_static
                .statics
                .contains("Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)"),
        "{}\n{:?}",
        clone_static.statics,
        clone_static.abilities
    );

    // Attach with IsCurse$ True on self-attach targeting an opponent's creature.
    let curse_attach = read(
        "Name:GoadBlade\nManaCost:2\nTypes:Artifact Equipment\n\
         A:AB$ Attach | Cost$ 1 | ValidTgts$ Creature.OppCtrl | SorcerySpeed$ True | IsCurse$ True",
    );
    contains(
        &curse_attach,
        "Effect::AttachSelf { target: TargetSpec::Object(&Filter::OPPONENT_CREATURE) }",
    );
}

#[test]
fn wave28_lane3_pump_wrappers_and_pair_targets() {
    // Pump wrappers: Optional$ + ConditionManaSpent$, ConditionPlayerTurn$, ConditionPresent2$,
    // ConditionCheckSVar$ (other instant/sorcery cast this turn), ValidCard$ Card.Self,
    // and ThisDefinedAndTgts$ Self (plain + KWChoice$).
    let pump_opt_mana = read(
        "Name:DualThirst\nManaCost:3 BG\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | Optional$ True | OptionQuestion$ Shrink? | NumAtt$ -3 | NumDef$ -3 | ConditionManaSpent$ B | SubAbility$ GPart\n\
         SVar:GPart:DB$ Pump | ValidTgts$ Creature | Optional$ True | OptionQuestion$ Grow? | NumAtt$ +3 | NumDef$ +3 | ConditionManaSpent$ G",
    );
    assert!(
        pump_opt_mana.abilities[0].contains("ManaColorSpentToCast(ManaColor::Black), 1), then: &[Effect::MayDo")
            && pump_opt_mana.abilities[0].contains("Effect::WithSecondTarget(&[Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Green), 1), then: &[Effect::MayDo"),
        "{:?}",
        pump_opt_mana.abilities
    );

    let pump_turn_and_present2 = read(
        "Name:DualConditionPump\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +2 | NumDef$ +2 | ConditionPlayerTurn$ True | SubAbility$ DBTwo\n\
         SVar:DBTwo:DB$ Pump | Defined$ Targeted | KW$ Lifelink | ConditionPresent$ Artifact.YouCtrl | ConditionPresent2$ Enchantment.YouCtrl",
    );
    assert!(
        pump_turn_and_present2.abilities[0].contains("condition: Condition::YourTurn")
            && pump_turn_and_present2.abilities[0]
                .contains("Condition::ControlCount(&Filter::YOUR_ARTIFACT, 1)")
            && pump_turn_and_present2.abilities[0].contains("Condition::BattlefieldCount(&COND"),
        "{:?}",
        pump_turn_and_present2.abilities
    );

    let pump_other_spell = read(
        "Name:SpellBarrage\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature.YouCtrl | NumAtt$ +1 | ConditionCheckSVar$ X\n\
         SVar:X:Count$ThisTurnCast_Card.!CastSaSource+Instant+YouCtrl,Card.!CastSaSource+Sorcery+YouCtrl",
    );
    assert!(
        pump_other_spell.abilities[0].contains("Condition::SourceWasCastByYou")
            && pump_other_spell.abilities[0].contains("Filter::INSTANT_OR_SORCERY"),
        "{:?}",
        pump_other_spell.abilities
    );

    let pump_self_and_tgt = read(
        "Name:PairDancers\nManaCost:3 W\nTypes:Creature\nPT:3/3\n\
         A:AB$ Pump | Cost$ 4 | ValidTgts$ Creature.Other | TargetMin$ 0 | TargetMax$ 1 | ThisDefinedAndTgts$ Self | NumAtt$ +2 | NumDef$ +2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigChoice\n\
         SVar:TrigChoice:DB$ Pump | ValidTgts$ Creature.Other+YouCtrl | TargetMin$ 0 | TargetMax$ 1 | ThisDefinedAndTgts$ Self | KWChoice$ First Strike,Lifelink",
    );
    assert!(
        pump_self_and_tgt.abilities[0].contains("Effect::PumpTarget {")
            && pump_self_and_tgt.abilities[0]
                .contains("Effect::PumpFilter { filter: &Filter::This,")
            && pump_self_and_tgt.abilities[1]
                .contains("Effect::ChooseOne { choices: &[Effect::Sequence(&["),
        "{:?}",
        pump_self_and_tgt.abilities
    );

    let pump_valid_self = read(
        "Name:SparkMare\nManaCost:R R\nTypes:Creature\nPT:3/1\n\
         A:AB$ Pump | Cost$ 1 R | ValidCard$ Card.Self | NumAtt$ +1",
    );
    contains(
        &pump_valid_self,
        "Effect::PumpFilter { filter: &Filter::This, controlled_by: None, power: Amount::Fixed(1)",
    );
}

/// The card is another object once it has left the graveyard (CR 400.7), so
/// the move itself says what the permanent gains.
#[test]
fn a_returned_card_gains_its_exile_replacement_as_it_moves() {
    let back = read(
        "Name:Borrowed Time\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouCtrl | SubAbility$ DBAnim\n\
         SVar:DBAnim:DB$ Animate | Defined$ Targeted | Duration$ Permanent | Replacements$ RLeave\n\
         SVar:RLeave:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | ValidCard$ Card.Self | ReplaceWith$ DBEx\n\
         SVar:DBEx:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | Defined$ ReplacedCard",
    );
    contains(&back, "Effect::GraveyardToBattlefieldModified {");
    contains(
        &back,
        "modifiers: &[Modifier::ExileInsteadOfLeavingBattlefield]",
    );
}

#[test]
fn wave28_lane3_soundness_refusal_pins() {
    for bad in [
        // Alchemy Duration$ Perpetual must stay refused.
        "Name:BadPerpetualAnim\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Animate | ValidTgts$ Creature | Power$ 2 | Toughness$ 2 | Duration$ Perpetual",
        // CopyPermanent.DefinedName$ has no DSL primitive and must stay refused.
        "Name:BadDefinedName\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | DefinedName$ Grizzly Bears",
        // Unknown / unreferenced AddSVars$ must stay refused.
        "Name:BadUnreachedAddSVars\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature | AddSVars$ Stray\n\
         SVar:Stray:Count$YourLifeTotal",
        // Dynamic non-X WithCountersAmount$ on CopyPermanent must stay refused.
        "Name:BadDynamicCopyCounter\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature | WithCountersType$ P1P1 | WithCountersAmount$ Y\n\
         SVar:Y:Count$YourLifeTotal",
        // Targeted Clone with ExcludeChosen$ True (without CloneTarget$ Valid) must stay refused.
        "Name:BadExcludeChosenTargeted\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ Clone | ValidTgts$ Creature | Choices$ Creature | ExcludeChosen$ True",
        // Out-of-range Ward (> 10) on Animate must stay refused.
        "Name:BadHighWard\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Keywords$ Ward:11",
        // Dies-only replacement (Destination$ Graveyard) must NOT lower to ExileInsteadOfLeavingBattlefield.
        "Name:BadDiesOnlyRepl\nManaCost:1 W B\nTypes:Instant\n\
         A:SP$ Animate | ValidTgts$ Creature | Replacements$ RDies\n\
         SVar:RDies:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | ReplaceWith$ DBEx\n\
         SVar:DBEx:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | Defined$ ReplacedCard",
        // Multi-zone AnimateAll count without YouOwn must stay refused.
        "Name:BadExileGyNoOwn\nManaCost:4 U\nTypes:Sorcery\n\
         A:SP$ AnimateAll | ValidCards$ Creature.YouCtrl | Power$ X | Toughness$ X\n\
         SVar:X:Count$ValidExile,Graveyard Instant,Sorcery",
        // Non-Instant/Sorcery card using !CastSaSource Instant/Sorcery check must stay refused.
        "Name:BadNonSpellOtherCast\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         A:AB$ Pump | Cost$ G | Defined$ Self | NumAtt$ +1 | ConditionCheckSVar$ X\n\
         SVar:X:Count$ThisTurnCast_Card.!CastSaSource+Instant+YouCtrl,Card.!CastSaSource+Sorcery+YouCtrl",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}
