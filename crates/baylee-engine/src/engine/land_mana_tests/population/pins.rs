//! Additive TSV pin loader for the nonland mana population census.
//!
//! Reads `pins/baseline.tsv` and sums every sorted `pins/deltas/*.tsv` file so
//! independent PRs record their own population delta without editing shared
//! numeric literals.

use super::sweep::Bounds;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Coarse floor/range bounds for the land-face sweep.
pub(super) const LANDS: Bounds = Bounds {
    colors: 1400,
    routes: 950,
    promises: 700..=1101,
    opponents_lands: 1..=3,
    creature_promises: 1..=5,
    fully_read: 700,
    arrived_tapped: 500,
    costly_lines: 120..=200,
    triggered_lines: 1..=8,
    granted_lines: 4..=15,
    unparsed: 150..=250,
    self_granted: 0..=3,
    busy: 3,
    not_implemented: 300,
};

const REQUIRED_KEYS: &[&str] = &[
    "playable_eligible",
    "other_eligible",
    "playable_readable",
    "other_readable",
    "colors",
    "routes",
    "promises",
    "opponents_lands",
    "creatures",
    "creature_promises",
    "costly_lines",
    "triggered_lines",
    "granted_lines",
    "unparsed",
    "self_granted",
    "conditional",
    "costly",
    "unreadable",
    "dual_typed",
    "self_typed",
    "busy",
    "not_implemented",
];

/// Exact pinned census for every nonland permanent face with mana text or a mana ability.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct OtherPermanentCensus {
    pub(super) playable_eligible: usize,
    pub(super) other_eligible: usize,
    pub(super) playable_readable: usize,
    pub(super) other_readable: usize,
    pub(super) colors: usize,
    pub(super) routes: usize,
    pub(super) promises: usize,
    pub(super) opponents_lands: usize,
    pub(super) creatures: usize,
    pub(super) creature_promises: usize,
    pub(super) costly_lines: usize,
    pub(super) triggered_lines: usize,
    pub(super) granted_lines: usize,
    pub(super) unparsed: usize,
    pub(super) self_granted: usize,
    pub(super) conditional: usize,
    pub(super) costly: usize,
    pub(super) unreadable: usize,
    pub(super) dual_typed: usize,
    pub(super) self_typed: usize,
    pub(super) busy: usize,
    pub(super) not_implemented: usize,
}

impl OtherPermanentCensus {
    /// Total wholly readable faces across all coverage tiers.
    pub(super) fn fully_read(&self) -> usize {
        self.playable_readable + self.other_readable
    }

    /// Exact sweep bounds derived from this census.
    pub(super) fn to_bounds(&self) -> Bounds {
        Bounds {
            colors: self.colors,
            routes: self.routes,
            promises: self.promises..=self.promises,
            opponents_lands: self.opponents_lands..=self.opponents_lands,
            creature_promises: self.creature_promises..=self.creature_promises,
            fully_read: self.fully_read(),
            arrived_tapped: 0,
            costly_lines: self.costly_lines..=self.costly_lines,
            triggered_lines: self.triggered_lines..=self.triggered_lines,
            granted_lines: self.granted_lines..=self.granted_lines,
            unparsed: self.unparsed..=self.unparsed,
            self_granted: self.self_granted..=self.self_granted,
            busy: self.busy,
            not_implemented: self.not_implemented,
        }
    }

    fn field_mut(&mut self, key: &str, origin: &str, line_no: usize) -> &mut usize {
        match key {
            "playable_eligible" => &mut self.playable_eligible,
            "other_eligible" => &mut self.other_eligible,
            "playable_readable" => &mut self.playable_readable,
            "other_readable" => &mut self.other_readable,
            "colors" => &mut self.colors,
            "routes" => &mut self.routes,
            "promises" => &mut self.promises,
            "opponents_lands" => &mut self.opponents_lands,
            "creatures" => &mut self.creatures,
            "creature_promises" => &mut self.creature_promises,
            "costly_lines" => &mut self.costly_lines,
            "triggered_lines" => &mut self.triggered_lines,
            "granted_lines" => &mut self.granted_lines,
            "unparsed" => &mut self.unparsed,
            "self_granted" => &mut self.self_granted,
            "conditional" => &mut self.conditional,
            "costly" => &mut self.costly,
            "unreadable" => &mut self.unreadable,
            "dual_typed" => &mut self.dual_typed,
            "self_typed" => &mut self.self_typed,
            "busy" => &mut self.busy,
            "not_implemented" => &mut self.not_implemented,
            other => panic!("{origin}:{line_no}: unknown population pin key `{other}`"),
        }
    }

