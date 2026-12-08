//! Miracle paid by the house through real engine offers and projected debt.

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_ai::{AIProfile, HeuristicAgent, pending_player};
use baylee_cards_pool as _;
use baylee_core::ids::PlayerId;
use baylee_core::preset::DeckEntry;
use baylee_engine::choice::{Pending, PlayerAction, YesNoPrompt};
use baylee_engine::engine::Engine;
use baylee_engine::zone::Zone;
use baylee_gamehost::{RegistryLookup, SeatContext, owed_payment, player_view};

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: baylee_core::ids::PrintRef::new(0),
    }
}

#[test]
fn temporal_mastery_is_cast_for_miracle_with_no_floating_mana() {
    plays_temporal_mastery_for_miracle(0);
}

/// From rules revision 1 the house reveals the card as it is drawn (CR
/// 702.94a) and casts it when the reveal's trigger asks, paying in the same
/// mana window.
#[test]
fn the_house_reveals_and_casts_temporal_mastery_at_rules_revision_1() {
    plays_temporal_mastery_for_miracle(baylee_core::preset::RULES_REVISION);
}

fn plays_temporal_mastery_for_miracle(rules_revision: u16) {
    let mut preset = baylee_cards::decks::probe_preset(41, entry("Temporal Mastery").card).unwrap();
    preset.house_rules.rules_revision = rules_revision;
    for seat in &mut preset.seats {
        seat.starting_hand = Some(vec![]);
        seat.starting_battlefield.clear();
    }
    preset.seats[0].starting_battlefield = vec![entry("Island"); 3];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let me = PlayerId::new(0);
    let mut revealed = None;
    let mut miracle = None;
    let mut taps = 0;
    for seq in 0..400 {
        if let Some(card) = miracle
            && engine
                .state()
                .object(card)
                .is_some_and(|o| o.zone == Zone::Exile)
        {
            assert!(
                !engine.state().extra_turns.is_empty(),
                "the extra turn was earned"
            );
            assert_eq!(taps, 2, "exactly {{1}}{{U}} was made in the payment window");
            assert_eq!(engine.state().players[0].mana_pool.total(), 0);
            return;
        }
        let pending = engine.pending();
        let seat = pending_player(pending).expect("game remains live");
        let context = SeatContext {
            awaiting: Some(seat),
            owed: owed_payment(&engine),
            ..Default::default()
        };
        let view = player_view(engine.state(), seat, seq, Some(pending), &context, &[]);
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::YesNo { .. } if seat != me => PlayerAction::YesNo(false),
            Pending::Priority { .. } if seat != me => PlayerAction::PassPriority,
            _ => agent.act_with_context(&view, pending, &engine.decision_context()),
        };
        if let Pending::YesNo {
            prompt: YesNoPrompt::RevealForMiracle { card },
            ..
        } = pending
            && seat == me
        {
            assert!(rules_revision >= 1, "asked from revision 1 only");
            assert_eq!(action, PlayerAction::YesNo(true), "the house reveals it");
            revealed = Some(*card);
        }
        if let Pending::YesNo {
            prompt: YesNoPrompt::Miracle { card },
            ..
        } = pending
            && seat == me
        {
            if rules_revision >= 1 {
                assert_eq!(revealed, Some(*card), "the cast follows its reveal");
            } else {
                assert_eq!(revealed, None);
            }
            assert_eq!(engine.state().players[0].mana_pool.total(), 0);
            assert_eq!(action, PlayerAction::YesNo(true));
            miracle = Some(*card);
        }
        if matches!(action, PlayerAction::ActivateManaAbility { .. }) && seat == me {
            assert_eq!(
                engine.payment_window(),
                Some((
                    me,
                    baylee_core::mana::ManaPayment::Fixed("{1}{U}".parse().unwrap())
                ))
            );
            taps += 1;
        }
        engine
            .apply(seat, action)
            .expect("every AI action is legal");
    }
    panic!("the AI never resolved Temporal Mastery through miracle");
}
