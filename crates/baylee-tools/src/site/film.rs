//! Turns one recording of the client into the files the website shows: a
//! looping AVIF and a WebP poster at 1200×703 and 640×375, a contact sheet
//! for review, and the measurements that say whether the loop is good.
//!
//! The recording is a directory of the harness's recorder
//! (`POST /recording/start`): lossless PNGs and a ledger. `ffmpeg` (with
//! SVT-AV1 and libvmaf) and `cwebp` do the pixels; they are called directly,
//! and a missing one is an error that names it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

/// The website's two sizes (`web/site/img/README.md`).
const LARGE: (u32, u32) = (1200, 703);
const SMALL: (u32, u32) = (640, 375);
/// How many frames the contact sheet shows, and in how many columns.
const SHEET: (u32, u32) = (12, 3);

#[derive(clap::Args)]
pub(super) struct Args {
    /// A recording directory (`frames.jsonl` and its PNGs).
    recording: PathBuf,
    /// The picture's name: `hero` writes `shot-hero.avif`, `.webp` and the
    /// same at `-640`.
    #[arg(long)]
    name: String,
    /// The part of each frame to use, `WIDTHxHEIGHT+LEFT+TOP` in its own
    /// pixels: the table without the hand under it.
    #[arg(long)]
    crop: Option<Crop>,
    /// Frames a second of the loop. A recording made with the game clock
    /// slowed to a fifth at 6 frames a second plays at 30.
    #[arg(long, default_value_t = 30)]
    fps: u32,
    /// The first recorded slot to use.
    #[arg(long, default_value_t = 0)]
    from: u32,
    /// How many slots to use (default: to the end).
    #[arg(long)]
    take: Option<u32>,
    /// Leave these slots out, such as the one in which a card on its way off
    /// the table stands half outside the picture.
    #[arg(long, value_delimiter = ',')]
    skip: Vec<u32>,
    /// Cross-fade the last N slots into the first N. Only over frames whose
    /// cards stand still: a fade between two positions would show a card
    /// image half transparent (`docs/legal/images.md` §3).
    #[arg(long, default_value_t = 0)]
    fade: u32,
    /// Cut hard instead, and look for the cut among the first N and the last
    /// N slots: the pair whose pictures are most alike, so that light, dial
    /// and arrows stand alike where the loop starts over.
    #[arg(long, default_value_t = 0, conflicts_with = "fade")]
    cut: u32,
    /// Kilobits a second of the large and of the small loop.
    #[arg(long, default_value_t = 500)]
    rate: u32,
    #[arg(long, default_value_t = 250)]
    small_rate: u32,
    /// The loop's frame that becomes the poster (default: its middle).
    #[arg(long)]
    poster: Option<u32>,
    /// The poster's WebP quality.
    #[arg(long, default_value_t = 80)]
    quality: u32,
    /// Where the four files go.
    #[arg(long, default_value = "web/site/img")]
    out: PathBuf,
    /// Where the lossless master, the contact sheet and the log stay.
    #[arg(long, default_value = "target/site-film")]
    work: PathBuf,
}

/// A part of the recorded frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Crop {
    width: u32,
    height: u32,
    left: u32,
    top: u32,
}

impl Crop {
    /// As ffmpeg cuts it, with the comma to the next filter.
    fn filter(self) -> String {
        format!(
            "crop={}:{}:{}:{},",
            self.width, self.height, self.left, self.top
        )
    }
}

impl std::str::FromStr for Crop {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        let mut parts = text.split(['x', '+']).map(str::parse::<u32>);
        let mut next = || {
            parts
                .next()
                .context("a crop reads WIDTHxHEIGHT+LEFT+TOP")?
                .map_err(anyhow::Error::from)
        };
        let crop = Self {
            width: next()?,
            height: next()?,
            left: next()?,
            top: next()?,
        };
        ensure!(crop.width > 0 && crop.height > 0, "an empty crop");
        Ok(crop)
    }
}

/// One slot of the loop and the PNG that fills it.
#[derive(Debug, PartialEq, Eq)]
struct Slot {
    at: u32,
    file: String,
    /// The recorder missed this slot, so the frame before it stands again.
    repeated: bool,
}

