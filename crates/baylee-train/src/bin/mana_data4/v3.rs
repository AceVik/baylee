//! `mana4-shard-v3` shards and `BMN2` / `BMN3` nets: verification, the G1 judge on the v3 labels,
//! and the train/serve gap of the inputs a v3 net reads.
//!
//! `check3` reads every row of the shards, checks each shard against its header (format, row
//! size, SHA-256) and each row's v3 labels against its own resolved fields
//! (`baylee_mana_net::shape3::check_labels`). With nets it judges them on the **v3 labels**,
//! the rule `check2` and the census use: a pick is an error when the greatest `(M, F)` ties
//! include a dominated candidate. A `BMN2` net reads the v2 prefix (the C1 net's reading, the
//! reference); a `BMN3` net is judged twice, on the serve inputs (what a client can compute)
//! and on the census inputs (what the fork that resolved the spell found), and the difference
//! is the train/serve gap. The rows are counted in groups: resolved rows (the headline),
//! FALLBACK rows (their labels are the pre-resolution vector) and, of the resolved ones, by
//! where the spell is cast from.
//!
//! Without nets it measures the inputs themselves (`input_gap`): how often the static mana left
//! is the fork's, how often riders and mana later differ between the candidates of a row, and
//! how many rows have a different dominated set when the labels are computed from the serve
//! vector alone.
use std::path::{Path, PathBuf};

use anyhow::{Context as _, ensure};
use baylee_mana_net::net2::{self, Score};
use baylee_mana_net::net3;
use baylee_mana_net::shape2::{CANDIDATES, FLAG_PLANNER, FLAG_PRESENT, VECTOR, at};
use baylee_mana_net::shape3::{self, ROW_BYTES, VECTOR3, extra as slot_at};
use rayon::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const GROUPS: [&str; 8] = [
    "all",
    "resolved",
    "fallback",
    "hand",
    "command",
    "graveyard",
    "exile",
    "other",
];

/// Open rows and errors of one reading, per group.
#[derive(Default, Clone)]
struct Judged {
    open: [u64; GROUPS.len()],
    worst: [u64; GROUPS.len()],
    first: [u64; GROUPS.len()],
    planner: [u64; GROUPS.len()],
}

impl Judged {
    fn add(&mut self, other: &Self) {
        for at in 0..GROUPS.len() {
            self.open[at] += other.open[at];
            self.worst[at] += other.worst[at];
            self.first[at] += other.first[at];
            self.planner[at] += other.planner[at];
        }
    }

    /// The groups a row belongs to: all, fallback or resolved, and for a resolved one its source.
    fn groups(row: &[u8]) -> impl Iterator<Item = usize> {
        let fallback = shape3::fell_back(row);
        let source = usize::from(shape3::source(row)).min(4);
        [0, if fallback { 2 } else { 1 }]
            .into_iter()
            .chain((!fallback).then_some(3 + source))
    }

    fn row(&mut self, row: &[u8], pick: &Pick) {
        let dominated = |slot: usize| shape3::dominated(shape3::slot(row, slot).1);
        let present: Vec<usize> = (0..CANDIDATES)
            .filter(|&slot| shape3::slot(row, slot).0[at::FLAGS] & FLAG_PRESENT != 0)
            .collect();
        if !present.iter().any(|&slot| dominated(slot)) {
            return;
        }
        let planner_dominated = present.iter().any(|&slot| {
            shape3::slot(row, slot).0[at::FLAGS] & FLAG_PLANNER != 0 && dominated(slot)
        });
        for group in Self::groups(row) {
            self.open[group] += 1;
            self.planner[group] += u64::from(planner_dominated);
            if let Some((first, tied)) = &pick.0 {
                self.worst[group] += u64::from(tied.iter().any(|&slot| dominated(slot)));
                self.first[group] += u64::from(dominated(*first));
            }
        }
    }

    fn report(&self, with_pick: bool) -> Value {
        let mut out = serde_json::Map::new();
        for (at, name) in GROUPS.iter().enumerate() {
            let open = self.open[at];
            #[allow(clippy::cast_precision_loss, reason = "Counts far below 2^52")]
            let rate = |count: u64| count as f64 / open.max(1) as f64;
            let mut group = json!({"open": open, "planner_dominated": self.planner[at]});
            if with_pick {
                group["errors"] = json!(self.worst[at]);
                group["rate"] = json!(rate(self.worst[at]));
                group["errors_first_of_equals"] = json!(self.first[at]);
            }
            out.insert((*name).into(), group);
        }
        Value::Object(out)
    }
}

