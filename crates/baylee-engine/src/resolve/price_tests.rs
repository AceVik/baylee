use super::*;
use crate::engine::synthetic::{SyntheticLookup, preset};
use baylee_cards_dsl::Amount;
use baylee_core::ids::SeatSet;
use baylee_core::mana::ManaColor;

static GAIN: Effect = Effect::GainLife {
    amount: Amount::Fixed(1),
};
static PRICE: &[Effect] = &[Effect::PlayerMayPayThen {
    player: PlayerRel::You,
    mana: Amount::Fixed(1),
    effects: std::slice::from_ref(&GAIN),
}];
static TAX: &[Effect] = &[Effect::PlayerMayPayOr {
    player: PlayerRel::You,
    mana: Amount::Fixed(1),
    effect: &GAIN,
}];
static BLUE_PRICE: &[Effect] = &[Effect::PlayerMayPayManaThen {
    player: PlayerRel::You,
    cost: baylee_core::mana!("{U}"),
    effects: std::slice::from_ref(&GAIN),
}];
static BLUE_TAX: &[Effect] = &[Effect::PlayerMayPayManaOr {
    player: PlayerRel::You,
    cost: baylee_core::mana!("{U}"),
    effect: &GAIN,
}];

fn me() -> PlayerId {
    PlayerId::new(0)
}

#[test]
fn all_source_counters_use_the_original_incarnation_even_with_a_target() {
    use baylee_cards_dsl::CounterKind;

    let (mut state, mut res) = resolving(&[], ManaColor::Colorless);
    let source = res.source;
    let original = state.object_mut(source).unwrap();
    original.counters.set(CounterKind::P1P1, 2);
    original.counters.set(CounterKind::Charge, 3);
    res.subject = res.subject.with_source_version(Some(original.version));
    let name = state.names.intern("Other permanent");
    let target = state.create_bare(me(), ObjectKind::Permanent, name, ZoneLocation::Battlefield);
    res.targets.push(target);
    let amount = Amount::TotalCountersOnSource;
    assert_eq!(amount2(&amount, &state, me(), &res), 5);
    for destination in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(
                source,
                destination,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
    state
        .object_mut(source)
        .unwrap()
        .counters
        .set(CounterKind::Charge, 7);
    assert_eq!(amount2(&amount, &state, me(), &res), 5);
}

#[test]
fn total_counters_read_the_chosen_seat_and_the_original_source_incarnation() {
    use baylee_cards_dsl::{CounterKind, Filter};
    use baylee_core::types::TypeSet;

    let (mut state, mut res) = resolving(&[], ManaColor::Colorless);
    let them = PlayerId::new(1);
    let name = state.names.intern("Countered objects");
    let artifact = state.create_bare(them, ObjectKind::Permanent, name, ZoneLocation::Battlefield);
    let phased = state.create_bare(them, ObjectKind::Permanent, name, ZoneLocation::Battlefield);
    for (id, p1p1, charge) in [(res.source, 1, 0), (artifact, 2, 3), (phased, 9, 0)] {
        let object = state.object_mut(id).unwrap();
        object.base_mut().types = TypeSet::ARTIFACT.union(TypeSet::CREATURE);
        object.counters.set(CounterKind::P1P1, p1p1);
        object.counters.set(CounterKind::Charge, charge);
    }
    state
        .object_mut(phased)
        .unwrap()
        .status
        .insert(crate::object::Status::PHASED_OUT);
    let all = Amount::TotalCountersAmong {
        filter: &Filter::ARTIFACT_OR_CREATURE,
        controller: Some(PlayerRel::Chosen),
        kind: None,
        exclude_source: true,
    };
    assert_eq!(amount2(&all, &state, me(), &res), 0);
    res.chosen_player = Some(them);
    assert_eq!(amount2(&all, &state, me(), &res), 5);

    let only_plus_one = Amount::TotalCountersAmong {
        filter: &Filter::ARTIFACT_OR_CREATURE,
        controller: Some(PlayerRel::You),
        kind: Some(CounterKind::P1P1),
        exclude_source: true,
    };
    assert_eq!(amount2(&only_plus_one, &state, me(), &res), 0);
    let source = res.source;
    res.subject = res
        .subject
        .with_source_version(state.object(source).map(|object| object.version));
    for destination in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(
                source,
                destination,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
    state
        .object_mut(source)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 7);
    assert_eq!(amount2(&only_plus_one, &state, me(), &res), 7);
}

/// A game with one mana floating in `me`'s pool and a resolution of
/// `effects` from a bare permanent of theirs.
fn asked(effects: &'static [Effect]) -> (GameState, Resolution) {
    let (mut state, mut res) = resolving(effects, ManaColor::Colorless);
    let Flow::Wait(Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayTax { mana },
        ..
    }) = run(&mut state, &mut res)
    else {
        panic!("a payment is a question put as the ability resolves (CR 608.2d)");
    };
    assert_eq!((player, mana), (me(), 1));
    (state, res)
}

