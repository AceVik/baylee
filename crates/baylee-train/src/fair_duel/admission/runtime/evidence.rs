//! Private, in-memory evidence from a completed host. This has no scoring
//! conversion. The model, the time budget and policy fallbacks need a
//! separate witness at inference time.
use super::super::deal::profile_for;
use super::{Duel, Opponent, Pending, PlayerAction, PlayerId};
use anyhow::{Context as _, Result, ensure};
use baylee_core::preset::{HouseRules, SeatController};
use baylee_engine::win::GameResult;
use baylee_gamehost::{
    SeatKind,
    record::{self, Checked, Line, RECORD_VERSION, Source},
};

#[cfg(test)]
mod tests;

/// Keep both the unredacted game and these measurements on the host.
/// The sampled counters are unavailable in an accepted-action replay.
pub struct HostRecord {
    facts: HostFacts,
    bytes: Vec<u8>,
}

/// Live session measurements, obtained before its record is consumed.
#[non_exhaustive]
pub struct HostFacts {
    /// Registration of the admitted private schedule.
    pub registration: [u8; 32],
    /// Position in that schedule.
    pub index: usize,
    /// Externally driven seat.
    pub network: PlayerId,
    /// House tier verified throughout the game.
    pub opponent: Opponent,
    /// Seed read from the house agent after play.
    pub house_seed: u64,
    /// Engine revision during play.
    pub revision: u16,
    /// Fair scouting sampled at the last host check.
    pub fair_scouting: bool,
    /// House lookahead sampled at the last host check.
    pub foresight: bool,
    /// Observed house corrections.
    pub corrections: usize,
    /// Observed house actions rejected by the host.
    pub refusals: u32,
    /// Ordered engine decisions, excluding the terminal line.
    pub decisions: u64,
    /// Decision budget supplied to this host.
    pub limit: u64,
    /// State before the first decision.
    pub opening_hash: u64,
    /// State after the last decision.
    pub final_hash: u64,
    /// Turn number on the host.
    pub turn: u32,
    /// Rules outcome in physical seat order.
    pub result: GameResult,
}

impl Duel {
    /// Consume the original session and require exact replay of the entire
    /// private record. Keep the resulting evidence away from both players.
    ///
    /// # Errors
    /// Rejects invalid or unfinished sessions and inconsistent records.
    pub fn finish(self) -> Result<HostRecord> {
        Ok(self.finish_with_positions()?.0)
    }

    // Collect only from the verified host stream. The ordinary host
    // discards this index, while a bound policy must match it exactly.
    pub(super) fn finish_with_positions(mut self) -> Result<(HostRecord, Vec<u64>)> {
        ensure!(!self.failed, "invalid duel");
        self.check()?;
        let session = &mut self.session;
        let Pending::GameOver(result) = *session.pending() else {
            anyhow::bail!("unfinished duel");
        };
        let Some(SeatKind::Ai(agent)) = session.seat_kind(PlayerId::new(1 - self.network.get()))
        else {
            anyhow::bail!("missing house player");
        };
        let facts = HostFacts {
            registration: self.registration,
            index: self.index,
            network: self.network,
            opponent: self.opponent,
            house_seed: agent.seed(),
            revision: session.state().rules_revision,
            fair_scouting: session.fair_scouting(),
            foresight: session.foresight_enabled(),
            corrections: agent.fallbacks(),
            refusals: session.direct_house_refusals(),
            decisions: session.decision_seq(),
            limit: self.limit,
            opening_hash: self.opening_hash,
            final_hash: session.snapshot_hash(),
            turn: session.state().turn.number,
            result,
        };
        let winners: Vec<_> = session
            .winning_seats(result)
            .iter()
            .map(|p| p.get())
            .collect();
        let bytes = session.take_record();
        let positions = facts.verify(&bytes, &winners)?;
        Ok((HostRecord { facts, bytes }, positions))
    }
}

impl HostRecord {
    /// Read the original measurements on the private host.
    #[must_use]
    pub const fn facts(&self) -> &HostFacts {
        &self.facts
    }

    /// Contains full decks and hidden information. Host archive only.
    #[must_use]
    pub fn private_record(&self) -> &[u8] {
        &self.bytes
    }
}

impl HostFacts {
    // Exact replay checks engine hashes but skips annotations and the
    // content of the end line. Verify the offline host's narrower grammar.
    fn verify(&self, bytes: &[u8], winning: &[u8]) -> Result<Vec<u64>> {
        ensure!(
            self.decisions > 0 && self.decisions <= self.limit,
            "invalid decision count"
        );
        let complete = bytes.strip_suffix(b"\n").context("partial duel record")?;
        let mut lines = complete.split(|&b| b == b'\n');
        let mut read = || -> Result<Line> {
            Ok(serde_json::from_slice(
                lines.next().context("missing duel line")?,
            )?)
        };
        let Line::Header {
            record: RECORD_VERSION,
            build,
            hash,
            preset,
            ..
        } = read()?
        else {
            anyhow::bail!("invalid duel header");
        };
        let network = usize::from(self.network.get());
        ensure!(
            build == baylee_build::short()
                && hash == format!("{:016x}", self.opening_hash)
                && preset.house_rules.rules_revision == self.revision
                && preset.house_rules == HouseRules::ranked()
                && preset.seats.len() == 2
                && network < 2
                && preset.seats[network].controller == SeatController::Open
                && preset.seats[1 - network].controller
                    == SeatController::Ai(profile_for(self.opponent)),
            "wrong duel header"
        );
        let mut positions = Vec::new();
        for expected in 0..self.decisions {
            let Line::Input {
                n,
                seat,
                by,
                action,
                ..
            } = read()?
            else {
                anyhow::bail!("expected a duel decision");
            };
            let source = if seat == self.network.get() {
                Source::Seat
            } else {
                Source::House
            };
            ensure!(
                n == expected
                    && seat < 2
                    && by == source
                    && !action.is_automation_setting()
                    && action != PlayerAction::Concede,
                "unexpected duel input"
            );
            if by == Source::Seat {
                positions.push(n);
            }
        }
        let Line::End {
            n,
            winners,
            reason,
            turn,
            ..
        } = read()?
        else {
            anyhow::bail!("missing duel end");
        };
        ensure!(
            lines.next().is_none()
                && n == self.decisions
                && winners == winning
                && turn == Some(self.turn)
                && reason == format!("{:?}", self.result.reason),
            "wrong duel end"
        );
        let replay =
            record::replay_exact(bytes).map_err(|_| anyhow::anyhow!("exact duel replay failed"))?;
        ensure!(
            replay.checked == Checked::Exact
                && replay.ended
                && replay.inputs == self.decisions
                && replay.engine.state().rules_revision == self.revision
                && replay.engine.snapshot_hash() == self.final_hash
                && matches!(replay.engine.pending(), Pending::GameOver(result) if *result == self.result),
            "duel replay differs from host"
        );
        Ok(positions)
    }
}
