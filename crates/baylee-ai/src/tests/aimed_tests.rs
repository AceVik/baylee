use baylee_core::ids::TargetRef;

use super::*;

/// "Target spell that targets a creature", "… that targets you",
/// whoever controls the creature; a land is no creature, and nothing off
/// the stack targets anything.
#[test]
fn a_spell_is_read_by_what_it_targets() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut land = permanent(obj(7), me, 0);
    land.types = TypeSet::LAND;
    let mut v = view(0, &[20, 20], vec![permanent(obj(9), them, 1), land]);
    let mut at_me = stack_spell(3, "Lightning Bolt", them, obj(9));
    at_me.targets = vec![TargetRef::Player(me)];
    let mut at_them = at_me.clone();
    at_them.targets = vec![TargetRef::Player(them)];
    let at = |target| stack_spell(1, "Lightning Bolt", them, target);
    for (spell, answers) in [
        (at(obj(9)), [true, false, false]),
        (at(obj(7)), [false, false, false]),
        (at_me, [false, true, true]),
        (at_them, [false, false, true]),
    ] {
        v.stack = vec![spell.clone()];
        baylee_client_core::test_support::project_current_targets(&mut v);
        let filters = [
            Filter::TargetsPermanent(&Filter::CREATURE),
            Filter::TargetsPlayer(PlayerRel::You),
            Filter::TargetsPlayer(PlayerRel::EachPlayer),
        ];
        for (filter, answer) in filters.iter().zip(answers) {
            let read = |zone| agent().filter_matches(filter, &v, &spell, zone, None);
            assert_eq!(read(ZoneRef::Stack), Some(answer), "{filter:?}");
            assert_eq!(read(ZoneRef::Battlefield), Some(false), "{filter:?}");
        }
    }
}

/// "Copy target triggered ability you control": the one whose copy does more
/// here, and only an ability is an ability; its source is read where it is.
#[test]
fn the_ability_worth_more_is_copied() {
    use baylee_engine::engine::DecisionContext;
    const FROM_ANY: Filter = Filter::AbilityFrom(&Filter::Any);
    const FROM_CREATURE: Filter = Filter::AbilityFrom(&Filter::CREATURE);
    const FROM_LAND: Filter = Filter::AbilityFrom(&Filter::LAND);
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), me, 1),
            permanent(obj(2), me, 4),
            permanent(obj(9), them, 4),
        ],
    );
    let trigger = |id: u32, source: u32, name: &str| {
        let card = hand_card(id, name).card;
        let mut ability = stack_spell(id, name, me, obj(9));
        ability.types = TypeSet::EMPTY;
        ability.stack_item = Some(baylee_view::StackItem::Ability {
            source: obj(source),
            ability: Some(baylee_core::ids::AbilityRef {
                card: card.index,
                index: 0,
            }),
            text: None,
            rules: None,
            token: None,
        });
        ability
    };
    let mut draw = trigger(3, 1, "Elvish Visionary");
    draw.targets.clear();
    let burn = trigger(4, 2, "Flametongue Kavu");
    v.stack = vec![draw.clone(), burn.clone()];
    baylee_client_core::test_support::project_current_targets(&mut v);
    let asked = Pending::ChooseTargets {
        player: me,
        options: vec![obj(3), obj(4)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    let context = DecisionContext {
        source: Some(obj(20)),
        effects: &[Effect::CopyTargetAbility],
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &asked, &context),
        PlayerAction::ChooseTargets {
            objects: vec![obj(4)],
            players: vec![]
        }
    );

    let read = |filter: &Filter, o: &PublicObject| {
        agent().filter_matches(filter, &v, o, ZoneRef::Stack, None)
    };
    let spell = stack_spell(5, "Path to Exile", me, obj(9));
    for (filter, burns, is_spell) in [
        (&FROM_ANY, true, false),
        (&FROM_CREATURE, true, false),
        (&FROM_LAND, false, false),
    ] {
        assert_eq!(read(filter, &burn), Some(burns), "{filter:?}");
        assert_eq!(read(filter, &spell), Some(is_spell), "{filter:?}");
    }
    let orphan = trigger(6, 77, "Flametongue Kavu");
    assert_eq!(read(&FROM_CREATURE, &orphan), None, "its source is gone");
}

/// "Target creature and all other creatures with the same name as that
/// creature": what the sweep does to its target says whose creature it is.
#[test]
fn a_target_with_its_namesakes_is_named_by_side() {
    use baylee_engine::engine::DecisionContext;
    static KINDRED: Filter = Filter::Or(&[
        Filter::IsRemembered,
        Filter::And(&[Filter::CREATURE, Filter::SharesNameWithRemembered]),
    ]);
    const fn grow(by: u32) -> Effect {
        Effect::PumpFilter {
            filter: &KINDRED,
            controlled_by: None,
            power: baylee_cards_dsl::Amount::Fixed(by),
            toughness: baylee_cards_dsl::Amount::Fixed(by),
            keywords: baylee_cards_dsl::KeywordSet::EMPTY,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        }
    }
    static GROW: &[Effect] = &[Effect::RememberTargetsThen { then: &[grow(2)] }];
    static BURN: &[Effect] = &[Effect::RememberTargetsThen {
        then: &[Effect::DealDamageEach {
            amount: baylee_cards_dsl::Amount::Fixed(4),
            filter: &KINDRED,
        }],
    }];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(
        0,
        &[20, 20],
        vec![permanent(obj(1), me, 3), permanent(obj(2), them, 3)],
    );
    let asked = Pending::ChooseTargets {
        player: me,
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    for (effects, expected) in [(GROW, obj(1)), (BURN, obj(2))] {
        let context = DecisionContext {
            source: Some(obj(20)),
            effects,
            ..Default::default()
        };
        assert_eq!(
            agent().act_with_context(&v, &asked, &context),
            PlayerAction::ChooseTargets {
                objects: vec![expected],
                players: vec![]
            }
        );
    }
}
