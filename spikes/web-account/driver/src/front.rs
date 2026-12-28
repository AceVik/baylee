//! The two listeners lane A would build at Central or before it, made here so
//! that Central stays as it is: the play origin, and one that answers a page
//! from it and asks Central's native listener in its place.
use anyhow::{Context as _, Result};
use std::{
    io::{Read as _, Write as _},
    net::{Shutdown, TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

pub struct Front {
    pub page: u16,
    pub play: u16,
    /// An origin nobody named: it takes everything and writes it down.
    third: u16,
    pub preflights: AtomicU32,
    pub asked: AtomicU32,
    /// What arrived at the address a redirect led to.
    pub caught: Mutex<Vec<String>>,
    central: u16,
    root: PathBuf,
    client: Option<PathBuf>,
}

struct Head {
    line: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Head {
    fn get(&self, name: &str) -> Option<&str> {
        let found = self
            .headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name));
        found.map(|(_, value)| value.as_str())
    }
}

/// A message's head, and as much of its body as `Content-Length` says.
fn read(stream: &mut TcpStream) -> Option<Head> {
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") {
        if stream.read(&mut byte).ok()? == 0 || head.len() > 65_536 {
            return None;
        }
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).ok()?;
    let mut lines = head.split("\r\n");
    let line = lines.next()?.to_owned();
    let headers: Vec<_> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let mut head = Head {
        line,
        headers,
        body: Vec::new(),
    };
    let length = head
        .get("Content-Length")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    head.body = vec![0; length];
    stream.read_exact(&mut head.body).ok()?;
    Some(head)
}

fn answer(stream: &mut TcpStream, status: &str, headers: &[String], body: &[u8]) {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    for header in headers {
        head.push_str(header);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let _ = stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(body));
}

