//! One program on another machine, over this computer's ssh: words in,
//! output and status back.
use anyhow::{Context, Result, bail};
use std::{
    io::{BufRead as _, BufReader, Write as _},
    process::{Command, ExitStatus, Stdio},
};

/// ssh never asks: a push that runs beside other work would wait unseen.
const SSH: [&str; 7] = [
    "ssh",
    "-o",
    "BatchMode=yes",
    "-o",
    "ConnectTimeout=10",
    "-o",
    "ServerAliveInterval=15",
];

/// A machine and what it is here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    /// `builder` or `machine`, which is what messages call it.
    role: &'static str,
    at: String,
    /// The ssh command before the host's name.
    ssh: Vec<String>,
}

impl Host {
    /// `user@host`, or `None`: nothing ssh would read as an option or a
    /// shell as more than a word.
    pub fn new(role: &'static str, at: &str) -> Option<Self> {
        let (user, host) = at.split_once('@')?;
        let word = |text: &str, more: &[u8]| {
            text.bytes()
                .next()
                .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
                && text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || more.contains(&b))
        };
        (word(user, b"._-") && word(host, b".:-")).then(|| Self {
            role,
            at: at.to_owned(),
            ssh: SSH.map(str::to_owned).to_vec(),
        })
    }

    /// A machine that is this one, for the tests: what ssh would hand the
    /// login shell there is run by one here.
    #[cfg(all(test, unix))]
    pub fn here(role: &'static str) -> Self {
        let run = "for last; do :; done; exec sh -c \"$last\"";
        Self {
            role,
            at: "here".into(),
            ssh: ["sh", "-c", run, "ssh"].map(str::to_owned).to_vec(),
        }
    }

    /// The ssh command that runs `words` there.
    pub fn command<S: AsRef<str>>(&self, words: &[S]) -> Command {
        let mut command = Command::new(&self.ssh[0]);
        command
            .args(&self.ssh[1..])
            .arg(&self.at)
            .arg(quoted(words));
        command
    }

    /// What `words` printed there, trimmed, or `None` when they failed; an
    /// error only when the machine could not be asked.
    pub fn ask<S: AsRef<str>>(&self, words: &[S]) -> Result<Option<String>> {
        let out = self
            .command(words)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .context("running ssh")?;
        if Self::unreachable(out.status) {
            bail!("ssh does not reach the {} ({})", self.role, self.at);
        }
        Ok(out
            .status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned()))
    }

    /// The same where failing is an error, which then says what was meant.
    pub fn must<S: AsRef<str>>(&self, what: &str, words: &[S]) -> Result<String> {
        let out = self
            .command(words)
            .stdin(Stdio::null())
            .output()
            .context("running ssh")?;
        if !out.status.success() {
            bail!(
                "{what} failed on the {}: {}",
                self.role,
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    /// Runs `words` there with `input` as their standard input.
    pub fn feed<S: AsRef<str>>(&self, what: &str, words: &[S], input: &str) -> Result<()> {
        let mut child = self
            .command(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .context("running ssh")?;
        let written = child
            .stdin
            .take()
            .map_or(Ok(()), |mut stdin| stdin.write_all(input.as_bytes()));
        if !child.wait()?.success() || written.is_err() {
            bail!("{what} failed on the {}", self.role);
        }
        Ok(())
    }

    /// Runs `words` there and shows what they print as it comes; each line
    /// of their standard output also goes to `line`.
    pub fn show<S: AsRef<str>>(
        &self,
        words: &[S],
        mut line: impl FnMut(&str),
    ) -> Result<Option<i32>> {
        let mut child = self
            .command(words)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .context("running ssh")?;
        if let Some(out) = child.stdout.take() {
            for read in BufReader::new(out).lines() {
                let read = read?;
                println!("{read}");
                line(&read);
            }
        }
        let status = child.wait()?;
        if Self::unreachable(status) {
            bail!("the ssh connection to the {} broke", self.role);
        }
        Ok(status.code())
    }

    /// 255 is ssh's own word, of every program run here none's.
    fn unreachable(status: ExitStatus) -> bool {
        status.code() == Some(255)
    }
}

/// `from`'s output as `to`'s input, until both are done.
pub fn pipe(what: &str, mut from: Command, mut to: Command) -> Result<()> {
    let mut from = from
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .with_context(|| format!("{what}: the sending half"))?;
    let bytes = from.stdout.take().context("no output to send")?;
    let received = to
        .stdin(bytes)
        .stdout(Stdio::null())
        .status()
        .with_context(|| format!("{what}: the receiving half"));
    // `to` held the only other end: gone, `from` ends too.
    let sent = from.wait()?;
    if !received?.success() || !sent.success() {
        bail!("{what} failed");
    }
    Ok(())
}

/// The words as the login shell there reads them back: each in single
/// quotes, so none of it is anything but text.
fn quoted<S: AsRef<str>>(words: &[S]) -> String {
    words
        .iter()
        .map(|word| format!("'{}'", word.as_ref().replace('\'', r"'\''")))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_is_a_user_and_a_name_and_never_an_option() {
        for good in ["a@b", "deploy_1@host-2.example", "a.b@2001:db8::1", "_x@h"] {
            assert!(Host::new("machine", good).is_some(), "{good}");
        }
        for bad in [
            "",
            "b",
            "@b",
            "a@",
            "-oProxyCommand=x@b",
            "a@-oX",
            "a b@c",
            "a@b c",
            "a@b;c",
            "a@b@c",
            "a@$(x)",
        ] {
            assert!(Host::new("machine", bad).is_none(), "{bad}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn words_arrive_as_they_were_given() {
        let host = Host::here("machine");
        let words = [
            "printf", "%s|", "a b", "it's", "$HOME", "`x`", "", "\\", "*", "a\nb",
        ];
        let said = host.must("printing", &words).unwrap();
        assert_eq!(said, "a b|it's|$HOME|`x`||\\|*|a\nb|");
    }

    #[cfg(unix)]
    #[test]
    fn a_failure_an_answer_and_a_broken_connection_are_told_apart() {
        let host = Host::here("machine");
        assert_eq!(host.ask(&["false"]).unwrap(), None);
        assert_eq!(host.ask(&["echo", "x"]).unwrap().as_deref(), Some("x"));
        assert!(host.ask(&["sh", "-c", "exit 255"]).is_err());
        let mut lines = Vec::new();
        let code = host
            .show(&["sh", "-c", "echo one; echo two; exit 3"], |line| {
                lines.push(line.to_owned());
            })
            .unwrap();
        assert_eq!((code, lines), (Some(3), vec!["one".into(), "two".into()]));
    }

    #[cfg(unix)]
    #[test]
    fn a_pipe_fails_when_either_end_does() {
        let sh = |script: &str| {
            let mut command = Command::new("sh");
            command.args(["-c", script]);
            command
        };
        assert!(pipe("x", sh("echo a"), sh("read a && test $a = a")).is_ok());
        assert!(pipe("x", sh("echo a; exit 1"), sh("cat")).is_err());
        assert!(pipe("x", sh("echo a"), sh("exit 1")).is_err());
    }
}
