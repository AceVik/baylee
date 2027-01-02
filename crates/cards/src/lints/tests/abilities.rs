//! Continuous relations, mana abilities, divisions, modes, choices,
//! reflexives, grants and tokens.

use super::*;

/// A player relation a continuous effect carries is one the game state
/// can answer on its own.
///
/// `DrawLimitPerTurn` and `CantLoseLife` say whose draws or whose life,
/// relative to the effect's controller, and the engine reads them with
/// no resolution in hand (`GameState::draw_limit`,
/// `GameState::cant_lose_life`). `Chosen` and `ControllerOfTarget` are
/// answered only by a resolution, so there they name nobody: the effect
/// would be registered and limit no one. The match on the relation is
/// exhaustive so that a new relation has to be sorted into one side.
fn continuous_player_rel(modifier: Modifier) -> Option<crate::dsl::effect::PlayerRel> {
    match modifier {
        Modifier::DrawLimitPerTurn { who, .. }
        | Modifier::SpellCastLimitPerTurn { who, .. }
        | Modifier::MatchingSpellCastLimitPerTurn { who, .. }
        | Modifier::LifeTotalCantChange { who }
        | Modifier::Rule(
            crate::dsl::StaticRule::CantSearchLibraries { who }
            | crate::dsl::StaticRule::ExtraLandPlays { who, .. },
        )
        | Modifier::PlayerProtectionFromEverything { who }
        | Modifier::CantLoseLife { who }
        | Modifier::NoLossForZeroLife { who }
        | Modifier::LifeGainDrawsInstead { who }
        | Modifier::LifeGainNoLifeInstead { who }
        | Modifier::PlayersCantGainLife(who)
        | Modifier::CantBeAttackedExceptBy { who, .. }
        | Modifier::SkipUntapStep { who }
        | Modifier::UntapAtMost { who, .. }
        | Modifier::ReplacePlayerDamage {
            recipients: who, ..
        }
        | Modifier::DamageLifeLossFloor { players: who, .. }
        | Modifier::PreventNoncombatDamageToPlayers { who, .. }
        | Modifier::MultiplyDamageFrom {
            recipients:
                crate::dsl::DamageRecipients::Players(who)
                | crate::dsl::DamageRecipients::PlayersOrTheirPermanents(who),
            ..
        }
        | Modifier::AddDamageFrom {
            recipients:
                crate::dsl::DamageRecipients::Players(who)
                | crate::dsl::DamageRecipients::PlayersOrTheirPermanents(who),
            ..
        } => Some(who),
        _ => None,
    }
}

#[test]
fn a_continuous_player_relation_is_one_the_state_can_answer() {
    use crate::dsl::effect::PlayerRel;
    let mut wrong = Vec::new();
    let mut seen = 0_usize;
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            let printed = match ability {
                AbilityDef::Static(sa) => vec![(true, sa.modifier)],
                _ => Vec::new(),
            };
            let granted = branches(ability)
                .into_iter()
                .flat_map(|b| b.effects.iter().flat_map(declared_layers))
                .map(|(_, modifier)| (false, modifier));
            for (is_printed, modifier) in printed.into_iter().chain(granted) {
                let Some(who) = continuous_player_rel(modifier) else {
                    continue;
                };
                seen += 1;
                let answerable = match who {
                    PlayerRel::You
                    | PlayerRel::Opponent
                    | PlayerRel::EachOpponent
                    | PlayerRel::EachPlayer
                    | PlayerRel::ActivePlayer
                    | PlayerRel::EachOtherPlayer
                    | PlayerRel::MostLifeOrTied
                    | PlayerRel::LeastLifeOrTied
                    | PlayerRel::MostLife
                    | PlayerRel::NonactivePlayers
                    | PlayerRel::PlayerToYourRight => true,
                    PlayerRel::OwnerOfSource
                    | PlayerRel::ControllerOfAttached
                    | PlayerRel::EnchantedPlayer
                    | PlayerRel::ChosenBySource
                    | PlayerRel::SecondChosenBySource => {
                        !matches!(modifier, Modifier::CantBeAttackedExceptBy { .. })
                    }
                    PlayerRel::Chosen
                    | PlayerRel::DefendingPlayer
                    | PlayerRel::ControllerOfTarget
                    | PlayerRel::TargetPlayerOrController
                    | PlayerRel::FirstTargetPlayerOrController
                    | PlayerRel::SecondTargetPlayerOrController
                    | PlayerRel::ThirdTargetPlayerOrController
                    | PlayerRel::RememberedController
                    | PlayerRel::RememberedOwner
                    | PlayerRel::RememberedPlayer
                    | PlayerRel::RememberedOpponent
                    | PlayerRel::UnrememberedPlayer
                    | PlayerRel::ControllerOfEvent
                    | PlayerRel::DamagedPlayer
                    | PlayerRel::EventPlayer
                    | PlayerRel::YouAndTargetOpponent => {
                        !is_printed
                            && matches!(
                                modifier,
                                Modifier::SpellCastLimitPerTurn { .. }
                                    | Modifier::MatchingSpellCastLimitPerTurn { .. }
                                    | Modifier::PlayerProtectionFromEverything { .. }
                                    | Modifier::PlayersCantGainLife(_)
                                    | Modifier::PreventNoncombatDamageToPlayers { .. }
                                    | Modifier::MultiplyDamageFrom { .. }
                                    | Modifier::AddDamageFrom { .. }
                            )
                    }
                    PlayerRel::Recipient
                    | PlayerRel::GiftRecipient
                    | PlayerRel::OwnerOfEvent
                    | PlayerRel::OwnerOfTarget
                    | PlayerRel::OtherOpponents => false,
                };
                if !answerable {
                    wrong.push(format!("{}: {modifier:?}", def.name()));
                }
            }
        }
    }
    // Spirit of the Labyrinth and Everybody Lives!, 2026-09-24: one
    // through each door, a printed static and a spell's grant.
    assert!(
        seen >= 2,
        "only {seen} player relations found on continuous effects — the \
         walker has gone blind"
    );
    assert!(
        wrong.is_empty(),
        "{} continuous effect(s) name a player only a resolution can \
         answer, so they would apply to nobody:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// `ChooseCards` identifies a complete life-gain replacement by its public
/// source. One source must not hide both the no-life and draw-cards choices
/// behind an indistinguishable answer, whether printed or granted. Separate
/// sources such as Lich and Sulfuric Vortex remain a meaningful choice.
#[test]
fn competing_life_gain_replacements_have_unambiguous_sources() {
    let mut wrong = Vec::new();
    let mut seen = 0_usize;
    for def in crate::all() {
        let mut no_life = false;
        let mut draw_cards = false;
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            let printed = match ability {
                AbilityDef::Static(sa) => vec![sa.modifier],
                _ => Vec::new(),
            };
            let granted = branches(ability)
                .into_iter()
                .flat_map(|b| b.effects.iter().flat_map(declared_layers))
                .map(|(_, modifier)| modifier);
            for modifier in printed.into_iter().chain(granted) {
                match modifier {
                    Modifier::LifeGainNoLifeInstead { .. } => no_life = true,
                    Modifier::LifeGainDrawsInstead { .. } => draw_cards = true,
                    _ => {}
                }
            }
        }
        seen += usize::from(no_life || draw_cards);
        if no_life && draw_cards {
            wrong.push(def.name());
        }
    }
    assert_eq!(seen, 2, "Lich and Sulfuric Vortex must both be inspected");
    assert!(
        wrong.is_empty(),
        "sources with indistinguishable life-gain replacement choices: {}",
        wrong.join(", ")
    );
}

