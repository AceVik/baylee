//! The beta.6 findings `optional` answers: a "may" weighed, Camouflage
//! cast, False Orders' re-block taken, and the piles split by strength.

use super::*;
use baylee_cards_dsl::{Amount, Effect, MultiPlayerChoice, MultiPlayerChoiceAggregate, PlayerRel};
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::{CastModeDesc, CastModeKind};
use baylee_engine::engine::{DecisionContext, OfferedToken, OfferedTokens, TokenOfferOrder};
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

/// "You may pay 3 life. If you do, draw a card", asked as a bare "may": no
/// later question names the life, so it is weighed with the yes.
#[test]
fn a_may_that_takes_life_is_weighed_by_the_life_left() {
    static DRAWS: [Effect; 1] = [Effect::PlayerMayPayTogether(
        &baylee_cards_dsl::PriceTogether {
            player: PlayerRel::You,
            cost: baylee_cards_dsl::cost!(PayLife(3)),
            paid: &[Effect::DrawCards {
                amount: Amount::Fixed(1),
            }],
            unpaid: &[],
        },
    )];
    let pays = |life| {
        let board = view(0, &[life, 20], vec![creature(1, ME, 2, 2)]);
        agent().act_with_context(
            &board,
            &may(None),
            &DecisionContext {
                source: Some(obj(1)),
                effects: &DRAWS,
                ..Default::default()
            },
        ) == PlayerAction::YesNo(true)
    };
    assert!(pays(20));
    assert!(pays(9));
    assert!(!pays(8), "five life are kept, as for mana and life");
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

/// "Each player may …", asked by an opponent's card: a new hand for a small
/// one, life rather than a card only while there is enough of it, and a fair
/// trade only where others pay for it too.
#[test]
fn an_offer_to_every_player_is_taken_for_this_seats_own_gain() {
    const ASK: &[Effect] = &[Effect::AskPlayers {
        players: PlayerRel::EachPlayer,
        needs: baylee_cards_dsl::AskNeeds::Nothing,
    }];
    static WHEEL: [Effect; 1] = [Effect::CaptureAffected {
        first: ASK,
        then: &[
            Effect::DiscardHand {
                who: PlayerRel::RememberedPlayer,
            },
            Effect::DrawCardsFor {
                amount: Amount::Fixed(5),
                who: PlayerRel::RememberedPlayer,
            },
        ],
    }];
    static TOLL: [Effect; 1] = [Effect::CaptureAffected {
        first: ASK,
        then: &[
            Effect::DiscardForPlayers {
                who: PlayerRel::RememberedPlayer,
                count: 1,
            },
            Effect::LoseLife {
                amount: Amount::Fixed(3),
                target: PlayerRel::UnrememberedPlayer,
            },
        ],
    }];
    static TRADE: [Effect; 1] = [Effect::CaptureAffected {
        first: ASK,
        then: &[
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::RememberedPlayer,
            },
            Effect::DrawCards {
                amount: Amount::Players(PlayerRel::RememberedPlayer),
            },
        ],
    }];
    static QUEST: [Effect; 1] = [Effect::CaptureAffected {
        first: ASK,
        then: &[Effect::PlayersSearch {
            players: PlayerRel::RememberedPlayer,
            filter: &baylee_cards_dsl::Filter::LAND,
            count: Amount::Fixed(1),
            find: &baylee_cards_dsl::Find::BATTLEFIELD,
            shuffle: baylee_cards_dsl::SearchShuffle::Searched,
        }],
    }];
    let ask = |effects: &'static [Effect], lives: &[i32], hand: u32, library: u32| {
        let mut v = view(0, lives, vec![creature(7, THEM, 1, 1)]);
        v.seats[0].hand_count = hand;
        v.seats[0].library_count = library;
        let answer = agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(7)),
                effects,
                ..Default::default()
            },
        );
        answer == PlayerAction::YesNo(true)
    };
    assert!(ask(&WHEEL, &[20, 20], 2, 40), "five cards for two");
    assert!(!ask(&WHEEL, &[20, 20], 6, 40), "five cards for six");
    assert!(!ask(&WHEEL, &[20, 20], 2, 5), "the last five cards");
    assert!(!ask(&TOLL, &[20, 20], 2, 40), "a card for three life");
    assert!(ask(&TOLL, &[3, 20], 2, 40), "or the game");
    assert!(ask(&QUEST, &[20, 20], 2, 40), "a land for nothing");
    assert!(!ask(&TRADE, &[20, 20], 2, 40), "a card each in a duel");
    assert!(ask(&TRADE, &[20, 20, 20, 20], 2, 40), "a card each of four");
}