    pub(super) fn apply_delta_str(&mut self, content: &str, origin: &str) {
        let mut seen = BTreeSet::new();
        for (idx, raw) in content.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (key, value) = split_tsv_row(raw, origin, line_no);
            if key == "note" {
                continue;
            }
            assert!(
                seen.insert(key.to_owned()),
                "{origin}:{line_no}: duplicate population delta key `{key}`"
            );
            let delta: i64 = value.parse().unwrap_or_else(|err| {
                panic!("{origin}:{line_no}: invalid signed integer `{value}` for `{key}`: {err}")
            });
            let slot = self.field_mut(key, origin, line_no);
            let current = i64::try_from(*slot)
                .unwrap_or_else(|_| panic!("{origin}:{line_no}: `{key}` exceeds i64"));
            let next = current.checked_add(delta).unwrap_or_else(|| {
                panic!("{origin}:{line_no}: arithmetic overflow for `{key}` ({current} + {delta})")
            });
            *slot = usize::try_from(next).unwrap_or_else(|_| {
                panic!("{origin}:{line_no}: `{key}` became negative ({current} + {delta} = {next})")
            });
        }
    }
}

fn split_tsv_row<'a>(raw: &'a str, origin: &str, line_no: usize) -> (&'a str, &'a str) {
    let mut parts = raw.split('\t');
    let key = parts
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| panic!("{origin}:{line_no}: empty pin key"));
    let value = parts
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| panic!("{origin}:{line_no}: missing tab-separated value for `{key}`"));
    if let Some(_note) = parts.next() {
        assert!(
            parts.next().is_none(),
            "{origin}:{line_no}: too many tab-separated columns for `{key}`"
        );
    }
    (key, value)
}

pub(super) fn parse_baseline_str(content: &str, origin: &str) -> OtherPermanentCensus {
    let mut census = OtherPermanentCensus::default();
    let mut seen = BTreeSet::new();
    for (idx, raw) in content.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (key, value) = split_tsv_row(raw, origin, line_no);
        assert!(
            seen.insert(key.to_owned()),
            "{origin}:{line_no}: duplicate baseline key `{key}`"
        );
        let parsed: usize = value.parse().unwrap_or_else(|err| {
            panic!("{origin}:{line_no}: invalid unsigned integer `{value}` for `{key}`: {err}")
        });
        *census.field_mut(key, origin, line_no) = parsed;
    }
    for &required in REQUIRED_KEYS {
        assert!(
            seen.contains(required),
            "{origin}: missing required baseline key `{required}`"
        );
    }
    census
}

fn pins_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/engine/land_mana_tests/population/pins")
}

/// Loads `pins/baseline.tsv` and sums every sorted `pins/deltas/*.tsv` file.
pub(super) fn load_other_permanent_census() -> OtherPermanentCensus {
    load_from_dir(&pins_dir())
}

pub(super) fn load_from_dir(dir: &Path) -> OtherPermanentCensus {
    let baseline_path = dir.join("baseline.tsv");
    let baseline_text = fs::read_to_string(&baseline_path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", baseline_path.display()));
    let mut census = parse_baseline_str(&baseline_text, &baseline_path.display().to_string());

    let deltas_dir = dir.join("deltas");
    if deltas_dir.is_dir() {
        let mut delta_paths: Vec<PathBuf> = fs::read_dir(&deltas_dir)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", deltas_dir.display()))
            .map(|entry| {
                entry
                    .unwrap_or_else(|err| {
                        panic!("failed to inspect entry in {}: {err}", deltas_dir.display())
                    })
                    .path()
            })
            .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "tsv"))
            .collect();
        delta_paths.sort();
        for path in delta_paths {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
            census.apply_delta_str(&text, &path.display().to_string());
        }
    }

    census
}
