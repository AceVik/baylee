//! Offline cutter for the pictures of the dungeon map. Never linked into the game.
//! Needs FFmpeg and cwebp on the path.
//!
//!   rustc --edition 2024 -O prepare.rs -o /tmp/prepare-dungeon && /tmp/prepare-dungeon
//!
//! Run in this directory; reads `source/`, writes `out/`.
use std::process::Command;

/// One cell of the ink atlas, in pixels of the atlas.
const CELL: u32 = 96;
/// Cells in a row of the ink atlas.
const COLUMNS: u32 = 2;

/// The ink atlas, row-major: name, source sheet, the square cut out of it
/// (left, top, side).
const INK: &[(&str, &str, [u32; 3])] = &[
    ("seal", "ornaments-a", [1428, 150, 540]),
    ("compass", "ornaments-a", [2075, 127, 600]),
];

fn ffmpeg(args: &[&str]) {
    let done = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y"])
        .args(args)
        .status()
        .expect("ffmpeg runs");
    assert!(done.success(), "ffmpeg {args:?}");
}

fn webp(args: &[&str]) {
    let done = Command::new("cwebp")
        .arg("-quiet")
        .args(args)
        .status()
        .expect("cwebp runs");
    assert!(done.success(), "cwebp {args:?}");
}

fn main() {
    std::fs::create_dir_all("out").expect("out");
    let work = std::env::temp_dir().join("prepare-dungeon");
    std::fs::create_dir_all(&work).expect("work");
    let work = work.to_str().expect("utf-8");

    // Ink: darkness becomes alpha. The pen line is thickened once, at the
    // source's size so it survives being drawn 40 pixels tall.
    for (index, (_, sheet, [x, y, side])) in INK.iter().enumerate() {
        let filter = format!(
            "crop={side}:{side}:{x}:{y},format=gray,negate,dilation,\
             lut=y='clip(val*2.2-24,0,255)',scale={CELL}:{CELL}:flags=area"
        );
        ffmpeg(&[
            "-i",
            &format!("source/{sheet}.webp"),
            "-vf",
            &filter,
            &format!("{work}/cell-{index:02}.png"),
        ]);
    }
    let rows = (INK.len() as u32).div_ceil(COLUMNS);
    ffmpeg(&[
        "-i",
        &format!("{work}/cell-%02d.png"),
        "-filter_complex",
        &format!(
            "[0]tile={COLUMNS}x{rows},format=gray[a];\
             color=white:s={}x{},format=rgb24[c];[c][a]alphamerge",
            COLUMNS * CELL,
            rows * CELL
        ),
        "-frames:v",
        "1",
        &format!("{work}/ink.png"),
    ]);
    webp(&[
        "-lossless",
        "-z",
        "9",
        &format!("{work}/ink.png"),
        "-o",
        "out/dungeon-ink.webp",
    ]);

    // The painted rooms, 24 kinds row-major as design.md lists them, cut out
    // of the middle of each painting so its soft edge stays behind.
    const ROOM: u32 = 192;
    const ACROSS: [u32; 6] = [234, 638, 1045, 1451, 1857, 2262];
    const DOWN: [u32; 4] = [231, 632, 1032, 1430];
    let mut cuts = String::from("[0]split=24");
    for n in 0..24 {
        cuts += &format!("[s{n}]");
    }
    cuts += ";";
    for n in 0..24 {
        let (x, y) = (ACROSS[n % 6] - 164, DOWN[n / 6] - 164);
        cuts += &format!("[s{n}]crop=328:328:{x}:{y},scale={ROOM}:{ROOM}:flags=area[c{n}];");
    }
    for row in 0..4 {
        for n in 0..6 {
            cuts += &format!("[c{}]", row * 6 + n);
        }
        cuts += &format!("hstack=inputs=6[r{row}];");
    }
    cuts += "[r0][r1][r2][r3]vstack=inputs=4";
    ffmpeg(&[
        "-i",
        "source/scenes-a.webp",
        "-filter_complex",
        &cuts,
        "-frames:v",
        "1",
        &format!("{work}/rooms.png"),
    ]);
    webp(&[
        "-q",
        "80",
        "-m",
        "6",
        &format!("{work}/rooms.png"),
        "-o",
        "out/dungeon-rooms.webp",
    ]);

    // The map as an object: the sheet keyed off its green ground, with the
    // shadow it casts on the table baked under it.
    ffmpeg(&[
        "-i",
        "source/sheet-b.webp",
        "-filter_complex",
        "[0]chromakey=0x10f010:0.20:0.08,despill=type=green:mix=0.6,crop=2680:1250:190:30,\
         scale=1400:654:flags=area,pad=1480:734:40:30:color=black@0,format=rgba,split[s][m];\
         [m]alphaextract,gblur=sigma=13,lut=y='val*0.62'[sa];\
         color=black:s=1480x734,format=rgb24[k];[k][sa]alphamerge,format=rgba[sh];\
         [sh][s]overlay=0:-10:format=auto",
        "-frames:v",
        "1",
        &format!("{work}/sheet.png"),
    ]);
    webp(&[
        "-q",
        "78",
        "-alpha_q",
        "90",
        "-m",
        "6",
        &format!("{work}/sheet.png"),
        "-o",
        "out/dungeon-sheet.webp",
    ]);

    // Parts on one sheet: the title cartouche (0,0 1024x386), the figure
    // (640,400 192x192, its cloak pale so a seat's colour can be multiplied
    // in) and mist (832,400 192x192, white). The corridor strip is a file of
    // its own, because it is tiled along its length.
    ffmpeg(&[
        "-i",
        "source/cartouche-a.webp",
        "-i",
        "source/figure-a-cut.webp",
        "-i",
        "source/mist-a.webp",
        "-i",
        "source/mist-a.webp",
        "-filter_complex",
        "color=black@0:s=1024x592,format=rgba[base];\
         [0]chromakey=0x10f010:0.20:0.08,despill=type=green:mix=0.6,crop=2755:1037:153:153,scale=1024:386:flags=area[cart];\
         [1]crop=900:900:295:318,scale=192:192:flags=area[fig];\
         [2]scale=192:192:flags=area,format=gray,lut=y='clip(val*1.5,0,255)'[ma];\
         [3]scale=192:192,format=rgb24,lut=r=255:g=255:b=255[mw];[mw][ma]alphamerge,format=rgba[mist];\
         [base][cart]overlay=0:0:format=auto[b];\
         [b][fig]overlay=640:400:format=auto[c];[c][mist]overlay=832:400:format=auto",
        "-frames:v",
        "1",
        &format!("{work}/parts.png"),
    ]);
    webp(&[
        "-q",
        "82",
        "-alpha_q",
        "95",
        "-m",
        "6",
        &format!("{work}/parts.png"),
        "-o",
        "out/dungeon-parts.webp",
    ]);

    ffmpeg(&[
        "-i",
        "source/corridor-a.webp",
        "-vf",
        "crop=3061:527:0:404,scale=620:106:flags=area",
        &format!("{work}/hall.png"),
    ]);
    webp(&[
        "-q",
        "82",
        "-m",
        "6",
        &format!("{work}/hall.png"),
        "-o",
        "out/dungeon-hall.webp",
    ]);
}