/// The slots `from..from + take` of a ledger, each missing one filled with
/// the frame before it.
fn slots(ledger: &str, from: u32, take: Option<u32>) -> Result<Vec<Slot>> {
    let mut frames = std::collections::BTreeMap::new();
    for line in ledger.lines().filter(|l| !l.trim().is_empty()) {
        let row: Value = serde_json::from_str(line)?;
        let slot = row["slot"].as_u64().context("a ledger row has a slot")?;
        let file = row["file"].as_str().context("a ledger row has a file")?;
        ensure!(
            Path::new(file).file_name().is_some_and(|n| n == file),
            "{file} is no plain file name"
        );
        frames.insert(u32::try_from(slot)?, file.to_owned());
    }
    let last = *frames.keys().next_back().context("an empty recording")?;
    let end = take.map_or(last + 1, |n| from.saturating_add(n));
    ensure!(
        from < end && end <= last + 1,
        "slots {from}..{end} of a recording that ends at {last}"
    );
    (from..end)
        .map(|slot| {
            let (held, file) = frames
                .range(..=slot)
                .next_back()
                .with_context(|| format!("nothing recorded up to slot {slot}"))?;
            Ok(Slot {
                at: slot,
                file: file.clone(),
                repeated: *held != slot,
            })
        })
        .collect()
}

/// Runs a program to its end and answers what it printed to both streams.
fn tool(program: &str, args: &[String]) -> Result<String> {
    let out = output(program, args)?;
    Ok(String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned())
}

/// Runs a program to its end; a failure carries the end of what it said.
fn output(program: &str, args: &[String]) -> Result<std::process::Output> {
    let out = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("running {program}: is it installed?"))?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = said.lines().rev().take(12).collect();
        bail!(
            "{program} failed ({}):\n{}",
            out.status,
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
    Ok(out)
}

fn ffmpeg(args: &[&str]) -> Result<String> {
    let mut all = vec!["-hide_banner".to_owned(), "-y".to_owned()];
    all.extend(args.iter().map(|a| (*a).to_owned()));
    tool("ffmpeg", &all)
}

fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .with_context(|| format!("{} is no plain path", path.display()))
}

/// The size the cut is looked for at: light and lines, no grain.
const THUMB: (usize, usize) = (300, 176);

/// The loop to cut out of `frames` grey thumbnails: the first slot among the
/// first `window`, and the slot after the last among the last `window`, whose
/// two pictures differ least. The loop then goes from one to the other as it
/// would have gone on by itself.
fn best_cut(frames: &[&[u8]], window: usize) -> (usize, usize) {
    let distance = |a: &[u8], b: &[u8]| -> u64 {
        a.iter()
            .zip(b)
            .map(|(a, b)| u64::from(a.abs_diff(*b)).pow(2))
            .sum()
    };
    let last = frames.len() - 1;
    (0..window)
        .flat_map(|start| (last + 1 - window..=last).map(move |end| (start, end)))
        .min_by_key(|&(start, end)| distance(frames[start], frames[end]))
        .unwrap_or((0, last))
}

/// Every slot of a list as one grey thumbnail after the other.
fn thumbnails(list: &Path, args: &Args) -> Result<Vec<u8>> {
    let part = args.crop.map_or_else(String::new, Crop::filter);
    let filter = format!("{part}scale={}:{}:flags=area,format=gray", THUMB.0, THUMB.1);
    let rate = args.fps.to_string();
    let words = [
        "-v",
        "error",
        "-r",
        &rate,
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
        text(list)?,
        "-vf",
        &filter,
        "-r",
        &rate,
        "-f",
        "rawvideo",
        "-",
    ];
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    Ok(output("ffmpeg", &words)?.stdout)
}

/// The filter that makes the loop: every frame scaled uniformly, its odd
/// last row or column cut, and the tail faded into the head.
fn filter(size: (u32, u32), crop: Option<Crop>, frames: u32, fade: u32, fps: u32) -> String {
    let (w, h) = size;
    let part = crop.map_or_else(String::new, Crop::filter);
    let scale = format!(
        "format=rgb24,{part}scale=w={w}:h={h}:force_original_aspect_ratio=increase:flags=lanczos,\
         crop={w}:{h}:0:0"
    );
    if fade == 0 {
        return format!("[0]{scale}");
    }
    let seconds = |n: u32| f64::from(n) / f64::from(fps);
    // The tail dissolves into the frames the loop starts over with: the body
    // begins after the head, so its last faded frame is the head's last.
    format!(
        "[0]{scale},split[a][b];[a]trim=start_frame={fade},setpts=PTS-STARTPTS[body];\
         [b]trim=end_frame={fade},setpts=PTS-STARTPTS[head];\
         [body][head]xfade=transition=fade:duration={:.6}:offset={:.6}",
        seconds(fade),
        seconds(frames - 2 * fade),
    )
}

