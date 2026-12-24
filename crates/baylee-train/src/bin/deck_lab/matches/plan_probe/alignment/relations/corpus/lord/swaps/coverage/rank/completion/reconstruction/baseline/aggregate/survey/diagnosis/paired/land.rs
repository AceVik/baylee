//! Descriptive follow-up on the original frozen land transcript. No
//! deck access, scoring, training, or resampling of diagnosis families.
use super::{Result, Summary, TIE, ensure, summarize};
use anyhow::Context as _;
use sha2::{Digest, Sha256};

const PIN: &str = "73e75613a44aea7915f5d6877f56c29242e8f72b0d32254978a07bb4a7b80acf";
type Scores = [f64; 3];

fn summarize_metric(
    rows: &[Scores],
    expected: Scores,
    delta: f64,
    higher_is_better: bool,
) -> Result<Summary> {
    ensure!(!rows.is_empty());
    let n = f64::from(u32::try_from(rows.len())?);
    for (i, pin) in expected.iter().enumerate() {
        let mean = rows.iter().map(|r| r[i]).sum::<f64>() / n;
        ensure!((mean - pin).abs() <= TIE, "family mean drift");
    }
    let changes = rows.iter().map(|r| r[2] - r[1]).collect::<Vec<_>>();
    let mut result = summarize(&changes)?;
    ensure!((result.mean - delta).abs() <= TIE, "paired delta drift");
    // All differences retain the sign of both minus remaining. The
    // existing summary counts lower loss as better, higher hit rate wins.
    if higher_is_better {
        std::mem::swap(&mut result.better, &mut result.worse);
    }
    Ok(result)
}

fn split<'a>(line: &'a str, sep: &str) -> Result<(&'a str, &'a str)> {
    line.split_once(sep).context("missing transcript delimiter")
}

fn group(lines: &mut std::str::Lines<'_>, name: &str, n: usize) -> Result<[Summary; 2]> {
    let line = lines.next().context("missing group header")?;
    let (label, rest) = split(line, " nll=")?;
    ensure!(
        label.starts_with(&format!("land {name} support=(")) && label.ends_with(&format!(", {n})"))
    );
    let (loss, rest) = split(rest, " delta_nll=")?;
    let (dl, rest) = split(rest, " top1=")?;
    let (hit, dh) = split(rest, " delta_top1=")?;
    let mut losses = Vec::new();
    let mut hits = Vec::new();
    for i in 0..n {
        let row = lines.next().context("missing family")?;
        let (key, values) = split(row, " nll=")?;
        ensure!(key == format!("family {name} {i}"), "family order drift");
        let (a, b) = split(values, " top1=")?;
        losses.push(serde_json::from_str::<Scores>(a)?);
        hits.push(serde_json::from_str::<Scores>(b)?);
    }
    Ok([
        summarize_metric(&losses, serde_json::from_str(loss)?, dl.parse()?, false)?,
        summarize_metric(&hits, serde_json::from_str(hit)?, dh.parse()?, true)?,
    ])
}

#[test]
fn hit_direction_does_not_invert_the_reported_delta() -> Result<()> {
    let rows = [[0.2, 0.3, 0.6], [0.2, 0.5, 0.5]];
    let expected = [0.2, 0.4, 0.55];
    let hit = summarize_metric(&rows, expected, 0.15, true)?;
    let loss = summarize_metric(&rows, expected, 0.15, false)?;
    assert_eq!((hit.better, hit.tied, hit.worse), (1, 1, 0));
    assert_eq!((loss.better, loss.tied, loss.worse), (0, 1, 1));
    assert_eq!(hit.leave_one_out, Some((0.0, 0.3)));
    assert!((hit.mean - 0.15).abs() <= TIE && (hit.median - loss.median).abs() <= TIE);
    assert!(summarize_metric(&rows, expected, -0.15, true).is_err());
    assert!(summarize_metric(&rows, [0.1, 0.4, 0.55], 0.15, true).is_err());
    Ok(())
}

#[test]
#[ignore = "reads only the private, hash-pinned land diagnosis log from e8396b162e"]
fn paired_land_transcript() -> Result<()> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/deck-research/land-diagnosis-01-e8396b162e.log");
    let bytes = std::fs::read(file)?;
    ensure!(
        baylee_train_ops::files::hex(&Sha256::digest(&bytes)) == PIN,
        "unexpected land transcript"
    );
    let raw = std::str::from_utf8(&bytes)?;
    let (_, body) = split(
        raw,
        "diagnostic methods: uniform remaining both. delta=both-remaining\n",
    )?;
    let mut lines = body.lines();
    for (name, n) in [
        ("all", 124),
        ("commander", 31),
        ("constructed", 81),
        ("highlander", 12),
    ] {
        let summaries = group(&mut lines, name, n)?;
        for (metric, s) in ["nll", "top1"].into_iter().zip(summaries) {
            let (low, high) = s.leave_one_out.context("no leave-one-out range")?;
            println!(
                "land paired {name} {metric} better={} tied={} worse={} mean={:.12} median={:.12} leave_one_out=[{low:.12},{high:.12}]",
                s.better, s.tied, s.worse, s.mean, s.median
            );
        }
    }
    ensure!(lines.next() == Some("land starter_limited support=(0, 0, 0) no_score"));
    Ok(())
}
