//! The beta.6 findings `optional` answers: a "may" weighed, Camouflage
//! cast, False Orders' re-block taken, and the piles split by strength.

use super::*;
use baylee_cards_dsl::{Amount, Effect, PlayerRel, ReplacementRule};
use baylee_core::ids::AbilityRef;
use baylee_engine::engine::DecisionContext;
use baylee_view::AttackerView;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn creature(slot: u32, controller: PlayerId, power: i16, toughness: i16) -> PublicObject {
    let mut o = permanent(obj(slot), controller, power);
    o.toughness = Some(toughness);
    o
}

fn may(prompt_source: Option<AbilityRef>) -> Pending {
    Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::MayDo,
        source: prompt_source,
    }
}

fn sanctuary() -> AbilityRef {
    AbilityRef::new(baylee_cards::decks::by_name("Island Sanctuary").unwrap(), 0)
}

#[test]
fn island_sanctuary_draws_unless_the_ground_threatens_the_seats_life() {
    // A lone bear against twenty life: the card is worth more.
    let calm = view(0, &[20, 20], vec![creature(5, THEM, 2, 2)]);
    assert_eq!(
        agent().act(&calm, &may(Some(sanctuary()))),
        PlayerAction::YesNo(false)
    );
    // Eight power on the ground against ten life: skip and stay alive.
    let pressed = view(
        0,
        &[10, 20],
        vec![creature(5, THEM, 4, 4), creature(6, THEM, 4, 4)],
    );
    assert_eq!(
        agent().act(&pressed, &may(Some(sanctuary()))),
        PlayerAction::YesNo(true)
    );
    // The same power in the air is not stopped by the Sanctuary.
    let mut fliers = pressed.clone();
    for o in &mut fliers.battlefield {
        o.keywords |= baylee_cards_dsl::KeywordSet::FLYING.bits();
    }
    assert_eq!(
        agent().act(&fliers, &may(Some(sanctuary()))),
        PlayerAction::YesNo(false)
    );
}

#[test]
fn a_may_that_costs_the_seat_is_declined_and_a_free_gain_is_taken() {
    static LOSE: [Effect; 1] = [Effect::MayDo {
        effects: &[Effect::LoseLife {
            amount: Amount::Fixed(4),
            target: PlayerRel::You,
        }],
    }];
    static GAIN: [Effect; 1] = [Effect::MayDo {
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(4),
        }],
    }];
    let v = view(0, &[20, 20], vec![creature(7, ME, 1, 1)]);
    let ask = |effects: &'static [Effect]| {
        agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(7)),
                effects,
                ..Default::default()
            },
        )
    };
    assert_eq!(ask(&LOSE), PlayerAction::YesNo(false));
    assert_eq!(ask(&GAIN), PlayerAction::YesNo(true));
    // Nothing to read: the old default, yes.
    assert_eq!(agent().act(&v, &may(None)), PlayerAction::YesNo(true));
}

#[test]
fn an_unbounded_coin_contest_is_declined_without_refusing_an_ordinary_may() {
    static CONTEST: [Effect; 1] = [Effect::FlipCoinLifeExchangeRepeat {
        opponent: PlayerRel::Chosen,
        initial: Amount::Fixed(1),
        multiplier: 2,
    }];
    static GAIN: [Effect; 1] = [Effect::GainLife {
        amount: Amount::Fixed(1),
    }];
    let v = view(0, &[20, 20], vec![creature(7, ME, 1, 1)]);
    let ask = |effects: &'static [Effect]| {
        agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(7)),
                effects,
                ..Default::default()
            },
        )
    };
    assert_eq!(
        ask(&CONTEST),
        PlayerAction::YesNo(false),
        "doubling forever eventually exceeds the engine's numeric bounds"
    );
    assert_eq!(ask(&GAIN), PlayerAction::YesNo(true));
}

