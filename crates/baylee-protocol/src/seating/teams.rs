//! Team labels belong to a room, never to its preset, record or rules hash.
use serde::{Deserialize, Deserializer, Serialize};

/// Bound the visible name on both sides of the wire.
pub const TEAM_NAME_LIMIT: usize = 24;
const SIDES: usize = 8;

/// @description Edit one existing team. A blank name restores the numbered label.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeamNameCommand {
    /// @description The team name revision seen by the host.
    pub revision: u64,
    /// @description Team number, 1 through 8.
    pub team: u8,
    /// @description Up to 24 Unicode characters, or blank to reset.
    pub name: String,
}

/// @description Team names for participants in this room.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamNames {
    /// @description Changes when a name or team membership changes.
    pub revision: u64,
    /// @description Name of team one first. Empty and missing entries use the numbered label.
    #[serde(deserialize_with = "read_labels")]
    labels: Vec<String>,
}

/// Why an edit cannot be accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamNameFault {
    /// The table has changed, or this team no longer exists.
    Changed,
    /// Too long or unsafe to render.
    Invalid,
    /// Another team uses this name.
    Duplicate,
}

fn canonical(raw: &str) -> Result<String, TeamNameFault> {
    use TeamNameFault::Invalid;
    if raw.len() > TEAM_NAME_LIMIT * 8 || raw.contains(['\u{2028}', '\u{2029}']) {
        return Err(Invalid);
    }
    if raw.chars().all(|c| c == ' ') {
        return Ok(String::new());
    }
    // Reuse group-name NFC normalization and rejection of bidi and invisible
    // controls *before* collapsing whitespace, including leading controls.
    let safe = crate::names::group_name(raw).map_err(|_| Invalid)?;
    let name = safe.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() > TEAM_NAME_LIMIT {
        return Err(Invalid);
    }
    Ok(name)
}

fn read_labels<'de, D: Deserializer<'de>>(input: D) -> Result<Vec<String>, D::Error> {
    use serde::de::Error;
    // Deserializing at most eight strings prevents an untrusted listing
    // from expanding an arbitrary sequence into a vector.
    struct Labels;
    impl<'de> serde::de::Visitor<'de> for Labels {
        type Value = Vec<String>;
        fn expecting(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            fmt.write_str("at most eight team names")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            let mut labels = Vec::new();
            while let Some(raw) = seq.next_element::<String>()? {
                if labels.len() >= SIDES {
                    return Err(A::Error::custom("too many team names"));
                }
                labels.push(canonical(&raw).map_err(|_| A::Error::custom("invalid team name"))?);
            }
            Ok(labels)
        }
    }
    input.deserialize_seq(Labels)
}

