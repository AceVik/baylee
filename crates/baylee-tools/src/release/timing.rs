//! Report elapsed workflow, queue, job and step times for one GitHub attempt.
use std::fmt::Write as _;

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use super::policy::{gh, pages};

pub(super) fn write(repository: &str, run: &str, attempt: Option<&str>) -> Result<String> {
    let (owner, name) = repository.split_once('/').context("expected OWNER/REPO")?;
    ensure!(
        valid_part(owner) && valid_part(name),
        "invalid GitHub repository"
    );
    let run: u64 = run.parse().context("invalid workflow run ID")?;
    ensure!(run > 0, "invalid workflow run ID");
    let base = format!("repos/{repository}/actions/runs/{run}");
    let attempt = match attempt {
        Some(number) => number.parse().context("invalid attempt number")?,
        None => gh(&base)?["run_attempt"]
            .as_u64()
            .context("missing workflow attempt number")?,
    };
    ensure!(attempt > 0, "invalid attempt number");
    let path = format!("{base}/attempts/{attempt}");
    let workflow = gh(&path)?;
    let jobs = pages(&mut gh, &format!("{path}/jobs"), "jobs")?;
    report(&workflow, jobs, attempt)
}

fn valid_part(value: &str) -> bool {
    !value.is_empty()
        && !matches!(value, "." | "..")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn report(workflow: &Value, mut jobs: Vec<Value>, attempt: u64) -> Result<String> {
    jobs.sort_by_cached_key(|job| std::cmp::Reverse(seconds(job, "started_at", "completed_at")));
    let mut out = String::new();
    let workflow_name = cell(&workflow["name"]);
    writeln!(out, "## {workflow_name} · attempt {attempt}")?;
    if workflow["status"] == "completed" {
        writeln!(
            out,
            "\nElapsed: {}",
            elapsed(seconds(workflow, "run_started_at", "updated_at")),
        )?;
    }
    if let Some((most, at)) = peak(&jobs, |_| true) {
        let mac = peak(&jobs, |job| {
            job["labels"].as_array().into_iter().flatten().any(|label| {
                label
                    .as_str()
                    .is_some_and(|label| label.starts_with("macos"))
            })
        });
        writeln!(
            out,
            "\nPeak: {most} jobs at once ({:02}:{:02} UTC), {} of them on GitHub's macOS at most",
            at.hour(),
            at.minute(),
            mac.map_or(0, |(most, _)| most),
        )?;
    }
    writeln!(
        out,
        "\n| Job | Result | Queue | Runtime | Longest step |\n|---|---|---:|---:|---|"
    )?;
    for job in &jobs {
        let duration = seconds(job, "started_at", "completed_at");
        // GitHub fills started_at with created_at while the job is queued.
        let queue = match job["status"].as_str() {
            Some("in_progress" | "completed") => seconds(job, "created_at", "started_at"),
            _ => None,
        };
        let slowest = job["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|step| Some((seconds(step, "started_at", "completed_at")?, step)))
            .max_by_key(|(duration, _)| *duration);
        let step = slowest.map_or_else(
            || "–".to_owned(),
            |(duration, step)| format!("{} · {}", cell(&step["name"]), elapsed(Some(duration))),
        );
        let result = job["conclusion"]
            .as_str()
            .map_or_else(|| cell(&job["status"]), |_| cell(&job["conclusion"]));
        writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            cell(&job["name"]),
            result,
            elapsed(queue),
            elapsed(duration),
            step,
        )?;
    }
    Ok(out)
}

/// The most jobs of `jobs` that `counted` that ran at one moment, and the
/// first moment they did: what a plan's limit on concurrent jobs is held
/// against (40 on GitHub Pro, 5 of them macOS). A job that never ran, or ran
/// for no time (a skipped one), is not counted; one still running runs on; a
/// job ending the second another starts did not run beside it.
fn peak(jobs: &[Value], counted: impl Fn(&Value) -> bool) -> Option<(usize, OffsetDateTime)> {
    let time =
        |job: &Value, field: &str| OffsetDateTime::parse(job[field].as_str()?, &Rfc3339).ok();
    let mut edges = Vec::new();
    for job in jobs.iter().filter(|job| counted(job)) {
        if !matches!(job["status"].as_str(), Some("in_progress" | "completed")) {
            continue;
        }
        let Some(start) = time(job, "started_at") else {
            continue;
        };
        match time(job, "completed_at") {
            Some(end) if job["status"] == "completed" => {
                if end > start {
                    edges.push((start, true));
                    edges.push((end, false));
                }
            }
            _ => edges.push((start, true)),
        }
    }
    // An end (`false`) sorts before a start at the same second.
    edges.sort_unstable();
    let mut running = 0_usize;
    let mut most: Option<(usize, OffsetDateTime)> = None;
    for (at, starts) in edges {
        if starts {
            running += 1;
            if most.is_none_or(|(most, _)| running > most) {
                most = Some((running, at));
            }
        } else {
            running = running.saturating_sub(1);
        }
    }
    most
}

fn seconds(item: &Value, from: &str, to: &str) -> Option<u64> {
    let timestamp = |field: &str| OffsetDateTime::parse(item[field].as_str()?, &Rfc3339).ok();
    (timestamp(to)? - timestamp(from)?)
        .whole_seconds()
        .try_into()
        .ok()
}

fn elapsed(seconds: Option<u64>) -> String {
    seconds.map_or_else(
        || "–".to_owned(),
        |seconds| {
            format!(
                "{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            )
        },
    )
}

fn cell(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or("–")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "&#124;")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::report;
    use serde_json::json;

    /// Three jobs overlap from 10:05 to 10:10; the one that starts as another
    /// ends, the skipped one and the queued one add nothing; two of the three
    /// run on GitHub's macOS, the third on the owner's Mac.
    #[test]
    fn the_peak_counts_the_jobs_that_ran_at_one_moment() {
        let workflow = json!({"name": "ci", "status": "completed"});
        let job = |name: &str, label: &str, status: &str, start: &str, end: &str| {
            json!({
                "name": name,
                "labels": [label],
                "status": status,
                "conclusion": if status == "completed" { "success" } else { "" },
                "created_at": "2026-12-16T10:00:00Z",
                "started_at": format!("2026-12-16T{start}Z"),
                "completed_at": format!("2026-12-16T{end}Z"),
            })
        };
        let mut skipped = job(
            "skipped",
            "ubuntu-24.04",
            "completed",
            "10:06:00",
            "10:06:00",
        );
        skipped["conclusion"] = json!("skipped");
        let jobs = vec![
            job("a", "macos-26", "completed", "10:00:00", "10:20:00"),
            job("b", "macos-15", "completed", "10:05:00", "10:10:00"),
            job("c", "baylee-vm", "in_progress", "10:05:30", "10:05:30"),
            job(
                "after b",
                "ubuntu-24.04",
                "completed",
                "10:10:00",
                "10:12:00",
            ),
            skipped,
            job("queued", "ubuntu-24.04", "queued", "10:00:00", "10:00:00"),
        ];
        let text = report(&workflow, jobs, 1).unwrap();
        assert!(
            text.contains("Peak: 3 jobs at once (10:05 UTC), 2 of them on GitHub's macOS at most"),
            "{text}"
        );
    }

    #[test]
    fn a_queued_job_has_no_measured_queue_time_until_it_starts() {
        let workflow = json!({"name": "release", "status": "in_progress"});
        let mut job = json!({
            "name": "Intel Mac",
            "status": "queued",
            "created_at": "2026-12-01T07:10:15Z",
            "started_at": "2026-12-01T07:10:15Z",
        });
        let queued = report(&workflow, vec![job.clone()], 1).unwrap();
        assert!(queued.contains("| Intel Mac | queued | – | – | – |"));

        job["status"] = json!("in_progress");
        job["started_at"] = json!("2026-12-01T08:13:52Z");
        let started = report(&workflow, vec![job], 1).unwrap();
        assert!(started.contains("| Intel Mac | in_progress | 01:03:37 | – | – |"));
    }
}