/// The slot of a pick and the slots tied with it at the greatest `(M, F)`.
struct Pick(Option<(usize, Vec<usize>)>);

fn pick_of(first: usize, scores: &[Option<Score>]) -> Pick {
    let Some(best) = scores[first] else {
        return Pick(None);
    };
    let tied = (0..scores.len())
        .filter(|&slot| scores[slot] == Some(best))
        .collect();
    Pick(Some((first, tied)))
}

/// The nets under judgement.
struct Nets<'a> {
    v2: Option<&'a net2::Net>,
    v3: Option<&'a net3::Net>,
}

/// Every reading of one directory: the nets' and the inputs'.
#[derive(Default, Clone)]
struct Tally {
    rows: u64,
    candidates: u64,
    c1: Judged,
    serve: Judged,
    census: Judged,
    labels: Judged,
    gap: Gap,
}

impl Tally {
    fn add(&mut self, other: &Self) {
        self.rows += other.rows;
        self.candidates += other.candidates;
        self.c1.add(&other.c1);
        self.serve.add(&other.serve);
        self.census.add(&other.census);
        self.labels.add(&other.labels);
        self.gap.add(&other.gap);
    }

    fn row(&mut self, row: &[u8], nets: &Nets<'_>) -> anyhow::Result<()> {
        shape3::check_labels(row).map_err(|why| anyhow::anyhow!("row {}: {why}", self.rows))?;
        self.rows += 1;
        self.candidates += shape3::candidates_of(row).count() as u64;
        self.labels.row(row, &Pick(None));
        if let Some(net) = &nets.v2
            && let Some((first, scores)) = net.row_pick(shape3::v2_row(row))
        {
            self.c1.row(row, &pick_of(first, &scores));
        }
        if let Some(net) = &nets.v3 {
            for (census, into) in [(false, &mut self.serve), (true, &mut self.census)] {
                if let Some((first, scores)) = net.row_pick(row, census) {
                    into.row(row, &pick_of(first, &scores));
                }
            }
        }
        self.gap.row(row);
        Ok(())
    }
}

/// The inputs themselves, on resolved rows.
#[derive(Default, Clone)]
struct Gap {
    resolved_rows: u64,
    candidates: u64,
    /// Candidates whose static mana left is the fork's.
    left_equal: u64,
    /// ... is lower / higher than the fork's.
    left_lower: u64,
    left_higher: u64,
    /// Rows where some candidate's fork mana left differs from its static one.
    rows_left_differs: u64,
    /// Rows where the riders (mana later) differ between the candidates.
    rows_riders_vary: u64,
    rows_future_vary: u64,
    /// Rows open under the v3 labels / under the serve vector (static left, no riders, no future).
    rows_open_v3: u64,
    rows_open_serve: u64,
    /// Rows whose dominated set is not the same under the serve vector.
    rows_dominated_set_differs: u64,
    /// Candidates dominated under the v3 labels but not under the serve vector, and the reverse.
    lost_dominated: u64,
    gained_dominated: u64,
}

impl Gap {
    fn add(&mut self, other: &Self) {
        self.resolved_rows += other.resolved_rows;
        self.candidates += other.candidates;
        self.left_equal += other.left_equal;
        self.left_lower += other.left_lower;
        self.left_higher += other.left_higher;
        self.rows_left_differs += other.rows_left_differs;
        self.rows_riders_vary += other.rows_riders_vary;
        self.rows_future_vary += other.rows_future_vary;
        self.rows_open_v3 += other.rows_open_v3;
        self.rows_open_serve += other.rows_open_serve;
        self.rows_dominated_set_differs += other.rows_dominated_set_differs;
        self.lost_dominated += other.lost_dominated;
        self.gained_dominated += other.gained_dominated;
    }

