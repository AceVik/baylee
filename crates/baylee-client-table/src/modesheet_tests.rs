//! "Choose one or more" from the press on the card to the spell resolving,
//! and Baldur's Gate's second ability from inside a payment's draft, both
//! against a real engine (reports 01a27b3fc058 and 01a27b92c254).

use super::*;
use crate::activation_payment_tests::{object, run, settle_stack, table_holding};
use crate::modesheet::CastRow;
use baylee_client_core::modepick::{MODE_CAST, MODE_TICK};
use baylee_engine::choice::CastModeKind;

/// The id of the card named `name` in seat 0's hand.
fn in_hand(duel: &Duel, name: &str) -> ObjectId {
    duel.view
        .as_ref()
        .and_then(|view| view.hand.iter().find(|card| card.name == name))
        .map_or_else(|| panic!("{name} is in the hand"), |card| card.id)
}

/// The seat's view as a host sends it, with the seat the table waits for and
/// what a window owes named (`SeatContext::awaiting`, `owed`): a cast paid
/// in its window is paid only while the view says so (`Duel::paying`).
pub(crate) fn sync(
    duel: &mut Duel,
    engine: &baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>,
) {
    let pending = engine.pending().clone();
    let seq = duel.view.as_ref().map_or(0, |v| v.seq + 1);
    let view = baylee_gamehost::player_view(
        engine.state(),
        PlayerId::new(0),
        seq,
        Some(&pending),
        &baylee_gamehost::SeatContext {
            awaiting: baylee_gamehost::view::awaiting_for(engine, PlayerId::new(0)),
            owed: baylee_gamehost::owed_payment(engine),
            ..Default::default()
        },
        &[],
    );
    duel.receive_view(view);
    duel.receive_choice(pending);
    rebuild_board(duel);
}

/// Runs an armed cast to the stack the way the frame loop does: the taps,
/// the cast, and the engine's own mode question answered with the way
/// the chooser remembered (`take_the_chosen_cast_mode`), asked first in a
/// frame as the frame loop asks it (`answer_the_chosen_cast_mode` runs
/// before `run_mana_plan`).
pub(crate) fn cast(
    duel: &mut Duel,
    engine: &mut baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>,
) {
    for _ in 0..30 {
        take_the_chosen_cast_mode(duel);
        if duel.outbox.is_empty() && duel.mana_run.is_some() {
            advance_mana_run(duel);
        }
        let sent = std::mem::take(&mut duel.outbox);
        // A target the spell asks for is the player's to click, and so is a
        // permanent it is paid with; the run waits for it (CR 601.2b-c
        // before 601.2g).
        if sent.is_empty()
            && (duel.mana_run.is_none()
                || matches!(
                    engine.pending(),
                    Pending::ChooseTargets { .. } | Pending::ChooseCards { .. }
                ))
        {
            return;
        }
        for action in sent {
            engine
                .apply(PlayerId::new(0), action)
                .expect("an action the engine offered");
        }
        sync(duel, engine);
    }
    panic!("the cast did not finish");
}

/// The names in exile.
fn exiled(engine: &baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>) -> Vec<String> {
    let mut duel = Duel::default();
    sync(&mut duel, engine);
    let mut names: Vec<String> = duel
        .view
        .as_ref()
        .expect("a view")
        .exile
        .iter()
        .flatten()
        .map(|o| o.name.to_string())
        .collect();
    names.sort();
    names
}

