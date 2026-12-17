//! The job file: what to play, on which gateway, with which pilots.
//!
//! A job is JSON with unknown fields refused, so a misspelt option is an
//! error and not a silent default. [`Job::load`] reads and validates it;
//! nothing here touches the network.

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

/// Most tables a gateway lets one host keep waiting at once, and so the most
/// deals this tool plays in parallel.
pub const MAX_PARALLEL: usize = 8;
/// Longest tag the gateway takes.
const TAG: usize = 64;

/// A job file, as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    gateway: String,
    tag: String,
    format: String,
    deals: u32,
    #[serde(default)]
    mirror: bool,
    #[serde(default = "one")]
    parallel: usize,
    #[serde(default)]
    free_mulligans: Option<u8>,
    #[serde(default)]
    starting_life: Option<i32>,
    #[serde(default)]
    decision_timeout_secs: Option<u32>,
    seats: Vec<RawSeat>,
    pilots: BTreeMap<String, RawPilot>,
}

const fn one() -> usize {
    1
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSeat {
    pilot: String,
    decks: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPilot {
    #[serde(default)]
    house: Option<String>,
    #[serde(default)]
    program: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    effort: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    mcp: Option<RawMcp>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMcp {
    worker: String,
    controller: String,
    #[serde(default)]
    controller_args: Vec<String>,
    tool: String,
    #[serde(default)]
    forward_reports: bool,
    #[serde(default)]
    env: BTreeMap<String, String>,
}

/// A language model over MCP: a seat worker the gateway's chair talks to and
/// a controller (an agent CLI's driver) that plays through the worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mcp {
    /// Absolute path of the seat worker.
    pub worker: PathBuf,
    /// Absolute path of the controller.
    pub controller: PathBuf,
    /// The controller's arguments, templated as a program pilot's.
    pub controller_args: Vec<String>,
    /// The tool that runs the model (`codex`), declared to the table.
    pub tool: String,
    /// Whether the worker forwards the game's reports to the gateway.
    pub forward_reports: bool,
    /// Environment of both children, beside `PATH`.
    pub env: BTreeMap<String, String>,
}

/// What plays a chair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The engine's house player at this level.
    House {
        /// The level's name.
        level: String,
    },
    /// A program that sits in a chair as a seat bridge.
    Program {
        /// Absolute path of the executable.
        program: PathBuf,
        /// Arguments with `{game}`, `{seat}` and `{gateway}` placeholders.
        args: Vec<String>,
        /// Environment handed to it, beside `PATH`.
        env: BTreeMap<String, String>,
    },
    /// A language model over MCP.
    Mcp(Mcp),
}

/// A pilot: its kind and what the manifest says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pilot {
    /// The name the job gives it.
    pub name: String,
    /// What plays.
    pub kind: Kind,
    /// Model name, for the manifest.
    pub model: Option<String>,
    /// Effort, for the manifest.
    pub effort: Option<String>,
    /// A free label, for the manifest.
    pub label: Option<String>,
}

/// A seat of every table: its pilot and the decks it cycles through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    /// The pilot's name (a key of [`Job::pilots`]).
    pub pilot: String,
    /// Deck file paths as the job gave them.
    pub decks: Vec<String>,
}

/// A validated job.
#[derive(Clone, Debug)]
pub struct Job {
    /// The gateway's base address, without a trailing slash.
    pub gateway: String,
    /// The tag every table carries.
    pub tag: String,
    /// `standard`, `highlander` or `commander`.
    pub format: String,
    /// Deals to play.
    pub deals: u32,
    /// Whether every deal is replayed with the pilots rotated.
    pub mirror: bool,
    /// Deals played at once.
    pub parallel: usize,
    /// Passed through to the gateway.
    pub free_mulligans: Option<u8>,
    /// Passed through to the gateway.
    pub starting_life: Option<i32>,
    /// Passed through to the gateway.
    pub decision_timeout_secs: Option<u32>,
    /// The seats, in turn order.
    pub seats: Vec<Seat>,
    /// Every pilot by name.
    pub pilots: BTreeMap<String, Pilot>,
    /// The directory deck paths are relative to.
    pub base: PathBuf,
}

