//! The card's numbers in words: "45 of 150 MB · 3.2 MB/s · about 30 s
//! left", in each language's own decimal sign; the line of statistics under
//! the graph; how long ago the last check was; the release notes as plain
//! lines; and a failure's details as text to paste into a report.
//!
//! The time left goes in steps a reader does not see flicker: five seconds
//! under a minute, whole minutes under an hour, and "more than an hour"
//! beyond. Sizes and rates are `baylee_client_core::sizewords`.

use super::{Fetch, Progress, Retrying, Shown, UpdateNotice};
use baylee_client_core::i18n::{Lang, Phrase};
pub use baylee_client_core::sizewords::{bytes_of, rate, size};
use web_time::{Duration, SystemTime};

/// "about 30 s left", "about 3 min left", in steps that hold still.
#[must_use]
pub fn left(lang: Lang, secs: u64) -> String {
    let minutes = secs.saturating_add(30) / 60;
    match secs {
        0..=5 => Phrase::UpdateLeftMoment.text(lang).to_owned(),
        6..=57 => Phrase::UpdateLeftSeconds.fill(lang, &[&((secs + 2) / 5 * 5).to_string()]),
        _ if minutes < 60 => Phrase::UpdateLeftMinutes.fill(lang, &[&minutes.to_string()]),
        _ => Phrase::UpdateLeftHours.text(lang).to_owned(),
    }
}

/// The line under the bar while it downloads: the bytes, and once the
/// updater can say, the rate and the time left.
#[must_use]
pub fn line(lang: Lang, progress: &Progress) -> String {
    let mut parts = vec![bytes_of(lang, progress.received, progress.total)];
    if let Some(bytes) = progress.rate {
        parts.push(rate(lang, bytes));
    }
    if let Some(secs) = progress.left
        && progress.rate.is_some()
    {
        parts.push(left(lang, secs));
    }
    parts.join(" · ")
}

/// How much has arrived, in whole percent: 100 only once all of it has.
#[must_use]
pub fn percent(progress: &Progress) -> u64 {
    if progress.total == 0 || progress.received >= progress.total {
        return 100;
    }
    (progress.received.saturating_mul(100) / progress.total).min(99)
}

/// [`percent`] as the card writes it beside the stage ("45%", "45 %").
#[must_use]
pub fn percent_text(lang: Lang, progress: &Progress) -> String {
    Phrase::UpdatePercent.fill(lang, &[&percent(progress).to_string()])
}

/// The fill of the card's bar, 0 to 1: the share that has arrived.
#[must_use]
pub fn fill(progress: &Progress) -> f32 {
    if progress.total == 0 {
        return 1.0;
    }
    #[allow(clippy::cast_precision_loss)] // a share of a bar a few hundred pixels wide
    let share = progress.received as f64 / progress.total as f64;
    share.clamp(0.0, 1.0) as f32
}

/// The line under the graph while it downloads: the average and the
/// peak, the connections when more than one, and where a resumed download
/// took up again. Empty until the updater can say any of it.
#[must_use]
pub fn stats(lang: Lang, progress: &Progress) -> String {
    let mut parts = Vec::new();
    if let Some(average) = progress.average {
        parts.push(Phrase::UpdateStatAverage.fill(lang, &[&rate(lang, average)]));
    }
    if let Some(peak) = progress.peak {
        parts.push(Phrase::UpdateStatPeak.fill(lang, &[&rate(lang, peak)]));
    }
    let rates = parts.join(" · ");
    parts.clear();
    if progress.streams > 1 {
        let count = usize::from(progress.streams);
        parts.push(Phrase::UpdateStatStreams.fill_count(lang, count, &[&count.to_string()]));
    }
    if progress.reused > 0 {
        parts.push(Phrase::UpdateStatResumed.fill(lang, &[&size(lang, progress.reused)]));
    }
    let streams = parts.join(" · ");
    if rates.is_empty() {
        streams
    } else if streams.is_empty() {
        rates
    } else {
        format!("{rates}\n{streams}")
    }
}

