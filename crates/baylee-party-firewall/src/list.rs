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
    /// A rule with our name is there.
    pub named: bool,
    /// And it does what ours does: it was not switched off or changed.
    pub right: bool,
    /// Another rule keeps guests out. It wins over every permission.
    pub blocked: bool,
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

    fn blocks(&self, program: &str) -> bool {
        let port = PORT.to_string();
        let about_us = self.all("App").any(|app| app.eq_ignore_ascii_case(program));
        let about_our_port = self.all("App").next().is_none() && self.is("LPort", &port);
        self.is("Action", "Block")
            && self.is("Active", "TRUE")
            && self.is("Dir", "In")
            && self.covers("Protocol", "6")
            && self.covers("Profile", "Private")
            && self.covers("LPort", &port)
            && (about_us || about_our_port)
    }
}

/// Reads the list for a party whose program is `program`.
pub(crate) fn read<'a>(lines: impl Iterator<Item = &'a str>, program: &str) -> Found {
    let name = name();
    let mut found = Found::default();
    let mut wrong = false;
    for line in lines.map(Line::read) {
        if line.is("Name", &name) {
            found.named = true;
            wrong |= !line.ours();
        }
        found.blocked |= line.blocks(program);
    }
    found.right = found.named && !wrong;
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
        assert!(good.named && good.right && !good.blocked);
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
            assert!(bad.named && !bad.right, "{from} -> {to}");
            // Nor beside a good one: what the bad one allows, it allows.
            assert!(!found(&[OURS, &changed]).right);
        }
    }

    #[test]
    fn a_rule_that_keeps_guests_out_is_seen_beside_ours() {
        let both = found(&[OURS, DECLINED]);
        assert!(both.right && both.blocked);
        let port = "v2.32|Action=Block|Active=TRUE|Dir=In|Protocol=6|LPort=28799|Name=Mine|";
        assert!(found(&[port]).blocked);
        for harmless in [
            DECLINED.replace("Active=TRUE", "Active=FALSE"),
            DECLINED.replace("Protocol=6", "Protocol=17"),
            DECLINED.replace("Profile=Private", "Profile=Public"),
            DECLINED.replace("0.5.0", "0.4.0"),
            port.replace("28799", "80"),
            "v2.32|Action=Block|Active=TRUE|Dir=In|Name=Everything|".to_owned(),
        ] {
            assert!(!found(&[&harmless]).blocked, "{harmless}");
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
            assert!(!found(&[line]).right && !found(&[line]).blocked);
        }
    }
}
