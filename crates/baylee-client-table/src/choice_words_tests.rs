//! A choice made while something resolves or enters, asked by a real engine
//! and read as the chooser's rows: the words come from the view the host
//! sends, not from a fixture that already agrees with them.

use super::*;
use crate::activation_payment_tests::sync;
use baylee_client_core::i18n::Lang;
use baylee_core::preset::{DeckEntry, SeatGraveyard};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_engine::turn::Step;
use baylee_gamehost::RegistryLookup;

const ME: PlayerId = PlayerId::new(0);

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}`")),
        print: baylee_core::ids::PrintRef::new(0),
    }
}

/// A main phase of seat 0's own turn.
fn main_phase(board: &[&str], hand: &[&str], graveyard: &[&str]) -> Engine<RegistryLookup> {
    let entries = |names: &[&str]| names.iter().map(|name| entry(name)).collect::<Vec<_>>();
    let mut preset =
        baylee_cards::decks::probe_preset(41, entry("Forest").card).expect("a probe table");
    for seat in &mut preset.seats {
        seat.starting_hand = Some(Vec::new());
        seat.starting_battlefield.clear();
    }
    preset.seats[0].starting_battlefield = entries(board);
    preset.seats[0].starting_hand = Some(entries(hand));
    if !graveyard.is_empty() {
        preset
            .house_rules
            .scenario
            .get_or_insert_with(Default::default)
            .starting_graveyards
            .push(SeatGraveyard {
                seat: 0,
                cards: entries(graveyard),
            });
    }
    let mut engine = Engine::new(&preset, RegistryLookup).expect("a table");
    for _ in 0..200 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        if matches!(pending, Pending::Priority { .. })
            && player == ME
            && engine.state().turn.active == ME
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
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("no main phase");
}

/// Answers everything on the way to the next question asked as modes.
fn until_the_choice(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..40 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        let action = match pending {
            Pending::ChooseCastMode { .. } => return,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::YesNo { .. } => PlayerAction::YesNo(true),
            Pending::ChooseTargets { options, .. } => PlayerAction::ChooseTargets {
                objects: vec![options[0]],
                players: Vec::new(),
            },
            other => panic!("unexpected question on the way: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("the choice was never asked");
}

/// The rows the chooser draws for what `engine` asks now.
fn rows(engine: &Engine<RegistryLookup>, lang: Lang) -> Vec<String> {
    let mut duel = Duel::default();
    sync(&mut duel, engine);
    let question = duel.interaction.as_ref().expect("a question");
    crate::choices::options(
        &question.prompt(),
        lang,
        None,
        "",
        crate::choices::FaceNames {
            view: duel.view.as_ref(),
            texts: None,
        },
    )
    .expect("a chooser")
    .into_iter()
    .map(|row| row.label)
    .collect()
}

/// Emeria Shepherd's landfall for a Plains ("you may return that card to the
/// battlefield instead") read "Mode 1" and "Mode 2".
#[test]
fn emeria_shepherds_two_ways_back_are_rows_in_words() {
    let mut engine = main_phase(&["Emeria Shepherd"], &["Plains"], &["Grizzly Bears"]);
    let Pending::Priority { legal, .. } = engine.pending() else {
        unreachable!("the main phase is priority");
    };
    let plains = legal.lands[0];
    engine
        .apply(ME, PlayerAction::PlayLand { card: plains })
        .expect("a land drop");
    until_the_choice(&mut engine);
    assert_eq!(
        rows(&engine, Lang::En),
        [
            "Return it to the battlefield",
            "Return it to its owner's hand"
        ]
    );
    assert_eq!(
        rows(&engine, Lang::De),
        [
            "Ins Spiel zurückbringen",
            "Auf die Hand des Besitzers zurückbringen"
        ]
    );
}

/// Primal Clay is a spell when it asks which creature it enters as, and it
/// is asked before it is a permanent (CR 614.12a).
#[test]
fn primal_clay_asks_its_shape_in_words() {
    let mountains = ["Mountain"; 4];
    let mut engine = main_phase(&mountains, &["Primal Clay"], &[]);
    for _ in 0..4 {
        let Pending::Priority { legal, .. } = engine.pending() else {
            unreachable!("taps keep priority");
        };
        let source = legal.mana_abilities[0];
        engine
            .apply(ME, PlayerAction::ActivateManaAbility { source })
            .expect("a Mountain");
    }
    let Pending::Priority { legal, .. } = engine.pending() else {
        unreachable!("taps keep priority");
    };
    let clay = legal.castable[0];
    engine
        .apply(ME, PlayerAction::CastSpell { card: clay })
        .expect("Primal Clay is paid for");
    until_the_choice(&mut engine);
    assert_eq!(
        rows(&engine, Lang::En),
        ["3/3", "2/2, flying", "1/6, Wall, defender"]
    );
    assert_eq!(
        rows(&engine, Lang::De),
        ["3/3", "2/2, Flugfähigkeit", "1/6, Mauer, Verteidiger"]
    );
}

/// A question from the wire to the row: the note the host sends beside it
/// (`ChoiceRequest.context`) names the ability that asks. The bearer of
/// Hunter's Axe prints a modal trigger of its own, so the view alone leaves
/// open which of the two asks, and the rows were bare modes where the
/// language-model seat read the keywords.
#[test]
fn the_note_beside_a_question_reaches_the_rows() {
    use baylee_client_core::test_support::{ViewBuilder, printed};
    use baylee_engine::choice::{CastModeDesc, CastModeKind};
    use baylee_engine::engine::DecisionNote;
    use baylee_protocol::v1;
    use baylee_view::RulesFace;

    let card = |name: &str| entry(name).card;
    let (bearer, axe) = (card("Inspirit, Flagship Vessel"), card("Hunter's Axe"));
    let mut permanent = printed(1, 0, "Inspirit, Flagship Vessel", 0);
    permanent.card.as_mut().expect("a card").index = bearer;
    permanent.rules = Some(RulesFace {
        card: bearer,
        face: 0,
    });
    let object = permanent.id;
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![permanent])
        .with_awaiting(Some(0))
        .build();
    let grant = baylee_cards::by_index(axe)
        .expect("a card")
        .abilities_for_face(0)
        .iter()
        .position(|ability| {
            matches!(ability, baylee_cards_dsl::AbilityDef::Static(given)
                if matches!(given.modifier, baylee_cards_dsl::Modifier::GrantTriggeredDefinition(_)))
        })
        .expect("the Axe's grant");
    let note = DecisionNote {
        source: Some(object),
        printed: Some((axe, 0)),
        ability: u32::try_from(grant).ok(),
        done: Some(0),
        ..DecisionNote::default()
    };
    let pending = Pending::ChooseCastMode {
        player: ME,
        object,
        options: (0..2)
            .map(|i| CastModeDesc {
                index: u32::try_from(i).expect("two options"),
                kind: CastModeKind::Mode(i),
                cost: baylee_core::mana::ManaCost::ZERO,
            })
            .collect(),
    };
    let rows_for = |context: Vec<u8>| -> Vec<String> {
        let envelope = v1::Envelope {
            msg: Some(v1::envelope::Msg::ChoiceRequest(v1::ChoiceRequest {
                game_id: String::new(),
                seq: 1,
                decision_id: Some(1),
                pending: baylee_core::wire::encode(&pending),
                context,
            })),
        };
        let question = crate::host::host_message(envelope, &mut crate::host::SeatViews::default())
            .expect("a question");
        let app = crate::cue_feed_tests::table_told(vec![
            crate::host::HostMessage::View(Box::new(view.clone()), None),
            question,
        ]);
        let duel = app.world().resource::<Duel>();
        let asked = duel.interaction.as_ref().expect("a question stands");
        crate::choices::options(
            &asked.prompt(),
            Lang::En,
            None,
            duel.chooser_search(),
            crate::choices::FaceNames {
                view: duel.view.as_ref(),
                texts: None,
            },
        )
        .expect("a chooser")
        .into_iter()
        .map(|row| row.label)
        .collect()
    };
    let gifts = ["Trample", "Deathtouch"];
    assert_eq!(rows_for(baylee_core::wire::encode(&note)), gifts);
    // Without a note, and with one this build cannot read, the question
    // stands as it did.
    for context in [Vec::new(), vec![0xff; 3]] {
        let rows = rows_for(context);
        assert_eq!(rows.len(), 2);
        assert_ne!(rows, gifts);
    }
}

/// The client counts the symbols of a price itself (Baron Helmut Zemo), so its
/// count has to be the engine's: a split card with both halves (CR 709.4b), an
/// adventurer and a two-faced card with the front alone, a hybrid or Phyrexian
/// symbol as one.
#[test]
fn a_cards_symbols_are_counted_as_the_engine_counts_them() {
    use baylee_core::color::{Color, ColorSet};
    let names = [
        "Life",
        "Fire",
        "Necropotence",
        "Foulmire Knight",
        "Malakir Rebirth",
        "Deathrite Shaman",
        "Dismember",
        "Sol Ring",
    ];
    let engine = main_phase(&[], &[], &names);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let buried = &duel.view.as_ref().expect("a view").graveyards[0];
    assert_eq!(buried.len(), names.len());
    for card in buried {
        let truth = engine.state().object(card.id).expect("the same card");
        for color in Color::ALL {
            assert_eq!(
                baylee_client_core::decision::symbols_in_cost(card, color),
                baylee_engine::eval::mana_symbols_of(truth, ColorSet::from_slice(&[color])),
                "{} {color:?}",
                card.name
            );
        }
    }
    let life = buried.iter().find(|card| card.name.contains("Life"));
    let life = life.expect("Life // Death");
    let of = |color| baylee_client_core::decision::symbols_in_cost(life, color);
    assert_eq!((of(Color::Green), of(Color::Black)), (1, 1));
}

/// A question about such a price is told of the symbols when it arrives, or
/// the window counted cards and let a short answer go.
#[test]
fn a_price_in_mana_symbols_is_counted_from_the_moment_it_is_asked() {
    use baylee_engine::choice::ChoicePrompt;
    let cards: Vec<_> = (1..=6)
        .map(|slot| crate::registry_printed(slot, 0, "Necropotence"))
        .collect();
    let options: Vec<_> = cards.iter().map(|card| card.id).collect();
    let mut duel = Duel::default();
    duel.receive_view(
        baylee_client_core::test_support::ViewBuilder::new(2)
            .with_graveyard(0, cards)
            .build(),
    );
    duel.receive_question(
        Pending::ChooseCards {
            player: ME,
            options: options.clone(),
            min: 5,
            max: 6,
            prompt: ChoicePrompt::CostExile,
            total: None,
        },
        Some(Box::new(baylee_engine::engine::DecisionNote {
            printed: Some((entry("Baron Helmut Zemo").card, 0)),
            ability: Some(1),
            ..Default::default()
        })),
    );
    let asked = duel.interaction.as_mut().expect("a question");
    asked.toggle(options[0]);
    let sum = asked.sum_tally().expect("a sum");
    assert_eq!(sum.said(Lang::En), "3 of 15 black mana symbols");
}
