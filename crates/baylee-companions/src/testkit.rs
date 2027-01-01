//! A release of a test's own: packages signed with the test's key, and a
//! server on loopback that hands them out, or cuts, bends and withholds them.
//! In tests and in builds with `test-source` only.

use baylee_package::{Built, Names, PROGRAMS, pack, release_tag, sign, signing_key};
use ed25519_dalek::SigningKey;
use std::collections::HashMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long things take in the tests: a new release has four seconds to come
/// up, and has shown enough two seconds after a game was played on it.
#[must_use]
pub fn pace() -> crate::supervisor::Pace {
    let ms = Duration::from_millis;
    crate::supervisor::Pace {
        tick: ms(20),
        look: ms(300),
        retry: ms(100),
        retry_most: ms(400),
        first_word: ms(5000),
        healthy: ms(4000),
        again: ms(50),
        again_most: ms(400),
        steady: ms(10_000),
        gateway_stops: ms(5000),
        part_stops: ms(5000),
        notes: ms(1000),
        trial_with_a_game: ms(2000),
        trial: ms(3_600_000),
        closes: ms(3_600_000),
        waits_most: ms(7_200_000),
        said_before: ms(1000),
        heard: ms(200),
        restart_waits: ms(3_600_000),
    }
}

/// What the server does with a path.
#[derive(Clone, Debug)]
pub enum Answer {
    /// Sends it whole.
    Whole(Vec<u8>),
    /// Says how long it is, sends half and hangs up.
    Half(Vec<u8>),
    /// Never stops sending.
    Endless,
    /// Sends a byte now and then, and never all of them.
    Drips,
    /// Sends it whole whatever part of it was asked for.
    Unranged(Vec<u8>),
    /// Sends the caller elsewhere.
    Redirect(String),
    /// Has no such file.
    Missing,
}

type Paths = Arc<Mutex<HashMap<String, Answer>>>;

/// The server; it stands until the test's process ends.
#[derive(Clone, Debug)]
pub struct Server {
    /// `http://127.0.0.1:<port>`.
    pub base: String,
    paths: Paths,
    asked: Arc<Mutex<Vec<String>>>,
    /// From which byte on, for each of `asked`.
    from: Arc<Mutex<Vec<usize>>>,
}

impl Server {
    /// Starts one with nothing to give.
    ///
    /// # Panics
    /// Loopback has no free port.
    #[must_use]
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = Self {
            base,
            paths: Arc::default(),
            asked: Arc::default(),
            from: Arc::default(),
        };
        let own = server.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let own = own.clone();
                std::thread::spawn(move || own.answer(stream));
            }
        });
        server
    }

    /// What `path` is answered with from now on.
    ///
    /// # Panics
    /// Another test thread panicked while it held the paths.
    pub fn put(&self, path: &str, answer: Answer) {
        self.paths.lock().unwrap().insert(path.to_owned(), answer);
    }

    /// Answers `path` with the same bytes in another way from now on.
    ///
    /// # Panics
    /// As [`Self::put`], and where it has nothing whole or half to give.
    pub fn change(&self, path: &str, how: impl FnOnce(Vec<u8>) -> Answer) {
        let mut paths = self.paths.lock().unwrap();
        let bytes = match paths.remove(path) {
            Some(Answer::Whole(bytes) | Answer::Half(bytes)) => bytes,
            other => panic!("{path}: {other:?}"),
        };
        paths.insert(path.to_owned(), how(bytes));
    }

    /// Every path asked for so far.
    ///
    /// # Panics
    /// As [`Self::put`].
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }

    /// From which byte on each of [`Self::asked`] was.
    ///
    /// # Panics
    /// As [`Self::put`].
    #[must_use]
    pub fn from(&self) -> Vec<usize> {
        self.from.lock().unwrap().clone()
    }

    fn answer(&self, stream: TcpStream) -> Option<()> {
        let mut reader = BufReader::new(stream.try_clone().ok()?);
        let mut stream = stream;
        loop {
            let mut first = String::new();
            if reader.read_line(&mut first).ok()? == 0 {
                return None;
            }
            let mut from = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).ok()? <= 2 {
                    break;
                }
                let line = line.trim().to_ascii_lowercase();
                if let Some(range) = line.strip_prefix("range: bytes=") {
                    from = range.trim_end_matches('-').parse().ok()?;
                }
            }
            let path = first.split(' ').nth(1)?.to_owned();
            let answer = self.paths.lock().unwrap().get(&path).cloned();
            self.asked.lock().unwrap().push(path);
            self.from.lock().unwrap().push(from);
            let head = |status: &str, more: &str| format!("HTTP/1.1 {status}\r\n{more}\r\n");
            let length = |n: usize| format!("Content-Length: {n}\r\n");
            let begin = |bytes: &[u8]| {
                let all = bytes.len();
                if from == 0 {
                    head("200 OK", &length(all))
                } else {
                    let range = format!("Content-Range: bytes {from}-{}/{all}\r\n", all - 1);
                    head("206 Partial Content", &(length(all - from) + &range))
                }
            };
            match answer {
                None | Some(Answer::Missing) => stream
                    .write_all(head("404 Not Found", &length(0)).as_bytes())
                    .ok()?,
                Some(Answer::Whole(bytes)) => {
                    stream.write_all(begin(&bytes).as_bytes()).ok()?;
                    stream.write_all(&bytes[from..]).ok()?;
                }
                Some(Answer::Unranged(bytes)) => {
                    stream
                        .write_all(head("200 OK", &length(bytes.len())).as_bytes())
                        .ok()?;
                    stream.write_all(&bytes).ok()?;
                }
                Some(Answer::Half(bytes)) => {
                    stream.write_all(begin(&bytes).as_bytes()).ok()?;
                    let rest = &bytes[from..];
                    stream.write_all(&rest[..rest.len() / 2]).ok()?;
                    return None;
                }
                Some(Answer::Drips) => {
                    stream
                        .write_all(head("200 OK", "Connection: close\r\n").as_bytes())
                        .ok()?;
                    loop {
                        stream.write_all(b" ").ok()?;
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
                Some(Answer::Endless) => {
                    stream
                        .write_all(head("200 OK", "Connection: close\r\n").as_bytes())
                        .ok()?;
                    loop {
                        stream.write_all(&[7; 4096]).ok()?;
                    }
                }
                Some(Answer::Redirect(to)) => stream
                    .write_all(
                        head("302 Found", &format!("Location: {to}\r\n{}", length(0))).as_bytes(),
                    )
                    .ok()?,
            }
        }
    }
}

