//! The page's host in a smoke test: trunk's dist under `/play/` with the headers
//! `scripts/server/play.caddy` gives it, and the few answers of a gateway the
//! front door asks for.

use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Result, ensure};
use serde_json::Value;

use super::table::Table;
use crate::site::serve::{file, mime};

/// The longest body a request here has any reason to carry.
const MAX_BODY: u64 = 64 * 1024;

/// The page of baylee.app a player signs in on. This site stands in for it too.
pub(super) const WEBSITE: &str = "/authorize";
/// Where a page sends its reports whose settings name `/sink`, and how long
/// one may be: it carries a picture.
const REPORTS: &str = "/sink/client/reports";
const MAX_REPORT: u64 = 8 * 1024 * 1024;

#[derive(Default)]
struct Seen {
    files: usize,
    bytes: u64,
    /// How often the game itself was asked for.
    games: usize,
    /// The films that went out, and whether they go out with one byte changed.
    films: Vec<String>,
    forged: bool,
    reports: Vec<Value>,
    missing: BTreeSet<String>,
    signed_in: Vec<Value>,
    /// What each visit to the website's page named as the page it came from.
    left_from: Vec<String>,
    /// How often the client asked what the gateway offers.
    configs: usize,
    cookies: usize,
    /// The next code is answered `429`.
    full: bool,
    /// What was asked of the real gateway, and what it answered.
    asked: Vec<(String, u16)>,
    /// The last game's socket.
    table: Table,
}

/// The cookie a sign-in sets, as the gateway spells it on plain http.
const COOKIE: &str = "baylee-play=5e55; Path=/; HttpOnly; SameSite=Strict";

/// Baylee's own page on this machine: where it stands, and the addresses of a
/// Central of this machine's (baylee-central `cargo xtask dev-site`). The build is one
/// with `BAYLEE_ACCOUNT_LOCAL=1`.
#[derive(Clone, Debug, clap::Args)]
pub(super) struct Own {
    /// Serve it as Baylee's own page at `http://127.0.0.1:PORT`.
    #[arg(long = "own", value_name = "PORT", conflicts_with = "gateway")]
    pub(super) port: Option<u16>,
    /// Another `web drive` serves it at that port already: only open a browser on
    /// it, for a second player.
    #[arg(long, requires = "port")]
    served: bool,
    /// Central itself.
    #[arg(long, default_value = "http://127.0.0.1:28790")]
    central: String,
    /// Its listener for the page.
    #[arg(long, default_value = "http://127.0.0.1:28796")]
    listener: String,
    /// The website.
    #[arg(long, default_value = "http://127.0.0.1:28794")]
    site: String,
    /// The Tower.
    #[arg(long, default_value = "http://127.0.0.1:28795")]
    tower: String,
    /// The gateways the page may reach.
    #[arg(long, value_delimiter = ',', default_value = "http://127.0.0.1:28766")]
    gateways: Vec<String>,
}

impl Own {
    /// The snippet's policy with this machine's addresses.
    fn policy(&self, caddy: &str) -> String {
        let both = |origin: &String| {
            let host = origin.trim_start_matches("http://");
            format!("http://{host} ws://{host}")
        };
        let gateways: Vec<String> = self.gateways.iter().map(both).collect();
        caddy
            .replace(
                "https://central.baylee.app/v1/page https://central.baylee.app/v1/page/ \
                 wss://central.baylee.app/v1/page/",
                &both(&self.listener),
            )
            .replace(
                "wss://tower.baylee.app/",
                &format!("{}/", self.tower.replacen("http", "ws", 1)),
            )
            .replace(baylee_ops::page_site::GATEWAYS, &gateways.join(" "))
    }

    /// A file of the page, told where it stands and where Central is.
    fn told(&self, name: &str, body: Vec<u8>) -> Vec<u8> {
        let (from, to) = match (name, self.port) {
            ("boot.js", Some(port)) => (
                "https://play.baylee.app".to_owned(),
                format!("http://127.0.0.1:{port}"),
            ),
            ("index.html", _) => (
                ".js\" data-account-integrity=".to_owned(),
                format!(
                    ".js?central={}&amp;page={}&amp;site={}\" data-account-integrity=",
                    self.central, self.listener, self.site
                ),
            ),
            _ => return body,
        };
        let mut told = String::from_utf8_lossy(&body).replacen(&from, &to, 1);
        // The digest of a `boot.js` that says where it is on this machine.
        if name == "index.html"
            && let Some((before, rest)) = told.split_once("boot.js\" integrity=\"")
            && let Some((_, after)) = rest.split_once('"')
        {
            told = format!("{before}boot.js\"{after}");
        }
        told.into_bytes()
    }
}

