//! Compare desktop shots to the untouched sources in display order.
use std::{env, fmt::Write, fs, path::Path, process::Command};

fn main() {
    let args: Vec<_> = env::args().collect();
    let source = fs::canonicalize(&args[1]).unwrap();
    let dir = fs::canonicalize(&args[2]).unwrap();
    let out = Path::new(&args[3]);
    fs::create_dir(out).unwrap();
    // Five largest source files, plus the falls and foliage of Murasa.
    for (n, x, y) in [
        (23, 740, 380),
        (10, 240, 280),
        (11, 720, 360),
        (31, 280, 400),
        (26, 760, 300),
        (25, 720, 310),
    ] {
        let stem = format!("{n:02}");
        let mut ff = Command::new("ffmpeg");
        // Use relative names for the SSIM reports inside the filter graph.
        ff.current_dir(out).args([
            "-nostdin",
            "-v",
            "error",
            "-xerror",
            "-filter_complex_threads",
            "1",
        ]);
        for input in [
            source.join(format!("loops/{stem}.mp4")),
            dir.join(format!("{stem}.avif")),
            dir.join(format!("{stem}.mp4")),
        ] {
            ff.args(["-threads", "2", "-i"]).arg(input);
        }
        let mut filter = String::new();
        // Track 0 of an AVIF sequence is the cover, track 1 is the movie.
        for (i, track) in ["0:v:0", "1:v:1", "2:v:0"].iter().enumerate() {
            write!(
                filter,
                "[{track}]trim=end_frame=144,settb=1/24,setpts=N,split[full{i}][shot{i}];\
                [shot{i}]select=eq(n\\,72),crop=480:360:{x}:{y}[crop{i}];"
            )
            .unwrap();
        }
        filter.push_str("[full0]split[ref1][ref2];");
        for i in [1, 2] {
            write!(
                filter,
                "[full{i}][ref{i}]ssim=stats_file={stem}-{i}.txt:shortest=1,nullsink;"
            )
            .unwrap();
        }
        filter.push_str("[crop0][crop1][crop2]hstack=inputs=3[v]");
        assert!(
            ff.args([
                "-filter_complex",
                &filter,
                "-map",
                "[v]",
                "-fps_mode",
                "passthrough",
                "-threads",
                "1",
                "-update",
                "1",
                &format!("{stem}.png")
            ])
            .status()
            .unwrap()
            .success()
        );
        for (i, codec) in [(1, "AV1"), (2, "HEVC")] {
            let path = out.join(format!("{stem}-{i}.txt"));
            let scores: Vec<f64> = fs::read_to_string(&path)
                .unwrap()
                .lines()
                .map(|line| {
                    line.split_ascii_whitespace()
                        .find_map(|s| s.strip_prefix("All:"))
                        .unwrap()
                        .parse()
                        .unwrap()
                })
                .collect();
            assert_eq!(scores.len(), 144);
            println!(
                "{stem}\t{codec}\t{:.6}\t{:.6}",
                scores.iter().sum::<f64>() / 144.,
                scores[6..138].iter().sum::<f64>() / 132.
            );
            fs::remove_file(path).unwrap();
        }
    }
}