/// "Its controller may search their library" is read as the search it is, so
/// that whoever is asked takes it; beside another "you may" of the same ability
/// it is not, because the context does not say which of the two is asked.
#[test]
fn an_offered_search_is_read_only_where_nothing_else_is_offered() {
    use baylee_cards_dsl::{Filter, Find};
    const OTHERS: PlayerRel = PlayerRel::ControllerOfTarget;
    static SEARCH: [Effect; 1] = [Effect::SearchLibraryOf {
        library: OTHERS,
        owner_searches: true,
        filter: &Filter::BASIC_LAND,
        mana_value: None,
        finds: &[Find::BATTLEFIELD],
        optional: false,
    }];
    static DRAW: [Effect; 1] = [Effect::draw(1)];
    let offer = Effect::MayDoFor {
        player: OTHERS,
        effects: &SEARCH,
    };
    let other = Effect::MayDo { effects: &DRAW };
    assert_eq!(optional::may_branch(&[offer]), Some(Ok(&SEARCH[..])));
    assert_eq!(optional::may_branch(&[offer, offer]), Some(Ok(&SEARCH[..])));
    assert_eq!(optional::may_branch(&[offer, other]), Some(Err(())));
    assert_eq!(optional::may_branch(&[other, offer]), Some(Ok(&DRAW[..])));
}

/// "That player faces a villainous choice — they sacrifice a creature, or
/// they lose 2 life and you draw a card": the creature is worth more than
/// two life, until those are the last two.
#[test]
fn a_villainous_choice_is_answered_with_what_hurts_less() {
    static FACED: [Effect; 1] = [Effect::PlayersChooseMode(MultiPlayerChoice {
        players: PlayerRel::DamagedPlayer,
        labels: &["They sacrifice a creature", "They lose 2 life"],
        branches: &[
            &[Effect::SacrificeFilter {
                who: PlayerRel::EventPlayer,
                filter: &baylee_cards_dsl::Filter::CREATURE,
            }],
            &[
                Effect::LoseLife {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::EventPlayer,
                },
                Effect::DrawCards {
                    amount: Amount::Fixed(1),
                },
            ],
        ],
        secret: false,
        aggregate: MultiPlayerChoiceAggregate::PerModeChooser,
    })];
    let answer = |life: i32, mine: Vec<PublicObject>| {
        let mut board = vec![creature(7, THEM, 5, 5)];
        board.extend(mine);
        let v = view(0, &[life, 20], board);
        let mode = |index: usize| CastModeDesc {
            index: u32::try_from(index).expect("small"),
            kind: CastModeKind::Mode(index),
            cost: baylee_core::mana::ManaCost::ZERO,
        };
        agent().act_with_context(
            &v,
            &Pending::ChooseCastMode {
                player: v.seat,
                object: obj(7),
                options: vec![mode(0), mode(1)],
            },
            &DecisionContext {
                source: Some(obj(7)),
                effects: &FACED,
                ..Default::default()
            },
        )
    };
    assert_eq!(
        answer(20, vec![creature(1, ME, 6, 6)]),
        PlayerAction::ChooseMode(1)
    );
    assert_eq!(
        answer(2, vec![creature(1, ME, 6, 6)]),
        PlayerAction::ChooseMode(0)
    );
    assert_eq!(
        answer(20, vec![]),
        PlayerAction::ChooseMode(0),
        "nothing to sacrifice"
    );
}

