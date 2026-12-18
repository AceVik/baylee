//! No inherited host, debug flags, token environment, pager or terminal.
//! The authenticated local GitHub CLI reads the seed only from its private pipe.
use super::{Hex, Result};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const SECRET: &str = "BAYLEE_MEDIA_SIGNING_KEY";
const DESTINATION: [&str; 4] = ["--repo", "AceVik/baylee", "--env", "media"];
const CHECK: &str = "Secret-Liste nicht prüfbar. Bitte gh-Anmeldung und Rechte für media prüfen.";
const EXISTS: &str = "Das GitHub-Secret existiert bereits und bleibt unverändert.";
const UPLOAD: &str =
    "GitHub hat den Upload nicht bestätigt. Sicherung aufbewahren und Status prüfen.";

pub(super) struct Github {
    pub(super) executable: &'static Path,
}

fn vacant(output: &[u8]) -> Result<()> {
    let mut lines = std::str::from_utf8(output).map_err(|_| CHECK)?.lines();
    let expected = lines
        .next()
        .ok_or(CHECK)?
        .parse::<usize>()
        .map_err(|_| CHECK)?;
    let mut count = 0;
    for name in lines {
        if name.eq_ignore_ascii_case(SECRET) {
            return Err(EXISTS);
        }
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(CHECK);
        }
        count += 1;
    }
    if count != expected {
        return Err(CHECK);
    }
    Ok(())
}

impl Github {
    pub(super) fn local() -> Result<Self> {
        ["/opt/homebrew/bin/gh", "/usr/local/bin/gh"]
            .into_iter()
            .map(Path::new)
            .find(|path| path.is_file())
            .map(|executable| Self { executable })
            .ok_or("Bitte die GitHub CLI installieren und bei github.com anmelden.")
    }

    fn command(&self, action: &str) -> Result<Command> {
        let mut cmd = Command::new(self.executable);
        cmd.env_clear()
            .env("HOME", std::env::var_os("HOME").ok_or(CHECK)?)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("GH_HOST", "github.com")
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .current_dir("/")
            .args(["secret", action])
            .args(DESTINATION)
            .stdin(Stdio::null())
            .stderr(Stdio::null());
        Ok(cmd)
    }

    pub(super) fn ensure_vacant(&self) -> Result<()> {
        let out = self
            .command("list")?
            .args([
                "--json",
                "name",
                "--template",
                "{{len .}}\n{{range .}}{{.name}}\n{{end}}",
            ])
            .output()
            .map_err(|_| CHECK)?;
        if !out.status.success() {
            return Err(CHECK);
        }
        vacant(&out.stdout)
    }

    pub(super) fn upload(&self, proof: &Hex) -> Result<()> {
        // gh secret set is an upsert. A directory lock serializes this
        // checkout. Recheck at the last moment for other operators too.
        // Do not run independent enrollment jobs concurrently.
        self.ensure_vacant()?;
        let mut child = self
            .command("set")?
            .arg(SECRET)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|_| UPLOAD)?;
        let sent = child
            .stdin
            .take()
            .is_some_and(|mut pipe| pipe.write_all(proof).is_ok());
        if !sent {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|_| UPLOAD)?;
        if sent && status.success() {
            Ok(())
        } else {
            Err(UPLOAD)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_incomplete_or_occupied_list_never_authorizes_replacement() {
        for bad in [
            b"".as_slice(),
            b"1\n",
            b"failure",
            b"0\nOTHER\n",
            b"1\n\xff",
        ] {
            assert_eq!(vacant(bad), Err(CHECK));
        }
        assert_eq!(vacant(b"0\n"), Ok(()));
        assert_eq!(vacant(b"1\nOTHER\n"), Ok(()));
        assert_eq!(vacant(b"2\nX\nbaylee_media_signing_key\n"), Err(EXISTS));
    }
}