/// The same, with the mana floating in `floating` and the question
/// asked for a printed price with colour in it.
fn asked_for_blue(effects: &'static [Effect], floating: ManaColor) -> (GameState, Resolution) {
    let (mut state, mut res) = resolving(effects, floating);
    let Flow::Wait(Pending::YesNo {
        player,
        prompt: YesNoPrompt::PayMana { cost },
        ..
    }) = run(&mut state, &mut res)
    else {
        panic!("a coloured price is the same question, put with its colour");
    };
    assert_eq!((player, cost), (me(), baylee_core::mana!("{U}")));
    (state, res)
}

fn resolving(effects: &'static [Effect], floating: ManaColor) -> (GameState, Resolution) {
    let mut state = GameState::from_preset(&preset(13, &[]), &SyntheticLookup::new(vec![]))
        .expect("a two-seat game");
    let name = state.names.intern("Crystal Rod");
    let source = state.create_bare(me(), ObjectKind::Permanent, name, ZoneLocation::Battlefield);
    state.players[0].mana_pool.add(floating, 1);
    let res = Resolution {
        source,
        on_stack: source,
        controller: me(),
        effects: effects.to_vec(),
        pc: 0,
        targets: SmallVec::new(),
        second_targets: SmallVec::new(),
        x: None,
        chosen_player: None,
        target_players: SeatSet::new(),
        event_object: None,
        awaiting: None,
        targeted: false,
        mana_ability: false,
        countered_source: None,
        target_lki: None,
        subject: crate::resolve::SubjectContext::default(),
        text: crate::text_changes::TextChangeMap::IDENTITY,
        event_mana: None,
        retarget_left: None,
        loot: None,
        draw_watch: None,
        this_way_from: None,
        coin_stake: None,
    };
    (state, res)
}

fn life(state: &GameState) -> i32 {
    state.players[0].life
}

#[test]
fn a_price_paid_buys_the_clause_and_a_price_declined_buys_nothing() {
    let (mut state, mut res) = asked(PRICE);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, true);
    assert_eq!(
        life(&state),
        before + 1,
        "paid: \"if you do, you gain 1 life\""
    );
    assert_eq!(
        state.players[0].mana_pool.total(),
        0,
        "and the {{1}} left the pool"
    );

    let (mut state, mut res) = asked(PRICE);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, false);
    assert_eq!(life(&state), before, "declined: nothing bought");
    assert_eq!(state.players[0].mana_pool.total(), 1, "and nothing paid");
}

/// The tax is the same question with the effect on the other answer,
/// and sharing its resumption must not have turned it round.
#[test]
fn a_tax_still_runs_its_effect_on_a_refusal() {
    let (mut state, mut res) = asked(TAX);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, true);
    assert_eq!(life(&state), before, "paid: the tax's effect is avoided");

    let (mut state, mut res) = asked(TAX);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, false);
    assert_eq!(life(&state), before + 1, "refused: the effect runs");
}

/// A price with colour in it is charged as printed (CR 118.12a): the
/// blue that pays it leaves the pool, on either answer's side of the
/// pair. Which pools *can* pay is the engine's to check before it
/// answers yes (`pool_pays_tax`); `keyword_tests` plays that half.
#[test]
fn a_coloured_price_is_asked_and_paid_as_printed() {
    let (mut state, mut res) = asked_for_blue(BLUE_PRICE, ManaColor::Blue);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, true);
    assert_eq!(life(&state), before + 1, "paid: the clause is bought");
    assert_eq!(
        state.players[0].mana_pool.total(),
        0,
        "and the {{U}} is gone"
    );

    let (mut state, mut res) = asked_for_blue(BLUE_TAX, ManaColor::Blue);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, true);
    assert_eq!(life(&state), before, "paid: the tax's effect is avoided");

    let (mut state, mut res) = asked_for_blue(BLUE_TAX, ManaColor::Red);
    let before = life(&state);
    let _ = resume_tax_choice(&mut state, &mut res, false);
    assert_eq!(life(&state), before + 1, "refused: the effect runs");
    assert_eq!(
        state.players[0].mana_pool.available(ManaColor::Red),
        1,
        "and nothing was taken"
    );
}