/// The test's key.
///
/// # Panics
/// Never: the seed is a constant.
#[must_use]
pub fn key() -> SigningKey {
    signing_key("BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=").unwrap()
}

/// One version's package, as the pipeline makes it.
#[derive(Clone, Debug)]
pub struct Release {
    /// Its version.
    pub version: String,
    /// The manifest's bytes.
    pub manifest: Vec<u8>,
    /// Its signature.
    pub signature: Vec<u8>,
    /// The archive.
    pub archive: Vec<u8>,
}

impl Release {
    /// Packs `version` at `commit`. The programs a gateway needs are taken
    /// from `programs` where they lie there; every other is a few bytes.
    ///
    /// # Panics
    /// A file cannot be read or written.
    #[must_use]
    pub fn pack(version: &str, commit: &str, programs: &Path, signer: &SigningKey) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let built = dir.path().join("built");
        std::fs::create_dir(&built).unwrap();
        for name in PROGRAMS {
            let own = programs.join(name);
            if own.is_file() {
                std::fs::copy(own, built.join(name)).unwrap();
            } else {
                std::fs::write(built.join(name), format!("{name} {version}\n")).unwrap();
            }
        }
        let out = dir.path().join("out");
        let manifest = pack(
            &Built {
                programs: &built,
                version,
                commit,
                glibc: baylee_package::GLIBC,
                run: "",
                rustc: "rustc 1.0.0",
                profiles: &[],
                trees: &[],
            },
            &out,
        )
        .unwrap();
        Self {
            version: version.into(),
            signature: sign(signer, &manifest).into_bytes(),
            archive: std::fs::read(out.join(Names::of(version).archive)).unwrap(),
            manifest,
        }
    }

    /// Where a server has one of its files.
    #[must_use]
    pub fn path(&self, name: &str) -> String {
        let tag = release_tag(&format!("v{}", self.version));
        format!("/download/{tag}/{name}")
    }

    /// Publishes the server package.
    pub fn publish(&self, server: &Server) {
        let names = Names::of(&self.version);
        server.put(
            &self.path(&names.manifest),
            Answer::Whole(self.manifest.clone()),
        );
        server.put(
            &self.path(&names.signature),
            Answer::Whole(self.signature.clone()),
        );
        server.put(
            &self.path(&names.archive),
            Answer::Whole(self.archive.clone()),
        );
    }
}