/// A mana ability is an activated ability that **could** add mana and
/// does not target (CR 605.1a).
///
/// The flag is not decoration: an ability marked `mana_ability` does not
/// use the stack and cannot be responded to, and one that is not marked
/// does. Both directions of the mistake are silent — a mana ability that
/// forgot the flag merely feels slow, and a non-mana ability that claims
/// it skips a window the rules guarantee — and nothing else in the suite
/// reads either as a bug.
///
/// Damage/life riders do not exclude a mana ability. Library movement
/// does: Chromatic Sphere now belongs on the stack under CR 605.1a.
#[test]
fn mana_abilities_meet_all_current_activation_criteria() {
    let mut wrong = Vec::new();
    let mut seen = 0_usize;
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            if matches!(
                ability,
                AbilityDef::Activated { .. }
                    | AbilityDef::ActivatedConditional { .. }
                    | AbilityDef::ModalActivated { .. }
            ) {
                seen += 1;
            }
            if let Some(fault) = mana_ability_fault(ability) {
                wrong.push(format!("{} {fault}", def.name()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} ability/abilities disagree with CR 605.1:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // The floor: a sweep that inspected nothing is indistinguishable
    // from one that found nothing, and the pool has four hundred lands
    // in it.
    assert!(
        seen > 300,
        "only {seen} activated abilities were looked at; the sweep is not reaching the pool"
    );
}

/// Every damage division in the pool sits where the engine asks it: a
/// top-level op of a targeting triggered ability, with no more targets
/// than damage (CR 601.2d). Fury is why the sweep exists; a walk that
/// found no division has stopped reaching it.
#[test]
fn every_divided_damage_has_an_announcement_stage() {
    let (mut wrong, mut found) = (Vec::new(), 0_usize);
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            found += resolving_lists(ability)
                .iter()
                .map(|(effects, _, _)| divisions_in(effects))
                .sum::<usize>();
            if let Some(fault) = division_fault(ability) {
                wrong.push(format!("{} {fault}", def.name()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(found >= 1, "no division found, and Fury prints one");
}

/// The sweep above passes, and this shows passing means something: each
/// shape the rule refuses is reported, and Fury's is not.
#[test]
#[allow(clippy::too_many_lines)] // a table of shapes
fn a_division_fault_fires_on_each_bad_shape() {
    use crate::dsl::ability::Trigger;
    const DIVIDE: &[Effect] = &[Effect::DealDamageDivided {
        amount: baylee_cards_dsl::DivisionAmount::Fixed(4),
    }];
    const IN_A_MAY: &[Effect] = &[Effect::MayDo { effects: DIVIDE }];
    const IN_A_LOOP: &[Effect] = &[Effect::ForEachPlayer {
        players: crate::dsl::effect::PlayerRel::EachPlayer,
        effects: DIVIDE,
    }];
    // "It deals 4 damage divided …. If this spell was kicked, 2 instead", and
    // a kicked spell that would do both.
    const KICKED: [&[Effect]; 2] = {
        const TWO: &[Effect] = &[Effect::DealDamageDivided {
            amount: baylee_cards_dsl::DivisionAmount::Fixed(2),
        }];
        const FOUR: Effect = Effect::DealDamageDivided {
            amount: baylee_cards_dsl::DivisionAmount::Fixed(4),
        };
        [
            &[Effect::IfKicked {
                then: TWO,
                otherwise: DIVIDE,
            }],
            &[
                FOUR,
                Effect::IfKicked {
                    then: TWO,
                    otherwise: &[],
                },
            ],
        ]
    };
    const TWICE: &[Effect] = &[
        Effect::DealDamageDivided {
            amount: baylee_cards_dsl::DivisionAmount::Fixed(2),
        },
        Effect::DealDamageDivided {
            amount: baylee_cards_dsl::DivisionAmount::Fixed(2),
        },
    ];
    const LAST_POWER: &[Effect] = &[Effect::DealDamageDivided {
        amount: baylee_cards_dsl::DivisionAmount::Counted(&baylee_cards_dsl::Amount::SourcePower),
    }];
    const TOO_LATE: &[Effect] = &[Effect::DealDamageDivided {
        amount: baylee_cards_dsl::DivisionAmount::Counted(&baylee_cards_dsl::Amount::TargetPower),
    }];
    const LATER: [&[Effect]; 2] = {
        const fn when_you_do(max: u8) -> Effect {
            Effect::ReflexiveTrigger {
                when: baylee_cards_dsl::ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: Some(TargetReq::up_to(TargetSpec::AnyTarget, max)),
                remember: baylee_cards_dsl::TriggerRemember::None,
                effects: DIVIDE,
            }
        }
        [&[when_you_do(4)], &[when_you_do(5)]]
    };
    // A division of its own, before a later trigger that makes another.
    const BEFORE_LATER: &[Effect] = &[
        Effect::DealDamageDivided {
            amount: baylee_cards_dsl::DivisionAmount::Fixed(4),
        },
        Effect::ReflexiveTrigger {
            when: baylee_cards_dsl::ReflexiveWhen::Always,
            once: true,
            condition: None,
            targets: None,
            remember: baylee_cards_dsl::TriggerRemember::None,
            effects: LATER[0],
        },
    ];
    let one_each = Some(
        TargetReq::one(TargetSpec::Object(&Filter::CREATURE))
            .with_constraint(baylee_cards_dsl::TargetConstraint::OnePerPlayer),
    );
    let targets = |max| {
        Some(TargetReq::up_to(
            TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER),
            max,
        ))
    };
    let trigger = |effects, targets| AbilityDef::Triggered {
        trigger: Trigger::ETB,
        effects,
        targets,
        second_targets: None,
        third_targets: None,
        zone: baylee_cards_dsl::TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    assert_eq!(division_fault(&trigger(DIVIDE, targets(4))), None);
    assert_eq!(
        division_fault(&AbilityDef::Spell {
            effects: DIVIDE,
            targets: targets(4),
            second_targets: None,
            third_targets: None,
            condition: None,
        }),
        None
    );
    // Players take a share of a trigger's division as permanents do, and a
    // counted total is one only the game knows.
    let any = |min| {
        Some(TargetReq {
            min,
            ..TargetReq::up_to(TargetSpec::AnyTarget, 4)
        })
    };
    assert_eq!(division_fault(&trigger(DIVIDE, any(1))), None);
    assert_eq!(division_fault(&trigger(LAST_POWER, any(0))), None);
    // "When you do, it deals 4 damage divided …": the trigger that is put on
    // the stack later has the targets.
    assert_eq!(division_fault(&trigger(LATER[0], None)), None);
    assert_eq!(division_fault(&trigger(BEFORE_LATER, targets(4))), None);
    // What stands behind a "you may" or a kicker is announced all the same.
    assert_eq!(division_fault(&trigger(IN_A_MAY, targets(4))), None);
    assert_eq!(division_fault(&trigger(KICKED[0], targets(2))), None);
    for (shape, ability) in [
        (
            "among more later targets than damage",
            trigger(LATER[1], None),
        ),
        (
            "of an amount no target answers yet",
            trigger(TOO_LATE, any(0)),
        ),
        ("of what may be nothing", trigger(LAST_POWER, any(1))),
        ("no targets", trigger(DIVIDE, None)),
        ("no targets, before others", trigger(BEFORE_LATER, None)),
        ("one target of each player", trigger(DIVIDE, one_each)),
        ("more targets than damage", trigger(DIVIDE, targets(5))),
        ("inside a loop", trigger(IN_A_LOOP, targets(4))),
        ("beside a kicked one", trigger(KICKED[1], targets(2))),
        (
            "of less when kicked than it has targets",
            trigger(KICKED[0], targets(4)),
        ),
        ("twice", trigger(TWICE, targets(2))),
    ] {
        assert!(
            division_fault(&ability).is_some(),
            "a division {shape} was not reported"
        );
    }
}

/// "Destroy target artifact. Distribute three counters among up to three other
/// target creatures": the second targets of a trigger share a division of
/// their own, and nothing else does.
#[test]
fn a_division_among_second_targets_is_judged_by_their_number() {
    use crate::dsl::ability::Trigger;
    const SECOND: &[Effect] = &[Effect::WithSecondTarget(COUNTERS)];
    const COUNTERS: &[Effect] = &[Effect::PutCountersDivided {
        kind: baylee_cards_dsl::CounterKind::P1P1,
        amount: baylee_cards_dsl::Amount::Fixed(3),
    }];
    let creatures = |max| Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), max));
    let one = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)));
    let second = |targets, second_targets| AbilityDef::Triggered {
        trigger: Trigger::ETB,
        effects: SECOND,
        targets,
        second_targets,
        third_targets: None,
        zone: baylee_cards_dsl::TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    assert_eq!(division_fault(&second(one, creatures(3))), None);
    for (shape, ability) in [
        ("among too many second targets", second(one, creatures(4))),
        ("among no second targets", second(one, None)),
        (
            "beside several first targets",
            second(creatures(2), creatures(3)),
        ),
        (
            "among a spell's second targets",
            AbilityDef::Spell {
                effects: SECOND,
                targets: one,
                second_targets: creatures(3),
                third_targets: None,
                condition: None,
            },
        ),
    ] {
        assert!(
            division_fault(&ability).is_some(),
            "a division {shape} was not reported"
        );
    }
}