/// Tokens offered instead of others are taken when they are worth more: a
/// Clue rather than a 0/1, not rather than an Angel, and with what the other
/// replacements add on either side.
#[test]
fn tokens_instead_of_others_are_taken_when_they_are_worth_more() {
    use OfferedToken::{Def, Unnamed};
    static PLANT: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
        power: Some(0),
        toughness: Some(1),
        ..baylee_cards::tokens::SOLDIER_1_1_WHITE
    };
    let (angel, plant) = (
        Def(&baylee_cards::tokens::ANGEL_4_4_WHITE_FLYING),
        Def(&PLANT),
    );
    let clue = Def(&baylee_cards::tokens::CLUE);
    let ask = |declined: &[(OfferedToken, u32)], accepted: &[(OfferedToken, u32)]| {
        let offer = OfferedTokens {
            declined: declined.to_vec(),
            accepted: accepted.to_vec(),
            order: TokenOfferOrder::Before,
        };
        agent().act_with_context(
            &view(0, &[20, 20], vec![creature(7, ME, 1, 1)]),
            &may(None),
            &DecisionContext {
                source: Some(obj(7)),
                tokens_instead: Some(&offer),
                ..Default::default()
            },
        )
    };
    let taken = PlayerAction::YesNo;
    assert_eq!(ask(&[(angel, 2)], &[(clue, 2)]), taken(false));
    assert_eq!(ask(&[(plant, 3)], &[(clue, 3)]), taken(true));
    assert_eq!(ask(&[(plant, 3), (angel, 3)], &[(clue, 3)]), taken(false));
    assert_eq!(ask(&[(plant, 1)], &[(clue, 1), (Unnamed, 1)]), taken(true));
    assert_eq!(
        ask(&[(angel, u32::MAX)], &[(Unnamed, u32::MAX)]),
        taken(false)
    );
}

/// "Target opponent may draw four cards. If they do, … you may cast a spell
/// from their hand for free. If they don't, two +1/+1 counters": four cards
/// are worth one spell, unless they are the last ones.
#[test]
fn four_cards_for_a_spell_out_of_this_seats_hand() {
    static THIEF: [Effect; 1] = [Effect::CaptureAffected {
        first: &[Effect::AskPlayers {
            players: PlayerRel::Chosen,
            needs: baylee_cards_dsl::AskNeeds::Draw(4),
        }],
        then: &[
            Effect::DrawCardsFor {
                amount: Amount::Fixed(4),
                who: PlayerRel::RememberedPlayer,
            },
            Effect::IfCondition {
                condition: baylee_cards_dsl::Condition::AmountCompare {
                    left: &Amount::Players(PlayerRel::RememberedPlayer),
                    op: baylee_cards_dsl::AmountCmp::AtLeast,
                    right: &Amount::Fixed(1),
                },
                then: &[
                    Effect::LookAtChosenHand,
                    Effect::Play {
                        source: baylee_cards_dsl::PlaySource::Zone {
                            zone: baylee_cards_dsl::ZoneRef::Hand,
                            owner: PlayerRel::Chosen,
                        },
                        filter: &baylee_cards_dsl::Filter::Any,
                        controller: PlayerRel::You,
                        count: baylee_cards_dsl::PlayCount::One,
                        cost: baylee_cards_dsl::PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true,
                    },
                ],
                otherwise: &[Effect::AddCounterFilter {
                    filter: &baylee_cards_dsl::Filter::This,
                    kind: baylee_cards_dsl::CounterKind::P1P1,
                    amount: Amount::Fixed(2),
                }],
            },
        ],
    }];
    let ask = |library: u32| {
        let mut v = view(0, &[20, 20], vec![creature(7, THEM, 4, 4)]);
        v.seats[0].hand_count = 2;
        v.seats[0].library_count = library;
        let answer = agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(7)),
                effects: &THIEF,
                ..Default::default()
            },
        );
        answer == PlayerAction::YesNo(true)
    };
    assert!(ask(40));
    assert!(!ask(4), "the last four cards");
}

/// What unspent mana becomes is asked about a color before colorless
/// (CR 616.1), whatever is resolving.
#[test]
fn unspent_mana_becomes_the_color() {
    let v = view(0, &[20, 20], vec![]);
    let ask = may(Some(AbilityRef::new(
        sanctuary().card,
        AbilityRef::UNSPENT_MANA,
    )));
    for effects in [
        &[][..],
        &[Effect::LoseLife {
            amount: Amount::Fixed(19),
            target: PlayerRel::You,
        }],
    ] {
        let context = DecisionContext {
            effects,
            ..DecisionContext::default()
        };
        assert_eq!(
            agent().act_with_context(&v, &ask, &context),
            PlayerAction::YesNo(true)
        );
    }
}