impl Job {
    /// Read and validate the job file at `path`.
    ///
    /// # Errors
    /// When the file cannot be read, is not a job, or breaks a rule of one.
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let base = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        Self::parse(&text, base).with_context(|| format!("the job {}", path.display()))
    }

    /// Validate job text; deck paths are relative to `base`.
    ///
    /// # Errors
    /// When the text is not a job, or breaks a rule of one.
    pub fn parse(text: &str, base: PathBuf) -> Result<Self> {
        let raw: Raw = serde_json::from_str(text).context("not a job")?;
        let gateway = gateway(&raw.gateway)?;
        ensure!(
            matches!(raw.format.as_str(), "standard" | "highlander" | "commander"),
            "format is `standard`, `highlander` or `commander`"
        );
        ensure!(
            raw.tag.chars().count() <= TAG && !raw.tag.chars().any(char::is_control),
            "a tag is 64 printable characters at most"
        );
        ensure!(raw.deals >= 1, "deals is at least 1");
        ensure!(
            (1..=MAX_PARALLEL).contains(&raw.parallel),
            "parallel is 1 to {MAX_PARALLEL}"
        );
        ensure!(
            (2..=8).contains(&raw.seats.len()),
            "a job has two to eight seats"
        );
        ensure!(
            raw.free_mulligans.is_none_or(|n| n <= 7),
            "free_mulligans is 0 to 7"
        );
        ensure!(
            raw.starting_life.is_none_or(|n| (1..=999).contains(&n)),
            "starting_life is 1 to 999"
        );
        ensure!(
            raw.decision_timeout_secs
                .is_none_or(|n| (10..=3600).contains(&n)),
            "decision_timeout_secs is 10 to 3600"
        );
        let mut pilots = BTreeMap::new();
        for (name, pilot) in raw.pilots {
            let built = pilot_of(&name, pilot).with_context(|| format!("pilot `{name}`"))?;
            pilots.insert(name, built);
        }
        let mut seats = Vec::with_capacity(raw.seats.len());
        for (index, seat) in raw.seats.into_iter().enumerate() {
            ensure!(
                pilots.contains_key(&seat.pilot),
                "seat {index} names the pilot `{}`, which the job does not define",
                seat.pilot
            );
            ensure!(!seat.decks.is_empty(), "seat {index} has no decks");
            ensure!(
                seat.decks.iter().all(|d| !d.is_empty()),
                "seat {index} has an empty deck path"
            );
            seats.push(Seat {
                pilot: seat.pilot,
                decks: seat.decks,
            });
        }
        Ok(Self {
            gateway,
            tag: raw.tag,
            format: raw.format,
            deals: raw.deals,
            mirror: raw.mirror,
            parallel: raw.parallel,
            free_mulligans: raw.free_mulligans,
            starting_life: raw.starting_life,
            decision_timeout_secs: raw.decision_timeout_secs,
            seats,
            pilots,
            base,
        })
    }

    /// The file a seat's deck path names, relative to the job's directory.
    #[must_use]
    pub fn deck_file(&self, path: &str) -> PathBuf {
        self.base.join(path)
    }

    /// The pilot of a seat.
    ///
    /// # Panics
    /// Never for a validated job; `name` is one of its pilots.
    #[must_use]
    pub fn pilot(&self, name: &str) -> &Pilot {
        &self.pilots[name]
    }
}

