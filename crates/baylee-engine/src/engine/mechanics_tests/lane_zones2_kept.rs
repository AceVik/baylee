//! Cards in exile that are playable only while something is so, one found
//! creature for each opponent, and an ability a card in exile was given. The
//! first two were written by the lane "mixed2".

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    ActivationZone, Amount, Condition, Cost, CostFrom, CostPart, CostTo, Duration, ExilePermission,
    Filter, Modifier, MoveCost, PlayCostMode, PlayCount, PlaySource, PlayWindow, PlayerRel,
    RevealUntilFound, RevealUntilRest, TargetSpec, activated, spell,
};

const CARD: u32 = 9970;
const FIELD: u32 = 9971;
const WIZARD: u32 = 9972;
const RELIC: u32 = 9973;
const COSTLY: u32 = 9974;

static WITH_A_CREATURE: Condition = Condition::ControlCount(&Filter::CREATURE, 1);

/// "Look at the top two cards of your library and exile them face down. For as
/// long as they remain exiled, you may play them if you control a creature."
static FLAMES: &[AbilityDef] = &[spell!(&[Effect::ExileTopFaceDown {
    who: PlayerRel::You,
    count: Amount::Fixed(2),
    permission: ExilePermission::play(PlayWindow::WhileExiledIf(&WITH_A_CREATURE)),
}])];

fn begin(seed: u64, abilities: &'static [AbilityDef], hand: &[u32]) -> Bench {
    let make = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    bench_now(
        seed,
        vec![
            make(CARD, face("Rite", "{0}", TypeSet::SORCERY), abilities),
            make(FIELD, face("Field", "", TypeSet::LAND), &[]),
            make(WIZARD, creature_face("Wizard", "{0}", 1, 1), &[]),
            make(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), &[]),
            make(COSTLY, face("Machine", "{1}", TypeSet::ARTIFACT), &[]),
        ],
        [Seat::default().holding(hand), Seat::default()],
    )
}

fn put(engine: &mut Bench, id: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(id, zone, ZonePosition::Top, Cause::Effect)
        .expect("it moves");
}

/// Puts a card of my hand on top of my library.
fn on_top(engine: &mut Bench, index: u32) -> ObjectId {
    let id = the(engine, ZoneLocation::Hand(me()), index);
    put(engine, id, ZoneLocation::Library(me()));
    id
}

fn cast(engine: &mut Bench, index: u32) {
    let spell = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("the spell is offered");
    settle(engine, me());
}

/// Whether I am offered this card now, as a land or as a spell.
fn offered(engine: &Bench, id: ObjectId) -> bool {
    let (seat, legal) = offer(engine);
    assert_eq!(seat, me(), "I hold the priority");
    legal.lands.contains(&id) || legal.castable.contains(&id)
}

fn zone_of(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("a card stays one").zone
}

/// My next main phase, with the turn of the other player in between.
fn next_turn(engine: &mut Bench) {
    to_main(engine, them());
    to_main(engine, me());
}

// ------------------------------------------- playable while something is so

#[test]
fn cards_exiled_face_down_are_playable_only_while_i_control_a_creature() {
    let mut e = begin(9970, FLAMES, &[CARD, FIELD, RELIC, WIZARD]);
    to_main(&mut e, me());
    let (field, relic) = (on_top(&mut e, FIELD), on_top(&mut e, RELIC));
    cast(&mut e, CARD);
    for id in [field, relic] {
        let hidden = e.state().object(id).expect("exiled");
        assert_eq!(hidden.zone, Zone::Exile);
        assert!(hidden.status.contains(crate::object::Status::FACE_DOWN));
        assert!(!offered(&e, id), "I control no creature");
    }
    cast(&mut e, WIZARD);
    let wizard = the(&e, ZoneLocation::Battlefield, WIZARD);
    assert!(offered(&e, field) && offered(&e, relic));

    // It is no permission of this turn alone, and it comes and goes.
    next_turn(&mut e);
    assert!(offered(&e, field) && offered(&e, relic));
    put(&mut e, wizard, ZoneLocation::Hand(me()));
    next_turn(&mut e);
    assert!(!offered(&e, field) && !offered(&e, relic));
    cast(&mut e, WIZARD);
    assert!(offered(&e, field) && offered(&e, relic));

    e.apply(me(), PlayerAction::CastSpell { card: relic })
        .expect("a card exiled this way is cast");
    settle(&mut e, me());
    assert_eq!(zone_of(&e, relic), Zone::Battlefield);
    // Once it has left exile the right to it is over.
    put(&mut e, relic, ZoneLocation::Exile(me()));
    next_turn(&mut e);
    assert!(!offered(&e, relic) && offered(&e, field));
}

