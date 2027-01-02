//! The single planar deck, played through the same questions as a plain game.

mod chance;
mod types;

use super::mechanics_tests::{
    Bench, add_pool, card, creature_face, offer, settle, to_main, walk_until,
};
use super::synthetic::{SyntheticLookup, forest, keep_mulligans, land_face, preset, tapped};
use super::*;
use crate::choice::{ArrangePrompt, GrantedActionKind};
use crate::event::GameEvent;
use crate::rng::GameRng;
use baylee_cards_dsl::{
    AbilityDef, Amount, CardDef, CounterKind, Duration, Effect, FaceDef, Filter, KeywordSet, Layer,
    Modifier, PlayerRel, SpecialActionCost, StaticAbility, Trigger, TriggerZone, ZoneRef,
    triggered,
};
use baylee_core::ids::{CardIndex, GrantedActionId};
use baylee_core::mana::ManaColor;
use baylee_core::planar::PlanarFace;
use baylee_core::preset::{DeckEntry, GamePreset, PlanarSet, Planechase};
use baylee_core::types::TypeSet;

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const ROLL: PlayerAction = PlayerAction::TakeGrantedAction {
    id: GrantedActionId::PLANAR_ROLL,
};
const HILL: u32 = 901_001;
const DALE: u32 = 901_002;
const C: PlayerId = PlayerId::new(2);
const D: PlayerId = PlayerId::new(3);

static VISITS: &[AbilityDef] = &[
    triggered!(
        Trigger::PlaneswalkedTo,
        &[Effect::GainLife {
            amount: Amount::Fixed(1)
        }],
        zone = TriggerZone::Command
    ),
    triggered!(
        Trigger::PlaneswalkedAway,
        &[Effect::GainLife {
            amount: Amount::Fixed(2)
        }],
        zone = TriggerZone::Command
    ),
    triggered!(
        Trigger::ChaosEnsues,
        &[Effect::GainLife {
            amount: Amount::Fixed(4)
        }],
        zone = TriggerZone::Command
    ),
];

fn plane(index: u32, name: &'static str, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        FaceDef {
            types: TypeSet::PLANE,
            ..land_face(name)
        },
        KeywordSet::EMPTY,
        abilities,
    )
}

fn entry(table: &GamePreset, index: u32) -> DeckEntry {
    DeckEntry {
        card: CardIndex::new(index),
        ..table.seats[0].deck[0]
    }
}

fn table(deck: &[u32], field: &[u32]) -> GamePreset {
    let mut table = preset(901, field);
    table.house_rules.modes.planechase = Some(Planechase {
        sets: vec![PlanarSet::First2009],
    });
    table.house_rules.planar_deck = deck.iter().map(|&index| entry(&table, index)).collect();
    table
}

fn game(table: &GamePreset, cards: Vec<&'static CardDef>) -> Bench {
    Engine::new(table, SyntheticLookup::new(cards)).unwrap()
}

fn hill(field: &[u32]) -> Bench {
    let mut game = game(&table(&[HILL], field), vec![plane(HILL, "Hill", &[])]);
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    game
}

fn up(game: &Bench) -> ObjectId {
    game.state.planar.as_ref().unwrap().face_up.unwrap()
}

fn cost(game: &Bench) -> Option<u32> {
    let (_, legal) = offer(game);
    let action = legal
        .granted_actions
        .iter()
        .find(|action| action.id == GrantedActionId::PLANAR_ROLL)?;
    assert_eq!(action.effect, GrantedActionKind::RollPlanarDie);
    assert_eq!(action.source.object, up(game));
    let SpecialActionCost::Mana(price) = action.cost else {
        panic!("roll without mana cost")
    };
    Some(price.generic_total())
}

fn rolls(game: &Bench) -> Vec<PlanarFace> {
    game.state
        .journal
        .entries()
        .iter()
        .filter_map(|row| match row.event {
            GameEvent::PlanarDieRolled { face, .. } => Some(face),
            _ => None,
        })
        .collect()
}

/// Pick a table stream by its next draw. The roll still goes through
/// payment, the game RNG and the ordinary trigger scan.
fn next_face(game: &mut Bench, side: u64) {
    game.state.rng = (0..1000)
        .map(GameRng::new)
        .find(|rng| rng.clone().below(6) == side)
        .unwrap();
}

fn stack(game: &Bench) -> &[ObjectId] {
    game.state.zones.list(ZoneLocation::Stack)
}

fn top(game: &Bench) -> &crate::object::GameObject {
    game.state.object(*stack(game).last().unwrap()).unwrap()
}

/// A resolving effect can roll when no special action is legal.
fn effect_roll(game: &mut Bench, player: PlayerId, side: u64) {
    next_face(game, side);
    crate::planar::roll(&mut game.state, player);
    game.awaiting_answer = false;
    game.after_action(game.state.turn.active);
    game.run_until_choice();
}

#[test]
fn cr_901_5_the_starting_plane_triggers_nothing() {
    let mut game = game(&table(&[HILL], &[]), vec![plane(HILL, "Hill", VISITS)]);
    game.apply(A, PlayerAction::MulliganKeep).unwrap();
    assert!(game.state.planar.as_ref().unwrap().face_up.is_none());
    game.apply(B, PlayerAction::MulliganKeep).unwrap();
    let id = up(&game);
    assert!(
        game.state
            .journal
            .entries()
            .iter()
            .any(|e| matches!(e.event,
        GameEvent::Planeswalked { player: A, from: None, to } if to == id))
    );
    assert!(stack(&game).is_empty());
    to_main(&mut game, A);
    assert_eq!(game.state.players[0].life, 20);
}