/// Farewell over six Plains: the press opens one row per mode and a row
/// that casts, nothing ticked; casting with nothing ticked arms nothing;
/// creatures and enchantments ticked (one by its digit, one by its row) cast
/// exactly that set, and the spell exiles exactly those permanents.
#[test]
fn farewell_casts_the_modes_ticked_and_exiles_exactly_those() {
    let mine = [
        "Plains",
        "Plains",
        "Plains",
        "Plains",
        "Plains",
        "Plains",
        "Bonesplitter",
        "Grizzly Bears",
        "Glorious Anthem",
    ];
    let theirs = ["Darksteel Ingot", "Grizzly Bears", "Intangible Virtue"];
    let mut engine = table_holding(&mine, &theirs, &["Farewell"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let farewell = in_hand(&duel, "Farewell");

    input::activate_card(&mut duel, farewell);
    let sheet = crate::modesheet::standing(&duel).expect("a sheet of modes");
    assert!(!sheet.engine, "this client's own chooser, before any tap");
    assert_eq!(
        sheet.rows,
        [
            CastRow::Tick(0),
            CastRow::Tick(1),
            CastRow::Tick(2),
            CastRow::Tick(3),
            CastRow::Cast
        ],
        "four modes and one row that casts, not fifteen sets"
    );
    assert_eq!(sheet.ticks.set, 0, "nothing ticked: no set is preselected");

    input::pick_choice(&mut duel, MODE_CAST);
    assert!(
        duel.armed.is_none() && duel.cast_answer.is_none(),
        "nothing ticked casts nothing"
    );
    assert!(duel.cast_menu.is_some(), "and the chooser stays");

    assert!(input::mode_sheet_digit(&mut duel, 2), "a digit ticks");
    input::pick_choice(&mut duel, MODE_TICK + 2);
    let sheet = crate::modesheet::standing(&duel).expect("still standing");
    assert_eq!(sheet.ticks.set, 0b0110);
    assert!(
        sheet.answer().is_some(),
        "creatures and enchantments is offered"
    );

    input::pick_choice(&mut duel, MODE_CAST);
    assert_eq!(
        duel.cast_answer,
        Some((farewell, CastModeKind::Modes(0b0110))),
        "the ticked set is the way remembered for the engine's question"
    );
    assert!(matches!(
        duel.armed.as_ref().map(|armed| &armed.deed),
        Some(Deed::Run {
            then: RunEnd::Cast,
            ..
        })
    ));
    assert!(duel.cast_menu.is_none() && crate::modesheet::standing(&duel).is_none());

    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    settle_stack(&mut engine);
    assert_eq!(
        exiled(&engine),
        [
            "Glorious Anthem",
            "Grizzly Bears",
            "Grizzly Bears",
            "Intangible Virtue"
        ],
        "both creatures and both enchantments, and neither artifact"
    );
}

/// "Choose two" (Cryptic Command) with no spell on the stack: its counter
/// mode is in no offered set and cannot be ticked, a third tick is refused,
/// and two ticked modes cast as their pair.
#[test]
fn cryptic_command_ticks_two_and_refuses_a_third() {
    let islands = ["Island"; 4];
    let mut engine = table_holding(&islands, &["Grizzly Bears"], &["Cryptic Command"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let command = in_hand(&duel, "Cryptic Command");

    input::activate_card(&mut duel, command);
    let sheet = crate::modesheet::standing(&duel).expect("a sheet of modes");
    assert!(
        !sheet.open(0),
        "no spell to counter: the mode cannot be ticked"
    );
    input::pick_choice(&mut duel, MODE_TICK);
    assert_eq!(
        crate::modesheet::standing(&duel).expect("sheet").ticks.set,
        0
    );

    input::pick_choice(&mut duel, MODE_TICK + 2);
    let one = crate::modesheet::standing(&duel).expect("sheet");
    assert_eq!(one.ticks.set, 0b0100);
    assert_eq!(one.answer(), None, "one of two casts nothing yet");
    input::pick_choice(&mut duel, MODE_TICK + 3);
    input::pick_choice(&mut duel, MODE_TICK + 1);
    let two = crate::modesheet::standing(&duel).expect("sheet");
    assert_eq!(two.ticks.set, 0b1100, "a third mode is refused");
    assert!(!two.open(1));

    input::pick_choice(&mut duel, MODE_CAST);
    assert_eq!(
        duel.cast_answer,
        Some((command, CastModeKind::Modes(0b1100)))
    );
    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    assert!(
        !engine.state().zones.stack_is_empty(),
        "the pair is on the stack"
    );
}

/// The engine's own question about a spell of several modes (here asked
/// with no client chooser in front of it) takes the same ticks, and the
/// row that casts answers it with the option that is the ticked set.
#[test]
fn the_engines_own_question_is_answered_with_the_ticked_set() {
    let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let seat = view.seat;
    let card = ObjectId::new(60, 0);
    let options = (1_u8..16)
        .enumerate()
        .map(|(at, set)| baylee_engine::choice::CastModeDesc {
            index: u32::try_from(at).expect("few"),
            kind: CastModeKind::Modes(set),
            cost: baylee_core::mana::ManaCost::parse("{4}{W}{W}"),
        })
        .collect::<Vec<_>>();
    let mut duel = Duel {
        interaction: Some(Interaction::new(
            Pending::ChooseCastMode {
                player: seat,
                object: card,
                options: options.clone(),
            },
            seat,
        )),
        view: Some(view),
        ..Duel::default()
    };
    let sheet = crate::modesheet::standing(&duel).expect("the engine asks");
    assert!(sheet.engine);
    assert_eq!(sheet.rows.last(), Some(&CastRow::Cast));
    input::pick_choice(&mut duel, MODE_TICK);
    input::pick_choice(&mut duel, MODE_TICK + 3);
    input::pick_choice(&mut duel, MODE_CAST);
    let at = options
        .iter()
        .position(|o| o.kind == CastModeKind::Modes(0b1001))
        .expect("offered");
    assert_eq!(duel.outbox().last(), Some(&PlayerAction::ChooseMode(at)));
}

/// Baldur's Gate's `{2}, {T}: Add X mana` with three other Gates, reached
/// from inside a spell's payment draft (report 01a27b92c254). A click on the
/// Gate the draft taps for `{C}` strikes it, as before; a click on it struck
/// opens its sheet, where it was chosen for `{C}` again and the second
/// ability could never be reached. Its written row puts the spell down and
/// makes the mana first: three of the colour asked.
#[test]
fn baldurs_gate_second_ability_is_reachable_from_a_spell_s_draft() {
    let board = [
        "Baldur's Gate",
        "Azorius Guildgate",
        "Boros Guildgate",
        "Simic Guildgate",
        "Plains",
        "Plains",
        "Island",
    ];
    let mut engine = table_holding(&board, &[], &["Glorious Anthem"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let gate = object(&duel, "Baldur's Gate");
    let anthem = in_hand(&duel, "Glorious Anthem");

    input::activate_card(&mut duel, anthem);
    assert!(duel.drafting(), "the spell's payment is drafted");
    if duel.will_tap(gate) {
        input::activate_card(&mut duel, gate);
        assert!(!duel.will_tap(gate), "a lit Gate is struck, as before");
    }
    input::activate_card(&mut duel, gate);
    assert_eq!(duel.ability_menu, Some(gate), "the Gate's sheet opens");
    assert_eq!(
        duel.armed.as_ref().map(|armed| armed.object),
        Some(anthem),
        "the spell stays armed while the sheet stands"
    );

    // The digit counts the written rows under the `{C}` pip.
    assert!(input::sheet_digit(&mut duel, '1'));
    assert!(matches!(
        duel.armed.as_ref().map(|armed| (armed.object, &armed.deed)),
        Some((object, Deed::Run { then: RunEnd::Ability(1), .. })) if object == gate
    ));
    input::fire_armed(&mut duel);
    run(&mut duel, &mut engine);
    let Pending::ChooseColor { .. } = engine.pending() else {
        panic!("one colour for all of it: {:?}", engine.pending())
    };
    engine
        .apply(
            PlayerId::new(0),
            PlayerAction::ChooseColor(baylee_core::mana::ManaColor::White),
        )
        .expect("white is offered");
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(baylee_core::mana::ManaColor::White),
        3,
        "three other Gates"
    );
    sync(&mut duel, &engine);
    input::activate_card(&mut duel, anthem);
    assert_eq!(
        duel.armed.as_ref().map(|armed| armed.object),
        Some(anthem),
        "the spell is one click from armed again"
    );
}

/// The ticks belong to the chooser: Esc puts it away with its ticks, and
/// the next opening starts with nothing ticked.
#[test]
fn a_chooser_put_away_takes_its_ticks_with_it() {
    let engine = table_holding(&["Plains"; 6], &[], &["Farewell"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let farewell = in_hand(&duel, "Farewell");
    input::activate_card(&mut duel, farewell);
    input::pick_choice(&mut duel, MODE_TICK + 3);
    assert_eq!(
        crate::modesheet::standing(&duel).expect("sheet").ticks.set,
        0b1000
    );
    duel.cast_menu = None;
    sync(&mut duel, &engine);
    input::activate_card(&mut duel, farewell);
    assert_eq!(
        crate::modesheet::standing(&duel).expect("sheet").ticks.set,
        0
    );
}

/// A spell that chooses more than one mode on a face other than the front
/// is counted, priced and worded off that face (review of 16.12.2026): the
/// sheet read the front's modes whatever face was cast, so the back's spell
/// drew the front's rows and spree prices. No card in the pool prints one
/// yet, so the cards are made here: a battle whose transforming back (cast
/// by the engine from exile while the front shows) chooses one or more of
/// two modes, the second for {1} more; and a card with such a spell on both
/// faces, turned in hand to one or the other.
#[test]
fn a_back_face_s_modes_are_read_off_the_back_face() {
    use crate::modesheet::{mode_extra, spell_face};
    use baylee_cards_dsl::prelude::{
        AbilityDef, CardDef, Effect, ModeCount, PlayerRel, SpellMode, TypeSet, face, mana, mode,
    };
    static BACK: [SpellMode; 2] = [
        mode!(&[Effect::ExileGraveyard {
            player: PlayerRel::EachPlayer
        }]),
        mode!(
            &[Effect::ExileGraveyard {
                player: PlayerRel::EachPlayer
            }],
            additional_cost = Some(mana!("{1}")),
        ),
    ];
    static FRONT: [SpellMode; 3] = [
        mode!(&[Effect::ExileGraveyard {
            player: PlayerRel::EachPlayer
        }]),
        mode!(&[Effect::ExileGraveyard {
            player: PlayerRel::EachPlayer
        }]),
        mode!(&[Effect::ExileGraveyard {
            player: PlayerRel::EachPlayer
        }]),
    ];
    static BACK_SPELL: [AbilityDef; 1] = [AbilityDef::ModalSpell {
        choose: ModeCount::ONE_OR_MORE,
        modes: &BACK,
    }];
    static FRONT_SPELL: [AbilityDef; 1] = [AbilityDef::ModalSpell {
        choose: ModeCount::ONE_OR_MORE,
        modes: &FRONT,
    }];
    static BATTLE: CardDef = CardDef {
        faces: &[
            face!(name = "Front", types = TypeSet::BATTLE),
            face!(
                name = "Back",
                types = TypeSet::SORCERY,
                abilities = &BACK_SPELL
            ),
        ],
        ..CardDef::DEFAULT
    };
    static BOTH: CardDef = CardDef {
        faces: &[
            face!(
                name = "Front",
                types = TypeSet::SORCERY,
                abilities = &FRONT_SPELL
            ),
            face!(
                name = "Back",
                types = TypeSet::SORCERY,
                abilities = &BACK_SPELL
            ),
        ],
        ..CardDef::DEFAULT
    };

    let (face, modes) = spell_face(&BATTLE, 0).expect("the back's modal spell");
    assert_eq!(face, 1, "the front shows, and prints no modes");
    assert_eq!(modes.len(), 2, "two rows, the back's");
    assert_eq!(mode_extra(modes, 0), None);
    assert_eq!(mode_extra(modes, 1).as_deref(), Some("+ {1}"));

    let (face, modes) = spell_face(&BOTH, 1).expect("turned to its back");
    assert_eq!((face, modes.len()), (1, 2));
    let (face, modes) = spell_face(&BOTH, 0).expect("the front");
    assert_eq!((face, modes.len()), (0, 3));
    assert_eq!(mode_extra(modes, 1), None, "the front's modes add nothing");
}

/// Seat 0's permanents named `name`, tapped or not.
fn mine_named(
    engine: &baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>,
    name: &str,
) -> Vec<(ObjectId, bool)> {
    let mut duel = Duel::default();
    sync(&mut duel, engine);
    duel.view
        .as_ref()
        .expect("a view")
        .battlefield_of(PlayerId::new(0))
        .filter(|o| o.name.as_str() == name)
        .map(|o| (o.id, o.status.contains(baylee_view::ObjectStatus::TAPPED)))
        .collect()
}

/// Passes until the stack is empty, answering a discard ("then discard a
/// card") with the first card offered.
fn resolve_discarding_the_first(
    engine: &mut baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>,
) {
    for _ in 0..20 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        let action = match pending {
            Pending::ChooseCards { options, .. } => PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
            Pending::Priority { .. } if engine.state().zones.stack_is_empty() => return,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected question while it resolves: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("the stack did not settle");
}

/// Spree (CR 702.172a) with three unequal prices: Three Steps Ahead, `{U}`
/// and "+ {1}{U}" to counter, "+ {3}" to copy, "+ {2}" to draw two and
/// discard one, over six Islands and a Grizzly Bears. Each tick row draws
/// its own price, the counter cannot be ticked with nothing on the stack,
/// the cast row's price is `{U}` and the ticked modes' prices, and the copy
/// and the draw ticked together tap all six Islands and both happen: a
/// second Bears, two cards drawn and one discarded.
#[test]
fn three_steps_ahead_pays_the_two_spree_modes_ticked_and_resolves_both() {
    let mut board = vec!["Island"; 6];
    board.push("Grizzly Bears");
    let mut engine = table_holding(&board, &[], &["Three Steps Ahead"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let spell = in_hand(&duel, "Three Steps Ahead");
    let bears = mine_named(&engine, "Grizzly Bears")[0].0;
    let view = duel.view.as_ref().expect("a view");
    let (hand_before, graveyard_before) = (view.hand.len() - 1, view.graveyards[0].len());

    input::activate_card(&mut duel, spell);
    let sheet = crate::modesheet::standing(&duel).expect("a sheet of modes");
    assert_eq!(
        sheet.rows,
        [
            CastRow::Tick(0),
            CastRow::Tick(1),
            CastRow::Tick(2),
            CastRow::Cast
        ]
    );
    assert_eq!(
        (0..3).map(|mode| sheet.extra(mode)).collect::<Vec<_>>(),
        [
            Some("+ {1}{U}".to_string()),
            Some("+ {3}".to_string()),
            Some("+ {2}".to_string())
        ],
        "each mode draws its own price"
    );
    assert!(!sheet.open(0), "nothing on the stack to counter");
    assert_eq!(
        sheet.cursor(),
        1,
        "the cursor stands on the first mode that can be ticked, not the counter"
    );

    input::pick_choice(&mut duel, MODE_TICK + 1);
    let one = crate::modesheet::standing(&duel).expect("sheet");
    assert_eq!(one.ticks.set, 0b010);
    assert_eq!(
        one.cost(),
        Some(baylee_core::mana::ManaCost::parse("{3}{U}")),
        "the copy alone"
    );
    input::pick_choice(&mut duel, MODE_TICK + 2);
    let two = crate::modesheet::standing(&duel).expect("sheet");
    assert_eq!(two.ticks.set, 0b110);
    assert_eq!(
        two.cost(),
        Some(baylee_core::mana::ManaCost::parse("{5}{U}")),
        "{{U}}, {{3}} and {{2}}"
    );

    input::pick_choice(&mut duel, MODE_CAST);
    assert_eq!(duel.cast_answer, Some((spell, CastModeKind::Modes(0b110))));
    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("the copy asks for its target: {:?}", engine.pending());
    };
    assert_eq!(options, [bears], "the copy's target is the Bears");
    // The player clicks the Bears and confirms, and the run taps on.
    input::activate_card(&mut duel, bears);
    let answer = duel
        .interaction
        .as_ref()
        .and_then(Interaction::confirm)
        .expect("the Bears answer the question");
    duel.submit(answer);
    cast(&mut duel, &mut engine);
    assert!(
        mine_named(&engine, "Island")
            .iter()
            .all(|(_, tapped)| *tapped),
        "all six Islands paid for the two modes"
    );
    assert!(
        !engine.state().zones.stack_is_empty(),
        "the spell is on the stack"
    );

    resolve_discarding_the_first(&mut engine);
    assert_eq!(
        mine_named(&engine, "Grizzly Bears").len(),
        2,
        "the copy mode made a second Bears"
    );
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let view = duel.view.as_ref().expect("a view");
    assert_eq!(
        view.hand.len(),
        hand_before + 1,
        "the spell cast, two drawn and one discarded"
    );
    assert_eq!(
        view.graveyards[0].len(),
        graveyard_before + 2,
        "the spell and the card discarded"
    );
}

/// Over five Islands the copy (`{3}`) and the draw (`{2}`) together cost
/// `{5}{U}`, one more than the mana: with either ticked, the other cannot
/// be added, and the cast row keeps the ticked one's price.
#[test]
fn a_spree_mode_the_mana_does_not_reach_cannot_be_added() {
    let mut board = vec!["Island"; 5];
    board.push("Grizzly Bears");
    let engine = table_holding(&board, &[], &["Three Steps Ahead"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let spell = in_hand(&duel, "Three Steps Ahead");

    input::activate_card(&mut duel, spell);
    input::pick_choice(&mut duel, MODE_TICK + 1);
    let sheet = crate::modesheet::standing(&duel).expect("sheet");
    assert!(!sheet.open(2), "the draw does not fit beside the copy");
    input::pick_choice(&mut duel, MODE_TICK + 2);
    let sheet = crate::modesheet::standing(&duel).expect("sheet");
    assert_eq!(sheet.ticks.set, 0b010, "the tick is refused");
    assert_eq!(
        sheet.cost(),
        Some(baylee_core::mana::ManaCost::parse("{3}{U}"))
    );

    input::pick_choice(&mut duel, MODE_TICK + 1);
    input::pick_choice(&mut duel, MODE_TICK + 2);
    let sheet = crate::modesheet::standing(&duel).expect("sheet");
    assert_eq!(sheet.ticks.set, 0b100, "the draw alone");
    assert_eq!(
        sheet.cost(),
        Some(baylee_core::mana::ManaCost::parse("{2}{U}"))
    );
    assert!(!sheet.open(1), "and the copy does not fit beside it");
}

/// A triggered ability's modes are read off the card like a spell's, and
/// nothing is cast: the sheet's last row confirms them, or chooses none.
#[test]
fn a_triggered_ability_s_modes_are_confirmed_and_not_cast() {
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::modepick::{ModeSets, Ticks};
    static MODES: [baylee_cards_dsl::SpellMode; 2] = [
        baylee_cards_dsl::SpellMode::new(&[baylee_cards_dsl::Effect::gain_life(1)]),
        baylee_cards_dsl::SpellMode::new(&[baylee_cards_dsl::Effect::gain_life(2)]),
    ];
    static ABILITIES: [baylee_cards_dsl::AbilityDef; 1] = [baylee_cards_dsl::modal_triggered!(
        baylee_cards_dsl::Trigger::ETB,
        &MODES,
        choose = &baylee_cards_dsl::TriggerModes::up_to(baylee_cards_dsl::Amount::Fixed(1))
    )];
    let def = baylee_cards_dsl::CardDef {
        abilities: &ABILITIES,
        ..baylee_cards_dsl::CardDef::DEFAULT
    };
    let (face, modes) = crate::modesheet::trigger_face(&def, 0, &[]).expect("its modes");
    assert_eq!((face, modes.len()), (0, 2));

    let sets = ModeSets::of([
        (0, CastModeKind::Modes(0)),
        (1, CastModeKind::Modes(0b01)),
        (2, CastModeKind::Modes(0b10)),
    ])
    .expect("sets of modes");
    let mut sheet = crate::modesheet::ModeSheet {
        card: ObjectId::new(7, 0),
        engine: true,
        options: Vec::new(),
        sets,
        modes: 2,
        printed: Some((face, modes)),
        trigger: true,
        rows: Vec::new(),
        ticks: Ticks::default(),
    };
    assert_eq!(sheet.take_words(), Phrase::BrowseNone);
    sheet.ticks.set = 0b10;
    assert_eq!(sheet.take_words(), Phrase::BrowseConfirm);
    sheet.trigger = false;
    assert_eq!(sheet.take_words(), Phrase::CastNormally);
}

#[test]
fn the_trigger_that_asks_is_the_one_that_can_have_made_the_offer() {
    use baylee_cards_dsl::{AbilityDef, Amount, Effect, SpellMode, Trigger, TriggerModes};
    const ONE: SpellMode = SpellMode::new(&[Effect::gain_life(1)]);
    const TWO: SpellMode = SpellMode::new(&[Effect::gain_life(2)]);
    static PAIR: [SpellMode; 2] = [ONE, TWO];
    static SAME_PAIR: [SpellMode; 2] = [ONE, TWO];
    static THREE: [SpellMode; 3] = [TWO, ONE, ONE];
    static ABILITIES: [AbilityDef; 2] = [
        baylee_cards_dsl::modal_triggered!(
            Trigger::ETB,
            &PAIR,
            choose = &TriggerModes::up_to(Amount::Fixed(1))
        ),
        baylee_cards_dsl::modal_triggered!(
            Trigger::ETB,
            &THREE,
            choose = &TriggerModes::exactly(Amount::Fixed(2))
        ),
    ];
    static ENTERS_OR_ATTACKS: [AbilityDef; 2] = [
        ABILITIES[0],
        baylee_cards_dsl::modal_triggered!(
            Trigger::ETB,
            &SAME_PAIR,
            choose = &TriggerModes::up_to(Amount::Fixed(1))
        ),
    ];
    static ALIKE: [AbilityDef; 2] = [
        ABILITIES[1],
        baylee_cards_dsl::modal_triggered!(
            Trigger::ETB,
            &[ONE, ONE, ONE],
            choose = &TriggerModes::exactly(Amount::Fixed(2))
        ),
    ];
    let named = |abilities: &'static [AbilityDef], sets: &[u8]| {
        let def = baylee_cards_dsl::CardDef {
            abilities,
            ..baylee_cards_dsl::CardDef::DEFAULT
        };
        let options: Vec<_> = sets
            .iter()
            .zip(0..)
            .map(|(&set, index)| baylee_engine::choice::CastModeDesc {
                index,
                kind: CastModeKind::Modes(set),
                cost: baylee_core::mana::ManaCost::ZERO,
            })
            .collect();
        crate::modesheet::trigger_face(&def, 0, &options).map(|(_, modes)| modes.len())
    };
    assert_eq!(named(&ABILITIES, &[0b01, 0b10, 0]), Some(2));
    assert_eq!(
        named(&ABILITIES, &[0b011, 0b101, 0b110]),
        None,
        "the second one asks, and the sentences known are the first one's"
    );
    assert_eq!(named(&ENTERS_OR_ATTACKS, &[0b01, 0b10, 0]), Some(2));
    assert_eq!(named(&ALIKE, &[0b011]), None, "either can have asked");
}
