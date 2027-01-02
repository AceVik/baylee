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
    pub client_target: String,
    client_key: Option<String>,
}

/// A tester needs the public line alone. No SSH accounts are required.
pub fn client_pin() -> Result<baylee_update::staging::Pin> {
    let path = path()?;
    let text = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    pin(Settings::parse(&text)?.client_key)
}

fn pin(text: Option<&str>) -> Result<baylee_update::staging::Pin> {
    let text = text
        .context("set client_key in staging.toml to the public line from cargo dev staging key")?;
    Ok(baylee_update::staging::Pin::parse(text)?)
}

impl Hosts {
    pub fn pin(&self) -> Result<baylee_update::staging::Pin> {
        pin(self.client_key.as_deref())
    }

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

    fn parse(text: &str) -> Result<Self> {
        Settings::parse(text)?.hosts()
    }
}

struct Settings<'a> {
    builder: Option<&'a str>,
    machine: Option<&'a str>,
    build_dir: Option<&'a str>,
    client_target: Option<&'a str>,
    client_key: Option<&'a str>,
}

impl<'a> Settings<'a> {
    /// `key = "value"` lines and `#` comments. Anything else is an error: a
    /// key misspelt is a machine not meant.
    fn parse(text: &'a str) -> Result<Self> {
        let (mut builder, mut machine, mut build_dir) = (None, None, None);
        let (mut client_target, mut client_key) = (None, None);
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
                "client_target" => &mut client_target,
                "client_key" => &mut client_key,
                _ => bail!(
                    "line {at}: {key:?} is not builder, machine, build_dir, client_target or client_key"
                ),
            };
            if slot.replace(value).is_some() {
                bail!("line {at}: {key} is named twice");
            }
        }
        Ok(Self {
            builder,
            machine,
            build_dir,
            client_target,
            client_key,
        })
    }

    fn hosts(self) -> Result<Hosts> {
        let Self {
            builder,
            machine,
            build_dir,
            client_target,
            client_key,
        } = self;
        let host = |role, value: Option<&str>| {
            let value = value.with_context(|| format!("{role} is missing"))?;
            Host::new(role, value).with_context(|| format!("{role} is not user@host: {value:?}"))
        };
        let build_dir = build_dir.unwrap_or(BUILD_DIR);
        if !folder(build_dir) {
            bail!("build_dir is no folder of its own, as an absolute path: {build_dir:?}");
        }
        let target = client_target.unwrap_or("client-target");
        if target.contains('/')
            || !folder(&format!("/cache/{target}"))
            || matches!(
                target,
                "src"
                    | "out"
                    | "keys"
                    | "desktop"
                    | "target"
                    | "desktop-number"
                    | "queue.lock"
                    | "last-push"
                    | "wanted"
                    | "work.lock"
            )
        {
            bail!("client_target must name a separate folder");
        }
        Ok(Hosts {
            builder: host("builder", builder)?,
            machine: host("machine", machine)?,
            build_dir: build_dir.to_owned(),
            client_target: target.to_owned(),
            client_key: client_key.map(str::to_owned),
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
    fn desktop_install_needs_only_one_public_line() {
        let key = baylee_update::sign::SigningKey::from_bytes(&[11; 32]);
        let line = baylee_update::sign::public_text(&key.verifying_key());
        let config = format!("client_key = \"{line}\"\n");
        let settings = Settings::parse(&config).unwrap();
        assert_eq!(pin(settings.client_key).unwrap().text(), line);
        assert!(settings.hosts().is_err());
        assert!(Settings::parse(&config.repeat(2)).is_err());
    }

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