    fn row(&mut self, row: &[u8]) {
        if shape3::fell_back(row) {
            return;
        }
        let present: Vec<(&[u8], &[u8])> = shape3::candidates_of(row).collect();
        self.resolved_rows += 1;
        self.candidates += present.len() as u64;
        let mut differs = false;
        for (_, extra) in &present {
            let walk = shape3::census_inputs(extra, false).left;
            let stat = extra[slot_at::STATIC_LEFT];
            self.left_equal += u64::from(walk == stat);
            self.left_lower += u64::from(stat < walk);
            self.left_higher += u64::from(stat > walk);
            differs |= walk != stat;
        }
        self.rows_left_differs += u64::from(differs);
        let varies = |at: usize| present.iter().any(|(_, e)| e[at] != present[0].1[at]);
        self.rows_riders_vary += u64::from(varies(slot_at::RIDERS));
        self.rows_future_vary += u64::from(varies(slot_at::FUTURE));
        // The serve vector: the v3 vector with the static mana left, riders and mana later 0.
        let census: Vec<[i32; VECTOR3]> = present
            .iter()
            .map(|&(c, e)| shape3::walk_vector(c, e))
            .collect();
        let serve: Vec<[i32; VECTOR3]> = present
            .iter()
            .map(|&(c, e)| {
                let mut vector = shape3::walk_vector(c, e);
                vector[VECTOR - 2] = i32::from(e[slot_at::STATIC_LEFT]);
                vector[VECTOR] = 0;
                vector[VECTOR + 1] = 0;
                vector
            })
            .collect();
        let was = shape3::dominated_among(&census);
        let now = shape3::dominated_among(&serve);
        self.rows_open_v3 += u64::from(was.iter().any(|&d| d));
        self.rows_open_serve += u64::from(now.iter().any(|&d| d));
        self.rows_dominated_set_differs += u64::from(was != now);
        for (&a, &b) in was.iter().zip(&now) {
            self.lost_dominated += u64::from(a && !b);
            self.gained_dominated += u64::from(!a && b);
        }
    }

    #[allow(clippy::cast_precision_loss, reason = "Counts far below 2^52")]
    fn report(&self) -> Value {
        let share = |count: u64, of: u64| count as f64 / of.max(1) as f64;
        json!({
            "resolved_rows": self.resolved_rows,
            "candidates": self.candidates,
            "static_left_equals_fork_left": share(self.left_equal, self.candidates),
            "static_left_lower": share(self.left_lower, self.candidates),
            "static_left_higher": share(self.left_higher, self.candidates),
            "rows_where_static_left_differs": self.rows_left_differs,
            "rows_where_riders_vary_between_candidates": self.rows_riders_vary,
            "rows_where_mana_later_varies_between_candidates": self.rows_future_vary,
            "rows_open_under_v3_labels": self.rows_open_v3,
            "rows_open_under_the_serve_vector": self.rows_open_serve,
            "rows_whose_dominated_set_differs": self.rows_dominated_set_differs,
            "candidates_dominated_only_under_v3_labels": self.lost_dominated,
            "candidates_dominated_only_under_the_serve_vector": self.gained_dominated,
        })
    }
}

/// A shard's rows, checked against its header.
fn rows_of(shard: &Path) -> anyhow::Result<Vec<u8>> {
    let bytes = std::fs::read(shard)?;
    let header: Value = serde_json::from_slice(&std::fs::read(shard.with_extension("json"))?)?;
    ensure!(
        header["layout"]["format"] == shape3::FORMAT && header["layout"]["row_bytes"] == ROW_BYTES,
        "{}: not {} rows",
        shard.display(),
        shape3::FORMAT
    );
    ensure!(
        header["rows"].as_u64() == Some((bytes.len() / ROW_BYTES) as u64)
            && bytes.len().is_multiple_of(ROW_BYTES),
        "{}: not the rows its header names",
        shard.display()
    );
    let sha: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    ensure!(
        header["sha256"] == sha.as_str(),
        "{}: SHA-256 differs from its header",
        shard.display()
    );
    Ok(bytes)
}

fn shards_in(directory: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut open = vec![directory.to_path_buf()];
    while let Some(next) = open.pop() {
        for entry in std::fs::read_dir(&next).with_context(|| next.display().to_string())? {
            let path = entry?.path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|ext| ext == "bin")
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("shard-"))
            {
                found.push(path);
            }
        }
    }
    found.sort();
    ensure!(!found.is_empty(), "{}: no shards", directory.display());
    Ok(found)
}

pub(super) fn read_nets(
    net2_path: Option<&Path>,
    net3_path: Option<&Path>,
) -> anyhow::Result<(Option<net2::Net>, Option<net3::Net>)> {
    let v2 = net2_path
        .map(|path| {
            net2::Net::from_bytes(&std::fs::read(path)?)
                .map_err(|error| anyhow::anyhow!("{}: {error:?}", path.display()))
        })
        .transpose()?;
    let v3 = net3_path
        .map(|path| {
            net3::Net::from_bytes(&std::fs::read(path)?)
                .map_err(|error| anyhow::anyhow!("{}: {error:?}", path.display()))
        })
        .transpose()?;
    Ok((v2, v3))
}

