//! Additive TSV pin loader for the activation-reader census.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Expected `(read, of)` activation-reader census totals.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct ActivationCensusPin {
    pub(super) read: usize,
    pub(super) of: usize,
}

impl ActivationCensusPin {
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
                "{origin}:{line_no}: duplicate activation census delta key `{key}`"
            );
            let delta: i64 = value.parse().unwrap_or_else(|err| {
                panic!("{origin}:{line_no}: invalid signed integer `{value}` for `{key}`: {err}")
            });
            let slot = match key {
                "read" => &mut self.read,
                "of" => &mut self.of,
                other => panic!("{origin}:{line_no}: unknown activation census pin key `{other}`"),
            };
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

pub(super) fn parse_baseline_str(content: &str, origin: &str) -> ActivationCensusPin {
    let mut pin = ActivationCensusPin::default();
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
        match key {
            "read" => pin.read = parsed,
            "of" => pin.of = parsed,
            other => panic!("{origin}:{line_no}: unknown activation census baseline key `{other}`"),
        }
    }
    for required in ["read", "of"] {
        assert!(
            seen.contains(required),
            "{origin}: missing required activation census baseline key `{required}`"
        );
    }
    pin
}

fn pins_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/worth_tests/activation_census/pins")
}

/// Loads `pins/baseline.tsv` and sums every sorted `pins/deltas/*.tsv` file.
pub(super) fn load() -> ActivationCensusPin {
    let dir = pins_dir();
    let baseline_path = dir.join("baseline.tsv");
    let baseline_text = fs::read_to_string(&baseline_path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", baseline_path.display()));
    let mut pin = parse_baseline_str(&baseline_text, &baseline_path.display().to_string());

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
            pin.apply_delta_str(&text, &path.display().to_string());
        }
    }

    pin
}