fn pilot_of(name: &str, raw: RawPilot) -> Result<Pilot> {
    let kind = match (raw.house, raw.program, raw.mcp) {
        (Some(level), None, None) => {
            ensure!(
                raw.args.is_empty() && raw.env.is_empty(),
                "a house pilot takes no args or env"
            );
            ensure!(
                !level.is_empty() && level != "seer",
                "a house level is named, and is not `seer`"
            );
            Kind::House { level }
        }
        (None, Some(program), None) => {
            ensure!(
                Path::new(&program).is_absolute(),
                "program is an absolute path"
            );
            for arg in &raw.args {
                crate::pilot::template(arg, &crate::pilot::Vars::probe())?;
            }
            for key in raw.env.keys() {
                ensure!(
                    !key.is_empty() && !key.contains(['=', '\0']),
                    "env name `{key}` is not valid"
                );
            }
            Kind::Program {
                program: PathBuf::from(program),
                args: raw.args,
                env: raw.env,
            }
        }
        (None, None, Some(mcp)) => {
            ensure!(
                raw.args.is_empty() && raw.env.is_empty(),
                "an mcp pilot keeps its args and env inside `mcp`"
            );
            ensure!(
                raw.model.as_deref().is_some_and(|m| !m.is_empty()),
                "an mcp pilot names its `model`"
            );
            ensure!(!mcp.tool.is_empty(), "an mcp pilot names its `tool`");
            for path in [&mcp.worker, &mcp.controller] {
                ensure!(
                    Path::new(path).is_absolute(),
                    "worker and controller are absolute paths"
                );
            }
            for arg in &mcp.controller_args {
                crate::pilot::template(arg, &crate::pilot::Vars::probe())?;
            }
            for key in mcp.env.keys() {
                ensure!(
                    !key.is_empty() && !key.contains(['=', '\0']),
                    "env name `{key}` is not valid"
                );
            }
            Kind::Mcp(Mcp {
                worker: PathBuf::from(mcp.worker),
                controller: PathBuf::from(mcp.controller),
                controller_args: mcp.controller_args,
                tool: mcp.tool,
                forward_reports: mcp.forward_reports,
                env: mcp.env,
            })
        }
        _ => bail!("a pilot is exactly one of `house`, `program` and `mcp`"),
    };
    Ok(Pilot {
        name: name.to_owned(),
        kind,
        model: raw.model,
        effort: raw.effort,
        label: raw.label,
    })
}