#[test]
fn camouflage_is_worth_casting_only_once_attacking_into_a_blocker() {
    let hostile = |p: PlayerId| p != ME;
    let mut v = view(
        0,
        &[20, 20],
        vec![creature(1, ME, 2, 2), creature(5, THEM, 2, 2)],
    );
    v.active = ME;
    v.step = baylee_view::Step::DeclareAttackers;
    assert!(
        !optional::camouflage_worth(&v, hostile),
        "nothing attacks yet"
    );
    v.combat.attackers.push(AttackerView {
        creature: obj(1),
        defending: Defender::Player(THEM),
        blocked: false,
    });
    assert!(optional::camouflage_worth(&v, hostile));
    // No untapped blocker: nothing to scramble.
    v.battlefield[1].status = ObjectStatus::TAPPED;
    assert!(!optional::camouflage_worth(&v, hostile));
    // The main phase is not its step.
    v.battlefield[1].status = ObjectStatus::default();
    v.step = baylee_view::Step::Main;
    assert!(!optional::camouflage_worth(&v, hostile));
}

#[test]
fn camouflage_is_not_tapped_for_outside_its_step() {
    let spells = baylee_cards::by_index(baylee_cards::decks::by_name("Camouflage").unwrap())
        .unwrap()
        .abilities_for_face(0);
    let mut v = view(0, &[20, 20], vec![]);
    v.active = ME;
    v.step = baylee_view::Step::Main;
    assert!(optional::timing_closed(&v, spells));
    v.step = baylee_view::Step::DeclareAttackers;
    assert!(!optional::timing_closed(&v, spells));
    v.active = THEM;
    assert!(optional::timing_closed(&v, spells));
}

fn reblock_question(blocker: ObjectId, options: Vec<ObjectId>) -> Pending {
    Pending::ChooseCards {
        player: ME,
        options,
        min: 0,
        max: 1,
        prompt: ChoicePrompt::BlockWith { blocker },
        total: None,
    }
}

#[test]
fn false_orders_reblocks_an_attacker_its_creature_kills_for_free() {
    // Defending: my 3/3 is moved; a 2/2 it kills and survives is offered
    // beside a 5/5 that would kill it.
    let v = view(
        0,
        &[20, 20],
        vec![
            creature(1, ME, 3, 3),
            creature(5, THEM, 2, 2),
            creature(6, THEM, 5, 5),
        ],
    );
    assert_eq!(
        agent().act(&v, &reblock_question(obj(1), vec![obj(6), obj(5)])),
        PlayerAction::ChooseObjects {
            objects: vec![obj(5)]
        }
    );
    // Only the 5/5: no block that gains, so none.
    assert_eq!(
        agent().act(&v, &reblock_question(obj(1), vec![obj(6)])),
        PlayerAction::ChooseObjects { objects: vec![] }
    );
}

#[test]
fn false_orders_hands_their_creature_an_attacker_that_kills_it_and_was_blocked_anyway() {
    // Attacking: their 2/2 is moved. My 4/4 was blocked by something else
    // and kills it; my 1/1 was unblocked and would not.
    let mut v = view(
        0,
        &[20, 20],
        vec![
            creature(1, ME, 4, 4),
            creature(2, ME, 1, 1),
            creature(5, THEM, 2, 2),
        ],
    );
    v.combat.attackers = vec![
        AttackerView {
            creature: obj(1),
            defending: Defender::Player(THEM),
            blocked: true,
        },
        AttackerView {
            creature: obj(2),
            defending: Defender::Player(THEM),
            blocked: false,
        },
    ];
    assert_eq!(
        agent().act(&v, &reblock_question(obj(5), vec![obj(2), obj(1)])),
        PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        }
    );
    // Unblocked, the 4/4's damage was getting through: declined.
    v.combat.attackers[0].blocked = false;
    assert_eq!(
        agent().act(&v, &reblock_question(obj(5), vec![obj(2), obj(1)])),
        PlayerAction::ChooseObjects { objects: vec![] }
    );
}

