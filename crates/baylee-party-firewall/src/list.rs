//! What the firewall's own list says about a party.
//!
//! Windows keeps one line a rule, its fields between `|` and named in English on
//! every system, which what `netsh` prints is not:
//! `v2.32|Action=Allow|Active=TRUE|Dir=In|Protocol=6|Profile=Private|LPort=28799|RA4=LocalSubnet|RA6=LocalSubnet|Name=…|`

use baylee_party_wire::limits::PORT;

/// The rule's name. The port is in it: a rule for another port is not this one.
pub(crate) fn name() -> String {
    format!("Baylee LAN party (TCP {PORT})")
}

/// What was found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    pub ours: Ours,
    /// A rule for the program itself keeps guests out. It wins over every
    /// permission.
    pub blocked: bool,
    /// So does one for the port, whatever the program. Nobody but a person makes
    /// those.
    pub barred: bool,
}

/// What became of the rule with our name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Ours {
    #[default]
    Missing,
    /// It was switched off, or does something else now.
    Changed,
    Right,
}

struct Line<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Line<'a> {
    fn read(line: &'a str) -> Self {
        Self(
            line.split('|')
                .filter_map(|one| one.split_once('='))
                .collect(),
        )
    }

    fn all(&self, field: &str) -> impl Iterator<Item = &'a str> {
        self.0
            .iter()
            .filter(move |(name, _)| *name == field)
            .map(|(_, value)| *value)
    }

    fn is(&self, field: &str, value: &str) -> bool {
        self.all(field).eq([value])
    }

    /// Whether the rule is about this, or about everything of its kind.
    fn covers(&self, field: &str, value: &str) -> bool {
        self.all(field).next().is_none() || self.all(field).any(|one| one == value)
    }

    fn ours(&self) -> bool {
        self.is("Action", "Allow")
            && self.is("Active", "TRUE")
            && self.is("Dir", "In")
            && self.is("Protocol", "6")
            && self.is("LPort", &PORT.to_string())
            && self.is("Profile", "Private")
            && self.is("RA4", "LocalSubnet")
            && self.all("App").next().is_none()
    }

    /// Whether it keeps guests from us, if it is about us at all.
    fn blocks(&self) -> bool {
        self.is("Action", "Block")
            && self.is("Active", "TRUE")
            && self.is("Dir", "In")
            && self.covers("Protocol", "6")
            && self.covers("Profile", "Private")
            && self.covers("LPort", &PORT.to_string())
    }

    /// Windows writes a path in small letters, whatever the folder is called.
    fn names(&self, program: &str) -> bool {
        let program = program.to_lowercase();
        self.all("App").any(|app| app.to_lowercase() == program)
    }

    fn names_only_the_port(&self) -> bool {
        self.all("App").next().is_none() && self.is("LPort", &PORT.to_string())
    }
}

/// Whether this may stand between two quotes in the words for `netsh`, which runs
/// as an administrator. A `\` before the closing one would take it along.
pub(crate) fn quotable(path: &str) -> bool {
    !path.is_empty()
        && !path.ends_with('\\')
        && !path.contains(['"', '%'])
        && !path.chars().any(char::is_control)
}

