//! Human arming and automatic payment against real engine offers.
use super::*;
use baylee_core::preset::DeckEntry;
use baylee_engine::{engine::Engine, turn::Step};
use baylee_gamehost::{RegistryLookup, SeatContext, player_view};

fn table(board: &[&str]) -> Engine<RegistryLookup> {
    table_against(board, &[])
}

fn table_against(board: &[&str], theirs: &[&str]) -> Engine<RegistryLookup> {
    table_holding(board, theirs, &[])
}

/// A main phase of seat 0's own turn: `board` and `theirs` on the table,
/// `hand` in seat 0's hand.
pub(crate) fn table_holding(
    board: &[&str],
    theirs: &[&str],
    hand: &[&str],
) -> Engine<RegistryLookup> {
    let entry = |name| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: baylee_core::ids::PrintRef::new(0),
    };
    let mut preset = baylee_cards::decks::probe_preset(41, entry("Forest").card).unwrap();
    for seat in &mut preset.seats {
        seat.starting_hand = Some(vec![]);
        seat.starting_battlefield.clear();
    }
    preset.seats[0].starting_battlefield = board.iter().map(|name| entry(name)).collect();
    preset.seats[1].starting_battlefield = theirs.iter().map(|name| entry(name)).collect();
    preset.seats[0].starting_hand = Some(hand.iter().map(|name| entry(name)).collect());
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    for _ in 0..200 {
        let pending = engine.pending().clone();
        let player = pending.asked().unwrap();
        if matches!(pending, Pending::Priority { .. })
            && player == PlayerId::new(0)
            && engine.state().turn.active == player
            && engine.state().turn.step == Step::Main
        {
            return engine;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            other => panic!("unexpected fixture question: {other:?}"),
        };
        engine.apply(player, action).unwrap();
    }
    panic!("no main phase");
}

pub(crate) fn sync(duel: &mut Duel, engine: &Engine<RegistryLookup>) {
    let pending = engine.pending().clone();
    let seq = duel.view.as_ref().map_or(0, |v| v.seq + 1);
    let view = player_view(
        engine.state(),
        PlayerId::new(0),
        seq,
        Some(&pending),
        &SeatContext::default(),
        &[],
    );
    duel.receive_view(view);
    duel.receive_choice(pending);
    rebuild_board(duel);
}

pub(crate) fn object(duel: &Duel, name: &str) -> ObjectId {
    duel.view
        .as_ref()
        .unwrap()
        .battlefield
        .iter()
        .find(|o| o.name == name)
        .unwrap()
        .id
}

pub(crate) fn run(duel: &mut Duel, engine: &mut Engine<RegistryLookup>) {
    for _ in 0..20 {
        if duel.mana_run.is_none() {
            return;
        }
        advance_mana_run(duel);
        for action in std::mem::take(&mut duel.outbox) {
            engine.apply(PlayerId::new(0), action).unwrap();
        }
        sync(duel, engine);
    }
    panic!("payment did not finish");
}

