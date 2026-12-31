//! Adventure's realm coordinator and zone workers (`docs/play/adventure.md`
//! §"On the production server") on a server whose `baylee-realm` unit is
//! installed: built with the release (or taken from its server package),
//! staged with it, and installed to `/opt/baylee-world/bin` right after the
//! gateway they connect to answers as the release, then restarted
//! (`systemctl try-restart`, so a unit an operator stopped stays stopped).
//! `install` writes each program anew, so a running one keeps its old file
//! until it restarts. Like the Tower, a world that did not switch never stops
//! the deploy: the gateway and the games go on, and the log says why.
use super::{Deploy, build, dir, quiet, say, short};

/// The unit; without it this server runs no Adventure.
const UNIT: &str = "baylee-realm";
/// What a release builds for it.
pub(super) const BINARIES: [&str; 3] = build::WORLD_BINARIES;

impl Deploy {
    /// Whether this server runs Adventure: its programs are then part of the
    /// release's.
    pub(super) fn world_here() -> bool {
        Self::installed(UNIT)
    }

    /// Switches Adventure to this release's programs once the gateway answers
    /// as it. Never stops the deploy.
    pub(super) fn switch_world(&self, rev: &str) {
        if !Self::world_here() {
            return;
        }
        match self.world_switch() {
            Ok(()) => say(&format!(
                "Adventure's realm and zone workers {} installed and restarted",
                short(rev)
            )),
            Err(why) => say(&format!(
                "Adventure was not switched to {}: {why}",
                short(rev)
            )),
        }
    }

    fn world_switch(&self) -> Result<(), String> {
        if BINARIES.iter().any(|name| !self.p.staged(name).is_file()) {
            return Err(
                "this release's world programs were not staged; the running ones stay".into(),
            );
        }
        if !quiet(&mut self.sudo(&[
            "install",
            "-d",
            "-m755",
            "-o",
            "root",
            "-g",
            "root",
            &self.p.world_bin.display().to_string(),
        ])) {
            return Err(format!("{} could not be made", self.p.world_bin.display()));
        }
        let mut install = self.sudo(&["install", "-m755", "-o", "root", "-g", "root"]);
        for name in BINARIES {
            install.arg(self.p.staged(name));
        }
        if !quiet(install.arg(dir(&self.p.world_bin))) {
            return Err("the new programs could not be installed; the running ones stay".into());
        }
        if !quiet(&mut self.sudo(&["systemctl", "try-restart", UNIT, "baylee-world@*"])) {
            return Err("the realm or a zone worker did not restart (journalctl -u baylee-realm -u 'baylee-world@*')".into());
        }
        Ok(())
    }
}
