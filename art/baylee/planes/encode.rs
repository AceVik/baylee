//! Offline recipe. Run with the source directory and a fresh output directory.
use std::{env, fs, path::Path, process::Command};

fn ffmpeg() -> Command {
    let mut ff = Command::new("ffmpeg");
    ff.args([
        "-nostdin",
        "-v",
        "error",
        "-filter_complex_threads",
        "1",
        "-threads",
        "2",
    ]);
    ff
}

fn encode(source: &Path, out: &Path, number: usize, small: bool) {
    let (size, suffix, av1, hevc, limit) = if small {
        ("768:432", "-mobile", 34, 24, 1_500_000)
    } else {
        ("1280:720", "", 30, 21, 4_000_000)
    };
    let stem = format!("{number:02}{suffix}");
    // Keep the six seconds of motion. At both ends ease back into the
    // original painting over a quarter of a second. Frame 144 repeats zero.
    let scale = format!(
        "scale={size}:flags=lanczos:out_color_matrix=bt709:out_range=tv,format=yuv420p,setsar=1"
    );
    let filter = format!(
        "[0:v]{scale}[motion];[1:v]{scale}[art];\
         [motion][art]blend=all_expr='B+(A-B)*(0.5-0.5*cos(PI*min(1,min(T,143/24-T)*4)))':\
         enable='lt(t,0.25)+gt(t,5.7)',trim=end_frame=144[v]"
    );
    let movie = out.join(format!("{stem}.avif"));
    for is_hevc in [false, true] {
        let path = movie.with_extension(if is_hevc { "mp4" } else { "avif" });
        let mut crf = if is_hevc { hevc } else { av1 };
        loop {
            let mut ff = ffmpeg();
            ff.arg("-i")
                .arg(source.join(format!("loops/{number:02}.mp4")))
                .args(["-framerate", "24", "-i"])
                .arg(source.join(format!("stills/{number:02}.png")))
                .args([
                    "-filter_complex",
                    &filter,
                    "-map",
                    "[v]",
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
                ]);
            if is_hevc {
                ff.args(["-c:v", "libx265", "-preset", "medium", "-x265-params",
                    "log-level=error:pools=4:frame-threads=2:keyint=240:scenecut=0:open-gop=0:repeat-headers=0:no-info=1:aq-mode=2:zones=141,143,q=16",
                    "-tag:v", "hvc1", "-movflags", "+faststart", "-video_track_timescale", "60000"]);
            } else {
                ff.args([
                    "-c:v",
                    "libsvtav1",
                    "-preset",
                    "7",
                    "-g",
                    "240",
                    "-svtav1-params",
                    "lp=3",
                    "-loop",
                    "0",
                ]);
            }
            assert!(
                ff.args(["-crf", &crf.to_string()])
                    .arg(&path)
                    .status()
                    .unwrap()
                    .success()
            );
            let bytes = fs::metadata(&path).unwrap().len();
            println!("{} CRF {crf} {bytes}", path.display());
            if bytes <= limit {
                break;
            }
            fs::remove_file(&path).unwrap();
            crf += 2;
            assert!(crf <= 44);
        }
    }
    // Remux the actual first AV1 packet so the poster is pixel-identical.
    let still = out.join(format!("{stem}-still.avif"));
    assert!(
        ffmpeg()
            .arg("-i")
            .arg(&movie)
            .args(["-map", "0:v:0", "-c", "copy", "-frames:v", "1"])
            .arg(&still)
            .status()
            .unwrap()
            .success()
    );
    println!(
        "{} {}",
        still.display(),
        fs::metadata(&still).unwrap().len()
    );
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    let source = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    fs::create_dir(out).unwrap();
    std::thread::scope(|s| {
        for first in [1, 2] {
            s.spawn(move || {
                for n in (first..=40).step_by(2) {
                    for small in [false, true] {
                        encode(source, out, n, small);
                    }
                }
            });
        }
    });
}
