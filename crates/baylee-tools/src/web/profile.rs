//! Where the page's main thread spends its time: the browser's own sampling,
//! read as what each function costs and what the longest stretches of work
//! were made of. A build that keeps its names says which functions
//! (`docs/dev-tools.md`).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use anyhow::{Context, Result};
use serde_json::Value;

/// How many functions, stretches and steps of a stretch are listed.
const FUNCTIONS: usize = 40;
const STRETCHES: usize = 6;
const STEPS: usize = 60;

/// A profile as the browser hands it over: a tree of calls, and which of its
/// nodes each sample was in.
struct Tree {
    name: Vec<String>,
    parent: Vec<Option<usize>>,
    /// The node of each sample, and the milliseconds up to the next.
    samples: Vec<(usize, f64)>,
}

/// The main thread was busy from `from` for `ms`.
struct Stretch {
    from: f64,
    ms: f64,
    samples: std::ops::Range<usize>,
}

impl Tree {
    fn read(profile: &Value) -> Result<Self> {
        let nodes = profile["nodes"].as_array().context("a profile's nodes")?;
        let index: HashMap<u64, usize> = nodes
            .iter()
            .enumerate()
            .filter_map(|(i, node)| Some((node["id"].as_u64()?, i)))
            .collect();
        let mut parent = vec![None; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            for child in node["children"].as_array().into_iter().flatten() {
                if let Some(&child) = child.as_u64().and_then(|id| index.get(&id)) {
                    parent[child] = Some(i);
                }
            }
        }
        let name = nodes
            .iter()
            .map(|node| short(node["callFrame"]["functionName"].as_str().unwrap_or("?")))
            .collect();
        let samples = profile["samples"].as_array().context("its samples")?;
        // Each delta is the time since the sample before it.
        let deltas = profile["timeDeltas"].as_array().context("its times")?;
        let samples = samples
            .iter()
            .enumerate()
            .filter_map(|(i, id)| {
                let node = *index.get(&id.as_u64()?)?;
                let lasts = deltas.get(i + 1).and_then(Value::as_f64).unwrap_or(0.0);
                Some((node, lasts.max(0.0) / 1000.0))
            })
            .collect();
        Ok(Self {
            name,
            parent,
            samples,
        })
    }

    /// Root first.
    fn path(&self, node: usize) -> Vec<usize> {
        let mut path: Vec<_> =
            std::iter::successors(Some(node), |&node| self.parent[node]).collect();
        path.reverse();
        path
    }

    fn rests(&self, node: usize) -> bool {
        matches!(self.name[node].as_str(), "(idle)" | "(program)" | "(root)")
    }

    /// Milliseconds in each function itself, the most first.
    fn costs(&self) -> Vec<(&str, f64)> {
        let mut of: HashMap<&str, f64> = HashMap::new();
        for &(node, ms) in &self.samples {
            if !self.rests(node) {
                *of.entry(&self.name[node]).or_default() += ms;
            }
        }
        let mut of: Vec<_> = of.into_iter().collect();
        of.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        of
    }

    /// Milliseconds in each function with all it calls, the most first; a
    /// function that calls itself counts once.
    fn whole_costs(&self) -> Vec<(&str, f64)> {
        let mut at: HashMap<usize, f64> = HashMap::new();
        for &(node, ms) in &self.samples {
            if !self.rests(node) {
                *at.entry(node).or_default() += ms;
            }
        }
        let mut of: HashMap<&str, f64> = HashMap::new();
        for (node, ms) in at {
            let names: HashSet<&str> = self
                .path(node)
                .into_iter()
                .filter(|&node| self.parent[node].is_some())
                .map(|node| self.name[node].as_str())
                .collect();
            for name in names {
                *of.entry(name).or_default() += ms;
            }
        }
        let mut of: Vec<_> = of.into_iter().collect();
        of.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        of
    }

    /// The stretches of work without a rest, the longest first.
    fn stretches(&self) -> Vec<Stretch> {
        let (mut found, mut at, mut open) = (Vec::<Stretch>::new(), 0.0, false);
        for (i, &(node, ms)) in self.samples.iter().enumerate() {
            if self.rests(node) {
                open = false;
            } else if open && let Some(last) = found.last_mut() {
                last.ms += ms;
                last.samples.end = i + 1;
            } else {
                open = true;
                found.push(Stretch {
                    from: at,
                    ms,
                    samples: i..i + 1,
                });
            }
            at += ms;
        }
        found.sort_by(|a, b| b.ms.total_cmp(&a.ms));
        found
    }

    /// The calls a stretch was made of, as a tree: every one that took a
    /// twentieth of it, under its caller.
    fn made_of(&self, stretch: &Stretch) -> String {
        let mut within: HashMap<usize, f64> = HashMap::new();
        for &(node, ms) in &self.samples[stretch.samples.clone()] {
            for node in self.path(node) {
                *within.entry(node).or_default() += ms;
            }
        }
        let mut calls: Vec<_> = within
            .iter()
            .filter(|&(&node, &ms)| ms * 20.0 >= stretch.ms && self.parent[node].is_some())
            .map(|(&node, &ms)| (self.path(node), node, ms))
            .collect();
        calls.sort_by(|a, b| a.0.cmp(&b.0));
        let mut said = String::new();
        for (path, node, ms) in calls.iter().take(STEPS) {
            // A step that is all of its caller's time says nothing new.
            let caller = self.parent[*node].and_then(|caller| within.get(&caller));
            let whole = caller.is_some_and(|caller| ms * 1.02 >= *caller);
            let leaf = !calls
                .iter()
                .any(|(_, other, _)| self.parent[*other] == Some(*node));
            if whole && !leaf {
                continue;
            }
            let _ = writeln!(
                said,
                "{:depth$}{ms:.1} {}",
                "",
                self.name[*node],
                depth = path.len()
            );
        }
        said
    }
}

