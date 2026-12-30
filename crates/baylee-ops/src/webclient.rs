//! What a build of the browser client has to be before it ships in the server
//! package (`docs/releasing.md` §"The server package"): whole, and small enough
//! to wait for.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use flate2::{Compression, write::GzEncoder};

/// The most the game's WebAssembly may come to over the wire, gzip as a browser
/// without zstd takes it. It was 45 MB on 29.12.2026: seven seconds of a first
/// visit at 50 Mbit/s, and nothing of the next, since the file is cached for
/// good under its own name. A tenth more is room for a season's cards.
pub const MOST_WASM_GZIP: u64 = 49_000_000;

/// The most it may come to unpacked, which the browser compiles and holds, the
/// file's own bytes beside the memory it fills: 163 MB on 29.12.2026, 88 of them
/// code and 55 the cards' tables. It was 260 while every face of a card held a
/// place for each part only a few cards print (`FaceRare`). A tenth more is room
/// for a season's cards.
pub const MOST_WASM: u64 = 180_000_000;

/// The most the account's worker may come to unpacked: 5.9 MB on 28.12.2026.
/// Whoever comes back from the website has a minute, and it loads in that time.
pub const MOST_ACCOUNT: u64 = 7_500_000;

/// What a developer's worker says of itself (`local.rs` of
/// `baylee-account-worker`): it asks the Central its address names.
const DEVELOPERS: &[u8] = b"BAYLEE ACCOUNT WORKER FOR A CENTRAL ON THIS MACHINE";

/// What a build came to.
#[derive(Debug, PartialEq, Eq)]
pub struct Size {
    /// The WebAssembly's file.
    pub file: PathBuf,
    /// What it is as it lies on disk.
    pub wasm: u64,
    /// The same as it travels.
    pub wasm_gzip: u64,
    /// The account's worker's file.
    pub account: PathBuf,
}

/// Checks trunk's `dist` and answers its size.
///
/// # Errors
/// Says what is missing, or what is over its budget and by how much.
pub fn check(dist: &Path) -> Result<Size, String> {
    let read = |name: &str| {
        fs::read(dist.join(name)).map_err(|error| format!("the browser client's {name}: {error}"))
    };
    let page = String::from_utf8(read("index.html")?)
        .map_err(|_| "the browser client's page is no text".to_owned())?;
    let wasm = page
        .split_once(" data-wasm=\"/play/")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(name, _)| name)
        .ok_or("the browser client's page names no WebAssembly")?;
    if !page.contains(" data-integrity=\"sha384-") {
        return Err("the browser client's page does not pin its WebAssembly".into());
    }
    if !page.contains("boot.js\" integrity=\"sha384-")
        || !page.contains("wgsl.js\" integrity=\"sha384-")
        || !page.contains(" data-clock-integrity=\"sha384-")
        || !page.contains(" data-account-integrity=\"sha384-")
    {
        return Err("the browser client's page does not pin the scripts it starts".into());
    }
    read("boot.js")?;
    let clock = page
        .split_once(" data-clock=\"/play/")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(name, _)| name)
        .ok_or("the browser client's page names no clock")?;
    read(clock)?;
    let account = account(dist, &page)?;
    let bytes = read(wasm)?;
    let size = Size {
        account,
        file: dist.join(wasm),
        wasm: bytes.len() as u64,
        wasm_gzip: gzipped(&bytes).map_err(|error| format!("{wasm}: {error}"))?,
    };
    for (what, is, most) in [
        ("unpacked", size.wasm, MOST_WASM),
        ("over the wire", size.wasm_gzip, MOST_WASM_GZIP),
    ] {
        if is > most {
            return Err(format!(
                "the browser client is {is} bytes {what}, over its budget of {most} \
                 (baylee_ops::webclient): make it smaller, or raise the budget and say why"
            ));
        }
    }
    Ok(size)
}