#[test]
fn directed_spending_pays_resolution_prices_and_taxes() {
    static RED_PRICE: &[Effect] = &[Effect::PlayerMayPayManaThen {
        player: PlayerRel::You,
        cost: baylee_core::mana!("{R}"),
        effects: std::slice::from_ref(&GAIN),
    }];
    static RED_TAX: &[Effect] = &[Effect::PlayerMayPayManaOr {
        player: PlayerRel::You,
        cost: baylee_core::mana!("{R}"),
        effect: &GAIN,
    }];
    for (effects, gain) in [(RED_PRICE, 1), (RED_TAX, 0)] {
        let (mut state, mut res) = resolving(effects, ManaColor::White);
        let modifier = baylee_cards_dsl::Modifier::SpendManaAs {
            from: ManaColor::White,
            to: ManaColor::Red,
        };
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(res.source),
            controller: me(),
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp: 1,
            duration: baylee_cards_dsl::Duration::Indefinitely,
            filter: crate::effects::EffectFilter::Dsl(&baylee_cards_dsl::Filter::Any),
            modifier,
        });
        assert!(
            matches!(run(&mut state, &mut res), Flow::Wait(Pending::YesNo { prompt: YesNoPrompt::PayMana { cost }, .. }) if cost == baylee_core::mana!("{R}"))
        );
        assert!(crate::casting::affordable(
            &state,
            me(),
            &state.players[0].mana_pool,
            &baylee_core::mana!("{R}")
        ));
        let before = life(&state);
        let _ = resume_tax_choice(&mut state, &mut res, true);
        assert_eq!(life(&state), before + gain);
        assert!(state.players[0].mana_pool.is_empty());
    }
}

#[test]
fn repeated_mana_and_life_is_one_atomic_optional_payment() {
    static PRICE: &[Effect] = &[Effect::PlayerMayPayManaAndLifeEachThenElse {
        player: PlayerRel::You,
        mana: baylee_core::mana!("{B}"),
        life: 2,
        times: Amount::Fixed(2),
        paid: &[],
        unpaid: &[Effect::GainLife {
            amount: Amount::Fixed(7),
        }],
    }];
    for (life, answer, expected_life, expected_mana) in
        [(10, true, 6, 0), (3, false, 10, 2), (10, false, 17, 2)]
    {
        let (mut state, mut res) = resolving(PRICE, ManaColor::Black);
        state.players[0].life = life;
        state.players[0].mana_pool.add(ManaColor::Black, 1);
        assert!(
            matches!(run(&mut state, &mut res), Flow::Wait(Pending::YesNo {
            prompt: YesNoPrompt::PayManaAndLife { cost, life: 4 }, ..
        }) if cost == baylee_core::mana!("{B}{B}"))
        );
        assert!(matches!(
            resume_tax_choice(&mut state, &mut res, answer),
            Flow::Complete
        ));
        assert_eq!(state.players[0].life, expected_life);
        assert_eq!(state.players[0].mana_pool.total(), expected_mana);
    }
}

#[test]
fn any_player_payment_stops_at_the_first_payer_and_runs_fallback_once() {
    static TAX: &[Effect] = &[Effect::AnyPlayerMayPayManaOr {
        cost: baylee_core::mana!("{1}"),
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(7),
        }],
    }];
    for second_pays in [false, true] {
        let (mut state, mut res) = resolving(TAX, ManaColor::Blue);
        state.players[1].mana_pool.add(ManaColor::Red, 1);
        assert!(
            matches!(run(&mut state, &mut res), Flow::Wait(Pending::YesNo { player, .. }) if player == me())
        );
        assert!(
            matches!(resume_tax_choice(&mut state, &mut res, false), Flow::Wait(Pending::YesNo { player, .. }) if player == PlayerId::new(1))
        );
        assert!(matches!(
            resume_tax_choice(&mut state, &mut res, second_pays),
            Flow::Complete
        ));
        assert_eq!(state.players[0].life, if second_pays { 20 } else { 27 });
        assert_eq!(state.players[0].mana_pool.total(), 1);
        assert_eq!(state.players[1].mana_pool.total(), u64::from(!second_pays));
    }
}

