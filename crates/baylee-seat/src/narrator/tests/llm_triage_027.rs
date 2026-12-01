//! Regression tests for open LLM-seat bugs fixed on `codex/release-0.2.7`
//! (`01a22f7a` `ChoosePlayer` context, `01a22ffe` Commander 0-free-mulligan wording).

use super::carbon_b4::{asked_with_note, told};
use super::*;
use crate::wake::tests::played::position;
use baylee_core::preset::{DeckEntry, FormatId, GamePreset, SeatController};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;

fn deck_entry(name: &str) -> DeckEntry {
    DeckEntry {
        card: baylee_cards::decks::by_name(name)
            .unwrap_or_else(|| panic!("{name} is not in the pool")),
        print: baylee_core::ids::PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    }
}

fn two_player_commander_session(free_mulligans: u8) -> Session {
    let mut preset: GamePreset =
        baylee_cards::decks::probe_preset(777, deck_entry("Island").card).unwrap();
    preset.format = FormatId::Commander;
    preset.house_rules.free_mulligans = Some(free_mulligans);
    preset.house_rules.starting_player = Some(0);
    for seat in &mut preset.seats {
        seat.controller = SeatController::Human { user_id: 0 };
        seat.starting_battlefield.clear();
    }
    Session::new(&preset).unwrap()
}

/// Report `01a22f7a`: when `Ancestral Vision` finishes Suspend on upkeep while
/// `Mana Vault`'s upkeep trigger is also queued, `Mana Vault` uses `YesNo` (never
/// `ChoosePlayer`), and `Ancestral Vision`'s `Pending::ChoosePlayer` prompt names
/// both `Ancestral Vision` and its ability text from `Request::note`.
#[test]
fn choose_player_prompt_names_asking_card_and_ability() {
    let (mut session, view, _) = position(
        &["Island", "Sol Ring"],
        &["Ancestral Vision", "Mana Vault"],
        &[],
    );

    let island = view
        .battlefield
        .iter()
        .find(|o| o.name == "Island")
        .expect("Island")
        .id;
    let ring = view
        .battlefield
        .iter()
        .find(|o| o.name == "Sol Ring")
        .expect("Sol Ring")
        .id;
    let vision = view
        .hand
        .iter()
        .find(|o| o.name == "Ancestral Vision")
        .expect("Ancestral Vision")
        .id;
    let vault = view
        .hand
        .iter()
        .find(|o| o.name == "Mana Vault")
        .expect("Mana Vault")
        .id;

    // Suspend Ancestral Vision with 4 time counters, then cast & tap Mana Vault
    // so its upkeep untap trigger fires alongside Suspend ticks on later upkeeps.
    session
        .act_slice(ME, PlayerAction::ActivateManaAbility { source: island }, 0)
        .unwrap();
    session
        .act_slice(ME, PlayerAction::Suspend { card: vision }, 0)
        .unwrap();
    session
        .act_slice(
            ME,
            PlayerAction::ActivateAbility {
                source: ring,
                ability_index: 0,
            },
            0,
        )
        .unwrap();
    session
        .act_slice(ME, PlayerAction::CastSpell { card: vault }, 0)
        .unwrap();
    // Resolve Mana Vault onto the battlefield, then tap its battlefield ObjectId.
    let (vault_bf, vault_mana_ability) = loop {
        let pending = session.pending().clone();
        if let Pending::Priority { player, legal } = &pending
            && *player == ME
            && let Some(obj) = session
                .observe_view(ME)
                .battlefield
                .iter()
                .find(|o| o.name == "Mana Vault")
        {
            let ability_index = legal
                .abilities
                .iter()
                .find(|&&(id, _)| id == obj.id)
                .map(|&(_, idx)| idx)
                .expect("Mana Vault mana ability offered");
            break (obj.id, ability_index);
        }
        let actor = pending.asked().expect("active");
        session
            .act_slice(actor, PlayerAction::PassPriority, 0)
            .unwrap();
    };
    session
        .act_slice(
            ME,
            PlayerAction::ActivateAbility {
                source: vault_bf,
                ability_index: vault_mana_ability,
            },
            0,
        )
        .unwrap();

    let (saw_vault_yes_no, text) = advance_to_choose_player(&mut session);

    assert!(
        saw_vault_yes_no,
        "Mana Vault upkeep trigger should prompt YesNo naming Mana Vault, not ChoosePlayer"
    );
    assert!(
        text.contains("QUESTION: Choose a player for Ancestral Vision #"),
        "ChoosePlayer prompt should name the asking card:\n{text}"
    );
    assert!(
        text.contains("Target player draws three cards."),
        "ChoosePlayer prompt should include Ancestral Vision's spell text:\n{text}"
    );
}

