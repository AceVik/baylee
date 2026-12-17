//! Hold a synthetic offline duel open for a real MCP host's smoke run.
use super::{dialog, open_offline_duel};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use std::{fs::OpenOptions, io::Write as _, path::PathBuf, time::Duration};

#[test]
#[ignore = "opens an owned desktop for an external MCP host"]
fn offline_room_for_an_external_host() {
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into()),
        |client| {
            let directory = std::env::var_os("BAYLEE_MCP_HOST_SMOKE_DIR")
                .map(PathBuf::from)
                .context("a new directory for the external host smoke")?;
            let ready = directory.join("ready");
            let finished = directory.join("finished");
            ensure!(
                !ready.exists() && !finished.exists(),
                "external host markers already exist"
            );
            open_offline_duel(client)?;
            let invitation = dialog::invite(client, 1, &[])?;
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(directory.join("pairing-id"))?
                .write_all(invitation.0.as_bytes())?;

            let limit = Duration::from_secs(90);
            dialog::approve(client, 1, limit)?;
            client.wait_for("the host reports an acknowledged seat", limit, |s| {
                ready.is_file() && s.control("Room(StartRoom(0))").is_some()
            })?;
            client.click(press("Room(StartRoom(0))"))?;
            client.wait_for("the external host finishes its smoke run", limit, |s| {
                s.in_duel() && finished.is_file()
            })?;
            Ok(())
        },
    );
}