/// Seven new cards for the hand, offered by an opponent's trigger: taken for
/// fewer cards than that, and never by who would run out of library.
#[test]
fn a_new_hand_is_taken_for_a_smaller_one() {
    static OFFER: [Effect; 1] = [Effect::AsPlayer {
        who: PlayerRel::EventPlayer,
        effects: &[Effect::MayDo {
            effects: &[
                Effect::DiscardHand {
                    who: PlayerRel::You,
                },
                Effect::DrawCards {
                    amount: Amount::Fixed(7),
                },
                Effect::PlayerCounters {
                    who: PlayerRel::You,
                    kind: baylee_cards_dsl::counters::CONTRACT,
                    amount: Amount::Fixed(1),
                },
            ],
        }],
    }];
    for (hand, library, takes) in [(0, 40, true), (6, 40, true), (7, 40, false), (0, 7, false)] {
        let mut v = view(0, &[20, 20], vec![creature(1, THEM, 5, 3)]);
        v.seats[0].hand_count = hand;
        v.seats[0].library_count = library;
        let answer = agent().act_with_context(
            &v,
            &Pending::YesNo {
                player: ME,
                prompt: YesNoPrompt::MayDo,
                source: None,
            },
            &DecisionContext {
                source: Some(obj(1)),
                effects: &OFFER,
                ..Default::default()
            },
        );
        assert_eq!(
            answer,
            PlayerAction::YesNo(takes),
            "{hand} in hand, {library} left"
        );
    }
}

/// "You may put the same number and kind of counters on this": the row of the
/// ability says which they are.
#[test]
fn counters_put_again_are_taken_for_what_they_are() {
    use baylee_view::{CounterEntry, CounterKind, StackItem};
    static AGAIN: [Effect; 1] = [Effect::MayDo {
        effects: &[Effect::PutAllCountersFrom {
            donor: baylee_cards_dsl::CounterDonor::JustPut { one_of_each: false },
            target: baylee_cards_dsl::TargetSpec::ThisObject,
        }],
    }];
    for (kind, takes) in [
        (CounterKind::PLUS_ONE, true),
        (CounterKind::MINUS_ONE, false),
    ] {
        let mut v = view(0, &[20, 20], vec![creature(1, ME, 4, 4)]);
        let mut row = creature(9, ME, 0, 0);
        row.stack_item = Some(StackItem::Ability {
            source: obj(1),
            ability: None,
            text: None,
            rules: None,
            token: None,
        });
        row.counters = vec![CounterEntry { kind, count: 3 }];
        v.stack = vec![row];
        let answer = agent().act_with_context(
            &v,
            &may(None),
            &DecisionContext {
                source: Some(obj(1)),
                effects: &AGAIN,
                ..Default::default()
            },
        );
        assert_eq!(answer, PlayerAction::YesNo(takes), "{kind:?}");
    }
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
    (small.base_power, small.base_toughness) = (small.power, small.toughness);
    let instead_of = |token| OfferedTokens {
        declined: vec![(OfferedToken::Def(token), 2)],
        accepted: vec![(OfferedToken::Chosen, 2)],
        order: TokenOfferOrder::Only,
    };
    let soldiers = instead_of(&baylee_cards::tokens::SOLDIER_1_1_WHITE);
    let angels = instead_of(&baylee_cards::tokens::ANGEL_4_4_WHITE_FLYING);
    let ask = |board: Vec<PublicObject>, offer: Option<&OfferedTokens>| {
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
                copying: Some(&[]),
                tokens_instead: offer,
                ..Default::default()
            },
        )
    };
    let copies = |objects| PlayerAction::ChooseTargets {
        objects,
        players: vec![],
    };
    let both = vec![legend.clone(), small];
    assert_eq!(ask(both.clone(), Some(&soldiers)), copies(vec![obj(6)]));
    assert_eq!(ask(both, Some(&angels)), copies(vec![]));
    assert_eq!(ask(vec![legend.clone()], Some(&soldiers)), copies(vec![]));
    // A clone answers as it always has.
    assert_eq!(ask(vec![legend], None), copies(vec![obj(5)]));
}

#[test]
fn exert_attacker_prices_the_target_before_any_trigger_is_on_the_stack() {
    let dragon = carded(creature(1, ME, 4, 4), "Glorybringer", TypeSet::CREATURE);
    let ask = Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::Exert {
            attacker: dragon.id,
        },
        source: None,
    };
    let mut v = view(0, &[20, 20], vec![dragon]);
    assert_eq!(agent().act(&v, &ask), PlayerAction::YesNo(false));
    v.battlefield.push(carded(
        creature(2, THEM, 4, 4),
        "Serra Angel",
        TypeSet::CREATURE,
    ));
    assert_eq!(agent().act(&v, &ask), PlayerAction::YesNo(true));
}