struct Site {
    dist: PathBuf,
    headers: String,
    /// Baylee's own page, and no gateway's.
    own: Option<Own>,
    /// A real gateway behind the page, in the place of the few answers here.
    gateway: Option<SocketAddr>,
    /// What is sent in the place of the build's own files.
    instead: HashMap<PathBuf, Vec<u8>>,
    seen: Mutex<Seen>,
}

pub(super) struct Server {
    port: u16,
    site: Arc<Site>,
}

/// The headers of `play.caddy`'s one `header` block, as Caddy would send them
/// from `host`.
fn headers(caddy: &str, host: &str) -> Result<String> {
    let mut out = String::new();
    for (name, value) in baylee_ops::page_site::named(caddy)? {
        // The host here is loopback http, which no browser holds to https.
        if name != "Strict-Transport-Security" {
            let value = value.replace("{host}", host);
            for part in [&name, ": ", &value, "\r\n"] {
                out.push_str(part);
            }
        }
    }
    Ok(out)
}

impl Server {
    pub(super) fn start(root: &Path, dist: &Path) -> Result<Self> {
        Self::before(root, dist, None, None, HashMap::new())
    }

    /// As [`Self::start`], with everything outside `/play` answered by the
    /// gateway at `gateway`, as Caddy hands it on, or as Baylee's `own` page with
    /// none behind it, and with `instead` in the place of the files of `dist` it
    /// names.
    pub(super) fn before(
        root: &Path,
        dist: &Path,
        gateway: Option<SocketAddr>,
        own: Option<Own>,
        mut instead: HashMap<PathBuf, Vec<u8>>,
    ) -> Result<Self> {
        ensure!(
            dist.join("index.html").is_file(),
            "{} is no trunk build",
            dist.display()
        );
        let own = own.filter(|own| own.port.is_some());
        let caddy = match &own {
            Some(own) => own.policy(&std::fs::read_to_string(
                root.join("scripts/server/play-app.caddy"),
            )?),
            None => std::fs::read_to_string(root.join("scripts/server/play.caddy"))?,
        };
        if let Some(own) = &own {
            for name in ["index.html", "boot.js"] {
                let told = own.told(name, std::fs::read(dist.join(name))?);
                instead.insert(dist.join(name), told);
            }
        }
        let wanted = own.as_ref().and_then(|own| own.port).unwrap_or(0);
        let listener = match &own {
            Some(own) if own.served => None,
            _ => Some(TcpListener::bind(("127.0.0.1", wanted))?),
        };
        let port = match &listener {
            Some(listener) => listener.local_addr()?.port(),
            None => wanted,
        };
        let site = Arc::new(Site {
            dist: dist.canonicalize()?,
            headers: headers(&caddy, &format!("127.0.0.1:{port}"))?,
            own,
            gateway,
            instead: instead
                .into_iter()
                .map(|(path, body)| Ok((path.canonicalize()?, body)))
                .collect::<Result<_>>()?,
            seen: Mutex::default(),
        });
        let serving = Arc::clone(&site);
        std::thread::spawn(move || {
            for stream in listener.iter().flat_map(TcpListener::incoming).flatten() {
                let site = Arc::clone(&serving);
                // A browser that hung up is no failure of the page.
                std::thread::spawn(move || site.answer(&stream));
            }
        });
        Ok(Self { port, site })
    }