/// Reads the list for a party whose program is `program`.
pub(crate) fn read<'a>(lines: impl Iterator<Item = &'a str>, program: &str) -> Found {
    let name = name();
    let mut found = Found::default();
    for line in lines.map(Line::read) {
        if line.is("Name", &name) {
            let right = line.ours() && found.ours != Ours::Changed;
            found.ours = if right { Ours::Right } else { Ours::Changed };
        }
        if line.blocks() {
            found.blocked |= line.names(program);
            found.barred |= line.names_only_the_port();
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = r"C:\Users\Mira\AppData\Local\Baylee\versions\0.5.0\baylee-party.exe";
    const OURS: &str = "v2.32|Action=Allow|Active=TRUE|Dir=In|Protocol=6|Profile=Private|\
        LPort=28799|RA4=LocalSubnet|RA6=LocalSubnet|Name=Baylee LAN party (TCP 28799)|";
    const DECLINED: &str = "v2.32|Action=Block|Active=TRUE|Dir=In|Protocol=6|Profile=Private|\
        App=C:\\users\\mira\\appdata\\local\\baylee\\versions\\0.5.0\\baylee-party.exe|\
        Name=baylee-party.exe|Desc=baylee-party.exe|Defer=User|";

    fn found(lines: &[&str]) -> Found {
        read(lines.iter().copied(), PROGRAM)
    }

    #[test]
    fn our_rule_counts_only_as_it_was_made() {
        assert_eq!(found(&[]), Found::default());
        let good = found(&["v2.32|Action=Allow|Dir=In|Name=Another|", OURS]);
        assert!(good.ours == Ours::Right && !good.blocked);
        for (from, to) in [
            ("Active=TRUE", "Active=FALSE"),
            ("Action=Allow", "Action=Block"),
            ("Dir=In", "Dir=Out"),
            ("Protocol=6", "Protocol=17"),
            ("LPort=28799", "LPort=80"),
            ("LPort=28799", "LPort=28799|LPort=80"),
            ("Profile=Private", "Profile=Public"),
            ("Profile=Private", "Profile=Private|Profile=Public"),
            ("Profile=Private|", ""),
            ("RA4=LocalSubnet|", ""),
            ("|Name=", "|App=C:\\other.exe|Name="),
        ] {
            let changed = OURS.replace(from, to);
            assert_ne!(changed, OURS);
            let bad = found(&[&changed]);
            assert_eq!(bad.ours, Ours::Changed, "{from} -> {to}");
            // Nor beside a good one: what the bad one allows, it allows.
            assert_eq!(found(&[OURS, &changed]).ours, Ours::Changed);
            assert_eq!(found(&[&changed, OURS]).ours, Ours::Changed);
        }
    }

    #[test]
    fn a_rule_that_keeps_guests_out_is_seen_beside_ours() {
        let both = found(&[OURS, DECLINED]);
        assert!(both.ours == Ours::Right && both.blocked);
        let port = "v2.32|Action=Block|Active=TRUE|Dir=In|Protocol=6|LPort=28799|Name=Mine|";
        let bar = found(&[OURS, port]);
        assert!(bar.barred && !bar.blocked && bar.ours == Ours::Right);
        // Somebody whose name has more than plain letters.
        let declined = DECLINED.replace("mira", "zoë");
        let hers = PROGRAM.replace("Mira", "ZOË");
        assert!(read([declined.as_str()].into_iter(), &hers).blocked);
        for harmless in [
            DECLINED.replace("Active=TRUE", "Active=FALSE"),
            DECLINED.replace("Protocol=6", "Protocol=17"),
            DECLINED.replace("Profile=Private", "Profile=Public"),
            DECLINED.replace("0.5.0", "0.4.0"),
            port.replace("28799", "80"),
            "v2.32|Action=Block|Active=TRUE|Dir=In|Name=Everything|".to_owned(),
        ] {
            let found = found(&[&harmless]);
            assert!(!found.blocked && !found.barred, "{harmless}");
        }
    }

    #[test]
    fn only_a_plain_path_stands_between_quotes() {
        assert!(quotable(PROGRAM) && quotable(r"D:\Games & more\baylee-party.exe"));
        for path in [
            "",
            r"C:\Baylee\",
            r"C:\a.exe\\",
            "C:\\a\" dir=out",
            r"C:\%TEMP%\a.exe",
            "C:\\a\n.exe",
        ] {
            assert!(!quotable(path), "{path}");
        }
    }

    #[test]
    fn nonsense_is_no_rule() {
        for line in [
            "",
            "|",
            "=",
            "|||=|",
            "Name",
            "v2.32|Name=Baylee LAN party (TCP 28799)",
        ] {
            assert!(found(&[line]).ours != Ours::Right && !found(&[line]).blocked);
        }
    }
}