/// "Connection trouble (HTTP 503) – retrying in 2 s, attempt 2 of 6".
#[must_use]
pub fn retrying(lang: Lang, retry: &Retrying) -> String {
    retry_in(lang, retry, retry.wait_secs.max(1))
}

pub(super) fn retry_in(lang: Lang, retry: &Retrying, seconds: u64) -> String {
    Phrase::UpdateRetrying.fill(
        lang,
        &[
            &retry.why,
            &seconds.to_string(),
            &retry.attempt.to_string(),
            &retry.of.to_string(),
        ],
    )
}

/// How long something took: "45 s", "3 min 20 s".
#[must_use]
pub fn took(lang: Lang, ms: u64) -> String {
    let secs = ms.div_ceil(1000);
    if secs < 60 {
        Phrase::UpdateTookSeconds.fill(lang, &[&secs.to_string()])
    } else {
        Phrase::UpdateTookMinutes.fill(lang, &[&(secs / 60).to_string(), &(secs % 60).to_string()])
    }
}

/// How long ago `then` was at `now`: "just now", "5 min ago", "2 h ago",
/// "3 days ago". A time in the future (a clock set back) is just now.
#[must_use]
pub fn ago(lang: Lang, then: SystemTime, now: SystemTime) -> String {
    let secs = now.duration_since(then).unwrap_or(Duration::ZERO).as_secs();
    match secs {
        0..60 => Phrase::UpdateAgoNow.text(lang).to_owned(),
        60..3_600 => Phrase::UpdateAgoMinutes.fill(lang, &[&(secs / 60).to_string()]),
        3_600..86_400 => Phrase::UpdateAgoHours.fill(lang, &[&(secs / 3_600).to_string()]),
        _ => {
            let days = usize::try_from(secs / 86_400).unwrap_or(usize::MAX);
            Phrase::UpdateAgoDays.fill_count(lang, days, &[&days.to_string()])
        }
    }
}

/// The most lines of release notes the card shows; the release page has
/// the rest.
pub const NOTES_LINES: usize = 40;

/// Release notes (GitHub Markdown) as plain lines for the card: headings
/// without their marks, list items with a bullet, links as their words,
/// emphasis and code marks dropped, HTML comments and runs of blank lines
/// gone. At most [`NOTES_LINES`], the last saying there is more.
#[must_use]
pub fn notes_lines(notes: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut in_comment = false;
    let mut in_code = false;
    for raw in notes.lines() {
        let line = raw.trim_end();
        if in_comment {
            if line.contains("-->") {
                in_comment = false;
            }
            continue;
        }
        if line.trim_start().starts_with("<!--") {
            in_comment = !line.contains("-->");
            continue;
        }
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        let text = if in_code {
            line.to_owned()
        } else {
            plain(line)
        };
        if text.trim().is_empty() {
            if lines.last().is_some_and(|last| !last.is_empty()) {
                lines.push(String::new());
            }
            continue;
        }
        lines.push(text);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    if lines.len() > NOTES_LINES {
        lines.truncate(NOTES_LINES - 1);
        lines.push("…".to_owned());
    }
    lines
}

/// One line of Markdown as plain text.
fn plain(line: &str) -> String {
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    let (lead, rest) = if let Some(rest) = trimmed.strip_prefix('#') {
        ("", rest.trim_start_matches('#').trim_start())
    } else if let Some(rest) = trimmed
        .strip_prefix("- [ ] ")
        .or_else(|| trimmed.strip_prefix("- [x] "))
        .or_else(|| trimmed.strip_prefix("- "))
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
    {
        (if indent >= 2 { "  ◦ " } else { "• " }, rest)
    } else if let Some(rest) = trimmed.strip_prefix("> ") {
        ("", rest)
    } else {
        ("", trimmed)
    };
    let mut out = String::with_capacity(rest.len() + lead.len());
    out.push_str(lead);
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // A link or an image: its words, not its address.
            '!' if chars.peek() == Some(&'[') => {}
            '[' => {
                let mut words = String::new();
                let mut closed = false;
                for c in chars.by_ref() {
                    if c == ']' {
                        closed = true;
                        break;
                    }
                    words.push(c);
                }
                if closed && chars.peek() == Some(&'(') {
                    for c in chars.by_ref() {
                        if c == ')' {
                            break;
                        }
                    }
                }
                out.push_str(&words);
            }
            '*' | '_' | '`' => {}
            c => out.push(c),
        }
    }
    out
}