fn advance_to_choose_player(session: &mut Session) -> (bool, String) {
    let mut saw_vault_yes_no = false;
    for _ in 0..400 {
        let pending = session.pending().clone();
        let actor = pending.asked().expect("game remains active");
        if actor == ME && matches!(pending, Pending::ChoosePlayer { .. }) {
            let req = asked_with_note(session);
            let prompt = told(&req);
            session
                .act_slice(ME, PlayerAction::ChoosePlayer(ME), 0)
                .unwrap();
            return (saw_vault_yes_no, prompt);
        }
        let action = match &pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers {
                blockers: Vec::new(),
            },
            Pending::Arrange { cards, .. } => PlayerAction::Arrange {
                piles: vec![cards.clone()],
            },
            Pending::DiscardChoice { count, .. } => {
                let hand = session.observe_view(actor).hand;
                PlayerAction::ChooseObjects {
                    objects: hand
                        .iter()
                        .take(usize::from(*count))
                        .map(|o| o.id)
                        .collect(),
                }
            }
            Pending::YesNo { .. } => {
                if actor == ME {
                    let req = asked_with_note(session);
                    if told(&req).contains("Mana Vault") {
                        saw_vault_yes_no = true;
                        PlayerAction::YesNo(false)
                    } else {
                        PlayerAction::YesNo(true)
                    }
                } else {
                    PlayerAction::YesNo(false)
                }
            }
            other => panic!("unexpected pending decision before ChoosePlayer: {other:?}"),
        };
        session.act_slice(actor, action, 0).unwrap();
    }
    panic!("Ancestral Vision did not prompt ChoosePlayer within turn budget");
}

/// Without a `DecisionNote` (or when identity is hidden), `ChoosePlayer` falls
/// back cleanly to the plain question without leaking hidden card info.
#[test]
fn choose_player_without_note_keeps_plain_question() {
    let (view, log) = board();
    let req = request(
        view,
        Pending::ChoosePlayer {
            player: ME,
            options: vec![ME, THEM],
        },
        log,
    );
    let text = told(&req);
    assert!(
        text.contains("QUESTION: Choose a player.\n"),
        "expected plain ChoosePlayer question when note is None:\n{text}"
    );
}