/// A value after `key` in ffmpeg's log ("VMAF score: 96.9", "average:41.2").
fn reading(said: &str, key: &str) -> Option<f64> {
    let rest = said.rsplit_once(key)?.1;
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

struct Film<'a> {
    args: &'a Args,
    work: PathBuf,
    out: PathBuf,
    frames: u32,
}

impl Film<'_> {
    fn master(&self, list: &Path, size: (u32, u32)) -> Result<PathBuf> {
        let path = self.work.join(format!("master-{}.mkv", size.0));
        let filter = filter(
            size,
            self.args.crop,
            self.recorded(),
            self.args.fade,
            self.args.fps,
        );
        ffmpeg(&[
            "-r",
            &self.args.fps.to_string(),
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            text(list)?,
            "-filter_complex",
            &filter,
            "-c:v",
            "ffv1",
            "-pix_fmt",
            "rgb24",
            "-r",
            &self.args.fps.to_string(),
            text(&path)?,
        ])?;
        Ok(path)
    }

    const fn recorded(&self) -> u32 {
        self.frames + self.args.fade
    }

    /// One size: the loop, its poster, and a row of measurements.
    fn size(&self, list: &Path, size: (u32, u32), suffix: &str, rate: u32) -> Result<PathBuf> {
        let master = self.master(list, size)?;
        let stem = format!("shot-{}{suffix}", self.args.name);
        let avif = self.out.join(format!("{stem}.avif"));
        ffmpeg(&[
            "-i",
            text(&master)?,
            "-vf",
            "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
            "-c:v",
            "libsvtav1",
            "-preset",
            "4",
            "-b:v",
            &format!("{rate}k"),
            "-g",
            &self.frames.to_string(),
            "-svtav1-params",
            "tune=0:rc=1",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "iec61966-2-1",
            "-color_range",
            "tv",
            text(&avif)?,
        ])?;
        let poster = self.work.join(format!("poster-{}.png", size.0));
        let frame = self.args.poster.unwrap_or(self.frames / 2);
        ensure!(frame < self.frames, "the loop has no frame {frame}");
        ffmpeg(&[
            "-i",
            text(&master)?,
            "-vf",
            &format!("select=eq(n\\,{frame})"),
            "-frames:v",
            "1",
            "-update",
            "1",
            text(&poster)?,
        ])?;
        let webp = self.out.join(format!("{stem}.webp"));
        tool(
            "cwebp",
            &[
                "-quiet".to_owned(),
                "-q".to_owned(),
                self.args.quality.to_string(),
                "-m".to_owned(),
                "6".to_owned(),
                text(&poster)?.to_owned(),
                "-o".to_owned(),
                text(&webp)?.to_owned(),
            ],
        )?;
        // An animated AVIF (`avis`) holds its still first and its frames in
        // the second video stream.
        let said = ffmpeg(&[
            "-i",
            text(&avif)?,
            "-i",
            text(&master)?,
            "-filter_complex",
            &format!(
                "[0:v:1]settb=1/{fps},setpts=N,format=yuv420p[a];\
                 [1:v]settb=1/{fps},setpts=N,\
                 scale=out_color_matrix=bt709:out_range=tv,format=yuv420p[b];\
                 [a][b]libvmaf=n_threads=6",
                fps = self.args.fps,
            ),
            "-f",
            "null",
            "-",
        ])?;
        let vmaf = reading(&said, "VMAF score: ").context("no VMAF in ffmpeg's answer")?;
        let shown = reading(&said, "frame=").or_else(|| {
            let tail = said.rsplit_once("frame=")?.1.trim_start();
            tail.split_whitespace().next()?.parse().ok()
        });
        ensure!(
            shown == Some(f64::from(self.frames)),
            "{stem}.avif plays {shown:?} frames, not {}",
            self.frames
        );
        println!(
            "| `{stem}.avif` | {} ({:.1} s) | {rate} | {} B | {vmaf:.1} | {} B |",
            self.frames,
            f64::from(self.frames) / f64::from(self.args.fps),
            fs::metadata(&avif)?.len(),
            fs::metadata(&webp)?.len(),
        );
        Ok(master)
    }

    /// How far the loop's last frame is from its first, beside the mean step
    /// between two neighbours: a seam no larger than a step is not seen.
    fn seam(&self, master: &Path) -> Result<()> {
        let compare = |filter: &str| -> Result<f64> {
            let said = ffmpeg(&[
                "-i",
                text(master)?,
                "-filter_complex",
                filter,
                "-f",
                "null",
                "-",
            ])?;
            // Equal pictures read as infinite.
            Ok(reading(&said, "average:").unwrap_or(f64::INFINITY))
        };
        let last = self.frames - 1;
        let seam = compare(&format!(
            "[0]split[a][b];[a]trim=end_frame=1,setpts=0[x];\
             [b]trim=start_frame={last},setpts=0[y];[x][y]psnr"
        ))?;
        let step = compare(
            "[0]split[a][b];[a]trim=start_frame=1,setpts=N[x];[b]setpts=N[y];[x][y]psnr=shortest=1",
        )?;
        println!("seam: last to first frame {seam:.1} dB, neighbours on average {step:.1} dB");
        Ok(())
    }

    fn sheet(&self, master: &Path) -> Result<PathBuf> {
        let (count, columns) = SHEET;
        let count = count.min(self.frames);
        let every = self.frames / count;
        let path = self.work.join("sheet.png");
        ffmpeg(&[
            "-i",
            text(master)?,
            "-vf",
            &format!(
                "select=not(mod(n\\,{every})),tile={columns}x{}:padding=6:color=white",
                count.div_ceil(columns)
            ),
            "-frames:v",
            "1",
            "-update",
            "1",
            text(&path)?,
        ])?;
        Ok(path)
    }
}

