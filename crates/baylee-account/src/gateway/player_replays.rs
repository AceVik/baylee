//! A visitor cannot request another perspective or name a seat.
use super::{Error, GatewayHttp};
use crate::player_replays::{PlayerReplays, ReplayKind};
use std::io::Read as _;
use uuid::Uuid;

const MAX_TAPE: u64 = 32 * 1024 * 1024;

impl GatewayHttp {
    fn player_history(&self, handle: &str) -> Result<String, Error> {
        let (name, tag) = crate::profile::parse_handle(handle)?;
        Ok(format!(
            "{}/players/{name}%23{tag:04x}/replays",
            self.origin
        ))
    }

    /// Read a player's visible games. A gateway without this route, or a
    /// book with no visible games, answers `None`.
    ///
    /// # Errors
    /// An invalid handle, failed request or malformed page.
    pub fn player_replays(
        &self,
        bearer: &str,
        handle: &str,
        after: Option<Uuid>,
        limit: u8,
    ) -> Result<Option<PlayerReplays>, Error> {
        let limit = limit.clamp(1, 25);
        let cursor = after.map_or_default(|id| format!("&after={id}"));
        let path = format!("{}?limit={limit}{cursor}", self.player_history(handle)?);
        let response = self
            .agent
            .get(path)
            .header("Authorization", &format!("Bearer {bearer}"))
            .call()
            .map_err(|_| Error::Unavailable)?;
        if response.status().as_u16() == 404 {
            return Ok(None);
        }
        let page: PlayerReplays = crate::http::decode_response(response)?;
        if page.games.len() > usize::from(limit)
            // The last game read, which need not be one of those shown. It has
            // to lead on: a reader who follows it must come to an end.
            || page
                .next
                .as_deref()
                .is_some_and(|id| Uuid::parse_str(id).map_or(true, |id| Some(id) == after))
            || page.games.iter().any(|g| {
                Uuid::parse_str(&g.game).is_err()
                    || crate::profile::parse_iso_date(&g.day).is_err()
                    || !(2..=8).contains(&g.seats.len())
                    || usize::from(g.seat) >= g.seats.len()
                    || g.seats
                        .iter()
                        .filter_map(|s| s.name.as_deref())
                        .any(|name| crate::profile::parse_handle(name).is_err())
                    || (g.kind == ReplayKind::Ranked) != g.elo_change.is_some()
            })
        {
            return Err(Error::Rejected);
        }
        Ok(Some(page))
    }

    /// Download the spectator tape as bounded gzip JSON Lines. A 404
    /// means this recording is not offered here.
    ///
    /// # Errors
    /// An invalid handle, failed request or invalid response framing.
    pub fn player_replay_tape(
        &self,
        bearer: &str,
        handle: &str,
        game: Uuid,
    ) -> Result<Option<Vec<u8>>, Error> {
        let path = format!("{}/{game}/tape", self.player_history(handle)?);
        let mut response = crate::http::agent_for(
            self.origin.starts_with("https://"),
            std::time::Duration::from_secs(75),
        )
        .post(path)
        .header("Authorization", &format!("Bearer {bearer}"))
        .send_empty()
        .map_err(|_| Error::Unavailable)?;
        let status = response.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if let Some(error) = crate::http::status_error(status) {
            return Err(error);
        }
        if response
            .headers()
            .get("content-type")
            .is_none_or(|v| v != "application/gzip")
        {
            return Err(Error::Rejected);
        }
        let mut tape = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(MAX_TAPE + 1)
            .read_to_end(&mut tape)
            .map_err(|_| Error::Unavailable)?;
        if u64::try_from(tape.len()).unwrap_or(u64::MAX) > MAX_TAPE
            || !tape.starts_with(&[0x1f, 0x8b, 8])
        {
            return Err(Error::Rejected);
        }
        Ok(Some(tape))
    }
}
