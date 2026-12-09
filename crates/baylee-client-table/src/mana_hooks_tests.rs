//! The mana stream's hooks against a real engine (#574): an ability armed,
//! paid with the suggestion, each action told back as a record line, makes
//! one payment line with its taps, its lines and its result.
use super::*;
use baylee_core::preset::DeckEntry;
use baylee_engine::{engine::Engine, turn::Step};
use baylee_gamehost::{RegistryLookup, SeatContext, player_view};
use baylee_protocol::mana::{By, How, Line, Outcome, Paid};

fn table(board: &[&str]) -> Engine<RegistryLookup> {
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

fn sync(duel: &mut Duel, engine: &Engine<RegistryLookup>) {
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

/// Sends what the table queued as `flush_outbox` does, applies it, and tells
/// the table the record line each became, counting from `n`.
fn flush(duel: &mut Duel, engine: &mut Engine<RegistryLookup>, n: &mut u64) {
    for action in std::mem::take(&mut duel.outbox) {
        duel.note_mana_sent(&action);
        engine.apply(PlayerId::new(0), action).unwrap();
        let now = duel.mana_now();
        duel.mana_stream.told(&[(*n, By::Seat)], now);
        *n += 1;
    }
    sync(duel, engine);
}

#[test]
fn an_ability_paid_with_the_suggestion_is_one_payment_with_its_lines() {
    let mut engine = table(&["Maskwood Nexus", "Forest", "Forest", "Forest"]);
    let mut duel = Duel::default();
    // A recorded table: the engine has told the seat a line before.
    duel.mana_stream.told(&[(9, By::Seat)], 0);
    let mut n = 10;
    sync(&mut duel, &engine);
    let nexus = duel
        .view
        .as_ref()
        .unwrap()
        .battlefield
        .iter()
        .find(|o| o.name == "Maskwood Nexus")
        .unwrap()
        .id;
    input::activate_card(&mut duel, nexus);
    assert!(duel.mana_stream.paying(), "the armed draft opens a payment");
    input::fire_armed(&mut duel);
    for _ in 0..20 {
        if duel.mana_run.is_none() {
            break;
        }
        advance_mana_run(&mut duel);
        flush(&mut duel, &mut engine, &mut n);
    }
    flush(&mut duel, &mut engine, &mut n);
    assert!(
        !duel.mana_stream.paying(),
        "the activation's line closes it"
    );
    let (from, lines) = duel.mana_stream.batch().expect("a line to send");
    assert_eq!(from, 0);
    let [Line::Payment(payment)] = lines.as_slice() else {
        panic!("one payment: {lines:?}");
    };
    assert_eq!(payment.paying.what, Paid::Ability);
    assert_eq!(
        payment.paying.object,
        Some(crate::mana_stream::wire_id(nexus))
    );
    assert_eq!(payment.after_n, Some(9));
    assert_eq!(payment.cost, "{3}");
    assert_eq!(payment.suggestion.len(), 3);
    assert_eq!(payment.taps.len(), 3);
    assert!(
        payment
            .taps
            .iter()
            .all(|t| t.how == How::Plan && t.n.is_some())
    );
    assert_eq!(payment.paid_n, Some([10, 13]));
    assert_eq!(payment.result, Outcome::TakenWhole);
    assert!(
        payment.sources.len() >= 3,
        "the forests as the client read them"
    );
    assert!(payment.times.pay.is_some() && payment.times.done.is_some());
    let batch = baylee_protocol::mana::Batch {
        contract: baylee_protocol::mana::CONTRACT.to_owned(),
        seat: 0,
        from,
        client: duel.mana_client(),
        lines,
    };
    assert_eq!(batch.check(), Ok(()), "a batch the gateway takes");
}