impl TeamNames {
    /// Apply a room edit after resizing its chairs. Entering Two-Headed Giant
    /// seats teammates together, leaving it restores individual seats. Other
    /// rule edits preserve the host's team assignments.
    pub fn configure<'a>(
        &mut self,
        previous_chairs: usize,
        was_giant: bool,
        giant: bool,
        teams: impl ExactSizeIterator<Item = &'a mut Option<u8>>,
    ) {
        if previous_chairs == teams.len() && was_giant == giant {
            return;
        }
        self.membership_changed(teams.enumerate().filter_map(|(at, team)| {
            if was_giant != giant {
                *team = giant.then_some(if at < 2 { 1 } else { 2 });
            }
            *team
        }));
    }

    /// The custom label, if any. Team zero means unaffiliated.
    #[must_use]
    pub fn get(&self, team: u8) -> Option<&str> {
        let label = self.labels.get(usize::from(team.checked_sub(1)?))?;
        (!label.is_empty()).then_some(label)
    }

    /// A team that disappears relinquishes its name before the number is reused.
    pub fn membership_changed(&mut self, teams: impl Iterator<Item = u8>) {
        let mut active = [false; SIDES];
        for team in teams.filter(|t| (1..=8).contains(t)) {
            active[usize::from(team - 1)] = true;
        }
        for (label, present) in self.labels.iter_mut().zip(active) {
            if !present {
                label.clear();
            }
        }
        self.bump();
    }

    fn bump(&mut self) {
        while self.labels.last().is_some_and(String::is_empty) {
            self.labels.pop();
        }
        self.revision = self.revision.wrapping_add(1);
    }

    /// Called only after checking host authority under the room lock.
    /// Returns whether publishing a new listing is necessary.
    ///
    /// # Errors
    /// A stale edit, missing team, duplicate or unsafe name leaves the room intact.
    pub fn rename(
        &mut self,
        cmd: &TeamNameCommand,
        mut teams: impl Iterator<Item = u8>,
    ) -> Result<bool, TeamNameFault> {
        if cmd.revision != self.revision
            || !(1..=8).contains(&cmd.team)
            || !teams.any(|team| team == cmd.team)
        {
            return Err(TeamNameFault::Changed);
        }
        let label = canonical(&cmd.name)?;
        if self.get(cmd.team).unwrap_or_default() == label {
            return Ok(false);
        }
        let at = usize::from(cmd.team - 1);
        let key = label.to_lowercase();
        if !key.is_empty()
            && self
                .labels
                .iter()
                .enumerate()
                .any(|(i, other)| i != at && other.to_lowercase() == key)
        {
            return Err(TeamNameFault::Duplicate);
        }
        if self.labels.len() <= at {
            self.labels.resize_with(at + 1, String::new);
        }
        self.labels[at] = label;
        self.bump();
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giant_pairs_are_set_only_on_a_mode_change() {
        let mut names = TeamNames::default();
        let mut teams = [None; 4];
        names.configure(2, false, true, teams.iter_mut());
        assert_eq!(teams, [Some(1), Some(1), Some(2), Some(2)]);
        assert_eq!(names.revision, 1);
        teams.swap(1, 2);
        names.configure(4, true, true, teams.iter_mut());
        assert_eq!(teams, [Some(1), Some(2), Some(1), Some(2)]);
        assert_eq!(names.revision, 1);
        names.configure(4, true, false, teams.iter_mut());
        assert_eq!(teams, [None; 4]);
        assert_eq!(names.revision, 2);
    }

    fn edit(team: u8, name: &str, revision: u64) -> TeamNameCommand {
        TeamNameCommand {
            revision,
            team,
            name: name.into(),
        }
    }

    #[test]
    fn names_normalize_clear_and_never_resurrect() {
        let mut names = TeamNames::default();
        let teams = || [1, 8].into_iter();
        assert_eq!(
            names.rename(&edit(8, "  E\u{301}toiles  du  Nord ", 0), teams()),
            Ok(true)
        );
        assert_eq!(names.get(8), Some("Étoiles du Nord"));
        let original = names.clone();
        for (cmd, error) in [
            (edit(8, "stale", 0), TeamNameFault::Changed),
            (edit(2, "gone", 1), TeamNameFault::Changed),
            (edit(0, "solo", 1), TeamNameFault::Changed),
            (edit(1, "étoiles du nord", 1), TeamNameFault::Duplicate),
            (edit(1, "foo\u{202e}bar", 1), TeamNameFault::Invalid),
            (edit(1, "foo\nbar", 1), TeamNameFault::Invalid),
            (edit(1, &"x".repeat(25), 1), TeamNameFault::Invalid),
        ] {
            assert_eq!(names.rename(&cmd, teams()), Err(error));
            assert_eq!(names, original);
        }
        assert_eq!(names.rename(&edit(1, "Sonne", 1), teams()), Ok(true));
        assert_eq!(names.rename(&edit(1, "", 2), teams()), Ok(true));
        names.membership_changed([1].into_iter());
        assert!(names.get(1).is_none() && names.get(8).is_none());
    }

    #[test]
    fn wire_rejects_unbounded_or_unsafe_labels() {
        for labels in [vec![""; 9], vec!["a\u{200b}b"]] {
            let row = serde_json::json!({"revision": 0, "labels": labels});
            assert!(serde_json::from_value::<TeamNames>(row).is_err());
        }
    }
}
