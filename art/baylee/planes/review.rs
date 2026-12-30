//! Check colours, decode all samples and measure both cuts at delivery size.
use std::{
    env, fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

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

fn difference(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    let sum: u32 = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| u32::from(x.abs_diff(y)))
        .sum();
    f64::from(sum) / f64::from(u32::try_from(a.len()).unwrap())
}

fn decode(
    input: &Path,
    track: &str,
    count: usize,
    size: (usize, usize),
    mut frame: impl FnMut(usize, &[u8]),
) {
    let (width, height) = size;
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            track,
            "-show_entries",
            "stream=width,height,pix_fmt,color_range,color_space,color_transfer,color_primaries",
            "-of",
            "csv=p=0",
        ])
        .arg(input)
        .output()
        .unwrap();
    assert!(probe.status.success());
    assert_eq!(
        String::from_utf8(probe.stdout).unwrap().trim(),
        format!("{width},{height},yuv420p,tv,bt709,bt709,bt709"),
        "{}",
        input.display()
    );
    let mut child = Command::new("ffmpeg")
        .args([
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
        .arg(input)
        .args([
            "-map",
            &format!("0:{track}"),
            "-pix_fmt",
            "yuv420p",
            "-fps_mode",
            "passthrough",
            "-threads",
            "1",
            "-f",
            "rawvideo",
            "-",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut pixels = vec![0; width * height * 3 / 2];
    for i in 0..count {
        stdout.read_exact(&mut pixels).unwrap();
        frame(i, &pixels);
    }
    assert_eq!(stdout.read(&mut [0]).unwrap(), 0, "{}", input.display());
    assert!(child.wait().unwrap().success());
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let dir = Path::new(&args[1]);
    let first: usize = args[2].parse().unwrap();
    let last: usize = args[3].parse().unwrap();
    for n in first..=last {
        for (suffix, size) in [("", (1920, 1080)), ("-mobile", (1280, 720))] {
            let stem = format!("{n:02}{suffix}");
            duration(&dir.join(format!("{stem}.mp4")));
            let area = size.0 * size.1;
            let mut poster = Vec::new();
            decode(
                &dir.join(format!("{stem}-still.avif")),
                "v:0",
                1,
                size,
                |_, pixels| poster.extend_from_slice(pixels),
            );
            for (ext, track) in [("avif", "v:1"), ("mp4", "v:0")] {
                let file = format!("{stem}.{ext}");
                let mut first = Vec::new();
                let mut previous = Vec::new();
                let mut peak = 0.0_f64;
                decode(&dir.join(&file), track, 144, size, |i, pixels| {
                    if i == 0 {
                        first.extend_from_slice(pixels);
                        previous.extend_from_slice(&pixels[..area]);
                    } else {
                        peak = peak.max(difference(&previous, &pixels[..area]));
                        previous.copy_from_slice(&pixels[..area]);
                    }
                });
                let chroma = area + area / 4;
                let y = difference(&poster[..area], &first[..area]);
                let u = difference(&poster[area..chroma], &first[area..chroma]);
                let v = difference(&poster[chroma..], &first[chroma..]);
                let seam = difference(&first[..area], &previous);
                println!("{file}\t{y:.4}\t{u:.4}\t{v:.4}\t{seam:.4}\t{peak:.4}");
            }
        }
    }
}
