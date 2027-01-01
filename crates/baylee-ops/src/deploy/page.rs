//! Whether Baylee's own page is still sent under its policy (`docs/central-login.md`
//! §"Baylee's own page").
//!
//! The page holds accounts, and its policy hangs on two files a person can edit:
//! Caddy's site block and the line with the gateways. A line break in that line is
//! enough, and the page comes without a policy, looking as it always did. So the
//! page is asked for as a browser asks, by the timer's first run after a deploy and
//! then once an hour, ten seconds at most. What does not hold is said in the log and
//! fails that run. No game waits for it, no deploy does and none is taken back.

use super::{Deploy, Run, Stop, read_trim, say, short};
use crate::page_site;
use std::{fs, path::Path, process::Command, time::Duration};

/// How long after one answer, a bad one too, the page is not asked for again.
const RESTS: Duration = Duration::from_hours(1);

impl Deploy {
    /// Asks for the page where it is installed, unless it was asked for less than an
    /// hour ago under this release.
    pub(super) fn page_is_sent(&self) -> Run {
        let site = self.p.caddy.join("sites/play-app.caddy");
        let Some(rev) = self.deployed_rev().filter(|_| site.is_file()) else {
            return Ok(());
        };
        let stamp = self.p.state.join("page-asked");
        let since = fs::metadata(&stamp).and_then(|kept| kept.modified());
        let lately = since.is_ok_and(|at| at.elapsed().is_ok_and(|age| age < RESTS));
        if lately && read_trim(&stamp) == rev {
            return Ok(());
        }
        // Before it is asked for: a run that is stopped meanwhile was one too.
        fs::write(&stamp, format!("{rev}\n")).map_err(|_| Stop(1))?;
        let line = self.p.caddy.join("baylee-page-gateways");
        let here = page_site::deployment(self.p.deployment.as_deref()).map_err(|why| {
            say(&format!("the page is not asked for: {why:#}"));
            Stop(1)
        })?;
        let page = here.play();
        let block = self.site_of(&rev).map(|live| page_site::block(&live, here));
        let said = block.as_ref().map_err(Clone::clone).and_then(|caddy| {
            page_site::check(caddy, page, Some(&line)).map_err(|why| format!("{why:#}"))
        });
        if let Err(why) = said {
            say(&format!("{page} IS NOT SENT AS IT SHOULD BE: {why}"));
            say(&format!(
                "  held to scripts/server/play-app.caddy of {} and to {}",
                short(&rev),
                line.display()
            ));
            if let Ok(caddy) = &block
                && fs::read_to_string(&site).is_ok_and(|installed| installed.trim() != caddy.trim())
            {
                say(&format!("  {} is another release's block", site.display()));
            }
            return Err(Stop(1));
        }
        say(&format!("{page} is sent under its policy"));
        Ok(())
    }

    /// The site block as the deployed release has it. The checkout itself may be a
    /// release further, while games are still waited for.
    fn site_of(&self, rev: &str) -> Result<String, String> {
        let file = format!("{rev}:scripts/server/play-app.caddy");
        let shown = Command::new("git")
            .arg("-C")
            .arg(&self.p.src)
            .args(["show", &file])
            .output()
            .map_err(|why| why.to_string())?;
        if !shown.status.success() {
            return Err(String::from_utf8_lossy(&shown.stderr).trim().to_owned());
        }
        String::from_utf8(shown.stdout).map_err(|why| why.to_string())
    }
}

/// `baylee-deploy page-gateways FILE < PRINTED`: what Central's printer says, put where
/// Caddy reads it, for the deploy hook that asks Central.
pub(super) fn take_gateways(file: &Path) -> Run {
    let taken = std::io::read_to_string(std::io::stdin())
        .map_err(Into::into)
        .and_then(|printed| page_site::keep(&printed, file));
    taken.map_err(|why| {
        eprintln!("{}: {why:#}", file.display());
        Stop(1)
    })
}