    pub(super) fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    /// Where the page is opened.
    pub(super) fn door(&self) -> &'static str {
        if self.site.own.is_some() {
            "/"
        } else {
            "/play/"
        }
    }

    fn seen<T>(&self, read: impl FnOnce(&Seen) -> T) -> T {
        read(&self.site.seen.lock().expect("nothing panics holding it"))
    }

    /// How many files the page took so far.
    pub(super) fn files(&self) -> usize {
        self.seen(|seen| seen.files)
    }

    /// How many bytes they came to as they were sent.
    pub(super) fn bytes(&self) -> u64 {
        self.seen(|seen| seen.bytes)
    }

    /// From now on every film has one byte changed, or none any more.
    pub(super) fn forges_films(&self, forged: bool) {
        let mut seen = self.site.seen.lock().expect("nothing panics holding it");
        seen.forged = forged;
        seen.films.clear();
    }

    /// The films the page was sent since then.
    pub(super) fn films(&self) -> Vec<String> {
        self.seen(|seen| seen.films.clone())
    }

    /// The reports the page sent.
    pub(super) fn reports(&self) -> Vec<Value> {
        self.seen(|seen| seen.reports.clone())
    }

    /// How often the game's WebAssembly was fetched.
    pub(super) fn games(&self) -> usize {
        self.seen(|seen| seen.games)
    }

    /// What the page asked for under `/play/` that the build does not hold.
    pub(super) fn missing(&self) -> BTreeSet<String> {
        self.seen(|seen| seen.missing.clone())
    }

    /// How many questions for the session came with the sign-in's cookie.
    pub(super) fn cookies(&self) -> usize {
        self.seen(|seen| seen.cookies)
    }

    /// The next code comes at a full moment, and is to come again.
    pub(super) fn is_full(&self) {
        let mut seen = self.site.seen.lock().expect("nothing panics holding it");
        seen.full = true;
    }

    /// What was asked of the real gateway, with its answers.
    pub(super) fn asked(&self) -> Vec<String> {
        self.seen(|seen| {
            let said = seen.asked.iter();
            said.map(|(what, answer)| format!("{what} {answer}"))
                .collect()
        })
    }

    /// How often the gateway did what `pattern` asks: `POST /games/*/start`,
    /// where a star is any one part of the path.
    pub(super) fn answered(&self, pattern: &str) -> usize {
        self.seen(|seen| {
            let done = seen
                .asked
                .iter()
                .filter(|(_, answer)| (200..300).contains(answer));
            done.filter(|(what, _)| is_like(what, pattern)).count()
        })
    }

    /// What the last game's socket told the page.
    pub(super) fn table<T>(&self, read: impl FnOnce(&Table) -> T) -> T {
        self.seen(|seen| read(&seen.table))
    }

    /// How often the client asked what the gateway offers.
    pub(super) fn configs(&self) -> usize {
        self.seen(|seen| seen.configs)
    }

    /// What each visit to the website's page named as the page it came from.
    pub(super) fn left_from(&self) -> Vec<String> {
        self.seen(|seen| seen.left_from.clone())
    }

    /// Every sign-in the gateway was asked to finish.
    pub(super) fn signed_in(&self) -> Vec<Value> {
        self.seen(|seen| seen.signed_in.clone())
    }
}