/// The WebAssembly of the account's worker, whole and pinned: the page names
/// the script that starts it, and that script names it and its digest.
fn account(dist: &Path, page: &str) -> Result<PathBuf, String> {
    let named = |text: &str, before: &str| {
        text.split_once(before)
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(name, _)| name.to_owned())
    };
    let script = named(page, " data-account=\"/play/")
        .ok_or("the browser client's page names no account's worker")?;
    let script = fs::read_to_string(dist.join(&script))
        .map_err(|error| format!("the account's worker's {script}: {error}"))?;
    if script.matches("integrity: \"sha384-").count() != 2 {
        return Err("the account's worker does not pin its two files".into());
    }
    let wasm = script
        .rsplit_once("new URL(\"./")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(name, _)| name.to_owned())
        .ok_or("the account's worker names no WebAssembly")?;
    let file = dist.join(&wasm);
    let program = fs::read(&file).map_err(|error| format!("{wasm}: {error}"))?;
    if program
        .windows(DEVELOPERS.len())
        .any(|part| part == DEVELOPERS)
    {
        return Err("the account's worker is a developer's: it asks any Central it is told".into());
    }
    if program.len() as u64 > MOST_ACCOUNT {
        return Err(format!(
            "the account's worker is {} bytes, over its budget of {MOST_ACCOUNT} \
             (baylee_ops::webclient)",
            program.len()
        ));
    }
    Ok(file)
}

/// Packs what a build of the browser client has big ([`pack`]): the game's
/// WebAssembly, whose size the page then says, and the account's worker's.
#[must_use]
pub fn pack_all(size: &Size) -> Vec<String> {
    let mut packed = pack(&size.file);
    packed.extend(beside(&size.account).0);
    packed
}

/// Packs `file` beside itself as hard as each packer goes, which Caddy then
/// hands out instead of packing it lightly for every visit (`precompressed` in
/// `scripts/server/play.caddy`): 32 MB where it made 44. The packers are the
/// machine's own, and one it lacks costs only the saving: the page is whole
/// without, and a later call on another machine adds what is missing (the
/// release's parts are built in a container, and put together on GitHub's
/// image, which has both). With both there, the page names what a first visit then loads: the
/// larger of the two in place of the gzip figure. Answers what it packed.
pub fn pack(file: &Path) -> Vec<String> {
    let (mut packed, sizes) = beside(file);
    if let [zstd, brotli] = sizes[..]
        && let Err(error) = say_the_size(&file.with_file_name("index.html"), zstd.max(brotli))
    {
        packed.push(format!("the page keeps its gzip figure: {error}"));
    }
    packed
}

/// `file` packed beside itself, by each packer there is, and what it came to.
fn beside(file: &Path) -> (Vec<String>, Vec<u64>) {
    let mut packed = Vec::new();
    let mut sizes = Vec::new();
    for (packer, args, ending) in [
        // Not its `--ultra` levels: they save three parts in a hundred more
        // and want a window some browsers refuse.
        ("zstd", &["-q", "-f", "-19", "-T0", "-o"][..], "zst"),
        // For Safari. At 11 it takes ten times as long for a twentieth less.
        ("brotli", &["-f", "-q", "9", "-o"][..], "br"),
    ] {
        let mut beside = file.as_os_str().to_owned();
        beside.push(".");
        beside.push(ending);
        let done = Path::new(&beside).exists()
            || Command::new(packer)
                .args(args)
                .arg(&beside)
                .arg(file)
                .stdin(Stdio::null())
                .status()
                .is_ok_and(|status| status.success());
        if done && let Ok(made) = fs::metadata(&beside) {
            packed.push(format!("{packer} {} bytes", made.len()));
            sizes.push(made.len());
        } else {
            let _ = fs::remove_file(&beside);
            packed.push(format!("no {packer}"));
        }
    }
    (packed, sizes)
}

/// Puts `bytes` in whole megabytes where `baylee_dev::web_staging` wrote the
/// gzip figure, which the loading screen reads to a first visitor.
fn say_the_size(page: &Path, bytes: u64) -> io::Result<()> {
    const NAME: &str = " data-megabytes=\"";
    let text = fs::read_to_string(page)?;
    let Some((before, after)) = text
        .split_once(NAME)
        .and_then(|(before, rest)| Some((before, rest.split_once('"')?.1)))
    else {
        return Ok(());
    };
    let megabytes = bytes.div_ceil(1_000_000);
    fs::write(page, format!("{before}{NAME}{megabytes}\"{after}"))
}