/// Reports `01a22ffe`, `01a22ff6`, `01a22fa3`, `01a22e85`, `01a22dd9`, and `01a2299b` #1:
/// in 2-player Commander tables configured with `0` free mulligans, every mulligan prompt
/// must state that no mulligans are free and report exact keep/next bottom counts matching
/// the engine's `Pending::MulliganBottom { count }`.
#[test]
fn commander_zero_free_mulligans_prompt_states_exact_bottom_counts() {
    let mut session = two_player_commander_session(0);
    let first = asked_with_note(&session);
    let mut narrator = Narrator::new(&first.context);

    // taken = 0, free = false
    let w0 = narrator.wake(&first, &[], None);
    assert!(
        w0.text
            .contains("0 mulligans; no mulligans are free at this table"),
        "{}",
        w0.text
    );
    assert!(
        w0.text
            .contains("Keeping now puts no cards on the bottom of your library"),
        "{}",
        w0.text
    );
    assert!(
        w0.text
            .contains("keeping the next hand will put 1 card on the bottom"),
        "{}",
        w0.text
    );
    assert!(
        !w0.text.contains("the next one is free"),
        "must not claim free mulligan:\n{}",
        w0.text
    );
    assert!(
        !w0.text.contains("for each mulligan that was not free"),
        "{}",
        w0.text
    );

    session
        .act_slice(ME, PlayerAction::MulliganTake, 0)
        .unwrap();

    // taken = 1, free = false
    let second = asked_with_note(&session);
    let w1 = narrator.wake(&second, &[], None);
    assert!(
        w1.text
            .contains("1 mulligan; no mulligans are free at this table"),
        "{}",
        w1.text
    );
    assert!(
        w1.text
            .contains("Keeping now puts 1 card on the bottom of your library"),
        "{}",
        w1.text
    );
    assert!(
        w1.text
            .contains("keeping the next hand will put 2 cards on the bottom"),
        "{}",
        w1.text
    );

    session
        .act_slice(ME, PlayerAction::MulliganTake, 0)
        .unwrap();

    // taken = 2, free = false -> keep -> MulliganBottom { count: 2 }
    let third = asked_with_note(&session);
    let w2 = narrator.wake(&third, &[], None);
    assert!(
        w2.text
            .contains("2 mulligans; no mulligans are free at this table"),
        "{}",
        w2.text
    );
    assert!(
        w2.text
            .contains("Keeping now puts 2 cards on the bottom of your library"),
        "{}",
        w2.text
    );

    session
        .act_slice(ME, PlayerAction::MulliganKeep, 0)
        .unwrap();
    assert!(
        matches!(
            session.pending(),
            Pending::MulliganBottom { player, count: 2 } if *player == ME
        ),
        "expected MulliganBottom count 2 matching prompt, got {:?}",
        session.pending()
    );
}

/// When a Commander table DOES allow 1 free mulligan, the first prompt keeps
/// `; the next one is free`, and subsequent prompts accurately track 1 free mulligan.
#[test]
fn commander_one_free_mulligan_prompt_tracks_one_free_then_bottom_counts() {
    let mut session = two_player_commander_session(1);
    let first = asked_with_note(&session);
    let mut narrator = Narrator::new(&first.context);

    let w0 = narrator.wake(&first, &[], None);
    assert!(
        w0.text.contains("0 mulligans; the next one is free"),
        "{}",
        w0.text
    );
    assert!(
        w0.text
            .contains("Keeping now or after the free mulligan puts no cards on the bottom"),
        "{}",
        w0.text
    );
    session
        .act_slice(ME, PlayerAction::MulliganTake, 0)
        .unwrap();

    let second = asked_with_note(&session);
    let w1 = narrator.wake(&second, &[], None);
    assert!(
        w1.text
            .contains("1 mulligan; 1 mulligan was free at this table"),
        "{}",
        w1.text
    );
    assert!(
        w1.text
            .contains("Keeping now puts no cards on the bottom of your library"),
        "{}",
        w1.text
    );
    assert!(
        w1.text
            .contains("keeping the next hand will put 1 card on the bottom"),
        "{}",
        w1.text
    );
    session
        .act_slice(ME, PlayerAction::MulliganTake, 0)
        .unwrap();

    let third = asked_with_note(&session);
    let w2 = narrator.wake(&third, &[], None);
    assert!(
        w2.text
            .contains("2 mulligans; 1 mulligan was free at this table"),
        "{}",
        w2.text
    );
    assert!(
        w2.text
            .contains("Keeping now puts 1 card on the bottom of your library"),
        "{}",
        w2.text
    );
    session
        .act_slice(ME, PlayerAction::MulliganKeep, 0)
        .unwrap();
    assert!(
        matches!(
            session.pending(),
            Pending::MulliganBottom { player, count: 1 } if *player == ME
        ),
        "expected MulliganBottom count 1 after 1 free + 1 paid mulligan, got {:?}",
        session.pending()
    );
}