#[test]
fn any_player_life_payment_skips_unable_players_and_stops_after_payment() {
    static TAX: &[Effect] = &[Effect::AnyPlayerMayPayLifeOr {
        life: 5,
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(7),
        }],
    }];
    for (active_life, second_pays) in [(20, false), (20, true), (4, false), (4, true)] {
        let (mut state, mut res) = resolving(TAX, ManaColor::Colorless);
        state.players[0].life = active_life;
        let first = run(&mut state, &mut res);
        let first_player = if active_life < 5 {
            PlayerId::new(1)
        } else {
            me()
        };
        assert!(matches!(
            first,
            Flow::Wait(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayLife { amount: 5, permanent: None },
                ..
            }) if player == first_player
        ));
        if active_life >= 5 {
            assert!(matches!(
                resume_tax_choice(&mut state, &mut res, false),
                Flow::Wait(Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::PayLife { amount: 5, permanent: None },
                    ..
                }) if player == PlayerId::new(1)
            ));
        }
        assert!(matches!(
            resume_tax_choice(&mut state, &mut res, second_pays),
            Flow::Complete
        ));
        let expected_active = if second_pays {
            active_life
        } else {
            active_life + 7
        };
        assert_eq!(state.players[0].life, expected_active);
        assert_eq!(state.players[1].life, if second_pays { 15 } else { 20 });
    }

    let (mut state, mut res) = resolving(TAX, ManaColor::Colorless);
    state.players[0].life = 5;
    assert!(matches!(
        run(&mut state, &mut res),
        Flow::Wait(Pending::YesNo { player, .. }) if player == me()
    ));
    assert!(matches!(
        resume_tax_choice(&mut state, &mut res, true),
        Flow::Complete
    ));
    assert_eq!(state.players[0].life, 0, "an exact life payment is legal");
    assert_eq!(state.players[1].life, 20, "the first payment ends APNAP");
}

#[test]
fn optional_life_payment_runs_paid_effects_only_after_actual_payment() {
    static PRICE: &[Effect] = &[Effect::PlayerMayPayLifeThen {
        player: PlayerRel::You,
        life: Amount::Fixed(2),
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(5),
        }],
    }];
    for (starting_life, answer, expected) in
        [(20, true, 23), (20, false, 20), (2, true, 5), (1, true, 1)]
    {
        let (mut state, mut res) = resolving(PRICE, ManaColor::Colorless);
        state.players[0].life = starting_life;
        let flow = run(&mut state, &mut res);
        if starting_life == 1 {
            assert!(
                matches!(flow, Flow::Complete),
                "an impossible price is not offered"
            );
            assert_eq!(life(&state), 1);
            continue;
        }
        assert!(matches!(
            flow,
            Flow::Wait(Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayLife {
                    amount: 2,
                    permanent: None,
                },
                ..
            }) if player == me()
        ));
        assert!(matches!(
            resume_yes_no(&mut state, &mut res, answer),
            Flow::Complete
        ));
        assert_eq!(life(&state), expected);
    }
}

#[test]
fn life_payment_or_keeps_its_unpaid_branch() {
    static TAX: &[Effect] = &[Effect::PlayerMayPayLifeOr {
        player: PlayerRel::You,
        life: Amount::Fixed(2),
        effect: &Effect::GainLife {
            amount: Amount::Fixed(5),
        },
    }];
    for (starting_life, answer, expected) in
        [(20, true, 18), (20, false, 25), (2, true, 0), (1, true, 6)]
    {
        let (mut state, mut res) = resolving(TAX, ManaColor::Colorless);
        state.players[0].life = starting_life;
        let flow = run(&mut state, &mut res);
        if starting_life == 1 {
            assert!(matches!(flow, Flow::Complete));
        } else {
            assert!(matches!(flow, Flow::Wait(Pending::YesNo { .. })));
            let _ = resume_yes_no(&mut state, &mut res, answer);
        }
        assert_eq!(life(&state), expected);
    }
}
