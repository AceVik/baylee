//! What a page keeps in its browser's own store, looked at over three visits:
//! a game against the house and its replay, a report with a picture, and a
//! signed media catalog with films newer than the page's.
//!
//! Everything the page asks for is answered here. The media host is stood in
//! for ([`super::chrome::OUTSIDE`]), and because nobody but its owner signs
//! with the real media key, the page is served with a key of this test's in
//! that one's place, and with the module's new hash in `index.html`. Not a
//! byte of the build beside these differs, and the build knows nothing of it.
//!
//! The page is one canvas, so a step is a press where a control stands at
//! 1600 × 900, once the page shows a hand there. What came of it is read where
//! it can be: in the browser's store, in the page's log and in what reached this
//! host.

use std::collections::{BTreeMap, HashMap};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::SigningKey;
use serde_json::Value;

use super::chrome::OUTSIDE;
use super::drive::{Drive, Look};
use super::page::Server;
use super::visit::{Visits, lies_on};

/// The page's size, in the pixels the presses below are in.
const SIZE: (u32, u32) = (1600, 900);

/// Inputs of a record after which some turns have passed.
const PLAYED: usize = 30;

/// Where the lobby has the tab of the replays.
const REPLAYS: &str = "367 22";

/// How many pictures of a film prove that it runs.
const RUNS: u64 = 10;

/// Every file in the browser's store, by its path, and its size.
const STORE: &str = "(async () => {
  const found = {};
  const walk = async (folder, path) => {
    for await (const entry of folder.values()) {
      if (entry.kind === 'directory') await walk(entry, path + entry.name + '/');
      else found[path + entry.name] = (await entry.getFile()).size;
    }
  };
  await walk(await navigator.storage.getDirectory(), '');
  return found;
})()";

/// A signed catalog newer than the page's, and the films it names.
struct Newer {
    catalog: Vec<u8>,
    /// The same one, signed by somebody else.
    forged: Vec<u8>,
    films: HashMap<String, Vec<u8>>,
}

/// Where the media host has the file `name`.
fn address(name: &str) -> String {
    format!("{OUTSIDE}/AceVik/baylee/media-v1/{name}")
}

/// The key this test signs with. It opens nothing: only the page served here
/// knows it.
fn key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

/// The build's files with [`key`] in the place of the media key.
fn rekeyed(dist: &Path, real: &str) -> Result<HashMap<PathBuf, Vec<u8>>> {
    use sha2::Digest as _;
    let hash = |bytes: &[u8]| format!("sha384-{}", STANDARD.encode(sha2::Sha384::digest(bytes)));
    let module = std::fs::read_dir(dist)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        // The account's worker has a module of its own beside the game's.
        .find(|path| {
            path.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name.starts_with("baylee-client-") && name.ends_with("_bg.wasm")
            })
        })
        .context("the build has no module")?;
    let mut code = std::fs::read(&module)?;
    let was = hash(&code);
    let real = real.trim().as_bytes();
    let places: Vec<usize> = code
        .windows(real.len())
        .enumerate()
        .filter_map(|(at, bytes)| (bytes == real).then_some(at))
        .collect();
    ensure!(
        real.len() == 64 && !places.is_empty(),
        "the build does not hold this checkout's media key"
    );
    let ours = baylee_media::hex(key().verifying_key().as_bytes());
    for at in places {
        code[at..at + real.len()].copy_from_slice(ours.as_bytes());
    }
    let index = dist.join("index.html");
    let page = std::fs::read_to_string(&index)?;
    ensure!(page.contains(&was), "index.html names another module");
    let page = page.replace(&was, &hash(&code));
    Ok(HashMap::from([(module, code), (index, page.into_bytes())]))
}

/// Another file that shows the same film: its container says when it was made.
fn made_again(film: &mut [u8]) -> Result<()> {
    let head = film.windows(4).position(|four| four == b"mvhd");
    // Past the name, the version and the flags: the time, highest byte first.
    let second = head.and_then(|at| film.get_mut(at + 11));
    *second.context("a film without a head")? ^= 1;
    Ok(())
}