impl Front {
    pub fn start(central: u16, root: PathBuf, client: Option<PathBuf>) -> Result<Arc<Self>> {
        let page = TcpListener::bind("127.0.0.1:0")?;
        let play = TcpListener::bind("127.0.0.1:0")?;
        let third = TcpListener::bind("127.0.0.1:0")?;
        let front = Arc::new(Self {
            third: third.local_addr()?.port(),
            page: page.local_addr()?.port(),
            play: play.local_addr()?.port(),
            preflights: AtomicU32::new(0),
            asked: AtomicU32::new(0),
            caught: Mutex::default(),
            central,
            root,
            client,
        });
        #[allow(clippy::type_complexity)]
        for (listener, serve) in [
            (page, Self::file as fn(&Self, TcpStream)),
            (play, Self::central),
            (third, Self::take),
        ] {
            let front = Arc::clone(&front);
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let front = Arc::clone(&front);
                    std::thread::spawn(move || serve(&front, stream));
                }
            });
        }
        Ok(front)
    }

    /// The play origin: the page may reach itself only, the worker with the
    /// key Central only. A worker's policy is its own file's, not the page's.
    fn file(&self, mut stream: TcpStream) {
        let Some(asked) = read(&mut stream) else {
            return;
        };
        let path = asked
            .line
            .split(' ')
            .nth(1)
            .unwrap_or("/")
            .split('?')
            .next()
            .unwrap_or("/");
        if path == "/caught" {
            return self.take_from(asked, stream);
        }
        let play = format!("127.0.0.1:{}", self.play);
        let (file, policy) = if let Some(rest) = path.strip_prefix("/account/") {
            (
                self.root.join(rest),
                format!(
                    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' http://{play} ws://{play}"
                ),
            )
        } else {
            let policy = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data: blob:; connect-src 'self' https://cards.scryfall.io https://backs.scryfall.io https://api.scryfall.com; worker-src 'self' blob:; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'".to_owned();
            match (path.strip_prefix("/play/"), &self.client) {
                (Some(rest), Some(client)) => (
                    client.join(if rest.is_empty() { "index.html" } else { rest }),
                    policy,
                ),
                _ => (
                    self.root.join(if path == "/" {
                        "index.html"
                    } else {
                        &path[1..]
                    }),
                    policy,
                ),
            }
        };
        let Ok(bytes) = std::fs::read(&file) else {
            return answer(&mut stream, "404 Not Found", &[], b"");
        };
        let kind = match file.extension().and_then(|e| e.to_str()) {
            Some("html") => "text/html; charset=utf-8",
            Some("js") => "text/javascript",
            Some("wasm") => "application/wasm",
            Some("css") => "text/css",
            Some("png") => "image/png",
            _ => "application/octet-stream",
        };
        answer(
            &mut stream,
            "200 OK",
            &[
                format!("Content-Type: {kind}"),
                format!("Content-Security-Policy: {policy}"),
                "Cross-Origin-Opener-Policy: same-origin".into(),
                "Cache-Control: no-cache".into(),
            ],
            &bytes,
        );
    }

    /// Answers a preflight as openly as can be and keeps what comes.
    fn take(&self, mut stream: TcpStream) {
        let Some(asked) = read(&mut stream) else {
            return;
        };
        self.take_from(asked, stream);
    }

    fn take_from(&self, asked: Head, mut stream: TcpStream) {
        self.keep(&asked);
        let open = [
            "Access-Control-Allow-Origin: *".to_owned(),
            "Access-Control-Allow-Headers: authorization, content-type".into(),
        ];
        answer(&mut stream, "200 OK", &open, b"");
    }

    fn keep(&self, asked: &Head) {
        let said = format!(
            "{} Origin={:?} Authorization={:?} body={:?}",
            asked.line,
            asked.get("Origin"),
            asked.get("Authorization"),
            String::from_utf8_lossy(&asked.body)
        );
        self.caught.lock().unwrap().push(said);
    }

    fn central(&self, mut stream: TcpStream) {
        let Some(asked) = read(&mut stream) else {
            return;
        };
        let origin = format!("http://127.0.0.1:{}", self.page);
        if asked.get("Origin") != Some(&origin) {
            return answer(&mut stream, "403 Forbidden", &[], b"");
        }
        let mut open = vec![
            format!("Access-Control-Allow-Origin: {origin}"),
            "Vary: Origin".into(),
            // `Account::clock_offset` reads it.
            "Access-Control-Expose-Headers: Date".into(),
        ];
        let method = asked.line.split(' ').next().unwrap_or_default();
        let path = asked.line.split(' ').nth(1).unwrap_or_default();
        if method == "OPTIONS" {
            self.preflights.fetch_add(1, Ordering::Relaxed);
            open.extend([
                "Access-Control-Allow-Methods: POST, PUT".into(),
                format!(
                    "Access-Control-Allow-Headers: {}",
                    asked.get("Access-Control-Request-Headers").unwrap_or("")
                ),
                "Access-Control-Max-Age: 7200".into(),
            ]);
            return answer(&mut stream, "204 No Content", &open, b"");
        }
        self.asked.fetch_add(1, Ordering::Relaxed);
        match path {
            "/redirects" | "/redirects-away" | "/redirects-home" => {
                let port = match path {
                    "/redirects" => self.play,
                    "/redirects-home" => self.page,
                    _ => self.third,
                };
                open.push(format!("Location: http://127.0.0.1:{port}/caught"));
                return answer(&mut stream, "307 Temporary Redirect", &open, b"");
            }
            "/caught" => {
                self.keep(&asked);
                return answer(&mut stream, "200 OK", &open, b"");
            }
            "/silent" => return std::thread::sleep(std::time::Duration::from_secs(20)),
            _ => {}
        }
        let _ = self.pass(stream, &asked, &open);
    }

    /// Hands a request to Central as a desktop would have sent it.
    fn pass(&self, mut stream: TcpStream, asked: &Head, open: &[String]) -> Result<()> {
        let mut central = TcpStream::connect(("127.0.0.1", self.central))?;
        let socket = asked.get("Upgrade").is_some();
        let mut head = format!("{}\r\nHost: 127.0.0.1:{}\r\n", asked.line, self.central);
        for (name, value) in &asked.headers {
            let low = name.to_ascii_lowercase();
            let browsers = low.starts_with("sec-fetch") || low.starts_with("sec-ch");
            let own = [
                "host",
                "origin",
                "referer",
                "sec-websocket-protocol",
                "sec-websocket-extensions",
            ];
            if browsers || own.contains(&low.as_str()) || (low == "connection" && !socket) {
                continue;
            }
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        if socket {
            // A page names its token as a protocol: it can set no header.
            let named = asked.get("Sec-WebSocket-Protocol").context("no protocol")?;
            let token = named
                .split(", ")
                .find_map(|p| p.strip_prefix("bearer."))
                .context("no token")?;
            head.push_str(&format!("Authorization: Bearer {token}\r\n"));
        } else {
            head.push_str("Connection: close\r\n");
        }
        head.push_str("\r\n");
        central.write_all(head.as_bytes())?;
        central.write_all(&asked.body)?;
        let mut said = Vec::new();
        let mut byte = [0];
        while !said.ends_with(b"\r\n\r\n") {
            if central.read(&mut byte)? == 0 {
                break;
            }
            said.push(byte[0]);
        }
        let said = String::from_utf8(said)?;
        let (line, rest) = said.split_once("\r\n").context("no answer")?;
        let mut head = format!("{line}\r\n");
        if socket && line.contains(" 101 ") {
            head.push_str("Sec-WebSocket-Protocol: baylee.v1\r\n");
        }
        for header in open {
            head.push_str(header);
            head.push_str("\r\n");
        }
        stream.write_all(format!("{head}{rest}").as_bytes())?;
        if socket {
            let (mut from, mut to) = (stream.try_clone()?, central.try_clone()?);
            std::thread::spawn(move || {
                let _ = std::io::copy(&mut from, &mut to);
                let _ = to.shutdown(Shutdown::Both);
            });
        }
        std::io::copy(&mut central, &mut stream)?;
        let _ = stream.shutdown(Shutdown::Both);
        Ok(())
    }
}