#[test]
fn cr_103_6_and_901_5_the_last_opening_hand_action_precedes_the_plane() {
    static FIRST: &[AbilityDef] = &[AbilityDef::Replacement(
        baylee_cards_dsl::ReplacementRule::OpeningHandOnBattlefield,
    )];
    let mut settings = table(&[HILL], &[]);
    settings.seats[1].starting_hand = Some(vec![entry(&settings, DALE)]);
    let early = card(DALE, land_face("Camp"), KeywordSet::EMPTY, FIRST);
    let mut game = game(&settings, vec![plane(HILL, "Hill", VISITS), early]);
    game.apply(A, PlayerAction::MulliganKeep).unwrap();
    game.apply(B, PlayerAction::MulliganKeep).unwrap();
    assert!(matches!(game.pending(), Pending::YesNo { player: B, .. }));
    assert!(game.state.planar.as_ref().unwrap().face_up.is_none());
    game.apply(B, PlayerAction::YesNo(true)).unwrap();
    check_owner(&game, A);
    assert_eq!(game.state.battlefield_seen().count(), 1);
    assert!(stack(&game).is_empty());
}

#[test]
fn cr_800_4k_the_starting_player_concedes_before_the_plane_appears() {
    let mut game = game(&four_seats(false), vec![plane(HILL, "Hill", VISITS)]);
    game.apply(A, PlayerAction::Concede).unwrap();
    assert!(game.state.planar.as_ref().unwrap().face_up.is_none());
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    check_owner(&game, B);
    assert_eq!(game.state.turn.active, B);
    assert!(stack(&game).is_empty());
}

#[test]
fn cr_901_8_and_901_9c_the_rollers_sourceless_trigger_can_be_answered() {
    let mut game = hill(&[]);
    let first = up(&game);
    next_face(&mut game, 0);
    game.apply(A, ROLL).unwrap();
    assert_eq!(stack(&game).len(), 1);
    assert_eq!(top(&game).controller, A);
    assert_eq!(top(&game).ability.unwrap().source, ObjectId::NO_SOURCE);
    assert_eq!(game.state.names.get(top(&game).base.name), "Planeswalk");
    assert_eq!(cost(&game), None);
    game.apply(A, PlayerAction::PassPriority).unwrap();
    assert_eq!(offer(&game).0, B);
    assert!(game.apply(B, ROLL).is_err());
    effect_roll(&mut game, B, 0);
    assert_eq!(stack(&game).len(), 2);
    assert_eq!(top(&game).controller, B);
    assert_eq!(
        game.state.planar.as_ref().unwrap().rolls.as_slice(),
        &[1, 0]
    );
    walk_until(&mut game, |g| stack(g).len() == 1);
    let second = up(&game);
    assert_ne!(first, second);
    assert!(game.state.zones.contains(second, ZoneLocation::Command(A)));
    settle(&mut game, A);
    assert_ne!(second, up(&game));
    assert_eq!(rolls(&game).len(), 2);
}

#[test]
fn cr_311_7_and_901_9b_chaos_belongs_to_the_planar_controller() {
    let mut game = game(&table(&[HILL], &[]), vec![plane(HILL, "Hill", VISITS)]);
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    effect_roll(&mut game, B, 1);
    assert_eq!(stack(&game).len(), 1);
    assert_eq!(top(&game).controller, A);
    assert_eq!(top(&game).ability.unwrap().source, up(&game));
    settle(&mut game, A);
    assert_eq!(game.state.players[0].life, 24);
    assert_eq!(cost(&game), Some(0));
}

