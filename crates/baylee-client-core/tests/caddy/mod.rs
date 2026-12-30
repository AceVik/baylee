//! Reading the snippets under `scripts/server/` that serve the browser client.
use std::path::{Path, PathBuf};

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A snippet without its comments: `#` to the end of a line.
pub fn directives(snippet: &str) -> String {
    std::fs::read_to_string(repo().join("scripts/server").join(snippet))
        .expect(snippet)
        .lines()
        .map(|line| line.split('#').next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Its policy's directives, by name.
pub fn policy(snippet: &str) -> Vec<(String, Vec<String>)> {
    let text = directives(snippet);
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("Content-Security-Policy"))
        .expect("a Content-Security-Policy header");
    let value = line
        .split_once('"')
        .and_then(|(_, rest)| rest.rsplit_once('"'))
        .map(|(value, _)| value)
        .expect("a quoted policy");
    value
        .split(';')
        .filter_map(|d| {
            let mut words = d.split_whitespace().map(str::to_string);
            Some((words.next()?, words.collect()))
        })
        .collect()
}

/// What one directive of it allows.
pub fn sources(snippet: &str, name: &str) -> Vec<String> {
    policy(snippet)
        .into_iter()
        .find(|(n, _)| n == name)
        .map_or_else(|| panic!("no {name} in the policy"), |(_, s)| s)
}