/// "Exile a card from your hand: Create a copy of this card. You may cast the
/// copy. Activate only during your turn and only if this card is exiled."
static CAST_A_COPY: AbilityDef = activated!(
    Cost {
        mana: baylee_core::mana!("{0}"),
        parts: &[CostPart::MoveCard(&MoveCost {
            from: CostFrom::YourHand,
            to: CostTo::Exile,
            filter: &Filter::Any,
        })],
    },
    &[Effect::Play {
        source: PlaySource::Subject(TargetSpec::ThisObject),
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::Normal,
        cast_only: true,
        copy: true,
        exile_instead_of_graveyard: false,
        optional: true,
    }],
    zone = ActivationZone::Exile,
    condition = Some(Condition::YourTurn)
);

/// "Exile cards from the top of your library until you exile a nonland card.
/// That card gains [the ability]."
static STACKED: &[AbilityDef] = &[spell!(&[Effect::RevealUntilThen {
    library: PlayerRel::You,
    filter: &Filter::NONLAND,
    count: Amount::Fixed(1),
    max_revealed: None,
    exile_while_revealing: true,
    found: RevealUntilFound::Exile,
    rest: RevealUntilRest::Exile,
    then: &[Effect::ModifyEvent {
        modifier: Modifier::GrantActivatedDefinition(&CAST_A_COPY),
        duration: Duration::Indefinitely,
    }],
}])];

/// The slot under which I am offered the ability of this card, if I am.
fn granted(engine: &Bench, card: ObjectId) -> Option<u32> {
    let Pending::Priority { player, legal } = engine.pending() else {
        panic!("a priority, not {:?}", engine.pending())
    };
    assert_eq!(*player, me());
    legal
        .abilities
        .iter()
        .find(|(source, _)| *source == card)
        .map(|(_, index)| *index)
}

/// The exiled card gives its copies again and again, each for a card out of
/// the hand and the mana cost; only its owner is offered it, only during their
/// turn, and only while it lies in exile.
#[test]
fn a_card_in_exile_uses_the_ability_it_was_given() {
    let mut e = begin(9974, STACKED, &[CARD, COSTLY, FIELD, WIZARD, WIZARD]);
    to_main(&mut e, me());
    let relic = on_top(&mut e, COSTLY);
    let field = on_top(&mut e, FIELD);
    cast(&mut e, CARD);
    assert_eq!(
        (zone_of(&e, relic), zone_of(&e, field)),
        (Zone::Exile, Zone::Exile)
    );
    assert_eq!(granted(&e, field), None, "the nonland card alone");
    let slot = granted(&e, relic).expect("the ability of the exiled card");

    let hand = objects(&e, ZoneLocation::Hand(me()), WIZARD);
    let permanents = |e: &Bench| e.state().zones.list(ZoneLocation::Battlefield).len();
    let before = permanents(&e);
    for (round, take) in [(0, true), (1, false)] {
        e.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Colorless, 1);
        e.refresh_offer();
        e.apply(
            me(),
            PlayerAction::ActivateAbility {
                source: relic,
                ability_index: slot,
            },
        )
        .expect("my turn, and a card to exile");
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            e.apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![hand[round]],
                },
            )
            .expect("a card of my hand");
        }
        walk_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards { .. } | Pending::YesNo { .. }
            )
        });
        assert_eq!(
            zone_of(&e, hand[round]),
            Zone::Exile,
            "the cost, then {:?}",
            e.pending()
        );
        let answer = match e.pending().clone() {
            Pending::ChooseCards { options, min, .. } => {
                assert_eq!((options.len(), min), (1, 0));
                PlayerAction::ChooseObjects {
                    objects: if take { options } else { vec![] },
                }
            }
            _ => PlayerAction::YesNo(take),
        };
        e.apply(me(), answer).expect("the copy is offered");
        settle(&mut e, me());
        assert_eq!(zone_of(&e, relic), Zone::Exile, "the card itself stays");
        assert_eq!(
            permanents(&e),
            before + 1,
            "one copy was cast and one was not"
        );
        assert_eq!(
            e.state().players[0].mana_pool.total(),
            u64::from(!take),
            "the copy costs what the card costs"
        );
    }
    assert_eq!(granted(&e, relic), None, "no card is left to exile");

    // Not during another player's turn, and not from another zone.
    put(&mut e, hand[0], ZoneLocation::Hand(me()));
    put(&mut e, hand[1], ZoneLocation::Hand(me()));
    e.refresh_offer();
    assert_eq!(granted(&e, relic), Some(slot));
    walk_until(&mut e, |e| {
        e.state().turn.active == them()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert_eq!(granted(&e, relic), None, "only during your turn");
    to_main(&mut e, me());
    assert_eq!(granted(&e, relic), Some(slot), "for good");
    put(&mut e, relic, ZoneLocation::Graveyard(me()));
    put(&mut e, relic, ZoneLocation::Exile(me()));
    e.refresh_offer();
    assert_eq!(granted(&e, relic), None, "another object now (CR 400.7)");
}

// ------------------------------------------- one of them for each opponent

/// "Reveal cards from the top of your library until you reveal two creature
/// cards. Put them onto the battlefield, then shuffle. They're goaded for the
/// rest of the game. For each of them, choose a different opponent. Each
/// opponent gains control of the permanent for which they were chosen."
static GIFTS: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
    first: &[Effect::RevealUntilThen {
        library: PlayerRel::You,
        filter: &Filter::CREATURE,
        count: Amount::Fixed(2),
        max_revealed: None,
        exile_while_revealing: false,
        found: RevealUntilFound::Battlefield {
            tapped: false,
            under_your_control: true,
        },
        rest: RevealUntilRest::ShuffleIntoLibrary,
        then: &[],
    }],
    then: &[
        Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[Effect::ModifyEvent {
                modifier: Modifier::Goaded,
                duration: Duration::Indefinitely,
            }],
        },
        Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[Effect::ChoosePlayerEx {
                chooser: PlayerRel::You,
                filter: baylee_cards_dsl::PlayerFilter::NotYetRemembered(PlayerRel::EachOpponent),
                random: false,
                remember: true,
                if_none: &[],
                then: &[Effect::GainControlAll {
                    filter: &Filter::Reference,
                    to: PlayerRel::Chosen,
                }],
            }],
        },
    ],
}])];