#[test]
fn raging_river_labels_the_side_that_stops_the_attacker_least() {
    // Two 1/1s (more creatures) against one 4/4 that kills my 3/3: the
    // side to name is the 1/1s', wherever it stands.
    let v = view(
        0,
        &[20, 20],
        vec![
            creature(1, ME, 3, 3),
            creature(5, THEM, 1, 1),
            creature(6, THEM, 1, 1),
            creature(7, THEM, 4, 4),
        ],
    );
    let ask = |piles: Vec<Vec<ObjectId>>| {
        agent().act(
            &v,
            &Pending::ChoosePile {
                player: ME,
                piles,
                label: Some(obj(1)),
            },
        )
    };
    assert_eq!(
        ask(vec![vec![obj(7)], vec![obj(5), obj(6)]]),
        PlayerAction::ChooseMode(1)
    );
    assert_eq!(
        ask(vec![vec![obj(5), obj(6)], vec![obj(7)]]),
        PlayerAction::ChooseMode(0)
    );
}

/// A pile that lies face down is weighed by its number of cards and nothing
/// else: it names no card this seat could read. The better pile is taken for
/// the seat's own hand and the worse one given to an opponent's.
#[test]
fn a_face_down_pile_counts_its_cards() {
    let hidden = |n: u32| (0..n).map(ObjectId::face_down_in_pile).collect::<Vec<_>>();
    let ask = |mine: bool, down: u32, up: Vec<ObjectId>| {
        let mut v = view(0, &[20, 20], vec![]);
        v.looking_at = [20, 21]
            .map(|slot| {
                let card = permanent(obj(slot), ME, 2);
                carded(card, "Grizzly Bears", TypeSet::CREATURE)
            })
            .to_vec();
        v.stack = vec![permanent(obj(9), if mine { ME } else { THEM }, 0)];
        agent().act(
            &v,
            &Pending::ChoosePile {
                player: ME,
                piles: vec![hidden(down), up],
                label: None,
            },
        )
    };
    let (down, up) = (PlayerAction::ChooseMode(0), PlayerAction::ChooseMode(1));
    assert_eq!(ask(true, 3, vec![obj(20)]), down);
    assert_eq!(ask(true, 1, vec![obj(20), obj(21)]), up);
    assert_eq!(ask(true, 0, vec![obj(20)]), up);
    assert_eq!(ask(false, 3, vec![obj(20)]), up);
    assert_eq!(ask(false, 0, vec![obj(20)]), down);
}

#[test]
fn raging_river_keeps_the_best_blockers_on_different_sides() {
    let v = view(
        1,
        &[20, 20],
        vec![
            creature(5, THEM, 1, 1),
            creature(6, THEM, 5, 5),
            creature(7, THEM, 1, 1),
            creature(8, THEM, 4, 4),
        ],
    );
    let PlayerAction::ChooseObjects { objects } = agent().act(
        &v,
        &Pending::ChooseCards {
            player: THEM,
            options: vec![obj(5), obj(6), obj(7), obj(8)],
            min: 0,
            max: 4,
            prompt: ChoicePrompt::LeftPile,
            total: None,
        },
    ) else {
        panic!("a pile");
    };
    assert!(
        objects.contains(&obj(6)) != objects.contains(&obj(8)),
        "the 5/5 and the 4/4 are split: {objects:?}"
    );
}

#[test]
fn camouflage_piles_each_get_one_of_the_best_blockers() {
    let v = view(
        1,
        &[20, 20],
        vec![
            creature(5, THEM, 1, 1),
            creature(6, THEM, 5, 5),
            creature(7, THEM, 1, 1),
            creature(8, THEM, 4, 4),
        ],
    );
    let PlayerAction::ChooseObjects { objects } = agent().act(
        &v,
        &Pending::ChooseCards {
            player: THEM,
            options: vec![obj(5), obj(6), obj(7), obj(8)],
            min: 0,
            max: 4,
            prompt: ChoicePrompt::CamouflagePile { pile: 1, of: 2 },
            total: None,
        },
    ) else {
        panic!("a pile");
    };
    assert_eq!(objects, vec![obj(6), obj(5)], "the best and a third");
}

