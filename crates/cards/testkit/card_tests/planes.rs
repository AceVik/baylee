//! PLANE-DIE: the kit supplies planar events until the die is wired in.
use super::*;
use baylee_cards::decks::{self, DevZone};
use baylee_cards_dsl::{AbilityDef, Trigger, TriggerZone};
use baylee_engine::text_changes::TextChangeMap;
use baylee_engine::trigger::PendingTrigger;

type Game = Engine<RegistryLookup>;
const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn game(plane: CardIndex, hand: &str, board: &str) -> Game {
    with_deck(plane, hand, board, "").0
}

fn with_deck(
    plane: CardIndex,
    hand: &str,
    board: &str,
    deck: &str,
) -> (Game, Vec<baylee_core::preset::DeckEntry>) {
    let mut preset = decks::probe_preset(41, forest()).unwrap();
    preset.house_rules.starting_player = Some(0);
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    for seat in &mut preset.seats {
        seat.capabilities.dev_commands = true;
        seat.starting_hand = Some(vec![]);
        seat.starting_battlefield.clear();
    }
    if !hand.is_empty() {
        decks::deal_named(&mut preset, hand, DevZone::Hand).unwrap();
    }
    if !board.is_empty() {
        decks::deal_named(&mut preset, board, DevZone::Battlefield).unwrap();
    }
    decks::deal_named(
        &mut preset,
        baylee_cards::by_index(plane).unwrap().name(),
        DevZone::Plane,
    )
    .unwrap();
    // PLANE-DIE: put the actual entry in command before the first upkeep.
    let entry = preset.house_rules.planar_deck.pop().unwrap();
    if !deck.is_empty() {
        decks::deal_named(&mut preset, deck, DevZone::Plane).unwrap();
    }
    let rest = std::mem::take(&mut preset.house_rules.planar_deck);
    // Load the other planes through the same rules cache as a deck.
    preset.seats[0].sideboard.clone_from(&rest);
    preset.house_rules.modes.planechase = None;
    preset.seats[0].starting_hand.as_mut().unwrap().push(entry);
    let mut e = Engine::new(&preset, RegistryLookup).unwrap();
    hand_to(&mut e, P0, plane, ZoneLocation::Command(P0));
    keep_mulligans(&mut e);
    // The opening procedure turns up a plane. Seed the remaining deck
    // afterwards so this known face-up plane does not consume another.
    if !rest.is_empty() {
        let id = source(&e);
        e.state.seed_planes_for_tests(P0, id, rest.clone());
    }
    (e, rest)
}
fn main_phase(e: &mut Game) {
    pass_until(e, |e| {
        e.state.turn.active == P0
            && e.state.turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { .. })
            && stack_is_empty(e)
    });
}
fn source(e: &Game) -> ObjectId {
    e.state.zones.list(ZoneLocation::Command(P0))[0]
}
fn fire(e: &mut Game, kind: Trigger) {
    fire_for(e, kind, P0);
}
fn fire_for(e: &mut Game, kind: Trigger, controller: PlayerId) {
    let source = source(e);
    let o = e.state.object(source).unwrap();
    let list = o.ability_list(&RegistryLookup);
    let index = list.abilities.iter().position(|a| {
        matches!(a, AbilityDef::Triggered { trigger, zone: TriggerZone::Command, .. } if *trigger == kind)
    }).unwrap();
    e.trigger_queue.push_back(PendingTrigger {
        event_counters: None,
        source,
        text: TextChangeMap::IDENTITY,
        source_version: Some(o.version),
        related_objects: None,
        found_objects: None,
        grantor: None,
        event_subject: None,
        event_ability: None,
        event_object_identity: None,
        counter_source_version: None,
        ability_index: u32::try_from(index).unwrap(),
        abilities: Some(list),
        controller,
        timestamp: o.timestamp,
        event_object: None,
        event_mana_value: None,
        event_tap_snapshot: None,
        event_departure: None,
        event_mana: None,
        event_amount: None,
        event_player: None,
        implicit_target: None,
        synthetic_effects: None,
        synthetic_target: None,
        once_per_turn: false,
        chosen_mode: None,
        synthetic_condition: None,
        in_chosen_order: false,
    });
    e.after_action_for_tests(P0);
    answer(e, PlayerAction::PassPriority);
}
fn chaos(e: &mut Game) {
    fire(e, Trigger::ChaosEnsues);
}
fn leave(e: &mut Game) {
    let id = source(e);
    let s = e.dev_state_mut(P0).unwrap();
    assert!(s.zones.remove(id, ZoneLocation::Command(P0)));
    s.arena.remove(id).unwrap();
    // PLANE-DIE: the walk itself ends temporary restrictions (CR 901.11).
    s.effects
        .remove_where(|fx| fx.duration == baylee_cards_dsl::Duration::UntilPlaneswalk);
    e.sync_static_effects_for_tests();
    e.refresh_offer();
    assert!(e.state.object(id).is_none());
}