/// The slots as ffmpeg's concat list reads them.
fn write_list(list: &Path, recording: &Path, slots: &[Slot], fps: u32) -> Result<()> {
    use std::fmt::Write as _;
    let mut lines = String::from("ffconcat version 1.0\n");
    for slot in slots {
        let path = recording.join(&slot.file);
        let path = text(&path)?;
        ensure!(!path.contains('\''), "{path}: a quote in a path");
        writeln!(lines, "file '{path}'\nduration {:.6}", 1.0 / f64::from(fps))?;
    }
    Ok(fs::write(list, lines)?)
}

pub(super) fn run(root: &Path, args: &Args) -> Result<()> {
    ensure!(
        !args.name.is_empty()
            && args
                .name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
        "a picture's name is lower case letters, digits and hyphens"
    );
    ensure!((1..=60).contains(&args.fps), "1 to 60 frames a second");
    let recording = args
        .recording
        .canonicalize()
        .with_context(|| args.recording.display().to_string())?;
    let ledger = fs::read_to_string(recording.join("frames.jsonl"))?;
    let mut slots = slots(&ledger, args.from, args.take)?;
    for skipped in &args.skip {
        let before = slots.len();
        slots.retain(|slot| slot.at != *skipped);
        ensure!(slots.len() < before, "slot {skipped} is none of these");
    }
    let recorded = u32::try_from(slots.len())?;
    ensure!(
        recorded >= 2 && recorded > 3 * args.fade,
        "{recorded} frames are too few for a fade of {}",
        args.fade
    );
    let work = root.join(&args.work).join(&args.name);
    fs::create_dir_all(&work)?;
    fs::create_dir_all(root.join(&args.out))?;
    let list = work.join("frames.ffconcat");
    write_list(&list, &recording, &slots, args.fps)?;
    if args.cut > 0 {
        let window = usize::try_from(args.cut)?;
        ensure!(
            slots.len() > 3 * window,
            "too few frames to look for a cut in"
        );
        let grey = thumbnails(&list, args)?;
        let (frames, _) = grey.as_chunks::<{ THUMB.0 * THUMB.1 }>();
        let frames: Vec<&[u8]> = frames.iter().map(<[u8; _]>::as_slice).collect();
        ensure!(frames.len() == slots.len(), "ffmpeg read other frames");
        let (start, end) = best_cut(&frames, window);
        println!("cut: slots {start} to {}, then {start} again", end - 1);
        slots = slots.drain(start..end).collect();
        write_list(&list, &recording, &slots, args.fps)?;
    }
    let recorded = u32::try_from(slots.len())?;
    let film = Film {
        args,
        work,
        out: root.join(&args.out),
        frames: recorded - args.fade,
    };
    let repeated = slots.iter().filter(|s| s.repeated).count();
    println!("{recorded} slots, {repeated} filled with the frame before");
    println!("| File | Frames | kbit/s | Size | VMAF | Poster |");
    let master = film.size(&list, LARGE, "", args.rate)?;
    film.size(&list, SMALL, "-640", args.small_rate)?;
    film.seam(&master)?;
    println!("sheet: {}", film.sheet(&master)?.display());
    Ok(())
}

