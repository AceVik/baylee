//! The parts a gateway starts beside itself, as data. A world worker is
//! later one more entry of [`PARTS`].

/// `off` switches every part off: the gateway serves in its own process.
pub const COMPANIONS_VAR: &str = "BAYLEE_COMPANIONS";
/// `off` never downloads the release's package, and so never updates.
pub const PACKAGES_VAR: &str = "BAYLEE_PACKAGES";
/// `install`, `tell` or `off`; set, it wins over the administration page's
/// choice and locks it ([`crate::wire::Mode`]).
pub const UPDATES_VAR: &str = "BAYLEE_UPDATES";
/// Where the packages and the update's record lie.
pub const STATE_DIR_VAR: &str = "BAYLEE_STATE_DIR";

/// One program the gateway starts beside itself.
#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    /// What the table and the log call it.
    pub name: &'static str,
    /// Its program, without the platform's suffix.
    pub program: &'static str,
    /// Any of these set means the operator runs this part.
    pub his: &'static [&'static str],
    /// `off` here leaves only this part out.
    pub switch: &'static str,
    /// Where the part and the gateway read the secret made for them.
    pub secret: &'static str,
    /// What it is given of the operator's environment, besides
    /// [`EVERY_CHILD`]. Everything else stays with the gateway.
    pub passes: &'static [&'static str],
    /// The engines it is handed, by program; empty for a part without.
    pub engines: &'static [&'static str],
}

/// Every part, in the order they are started, after the gateway.
pub static PARTS: [Part; 1] = [Part {
    name: "agent",
    program: "baylee-agent",
    his: &["BAYLEE_AGENT_TOKEN", "BAYLEE_ENGINE_URL"],
    switch: "BAYLEE_COMPANION_AGENT",
    secret: "BAYLEE_AGENT_TOKEN",
    passes: &[
        "BAYLEE_AGENT_NAME",
        "BAYLEE_AGENT_CAPACITY",
        "BAYLEE_FORESIGHT",
        "BAYLEE_FORESIGHT_SEARCHES",
        "BAYLEE_FORESIGHT_SLOTS",
        "BAYLEE_FORESIGHT_WALL_MS",
        "BAYLEE_FORESIGHT_WORK",
    ],
    engines: &["baylee-engine-server", "baylee-engine-standard-loops"],
}];

/// What any child may read of the operator's environment. A child's
/// environment is built from nothing, so a secret nobody thought of here
/// (the database, Central, the consoles) never reaches one.
pub const EVERY_CHILD: &[&str] = &[
    "PATH",
    "HOME",
    "LANG",
    "LC_ALL",
    "TZ",
    "RUST_LOG",
    "RUST_BACKTRACE",
    "RUNTIME_DIRECTORY",
    "XDG_RUNTIME_DIR",
    "TMPDIR",
    // Windows starts little without these.
    "SystemRoot",
    "TEMP",
    "TMP",
];

/// What a gateway needs of a release's package: itself and what its parts
/// are. The rest of a package is checked and not kept.
pub const PACKAGE_PROGRAMS: [&str; 4] = [
    "baylee-gateway",
    "baylee-agent",
    "baylee-engine-server",
    "baylee-engine-standard-loops",
];

/// Who runs a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The gateway starts it.
    Ours,
    /// The operator does: the variable that says so.
    His(&'static str),
    /// Switched off: the variable that says so.
    Off(&'static str),
}

/// Whether a switch says `off`; `0` and `false` are read the same way, as
/// the gateway's other switches are.
#[must_use]
pub fn off(value: Option<&str>) -> bool {
    matches!(value.map(str::trim), Some("off" | "0" | "false"))
}

/// Who runs each of [`PARTS`], from the environment.
pub fn plan(env: impl Fn(&str) -> Option<String>) -> Vec<(&'static Part, Whose)> {
    let set = |name: &str| env(name).is_some_and(|value| !value.is_empty());
    let all_off = off(env(COMPANIONS_VAR).as_deref());
    PARTS
        .iter()
        .map(|part| {
            let whose = if let Some(his) = part.his.iter().find(|name| set(name)) {
                Whose::His(his)
            } else if all_off {
                Whose::Off(COMPANIONS_VAR)
            } else if off(env(part.switch).as_deref()) {
                Whose::Off(part.switch)
            } else {
                Whose::Ours
            };
            (part, whose)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whose(set: &[(&str, &str)]) -> Whose {
        plan(|name| {
            set.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| (*v).to_owned())
        })[0]
            .1
    }

    #[test]
    fn what_the_operator_set_up_stays_theirs() {
        assert_eq!(whose(&[]), Whose::Ours);
        assert_eq!(whose(&[("BAYLEE_AGENT_TOKEN", "")]), Whose::Ours);
        assert_eq!(
            whose(&[("BAYLEE_AGENT_TOKEN", "x")]),
            Whose::His("BAYLEE_AGENT_TOKEN")
        );
        assert_eq!(
            whose(&[("BAYLEE_ENGINE_URL", "ws://10.0.0.1/engine/ws")]),
            Whose::His("BAYLEE_ENGINE_URL")
        );
    }

    #[test]
    fn one_switch_for_all_and_one_for_each() {
        assert_eq!(
            whose(&[("BAYLEE_COMPANIONS", "off")]),
            Whose::Off("BAYLEE_COMPANIONS")
        );
        assert_eq!(
            whose(&[("BAYLEE_COMPANION_AGENT", "0")]),
            Whose::Off("BAYLEE_COMPANION_AGENT")
        );
        assert_eq!(whose(&[("BAYLEE_COMPANIONS", "on")]), Whose::Ours);
    }

    /// Nothing that opens the database, Central or a console is on any list.
    #[test]
    fn no_child_is_passed_a_secret_of_the_gateways() {
        for name in PARTS.iter().flat_map(|part| part.passes).chain(EVERY_CHILD) {
            for secret in ["TOKEN", "KEY", "DATABASE", "CENTRAL", "SECRET", "SHA256"] {
                assert!(!name.contains(secret), "{name}");
            }
        }
    }
}