#[test]
fn each_opponent_gets_a_goaded_creature_of_its_own() {
    let third = PlayerId::new(2);
    let make = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut e = bench_now(
        9975,
        vec![
            make(CARD, face("Rite", "{0}", TypeSet::SORCERY), GIFTS),
            card(
                WIZARD,
                creature_face("Wizard", "{0}", 1, 1),
                // It must attack and cannot, so the turns pass by themselves.
                KeywordSet::DEFENDER,
                &[],
            ),
            make(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), &[]),
        ],
        [
            Seat::default().holding(&[CARD, WIZARD, WIZARD, RELIC]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    let mut wizards = objects(&e, ZoneLocation::Hand(me()), WIZARD);
    put(&mut e, wizards[1], ZoneLocation::Library(me()));
    let relic = on_top(&mut e, RELIC);
    put(&mut e, wizards[0], ZoneLocation::Library(me()));
    let rite = the(&e, ZoneLocation::Hand(me()), CARD);
    e.apply(me(), PlayerAction::CastSpell { card: rite })
        .expect("the spell is offered");
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    let Pending::ChoosePlayer { player, options } = e.pending().clone() else {
        unreachable!("walked to the question");
    };
    assert_eq!((player, options), (me(), vec![them(), third]));
    e.apply(me(), PlayerAction::ChoosePlayer(third))
        .expect("a legal choice");
    // Only one is left for the other, so there is nothing to choose.
    if let Pending::ChoosePlayer { options, .. } = e.pending().clone() {
        assert_eq!(options, [them()]);
        e.apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("a legal choice");
    }
    settle(&mut e, me());
    let mut seats: Vec<_> = wizards
        .iter()
        .map(|id| e.state().object(*id).expect("it entered").controller)
        .collect();
    seats.sort();
    assert_eq!(seats, [them(), third]);
    assert_eq!(zone_of(&e, relic), Zone::Library);
    // For the rest of the game, not until my next turn.
    to_main(&mut e, them());
    to_main(&mut e, third);
    to_main(&mut e, me());
    to_main(&mut e, them());
    wizards.retain(|id| !crate::combat::goad::goaders_of(e.state(), *id).contains(&me()));
    assert_eq!(wizards, []);
}