/// The page's own films, each made again, in a catalog one revision on.
fn newer(dist: &Path) -> Result<Newer> {
    let mut catalog = baylee_media::baseline().clone();
    catalog.revision += 1;
    let mut films = HashMap::new();
    for entry in std::fs::read_dir(dist.join("assets/loops"))? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let Some((digest, ending)) = name.split_once('.') else {
            continue;
        };
        let scene = catalog
            .scenes
            .iter_mut()
            .find(|scene| baylee_media::hex(&scene.digest) == digest);
        let (Some(scene), "avif" | "mp4") = (scene, ending) else {
            continue;
        };
        let mut film = std::fs::read(&path)?;
        made_again(&mut film)?;
        scene.digest = baylee_media::digest(&film);
        let name = format!("{}.{ending}", baylee_media::hex(&scene.digest));
        films.insert(name, film);
    }
    ensure!(!films.is_empty(), "the build brings no films");
    Ok(Newer {
        forged: baylee_media::sign(&catalog, &SigningKey::from_bytes(&[8; 32]))?,
        catalog: baylee_media::sign(&catalog, &key())?,
        films,
    })
}

/// Walks through the three visits. `limit` is for all of them.
pub(super) fn keep(
    root: &Path,
    dist: &Path,
    program: &Path,
    limit: Duration,
    shots: PathBuf,
) -> Result<()> {
    let began = Instant::now();
    let real = std::fs::read_to_string(root.join("crates/baylee-media/media-public.hex"))?;
    let newer = newer(dist)?;
    let server = Server::before(root, dist, None, None, rekeyed(dist, &real)?)?;
    let look = Look {
        size: SIZE,
        scale: 1.0,
        software: false,
    };
    let drive = Drive::before(server, program, &look, shots)?;
    let mut visits = Visits {
        drive,
        began,
        limit,
    };
    if let Err(error) = visits.all(newer) {
        let drive = &mut visits.drive;
        let picture = drive.order("shot failed").unwrap_or_default();
        bail!(
            "{error:#}\n  store: {:?}\n  asked outside: {:?}\n  complaints: {}\n  picture: \
             {picture}\n  log:\n{}",
            store(drive).unwrap_or_default().keys(),
            drive.asked_outside().to_vec(),
            drive.order("complaints").unwrap_or_default(),
            drive.order("log").unwrap_or_default(),
        );
    }
    println!("web keep: ok after {:.0} s", began.elapsed().as_secs_f64());
    Ok(())
}

impl Visits {
    fn all(&mut self, newer: Newer) -> Result<()> {
        // A page that loads nothing, to say where reports go.
        let sink = self.drive.server().url("/sink");
        let settings = serde_json::json!({ "report_url": sink }).to_string();
        self.obey(&["go keep"])?;
        self.drive.evaluate(&format!(
            "localStorage.setItem('baylee:client-settings', {})",
            serde_json::json!(settings)
        ))?;

        let record = self.a_game_is_played(newer.forged)?;
        self.it_is_watched_after_a_reload(&newer.films, newer.catalog)?;
        self.the_kept_film_plays(&newer.films)?;
        self.it_is_archived(&record)?;
        self.a_report_is_sent()?;
        self.is_well()
    }