fn gzipped(bytes: &[u8]) -> io::Result<u64> {
    struct Count(u64);
    impl io::Write for Count {
        fn write(&mut self, part: &[u8]) -> io::Result<usize> {
            self.0 += part.len() as u64;
            Ok(part.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut to = GzEncoder::new(Count(0), Compression::new(5));
    to.write_all(bytes)?;
    Ok(to.finish()?.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(page: &str, wasm: usize) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("index.html"), page).unwrap();
        for script in ["boot.js", "clock-1.js"] {
            fs::write(dir.path().join(script), "").unwrap();
        }
        fs::write(dir.path().join("a_bg.wasm"), vec![0; wasm]).unwrap();
        fs::write(dir.path().join("account-1.js"), START).unwrap();
        fs::write(dir.path().join("c_bg.wasm"), "wasm").unwrap();
        dir
    }

    const PAGE: &str = r#"<link rel="modulepreload" href="/play/wgsl.js" integrity="sha384-x"><script src="/play/boot.js" integrity="sha384-x" data-clock="/play/clock-1.js" data-clock-integrity="sha384-x" data-integrity="sha384-x" data-megabytes="45" data-account="/play/account-1.js" data-account-integrity="sha384-x" data-wasm="/play/a_bg.wasm"></script>"#;
    const START: &str = r#"new URL("./c.js"); integrity: "sha384-x"; new URL("./c_bg.wasm"); integrity: "sha384-x""#;

    #[test]
    fn a_build_that_is_whole_and_small_is_taken() {
        let size = check(dist(PAGE, 1000).path()).unwrap();
        assert_eq!(size.wasm, 1000);
        assert!(size.wasm_gzip < 100);
    }

    /// Each packer the machine has leaves a file Caddy can hand out, and none
    /// leaves half of one.
    #[test]
    fn a_build_is_packed_by_what_is_there() {
        let dist = dist(PAGE, 5000);
        let size = check(dist.path()).unwrap();
        let said = pack(&size.file);
        assert_eq!(said.len(), 2);
        for (line, ending) in said.iter().zip(["zst", "br"]) {
            let beside = dist.path().join(format!("a_bg.wasm.{ending}"));
            assert_eq!(beside.exists(), !line.starts_with("no "), "{line}");
        }
        assert_eq!(fs::metadata(&size.file).unwrap().len(), 5000);
        let both = said.iter().all(|line| !line.starts_with("no "));
        let page = fs::read_to_string(dist.path().join("index.html")).unwrap();
        let figure = if both { "1" } else { "45" };
        assert_eq!(page, PAGE.replace("\"45\"", &format!("\"{figure}\"")));
    }

    #[test]
    fn a_build_over_its_budget_or_not_whole_is_refused() {
        let most = usize::try_from(MOST_WASM).unwrap();
        let said = check(dist(PAGE, most + 1).path()).unwrap_err();
        assert!(said.contains("over its budget"), "{said}");
        for page in ["", "<script data-wasm=\"/play/a_bg.wasm\">"] {
            assert!(check(dist(page, 1).path()).is_err(), "{page}");
        }
        // Its own scripts, unpinned.
        for of in [
            "boot.js\" integrity",
            "wgsl.js\" integrity",
            "data-clock=",
            "data-clock-integrity",
            "data-account-integrity",
        ] {
            let page = PAGE.replace(of, "x");
            assert!(check(dist(&page, 1).path()).is_err(), "{page}");
        }
        // The account's worker, unnamed, unpinned, missing or too large.
        assert!(check(dist(&PAGE.replace("data-account", "data-x"), 1).path()).is_err());
        for start in [
            "",
            &START.replacen("sha384", "", 1),
            &START.replace("c_bg", "d_bg"),
        ] {
            let dist = dist(PAGE, 1);
            fs::write(dist.path().join("account-1.js"), start).unwrap();
            assert!(check(dist.path()).is_err(), "{start}");
        }
        let large = dist(PAGE, 1);
        let most = usize::try_from(MOST_ACCOUNT).unwrap();
        fs::write(large.path().join("c_bg.wasm"), vec![0; most + 1]).unwrap();
        assert!(check(large.path()).unwrap_err().contains("over its budget"));
        let developers = dist(PAGE, 1);
        fs::write(
            developers.path().join("c_bg.wasm"),
            [b"\0asm", DEVELOPERS].concat(),
        )
        .unwrap();
        assert!(
            check(developers.path())
                .unwrap_err()
                .contains("a developer's")
        );
        let missing = PAGE.replace("a_bg", "b_bg");
        assert!(check(dist(&missing, 1).path()).is_err());
    }
}