#[derive(clap::Args)]
pub(super) struct JoinArgs {
    /// Two or more takes in the order they are shown, each a recording
    /// directory, with `@WIDTHxHEIGHT+LEFT+TOP` for the part of it to use.
    #[arg(required = true, num_args = 2..)]
    takes: Vec<String>,
    /// Dissolve each take into the next over N frames. Only between pictures
    /// without a card: a dissolve would show one half transparent.
    #[arg(long, default_value_t = 0)]
    dissolve: u32,
    #[arg(long, default_value_t = 30)]
    fps: u32,
    /// The joined recording's directory, for `site film`.
    #[arg(long)]
    out: PathBuf,
}

/// The joined frames' size: the website's large picture, half as large again.
const JOINED: (u32, u32) = (1800, 1055);

/// The filter that shows takes of these lengths one after the other, each
/// dissolving into the next over `dissolve` frames.
fn chain(lengths: &[u32], crops: &[Option<Crop>], dissolve: u32, fps: u32) -> String {
    let (w, h) = JOINED;
    let mut parts: Vec<String> = crops
        .iter()
        .enumerate()
        .map(|(n, crop)| {
            let part = crop.map_or_else(String::new, Crop::filter);
            format!(
                "[{n}]format=rgb24,{part}scale=w={w}:h={h}:force_original_aspect_ratio=increase:\
                 flags=lanczos,crop={w}:{h}:0:0,setsar=1,settb=1/{fps},setpts=N[t{n}]"
            )
        })
        .collect();
    let mut shown = lengths[0];
    let mut last = "t0".to_owned();
    for (n, length) in lengths.iter().enumerate().skip(1) {
        let next = format!("j{n}");
        if dissolve == 0 {
            parts.push(format!("[{last}][t{n}]concat=n=2:v=1[{next}]"));
        } else {
            let seconds = |frames: u32| f64::from(frames) / f64::from(fps);
            parts.push(format!(
                "[{last}][t{n}]xfade=transition=fade:duration={:.6}:offset={:.6}[{next}]",
                seconds(dissolve),
                seconds(shown - dissolve),
            ));
        }
        shown += length - dissolve;
        last = next;
    }
    format!("{};[{last}]null", parts.join(";"))
}