    /// The first visit: a forged catalog is offered, and a game is played.
    fn a_game_is_played(&mut self, forged: Vec<u8>) -> Result<String> {
        let catalog = address(baylee_media::PLANE_CATALOG);
        self.drive.stands_in(HashMap::from([(catalog, forged)]))?;
        self.visit()?;
        self.until("hear of the forged catalog", |drive| {
            Ok(drive.logged("Media catalog rejected")? > 0)
        })?;
        self.until("play the page's own film", |drive| {
            Ok(film(drive)? >= RUNS && !drive.server().films().is_empty())
        })?;
        let kept = store(&mut self.drive)?;
        ensure!(
            !kept.keys().any(|path| path.starts_with("vista/")),
            "something of a forged catalog was kept: {kept:?}"
        );
        self.tell("a forged catalog is refused");

        self.enter_the_lobby()?;
        // Play, against the house, and the start of it.
        self.obey(&["press 830 757", "press 1235 405", "press 745 470"])?;
        let name = self.until_some("begin a game", |drive| Ok(records(drive)?.pop()))?;
        // The table arrives beneath its cover, and a key says nothing before
        // that is gone.
        self.until("keep the hand", |drive| {
            drive.order("key k")?;
            drive.order("sleep 1")?;
            let inputs = inputs(drive, &name)?;
            Ok(inputs.iter().any(|input| input["by"] == "seat"))
        })?;
        let mut played = 0;
        self.until("play some turns", |drive| {
            drive.order("key Space")?;
            drive.order("sleep 0.5")?;
            let now = inputs(drive, &name)?.len();
            if now == played {
                // A card too many at a turn's end: one of the hand, and yes.
                for order in [
                    "move 460 815",
                    "sleep 0.4",
                    "click 460 815",
                    "sleep 0.3",
                    "key Space",
                    "sleep 0.5",
                ] {
                    drive.order(order)?;
                }
            }
            played = now;
            Ok(played >= PLAYED)
        })?;
        self.tell(&format!("a game of {played} inputs is kept"));
        self.is_well()?;
        Ok(name)
    }

    /// The second visit: the game is watched, and the newer films are taken.
    fn it_is_watched_after_a_reload(
        &mut self,
        films: &HashMap<String, Vec<u8>>,
        catalog: Vec<u8>,
    ) -> Result<()> {
        let mut there: HashMap<_, _> = films
            .iter()
            .map(|(name, film)| (address(name), film.clone()))
            .collect();
        there.insert(address(baylee_media::PLANE_CATALOG), catalog);
        self.drive.stands_in(there)?;
        self.visit()?;
        self.until("keep the newer film", |drive| {
            let kept = store(drive)?;
            let is_film = |path: &String| {
                let name = path.strip_prefix("vista/");
                name.is_some_and(|name| films.contains_key(name))
            };
            Ok(
                kept.contains_key(&format!("vista/{}", baylee_media::PLANE_CATALOG))
                    && kept.keys().any(is_film),
            )
        })?;
        self.tell("a signed catalog and its film are kept");
        self.enter_the_lobby()?;
        self.obey(&[&format!("press {REPLAYS}"), "press 867 259"])?;
        self.until("watch the game", |drive| {
            Ok(drive.logged("a replay is shown")? > 0)
        })?;
        // The table's entrance takes five seconds, here too.
        self.obey(&["sleep 7", "key End", "sleep 2", "shot replay"])?;
        self.tell("the game is listed and watched");
        self.is_well()
    }

    /// The third visit: nobody answers for the media host, and the film kept
    /// before is what moves behind the door.
    fn the_kept_film_plays(&mut self, films: &HashMap<String, Vec<u8>>) -> Result<()> {
        self.drive.stands_in(HashMap::new())?;
        self.drive.server().forges_films(false);
        self.visit()?;
        self.until("play the kept film", |drive| Ok(film(drive)? >= RUNS))?;
        let sent = self.drive.server().films();
        ensure!(sent.is_empty(), "the page's own films play: {sent:?}");
        let asked = self.drive.asked_outside();
        ensure!(
            !asked
                .iter()
                .any(|url| films.keys().any(|name| url.ends_with(name))),
            "a kept film was fetched again: {asked:?}"
        );
        self.tell("the kept film plays");
        Ok(())
    }

    fn it_is_archived(&mut self, name: &str) -> Result<()> {
        self.enter_the_lobby()?;
        self.obey(&[&format!("press {REPLAYS}"), "press 1093 309"])?;
        let (here, away) = (format!("records/{name}"), format!("records/archive/{name}"));
        self.until("archive the game", |drive| {
            let kept = store(drive)?;
            Ok(kept.contains_key(&away) && !kept.contains_key(&here))
        })?;
        self.tell("the game is archived");
        Ok(())
    }

