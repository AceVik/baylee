//! A ranked seat has a match alias. Only Central can compare it with a
//! social session and check both players' blocks without naming the opponent.
use super::Bridge;
use crate::ranked::played::proof;
use central_api::ranked::{WatchRequest, WatchResponse};
use central_api::wire::{Request, Response};
use std::time::Duration;
use uuid::Uuid;

/// Only the answer to this very question can confirm a visit.
const fn confirms(answer: &Response) -> bool {
    matches!(
        answer,
        Response::RankedWatch(WatchResponse { allowed: true })
    )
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
        let request = Request::RankedWatch(WatchRequest {
            match_id: match_id.into_bytes(),
            game: game.into_bytes(),
            player,
            viewer,
        });
        // Keep room for the host's own work, including settlement.
        let Ok(_visit) = self.visiting.try_acquire() else {
            return false;
        };
        let Ok(_turn) = self.in_flight.try_acquire() else {
            return false;
        };
        self.transport
            .post_json_once(
                "/v1/native",
                &request,
                &self.credential,
                Duration::from_secs(2),
                256,
            )
            .await
            .is_ok_and(|answer| confirms(&answer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_ranked_watch_answer_can_confirm_a_visit() {
        let read = |body| serde_json::from_str::<Response>(body).is_ok_and(|a| confirms(&a));
        assert!(read(r#"{"result":"ranked_watch","allowed":true}"#));
        for other in [
            r#"{"result":"ranked_watch","allowed":false}"#,
            r#"{"result":"done"}"#,
            r#"{"result":"ranked_watch"}"#,
            r#"{"result":"ranked_watch","allowed":true,"other":true}"#,
        ] {
            assert!(!read(other), "{other}");
        }
    }
}