/// Checks and judges the directories of one named set.
pub(super) fn check(
    name: &str,
    directories: &[PathBuf],
    v2: Option<&net2::Net>,
    v3: Option<&net3::Net>,
) -> anyhow::Result<Value> {
    let nets = Nets { v2, v3 };
    let mut total = Tally::default();
    let mut shards = 0;
    for directory in directories {
        for shard in shards_in(directory)? {
            shards += 1;
            let bytes = rows_of(&shard)?;
            let parts: Vec<anyhow::Result<Tally>> = bytes
                .par_chunks(ROW_BYTES * 512)
                .map(|rows| {
                    let mut part = Tally::default();
                    for row in rows.as_chunks::<ROW_BYTES>().0 {
                        part.row(row, &nets)?;
                    }
                    Ok(part)
                })
                .collect();
            for part in parts {
                total.add(&part?);
            }
        }
    }
    let mut out = json!({
        "set": name,
        "shards": shards,
        "rows": total.rows,
        "candidates_per_row": total.candidates as f64 / total.rows.max(1) as f64,
        "labels": total.labels.report(false),
        "input_gap": total.gap.report(),
        "labels_read_back_from_resolved_fields": true,
    });
    if v2.is_some() {
        out["c1_on_v2_prefix"] = total.c1.report(true);
    }
    if let Some(net) = v3 {
        out["net3"] = json!({"width": net.width(), "census_inputs": net.census_inputs(),
            "reads_planner": net.reads_planner()});
        out["net3_serve_inputs"] = total.serve.report(true);
        out["net3_census_inputs"] = total.census.report(true);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVE_NET: &[u8] =
        include_bytes!("../../../../baylee-mana-net/tests/data/v3/serve/net.bmn");
    const CENSUS_NET: &[u8] =
        include_bytes!("../../../../baylee-mana-net/tests/data/v3/census/net.bmn");
    const C1_NET: &[u8] = include_bytes!("../../../../baylee-mana-net/models/mana-v2.bmn");
    const ROWS: &[u8] = include_bytes!("../../../../baylee-mana-net/tests/data/v3/serve/rows.bin");

    fn tally(nets: &Nets<'_>) -> Tally {
        let mut tally = Tally::default();
        for row in ROWS.as_chunks::<ROW_BYTES>().0 {
            tally.row(row, nets).expect("labels read back");
        }
        tally
    }

    #[test]
    fn the_groups_of_open_rows_add_up() {
        let v2 = net2::Net::from_bytes(C1_NET).unwrap();
        let v3 = net3::Net::from_bytes(SERVE_NET).unwrap();
        let t = tally(&Nets {
            v2: Some(&v2),
            v3: Some(&v3),
        });
        for judged in [&t.labels, &t.c1, &t.serve, &t.census] {
            assert_eq!(judged.open[0], judged.open[1] + judged.open[2]);
            assert_eq!(judged.open[1], judged.open[3..].iter().sum::<u64>());
            assert!(judged.worst[0] <= judged.open[0]);
            assert!(judged.first[0] <= judged.worst[0]);
        }
        // Every reading sees the same open rows: they come from the labels.
        assert_eq!(t.c1.open, t.labels.open);
        assert_eq!(t.serve.open, t.labels.open);
        assert!(
            t.labels.open[0] > 0 && t.labels.open[2] > 0,
            "a fallback row is open"
        );
        assert_eq!(t.rows, (ROWS.len() / ROW_BYTES) as u64);
    }

    #[test]
    fn a_net_trained_on_census_inputs_reads_them_and_the_serve_reading_is_the_gap() {
        let v3 = net3::Net::from_bytes(CENSUS_NET).unwrap();
        assert!(v3.census_inputs());
        let t = tally(&Nets {
            v2: None,
            v3: Some(&v3),
        });
        // FALLBACK rows have no fork answer: both readings judge them alike.
        assert_eq!(t.serve.worst[2], t.census.worst[2]);
        assert_eq!(t.serve.open, t.census.open);
    }

    #[test]
    fn the_input_gap_counts_what_the_serve_vector_cannot_see() {
        let t = tally(&Nets { v2: None, v3: None });
        let gap = &t.gap;
        assert_eq!(
            gap.left_equal + gap.left_lower + gap.left_higher,
            gap.candidates
        );
        assert!(gap.resolved_rows > 0 && gap.rows_left_differs <= gap.resolved_rows);
        assert!(gap.rows_dominated_set_differs <= gap.resolved_rows);
        // Candidates dominated under one vector and not the other account for the differing sets.
        assert!(gap.lost_dominated + gap.gained_dominated >= gap.rows_dominated_set_differs);
    }
}
