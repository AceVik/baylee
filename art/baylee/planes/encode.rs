//! Offline recipe. Run with the source directory and a fresh output directory.
use std::{env, fs, path::Path, process::Command, thread};

// CRF per source in worlds.tsv order. Within each size: poster, AV1, HEVC.
// Quiet scenes have room for finer quantisation than fast-moving ones.
const CRF: [[u8; 6]; 40] = [
    [17, 13, 17, 21, 22, 20], // 01
    [17, 14, 17, 21, 24, 20], // 02
    [17, 14, 17, 21, 22, 20], // 03
    [17, 17, 17, 21, 22, 20], // 04
    [17, 17, 17, 21, 24, 20], // 05
    [17, 13, 17, 21, 22, 20], // 06
    [17, 19, 19, 21, 29, 22], // 07
    [17, 11, 17, 21, 20, 20], // 08
    [17, 14, 17, 21, 24, 20], // 09
    [17, 20, 19, 25, 31, 23], // 10
    [17, 22, 19, 21, 29, 22], // 11
    [17, 17, 18, 21, 27, 21], // 12
    [17, 20, 18, 23, 25, 21], // 13
    [17, 17, 17, 21, 24, 20], // 14
    [17, 14, 17, 21, 24, 20], // 15
    [21, 19, 19, 27, 27, 21], // 16
    [17, 8, 17, 21, 15, 20],  // 17
    [17, 8, 17, 21, 14, 20],  // 18
    [17, 17, 17, 21, 24, 20], // 19
    [17, 17, 18, 21, 24, 21], // 20
    [17, 19, 18, 21, 27, 21], // 21
    [17, 17, 17, 21, 24, 20], // 22
    [17, 24, 19, 21, 35, 24], // 23
    [17, 19, 19, 21, 29, 22], // 24
    [17, 17, 17, 21, 24, 20], // 25
    [17, 22, 19, 21, 29, 22], // 26
    [17, 17, 18, 21, 27, 21], // 27
    [17, 17, 17, 21, 24, 20], // 28
    [17, 11, 17, 21, 17, 20], // 29
    [17, 13, 17, 21, 22, 20], // 30
    [17, 20, 18, 21, 29, 22], // 31
    [17, 11, 17, 21, 17, 20], // 32
    [17, 11, 17, 21, 17, 20], // 33
    [17, 13, 17, 21, 21, 20], // 34
    [17, 11, 17, 21, 17, 20], // 35
    [17, 17, 17, 21, 24, 20], // 36
    [17, 14, 17, 21, 24, 20], // 37
    [17, 11, 17, 21, 19, 20], // 38
    [17, 13, 17, 21, 22, 20], // 39
    [17, 11, 17, 21, 17, 20], // 40
];

fn ffmpeg() -> Command {
    let mut ff = Command::new("ffmpeg");
    ff.env("SVT_LOG", "1").args([
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-filter_complex_threads",
        "1",
        "-filter_threads",
        "1",
        "-threads",
        "2",
    ]);
    ff
}

fn write(ff: &mut Command, path: &Path, crf: u8, limit: u64) {
    assert!(
        ff.args([
            "-map_metadata",
            "-1",
            "-an",
            "-colorspace",
            "bt709",
            "-color_range",
            "tv",
            "-color_trc",
            "bt709",
            "-color_primaries",
            "bt709",
            "-crf",
            &crf.to_string()
        ])
        .arg(path)
        .status()
        .unwrap()
        .success()
    );
    let bytes = fs::metadata(path).unwrap().len();
    println!("{} CRF {crf} {bytes}", path.display());
    assert!(
        (1..=limit).contains(&bytes),
        "adjust CRF for {}",
        path.display()
    );
}

fn encode(source: &Path, out: &Path, number: usize, small: bool) {
    let [still, av1, hevc, phone_still, phone_av1, phone_hevc] = CRF[number - 1];
    let (size, suffix, rates, limits) = if small {
        (
            "1280:720",
            "-mobile",
            [phone_still, phone_av1, phone_hevc],
            [150_000, 1_000_000, 1_500_000],
        )
    } else {
        (
            "1920:1080",
            "",
            [still, av1, hevc],
            [400_000, 4_000_000, 5_000_000],
        )
    };
    let stem = format!("{number:02}{suffix}");
    let painting = source.join(format!("stills/{number:02}.png"));
    let scale = format!(
        "scale={size}:flags=lanczos:out_color_matrix=bt709:out_range=tv,format=yuv420p,setsar=1"
    );
    // libaom takes its colour tags from the input frame as well as the muxer.
    let mut poster = ffmpeg();
    let still_scale = format!(
        "{scale},setparams=range=limited:color_primaries=bt709:color_trc=bt709:colorspace=bt709"
    );
    poster.arg("-i").arg(&painting).args([
        "-vf",
        &still_scale,
        "-c:v",
        "libaom-av1",
        "-cpu-used",
        "5",
        "-still-picture",
        "1",
        "-threads",
        "2",
        "-frames:v",
        "1",
    ]);
    write(
        &mut poster,
        &out.join(format!("{stem}-still.avif")),
        rates[0],
        limits[0],
    );

    // Ease back into the same painting over a quarter second at each end.
    // The source's frame 144 repeats frame zero.
    let filter = format!(
        "[0:v]{scale}[motion];[1:v]{scale}[art];\
         [motion][art]blend=all_expr='B+(A-B)*(0.5-0.5*cos(PI*min(1,min(T,143/24-T)*4)))':\
         enable='lt(t,0.25)+gt(t,5.7)',trim=end_frame=144[v]"
    );
    let movie = || {
        let mut ff = ffmpeg();
        ff.arg("-i")
            .arg(source.join(format!("loops/{number:02}.mp4")))
            .args(["-framerate", "24", "-i"])
            .arg(&painting)
            .args(["-filter_complex", &filter, "-map", "[v]"]);
        ff
    };
    let mut sequence = movie();
    // Keep fine details in wheat and stone as the film takes over.
    let params = if matches!(number, 10 | 16) {
        "lp=3:enable-tf=0"
    } else {
        "lp=3"
    };
    sequence.args([
        "-c:v",
        "libsvtav1",
        "-preset",
        "6",
        "-g",
        "240",
        "-svtav1-params",
        params,
        "-loop",
        "0",
    ]);
    write(
        &mut sequence,
        &out.join(format!("{stem}.avif")),
        rates[1],
        limits[1],
    );
    let mut mp4 = movie();
    mp4.args(["-c:v", "libx265", "-preset", "medium", "-x265-params",
        "log-level=error:pools=3:frame-threads=2:keyint=240:scenecut=0:open-gop=0:repeat-headers=0:no-info=1:aq-mode=2:zones=141,143,q=16",
        "-tag:v", "hvc1", "-movflags", "+faststart", "-video_track_timescale", "60000"]);
    write(
        &mut mp4,
        &out.join(format!("{stem}.mp4")),
        rates[2],
        limits[2],
    );
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let source = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    fs::create_dir(out).unwrap();
    let mut worlds: Vec<usize> = args[3..].iter().map(|n| n.parse().unwrap()).collect();
    if worlds.is_empty() {
        worlds.extend(1..=CRF.len());
    }
    thread::scope(|s| {
        for first in 0..2 {
            let jobs = worlds.iter().skip(first).step_by(2);
            s.spawn(move || {
                for &n in jobs {
                    for small in [false, true] {
                        encode(source, out, n, small);
                    }
                }
            });
        }
    });
}