    fn a_report_is_sent(&mut self) -> Result<()> {
        self.obey(&["key F8", "press 800 400", "type picture"])?;
        // Review it, and send it.
        self.obey(&["press 1061 843", "press 994 715"])?;
        let report = self.until_some("send a report", |drive| {
            Ok(drive.server().reports().into_iter().next())
        })?;
        let picture = report["client"]["screenshot"]["png_base64"].as_str();
        let picture = STANDARD.decode(picture.context("a report without its picture")?)?;
        let colours = super::colours(&picture)?;
        ensure!(colours > 64, "the picture has {colours} colours: a blank");
        self.tell(&format!("a report carries a picture of {colours} colours"));
        Ok(())
    }

    /// From the door to the lobby, without signing in.
    fn enter_the_lobby(&mut self) -> Result<()> {
        self.obey(&["press 800 674"])?;
        // The door has a link where the lobby has its way to a game, and nothing
        // where the lobby has this tab.
        self.until("reach the lobby", |drive| lies_on(drive, REPLAYS))
    }
}

fn store(drive: &mut Drive) -> Result<BTreeMap<String, u64>> {
    Ok(serde_json::from_value(drive.evaluate(STORE)?)?)
}

/// The kept records that are not in the archive.
fn records(drive: &mut Drive) -> Result<Vec<String>> {
    let names = store(drive)?.into_keys();
    let names = names.filter_map(|path| Some(path.strip_prefix("records/")?.to_owned()));
    Ok(names.filter(|name| !name.contains('/')).collect())
}

/// The inputs the kept record `name` holds.
fn inputs(drive: &mut Drive, name: &str) -> Result<Vec<Value>> {
    let script = format!(
        "(async () => {{
  const root = await navigator.storage.getDirectory();
  const file = await (await root.getDirectoryHandle('records')).getFileHandle('{name}');
  const bytes = new Uint8Array(await (await file.getFile()).arrayBuffer());
  return btoa(Array.from(bytes, byte => String.fromCharCode(byte)).join(''));
}})()"
    );
    let packed = drive.evaluate(&script)?;
    let packed = STANDARD.decode(packed.as_str().context("no record")?)?;
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(&*packed).read_to_string(&mut text)?;
    let lines = text.lines().map(serde_json::from_str::<Value>);
    let lines: Vec<Value> = lines.collect::<Result<_, _>>()?;
    let inputs = lines.into_iter().filter(|line| line["kind"] == "input");
    Ok(inputs.collect())
}

/// How many of a film's pictures this visit has drawn.
fn film(drive: &mut Drive) -> Result<u64> {
    let shown = drive.evaluate("window.__watch.film")?;
    shown.as_u64().context("no number of pictures")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_served_page_trusts_this_tests_key_and_names_its_own_module() {
        let dist = tempfile::tempdir().unwrap();
        let real = "ab".repeat(32);
        let module = format!("\0asm..{real}..");
        let path = dist.path().join("baylee-client-0_bg.wasm");
        std::fs::write(dist.path().join("account-0_bg.wasm"), "the worker").unwrap();
        std::fs::write(&path, &module).unwrap();
        let hash = |bytes: &[u8]| {
            use sha2::Digest as _;
            STANDARD.encode(sha2::Sha384::digest(bytes))
        };
        let page = format!(
            "<script data-integrity=\"sha384-{}\">",
            hash(module.as_bytes())
        );
        let index = dist.path().join("index.html");
        std::fs::write(&index, page).unwrap();

        let served = rekeyed(dist.path(), &format!("{real}\n")).unwrap();
        let ours = baylee_media::hex(key().verifying_key().as_bytes());
        assert_eq!(served[&path], module.replace(&real, &ours).into_bytes());
        let page = String::from_utf8(served[&index].clone()).unwrap();
        assert!(page.contains(&hash(&served[&path])), "{page}");
        assert!(
            rekeyed(dist.path(), &"cd".repeat(32)).is_err(),
            "no such key"
        );
    }

    #[test]
    fn a_film_made_again_differs_in_its_date_alone() {
        let film = b"....mvhd\0\0\0\0\x01\x02\x03\x04pictures".to_vec();
        let mut again = film.clone();
        made_again(&mut again).unwrap();
        let differ: Vec<usize> = (0..film.len()).filter(|i| film[*i] != again[*i]).collect();
        assert_eq!(differ, [15]);
        assert!(made_again(&mut b"no film".to_vec()).is_err());
    }
}
