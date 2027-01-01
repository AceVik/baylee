//! Which two machines: `~/.config/baylee/staging.toml`, which belongs to an
//! installation and never to the repository.
use super::remote::Host;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

/// Where the builder keeps its checkout, target folder and key, unless the
/// file says otherwise.
const BUILD_DIR: &str = "/var/lib/baylee-staging/build";

/// What the file says.
#[derive(Debug, PartialEq, Eq)]
pub struct Hosts {
    /// Builds and signs.
    pub builder: Host,
    /// The staging machine.
    pub machine: Host,
    /// The builder's own folder ([`BUILD_DIR`]).
    pub build_dir: String,
}

impl Hosts {
    pub fn read() -> Result<Self> {
        let path = path()?;
        let text = std::fs::read_to_string(&path).with_context(|| {
            format!(
                "{} names the staging machines and cannot be read. It holds two lines, and ssh has to reach both without a password (docs/staging.md):\n\n  builder = \"user@host\"   # Linux, builds and signs\n  machine = \"user@host\"   # the staging machine\n",
                path.display()
            )
        })?;
        Self::parse(&text).with_context(|| path.display().to_string())
    }

    /// `key = "value"` lines and `#` comments. Anything else is an error: a
    /// key misspelt is a machine not meant.
    fn parse(text: &str) -> Result<Self> {
        let (mut builder, mut machine, mut build_dir) = (None, None, None);
        for (at, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = at + 1;
            let Some((key, value)) = entry(line) else {
                bail!("line {at} is not `name = \"value\"`");
            };
            let slot = match key {
                "builder" => &mut builder,
                "machine" => &mut machine,
                "build_dir" => &mut build_dir,
                _ => bail!("line {at}: {key:?} is not builder, machine or build_dir"),
            };
            if slot.replace(value).is_some() {
                bail!("line {at}: {key} is named twice");
            }
        }
        let host = |role, value: Option<&str>| {
            let value = value.with_context(|| format!("{role} is missing"))?;
            Host::new(role, value).with_context(|| format!("{role} is not user@host: {value:?}"))
        };
        let build_dir = build_dir.unwrap_or(BUILD_DIR);
        if !folder(build_dir) {
            bail!("build_dir is no folder of its own, as an absolute path: {build_dir:?}");
        }
        Ok(Self {
            builder: host("builder", builder)?,
            machine: host("machine", machine)?,
            build_dir: build_dir.to_owned(),
        })
    }
}

fn path() -> Result<PathBuf> {
    let home = std::env::home_dir().context("this user has no home directory")?;
    Ok(home.join(".config/baylee/staging.toml"))
}

/// The name and the value of one line, without a comment after it.
fn entry(line: &str) -> Option<(&str, &str)> {
    let (key, rest) = line.split_once('=')?;
    let (value, after) = rest.trim().strip_prefix('"')?.split_once('"')?;
    let after = after.trim();
    (after.is_empty() || after.starts_with('#')).then_some((key.trim(), value))
}

/// An absolute path at least two folders deep and with nothing odd in it:
/// parts of it are emptied before a build.
fn folder(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    let parts: Vec<&str> = rest.split('/').collect();
    parts.len() >= 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_machines_are_enough_and_a_folder_may_be_named() {
        let text =
            "# ours\nbuilder = \"ann@builder.example\"\n\nmachine=\"ben@192.0.2.7\" # small\n";
        let hosts = Hosts::parse(text).unwrap();
        assert_eq!(
            hosts.builder,
            Host::new("builder", "ann@builder.example").unwrap()
        );
        assert_eq!(
            hosts.machine,
            Host::new("machine", "ben@192.0.2.7").unwrap()
        );
        assert_eq!(hosts.build_dir, BUILD_DIR);
        let hosts = Hosts::parse(&format!("{text}build_dir = \"/srv/staging\"\n")).unwrap();
        assert_eq!(hosts.build_dir, "/srv/staging");
    }

    #[test]
    fn what_is_missing_or_misspelt_is_said() {
        let says = |text: &str| format!("{:#}", Hosts::parse(text).unwrap_err());
        let both = "builder = \"a@b\"\nmachine = \"c@d\"\n";
        assert!(says("").contains("builder is missing"));
        assert!(says("builder = \"a@b\"\n").contains("machine is missing"));
        assert!(says("bulider = \"a@b\"\n").contains("line 1: \"bulider\""));
        assert!(says(&format!("{both}machine = \"e@f\"\n")).contains("named twice"));
        assert!(says("builder = a@b\n").contains("line 1 is not"));
        assert!(says("builder = \"a@b\" c\n").contains("line 1 is not"));
        assert!(says("builder = \"b\"\nmachine = \"c@d\"\n").contains("not user@host"));
        for dir in [
            "",
            "/",
            "/srv",
            "srv/x",
            "/srv/../etc",
            "/srv//x",
            "/srv/a b",
        ] {
            let text = format!("{both}build_dir = \"{dir}\"\n");
            assert!(says(&text).contains("build_dir is no folder"), "{dir}");
        }
    }
}
