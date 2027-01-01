//! A ranked seat has a match alias. Only Central can compare it with a
//! social session and check both players' blocks without naming the opponent.
use super::Bridge;
use crate::ranked::played::proof;
use central_api::ranked::{Id, SeatProof};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

#[derive(Serialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
enum Request {
    RankedWatch {
        match_id: Id,
        game: Id,
        player: SeatProof,
        viewer: Option<SeatProof>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
enum Answer {
    RankedWatch { allowed: bool },
}

impl Bridge {
    /// With no viewer, confirm just the player's seat for a presence offer.
    /// With one, also require friendship, a non-playing viewer and no block
    /// either way with either seat. No answer from Central grants anything.
    pub(crate) async fn ranked_watch(
        &self,
        match_id: Uuid,
        game: &str,
        player: &[u8],
        viewer: Option<&[u8]>,
    ) -> bool {
        let (Ok(game), Some(player)) = (Uuid::parse_str(game), proof(player)) else {
            return false;
        };
        let viewer = match viewer {
            Some(key) => match proof(key) {
                Some(id) => Some(id),
                None => return false,
            },
            None => None,
        };
        let request = Request::RankedWatch {
            match_id: match_id.into_bytes(),
            game: game.into_bytes(),
            player,
            viewer,
        };
        // Keep room for the host's own work, including settlement.
        let Ok(_visit) = self.visiting.try_acquire() else {
            return false;
        };
        let Ok(_turn) = self.in_flight.try_acquire() else {
            return false;
        };
        matches!(
            self.transport
                .post_json_once(
                    "/v1/native",
                    &request,
                    &self.credential,
                    Duration::from_secs(2),
                    256,
                )
                .await,
            Ok(Answer::RankedWatch { allowed: true })
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_ranked_watch_answer_can_confirm_a_visit() {
        for other in [
            r#"{"result":"done"}"#,
            r#"{"result":"ranked_watch"}"#,
            r#"{"result":"ranked_watch","allowed":true,"other":true}"#,
        ] {
            assert!(serde_json::from_str::<Answer>(other).is_err());
        }
    }
}