/// The gateway's base address: `https`, or `http` only to this machine.
fn gateway(url: &str) -> Result<String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| anyhow!("gateway is an address with a scheme"))?;
    let (authority, tail) = rest.split_once('/').unwrap_or((rest, ""));
    ensure!(
        !authority.is_empty()
            && !authority.contains('@')
            && tail.is_empty()
            && !authority.contains(['?', '#']),
        "gateway is a scheme, a host and perhaps a port, nothing more"
    );
    let host = authority.strip_prefix('[').map_or_else(
        || authority.split(':').next().unwrap_or_default(),
        |v6| v6.split(']').next().unwrap_or_default(),
    );
    ensure!(!host.is_empty(), "gateway names no host");
    match scheme {
        "https" => {}
        "http" => ensure!(
            host.eq_ignore_ascii_case("localhost")
                || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback()),
            "http is for a loopback gateway only; use https"
        ),
        _ => bail!("gateway is https (or http to a loopback address)"),
    }
    Ok(format!("{scheme}://{authority}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{
        "gateway": "https://gateway.example.org/",
        "tag": "t", "format": "highlander", "deals": 3,
        "seats": [
            {"pilot": "a", "decks": ["x.txt", "y.txt"]},
            {"pilot": "b", "decks": ["z.txt"]}
        ],
        "pilots": {
            "a": {"house": "expert"},
            "b": {"program": "/bin/seat", "args": ["join", "{game}", "{seat}", "{gateway}"],
                  "env": {"K": "v"}, "model": "m", "effort": "low"}
        }
    }"#;

    fn parse(text: &str) -> Result<Job> {
        Job::parse(text, PathBuf::from("/jobs"))
    }

    #[test]
    fn a_good_job_parses_with_defaults() {
        let job = parse(GOOD).unwrap();
        assert_eq!(job.gateway, "https://gateway.example.org");
        assert_eq!(job.parallel, 1);
        assert!(!job.mirror);
        assert_eq!(job.seats.len(), 2);
        assert_eq!(
            job.pilot("a").kind,
            Kind::House {
                level: "expert".into()
            }
        );
        assert_eq!(job.pilot("b").model.as_deref(), Some("m"));
        assert_eq!(job.deck_file("x.txt"), PathBuf::from("/jobs/x.txt"));
    }

    #[test]
    fn unknown_fields_are_refused() {
        let text = GOOD.replace("\"deals\": 3,", "\"deals\": 3, \"deal\": 4,");
        assert!(parse(&text).is_err());
    }

    #[test]
    fn a_seat_needs_a_known_pilot_and_decks() {
        assert!(parse(&GOOD.replace("\"pilot\": \"b\"", "\"pilot\": \"c\"")).is_err());
        assert!(parse(&GOOD.replace("[\"z.txt\"]", "[]")).is_err());
    }

    #[test]
    fn seat_and_option_bounds() {
        let one_seat = r#"{"gateway":"https://g","tag":"","format":"standard","deals":1,
            "seats":[{"pilot":"a","decks":["d"]}],"pilots":{"a":{"house":"expert"}}}"#;
        assert!(parse(one_seat).is_err());
        assert!(parse(&GOOD.replace("\"deals\": 3", "\"deals\": 0")).is_err());
        assert!(parse(&GOOD.replace("\"deals\": 3", "\"deals\": 1, \"parallel\": 9")).is_err());
        assert!(parse(&GOOD.replace("highlander", "modern")).is_err());
    }

    #[test]
    fn a_pilot_is_a_house_or_a_program() {
        assert!(parse(&GOOD.replace("\"house\": \"expert\"", "\"house\": \"seer\"")).is_err());
        assert!(
            parse(&GOOD.replace(
                "\"house\": \"expert\"",
                "\"house\": \"expert\", \"program\": \"/x\""
            ))
            .is_err()
        );
        assert!(parse(&GOOD.replace("\"/bin/seat\"", "\"bin/seat\"")).is_err());
        assert!(parse(&GOOD.replace("{seat}", "{sit}")).is_err());
    }

    #[test]
    fn an_mcp_pilot_needs_model_tool_and_absolute_paths() {
        let mcp = r#"{"model":"m","mcp":{"worker":"/w","controller":"/c",
            "controller_args":["play","{seat}"],"tool":"codex","forward_reports":true}}"#;
        let text = GOOD.replace(r#""a": {"house": "expert"}"#, &format!(r#""a": {mcp}"#));
        let job = parse(&text).unwrap();
        let Kind::Mcp(m) = &job.pilot("a").kind else {
            panic!("not mcp")
        };
        assert_eq!(m.tool, "codex");
        assert!(m.forward_reports);
        let swap = |from: &str, to: &str| parse(&text.replace(from, to));
        assert!(swap(r#""model":"m","#, "").is_err());
        assert!(swap(r#""tool":"codex""#, r#""tool":"""#).is_err());
        assert!(swap(r#""worker":"/w""#, r#""worker":"w""#).is_err());
        assert!(swap("{seat}", "{nope}").is_err());
        assert!(swap(r#""model":"m","#, r#""model":"m","house":"expert","#).is_err());
        assert!(swap(r#""tool":"codex""#, r#""tool":"codex","x":1"#).is_err());
    }

    #[test]
    fn the_gateway_is_https_or_loopback() {
        for ok in [
            "https://g.example.org",
            "http://localhost:8080",
            "http://127.0.0.1:1",
            "http://[::1]:9",
        ] {
            assert!(gateway(ok).is_ok(), "{ok}");
        }
        for bad in [
            "http://g.example.org",
            "http://10.0.0.1",
            "ftp://localhost",
            "https://u:p@g.example.org",
            "https://g.example.org/path",
            "https://g.example.org?x",
            "g.example.org",
            "https://",
        ] {
            assert!(gateway(bad).is_err(), "{bad}");
        }
    }
}