#[test]
fn cr_311_7_a_revealed_chaos_source_is_not_the_face_up_plane() {
    static SOURCE: &[AbilityDef] = &[
        AbilityDef::Static(StaticAbility {
            filter: Filter::Any,
            layer: Layer::Text,
            modifier: Modifier::ExtraLandDrops(2),
            source_zone: ZoneRef::Command,
            condition: None,
        }),
        triggered!(
            Trigger::ChaosEnsues,
            &[Effect::DrawCards {
                amount: Amount::Fixed(1)
            }],
            zone = TriggerZone::Command
        ),
    ];
    let mut game = game(
        &table(&[HILL, DALE], &[]),
        vec![plane(HILL, "Hill", SOURCE), plane(DALE, "Dale", SOURCE)],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let before = game.state.planar.clone();
    let events = game.state.journal.entries().len();
    let entry = before.as_ref().unwrap().deck[0];
    let revealed = crate::planar::create_plane(&mut game.state, A, entry);
    game.sync_static_effects();
    assert_eq!(game.state.planar, before);
    assert_eq!(game.state.journal.entries().len(), events);
    assert_eq!(crate::casting::land_drops_allowed(&game.state, A), 3);
    assert!(
        !game
            .state
            .zones
            .contains(revealed, ZoneLocation::Command(A))
    );
    let source = game.state.object(revealed).unwrap();
    assert_eq!(source.owner, A);
    assert_eq!(source.card.unwrap().index, entry.card);
    assert_eq!(source.abilities(&game.lookup).len(), 2);
    next_face(&mut game, 1);
    game.apply(A, ROLL).unwrap();
    assert_eq!(stack(&game).len(), 1);
    assert_eq!(top(&game).ability.unwrap().source, up(&game));
}

#[test]
fn cr_311_7_and_901_15c_revealed_planes_go_under_in_the_chosen_order() {
    let cards = ["Hill", "Dale", "Fen", "Reach", "Grove"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| plane(HILL + u32::try_from(i).unwrap(), name, &[]))
        .collect::<Vec<_>>();
    let entries = cards.iter().map(|c| c.index.get()).collect::<Vec<_>>();
    let mut game = game(&table(&entries, &[]), cards);
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let active = up(&game);
    let deck = game.state.planar.as_ref().unwrap().deck.clone();
    let [one, two, three] = [deck[3], deck[2], deck[1]]
        .map(|entry| crate::planar::create_plane(&mut game.state, A, entry));
    let library = game.state.zones.list(ZoneLocation::Library(A))[0];
    let before = game.snapshot_hash();
    for bad in [&[library][..], &[active], &[one, one, two]] {
        assert!(!crate::planar::put_back(&mut game.state, bad));
        assert_eq!(before, game.snapshot_hash());
    }
    assert!(crate::planar::put_back(&mut game.state, &[two, one, three]));
    assert_eq!(
        game.state.planar.as_ref().unwrap().deck,
        [deck[1], deck[3], deck[2], deck[0]]
    );
    assert_eq!(up(&game), active);
    for id in [one, two, three] {
        assert!(game.state.object(id).is_none());
    }
}

#[test]
fn cr_603_3b_and_901_11b_walking_away_and_arriving_are_ordered_together() {
    let mut settings = table(&[HILL, DALE], &[]);
    settings.house_rules.order_triggers = true;
    let mut game = game(
        &settings,
        vec![plane(HILL, "Hill", VISITS), plane(DALE, "Dale", VISITS)],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let old = up(&game);
    next_face(&mut game, 0);
    game.apply(A, ROLL).unwrap();
    walk_until(&mut game, |g| up(g) != old);
    let Pending::Arrange {
        prompt: ArrangePrompt::TriggerOrder,
        player: A,
        ..
    } = game.pending()
    else {
        panic!("no order question: {:?}", game.pending())
    };
    let triggers = game.queued_triggers();
    assert_eq!(triggers.len(), 2);
    let find = |id| triggers.iter().find(|t| t.loc.source == id).unwrap().handle;
    game.apply(
        A,
        PlayerAction::Arrange {
            piles: vec![vec![find(old), find(up(&game))]],
        },
    )
    .unwrap();
    assert_eq!(top(&game).ability.unwrap().source, old);
    walk_until(&mut game, |g| stack(g).len() == 1);
    assert_eq!(game.state.players[0].life, 22);
    settle(&mut game, A);
    assert_eq!(game.state.players[0].life, 23);
}

#[test]
fn cr_701_31b_and_311_6_the_old_plane_goes_under_as_a_new_object() {
    let mut game = game(
        &table(&[HILL, DALE], &[]),
        vec![plane(HILL, "Hill", &[]), plane(DALE, "Dale", &[])],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let old = up(&game);
    let first = game.state.object(old).unwrap().card;
    game.state
        .object_mut(old)
        .unwrap()
        .counters
        .add(CounterKind::Charge, 2);
    effect_roll(&mut game, B, 0);
    settle(&mut game, A);
    assert!(game.state.object(old).is_none());
    assert_ne!(game.state.object(up(&game)).unwrap().card, first);
    effect_roll(&mut game, A, 0);
    settle(&mut game, A);
    assert_ne!(up(&game), old);
    let returned = game.state.object(up(&game)).unwrap();
    assert_eq!(returned.card, first);
    assert_eq!(returned.counters.get(CounterKind::Charge), 0);
}

#[test]
fn cr_901_9d_any_die_hears_a_planar_roll_but_a_number_does_not() {
    static OBSERVERS: &[AbilityDef] = &[
        triggered!(
            Trigger::DieRolled {
                who: PlayerRel::You,
                min_result: None
            },
            &[Effect::GainLife {
                amount: Amount::Fixed(1)
            }]
        ),
        triggered!(
            Trigger::DiceRolledOnce {
                who: PlayerRel::You,
                capture_max: false
            },
            &[Effect::GainLife {
                amount: Amount::Fixed(2)
            }]
        ),
        triggered!(
            Trigger::DieRolled {
                who: PlayerRel::You,
                min_result: Some(1)
            },
            &[Effect::GainLife {
                amount: Amount::Fixed(4)
            }]
        ),
    ];
    let watcher = card(DALE, land_face("Watcher"), KeywordSet::EMPTY, OBSERVERS);
    let mut game = game(
        &table(&[HILL], &[DALE]),
        vec![plane(HILL, "Hill", &[]), watcher],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    next_face(&mut game, 2);
    game.apply(A, ROLL).unwrap();
    assert_eq!(stack(&game).len(), 2);
    settle(&mut game, A);
    assert_eq!(game.state.players[0].life, 23);
}

#[test]
fn cr_103_7_the_mode_leaves_the_opening_hands_as_they_were() {
    let mut settings = table(&[HILL, DALE], &[]);
    for seat in &mut settings.seats {
        seat.starting_hand = None;
        for card in seat.deck.iter_mut().step_by(2) {
            card.card = baylee_core::generated::index::ISLAND;
        }
    }
    let with = game(
        &settings,
        vec![plane(HILL, "Hill", &[]), plane(DALE, "Dale", &[])],
    );
    settings.house_rules.modes.planechase = None;
    settings.house_rules.planar_deck.clear();
    let plain = game(&settings, vec![]);
    for player in [A, B] {
        for loc in [ZoneLocation::Hand(player), ZoneLocation::Library(player)] {
            assert_eq!(plain.state.zones.list(loc), with.state.zones.list(loc));
        }
    }
    assert_eq!(plain.state.rng.calls() + 1, with.state.rng.calls());
    assert!(with.state.zones.list(ZoneLocation::Command(A)).is_empty());
}

#[test]
fn cr_901_15a_only_distinct_planes_in_the_communal_deck() {
    for deck in [
        vec![forest()],
        vec![HILL, HILL],
        vec![HILL, DALE],
        vec![u32::MAX],
    ] {
        let lookup = SyntheticLookup::new(vec![plane(HILL, "Hill", &[]), plane(DALE, "Hill", &[])]);
        assert!(Engine::new(&table(&deck, &[]), lookup).is_err());
    }
}

fn four_seats(giant: bool) -> GamePreset {
    let mut settings = table(&[HILL], &[]);
    settings.seats.extend_from_within(..);
    if giant {
        settings.house_rules.two_headed_giant = true;
        for (seat, team) in settings.seats.iter_mut().zip([1, 2, 1, 2]) {
            seat.team = Some(team);
        }
    }
    settings
}

fn check_owner(game: &Bench, player: PlayerId) {
    let plane = game.state.object(up(game)).unwrap();
    assert_eq!(game.state.planar.as_ref().unwrap().controller, player);
    assert_eq!(plane.owner, player);
    assert_eq!(plane.controller, player);
    assert_eq!(plane.base_controller, player);
    assert_eq!(plane.zone_owner, Some(player));
    for seat in &game.state.players {
        assert_eq!(
            game.state
                .zones
                .contains(plane.id, ZoneLocation::Command(seat.id)),
            seat.id == player
        );
    }
}

#[test]
fn cr_311_2_and_903_6_the_plane_shares_command_with_a_commander() {
    let mut settings = table(&[HILL], &[]);
    settings.format = baylee_core::preset::FormatId::Commander;
    for seat in &mut settings.seats {
        seat.commanders.push(DeckEntry {
            card: baylee_core::generated::index::ISAMARU_HOUND_OF_KONDA,
            ..seat.deck[0]
        });
    }
    let mut game = game(&settings, vec![plane(HILL, "Hill", &[])]);
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    assert_eq!(game.state.zones.list(ZoneLocation::Command(A)).len(), 2);
    assert!(!game.state.battlefield_seen().any(|id| id == up(&game)));
    assert!(!offer(&game).1.castable_once_paid(up(&game)));
    to_main(&mut game, B);
    check_owner(&game, B);
    assert_eq!(game.state.zones.list(ZoneLocation::Command(A)).len(), 1);
    assert_eq!(game.state.zones.list(ZoneLocation::Command(B)).len(), 2);
}

#[test]
fn cr_311_4_a_static_changes_what_can_be_paid_only_on_its_plane() {
    static DISCOUNT: &[AbilityDef] = &[AbilityDef::Static(StaticAbility {
        filter: Filter::CREATURE,
        layer: Layer::Text,
        modifier: Modifier::SpellsCostLess(1),
        source_zone: ZoneRef::Command,
        condition: None,
    })];
    const BODY: u32 = 901_003;
    let mut settings = table(&[HILL, DALE], &[forest()]);
    settings.seats[0].starting_hand = Some(vec![entry(&settings, BODY)]);
    let body = card(
        BODY,
        creature_face("Climber", "{1}{G}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let mut game = game(
        &settings,
        vec![
            plane(HILL, "Hill", DISCOUNT),
            plane(DALE, "Dale", &[]),
            body,
        ],
    );
    game.state
        .planar
        .as_mut()
        .unwrap()
        .deck
        .sort_by_key(|e| std::cmp::Reverse(e.card));
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let spell = game.state.zones.list(ZoneLocation::Hand(A))[0];
    add_pool(&mut game, A, ManaColor::Green, 1);
    assert!(offer(&game).1.castable.contains(&spell));
    next_face(&mut game, 0);
    game.apply(A, ROLL).unwrap();
    settle(&mut game, A);
    assert!(!offer(&game).1.castable.contains(&spell));
    assert!(offer(&game).1.payable.contains(&spell));
    add_pool(&mut game, A, ManaColor::Green, 1);
    assert!(offer(&game).1.castable.contains(&spell));
}

#[test]
fn cr_901_11_and_702_26f_the_grant_expires_even_while_the_permanent_is_phased_out() {
    static GIFT: &[AbilityDef] = &[triggered!(
        Trigger::ChaosEnsues,
        &[Effect::CreateContinuousEffect {
            filter: &Filter::CREATURE,
            layer: Layer::PtModify,
            modifier: Modifier::ModifyPT(2, 2),
            duration: Duration::UntilPlaneswalk,
        }],
        zone = TriggerZone::Command
    )];
    let body = card(
        DALE,
        creature_face("Visitor", "{1}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let mut game = game(
        &table(&[HILL], &[DALE]),
        vec![plane(HILL, "Hill", GIFT), body],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let visitor = game.state.battlefield_seen().next().unwrap();
    let power = |g: &Bench| g.state.object(visitor).unwrap().characteristics().power;
    next_face(&mut game, 1);
    game.apply(A, ROLL).unwrap();
    settle(&mut game, A);
    assert_eq!(power(&game), Some(3));
    to_main(&mut game, B);
    assert_eq!(power(&game), Some(3));
    let id = up(&game);
    game.state.phase_out(&[visitor, id]);
    assert!(game.state.battlefield_seen().next().is_none());
    assert!(
        !game
            .state
            .object(id)
            .unwrap()
            .status
            .contains(crate::object::Status::PHASED_OUT)
    );
    next_face(&mut game, 0);
    game.apply(B, ROLL).unwrap();
    assert!(
        game.state
            .effects
            .iter()
            .any(|e| e.duration == Duration::UntilPlaneswalk)
    );
    settle(&mut game, B);
    assert!(
        !game
            .state
            .effects
            .iter()
            .any(|e| e.duration == Duration::UntilPlaneswalk)
    );
    to_main(&mut game, A);
    assert!(game.state.battlefield_seen().any(|id| id == visitor));
    assert_eq!(power(&game), Some(1));
}

#[test]
fn cr_702_26b_a_phased_out_observer_misses_the_roll() {
    static WATCH: &[AbilityDef] = &[triggered!(
        Trigger::DieRolled {
            who: PlayerRel::EachPlayer,
            min_result: None
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1)
        }]
    )];
    let watcher = card(DALE, land_face("Watcher"), KeywordSet::EMPTY, WATCH);
    let mut game = game(
        &table(&[HILL], &[DALE]),
        vec![plane(HILL, "Hill", &[]), watcher],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let id = game.state.battlefield_seen().next().unwrap();
    game.state.phase_out(&[id]);
    next_face(&mut game, 2);
    game.apply(A, ROLL).unwrap();
    assert!(stack(&game).is_empty());
    game.state.phase_in(id);
    effect_roll(&mut game, B, 3);
    assert_eq!(stack(&game).len(), 1);
    settle(&mut game, A);
    assert_eq!(game.state.players[0].life, 21);
}

#[test]
fn cr_901_15_a_fork_deals_the_hidden_planes_from_public_facts_alone() {
    let cards = ["Hill", "Dale", "Fen", "Reach", "Grove", "Shore"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| plane(HILL + u32::try_from(i).unwrap(), name, &[]))
        .collect::<Vec<_>>();
    let entries = cards.iter().map(|c| c.index.get()).collect::<Vec<_>>();
    let mut game = game(&table(&entries, &[forest()]), cards);
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    next_face(&mut game, 2);
    game.apply(A, ROLL).unwrap();
    let before = game.snapshot_hash();
    let signature = game.state.loop_signature();
    let fork = game.fork_for(A, DeckKnowledge::Known, 501).unwrap();
    assert_eq!(before, game.snapshot_hash());
    assert_eq!(up(&fork), up(&game));
    assert_eq!(cost(&fork), Some(1));
    let log = format!("{:?}", game.state.journal.entries());
    let shown = format!("{:?}", game.state.planar);
    let fingerprint = game.fingerprint();
    game.state.planar.as_mut().unwrap().deck.reverse();
    assert_ne!(fingerprint, game.fingerprint());
    assert_ne!(before, game.snapshot_hash());
    assert_ne!(signature, game.state.loop_signature());
    assert_eq!(log, format!("{:?}", game.state.journal.entries()));
    assert_eq!(shown, format!("{:?}", game.state.planar));
    let twin = game.fork_for(A, DeckKnowledge::Known, 501).unwrap();
    assert_eq!(fork.state.planar, twin.state.planar);
    assert_eq!(fork.fingerprint(), twin.fingerprint());
    let other = game.fork_for(A, DeckKnowledge::Known, 502).unwrap();
    assert_ne!(
        fork.state.planar.unwrap().deck,
        other.state.planar.unwrap().deck
    );
}

#[test]
fn cr_311_5_and_901_15b_control_changes_keep_the_plane_and_its_counters() {
    let mut game = hill(&[]);
    let id = up(&game);
    check_owner(&game, A);
    game.state
        .object_mut(id)
        .unwrap()
        .counters
        .add(CounterKind::Charge, 3);
    let version = game.state.object(id).unwrap().version;
    to_main(&mut game, B);
    check_owner(&game, B);
    assert_eq!(up(&game), id);
    assert_eq!(game.state.object(id).unwrap().version, version);
    assert_eq!(
        game.state
            .object(id)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        3
    );
    assert_eq!(
        game.state
            .journal
            .entries()
            .iter()
            .filter(|e| matches!(e.event, GameEvent::Planeswalked { .. }))
            .count(),
        1
    );
}

#[test]
fn cr_500_7_and_901_9_an_extra_turn_of_the_same_player_resets_the_price() {
    let mut game = hill(&[]);
    next_face(&mut game, 3);
    game.apply(A, ROLL).unwrap();
    assert_eq!(cost(&game), None);
    game.state.extra_turns.push_front(A);
    walk_until(&mut game, |g| {
        g.state.turn.number == 2 && g.state.turn.phase == Phase::FirstMain
    });
    assert_eq!(game.state.turn.active, A);
    assert_eq!(cost(&game), Some(0));
    check_owner(&game, A);
    to_main(&mut game, B);
    check_owner(&game, B);
}

#[test]
fn cr_800_4p_and_901_6_the_next_survivor_inherits_before_the_controller_leaves() {
    let mut game = game(&four_seats(false), vec![plane(HILL, "Hill", &[])]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    to_main(&mut game, A);
    let id = up(&game);
    game.apply(B, PlayerAction::Concede).unwrap();
    check_owner(&game, A);
    game.apply(A, PlayerAction::Concede).unwrap();
    assert_eq!(game.state.turn.active, A);
    check_owner(&game, C);
    game.state.extra_turns.push_front(D);
    to_main(&mut game, D);
    check_owner(&game, D);
    assert_eq!(up(&game), id);
}

#[test]
fn cr_704_5a_and_800_4p_a_single_handover_skips_all_simultaneous_losses() {
    let mut game = game(&four_seats(false), vec![plane(HILL, "Hill", &[])]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    to_main(&mut game, A);
    let id = up(&game);
    game.state.players[0].life = 0;
    game.state.players[1].life = 0;
    let _ = crate::sba::run(&mut game.state, &game.lookup);
    assert!(game.state.has_left(A) && game.state.has_left(B));
    check_owner(&game, C);
    assert_eq!(up(&game), id);
    assert_eq!(
        game.state
            .journal
            .entries()
            .iter()
            .filter(|row| matches!(row.event, GameEvent::Planeswalked { .. }))
            .count(),
        1
    );
}

#[test]
fn cr_800_4a_the_rollers_departure_removes_the_pending_walk() {
    let mut game = game(&four_seats(false), vec![plane(HILL, "Hill", &[])]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    to_main(&mut game, A);
    let id = up(&game);
    next_face(&mut game, 0);
    game.apply(A, ROLL).unwrap();
    assert_eq!(stack(&game).len(), 1);
    game.apply(A, PlayerAction::Concede).unwrap();
    assert!(stack(&game).is_empty());
    assert_eq!(up(&game), id);
    check_owner(&game, B);
}

#[test]
fn cr_810_8b_and_901_12b_the_other_captain_inherits_when_a_head_concedes() {
    let mut settings = four_seats(true);
    settings.house_rules.starting_player = Some(C.get());
    let mut game = game(&settings, vec![plane(HILL, "Hill", &[])]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    to_main(&mut game, A);
    check_owner(&game, A);
    game.apply(C, PlayerAction::Concede).unwrap();
    check_owner(&game, B);
    assert!(matches!(game.pending(), Pending::GameOver(_)));
}

#[test]
fn cr_901_12c_a_static_includes_both_heads_and_a_trigger_has_one_controller() {
    static HIGH_GROUND: &[AbilityDef] = &[
        AbilityDef::Static(StaticAbility {
            filter: Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
            layer: Layer::PtModify,
            modifier: Modifier::ModifyPT(1, 1),
            source_zone: ZoneRef::Command,
            condition: None,
        }),
        triggered!(
            Trigger::ChaosEnsues,
            &[Effect::DrawCards {
                amount: Amount::Fixed(1)
            }],
            zone = TriggerZone::Command
        ),
    ];
    let mut settings = four_seats(true);
    let visitor = entry(&settings, DALE);
    for seat in &mut settings.seats {
        seat.starting_battlefield.push(visitor);
    }
    let body = card(
        DALE,
        creature_face("Visitor", "{1}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let mut game = game(&settings, vec![plane(HILL, "Hill", HIGH_GROUND), body]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    let powers = |game: &Bench| {
        [A, B, C, D].map(|player| {
            game.state
                .battlefield_seen()
                .filter_map(|id| game.state.object(id))
                .find(|obj| obj.controller == player)
                .unwrap()
                .characteristics()
                .power
                .unwrap()
        })
    };
    let hands = |game: &Bench| [A, C].map(|p| game.state.zones.list(ZoneLocation::Hand(p)).len());
    to_main(&mut game, A);
    assert_eq!(powers(&game), [2, 1, 2, 1]);
    let [first, second] = hands(&game);
    effect_roll(&mut game, C, 1);
    assert_eq!(top(&game).controller, A);
    settle(&mut game, A);
    assert_eq!(hands(&game), [first + 1, second]);
    to_main(&mut game, B);
    assert_eq!(powers(&game), [1, 2, 1, 2]);
}

#[test]
fn cr_901_12c_and_305_2_each_head_gets_the_planes_extra_land_plays() {
    static MORE: &[AbilityDef] = &[
        AbilityDef::Static(StaticAbility {
            filter: Filter::Any,
            layer: Layer::Text,
            modifier: Modifier::ExtraLandDrops(2),
            source_zone: ZoneRef::Command,
            condition: None,
        }),
        AbilityDef::Static(StaticAbility {
            filter: Filter::Any,
            layer: Layer::Text,
            modifier: Modifier::Rule(baylee_cards_dsl::StaticRule::ExtraLandPlays {
                who: PlayerRel::You,
                count: 1,
            }),
            source_zone: ZoneRef::Command,
            condition: None,
        }),
    ];
    let mut game = game(&four_seats(true), vec![plane(HILL, "Hill", MORE)]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    let limits = |game: &Bench| {
        [A, B, C, D].map(|player| crate::casting::land_drops_allowed(&game.state, player))
    };
    to_main(&mut game, A);
    assert_eq!(limits(&game), [4, 1, 4, 1]);
    to_main(&mut game, B);
    assert_eq!(limits(&game), [1, 4, 1, 4]);
}

#[test]
fn cr_305_2a_and_901_12c_unlimited_land_plays_survive_a_full_counter_only_on_that_plane() {
    const fn bonus(count: u8) -> AbilityDef {
        AbilityDef::Static(StaticAbility {
            filter: Filter::Any,
            layer: Layer::Text,
            modifier: Modifier::ExtraLandDrops(count),
            source_zone: ZoneRef::Command,
            condition: None,
        })
    }
    static ANY: &[AbilityDef] = &[bonus(u8::MAX)];
    static MANY: &[AbilityDef] = &[bonus(200), bonus(100)];
    for (giant, player) in [(false, A), (true, C)] {
        let mut settings = if giant {
            four_seats(true)
        } else {
            table(&[HILL], &[])
        };
        let dale = entry(&settings, DALE);
        settings.house_rules.planar_deck.push(dale);
        let seat = usize::from(player.get());
        settings.seats[seat].starting_hand = Some(vec![entry(&settings, forest()); 2]);
        let mut game = game(
            &settings,
            vec![plane(HILL, "Hill", ANY), plane(DALE, "Dale", MANY)],
        );
        game.state
            .planar
            .as_mut()
            .unwrap()
            .deck
            .sort_by_key(|e| std::cmp::Reverse(e.card));
        while let Pending::Mulligan { player, .. } = *game.pending() {
            game.apply(player, PlayerAction::MulliganKeep).unwrap();
        }
        to_main(&mut game, A);
        game.state.players[seat].lands_played_this_turn = u8::MAX;
        if giant {
            game.apply(A, PlayerAction::PassPriority).unwrap();
        }
        assert!(crate::casting::has_a_land_drop_left(&game.state, player));
        let card = game.state.zones.list(ZoneLocation::Hand(player))[0];
        game.apply(player, PlayerAction::PlayLand { card }).unwrap();
        assert_eq!(game.state.players[seat].lands_played_this_turn, u8::MAX);
        assert!(crate::casting::has_a_land_drop_left(&game.state, player));
        effect_roll(&mut game, A, 0);
        settle(&mut game, A);
        assert_eq!(
            crate::casting::land_drops_allowed(&game.state, player),
            u8::MAX
        );
        assert!(!crate::casting::has_a_land_drop_left(&game.state, player));
    }
}

#[test]
fn cr_901_12d_both_heads_roll_at_their_own_cost() {
    let mut game = game(&four_seats(true), vec![plane(HILL, "Hill", &[])]);
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    to_main(&mut game, A);
    add_pool(&mut game, A, ManaColor::Green, 1);
    next_face(&mut game, 2);
    game.apply(A, ROLL).unwrap();
    assert_eq!(cost(&game), Some(1));
    game.apply(A, PlayerAction::PassPriority).unwrap();
    assert_eq!(offer(&game).0, C);
    assert_eq!(cost(&game), Some(0));
    next_face(&mut game, 0);
    game.apply(C, ROLL).unwrap();
    assert_eq!(top(&game).controller, C);
    settle(&mut game, A);
    assert_eq!(
        game.state.planar.as_ref().unwrap().rolls.as_slice(),
        &[1, 0, 1, 0]
    );
    check_owner(&game, A);
    assert_eq!(cost(&game), Some(1));
    game.apply(A, PlayerAction::PassPriority).unwrap();
    assert_eq!(cost(&game), None);
    to_main(&mut game, B);
    check_owner(&game, B);
    assert_eq!(cost(&game), Some(0));
}

#[test]
fn cr_116_2i_only_in_ones_own_main_phase_with_priority() {
    let mut game = game(&table(&[HILL], &[]), vec![plane(HILL, "Hill", &[])]);
    keep_mulligans(&mut game);
    assert_eq!(cost(&game), None);
    to_main(&mut game, A);
    assert_eq!(cost(&game), Some(0));
    assert!(game.apply(B, ROLL).is_err());
    game.apply(A, PlayerAction::PassPriority).unwrap();
    assert_eq!(offer(&game).0, B);
    assert_eq!(cost(&game), None);
    assert!(game.apply(B, ROLL).is_err());
    walk_until(&mut game, |g| g.state.turn.phase == Phase::SecondMain);
    assert_eq!(cost(&game), Some(0));
}

#[test]
fn cr_901_9a_one_more_mana_per_roll_and_priority_after_a_blank() {
    let mut game = hill(&[]);
    add_pool(&mut game, A, ManaColor::Green, 6);
    let mut pool = 6;
    for price in 0..=3 {
        next_face(&mut game, 3);
        assert_eq!(cost(&game), Some(price));
        game.apply(A, ROLL).unwrap();
        pool -= price;
        assert_eq!(
            game.state.players[0].mana_pool.available(ManaColor::Green),
            pool
        );
        assert_eq!(offer(&game).0, A);
        assert!(game.state.zones.stack_is_empty());
    }
    assert_eq!(rolls(&game), vec![PlanarFace::Blank; 4]);
    assert_eq!(cost(&game), None);
    let before = game.snapshot_hash();
    assert!(game.apply(A, ROLL).is_err());
    assert_eq!(game.snapshot_hash(), before);
}

#[test]
fn cr_734_1_abandoning_a_roll_gives_back_taps_and_does_not_count_or_draw() {
    let mut game = hill(&[forest(), forest()]);
    add_pool(&mut game, A, ManaColor::Green, 1);
    for _ in 0..2 {
        next_face(&mut game, 2);
        game.apply(A, ROLL).unwrap();
    }
    assert_eq!(cost(&game), Some(2));
    let before = game.state.rng.calls();
    game.apply(A, ROLL).unwrap();
    let source = offer(&game).1.mana_abilities[0];
    game.apply(A, PlayerAction::ActivateManaAbility { source })
        .unwrap();
    assert!(tapped(&game, source));
    game.apply(A, PlayerAction::PassPriority).unwrap();
    assert!(!tapped(&game, source));
    assert!(game.payment_window().is_none());
    assert_eq!(game.state.rng.calls(), before);
    assert_eq!(rolls(&game).len(), 2);
    assert_eq!(
        game.state.players[0].mana_pool.available(ManaColor::Green),
        0
    );
    assert_eq!(cost(&game), Some(2));
}

#[test]
fn cr_706_1b_and_901_3a_six_sides_one_draw_and_no_cost_for_an_effect() {
    let mut game = hill(&[]);
    for (side, expected) in [
        (0, PlanarFace::Planeswalk),
        (1, PlanarFace::Chaos),
        (2, PlanarFace::Blank),
        (3, PlanarFace::Blank),
        (4, PlanarFace::Blank),
        (5, PlanarFace::Blank),
    ] {
        next_face(&mut game, side);
        crate::planar::roll(&mut game.state, B);
        assert_eq!(rolls(&game).last(), Some(&expected));
        assert_eq!(game.state.rng.calls(), 1);
    }
    assert_eq!(
        game.state.planar.as_ref().unwrap().rolls.as_slice(),
        &[0, 0]
    );
    assert!(!game.state.journal.entries().iter().any(|entry| matches!(
        entry.event,
        GameEvent::DiceRolled { .. } | GameEvent::DiceBatchRolled { .. }
    )));
}

#[test]
fn cr_901_15_a_named_plane_plays_from_the_opening_hands_to_game_over() {
    use baylee_cards::decks::{DevZone, by_name, deal_named};
    // Exercise the named deal when the linked pool includes planes. A
    // smaller pool still plays the entire game with a one-plane lookup.
    let (mut game, index) = if let Some(index) = by_name("The Eon Fog") {
        let mut settings = preset(901, &[forest()]);
        deal_named(&mut settings, "The Eon Fog", DevZone::Plane).unwrap();
        (game(&settings, vec![]), index)
    } else {
        let hill = plane(HILL, "Hill", &[]);
        (game(&table(&[HILL], &[forest()]), vec![hill]), hill.index)
    };
    assert!(game.state.planar.as_ref().unwrap().face_up.is_none());
    keep_mulligans(&mut game);
    assert!(
        game.state
            .zones
            .contains(up(&game), ZoneLocation::Command(A))
    );
    assert_eq!(
        game.state.object(up(&game)).unwrap().card.unwrap().index,
        index
    );
    to_main(&mut game, A);
    assert_eq!(cost(&game), Some(0));
    next_face(&mut game, 0);
    game.apply(A, ROLL).unwrap();
    settle(&mut game, A);
    assert_eq!(cost(&game), Some(1));
    next_face(&mut game, 2);
    game.apply(A, ROLL).unwrap();
    assert!(game.payment_window().is_some());
    assert_eq!(cost(&game), None);
    let source = offer(&game).1.mana_abilities[0];
    game.apply(A, PlayerAction::ActivateManaAbility { source })
        .unwrap();
    game.apply(A, PlayerAction::PassPriority).unwrap();
    settle(&mut game, A);
    assert!(tapped(&game, source));
    assert_eq!(rolls(&game).len(), 2);
    assert_eq!(cost(&game), None);
    to_main(&mut game, B);
    assert_eq!(cost(&game), Some(0));
    next_face(&mut game, 2);
    game.apply(B, ROLL).unwrap();
    settle(&mut game, B);
    game.apply(B, PlayerAction::Concede).unwrap();
    assert!(matches!(game.pending(), Pending::GameOver(_)));
}

/// A small, fixed record of the engine inputs, including the header and
/// every continuation hash. Keep the seats independent of AI generations.
#[test]
fn a_game_without_modes_hashes_as_before() {
    let digests = [0, 7, 8].map(|revision| {
        let mut table = preset(901, &[forest()]);
        table.house_rules.rules_revision = revision;
        for seat in &mut table.seats {
            seat.controller = baylee_core::preset::SeatController::Open;
            seat.deck.truncate(10);
            seat.starting_hand = Some(vec![]);
        }
        let mut game = Engine::new(&table, SyntheticLookup::new(vec![])).unwrap();
        let mut bytes = serde_json::to_vec(&(&table, game.snapshot_hash())).unwrap();
        for _ in 0..100 {
            let Some(seat) = game.pending().asked() else {
                break;
            };
            let action = match game.pending() {
                Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                Pending::Priority { .. } if game.state.turn.number == 3 => PlayerAction::Concede,
                Pending::Priority { .. } => PlayerAction::PassPriority,
                Pending::ChooseAttackers { .. } => {
                    PlayerAction::DeclareAttackers { attackers: vec![] }
                }
                Pending::ChooseBlockers { .. } => {
                    PlayerAction::DeclareBlockers { blockers: vec![] }
                }
                other => panic!("unexpected question {other:?}"),
            };
            game.apply(seat, action.clone()).unwrap();
            serde_json::to_writer(&mut bytes, &(seat, action, game.snapshot_hash())).unwrap();
        }
        assert!(matches!(game.pending(), Pending::GameOver(_)));
        xxhash_rust::xxh3::xxh3_64(&bytes)
    });
    assert_eq!(
        digests,
        [
            17_800_556_625_076_207_369,
            11_471_288_987_546_606_885,
            15_613_449_030_408_101_054
        ]
    );
}
