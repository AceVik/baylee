//! A read-only fill sample for the isolated Play fixture. A driven client
//! runs no fill workers. The usual header, hover delay and panel still run.

use baylee_client_core::cachefill::{Progress, Round, Status};
use std::time::Duration;

pub(in crate::lobby) fn running() -> Progress {
    Progress {
        status: Status::Running,
        round: Some(Round::Thumbnails),
        rounds: 2,
        cards_done: 4_210,
        cards_total: 10_754,
        pictures_done: 5_433,
        pictures_total: 21_729,
        bytes: 412_000_000,
        cached: Some(1_130_000_000),
        budget: 2_000_000_000,
        elapsed: Duration::from_mins(72),
        speed: Some(1_240_000),
        left: Some(Duration::from_secs(2_410)),
        in_flight: 2,
        downloaded: 1_234,
        free: Some(26_000_000_000),
        ..Progress::default()
    }
}

#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
#[derive(bevy::prelude::Resource)]
pub(crate) struct Preview(Progress);

#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
impl Preview {
    /// The synthetic login must already have been granted by the isolated
    /// ranked fixture. Never put a sample on a player's actual session.
    pub(crate) fn set(
        commands: &mut bevy::prelude::Commands,
        state: &crate::lobby::LobbyState,
        stage: &str,
    ) -> bool {
        if !crate::lobby::ranked::visual_fixture::fixture_session(state) {
            return false;
        }
        let progress = match stage {
            "downloading" => running(),
            "budget" => Progress {
                status: Status::Stopped(super::Stop::Budget),
                round: Some(Round::Large),
                cards_done: 5_151,
                pictures_done: 16_080,
                downloaded: 11_881,
                in_flight: 0,
                bytes: 1_282_013_244,
                cached: Some(2_000_013_244),
                elapsed: Duration::from_mins(95),
                speed: None,
                left: None,
                ..running()
            },
            "off" => {
                commands.remove_resource::<Self>();
                return true;
            }
            _ => return false,
        };
        commands.insert_resource(Self(progress));
        true
    }

    pub(super) fn read(&self, board: &mut super::FillBoard, second: u64) -> Progress {
        // The screenshot can be taken as soon as the player hovers. Let
        // subsequent seconds advance through the ordinary history sampler.
        if board.progress != self.0 {
            board.speeds = [
                710, 840, 890, 720, 980, 950, 820, 600, 0, 0, 610, 870, 990, 1_120, 1_140, 1_020,
                1_090, 940, 1_140, 1_290, 1_240, 1_330, 1_220, 1_240,
            ]
            .map(|kb| kb * 1_000);
            board.sample_second = Some(second);
        }
        self.0
    }
}