#[test]
fn another_players_may_preserves_unknown_controller_semantics() {
    static GAIN: [Effect; 1] = [Effect::MayDoFor {
        player: PlayerRel::Chosen,
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(4),
        }],
    }];
    static LOSE: [Effect; 1] = [Effect::MayDoFor {
        player: PlayerRel::Chosen,
        effects: &[Effect::LoseLife {
            amount: Amount::Fixed(4),
            target: PlayerRel::You,
        }],
    }];
    // This seat decides for an opposing source. Its acceptance must not
    // reinterpret either implicit "you" as the choosing seat.
    let v = view(0, &[20, 20], vec![creature(7, THEM, 1, 1)]);
    for effects in [&GAIN[..], &LOSE[..]] {
        assert_eq!(
            agent().act_with_context(
                &v,
                &may(None),
                &DecisionContext {
                    source: Some(obj(7)),
                    effects,
                    ..Default::default()
                },
            ),
            PlayerAction::YesNo(false),
        );
    }
}

#[test]
fn self_decking_is_refused_across_optional_draws_taxes_spells_and_flickers() {
    static DRAW_ONE: [Effect; 1] = [Effect::DrawCards {
        amount: Amount::Fixed(1),
    }];
    static PAY_TO_DRAW: [Effect; 1] = [Effect::PlayerMayPayThen {
        player: PlayerRel::You,
        mana: Amount::Fixed(1),
        effects: &DRAW_ONE,
    }];

    // Island Sanctuary: skip draw when library_count <= 1.
    let mut v = view(0, &[20, 20], vec![]);
    v.seats[0].library_count = 1;
    assert_eq!(
        agent().act(&v, &may(Some(sanctuary()))),
        PlayerAction::YesNo(true),
        "skip draw when drawing the last card would leave an empty library"
    );

    // Optional triggered draw (MayDo with None branch and DrawCards in context.effects).
    assert_eq!(
        agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(1)),
                effects: &DRAW_ONE,
                ..Default::default()
            }
        ),
        PlayerAction::YesNo(false),
        "optional triggered draw is declined when library_count <= draws"
    );
    v.seats[0].library_count = 2;
    assert_eq!(
        agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(1)),
                effects: &DRAW_ONE,
                ..Default::default()
            }
        ),
        PlayerAction::YesNo(true),
        "optional triggered draw is accepted when library_count > draws"
    );

    // PayTax for PlayerMayPayThen (e.g. Unifying Theory / Mentor of the Meek):
    // declined when library_count <= 1, paid when library_count >= 2.
    v.seats[0].mana_pool.colorless = 1;
    v.seats[0].library_count = 1;
    assert_eq!(
        agent().act_with_context(
            &v,
            &Pending::YesNo {
                player: ME,
                prompt: YesNoPrompt::PayTax { mana: 1 },
                source: None,
            },
            &DecisionContext {
                source: Some(obj(1)),
                effects: &PAY_TO_DRAW,
                ..Default::default()
            }
        ),
        PlayerAction::YesNo(false),
        "paying to draw is refused when library_count <= 1"
    );
    v.seats[0].library_count = 2;
    assert_eq!(
        agent().act_with_context(
            &v,
            &Pending::YesNo {
                player: ME,
                prompt: YesNoPrompt::PayTax { mana: 1 },
                source: None,
            },
            &DecisionContext {
                source: Some(obj(1)),
                effects: &PAY_TO_DRAW,
                ..Default::default()
            }
        ),
        PlayerAction::YesNo(true),
        "paying to draw is accepted when library_count >= 2"
    );

    // Divination (2 draws) and Baleful Strix (1 mandatory ETB draw) are refused
    // when their mandatory draws >= library_count.
    let divination = hand_card(1, "Divination");
    let strix = hand_card(2, "Baleful Strix");
    v.seats[0].library_count = 2;
    assert!(
        agent().spell_score(&v, divination.card) < 0,
        "Divination is refused at library_count == 2"
    );
    assert!(
        agent().spell_score(&v, strix.card) > 0,
        "Baleful Strix (1 draw) is still safe at library_count == 2"
    );
    v.seats[0].library_count = 1;
    assert!(
        agent().spell_score(&v, strix.card) < 0,
        "Baleful Strix is refused at library_count == 1"
    );
}