/// Every modal spell in the pool can be cast the way it prints: one
/// mode with at most its own replacement cost, or several (CR 700.2d)
/// with costs added to the card's and at most two instances of the
/// word "target" between them. The three cards that choose several
/// (Farewell, Final Showdown, Three Steps Ahead) are why the sweep
/// exists; a walk that found fewer has stopped reaching them.
#[test]
fn every_modal_spell_chooses_its_modes_the_way_the_engine_casts_them() {
    let (mut wrong, mut several) = (Vec::new(), 0_usize);
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            if let AbilityDef::ModalSpell { choose, .. } = ability
                && !choose.is_one()
            {
                several += 1;
            }
            if let Some(fault) = modes_fault(ability) {
                wrong.push(format!("{} {fault}", def.name()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(several >= 3, "only {several} spells choose several modes");
}

/// The sweep above passes, and this shows passing means something: each
/// shape the rule refuses is reported, and Three Steps Ahead's is not.
#[test]
fn a_modes_fault_fires_on_each_bad_shape() {
    use crate::dsl::ModeCount;
    use baylee_core::mana::ManaCost;
    const CREATURE: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)));
    const PLAYER: Option<TargetReq> = Some(TargetReq::one(TargetSpec::AnyPlayer));
    const DRAW: &[Effect] = &[Effect::draw(1)];
    let mode = |targets, cost_override, additional_cost| SpellMode {
        effects: DRAW,
        targets,
        second_targets: None,
        cost_override,
        additional_cost,
        escalate: false,
        pawprints: 0,
    };
    let one = Some(const { ManaCost::parse("{1}") });
    let spell = |choose, modes: &'static [SpellMode]| AbilityDef::ModalSpell { modes, choose };
    let leak = |modes: Vec<SpellMode>| -> &'static [SpellMode] { Vec::leak(modes) };
    for valid in [
        spell(
            ModeCount::ONE,
            leak(vec![mode(PLAYER, None, one), mode(CREATURE, None, one)]),
        ),
        spell(
            ModeCount::ONE_OR_MORE,
            leak(vec![
                mode(PLAYER, None, one),
                mode(CREATURE, None, one),
                mode(None, None, one),
            ]),
        ),
        spell(
            ModeCount::ONE_OR_MORE,
            leak(vec![mode(CREATURE, None, None); 3]),
        ),
        spell(
            ModeCount::ONE_OR_MORE,
            leak(vec![mode(CREATURE, None, None), mode(PLAYER, None, None)]),
        ),
        spell(
            ModeCount::ONE_OR_MORE,
            leak(vec![
                SpellMode {
                    second_targets: CREATURE,
                    ..mode(CREATURE, None, None)
                },
                mode(None, None, None),
            ]),
        ),
    ] {
        assert_eq!(modes_fault(&valid), None);
    }
    for (shape, ability) in [
        (
            "choosing none",
            spell(
                ModeCount { min: 0, max: 0 },
                leak(vec![mode(None, None, None)]),
            ),
        ),
        (
            "choosing more than it prints",
            spell(ModeCount::TWO, leak(vec![mode(None, None, None)])),
        ),
        (
            "a mode that replaces the cost and adds to it",
            spell(ModeCount::ONE, leak(vec![mode(None, one, one)])),
        ),
        (
            "an overload among several",
            spell(
                ModeCount::ONE_OR_MORE,
                leak(vec![mode(None, one, None), mode(None, None, None)]),
            ),
        ),
        (
            "nine modes",
            spell(
                ModeCount::ONE_OR_MORE,
                leak(vec![mode(None, None, None); 9]),
            ),
        ),
    ] {
        assert!(
            modes_fault(&ability).is_some(),
            "a modal spell with {shape} was not reported"
        );
    }
}

