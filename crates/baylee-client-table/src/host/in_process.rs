//! The engine inside this program: a page and a phone start no second one. A phone runs it on a
//! worker thread, a page on the frame's own.
use super::{GamePreset, LocalHost, PlayerId};
use baylee_core::preset::LoopPolicy;
use baylee_engine::engine::{DetectLoops, LoopDetection, NoLoopDetection};

/// Installs the statically typed engine requested by a new table.
#[must_use]
pub fn install(
    preset: &GamePreset,
    seat: PlayerId,
    names: &[&str],
) -> Option<crate::InstalledHost> {
    match preset.house_rules.loop_policy {
        LoopPolicy::Off => {
            LocalHost::<NoLoopDetection>::with_detection(preset, seat, names).map(installed)
        }
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            LocalHost::new(preset, seat, names).map(installed)
        }
    }
}

/// Selects the recorded variant, rebuilds the game and checks the restart
/// hash before publishing any game state.
///
/// # Errors
/// A malformed record, unsupported variant or state that differs from the restart.
pub fn install_resumed(
    record: Vec<u8>,
    name: &str,
    seat: PlayerId,
    names: &[String],
    hash: &str,
) -> Result<crate::InstalledHost, String> {
    let first = record
        .split(|byte| *byte == b'\n')
        .next()
        .ok_or("the record has no header")?;
    let baylee_record::Line::Header { preset, .. } =
        serde_json::from_slice(first).map_err(|_| "the record header is invalid")?
    else {
        return Err("the record has no header".into());
    };
    match preset.house_rules.loop_policy {
        LoopPolicy::Off => resume::<NoLoopDetection>(record, name, seat, names, hash),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            resume::<DetectLoops>(record, name, seat, names, hash)
        }
    }
}

fn resume<D: LoopDetection>(
    record: Vec<u8>,
    name: &str,
    seat: PlayerId,
    names: &[String],
    hash: &str,
) -> Result<crate::InstalledHost, String> {
    let host = LocalHost::<D>::resume_with_detection(record, name, seat, names)?;
    if host.hash() != hash {
        return Err("the rebuilt game differs from the restart".into());
    }
    Ok(installed(host))
}

/// Puts the engine behind the renderer's non-blocking seam. On the worker
/// the house searches as at a hosted table.
fn installed<D: LoopDetection>(host: LocalHost<D>) -> crate::InstalledHost {
    // PLATFORM-TODO(browser): a page has no worker for it yet, and on the frame's own thread a
    // searched answer would hold the page for up to a second. The house plays without it there.
    #[cfg(not(target_arch = "wasm32"))]
    let host = {
        let mut host = host;
        host.game.enable_search();
        super::background::BackgroundHost::new(host)
    };
    crate::InstalledHost(Box::new(host))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{DuelHost, HostMessage};
    use baylee_core::preset::SeatController;
    use baylee_engine::choice::PlayerAction;
    use std::time::{Duration, Instant};

    fn settled(host: &mut dyn DuelHost) -> Vec<HostMessage> {
        let until = Instant::now() + Duration::from_secs(10);
        let mut messages = Vec::new();
        loop {
            messages.extend(host.poll());
            if !host.busy() {
                return messages;
            }
            assert!(
                Instant::now() < until,
                "local variant worker did not settle"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn installed_variants_play_and_resume_with_the_frozen_policy_and_hash() {
        for policy in [
            LoopPolicy::Off,
            LoopPolicy::RunOnceThenBreak,
            LoopPolicy::CompRulesDraw,
        ] {
            let mut preset = crate::host::tests::duel_preset();
            preset.house_rules.loop_policy = policy;
            // No unrelated house search: exercise the renderer's actual worker boundary.
            preset.seats[1].controller = SeatController::Open;
            let seat = PlayerId::new(0);
            let mut host = install(&preset, seat, &["You", "Guest"]).unwrap();
            assert!(
                settled(&mut *host.0)
                    .iter()
                    .any(|m| matches!(m, HostMessage::Choice(_, _)))
            );
            host.0.submit(PlayerAction::MulliganKeep);
            settled(&mut *host.0);
            let point = host.0.resume_point().unwrap();
            let record = host.0.local_record().unwrap().to_vec();
            drop(host);
            assert!(
                install_resumed(
                    record.clone(),
                    &point.record,
                    seat,
                    &point.names,
                    "wrong hash",
                )
                .is_err()
            );
            let mut resumed =
                install_resumed(record, &point.record, seat, &point.names, &point.hash).unwrap();
            settled(&mut *resumed.0);
            assert_eq!(resumed.0.resume_point().unwrap().hash, point.hash);
            resumed.0.submit(PlayerAction::Concede);
            let end = settled(&mut *resumed.0);
            assert!(!end.iter().any(|m| matches!(m, HostMessage::Failed(_))));
            assert!(end.iter().any(|m| matches!(m, HostMessage::Choice(p, _)
                if matches!(**p, baylee_engine::choice::Pending::GameOver(_)))));
        }
    }
}
