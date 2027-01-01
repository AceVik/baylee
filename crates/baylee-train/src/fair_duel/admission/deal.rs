//! Host-only deal. The network must receive only its seat's observations.
use super::{Admitted, Format};
use anyhow::{Context as _, Result, ensure};
use baylee_cards::decks::preset_for;
use baylee_core::{
    ids::PlayerId,
    preset::{AIProfile, FormatId, HouseRules, SeatController, Sight},
};
use baylee_gamehost::{SeatKind, Session};
use baylee_train_ops::evaluation::fair_duel::Opponent;

pub(super) const fn profile_for(opponent: Opponent) -> AIProfile {
    match opponent {
        Opponent::Sharp => AIProfile::SHARP,
        Opponent::Expert => AIProfile::EXPERT,
    }
}

pub(super) fn check_players(
    session: &Session,
    network: PlayerId,
    opponent: Opponent,
    seed: u64,
) -> Result<()> {
    let house = PlayerId::new(1 - network.get());
    let Some(SeatKind::Ai(agent)) = session.seat_kind(house) else {
        anyhow::bail!("house seat unavailable");
    };
    ensure!(
        session.fair_scouting()
            && session.foresight_enabled()
            && agent.profile() == profile_for(opponent)
            && agent.seed() == seed
            && matches!(session.seat_kind(network), Some(SeatKind::Human)),
        "duel seats differ from plan"
    );
    ensure!(
        session.direct_house_refusals() == 0,
        "rejected house action"
    );
    ensure!(agent.fallbacks() == 0, "corrected house action");
    Ok(())
}

impl Admitted {
    /// Open a recorded, ranked-rules game before either seat acts. Only the
    /// controllers change across the four games of a table. Keep the session,
    /// its private record and the schedule on the host. This setup check does
    /// not certify subsequent play or establish a terminal result.
    ///
    /// # Errors
    /// Fails for an unknown table or seat, unresolved physical print rules,
    /// an invalid game, or any mismatch with the scheduled players or rules.
    pub fn deal(&self, index: usize, opponent: Opponent, network_seat: u8) -> Result<Session> {
        ensure!(network_seat < 2, "invalid network seat");
        let house = 1 - network_seat;
        let (table, [a, b]) = self.table(index).context("unknown duel table")?;
        let id = self.table_id(index).context("missing duel identifier")?;
        let (format, life) = match table.format {
            Format::Standard => (FormatId::Freeform, 20),
            Format::Highlander => (FormatId::Highlander, 20),
            Format::Commander => (FormatId::Commander, 40),
        };
        let profile = profile_for(opponent);
        ensure!(
            profile.sight == Sight::Fair && profile.foresight().is_some(),
            "unexpected house profile"
        );
        let mut preset = preset_for(table.seed, a, b);
        preset.house_rules = HouseRules::ranked();
        preset.format = format;
        for (seat, chair) in preset.seats.iter_mut().enumerate() {
            // Offline we have only the registry's verified reference facts.
            // Never play a different printing with guessed metadata.
            for entry in chair
                .deck
                .iter()
                .chain(&chair.sideboard)
                .chain(&chair.commanders)
            {
                ensure!(entry.rule_print.is_some(), "unresolved duel printing");
                baylee_cards::print_rules::validate_choices(entry.card, entry.choices)
                    .map_err(anyhow::Error::msg)?;
            }
            chair.starting_life = Some(life);
            chair.controller = if seat == usize::from(house) {
                SeatController::Ai(profile)
            } else {
                SeatController::Open
            };
        }
        ensure!(preset.validate().is_ok(), "invalid duel preset");
        let mut session = Session::new_recorded(&preset, baylee_build::short())
            .context("could not deal ranked duel")?;
        session.describe(id, vec!["0".into(), "1".into()]);
        session.set_fair_scouting(true);
        session.set_foresight(true);

        let state = session.state();
        ensure!(
            state.format == format
                && state.rules_revision == preset.house_rules.rules_revision
                && state.starting_player.get() == table.starting_seat
                && state.players.len() == 2
                && state.players.iter().all(|p| p.life == life),
            "initial duel conditions differ from plan"
        );
        check_players(
            &session,
            PlayerId::new(network_seat),
            opponent,
            table.house_seeds[usize::from(house)],
        )?;
        Ok(session)
    }
}
