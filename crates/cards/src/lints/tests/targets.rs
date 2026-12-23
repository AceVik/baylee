//! Sweeps, targets, the controller of a target, and layers.

use super::*;

/// An ability that targets one artifact and animates every artifact.
///
/// This is Karn, the Great Creator's `+1` as it was actually written,
/// reduced to the two fields that were wrong. It is the counter-test for
/// [`no_targeted_ability_sweeps_the_board_instead`]: a sweep over 1365
/// cards that finds nothing proves nothing unless the thing it is
/// looking for would have been found.
#[test]
fn the_lint_catches_the_bug_it_was_written_for() {
    let broken = AbilityDef::Loyalty {
        cost: 1,
        effects: &SWEEP,
        targets: Some(TargetReq::up_to_one(TargetSpec::Object(
            &NONCREATURE_ARTIFACT,
        ))),
        second_targets: None,
        third_targets: None,
    };
    assert!(
        target_reuse(&broken).is_some(),
        "the lint did not see an ability sweeping its own target filter"
    );

    // And the fix — the DSL's way of saying "the target" — passes.
    let fixed = AbilityDef::Loyalty {
        cost: 1,
        effects: &ON_THE_TARGET,
        targets: Some(TargetReq::up_to_one(TargetSpec::Object(
            &NONCREATURE_ARTIFACT,
        ))),
        second_targets: None,
        third_targets: None,
    };
    assert!(
        target_reuse(&fixed).is_none(),
        "`Filter::This` is the target, not a sweep"
    );

    // As does a sweep with no target at all, which is what a wrath is.
    let wrath = AbilityDef::Spell {
        effects: &WRATH,
        targets: None,
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert!(target_reuse(&wrath).is_none(), "a wrath is not a mistake");

    // And a search that looks for the same thing it targets.
    let tutor = AbilityDef::Spell {
        effects: &OTHER_SWEEP,
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert!(
        target_reuse(&tutor).is_none(),
        "two different filters are not a reuse"
    );
}

/// Damage to each creature beside a creature target is the same
/// mistake as the wrath above: "deals 2 damage to target creature"
/// written as a sweep over the target's filter.
#[test]
fn the_lint_reads_a_damage_sweep_as_a_sweep() {
    static BURN_EVERY_ONE: [Effect; 1] = [Effect::damage_each(2, &Filter::CREATURE)];
    let broken = AbilityDef::Spell {
        effects: &BURN_EVERY_ONE,
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert!(
        target_reuse(&broken).is_some(),
        "a damage sweep over the target's own filter went unseen"
    );
}

#[test]
fn conditional_sweep_beside_targeted_effect_is_allowed_but_lone_conditional_sweep_is_caught() {
    use crate::dsl::prelude::*;

    static MONARCH_UPGRADE: [Effect; 1] = [Effect::continuous(
        &Filter::CREATURE,
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
        Duration::UntilEndOfTurn,
    )];
    static ALLOWED_EFFECTS: [Effect; 2] = [
        Effect::PumpTarget {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::CANT_BLOCK,
            duration: Duration::UntilEndOfTurn,
        },
        Effect::IfCondition {
            condition: Condition::IsMonarch(PlayerRel::You),
            then: &MONARCH_UPGRADE,
            otherwise: &[],
        },
    ];
    static LONE_SWEEP: [Effect; 1] = [Effect::IfCondition {
        condition: Condition::IsMonarch(PlayerRel::You),
        then: &MONARCH_UPGRADE,
        otherwise: &[],
    }];
    static DESTROY_AND_SWEEP: [Effect; 2] = [
        Effect::Destroy {
            target: TargetSpec::Object(&Filter::CREATURE),
            no_regen: false,
        },
        Effect::PumpFilter {
            filter: &Filter::CREATURE,
            controlled_by: None,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn,
        },
    ];

    let allowed = AbilityDef::Triggered {
        trigger: Trigger::Attacks(&Filter::This),
        effects: &ALLOWED_EFFECTS,
        targets: Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        third_targets: None,
        zone: TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    assert!(
        target_reuse(&allowed).is_none(),
        "a conditional board-wide upgrade beside PumpTarget is intentional"
    );

    let lone_broken = AbilityDef::Triggered {
        trigger: Trigger::Attacks(&Filter::This),
        effects: &LONE_SWEEP,
        targets: Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        third_targets: None,
        zone: TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    assert_eq!(
        target_reuse(&lone_broken),
        Some(&Filter::CREATURE),
        "a lone conditional sweep without a targeted effect is still caught"
    );

    let sibling_sweep = AbilityDef::Spell {
        effects: &DESTROY_AND_SWEEP,
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert!(
        target_reuse(&sibling_sweep).is_none(),
        "a sibling sweep beside a targeted Destroy is intentional"
    );
}

/// No card in the pool targets one thing and then does it to every
/// thing of that kind.
#[test]
fn no_targeted_ability_sweeps_the_board_instead() {
    let mut wrong = Vec::new();
    for def in crate::all() {
        for ability in def.abilities.iter().chain(
            def.faces
                .iter()
                .flat_map(|f| f.abilities.iter())
                .collect::<Vec<_>>(),
        ) {
            if let Some(filter) = target_reuse(ability) {
                wrong.push(format!("{} sweeps with {filter:?}", def.name()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} card(s) target one object and then affect every object the \
         same filter matches. Inside a continuous effect the DSL spells \
         \"the target\" as `Filter::This`; elsewhere the effect wants a \
         filter of its own.\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The player lint fires on a player target read as the controller of
/// an object, and stays quiet on the targeted player and on an object
/// whose controller is the point.
///
/// The broken half is Ashiok, Dream Render's −1 as it was written,
/// reduced to the one field that was wrong: "target player mills four
/// cards" with the player read as `ControllerOfTarget`.
#[test]
fn the_player_target_lint_catches_ashioks_minus_one() {
    use crate::dsl::effect::{Amount, PlayerRel};

    static MILL_THE_CONTROLLER: [Effect; 1] = [Effect::Mill {
        amount: Amount::Fixed(4),
        target: PlayerRel::ControllerOfTarget,
    }];
    static MILL_THE_CHOSEN: [Effect; 1] = [Effect::Mill {
        amount: Amount::Fixed(4),
        target: PlayerRel::Chosen,
    }];

    let broken = AbilityDef::Loyalty {
        cost: -1,
        effects: &MILL_THE_CONTROLLER,
        targets: Some(TargetReq::one(TargetSpec::AnyPlayer)),
        second_targets: None,
        third_targets: None,
    };
    assert_eq!(
        controller_of_a_player_target(&broken),
        Some(TargetSpec::AnyPlayer),
        "the lint did not see a targeted player read as an object's controller"
    );

    // The fix: `Chosen` is the player the ability targeted.
    let fixed = AbilityDef::Loyalty {
        cost: -1,
        effects: &MILL_THE_CHOSEN,
        targets: Some(TargetReq::one(TargetSpec::AnyPlayer)),
        second_targets: None,
        third_targets: None,
    };
    assert!(
        controller_of_a_player_target(&fixed).is_none(),
        "`PlayerRel::Chosen` is the targeted player"
    );

    // And Path to Exile's shape, where the controller of an object
    // target is exactly who the sentence is about.
    let object = AbilityDef::Loyalty {
        cost: -1,
        effects: &MILL_THE_CONTROLLER,
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        third_targets: None,
    };
    assert!(
        controller_of_a_player_target(&object).is_none(),
        "an object target has a controller to read"
    );
}

/// No ability in the pool targets only a player and then reads the
/// controller of its target.
#[test]
fn no_ability_reads_the_controller_of_a_player_target() {
    let mut wrong = Vec::new();
    let mut seen = 0_usize;
    for def in crate::all() {
        for ability in def.abilities.iter().chain(
            def.faces
                .iter()
                .flat_map(|f| f.abilities.iter())
                .collect::<Vec<_>>(),
        ) {
            if let Some(spec) = controller_of_a_player_target(ability) {
                wrong.push(format!("{} targets {spec:?}", def.name()));
            }
            for branch in branches(ability) {
                if branch.target.is_some_and(can_target_an_object)
                    && reads_controller_of_target(branch.effects)
                {
                    seen += 1;
                }
            }
        }
    }
    // The floor: seventeen branches over sixteen cards read the
    // controller of an object target on 23.09.2026 (Path to Exile, Mana
    // Leak, Ghost Quarter, …; Ertai Resurrected counts twice), and a walk
    // that reached none of them would pass exactly as loudly.
    assert!(
        seen >= 12,
        "only {seen} branch(es) read the controller of an object target; \
         the sweep has gone blind"
    );
    assert!(
        wrong.is_empty(),
        "{} card(s) target a player and then read `PlayerRel::ControllerOfTarget`, \
         which is the controller of an *object* target and names nobody here. \
         \"Target player …\" is `PlayerRel::Chosen`.\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The layer lint fires on a modifier put on the wrong layer, and stays
/// quiet on the same modifier put on the right one.
///
/// Both halves matter. A sweep that finds nothing over 1365 cards is
/// indistinguishable from one that looks at nothing, and a lint that
/// fires on everything would be just as useless.
#[test]
fn the_layer_lint_catches_a_modifier_on_the_wrong_layer() {
    let wrong = AbilityDef::Static(crate::dsl::StaticAbility {
        source_zone: baylee_cards_dsl::ZoneRef::Battlefield,
        layer: Layer::Color,
        filter: Filter::Any,
        modifier: Modifier::AddType(TypeSet::ARTIFACT),
        condition: None,
    });
    let right = AbilityDef::Static(crate::dsl::StaticAbility {
        source_zone: baylee_cards_dsl::ZoneRef::Battlefield,
        layer: Layer::Type,
        filter: Filter::Any,
        modifier: Modifier::AddType(TypeSet::ARTIFACT),
        condition: None,
    });
    assert_eq!(
        layer_fault(&wrong),
        Some((
            Layer::Color,
            Layer::Type,
            Modifier::AddType(TypeSet::ARTIFACT)
        )),
        "a type-changing modifier on layer 5 is the mistake this exists for"
    );
    assert_eq!(layer_fault(&right), None, "layer 4 is where it belongs");

    // And the same through an effect, which is the other half of the
    // pool: 78 of the 108 pairings are `CreateContinuousEffect`.
    let via_effect = AbilityDef::Spell {
        effects: &[Effect::CreateContinuousEffect {
            layer: Layer::Text,
            filter: &Filter::This,
            modifier: Modifier::ModifyPT(1, 1),
            duration: Duration::UntilEndOfTurn,
        }],
        targets: None,
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert_eq!(
        layer_fault(&via_effect),
        Some((Layer::Text, Layer::PtModify, Modifier::ModifyPT(1, 1))),
        "a pump is layer 7c wherever it is written"
    );
}

/// The recursion reaches a continuous effect inside a conditional.
///
/// The pool has exactly one — Jin-Gitaxias's kicked half — so a walker
/// that stopped at the top level would have passed this sweep while
/// being blind to the one card that needed it.
#[test]
fn the_layer_lint_looks_inside_a_conditional() {
    let nested = AbilityDef::Spell {
        effects: &[Effect::IfKicked {
            then: &[Effect::CreateContinuousEffect {
                layer: Layer::Copy,
                filter: &Filter::This,
                modifier: Modifier::AddKeyword(crate::dsl::KeywordSet::FLYING),
                duration: Duration::UntilEndOfTurn,
            }],
            otherwise: &[],
        }],
        targets: None,
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert_eq!(
        layer_fault(&nested).map(|(declared, derived, _)| (declared, derived)),
        Some((Layer::Copy, Layer::Ability)),
        "a granted keyword inside `IfKicked` is still layer 6"
    );
}

/// Every continuous effect in the pool sits on the layer its modifier
/// derives (CR 613.1).
///
/// This is what makes the two-argument
/// [`crate::dsl::static_ability!`] safe: a card states what changes and
/// to what, and the layer follows. A raw literal may still be written,
/// and this is what stops one disagreeing with the macro beside it.
#[test]
fn every_layer_in_the_pool_is_the_one_its_modifier_derives() {
    let mut wrong = Vec::new();
    let mut seen = 0_usize;
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            seen += match ability {
                AbilityDef::Static(_) => 1,
                _ => 0,
            } + branches(ability)
                .into_iter()
                .flat_map(|b| b.effects.iter().flat_map(declared_layers))
                .count();
            if let Some((declared, derived, modifier)) = layer_fault(ability) {
                wrong.push(format!(
                    "{}: {modifier:?} is declared on {declared:?}, derives {derived:?}",
                    def.name()
                ));
            }
        }
    }
    assert!(
        seen > 100,
        "only {seen} layer/modifier pairings found — the walker has gone \
         blind, and an empty sweep proves nothing"
    );
    assert!(
        wrong.is_empty(),
        "{} continuous effect(s) name a layer their modifier does not \
         belong to. The layer is not a card's decision: write \
         `static_ability!(filter, modifier)` and let `Modifier::layer` \
         answer.\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A size counted by an amount that asks for a size is caught, however deep
/// the count holds it, and no card of the pool states one.
#[test]
fn a_size_is_counted_by_nothing_that_asks_for_a_size() {
    use crate::dsl::effect::{Amount, ZoneSel};
    use crate::dsl::static_ability::PtCount;
    static STRONG: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtLeast(4)]);
    static MANY: Amount = Amount::CountOf {
        filter: &Filter::CREATURE,
        zone: ZoneSel::Battlefield,
    };
    static STRONG_ONES: Amount = Amount::CountOf {
        filter: &STRONG,
        zone: ZoneSel::Battlefield,
    };
    static POWERS: Amount = Amount::TotalPowerAmong(&Filter::CREATURE);
    static DEEP: PtCount = PtCount::Twice(&PtCount::Of(&POWERS));
    let sized = |count| {
        AbilityDef::Static(crate::dsl::StaticAbility {
            source_zone: baylee_cards_dsl::ZoneRef::Battlefield,
            layer: Layer::PtCda,
            filter: Filter::This,
            modifier: Modifier::ModifyPTByCount(count),
            condition: None,
        })
    };
    let fault = |count| counted_size_fault(&sized(count));
    assert_eq!(fault(PtCount::Of(&MANY)), None);
    assert_eq!(fault(PtCount::YouControl(&STRONG)), None, "not an amount");
    assert_eq!(fault(PtCount::Of(&STRONG_ONES)), Some(&STRONG_ONES));
    assert_eq!(
        fault(PtCount::Sum(&PtCount::Fixed(1), &DEEP)),
        Some(&POWERS)
    );
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            assert_eq!(counted_size_fault(ability), None, "{}", def.name());
        }
    }
}

#[test]
fn divided_counters_beside_team_pump_is_allowed_but_lone_team_pump_is_caught() {
    use crate::dsl::prelude::*;

    static DIVIDED_AND_PUMP: [Effect; 2] = [
        Effect::PutCountersDivided {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(4),
        },
        Effect::PumpFilter {
            filter: &Filter::YOUR_CREATURE,
            controlled_by: None,
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::VIGILANCE,
            duration: Duration::UntilEndOfTurn,
        },
    ];
    static LONE_TEAM_PUMP: [Effect; 1] = [Effect::PumpFilter {
        filter: &Filter::YOUR_CREATURE,
        controlled_by: None,
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }];
    let allowed = AbilityDef::Spell {
        effects: &DIVIDED_AND_PUMP,
        targets: Some(TargetReq::up_to(
            TargetSpec::Object(&Filter::YOUR_CREATURE),
            4,
        )),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert!(
        target_reuse(&allowed).is_none(),
        "a team pump following divided counters uses both Clauses legitimately"
    );

    let broken = AbilityDef::Spell {
        effects: &LONE_TEAM_PUMP,
        targets: Some(TargetReq::up_to(
            TargetSpec::Object(&Filter::YOUR_CREATURE),
            4,
        )),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    assert_eq!(
        target_reuse(&broken),
        Some(&Filter::YOUR_CREATURE),
        "a lone sweep without divided counters is still caught"
    );
}

/// Every target somebody else than the controller names is one the engine
/// asks them for. Preacher and The Abyss are why the sweep finds any.
#[test]
fn every_target_is_asked_of_who_names_it() {
    let (mut wrong, mut found) = (Vec::new(), 0_usize);
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|face| face.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            if let AbilityDef::Triggered {
                targets,
                second_targets,
                ..
            }
            | AbilityDef::Activated {
                targets,
                second_targets,
                ..
            } = ability
            {
                found += [targets, second_targets]
                    .into_iter()
                    .flatten()
                    .filter(|req| req.chooser == baylee_cards_dsl::TargetChooser::Opponent)
                    .count();
            }
            if let Some(fault) = chooser_fault(ability) {
                wrong.push(format!("{} {fault}", def.name()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(found >= 2, "only {found} targets of an opponent's choice");
}

/// The sweep above passes, and this shows passing means something.
#[test]
fn a_chooser_fault_fires_on_each_bad_shape() {
    const ONE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));
    const THEIRS: TargetReq = TargetReq::one(TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE));
    static NOTHING: &[Effect] = &[];
    let trigger = |targets, second_targets| AbilityDef::Triggered {
        trigger: crate::dsl::ability::Trigger::ETB,
        zone: crate::dsl::ability::TriggerZone::Battlefield,
        effects: NOTHING,
        targets: Some(targets),
        second_targets,
        third_targets: None,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    let loyalty = |targets| AbilityDef::Loyalty {
        cost: 1,
        effects: NOTHING,
        targets: Some(targets),
        second_targets: None,
        third_targets: None,
    };
    for (ability, faulty) in [
        (trigger(ONE.chosen_by_opponent(), None), false),
        (trigger(THEIRS.chosen_by_opponent(), None), true),
        (trigger(ONE, Some(ONE.chosen_by_opponent())), true),
        (trigger(ONE, Some(ONE.chosen_by_event_player())), false),
        (
            trigger(ONE, Some(ONE.chosen_by_first_targets_controller())),
            false,
        ),
        (
            trigger(ONE.chosen_by_first_targets_controller(), None),
            true,
        ),
        (loyalty(ONE), false),
        (loyalty(ONE.chosen_by_opponent()), true),
    ] {
        assert_eq!(chooser_fault(&ability).is_some(), faulty, "{ability:?}");
    }
}
