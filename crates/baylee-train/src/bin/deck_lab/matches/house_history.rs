//! Test-only comparison of the accepted inputs of a local House duel.
//! `Session::new_recorded` records both chairs, including accepted fallback
//! actions. A refused proposal is not an input. Never export record bytes,
//! parse errors or the resulting fingerprint to a policy or report.
use super::{AIProfile, CAP, Game, Outcome, Result, SeatController, ensure};
use baylee_gamehost::record::{Line, RECORD_VERSION, Source};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

#[derive(PartialEq, Eq)]
pub(super) struct History {
    tested: u8,
    digest: [u8; 32],
}

impl Game {
    // Take the record only once, after the final result and both counters
    // have been read from the same session. Never consume a neural trace.
    pub(super) fn finish_history(
        mut self,
        seat: u8,
        requested: bool,
        take: impl FnOnce() -> Vec<u8>,
    ) -> Result<Self> {
        ensure!(self.history.is_none(), "repeated house history");
        if requested {
            self.history = Some(History::read(
                seat,
                self.turn,
                self.decisions,
                &self.outcome,
                take(),
            )?);
        }
        Ok(self)
    }

    pub(super) fn house_history(&self, seat: u8) -> Result<&History> {
        self.history
            .as_ref()
            .filter(|history| history.tested == seat)
            .ok_or_else(|| anyhow::anyhow!("missing house history for seat"))
    }
}

impl History {
    pub(super) fn read(
        tested: u8,
        turn: u32,
        decisions: u64,
        outcome: &Outcome,
        bytes: Vec<u8>,
    ) -> Result<Self> {
        let bytes = Zeroizing::new(bytes);
        ensure!(tested < 2 && (1..=CAP).contains(&decisions));
        let record = bytes
            .strip_suffix(b"\n")
            .ok_or_else(|| anyhow::anyhow!("incomplete house record"))?;
        let mut lines = record.split(|&b| b == b'\n').map(|raw| {
            serde_json::from_slice::<Line>(raw)
                .map_err(|_| anyhow::anyhow!("unreadable house record"))
        });
        let Some(Line::Header {
            record: RECORD_VERSION,
            preset,
            ..
        }) = lines.next().transpose()?
        else {
            anyhow::bail!("missing house header")
        };
        ensure!(preset.seats.len() == 2);
        ensure!(
            preset
                .seats
                .iter()
                .all(|s| s.controller == SeatController::Ai(AIProfile::EXPERT))
        );
        let mut inputs = 0;
        let mut moved = 0;
        loop {
            match lines.next().transpose()? {
                Some(Line::Input {
                    n,
                    seat,
                    by: Source::House,
                    action,
                    ..
                }) => {
                    ensure!(
                        n == inputs && seat < 2 && inputs < CAP,
                        "invalid house input"
                    );
                    inputs += 1;
                    // pump_at_most records settings but leaves decision_seq unchanged.
                    moved += u64::from(!action.is_automation_setting());
                }
                Some(Line::End {
                    n,
                    winners,
                    turn: Some(last),
                    ..
                }) => {
                    ensure!(n == inputs && moved == decisions && last == turn);
                    ensure!(lines.next().is_none(), "trailing house record");
                    ensure!(
                        match outcome {
                            Outcome::Win => winners == [tested],
                            Outcome::Draw => winners.is_empty(),
                            Outcome::Loss => winners == [1 - tested],
                            Outcome::AnswerCap | Outcome::Error(_) => false,
                        },
                        "inconsistent house result"
                    );
                    break;
                }
                _ => anyhow::bail!("missing or unexpected house record line"),
            }
        }
        // Include the ordered preset, exact actions, per-input engine hashes
        // and terminal line. Local sessions receive no wall clock updates.
        Ok(Self {
            tested,
            digest: Sha256::digest(bytes.as_slice()).into(),
        })
    }