#[test]
fn graft_never_buffs_opponent_and_endure_favors_evasive_attackers_over_vanilla() {
    static GRAFT_EFFECTS: [Effect; 1] = [Effect::MayDo {
        effects: &[Effect::MoveCounterToEvent {
            kind: baylee_cards_dsl::CounterKind::P1P1,
        }],
    }];
    let mut flier = creature(2, ME, 2, 2);
    flier.keywords |= baylee_cards_dsl::KeywordSet::FLYING.bits();
    let v = view(
        0,
        &[20, 20],
        vec![
            creature(1, ME, 2, 2),
            flier,
            creature(3, THEM, 2, 2),
            creature(4, ME, 1, 1),
        ],
    );

    let yn = |prompt| Pending::YesNo {
        player: ME,
        prompt,
        source: None,
    };

    // Graft onto opponent's entering creature -> No.
    assert_eq!(
        agent().act_with_context(
            &v,
            &yn(YesNoPrompt::MayDo),
            &DecisionContext {
                source: Some(obj(1)),
                effects: &GRAFT_EFFECTS,
                event_object: Some(obj(3)),
                ..Default::default()
            },
        ),
        PlayerAction::YesNo(false)
    );
    // Graft from 2/2 onto friendly entering creature -> Yes.
    assert_eq!(
        agent().act_with_context(
            &v,
            &yn(YesNoPrompt::MayDo),
            &DecisionContext {
                source: Some(obj(1)),
                effects: &GRAFT_EFFECTS,
                event_object: Some(obj(4)),
                ..Default::default()
            },
        ),
        PlayerAction::YesNo(true)
    );
    // Graft from 1/1 vanilla onto 2/2 vanilla -> No (keeps 1/1 Graft creature alive).
    assert_eq!(
        agent().act_with_context(
            &v,
            &yn(YesNoPrompt::MayDo),
            &DecisionContext {
                source: Some(obj(4)),
                effects: &GRAFT_EFFECTS,
                event_object: Some(obj(1)),
                ..Default::default()
            },
        ),
        PlayerAction::YesNo(false)
    );

    // Endure on flier -> Yes (+1/+1 counters); Endure on vanilla -> No (N/N Spirit body).
    assert_eq!(
        agent().act_with_context(
            &v,
            &yn(YesNoPrompt::Endure(2)),
            &DecisionContext {
                source: Some(obj(2)),
                ..Default::default()
            },
        ),
        PlayerAction::YesNo(true)
    );
    assert_eq!(
        agent().act_with_context(
            &v,
            &yn(YesNoPrompt::Endure(2)),
            &DecisionContext {
                source: Some(obj(1)),
                ..Default::default()
            },
        ),
        PlayerAction::YesNo(false)
    );
}

/// The ability of `name` that offers other tokens.
fn tokens_instead(name: &str) -> AbilityRef {
    let card = baylee_cards::decks::by_name(name).expect("a card of that name in the pool");
    let index = baylee_cards::by_index(card)
        .expect("in the registry")
        .abilities
        .iter()
        .position(|ability| {
            matches!(
                ability,
                AbilityDef::Replacement(ReplacementRule::MayCreateTokensInstead { .. })
            )
        })
        .expect("the offer");
    AbilityRef::new(card, u32::try_from(index).expect("a short list"))
}