impl Site {
    fn answer(&self, stream: &TcpStream) -> Result<()> {
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let mut head = line.clone();
        let target = line.split(' ').nth(1).unwrap_or("/").to_owned();
        let path = target.split('?').next().unwrap_or("/");
        let most = if path == REPORTS {
            MAX_REPORT
        } else {
            MAX_BODY
        };
        let (mut length, mut known, mut packings) = (0, false, String::new());
        let mut wanted = String::new();
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header)? == 0 || header == "\r\n" {
                break;
            }
            if !header.to_ascii_lowercase().starts_with("connection:") || header.contains("pgrade")
            {
                head.push_str(&header);
            }
            known |= header.to_ascii_lowercase().starts_with("cookie:")
                && header.contains("baylee-play=5e55");
            if let Some(value) = header.to_ascii_lowercase().strip_prefix("accept-encoding:") {
                value.clone_into(&mut packings);
            }
            if let Some(value) = header.to_ascii_lowercase().strip_prefix("range:") {
                value.clone_into(&mut wanted);
            }
            if let Some(value) = header.to_ascii_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse::<u64>()?.min(most);
            }
        }
        let mut body = Vec::new();
        reader.take(length).read_to_end(&mut body)?;
        if let Some(gateway) = self.gateway
            && !path.starts_with("/play")
        {
            return self.hand_on(stream, gateway, head, &body);
        }
        if self.own.is_some() {
            let rest = path.strip_prefix("/play").unwrap_or(path);
            return self.file(stream, rest, &packings, &wanted);
        }
        match path.strip_prefix("/play") {
            // A page of the same origin that loads nothing.
            Some("/keep") => send(stream, "200 OK", "text/html", &self.headers, b"<p>keep"),
            Some(rest) => self.file(stream, rest, &packings, &wanted),
            None if path == WEBSITE => {
                let named = head.lines().find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("referer").then(|| value.trim())
                });
                let mut seen = self.seen.lock().expect("nothing panics holding it");
                seen.left_from.push(named.unwrap_or_default().to_owned());
                drop(seen);
                send(stream, "200 OK", "text/html", "", b"<p>website")
            }
            None => self.gateway(stream, path, &body, known),
        }
    }

    fn file(&self, stream: &TcpStream, rest: &str, packings: &str, wanted: &str) -> Result<()> {
        let Some(found) = file(&self.dist, rest) else {
            let mut seen = self.seen.lock().expect("nothing panics holding it");
            seen.missing.insert(rest.to_owned());
            drop(seen);
            return send(stream, "404 Not Found", "text/plain", &self.headers, b"");
        };
        let instead = self.instead.get(&found);
        // Packed beside itself, as `precompressed` hands it out.
        let packed = [("zstd", "zst"), ("br", "br")]
            .into_iter()
            .filter(|_| instead.is_none())
            .find_map(|(name, ending)| {
                let mut beside = found.clone().into_os_string();
                beside.push(format!(".{ending}"));
                let beside = PathBuf::from(beside);
                (packings.split(',').any(|p| p.trim() == name) && beside.is_file()).then_some((
                    beside,
                    format!("Content-Encoding: {name}\r\n{}", self.headers),
                ))
            });
        let (from, headers) = packed.unwrap_or_else(|| (found.clone(), self.headers.clone()));
        let mut body = instead.map_or_else(|| std::fs::read(from), |body| Ok(body.clone()))?;
        let film = rest.contains("/loops/");
        let mut seen = self.seen.lock().expect("nothing panics holding it");
        if film && seen.forged {
            // Among the pictures: the container's head stays a film's.
            let middle = body.len() / 2;
            body[middle] ^= 1;
        }
        seen.files += 1;
        seen.bytes += body.len() as u64;
        seen.games += usize::from(found.extension().is_some_and(|end| end == "wasm"));
        drop(seen);
        let kind = mime(&found);
        // A browser reads a recording in parts.
        let Some((from, to)) = part(wanted, body.len()) else {
            let headers = format!("Accept-Ranges: bytes\r\n{headers}");
            send(stream, "200 OK", kind, &headers, &body)?;
            if film {
                let mut seen = self.seen.lock().expect("nothing panics holding it");
                seen.films.push(rest.to_owned());
            }
            return Ok(());
        };
        let headers = format!(
            "Content-Range: bytes {from}-{to}/{}\r\n{headers}",
            body.len()
        );
        send(
            stream,
            "206 Partial Content",
            kind,
            &headers,
            &body[from..=to],
        )
    }

    fn gateway(&self, stream: &TcpStream, path: &str, body: &[u8], known: bool) -> Result<()> {
        let json = "application/json";
        match path {
            "/auth/config" => {
                send(
                    stream,
                    "200 OK",
                    json,
                    "",
                    br#"{"registration_enabled":false,"registration":"open","guests_enabled":false,"central":true,"web_sign_in":true,"auth_mode":"central","clocks":[]}"#,
                )?;
                let mut seen = self.seen.lock().expect("nothing panics holding it");
                seen.configs += 1;
                Ok(())
            }
            "/auth/browser/login" => {
                let asked = serde_json::from_slice(body).unwrap_or(Value::Null);
                let mut seen = self.seen.lock().expect("nothing panics holding it");
                seen.signed_in.push(asked);
                let full = std::mem::take(&mut seen.full);
                drop(seen);
                if full {
                    return send(stream, "429 Too Many Requests", json, "", b"");
                }
                let cookie = format!("Set-Cookie: {COOKIE}\r\n");
                send(stream, "204 No Content", json, &cookie, b"")
            }
            // Nobody stays signed in: what the door looks like to a newcomer.
            "/auth/browser/resume" => {
                let mut seen = self.seen.lock().expect("nothing panics holding it");
                seen.cookies += usize::from(known);
                drop(seen);
                let gone = format!("Set-Cookie: {COOKIE}; Max-Age=0\r\n");
                send(stream, "401 Unauthorized", json, &gone, b"")
            }
            REPORTS => {
                let report = serde_json::from_slice(body).unwrap_or(Value::Null);
                let mut seen = self.seen.lock().expect("nothing panics holding it");
                seen.reports.push(report);
                drop(seen);
                let taken = br#"{"report_id":"01890000-0000-7000-8000-000000000000"}"#;
                send(stream, "201 Created", json, "", taken)
            }
            _ => send(stream, "404 Not Found", json, "", b"{}"),
        }
    }
}

/// The first and last byte of `bytes=FROM-[TO]`, of a file `length` long.
fn part(wanted: &str, length: usize) -> Option<(usize, usize)> {
    let (from, to) = wanted.trim().strip_prefix("bytes=")?.split_once('-')?;
    let from = from.parse().ok().filter(|from| *from < length)?;
    let to = to
        .parse()
        .map_or(length - 1, |to: usize| to.min(length - 1));
    (from <= to).then_some((from, to))
}

