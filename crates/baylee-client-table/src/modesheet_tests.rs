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
fn sync(duel: &mut Duel, engine: &baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>) {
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
fn cast(
    duel: &mut Duel,
    engine: &mut baylee_engine::engine::Engine<baylee_gamehost::RegistryLookup>,
) {
    for _ in 0..30 {
        take_the_chosen_cast_mode(duel);
        if duel.outbox.is_empty() && duel.mana_run.is_some() {
            advance_mana_run(duel);
        }
        let sent = std::mem::take(&mut duel.outbox);
        if sent.is_empty() && duel.mana_run.is_none() {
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