/// The failure's details, as plain text to paste into a report: no
/// address, no header, nothing about the player but the version and the
/// system it runs on.
#[must_use]
pub fn diagnostics(notice: &UpdateNotice, now: SystemTime) -> String {
    let lang = Lang::En;
    let mut lines = vec!["Baylee update details".to_owned()];
    let to = notice
        .shown
        .as_ref()
        .map(Shown::version)
        .or(notice.offered.as_ref().map(|o| o.version.as_str()))
        .unwrap_or("?");
    lines.push(format!("Version: {} -> {to}", notice.running()));
    if let Some(offered) = &notice.offered {
        if !offered.target.is_empty() {
            lines.push(format!("Target: {}", offered.target));
        }
        if let Some(asset) = &offered.asset {
            let bytes = offered
                .size
                .map_or_default(|bytes| format!(" ({bytes} bytes)"));
            lines.push(format!("Archive: {asset}{bytes}"));
        }
    }
    let state = match &notice.shown {
        Some(Shown::Failed { reason, .. }) => format!("failed: {reason}"),
        Some(Shown::Fetching { stage, .. }) => match stage {
            Fetch::Downloading => "downloading",
            Fetch::Paused => "paused",
            Fetch::Verifying => "verifying",
            Fetch::Unpacking => "unpacking",
        }
        .to_owned(),
        Some(Shown::Ready { .. }) if notice.waits => "ready, waiting for a game".to_owned(),
        Some(Shown::Ready { .. }) => "ready".to_owned(),
        Some(Shown::Available { why, .. }) => format!("available ({why:?})"),
        Some(Shown::Updated { .. }) => "updated".to_owned(),
        None => "nothing to say".to_owned(),
    };
    lines.push(format!("State: {state}"));
    if let Some(reading) = notice.reading() {
        let mut said = vec![bytes_of(lang, reading.received, reading.total)];
        said.extend(reading.average.map(|r| format!("avg {}", rate(lang, r))));
        said.extend(reading.peak.map(|r| format!("peak {}", rate(lang, r))));
        if reading.elapsed_ms > 0 {
            said.push(format!("in {}", took(lang, reading.elapsed_ms)));
        }
        said.push(format!("{} connection(s)", reading.streams.max(1)));
        if reading.reused > 0 {
            said.push(format!("resumed at {}", size(lang, reading.reused)));
        }
        said.push(format!("{} retries", reading.retries));
        lines.push(format!("Download: {}", said.join(", ")));
    }
    if let Some(retry) = &notice.retry {
        lines.push(format!(
            "Retrying: attempt {} of {} ({})",
            retry.attempt, retry.of, retry.why
        ));
    }
    if let Some(checked) = notice.checked {
        lines.push(format!("Last checked: {}", ago(lang, checked, now)));
    }
    lines.push(format!(
        "Build: {} {} ({})",
        baylee_build::VERSION,
        baylee_build::TARGET,
        baylee_build::COMMIT
    ));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(received: u64, total: u64, rate: Option<u64>, left: Option<u64>) -> Progress {
        Progress {
            received,
            total,
            rate,
            left,
            ..Progress::default()
        }
    }

    /// The owner's example, in both languages.
    #[test]
    fn the_line_reads_as_the_owner_wrote_it() {
        let p = reading(45_300_000, 150_000_000, Some(3_200_000), Some(33));
        assert_eq!(
            line(Lang::En, &p),
            "45 of 150 MB · 3.2 MB/s · about 35 s left"
        );
        assert_eq!(
            line(Lang::De, &p),
            "45 von 150 MB · 3,2 MB/s · noch etwa 35 s"
        );
    }

    /// Until the updater can say a rate, the line has only the bytes.
    #[test]
    fn without_a_rate_only_the_bytes_are_said() {
        let p = reading(0, 150_000_000, None, None);
        assert_eq!(line(Lang::En, &p), "0 of 150 MB");
        assert_eq!(percent(&p), 0);
    }

    /// What has arrived rounds down and never reads the whole before it is;
    /// a small download is said in tenths, a tiny one in kilobytes.
    #[test]
    fn sizes_round_so_the_line_never_runs_ahead() {
        assert_eq!(
            bytes_of(Lang::En, 149_999_999, 150_000_000),
            "149 of 150 MB"
        );
        assert_eq!(bytes_of(Lang::En, 4_560_000, 8_250_000), "4.5 of 8.3 MB");
        assert_eq!(bytes_of(Lang::De, 4_560_000, 8_250_000), "4,5 von 8,3 MB");
        assert_eq!(bytes_of(Lang::En, 1_500, 9_000), "1 of 9 kB");
        assert_eq!(rate(Lang::En, 850_000), "850 kB/s");
        assert_eq!(rate(Lang::En, 12_400_000), "12 MB/s");
        assert_eq!(rate(Lang::De, 1_050_000), "1,1 MB/s");
        let almost = reading(149_999_999, 150_000_000, None, None);
        assert_eq!(percent(&almost), 99, "100 only when whole");
        assert_eq!(percent(&reading(150_000_000, 150_000_000, None, None)), 100);
        assert_eq!(percent_text(Lang::En, &almost), "99%");
        assert_eq!(percent_text(Lang::De, &almost), "99\u{a0}%");
    }

    /// The time left steps: a moment, five seconds, whole minutes, and
    /// more than an hour; it never says "0".
    #[test]
    fn the_time_left_goes_in_steps() {
        let said = |secs| left(Lang::En, secs);
        assert_eq!(said(0), "a few seconds left");
        assert_eq!(said(5), "a few seconds left");
        assert_eq!(said(6), "about 5 s left");
        assert_eq!(said(33), "about 35 s left");
        assert_eq!(said(57), "about 55 s left");
        assert_eq!(said(58), "about 1 min left");
        assert_eq!(said(200), "about 3 min left");
        assert_eq!(said(3_569), "about 59 min left");
        assert_eq!(said(3_570), "more than an hour left");
        assert_eq!(left(Lang::De, 200), "noch etwa 3 min");
    }

    #[test]
    fn the_bar_fills_with_what_has_arrived() {
        assert!((fill(&reading(75, 300, None, None)) - 0.25).abs() < 1e-6);
        assert!((fill(&reading(400, 300, None, None)) - 1.0).abs() < 1e-6);
        assert!((fill(&reading(0, 0, None, None)) - 1.0).abs() < 1e-6);
    }

    /// The statistics say only what the updater knows, the connections
    /// only when there are several.
    #[test]
    fn the_statistics_say_what_is_known() {
        let mut p = reading(45_000_000, 150_000_000, Some(3_200_000), Some(33));
        assert_eq!(stats(Lang::En, &p), "");
        p.average = Some(3_000_000);
        p.peak = Some(4_100_000);
        p.streams = 1;
        assert_eq!(stats(Lang::En, &p), "avg 3.0 MB/s · peak 4.1 MB/s");
        p.streams = 4;
        p.reused = 40_000_000;
        assert_eq!(
            stats(Lang::En, &p),
            "avg 3.0 MB/s · peak 4.1 MB/s\n4 connections · resumed at 40 MB"
        );
        assert_eq!(
            stats(Lang::De, &p),
            "Ø 3,0 MB/s · Spitze 4,1 MB/s\n4 Verbindungen · fortgesetzt bei 40 MB"
        );
    }

    #[test]
    fn a_retry_says_why_when_and_which() {
        let retry = Retrying {
            attempt: 2,
            of: 6,
            wait_secs: 0,
            why: "HTTP 503".into(),
            at: 0,
        };
        assert_eq!(
            retrying(Lang::En, &retry),
            "Connection trouble (HTTP 503) – retrying in 1 s, attempt 2 of 6"
        );
    }

    #[test]
    fn times_read_as_a_person_says_them() {
        assert_eq!(took(Lang::En, 44_100), "45 s");
        assert_eq!(took(Lang::En, 200_000), "3 min 20 s");
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let ago_en = |secs| ago(Lang::En, now - Duration::from_secs(secs), now);
        assert_eq!(ago_en(5), "just now");
        assert_eq!(ago_en(300), "5 min ago");
        assert_eq!(ago_en(7_300), "2 h ago");
        assert_eq!(ago_en(86_400), "1 day ago");
        assert_eq!(ago_en(3 * 86_400), "3 days ago");
        assert_eq!(
            ago(Lang::De, now - Duration::from_secs(300), now),
            "vor 5 min"
        );
        // A clock set back is no time at all.
        assert_eq!(
            ago(Lang::En, now + Duration::from_secs(60), now),
            "just now"
        );
    }

    /// The release notes read as plain lines: no marks, no addresses.
    #[test]
    fn release_notes_read_as_plain_lines() {
        let notes = "## What's new\n\n<!-- hidden -->\n- **Resumable** downloads ([#12](https://x.test/12))\n  - nested `code`\n* Faster unzip\n\n\n\n![shot](https://x.test/a.png)\n> quoted";
        assert_eq!(
            notes_lines(notes),
            [
                "What's new",
                "",
                "• Resumable downloads (#12)",
                "  ◦ nested code",
                "• Faster unzip",
                "",
                "shot",
                "quoted"
            ]
        );
        let long = "- line\n".repeat(100);
        let lines = notes_lines(&long);
        assert_eq!(lines.len(), NOTES_LINES);
        assert_eq!(lines.last().map(String::as_str), Some("…"));
    }

    /// The details to copy name the versions, the archive and how the
    /// download went, and never an address.
    #[test]
    fn the_details_to_copy_say_what_a_report_needs() {
        let notice = UpdateNotice {
            shown: Some(Shown::Failed {
                version: "0.2.5".into(),
                page: "https://github.com/AceVik/baylee/releases/tag/v0.2.5".into(),
                reason: "HTTP 503 (tried 6 times)".into(),
                fault: super::super::Fault::Server,
            }),
            current: "0.2.4".into(),
            offered: Some(super::super::Offered {
                version: "0.2.5".into(),
                target: "x86_64-unknown-linux-gnu".into(),
                asset: Some("baylee-client-0.2.5-x86_64-unknown-linux-gnu.tar.gz".into()),
                size: Some(150_000_000),
                ..super::super::Offered::default()
            }),
            last: Some(Progress {
                received: 45_000_000,
                total: 150_000_000,
                average: Some(3_000_000),
                streams: 4,
                retries: 6,
                elapsed_ms: 15_000,
                ..Progress::default()
            }),
            ..UpdateNotice::default()
        };
        let text = diagnostics(&notice, SystemTime::now());
        for wanted in [
            "Version: 0.2.4 -> 0.2.5",
            "Target: x86_64-unknown-linux-gnu",
            "Archive: baylee-client-0.2.5-x86_64-unknown-linux-gnu.tar.gz (150000000 bytes)",
            "State: failed: HTTP 503 (tried 6 times)",
            "Download: 45 of 150 MB, avg 3.0 MB/s, in 15 s, 4 connection(s), 6 retries",
        ] {
            assert!(text.contains(wanted), "{wanted}: {text}");
        }
        assert!(!text.contains("http"), "no address: {text}");
    }
}