/// A Rust path without its hashes, and a system by its own name instead of
/// the parameters it takes.
fn short(name: &str) -> String {
    if name.is_empty() {
        return "(no name)".into();
    }
    let name = name
        .rsplit_once("::h")
        .filter(|(_, hash)| hash.len() == 16)
        .map_or(name, |(name, _)| name);
    // `bevy_ecs[be309934b75085fa]::…`
    let mut plain = String::with_capacity(name.len());
    let mut rest = name;
    while let Some((before, after)) = rest.split_once('[') {
        plain.push_str(before);
        match after.split_once(']') {
            Some((hash, after))
                if hash.len() >= 12 && hash.bytes().all(|b| b.is_ascii_hexdigit()) =>
            {
                rest = after;
            }
            _ => {
                plain.push('[');
                rest = after;
            }
        }
    }
    plain.push_str(rest);
    let name = system(&plain).unwrap_or(&plain);
    name.chars().take(160).collect()
}

/// The function a `FunctionSystem<its signature, in, out, function>` runs.
fn system(name: &str) -> Option<&str> {
    let (_, types) = name.split_once("FunctionSystem<")?;
    let (mut depth, mut last, mut before) = (0_u32, 0, ' ');
    for (at, c) in types.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' if before == '-' => {}
            '>' if depth == 0 => return Some(types[last..at].trim()),
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => last = at + 1,
            _ => {}
        }
        before = c;
    }
    None
}

/// The profile in words.
pub(super) fn read(profile: &Value) -> Result<String> {
    let tree = Tree::read(profile)?;
    let costs = tree.costs();
    let busy: f64 = costs.iter().map(|(_, ms)| ms).sum();
    let all: f64 = tree.samples.iter().map(|(_, ms)| ms).sum();
    let mut said = format!("busy {busy:.0} of {all:.0} ms\n");
    for (name, ms) in costs.iter().take(FUNCTIONS) {
        let _ = writeln!(said, "{ms:8.1} {name}");
    }
    said.push_str("with all they call\n");
    for (name, ms) in tree.whole_costs().iter().take(FUNCTIONS * 2) {
        let _ = writeln!(said, "{ms:8.1} {name}");
    }
    for stretch in tree.stretches().iter().take(STRETCHES) {
        let _ = writeln!(said, "-- {:.1} ms at {:.0}", stretch.ms, stretch.from);
        said.push_str(&tree.made_of(stretch));
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(id: u32, name: &str, children: &[u32]) -> Value {
        json!({"id": id, "callFrame": {"functionName": name}, "children": children})
    }

    #[test]
    fn a_system_goes_by_its_own_name() {
        let name = "<bevy_ecs[be309934b75085fa]::system::function_system::FunctionSystem<\
                    fn(bevy_ecs[be309934b75085fa]::Res<app[0123456789abcdef]::A>, [u8; 4]) -> (), (), (), \
                    app[0123456789abcdef]::draw> as bevy_ecs[be309934b75085fa]::System>::run";
        assert_eq!(short(name), "app::draw");
        assert_eq!(
            short("app[0123456789abcdef]::<[u8; 4]>::f"),
            "app::<[u8; 4]>::f"
        );
    }

    #[test]
    fn a_profile_says_what_the_longest_stretch_was_made_of() {
        let profile = json!({
            "nodes": [
                node(1, "(root)", &[2, 3]),
                node(2, "(idle)", &[]),
                node(3, "frame", &[4, 5]),
                node(4, "app::draw::h0123456789abcdef", &[]),
                node(5, "decode", &[]),
            ],
            // A frame of 3 ms, a rest, and one of 30 of which 27 decode.
            "samples": [4, 2, 4, 5, 5, 2],
            "timeDeltas": [0, 3000, 10_000, 3000, 20_000, 7000],
        });
        let tree = Tree::read(&profile).unwrap();
        assert_eq!(tree.costs(), [("decode", 27.0), ("app::draw", 6.0)]);
        let whole = tree.whole_costs();
        assert_eq!(
            whole,
            [("frame", 33.0), ("decode", 27.0), ("app::draw", 6.0)]
        );
        let stretches = tree.stretches();
        assert_eq!(stretches.len(), 2);
        assert!((stretches[0].ms - 30.0).abs() < 1e-9);
        assert!((stretches[0].from - 13.0).abs() < 1e-9);
        let said = tree.made_of(&stretches[0]);
        // `frame` is all of it, so it is left out.
        assert_eq!(said, "   3.0 app::draw\n   27.0 decode\n");
        assert!(read(&profile).unwrap().starts_with("busy 33 of 43 ms\n"));
    }
}