/// Tokens offered instead of others are taken when they are worth more: a
/// Clue rather than a 0/1, not rather than an Angel, and copies of a creature
/// that is worth more than either.
#[test]
fn tokens_instead_of_others_are_taken_when_they_are_worth_more() {
    static PLANT: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
        power: Some(0),
        toughness: Some(1),
        ..baylee_cards::tokens::SOLDIER_1_1_WHITE
    };
    const GIANTS: [Effect; 1] = [Effect::CreateTokenN {
        token: &baylee_cards::tokens::ANGEL_4_4_WHITE_FLYING,
        amount: Amount::Fixed(2),
    }];
    const PLANTS: [Effect; 1] = [Effect::CreateTokenN {
        token: &PLANT,
        amount: Amount::Fixed(3),
    }];
    let mut crown = carded(
        permanent(obj(8), ME, 0),
        "Mirrormind Crown",
        TypeSet::ARTIFACT,
    );
    crown.attached_to = Some(obj(9));
    let host = |power| PublicObject {
        mana_value: 5,
        base_power: Some(power),
        base_toughness: Some(power),
        ..creature(9, ME, power, power)
    };
    let ask = |name, power, effects| {
        let board = vec![crown.clone(), host(power), creature(7, ME, 1, 1)];
        agent().act_with_context(
            &view(0, &[20, 20], board),
            &may(Some(tokens_instead(name))),
            &DecisionContext {
                source: Some(obj(7)),
                effects,
                ..Default::default()
            },
        )
    };
    let (yes, no) = (PlayerAction::YesNo(true), PlayerAction::YesNo(false));
    assert_eq!(ask("Flitwing, Lyev Detective", 1, &GIANTS), no);
    assert_eq!(ask("Flitwing, Lyev Detective", 1, &PLANTS), yes);
    assert_eq!(ask("Mirrormind Crown", 6, &GIANTS), yes);
    assert_eq!(ask("Mirrormind Crown", 1, &PLANTS), yes);
}

/// Copies of the best creature, and of nothing where every copy would go to
/// the legend rule.
#[test]
fn tokens_that_may_be_copies_are_copies_of_the_best_creature() {
    let legend = PublicObject {
        supertypes: baylee_core::types::SupertypeSet::LEGENDARY,
        ..creature(5, ME, 7, 7)
    };
    let mut small = creature(6, THEM, 2, 2);
    small.name = "Small".into();
    let ask = |board: Vec<PublicObject>| {
        let options = board.iter().map(|o| o.id).collect();
        agent().act_with_context(
            &view(0, &[20, 20], board),
            &Pending::ChooseTargets {
                player: ME,
                options,
                player_options: vec![],
                min: 0,
                max: 1,
                reason: baylee_engine::choice::TargetPrompt::CopyOf,
            },
            &DecisionContext {
                source: Some(obj(7)),
                ability_index: Some(0),
                copying: Some(&[]),
                ..Default::default()
            },
        )
    };
    let copies = |objects| PlayerAction::ChooseTargets {
        objects,
        players: vec![],
    };
    assert_eq!(ask(vec![legend.clone(), small]), copies(vec![obj(6)]));
    assert_eq!(ask(vec![legend]), copies(vec![]));
}

/// Its own spell, whose X it announced: five is worth taking when it paid for
/// less and not when it paid for more.
#[test]
fn a_new_value_of_x_is_taken_only_when_it_is_higher() {
    static BECOMES_FIVE: [Effect; 1] = [Effect::MayDoOnceEachTurn {
        effects: &[Effect::EventXBecomes {
            value: Amount::Fixed(5),
        }],
    }];
    for (announced, takes) in [(0, true), (4, true), (5, false), (9, false)] {
        let mut spell = creature(2, ME, 0, 0);
        spell.chosen_x = Some(announced);
        let v = view(0, &[20, 20], vec![creature(1, ME, 5, 5), spell]);
        let answer = agent().act_with_context(
            &v,
            &Pending::YesNo {
                player: ME,
                prompt: YesNoPrompt::MayDo,
                source: None,
            },
            &DecisionContext {
                source: Some(obj(1)),
                effects: &BECOMES_FIVE,
                event_object: Some(obj(2)),
                ..Default::default()
            },
        );
        assert_eq!(answer, PlayerAction::YesNo(takes), "X = {announced}");
    }
}
