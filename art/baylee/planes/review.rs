//! Trim oversized posters, decode every pass and measure the cuts in luma levels.
use std::{env, fs, path::Path, process::Command};

fn ffmpeg(input: &Path) -> Command {
    let mut ff = Command::new("ffmpeg");
    ff.args([
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-filter_threads",
        "1",
        "-threads",
        "2",
        "-i",
    ])
    .arg(input);
    ff
}

fn fit(still: &Path, small: bool) {
    let limit = if small { 80 * 1024 } else { 150 * 1024 };
    if fs::metadata(still).unwrap().len() <= limit {
        return;
    }
    let temp = still.with_extension("tmp.avif");
    for quality in (21..=41).step_by(2) {
        assert!(
            ffmpeg(still)
                .args([
                    "-c:v",
                    "libaom-av1",
                    "-cpu-used",
                    "5",
                    "-still-picture",
                    "1",
                    "-threads",
                    "2",
                    "-crf",
                    &quality.to_string(),
                    "-frames:v",
                    "1"
                ])
                .arg(&temp)
                .status()
                .unwrap()
                .success()
        );
        if fs::metadata(&temp).unwrap().len() <= limit {
            fs::rename(&temp, still).unwrap();
            return;
        }
        fs::remove_file(&temp).unwrap();
    }
    panic!("cannot fit {}", still.display());
}

const AREA: usize = 384 * 216;

// These single-track fast-start files use ordinary 32-bit box sizes.
fn atom<'a>(mut data: &'a mut [u8], name: &[u8; 4]) -> &'a mut [u8] {
    loop {
        let length = usize::try_from(u32::from_be_bytes(data[..4].try_into().unwrap())).unwrap();
        assert!(length >= 8);
        let (head, rest) = data.split_at_mut(length);
        if head[4..8] == *name {
            return &mut head[8..];
        }
        data = rest;
    }
}

// With reordered pictures FFmpeg 8 sometimes counts the composition
// delay in mdhd. The actual samples and the movie edit already span 6 s.
fn duration(path: &Path) {
    let mut bytes = fs::read(path).unwrap();
    let movie = atom(&mut bytes, b"moov");
    let mvhd = atom(movie, b"mvhd");
    assert_eq!(mvhd[12..16], 1000u32.to_be_bytes());
    assert_eq!(mvhd[16..20], 6000u32.to_be_bytes());
    let media = atom(atom(movie, b"trak"), b"mdia");
    let stts = atom(atom(atom(media, b"minf"), b"stbl"), b"stts");
    assert_eq!(stts.len(), 16);
    for (field, expected) in stts.chunks_exact(4).zip([0u32, 1, 144, 2500]) {
        assert_eq!(field, expected.to_be_bytes());
    }
    let mdhd = atom(media, b"mdhd");
    assert_eq!(mdhd[0], 0);
    assert_eq!(mdhd[12..16], 60000u32.to_be_bytes());
    let ticks = u32::from_be_bytes(mdhd[16..20].try_into().unwrap());
    if ticks != 360_000 {
        assert!(matches!(ticks, 362_500 | 365_000), "{ticks}");
        mdhd[16..20].copy_from_slice(&360_000u32.to_be_bytes());
        fs::write(path, bytes).unwrap();
        eprintln!("{}: {ticks} -> 360000 ticks", path.display());
    }
}

fn decode(input: &Path, track: &str, count: usize) -> Vec<u8> {
    let out = ffmpeg(input)
        .args([
            "-map",
            track,
            "-vf",
            "scale=384:216:flags=area,format=yuv420p,extractplanes=y",
            "-pix_fmt",
            "gray",
            "-fps_mode",
            "passthrough",
            "-f",
            "rawvideo",
            "-",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}: {}",
        input.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout.len(), AREA * count, "{}", input.display());
    out.stdout
}

fn difference(a: &[u8], b: &[u8]) -> f64 {
    let sum: u32 = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| u32::from(x.abs_diff(y)))
        .sum();
    f64::from(sum) / f64::from(u32::try_from(AREA).unwrap())
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let dir = Path::new(&args[1]);
    let first: usize = args[2].parse().unwrap();
    let last: usize = args[3].parse().unwrap();
    for n in first..=last {
        for suffix in ["", "-mobile"] {
            let stem = format!("{n:02}{suffix}");
            duration(&dir.join(format!("{stem}.mp4")));
            let still = dir.join(format!("{stem}-still.avif"));
            fit(&still, !suffix.is_empty());
            let poster = decode(&still, "0:v:0", 1);
            for (ext, track) in [("avif", "0:v:1"), ("mp4", "0:v:0")] {
                let file = format!("{stem}.{ext}");
                let frames = decode(&dir.join(&file), track, 144);
                let first = &frames[..AREA];
                let end = &frames[143 * AREA..];
                let peak = frames
                    .chunks_exact(AREA)
                    .zip(frames.chunks_exact(AREA).skip(1))
                    .map(|(a, b)| difference(a, b))
                    .fold(0.0, f64::max);
                println!(
                    "{file}\t{:.4}\t{:.4}\t{peak:.4}",
                    difference(&poster, first),
                    difference(first, end)
                );
            }
        }
    }
}