impl Site {
    /// One request to the real gateway and its answer back, sockets included.
    /// The connection carries nothing after it, so the next one is looked at
    /// again.
    fn hand_on(
        &self,
        stream: &TcpStream,
        gateway: SocketAddr,
        mut head: String,
        body: &[u8],
    ) -> Result<()> {
        let what = asked_for(&head);
        let game = is_like(&what, "GET /games/*/ws");
        if game {
            self.seen.lock().expect("nothing panics holding it").table = Table::default();
        }
        if !head.to_ascii_lowercase().contains("\nupgrade:") {
            head.push_str("Connection: close\r\n");
        }
        head.push_str("\r\n");
        let mut there = TcpStream::connect(gateway)?;
        there.write_all(head.as_bytes())?;
        there.write_all(body)?;
        let (mut from, mut to) = (stream.try_clone()?, there.try_clone()?);
        std::thread::spawn(move || {
            let _ = std::io::copy(&mut from, &mut to);
            let _ = to.shutdown(std::net::Shutdown::Write);
        });
        let (mut back, mut part, mut first) = (stream, vec![0; 64 * 1024], true);
        while let Ok(length @ 1..) = there.read(&mut part) {
            let part = &part[..length];
            // Told to the page first: what is known here it can already act on.
            let gone = back.write_all(part).is_err();
            let mut seen = self.seen.lock().expect("nothing panics holding it");
            if std::mem::take(&mut first) {
                seen.asked.push((what.clone(), answer(part)));
            }
            if game {
                seen.table.hear(part);
            }
            drop(seen);
            if gone {
                break;
            }
        }
        let _ = stream.shutdown(std::net::Shutdown::Both);
        Ok(())
    }
}

/// `POST /decks` of a request's first line; what follows a `?` stays out.
fn asked_for(head: &str) -> String {
    let mut words = head.split_ascii_whitespace();
    let (how, target) = (words.next().unwrap_or(""), words.next().unwrap_or("/"));
    format!("{how} {}", target.split('?').next().unwrap_or("/"))
}

/// The status in an answer's first line, 0 for none.
fn answer(head: &[u8]) -> u16 {
    let line = head.split(|byte| *byte == b'\r').next().unwrap_or(&[]);
    let line = String::from_utf8_lossy(line);
    let status = line.split(' ').nth(1);
    status.and_then(|status| status.parse().ok()).unwrap_or(0)
}

fn is_like(what: &str, pattern: &str) -> bool {
    let (what, pattern) = (what.split('/'), pattern.split('/'));
    what.clone().count() == pattern.clone().count()
        && what.zip(pattern).all(|(a, b)| b == "*" || a == b)
}

fn send(mut stream: &TcpStream, status: &str, kind: &str, more: &str, body: &[u8]) -> Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n{more}Connection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_known_by_its_method_and_path() {
        let asked = asked_for("POST /lobby/games/01a2/start?x=1 HTTP/1.1\r\nHost: h\r\n");
        assert_eq!(asked, "POST /lobby/games/01a2/start");
        assert!(is_like(&asked, "POST /lobby/games/*/start"));
        assert!(!is_like(&asked, "POST /lobby/games"));
        assert!(!is_like(&asked, "GET /lobby/games/*/start"));
        assert_eq!(answer(b"HTTP/1.1 201 Created\r\nA: b\r\n\r\n"), 201);
        assert_eq!(answer(b""), 0);
    }

    #[test]
    fn a_part_of_a_file_stays_inside_it() {
        assert_eq!(part(" bytes=0-\r\n", 10), Some((0, 9)));
        assert_eq!(part("bytes=4-6", 10), Some((4, 6)));
        assert_eq!(part("bytes=4-60", 10), Some((4, 9)));
        assert_eq!(part("bytes=10-", 10), None);
        assert_eq!(part("bytes=6-4", 10), None);
        assert_eq!(part("", 10), None);
    }

    /// The snippet that ships is the one the smoke test serves under.
    #[test]
    fn the_headers_are_the_snippets_own() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let caddy = std::fs::read_to_string(root.join("scripts/server/play.caddy")).unwrap();
        let headers = headers(&caddy, "127.0.0.1:1").unwrap();
        assert!(headers.contains("script-src 'self' 'wasm-unsafe-eval'"));
        assert!(headers.contains("wss://127.0.0.1:1 "), "{headers}");
        assert!(headers.contains("\r\nCross-Origin-Opener-Policy: same-origin\r\n"));
        assert!(
            !headers.contains('"') && !headers.contains("{host}"),
            "{headers}"
        );
        assert!(!headers.contains("Strict-Transport-Security"));
        for line in headers.lines() {
            assert!(line.contains(": "), "{line}");
        }
    }
}