/// Writes several takes as one recording `site film` reads.
pub(super) fn join(root: &Path, args: &JoinArgs) -> Result<()> {
    ensure!((1..=60).contains(&args.fps), "1 to 60 frames a second");
    let out = root.join(&args.out);
    if out.exists() {
        fs::remove_dir_all(&out)?;
    }
    fs::create_dir_all(&out)?;
    let mut inputs = Vec::new();
    let mut lengths = Vec::new();
    let mut crops = Vec::new();
    for (n, take) in args.takes.iter().enumerate() {
        let (path, crop) = match take.split_once('@') {
            Some((path, crop)) => (path, Some(crop.parse()?)),
            None => (take.as_str(), None),
        };
        let recording = Path::new(path)
            .canonicalize()
            .with_context(|| path.to_owned())?;
        let slots = slots(
            &fs::read_to_string(recording.join("frames.jsonl"))?,
            0,
            None,
        )?;
        let length = u32::try_from(slots.len())?;
        ensure!(
            length > 2 * args.dissolve,
            "{path} is too short to dissolve"
        );
        let list = out.join(format!("take-{n}.ffconcat"));
        write_list(&list, &recording, &slots, args.fps)?;
        inputs.push(list);
        lengths.push(length);
        crops.push(crop);
    }
    let rate = args.fps.to_string();
    let filter = chain(&lengths, &crops, args.dissolve, args.fps);
    let frames = out.join("frame-%06d.png");
    let mut words = Vec::new();
    for list in &inputs {
        words.extend(["-r", &rate, "-f", "concat", "-safe", "0", "-i", text(list)?]);
    }
    words.extend([
        "-filter_complex",
        &filter,
        "-start_number",
        "0",
        text(&frames)?,
    ]);
    ffmpeg(&words)?;
    let total = lengths.iter().sum::<u32>() - args.dissolve * (u32::try_from(lengths.len())? - 1);
    let mut ledger = String::new();
    for slot in 0..total {
        let file = format!("frame-{slot:06}.png");
        ensure!(out.join(&file).is_file(), "ffmpeg wrote no {file}");
        ledger.push_str(&serde_json::json!({"slot": slot, "file": file}).to_string());
        ledger.push('\n');
    }
    fs::write(out.join("frames.jsonl"), ledger)?;
    println!("{}: {total} frames", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEDGER: &str = "{\"slot\":0,\"file\":\"a.png\"}\n{\"slot\":1,\"file\":\"b.png\"}\n{\"slot\":3,\"file\":\"d.png\"}\n";

    #[test]
    fn a_missed_slot_repeats_the_frame_before_it() {
        let all = slots(LEDGER, 0, None).unwrap();
        let files: Vec<_> = all.iter().map(|s| (s.file.as_str(), s.repeated)).collect();
        assert_eq!(
            files,
            [
                ("a.png", false),
                ("b.png", false),
                ("b.png", true),
                ("d.png", false)
            ]
        );
        assert_eq!(slots(LEDGER, 2, Some(1)).unwrap()[0].file, "b.png");
        assert!(slots(LEDGER, 2, Some(3)).is_err(), "past the end");
        assert!(slots("", 0, None).is_err());
        assert!(slots("{\"slot\":0,\"file\":\"../a.png\"}", 0, None).is_err());
    }

    #[test]
    fn a_fade_ends_on_the_frame_the_loop_starts_over_with() {
        let plain = filter(LARGE, None, 90, 0, 30);
        assert!(!plain.contains("xfade") && plain.contains("crop=1200:703"));
        // 166 recorded, 15 faded: 151 frames play, and the fade begins at
        // frame 136 of the body.
        assert!(filter(LARGE, None, 166, 15, 30).ends_with("duration=0.500000:offset=4.533333"));
    }

    #[test]
    fn a_crop_is_cut_before_the_frame_is_scaled() {
        let crop: Crop = "1792x1050+0+4".parse().unwrap();
        assert!(filter(SMALL, Some(crop), 90, 0, 30).contains("crop=1792:1050:0:4,scale=w=640"));
        assert!("1792x1050".parse::<Crop>().is_err());
        assert!("0x1050+0+0".parse::<Crop>().is_err());
    }

    #[test]
    fn the_cut_joins_the_two_pictures_most_alike() {
        // A light that comes round every seven frames, and a mark that
        // stays once it is made.
        let frames: Vec<Vec<u8>> = (0..60u8)
            .map(|n| vec![(n % 7) * 30, u8::from(n > 30) * 9])
            .collect();
        let frames: Vec<&[u8]> = frames.iter().map(Vec::as_slice).collect();
        let (start, end) = best_cut(&frames, 10);
        assert_eq!(start % 7, end % 7);
        assert!(start < 10 && end >= 50);
    }

    #[test]
    fn joined_takes_dissolve_where_the_first_one_ends() {
        let filter = chain(&[168, 120], &[None, None], 10, 30);
        assert!(filter.contains("[t0][t1]xfade=transition=fade:duration=0.333333:offset=5.266667"));
        assert!(chain(&[10, 10], &[None, None], 0, 30).contains("concat=n=2"));
    }

    #[test]
    fn a_reading_is_the_last_number_after_its_key() {
        assert_eq!(
            reading("x VMAF score: 96.931\n", "VMAF score: "),
            Some(96.931)
        );
        assert_eq!(reading("average:inf", "average:"), None);
        assert_eq!(reading("nothing", "average:"), None);
    }
}