#[test]
fn nexus_arms_without_spending_then_taps_three_lands_and_creates_its_token() {
    let mut engine = table(&["Maskwood Nexus", "Forest", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let nexus = object(&duel, "Maskwood Nexus");
    assert_eq!(duel.reach_of(nexus), Some(Reach::Taps));
    let legal = duel.interaction.as_ref().unwrap().legal_actions().unwrap();
    let (_, index, _) = legal
        .unpaid_abilities
        .iter()
        .find(|(id, _, _)| *id == nexus)
        .unwrap();
    let index = *index;
    assert!(!legal.abilities.contains(&(nexus, index)));
    let before = engine.snapshot_hash();
    assert!(
        engine
            .apply(
                PlayerId::new(0),
                PlayerAction::ActivateAbility {
                    source: nexus,
                    ability_index: index
                }
            )
            .is_err()
    );
    assert_eq!(
        before,
        engine.snapshot_hash(),
        "a hint is not an accepted action"
    );
    input::activate_card(&mut duel, nexus);
    assert!(duel.outbox.is_empty());
    assert_eq!(duel.ability_menu, Some(nexus));
    let Some(Armed {
        deed: Deed::Run {
            plan,
            then: RunEnd::Ability(_),
        },
        ..
    }) = &duel.armed
    else {
        panic!("armed automatic payment")
    };
    assert_eq!(plan.steps.len(), 3);
    assert!(plan.steps.iter().all(|step| step.source != nexus));
    // Canceling the staged deed sends nothing. Selecting again makes a new plan.
    duel.armed = None;
    input::activate_card(&mut duel, nexus);
    assert!(duel.outbox.is_empty());
    input::fire_armed(&mut duel);
    run(&mut duel, &mut engine);
    assert!(duel.last_error.is_none());
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    assert!(!engine.state().zones.stack_is_empty());
    for _ in 0..10 {
        if engine.state().zones.stack_is_empty() {
            break;
        }
        engine
            .apply(
                engine.pending().asked().unwrap(),
                PlayerAction::PassPriority,
            )
            .unwrap();
    }
    sync(&mut duel, &engine);
    assert!(
        duel.view
            .as_ref()
            .unwrap()
            .battlefield
            .iter()
            .any(|o| o.name == "Shapeshifter"
                && o.power == Some(2)
                && o.toughness == Some(2)
                && o.colors == baylee_core::color::ColorSet::of(baylee_core::color::Color::Blue))
    );
    assert!(
        !duel.ability_reach.contains(&nexus),
        "the tapped Nexus cannot activate again"
    );
}

#[test]
fn equip_makes_only_its_mana_then_hands_target_selection_to_the_player() {
    let mut engine = table(&["Bonesplitter", "Grizzly Bears", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let equipment = object(&duel, "Bonesplitter");
    let bear = object(&duel, "Grizzly Bears");
    input::activate_card(&mut duel, equipment);
    input::fire_armed(&mut duel);
    run(&mut duel, &mut engine);
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        panic!("equip target choice")
    };
    assert!(options.contains(&bear));
    assert!(duel.mana_run.is_none());
    engine
        .apply(
            PlayerId::new(0),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .unwrap();
    for _ in 0..10 {
        if engine.state().zones.stack_is_empty() {
            break;
        }
        engine
            .apply(
                engine.pending().asked().unwrap(),
                PlayerAction::PassPriority,
            )
            .unwrap();
    }
    sync(&mut duel, &engine);
    assert_eq!(
        duel.view.as_ref().unwrap().object(bear).unwrap().power,
        Some(4)
    );
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
}

#[test]
fn an_artifact_activation_lock_removes_the_payment_hint_and_the_client_plan() {
    let engine = table_against(
        &["Maskwood Nexus", "Forest", "Forest", "Forest"],
        &["Karn, the Great Creator"],
    );
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let nexus = object(&duel, "Maskwood Nexus");
    let legal = duel.interaction.as_ref().unwrap().legal_actions().unwrap();
    assert!(
        !legal
            .unpaid_abilities
            .iter()
            .any(|(source, _, _)| *source == nexus)
    );
    assert!(!duel.ability_reach.contains(&nexus));
    assert!(
        abilities::options(
            baylee_client_core::i18n::Lang::En,
            duel.view.as_ref().unwrap(),
            duel.interaction.as_ref().unwrap(),
            nexus
        )
        .is_empty()
    );
}

#[test]
fn confirming_after_a_manual_tap_only_makes_the_remaining_mana() {
    let mut engine = table(&["Maskwood Nexus", "Forest", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let nexus = object(&duel, "Maskwood Nexus");
    input::activate_card(&mut duel, nexus);
    let forest = object(&duel, "Forest");
    engine
        .apply(
            PlayerId::new(0),
            PlayerAction::ActivateManaAbility { source: forest },
        )
        .unwrap();
    sync(&mut duel, &engine);
    input::fire_armed(&mut duel);
    assert_eq!(duel.mana_run.as_ref().unwrap().steps.len(), 2);
    run(&mut duel, &mut engine);
    assert!(duel.last_error.is_none());
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    assert!(!engine.state().zones.stack_is_empty());
}

#[test]
fn missing_targets_and_insufficient_mana_never_become_clickable_plans() {
    let engine = table(&["Bonesplitter", "Maskwood Nexus", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let legal = duel.interaction.as_ref().unwrap().legal_actions().unwrap();
    let equipment = object(&duel, "Bonesplitter");
    let nexus = object(&duel, "Maskwood Nexus");
    assert!(
        !legal
            .unpaid_abilities
            .iter()
            .any(|(id, _, _)| *id == equipment)
    );
    assert!(legal.unpaid_abilities.iter().any(|(id, _, _)| *id == nexus));
    assert!(duel.ability_reach.is_empty());
    input::activate_card(&mut duel, nexus);
    assert!(duel.armed.is_none() && duel.outbox.is_empty());
}

#[test]
fn sacrificed_food_keeps_its_stack_picture_and_sentence_after_automatic_payment() {
    use baylee_client_core::images::{ArtSize, ImageKey};
    let mut engine = table(&["Oko, Thief of Crowns", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let oko = object(&duel, "Oko, Thief of Crowns");
    engine
        .apply(
            PlayerId::new(0),
            PlayerAction::ActivateAbility {
                source: oko,
                ability_index: 0,
            },
        )
        .unwrap();
    settle_stack(&mut engine);
    sync(&mut duel, &engine);
    let food = object(&duel, "Food");
    let token = baylee_cards::tokens::token_id(&baylee_cards::tokens::FOOD);
    input::activate_card(&mut duel, food);
    assert!(duel.outbox.is_empty());
    let option = abilities::options(
        baylee_client_core::i18n::Lang::En,
        duel.view.as_ref().unwrap(),
        duel.interaction.as_ref().unwrap(),
        food,
    )
    .remove(0);
    let words = abilities::printed_words(None, duel.view.as_ref().unwrap(), food, &option).unwrap();
    assert_eq!(
        words.head.as_deref(),
        Some("{2}, {T}, Sacrifice this token")
    );
    input::fire_armed(&mut duel);
    run(&mut duel, &mut engine);
    let view = duel.view.as_ref().unwrap();
    assert!(
        view.object(food).is_none(),
        "the sacrificed token has ceased to exist"
    );
    assert_eq!(view.seats[0].mana_pool.total(), 0);
    let stack = view.stack.last().unwrap();
    assert!(stack.token.is_none(), "the ability itself is not a token");
    assert!(
        matches!(stack.stack_item, Some(baylee_view::StackItem::Ability {
        token: Some(baylee_view::TokenAbility { token: id, index: 0 }), ..
    }) if id == token)
    );
    let model = duel.board.as_ref().unwrap();
    assert_eq!(
        model.stack[0].art,
        Some(ImageKey::token(token, ArtSize::Small))
    );
    assert!(
        model
            .required_images()
            .contains(&ImageKey::token(token, ArtSize::Small))
    );
    assert_eq!(
        crate::cardtext::token_sentence(token, 0).unwrap(),
        baylee_client_core::card_face::split_blocks(
            "{2}, {T}, Sacrifice this token: You gain 3 life."
        )
    );
    let life = view.seats[0].life;
    // A fresh view (as after reconnect) carries everything; no previous client cache.
    let mut fresh = Duel::default();
    sync(&mut fresh, &engine);
    assert_eq!(
        fresh.board.as_ref().unwrap().stack[0].art,
        model.stack[0].art
    );
    settle_stack(&mut engine);
    sync(&mut duel, &engine);
    assert_eq!(duel.view.as_ref().unwrap().seats[0].life, life + 3);
    assert!(duel.last_error.is_none());
}

/// Report 15: on a real engine's offers, a Harabaz Druid beside two other
/// Allies is a source of three mana of one colour, and the client's planner
/// pays `{G}{G}{G}` with that one tap, answering Green.
#[test]
fn a_harabaz_druid_beside_two_allies_is_offered_as_three_mana_and_pays_three_green() {
    let engine = table(&["Harabaz Druid", "Zulaport Cutthroat", "Sea Gate Loremaster"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let druid = object(&duel, "Harabaz Druid");
    let view = duel.view.as_ref().unwrap();
    let legal = duel.interaction.as_ref().unwrap().legal_actions().unwrap();
    let sources = crate::manasources::sources(view, legal);
    let source = sources
        .iter()
        .find(|s| s.id == druid)
        .unwrap_or_else(|| panic!("the Druid is offered as a source: {sources:?}"));
    assert_eq!(source.amount, 3);
    assert!(!source.bundle, "one colour for all of it, not three mana");
    let cost = baylee_core::mana::ManaCost::try_parse("{G}{G}{G}").unwrap();
    let pool = view.seats[0].mana_pool;
    let found = baylee_client_core::manaplan::plan(&cost, &pool, &sources)
        .expect("three green out of three Allies");
    assert_eq!(found.taps(), 1);
    assert_eq!(found.steps[0].source, druid);
    assert_eq!(
        found.steps[0].color,
        Some(baylee_core::mana::ManaColor::Green)
    );
}

pub(crate) fn settle_stack(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..20 {
        if engine.state().zones.stack_is_empty() {
            return;
        }
        engine
            .apply(
                engine.pending().asked().unwrap(),
                PlayerAction::PassPriority,
            )
            .unwrap();
    }
    panic!("stack did not settle");
}

/// Report 01 (root-cause probe): a Chromatic Lantern, a Plains, a fetchland
/// and two dual lands, on a real engine, are five sources of one mana each
/// and `{3}{U}{U}` taps all five. A source counted as two (or a fetchland
/// left out) would make the plan four taps or none.
#[test]
fn a_lantern_a_plains_a_fetch_and_two_duals_are_five_one_mana_sources_that_pay_five() {
    let engine = table(&[
        "Chromatic Lantern",
        "Plains",
        "Misty Rainforest",
        "Underground Sea",
        "Badlands",
    ]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let view = duel.view.as_ref().unwrap();
    let legal = duel.interaction.as_ref().unwrap().legal_actions().unwrap();
    let sources = crate::manasources::sources(view, legal);
    assert_eq!(sources.len(), 5, "{sources:?}");
    assert!(
        sources.iter().all(|s| s.amount == 1 && !s.bundle),
        "{sources:?}"
    );
    let cost = baylee_core::mana::ManaCost::try_parse("{3}{U}{U}").unwrap();
    let found =
        baylee_client_core::manaplan::plan(&cost, &baylee_view::ManaPoolView::default(), &sources)
            .unwrap_or_else(|| panic!("five mana pay five: {sources:?}"));
    assert_eq!(found.taps(), 5, "{found:?} from {sources:?}");
}

/// `Enter` with the pointer resting on a land pays the draft: the land the
/// mouse just corrected is no request to click it again (live QA,
/// 09.12.2026, where it chose a second Forest instead of casting). The
/// keyboard's card cursor on the same land, which names no place on the
/// screen, still corrects the draft as a click would.
#[test]
fn enter_with_the_pointer_on_a_land_pays_and_the_card_cursor_corrects() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Action;
    let enter = || Fired::of_actions(&[Action::Primary]);

    let engine = table(&["Maskwood Nexus", "Forest", "Forest", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let nexus = object(&duel, "Maskwood Nexus");
    input::activate_card(&mut duel, nexus);
    let lit = duel.drafted_steps()[0].source;
    duel.hovered = Some(lit);
    duel.hovered_at = Some(HoverSpot::Point(bevy::math::Vec2::new(400.0, 500.0)));
    assert!(input::armed_keys(enter(), &mut duel));
    assert!(
        duel.armed.is_none(),
        "the pointer's land took the key: {:?}",
        duel.armed
    );
    assert!(duel.mana_run.is_some(), "Enter paid");

    let engine = table(&["Maskwood Nexus", "Forest", "Forest", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let nexus = object(&duel, "Maskwood Nexus");
    input::activate_card(&mut duel, nexus);
    let lit = duel.drafted_steps()[0].source;
    duel.hovered = Some(lit);
    duel.hovered_at = None;
    assert!(input::armed_keys(enter(), &mut duel));
    assert!(duel.armed.is_some(), "the cursor's Enter is a correction");
    assert_eq!(
        duel.pay_staged.struck().len(),
        1,
        "a Forest of the pile it stands on is struck"
    );
    assert!(duel.mana_run.is_none() && duel.outbox.is_empty());
}

/// An armed deed's draft keeps the suggestion it was armed with beside the
/// correction (`Confirmed::first`), for the window a cast-first cast opens.
#[test]
fn an_armed_draft_confirms_the_suggestion_it_was_armed_with() {
    let engine = table(&["Maskwood Nexus", "Forest", "Forest", "Forest", "Forest"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let nexus = object(&duel, "Maskwood Nexus");
    input::activate_card(&mut duel, nexus);
    let armed = duel.drafted_steps();
    assert_eq!(duel.first_suggestion(), armed, "untouched, the two are one");
    let struck = armed[0].source;
    assert!(duel.strike(struck));
    let confirmed = duel.confirmed_draft().expect("an armed draft");
    assert_eq!(confirmed.first, armed, "the suggestion as armed");
    assert!(confirmed.struck.contains(&struck));
    assert!(
        confirmed.plan().steps.iter().all(|s| s.source != struck),
        "and the corrected taps without the struck Forest"
    );
}