fn settle(e: &mut Game) {
    pass_until(e, |e| {
        stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. })
    });
}
fn named(name: &str) -> CardIndex {
    decks::by_name(name).unwrap()
}
fn perm(e: &Game, p: PlayerId, name: &str) -> ObjectId {
    on_battlefield(e, p, named(name)).unwrap()
}
fn answer(e: &mut Game, a: PlayerAction) {
    let player = e.decision_actor().unwrap();
    e.apply(player, a)
        .unwrap_or_else(|err| panic!("{err:?} at {:?}", e.pending()));
}
fn target(e: &mut Game, id: ObjectId) {
    answer(
        e,
        PlayerAction::ChooseTargets {
            objects: vec![id],
            players: vec![],
        },
    );
}
fn player(e: &mut Game, p: PlayerId) {
    answer(
        e,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p],
        },
    );
}
fn choose(e: &mut Game, id: ObjectId) {
    answer(e, PlayerAction::ChooseObjects { objects: vec![id] });
}
fn hand(e: &Game, p: PlayerId) -> usize {
    e.state.zones.list(ZoneLocation::Hand(p)).len()
}
fn yard(e: &Game, p: PlayerId) -> usize {
    e.state.zones.list(ZoneLocation::Graveyard(p)).len()
}
fn life(e: &Game, p: PlayerId) -> i32 {
    e.state.players[usize::from(p.get())].life
}
fn tapped(e: &Game, id: ObjectId) -> bool {
    e.state.object(id).unwrap().status.contains(Status::TAPPED)
}
fn next_turn(e: &mut Game) {
    pass_until(e, |e| e.state.turn.active == P1);
    main_phase(e);
}
fn grant(e: &mut Game, id: ObjectId) {
    let (_, ability_index) = priority_offer(e)
        .abilities
        .into_iter()
        .find(|&(source, _)| source == id)
        .unwrap_or_else(|| panic!("no activation on {id:?}: {:?}", e.pending()));
    answer(
        e,
        PlayerAction::ActivateAbility {
            source: id,
            ability_index,
        },
    );
}

fn cast(e: &mut Game, name: &str) {
    cast_from_hand(e, P0, named(name));
    settle(e);
}
fn question(e: &mut Game) {
    pass_until(e, |e| !matches!(e.pending(), Pending::Priority { .. }));
}
fn attack(e: &mut Game, id: ObjectId) {
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    answer(
        e,
        PlayerAction::DeclareAttackers {
            attackers: vec![(id, Defender::Player(P1))],
        },
    );
    pass_until(e, |e| {
        e.state.turn.phase == Phase::SecondMain && matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(e.state.turn.active, P0);
}

mod academy_at_tolaria_west;
mod agyrem;
mod bant;
mod cliffside_market;
mod eloren_wilds;
mod feeding_grounds;
mod fields_of_summer;
mod glimmervoid_basin;
mod goldmeadow;
mod grixis;
mod immersturm;
mod isle_of_vesuva;
mod izzet_steam_maze;
mod krosa;
mod lethe_lake;
mod llanowar;
mod minamo;
mod murasa;
mod naar_isle;
mod naya;
mod otaria;
mod panopticon;
mod pools_of_becoming;
mod raven_s_run;
mod sanctum_of_serra;
mod sea_of_sand;
mod shiv;
mod skybreen;
mod sokenzan;
mod stronghold_furnace;
mod the_aether_flues;
mod the_dark_barony;
mod the_eon_fog;
mod the_fourth_sphere;
mod the_great_forest;
mod the_hippodrome;
mod the_maelstrom;
mod turri_island;
mod undercity_reaches;
mod velis_vel;