    pub(super) fn check(&self, other: &Self) -> Result<()> {
        ensure!(self == other, "different house decision history");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::decks::{LoadedDeck, preset_for};
    use baylee_core::ids::ObjectId;
    use baylee_engine::choice::{PlayerAction, PriorityHold};

    // Build record lines only. No session, game or replay.
    fn example() -> Vec<Line> {
        let deck = LoadedDeck {
            name: String::new(),
            main: vec![],
            commanders: vec![],
            sideboard: vec![],
        };
        let mut preset = preset_for(517, &deck, &deck);
        for seat in &mut preset.seats {
            seat.controller = SeatController::Ai(AIProfile::EXPERT);
        }
        let input = |n, seat, action| Line::Input {
            n,
            seat,
            action,
            by: Source::House,
            at: 0,
            hash: "0000000000000000".into(),
            seen: None,
            sealed: Some(0),
        };
        vec![
            Line::Header {
                record: RECORD_VERSION,
                build: "fixture".into(),
                preset: Box::new(preset),
                hash: "0000000000000000".into(),
                seen: None,
                execution: None,
            },
            input(0, 0, PlayerAction::MulliganKeep),
            input(1, 1, PlayerAction::PassPriority),
            input(
                2,
                0,
                PlayerAction::ChooseObjects {
                    objects: vec![ObjectId::new(72, 0)],
                },
            ),
            Line::End {
                n: 3,
                at: 0,
                winners: vec![],
                reason: "draw".into(),
                turn: Some(9),
            },
        ]
    }

    fn bytes(rows: &[Line]) -> Vec<u8> {
        let mut out = vec![];
        for row in rows {
            serde_json::to_writer(&mut out, row).unwrap();
            out.push(b'\n');
        }
        out
    }

    fn game() -> Game {
        Game {
            outcome: Outcome::Draw,
            turn: 9,
            decisions: 3,
            history: None,
            changed_names: vec![],
            plan_probe: None,
        }
    }

    #[test]
    fn paired_basic_lands_preserve_each_house_history() -> Result<()> {
        use super::super::{Format, Pairing, Pilot, Totals};
        use baylee_cards::decks::DeckCard;
        use baylee_core::generated::index::{FOREST, ISLAND};

        // A short library ends by drawing out. No catalog or deck files.
        let lands = |land| LoadedDeck {
            name: String::new(),
            main: vec![DeckCard::plain(land); 11],
            commanders: vec![],
            sideboard: vec![],
        };
        let (deck, opponent) = (lands(FOREST), lands(ISLAND));
        let play = |record_house| -> Result<([Game; 2], Option<f64>)> {
            let mut pilot = Pilot::House;
            let mut pairing = Pairing {
                pilot: &mut pilot,
                opponent: &opponent,
                table: 83,
                seed: 9127,
                format: Format::Standard,
                record_house,
                #[cfg(feature = "onnx")]
                export: None,
            };
            let mut totals = Totals::default();
            let result = pairing.both(&deck, &mut totals, &[], None)?;
            ensure!(totals.caps == 0 && totals.errors == 0 && result.1.is_some());
            Ok(result)
        };
        let (plain, score) = play(false)?;
        let (first, a) = play(true)?;
        let (second, b) = play(true)?;
        assert!(score == a && score == b);
        for (i, expected) in plain.iter().enumerate() {
            let seat = u8::try_from(i)?;
            assert!(expected.history.is_none());
            for actual in [&first[i], &second[i]] {
                ensure!(
                    std::mem::discriminant(&actual.outcome)
                        == std::mem::discriminant(&expected.outcome),
                    "recording changed the outcome"
                );
                assert!(actual.turn == expected.turn && actual.decisions == expected.decisions);
                ensure!(
                    Totals::default().score(actual) == Totals::default().score(expected),
                    "recording changed the score"
                );
                assert!(actual.house_history(1 - seat).is_err());
            }
            let history = first[i].house_history(seat)?;
            history.check(second[i].house_history(seat)?)?;
            assert!(
                history
                    .check(second[1 - i].house_history(1 - seat)?)
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn recording_is_opt_in_private_and_bound_to_each_seat() -> Result<()> {
        let defaults = super::super::Observations::new(&[], None);
        let normal =
            game().finish_history(0, defaults.record_house, || panic!("unexpected take"))?;
        assert!(normal.house_history(0).is_err());
        let expected = serde_json::to_vec(&normal)?;
        let rows = example();
        for seat in [0, 1] {
            let recorded = game().finish_history(seat, true, || bytes(&rows))?;
            recorded.house_history(seat)?.check(&History::read(
                seat,
                9,
                3,
                &Outcome::Draw,
                bytes(&rows),
            )?)?;
            assert!(recorded.house_history(1 - seat).is_err());
            assert!(serde_json::to_vec(&recorded)? == expected);
            assert!(
                recorded
                    .finish_history(seat, true, || panic!("second take"))
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn requested_history_cannot_silently_disappear_or_mismatch_the_game() {
        let rows = example();
        assert!(game().finish_history(0, true, Vec::new).is_err());
        assert!(
            game()
                .finish_history(0, true, || bytes(&rows[..4]))
                .is_err()
        );
        for fault in 0..5 {
            let mut bad = game();
            match fault {
                0 => bad.turn += 1,
                1 => bad.decisions -= 1,
                2 => bad.outcome = Outcome::Win,
                3 => bad.outcome = Outcome::AnswerCap,
                _ => bad.outcome = Outcome::Error("private".into()),
            }
            assert!(bad.finish_history(0, true, || bytes(&rows)).is_err());
        }
    }

    #[test]
    fn equal_results_and_counts_cannot_hide_a_changed_trajectory() -> Result<()> {
        let read = |rows: &[Line], seat| History::read(seat, 9, 3, &Outcome::Draw, bytes(rows));
        let rows = example();
        let original = read(&rows, 0)?;
        original.check(&read(&rows, 0)?)?;
        assert!(original.check(&read(&rows, 1)?).is_err());
        for change in 0..5 {
            let mut other = rows.clone();
            let [
                _,
                Line::Input { action: a, .. },
                Line::Input {
                    action: b, seat, ..
                },
                Line::Input { action, hash, .. },
                Line::End { n, .. },
            ] = other.as_mut_slice()
            else {
                unreachable!()
            };
            match change {
                0 => std::mem::swap(a, b),
                1 => *seat ^= 1,
                2 => {
                    *action = PlayerAction::ChooseObjects {
                        objects: vec![ObjectId::new(73, 0)],
                    }
                }
                3 => *hash = "0000000000000001".into(),
                _ => {
                    *n += 1;
                    let mut extra = rows[3].clone();
                    if let Line::Input { n, action, .. } = &mut extra {
                        *n = 3;
                        *action = PlayerAction::SetPriorityHold(PriorityHold::Always);
                    }
                    other.insert(4, extra);
                }
            }
            assert!(original.check(&read(&other, 0)?).is_err());
        }
        Ok(())
    }

    #[test]
    fn terminal_winner_is_relative_to_the_tested_seat() -> Result<()> {
        let mut rows = example();
        if let Some(Line::End { winners, .. }) = rows.last_mut() {
            winners.push(1);
        }
        History::read(1, 9, 3, &Outcome::Win, bytes(&rows))?;
        History::read(0, 9, 3, &Outcome::Loss, bytes(&rows))?;
        assert!(History::read(0, 9, 3, &Outcome::Win, bytes(&rows)).is_err());
        assert!(History::read(1, 8, 3, &Outcome::Win, bytes(&rows)).is_err());
        assert!(History::read(2, 9, 3, &Outcome::Loss, bytes(&rows)).is_err());
        Ok(())
    }

    #[test]
    fn incomplete_foreign_or_dirty_records_fail_without_exposing_contents() {
        let rows = example();
        let read = |raw| History::read(0, 9, 3, &Outcome::Draw, raw);
        assert!(read(bytes(&rows[..4])).is_err());
        assert!(read(bytes(&rows[1..])).is_err());
        assert!(read([bytes(&rows), bytes(&rows)].concat()).is_err());
        let mut reversed = rows.clone();
        reversed.swap(1, 2);
        assert!(read(bytes(&reversed)).is_err());
        let mut foreign = rows.clone();
        if let Line::Input { by, .. } = &mut foreign[1] {
            *by = Source::Seat;
        }
        assert!(read(bytes(&foreign)).is_err());
        for outcome in [
            Outcome::Win,
            Outcome::AnswerCap,
            Outcome::Error("private".into()),
        ] {
            assert!(History::read(0, 9, 3, &outcome, bytes(&rows)).is_err());
        }
        assert!(History::read(0, 9, 4, &Outcome::Draw, bytes(&rows)).is_err());
        let error = read(b"{\"kind\":\"private\"}\n".to_vec()).err().unwrap();
        assert_eq!(error.to_string(), "unreadable house record");
    }
}
