//! A team game is one game, however many of its seats eval4 writes a row for:
//! the rows of the net's team share a game key and, at temperature 0, replay
//! one game (`baylee_train_ops::evaluation::games`). Engine-backed through
//! the evaluator's own `play_one_table`, with the lookahead tests' stand-in
//! for the net: NOT evidence about playing strength.
use crate::lookahead::tests::{Fixture, flat};
use crate::{is_net_seat, play_one_table};
use baylee_core::preset::AIProfile;
use baylee_train::housedeck::HouseDeck;
use baylee_train_ops::evaluation::games::{game_key, side};

/// The 2v2 table 0 dealt as eval4's loop deals it with `focal` as its focal
/// seat (deal `focal`): the stand-in on the focal seat's team, the house on
/// the other. Its result for the net's side, and the row's game key.
fn deal(focal: usize) -> (f32, String) {
    let deck = HouseDeck::named("victory").unwrap();
    let teams_u8 = [1, 2, 1, 2];
    let teams = teams_u8.map(Some);
    let profiles: Vec<AIProfile> = (0..4)
        .map(|seat| {
            if is_net_seat(seat, focal, &teams) {
                AIProfile::STEADY
            } else {
                AIProfile::SHARP
            }
        })
        .collect();
    let mut player = Fixture::new(false, flat);
    let outcome = play_one_table(
        "team-game-test",
        focal as u64,
        focal,
        12,
        34,
        &[&deck; 4],
        &profiles,
        &teams_u8,
        &teams,
        Some(&mut player),
        true,
        false,
        // eval4 gives a table 5000 decisions per two seats.
        10_000,
        false,
        None,
        None,
        None,
        crate::DecisionLogs::default(),
        None,
    )
    .unwrap();
    assert!(
        !outcome.1,
        "focal {focal}: the deal ends before the answer cap ({} answers)",
        outcome.4
    );
    (outcome.0, game_key(0, &side(focal, &teams)))
}

#[test]
fn the_seats_of_one_team_write_one_game() {
    let (first, second, other) = (deal(0), deal(2), deal(1));
    assert_eq!(first.1, "0/team1");
    assert_eq!(second.1, first.1, "seats 0 and 2 are one game's rows");
    assert_eq!(second.0.to_bits(), first.0.to_bits(), "and replay it");
    assert_eq!(other.1, "0/team2", "seat 1 is the other side's game");
}

#[test]
fn a_strict_refusal_ends_only_the_deal_before_any_substitute_action() {
    let deck = HouseDeck::named("victory").unwrap();
    let mut player = Fixture::new(false, flat);
    let outcome = play_one_table(
        "strict-abort-test",
        0,
        0,
        12,
        34,
        &[&deck; 2],
        &[AIProfile::STEADY; 2],
        &[],
        &[None, None],
        Some(&mut player),
        true,
        false,
        100,
        true,
        None,
        None,
        None,
        crate::DecisionLogs {
            ranked_format: Some(baylee_core::preset::FormatId::Freeform),
            strict_raw: true,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    // This stand-in implements only the ordinary policy, so the first strict
    // question must stop the run's first deal before a regular answer is used.
    assert_eq!(outcome.8["kind"], "strict_abort");
    assert_eq!(outcome.8["reason"], "policy_cannot_answer");
    assert!(!outcome.1);
    assert_eq!(outcome.2, 0);
    assert_eq!(outcome.3, 0);
    assert!(outcome.9.is_empty());
}

/// The stand-in, with a strict seat that falls back as `NetPlayer4` does:
/// refused with the fallback's kind as the cause, its diagnostic kept.
struct FallsBack {
    inner: Fixture,
    fallback: baylee_train::netplay4::FallbackDiagnostic4,
}

impl crate::EvaluationPlayer for FallsBack {
    fn reseed(&mut self, seed: u64) {
        crate::EvaluationPlayer::reseed(&mut self.inner, seed);
    }
    fn init_game(&mut self, preset: &baylee_core::preset::GamePreset) {
        crate::EvaluationPlayer::init_game(&mut self.inner, preset);
    }
    fn uses_context(&self) -> bool {
        crate::EvaluationPlayer::uses_context(&self.inner)
    }
    fn observe(&mut self, view: &baylee_view::PlayerView) -> anyhow::Result<()> {
        crate::EvaluationPlayer::observe(&mut self.inner, view)
    }
    fn answer(
        &mut self,
        view: &baylee_view::PlayerView,
        pending: &crate::Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<Option<baylee_train::netplay4::Answer4>> {
        crate::EvaluationPlayer::answer(&mut self.inner, view, pending, teams)
    }
    fn answer_strict_raw(
        &mut self,
        _: &baylee_view::PlayerView,
        _: &crate::Pending,
        _: &[Option<u8>],
    ) -> anyhow::Result<baylee_train::netplay4::Answer4> {
        Err(
            anyhow::anyhow!("InferenceOrDecode at DeclareAttackers: why")
                .context("strict raw policy fell back"),
        )
    }
    fn coverage(&self) -> &crate::CoverageMatrix4 {
        crate::EvaluationPlayer::coverage(&self.inner)
    }
    fn fallback_diagnostic(&self) -> Option<&baylee_train::netplay4::FallbackDiagnostic4> {
        Some(&self.fallback)
    }
}

/// A strict abort names what the seat's runtime fell back on (#542): the
/// row keeps the counted message, adds its cause, and carries the
/// diagnostic as the seat gave it.
#[test]
fn a_strict_abort_row_names_the_fallback_and_its_cause() {
    let deck = HouseDeck::named("victory").unwrap();
    let fallback = serde_json::json!({
        "reason": "inference_or_decode",
        "pending_kind": "DeclareAttackers",
        "detail": "why",
    });
    let mut player = FallsBack {
        inner: Fixture::new(false, flat),
        fallback: serde_json::from_value(fallback).unwrap(),
    };
    let logs = crate::DecisionLogs {
        ranked_format: Some(baylee_core::preset::FormatId::Freeform),
        strict_raw: true,
        ..Default::default()
    };
    let outcome = play_one_table(
        "strict-fallback-test",
        0,
        0,
        12,
        34,
        &[&deck; 2],
        &[AIProfile::STEADY; 2],
        &[],
        &[None, None],
        Some(&mut player),
        true,
        false,
        100,
        true,
        None,
        None,
        None,
        logs,
        None,
    )
    .unwrap();
    let diagnostic = &outcome.8["diagnostic"];
    assert_eq!(outcome.8["reason"], "policy_cannot_answer");
    assert_eq!(diagnostic["error"], "strict raw policy fell back");
    assert_eq!(
        diagnostic["cause"],
        "InferenceOrDecode at DeclareAttackers: why"
    );
    assert_eq!(diagnostic["fallback"]["reason"], "inference_or_decode");
    assert_eq!(diagnostic["fallback"]["pending_kind"], "DeclareAttackers");
    assert_eq!(diagnostic["fallback"]["detail"], "why");
}