/// Every "choose a permanent you control, then …" in the pool does
/// something to it without stopping to ask, which is what keeps the
/// choice in hand while it happens. Final Showdown is why the sweep
/// exists.
#[test]
fn every_chosen_permanent_keeps_its_choice() {
    let (mut wrong, mut found) = (Vec::new(), 0_usize);
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            for (effects, _, _) in resolving_lists(ability) {
                let mut seen = 0_usize;
                Effect::walk(effects, &mut seen, &mut |effect| {
                    if matches!(effect, Effect::ChooseYoursThen { .. }) {
                        found += 1;
                    }
                });
                if let Some(fault) = chosen_then_fault(effects) {
                    wrong.push(format!("{} {fault}", def.name()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(
        found >= 1,
        "no chosen permanent found, and Final Showdown prints one"
    );
}

/// And the rule refuses what it says it refuses.
#[test]
fn a_chosen_then_fault_fires_on_each_bad_shape() {
    const GAINS: &[Effect] = &[Effect::CreateContinuousEffect {
        layer: Layer::Ability,
        filter: &Filter::This,
        modifier: Modifier::LoseAllAbilities,
        duration: Duration::UntilEndOfTurn,
    }];
    const FINE: &[Effect] = &[Effect::ChooseYoursThen {
        filter: &Filter::CREATURE,
        then: GAINS,
    }];
    const EMPTY: &[Effect] = &[Effect::ChooseYoursThen {
        filter: &Filter::CREATURE,
        then: &[],
    }];
    const ASKS: &[Effect] = &[Effect::ChooseYoursThen {
        filter: &Filter::CREATURE,
        then: &[Effect::MayDo { effects: GAINS }],
    }];
    const NESTED: &[Effect] = &[Effect::IfKicked {
        then: ASKS,
        otherwise: &[],
    }];
    assert_eq!(chosen_then_fault(FINE), None);
    for (shape, effects) in [("empty", EMPTY), ("asking", ASKS), ("nested", NESTED)] {
        assert!(
            chosen_then_fault(effects).is_some(),
            "a chosen permanent's {shape} list was not reported"
        );
    }
}

/// Every "each player may …" in the pool, printed or granted, keeps the
/// answers for the instructions that follow.
#[test]
fn every_player_asked_is_remembered() {
    let mut wrong = Vec::new();
    let mut read = 0_usize;
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            for (effects, _, _) in resolving_lists(ability) {
                read += 1;
                if let Some(fault) = asked_players_fault(effects) {
                    wrong.push(format!("{} {fault}", def.name()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(read > 1000, "only {read} lists read");
}

/// And the rule refuses what it says it refuses.
#[test]
fn an_answer_nobody_keeps_is_reported() {
    const ASK: Effect = Effect::AskPlayers {
        players: crate::dsl::effect::PlayerRel::EachPlayer,
        needs: crate::dsl::effect::AskNeeds::Nothing,
    };
    const DRAWS: &[Effect] = &[Effect::draw(1)];
    const KEPT: &[Effect] = &[Effect::CaptureAffected {
        first: &[ASK],
        then: DRAWS,
    }];
    const ALONE: &[Effect] = &[ASK, Effect::draw(1)];
    const TOO_LATE: &[Effect] = &[Effect::CaptureAffected {
        first: DRAWS,
        then: &[ASK],
    }];
    const UNUSED: &[Effect] = &[Effect::CaptureAffected {
        first: &[ASK],
        then: &[],
    }];
    const NESTED: &[Effect] = &[Effect::IfKicked {
        then: ALONE,
        otherwise: &[],
    }];
    assert_eq!(asked_players_fault(KEPT), None);
    for (shape, effects) in [
        ("alone", ALONE),
        ("asked too late", TOO_LATE),
        ("with nothing behind it", UNUSED),
        ("nested", NESTED),
    ] {
        assert!(
            asked_players_fault(effects).is_some(),
            "a question {shape} was not reported"
        );
    }
}

/// Every reflexive trigger in the pool sits where the engine can read its
/// action back (CR 603.12). That place is the last op of a list that
/// resolves off the stack, directly after the sacrifice it names, with
/// nothing before it that could move the source.
///
/// Every door is read, for the reason
/// `no_granted_ability_breaks_the_rule_a_printed_one_is_held_to` gives:
/// printed, granted by a static, granted by a resolving effect, granted
/// by a copy clause, and printed on a token. The floor counts the lists
/// read through each door rather than the reflexives found, because a
/// count of found reflexives clears itself as soon as the pool holds
/// enough of one shape. The reflexive floor sits beside it. The six cards
/// that print "when you do" are why the sweep exists, and a walk that
/// found none of them has stopped reaching them.
#[test]
fn every_reflexive_sits_where_it_can_trigger() {
    let mut wrong = Vec::new();
    let mut doors = [0_usize; 4];
    let (mut token_lists, mut reflexives) = (0_usize, 0_usize);
    let mut read = |name: &str, ability: &AbilityDef, counts: &mut dyn FnMut(Door)| {
        for (effects, on_the_stack, door) in resolving_lists(ability) {
            counts(door);
            reflexives += reflexives_in(effects);
            if let Some(fault) = reflexive_fault_in(effects, on_the_stack) {
                wrong.push(format!("{name} {fault}"));
            }
        }
    };
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            read(def.name(), ability, &mut |door| doors[door as usize] += 1);
        }
    }
    for token in crate::tokens::ALL {
        for ability in token.abilities {
            read(token.name, ability, &mut |_| token_lists += 1);
        }
    }
    assert!(
        wrong.is_empty(),
        "{} reflexive trigger(s) the engine would read wrongly:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(
        reflexives >= 6,
        "only {reflexives} reflexive trigger(s) found, and six cards print one"
    );
    assert!(
        doors.iter().all(|n| *n >= 1) && token_lists >= 1,
        "lists read per door: printed {}, static grant {}, effect grant {}, \
         copy grant {}, token {token_lists}. A nought is a door the sweep \
         stopped reaching",
        doors[Door::Printed as usize],
        doors[Door::Static as usize],
        doors[Door::Effect as usize],
        doors[Door::Copy as usize],
    );
}

/// The sweep above passes, and this test shows that passing means
/// something. Every misplacement the rule forbids is written once and
/// has to be reported. Both correct shapes, the fetch land's and Eden's,
/// have to pass.
#[test]
fn a_reflexive_fault_fires_on_each_bad_shape() {
    use crate::dsl::effect::{Amount, PlayerRel};
    const BODY: &[Effect] = &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }];
    const REFLEX: Effect = Effect::Reflexive {
        when: ReflexiveEvent::SacrificedThis,
        effects: BODY,
        target: None,
    };
    const SACRIFICE: &[Effect] = &[Effect::SacrificeSelf];
    const DRAW: Effect = Effect::DrawCards {
        amount: Amount::Fixed(1),
    };
    const MILL: Effect = Effect::Mill {
        amount: Amount::Fixed(2),
        target: PlayerRel::You,
    };
    static FETCH: [Effect; 2] = [Effect::SacrificeSelf, REFLEX];
    static EDEN: [Effect; 3] = [MILL, Effect::MayDo { effects: SACRIFICE }, REFLEX];
    static NOT_LAST: [Effect; 3] = [Effect::SacrificeSelf, REFLEX, DRAW];
    static BETWEEN: [Effect; 3] = [Effect::SacrificeSelf, DRAW, REFLEX];
    static IN_A_MAY: [Effect; 1] = [Effect::MayDo { effects: &FETCH }];
    static IN_A_REFLEX: [Effect; 2] = [
        Effect::SacrificeSelf,
        Effect::Reflexive {
            when: ReflexiveEvent::SacrificedThis,
            effects: &FETCH,
            target: None,
        },
    ];
    static PREFIX: [Effect; 3] = [DRAW, Effect::SacrificeSelf, REFLEX];
    const EXILED: Effect = Effect::Reflexive {
        when: ReflexiveEvent::ExiledThis,
        effects: BODY,
        target: None,
    };
    static BALROG: [Effect; 2] = [
        Effect::MayDo {
            effects: &[Effect::ExileSource],
        },
        EXILED,
    ];
    static EXILED_AFTER_A_SACRIFICE: [Effect; 2] = [Effect::SacrificeSelf, EXILED];
    static ALONE: [Effect; 1] = [REFLEX];
    static GRANT: [Effect; 1] = [Effect::CreateContinuousEffect {
        layer: Layer::Ability,
        filter: &Filter::This,
        modifier: Modifier::GrantActivated {
            cost: Cost::TAP,
            effects: &FETCH,
            mana_ability: true,
        },
        duration: Duration::UntilEndOfTurn,
    }];

    assert_eq!(reflexive_fault_in(&FETCH, true), None);
    assert_eq!(reflexive_fault_in(&EDEN, true), None);
    assert_eq!(reflexive_fault_in(&BALROG, true), None);

    for (shape, list) in [
        ("not last", &NOT_LAST[..]),
        ("an op between the action and it", &BETWEEN[..]),
        ("inside a may", &IN_A_MAY[..]),
        ("inside another reflexive", &IN_A_REFLEX[..]),
        ("an unlisted op before the action", &PREFIX[..]),
        ("no action at all", &ALONE[..]),
        (
            "waiting for an exile after a sacrifice",
            &EXILED_AFTER_A_SACRIFICE[..],
        ),
    ] {
        assert!(
            reflexive_fault_in(list, true).is_some(),
            "a reflexive trigger {shape} was not reported"
        );
    }
    assert!(
        reflexive_fault_in(&FETCH, false).is_some(),
        "a reflexive trigger in a mana ability was not reported"
    );

    // Through a door: a granted mana ability, written inside the effect
    // list of an ordinary trigger.
    let granting = AbilityDef::Triggered {
        trigger: crate::dsl::ability::Trigger::ETB,
        effects: &GRANT,
        targets: None,
        second_targets: None,
        third_targets: None,
        zone: baylee_cards_dsl::TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    let faults: Vec<_> = resolving_lists(&granting)
        .into_iter()
        .filter_map(|(effects, on_the_stack, _)| reflexive_fault_in(effects, on_the_stack))
        .collect();
    assert_eq!(
        faults.len(),
        1,
        "the granted mana ability is read: {faults:?}"
    );
}

#[test]
fn copiable_exception_walk_reports_invalid_mana_abilities() {
    static BAD: AbilityDef = AbilityDef::Activated {
        cost: crate::dsl::cost::Cost::FREE,
        effects: &[
            Effect::SacrificeSelf,
            Effect::Reflexive {
                when: ReflexiveEvent::SacrificedThis,
                effects: &[Effect::GainLife {
                    amount: crate::dsl::effect::Amount::Fixed(1),
                }],
                target: None,
            },
        ],
        targets: None,
        second_targets: None,
        third_targets: None,
        mana_ability: true,
        zone: crate::dsl::ability::ActivationZone::Battlefield,
        timing: crate::dsl::ability::ActivationTiming::InstantSpeed,
        limit: crate::dsl::ability::ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    };
    static MODS: [crate::dsl::ability::CopyMod; 1] =
        [crate::dsl::ability::CopyMod::GrantAbility(&BAD)];
    let copy = AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&Filter::CREATURE),
        mods: &MODS,
    };
    let granted = copiable_grants(&copy);
    assert_eq!(granted.len(), 1);
    assert!(mana_ability_fault(granted[0]).is_some());
    assert!(
        resolving_lists(&copy)
            .into_iter()
            .any(|(effects, stack, _)| reflexive_fault_in(effects, stack).is_some())
    );
    assert!(
        resolving_lists(&copy)
            .iter()
            .any(|(_, stack, door)| !stack && matches!(door, Door::Copy))
    );
}

/// A reflexive trigger's target belongs to the reflexive trigger.
///
/// [`branches`] cuts a trailing reflexive off the list it ends and makes
/// its body a branch with its own target. Without that cut the body sat
/// in a branch that targets nothing, so "destroy all creatures" behind
/// "target creature" was invisible to [`target_reuse`], which is Karn's
/// fault in another place.
#[test]
fn a_reflexive_target_is_read_as_its_own_branch() {
    const SWEEP_ALL: &[Effect] = &[Effect::DestroyAll {
        filter: &Filter::CREATURE,
        no_regen: false,
    }];
    static LIST: [Effect; 2] = [
        Effect::SacrificeSelf,
        Effect::Reflexive {
            when: ReflexiveEvent::SacrificedThis,
            effects: SWEEP_ALL,
            target: Some(TargetSpec::Object(&Filter::CREATURE)),
        },
    ];
    let ability = AbilityDef::Triggered {
        trigger: crate::dsl::ability::Trigger::ETB,
        effects: &LIST,
        targets: None,
        second_targets: None,
        third_targets: None,
        zone: baylee_cards_dsl::TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    assert_eq!(target_reuse(&ability), Some(&Filter::CREATURE));
}

/// CR 605.1 over the activated abilities no card *prints*: the ones a
/// permanent is **granted**.
///
/// [`mana_ability_fault`] opens on a match over `Activated |
/// ActivatedConditional` and returns [`None`] for everything else, so a
/// [`Modifier::GrantActivated`] — which carries a `mana_ability` flag of
/// its own — is outside it, and outside both sweeps that call it: those
/// walk `AbilityDef`s, and a grant is not one.
///
/// The flag means the same thing there. A granted mana ability is
/// offered in the engine's `legal.mana_abilities` and skips the stack
/// like any other (CR 605.1), and it is what `PublicObject::granted_mana`
/// projects to a client through `effects::granted_activated` and
/// [`baylee_cards_dsl::simple_mana`]. So a wrong flag here is the failure
/// `docs/protocol.md` §"Granted mana" names from the other side — a land
/// the mana planner counts on and the engine then refuses — and the next
/// person to touch it will be arriving from the client.
///
/// Two of the three faults reach a grant and the third **cannot**:
/// `GrantActivated` has no `target` field, so "claims a mana ability that
/// targets" is structurally impossible rather than unchecked. The [`None`]
/// passed below is that sentence, not an omission.
///
/// # The floor is the three doors, not the grants
///
/// A grant is written one of three ways — an [`AbilityDef::Static`], an
/// [`Effect::CreateContinuousEffect`] inside an effect list, or a
/// [`CopyMod::Grant`] inside a copy clause. Chromatic Lantern and Great
/// Divide Guide are the first; both of Urza's Saga's are the second;
/// Machine God's Effigy's "except it has '{T}: Add {U}'" is the third,
/// and arrived after the first two had been counted, which is the whole
/// argument for counting doors. A count over the pool would clear a floor
/// of four the moment four grants of *one* shape existed, so it stops
/// separating anything as soon as the population grows past it. Each door
/// is counted on its own instead: that is anchored on the structure the
/// walk has to reach, which cannot drift with the pool.
///
/// [`CopyMod::Grant`]: crate::dsl::ability::CopyMod::Grant
#[test]
fn no_granted_ability_breaks_the_rule_a_printed_one_is_held_to() {
    use crate::lines::GrantDoor;
    let mut wrong = Vec::new();
    let (mut by_static, mut by_effect, mut by_copy) = (0_usize, 0_usize, 0_usize);
    // What `Effect::walk` counts, kept because its own doc says why: a
    // door reporting nought is only news once the walk says how much it
    // read to get there.
    let mut effects_read = 0_usize;
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            // Copiable exceptions are real abilities, not modifier grants.
            for granted in copiable_grants(ability) {
                by_copy += 1;
                if let Some(fault) = mana_ability_fault(granted) {
                    wrong.push(format!("{} grants an ability that {fault}", def.name()));
                }
            }
            // The three doors are `lines::grants_in`'s, the walk the view
            // finds a grant's sentence with, so a grant this holds to
            // CR 605.1 is one a player can be shown the source of.
            for (door, modifier) in crate::lines::grants_in(ability, &mut effects_read) {
                match door {
                    GrantDoor::Static => by_static += 1,
                    GrantDoor::Effect => by_effect += 1,
                    GrantDoor::Copy => by_copy += 1,
                }
                let Some((claimed, cost, effects)) = as_granted_activated(modifier) else {
                    continue;
                };
                if let Some(fault) = mana_ability_fault_of(claimed, &cost, effects, None) {
                    wrong.push(format!("{} grants an ability that {fault}", def.name()));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} granted ability/abilities disagree with CR 605.1:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // See the doc comment: doors, not a population.
    assert!(
        by_static >= 1 && by_effect >= 1 && by_copy >= 1,
        "the walk found {by_static} grant(s) written as a static, \
         {by_effect} written inside an effect list and {by_copy} inside a \
         copy clause, over {effects_read} effects read, and this pool has \
         all three shapes. A nought is a door the sweep stopped descending \
         into, which is how a clean report comes to be written over half a \
         population"
    );
}

/// The lints above that read an ability alone, over the permanents no
/// card prints.
///
/// A `TokenDef` carries `abilities: &[AbilityDef]` that the engine reads
/// through the very path a card face's are read by, so both shapes are
/// decidable there and neither sweep above can see one: they start at
/// [`crate::all`], the card registry, and `tokens.rs` sits beside
/// `cards/`. It is a door that has already swallowed a defect —
/// `offer_tests::no_token_carries_an_ability_the_engine_will_never_offer`
/// exists because a pool-wide grep scoped to `cards/` missed the Blood
/// token entirely.
///
/// CR 605.1 is the half that is not hypothetical here. The Treasure's
/// `{T}, Sacrifice this artifact: Add one mana of any color` really is a
/// mana ability, and every token's flag is written out by hand in
/// `tokens.rs` — a `false` there is a Treasure that cannot be cracked
/// while paying for a spell, which is the whole of what a Treasure is
/// for.
#[test]
fn no_token_breaks_a_lint_the_cards_are_held_to() {
    let mut wrong = Vec::new();
    let mut seen = 0_usize;
    for token in crate::tokens::ALL {
        for ability in token.abilities {
            seen += 1;
            if let Some(filter) = target_reuse(ability) {
                wrong.push(format!("{} sweeps with {filter:?}", token.name));
            }
            if let Some(fault) = mana_ability_fault(ability) {
                wrong.push(format!("{} {fault}", token.name));
            }
            if let Some(spec) = controller_of_a_player_target(ability) {
                wrong.push(format!("{} reads the controller of {spec:?}", token.name));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} token ability/abilities are built in a shape that cannot be \
         right:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // The floor, as in the sweeps above: the four artifact tokens each
    // carry one ability, and a walk that inspected none of them would
    // pass exactly as loudly as this one.
    assert!(
        seen >= 4,
        "only {seen} token abilities were looked at; the sweep is not \
         reaching `tokens::ALL`"
    );
}

/// And the mana lint bites in both directions.
#[test]
fn the_mana_lint_catches_both_halves_of_cr_605_1() {
    use crate::dsl::ability::{ActivationLimit, ActivationTiming, ActivationZone};
    use crate::dsl::effect::Amount;
    static MANA: [Effect; 1] = [Effect::mana(baylee_core::mana::ManaColor::Green, 1)];
    static DRAW: [Effect; 1] = [Effect::DrawCards {
        amount: Amount::Fixed(1),
    }];
    static MANA_AND_DRAW: [Effect; 2] = [
        Effect::mana(baylee_core::mana::ManaColor::Green, 1),
        Effect::DrawCards {
            amount: Amount::Fixed(1),
        },
    ];
    static A_CREATURE: crate::dsl::effect::TargetReq =
        crate::dsl::effect::TargetReq::one(TargetSpec::Object(&Filter::CREATURE));

    let unmarked = AbilityDef::Activated {
        cost: crate::dsl::cost::Cost::TAP,
        effects: &MANA,
        targets: None,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    };
    assert!(
        mana_ability_fault(&unmarked).is_some(),
        "an ability that only adds mana and is not marked one slipped through"
    );

    // The case the `all` reading could not see: mana **and** a rider,
    // while library movement now changes the answer under CR 605.1a.
    let with_a_rider = AbilityDef::Activated {
        cost: crate::dsl::cost::Cost::TAP,
        effects: &MANA_AND_DRAW,
        targets: None,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    };
    assert!(
        mana_ability_fault(&with_a_rider).is_none(),
        "mana with a draw uses the stack under current CR 605.1a"
    );

    let lying = AbilityDef::Activated {
        cost: crate::dsl::cost::Cost::TAP,
        effects: &DRAW,
        targets: None,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: true,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    };
    assert!(
        mana_ability_fault(&lying).is_some(),
        "a mana ability that makes no mana slipped through"
    );

    // CR 605.1a through the *second* instance of the word "target": a
    // requirement there is a target like the first, and a lint that read
    // only `target` would call this a mana ability that targets nothing.
    let second_only = AbilityDef::Activated {
        cost: crate::dsl::cost::Cost::TAP,
        effects: &MANA,
        targets: None,
        second_targets: Some(A_CREATURE),
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: true,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    };
    assert_eq!(
        mana_ability_fault(&second_only),
        Some("claims a mana ability that targets (CR 605.1a)"),
        "a mana ability targeting through its second instance slipped through"
    );
}

/// Cumulative upkeep is said in one shape (`Effect::is_cumulative_upkeep`),
/// and two readers depend on it: `Filter::HasCumulativeUpkeep` (Braidwood
/// Cup, Drought) and mana spendable only on cumulative upkeep (Adarkar
/// Unicorn). So every card printed with the keyword that the pool calls
/// complete says it in that shape, and no card without the keyword does —
/// an upkeep that merely adds an age counter is not cumulative upkeep.
#[test]
fn cumulative_upkeep_is_said_in_the_one_shape_its_readers_know() {
    let mut missing = Vec::new();
    let mut stray = Vec::new();
    let mut carriers = 0_usize;
    for def in crate::all() {
        let printed = crate::oracle::face(def.index, 0)
            .is_some_and(|text| text.lines().any(|l| l.starts_with("Cumulative upkeep")));
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        let says = def.abilities.iter().chain(faces).any(|ability| {
            matches!(ability, AbilityDef::Triggered { effects, .. }
                if crate::dsl::Effect::is_cumulative_upkeep(effects))
        });
        let name = def.faces.first().map_or("?", |f| f.name);
        match (printed, says) {
            (true, true) => carriers += 1,
            (true, false)
                if matches!(
                    def.coverage,
                    crate::dsl::Coverage::Implemented | crate::dsl::Coverage::Generated
                ) =>
            {
                missing.push(name);
            }
            (false, true) => stray.push(name),
            _ => {}
        }
    }
    assert!(
        missing.is_empty(),
        "printed with cumulative upkeep, said otherwise: {missing:?}"
    );
    assert!(
        stray.is_empty(),
        "cumulative upkeep's shape without the keyword: {stray:?}"
    );
    assert!(
        (10..=80).contains(&carriers),
        "{carriers} cards carry cumulative upkeep"
    );
}

#[test]
fn no_trigger_asks_for_more_targets_of_its_modes_than_the_engine_does() {
    use crate::dsl::{Amount, TargetReq, TargetSpec, Trigger, TriggerModes};
    const AT: SpellMode = SpellMode {
        targets: Some(TargetReq::one(TargetSpec::AnyPlayer)),
        ..SpellMode::new(&[])
    };
    const TWICE: SpellMode = SpellMode {
        second_targets: AT.targets,
        ..AT
    };
    const PLAIN: SpellMode = SpellMode::new(&[]);
    const fn choosing(modes: &'static [SpellMode], choose: &'static TriggerModes) -> AbilityDef {
        crate::dsl::modal_triggered!(Trigger::ETB, modes, choose = choose)
    }
    for (ability, sound) in [
        (
            choosing(
                &[AT, AT, AT, PLAIN],
                const { &TriggerModes::one_to(Amount::Fixed(4)) },
            ),
            true,
        ),
        (
            choosing(
                &[AT, AT, AT, AT],
                const { &TriggerModes::exactly(Amount::Fixed(3)) },
            ),
            true,
        ),
        (
            choosing(
                &[AT, AT, AT, AT],
                const { &TriggerModes::one_to(Amount::Fixed(4)) },
            ),
            false,
        ),
        (
            choosing(&[AT, AT, AT, AT], const { &TriggerModes::up_to(Amount::X) }),
            false,
        ),
        (
            choosing(
                &[TWICE, PLAIN],
                const { &TriggerModes::one_to(Amount::Fixed(2)) },
            ),
            false,
        ),
        // One mode is asked for its own targets, both of them.
        (choosing(&[TWICE, PLAIN], &TriggerModes::ONE), true),
    ] {
        assert_eq!(
            several_modes_fault(&ability).is_none(),
            sound,
            "{ability:?}"
        );
    }
    let wrong: Vec<String> = crate::all()
        .flat_map(|def| {
            (0..def.faces.len()).flat_map(move |face| {
                def.abilities_for_face(face)
                    .iter()
                    .filter_map(several_modes_fault)
                    .map(move |fault| format!("{}: {fault}", def.name()))
            })
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_reflexive_ability_stands_after_the_one_that_makes_it_trigger() {
    use crate::dsl::{ReflexiveWhen, Trigger, TriggerRemember};
    const DRAW: Effect = Effect::draw(1);
    const MAKES: AbilityDef = crate::dsl::triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::ReflexiveAbility {
                when: ReflexiveWhen::Always,
                once: true,
                remember: TriggerRemember::None,
            }],
        }]
    );
    const MADE: AbilityDef = crate::dsl::modal_triggered!(
        Trigger::WhenYouDo,
        &[SpellMode::new(&[DRAW]), SpellMode::new(&[])]
    );
    const OTHER: AbilityDef = crate::dsl::triggered!(Trigger::ETB, &[DRAW]);
    const CARDS: [(&[AbilityDef], bool); 5] = [
        (&[OTHER, MAKES, MADE, MAKES, MADE], true),
        (&[MAKES, OTHER, MADE], false),
        (&[MADE], false),
        (&[OTHER, MAKES], false),
        (&[MAKES, MADE, MADE], false),
    ];
    for (abilities, sound) in CARDS {
        assert_eq!(
            reflexive_ability_fault(abilities).is_none(),
            sound,
            "{abilities:?}"
        );
    }
    let wrong: Vec<String> = crate::all()
        .flat_map(|def| {
            (0..def.faces.len()).filter_map(move |face| {
                reflexive_ability_fault(def.abilities_for_face(face))
                    .map(|fault| format!("{}: {fault}", def.name()))
            })
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
