//! The same in a browser: the page `examples/trial.rs` of `baylee-account-page`
//! signs in through the account's worker, with a stand-in Central in another
//! origin and the content policy such a page has (`cargo dev account-page`).
use super::{Central, central, job};
use crate::clerk::Clerk;
use std::{
    ffi::OsString,
    io::{Read as _, Write as _},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    pin::pin,
    process::{Child, Command, Stdio},
    task::Context,
    time::{Duration, Instant},
};

/// Closed again whatever happens.
struct Browser(Child, PathBuf);

impl Browser {
    /// Opens `address` with a profile of its own.
    fn opened_at(browser: OsString, address: String) -> Self {
        let profile =
            std::env::temp_dir().join(format!("baylee-account-page-{}", uuid::Uuid::now_v7()));
        let program = Command::new(browser)
            .args([
                "--headless=new",
                "--no-first-run",
                "--disable-gpu",
                "--mute-audio",
                "--no-default-browser-check",
                "--disable-background-networking",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(address)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Self(program, profile)
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        // Its helpers end a moment later, and until then one may make the folder
        // again: it is gone when it stays away for a second.
        let mut away = 0;
        for _ in 0..100 {
            let _ = std::fs::remove_dir_all(&self.1);
            away = if self.1.exists() { 0 } else { away + 1 };
            if away == 10 {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[test]
#[ignore = "needs a browser and the built page: cargo dev account-page"]
fn a_page_gets_the_desktops_answers_and_never_the_session() {
    let page = PathBuf::from(std::env::var_os("BAYLEE_ACCOUNT_PAGE").expect("the built page"));
    let browser = std::env::var_os("BAYLEE_BROWSER").expect("a Chrome or Chromium");
    let central = Central::new();
    let mut here = Vec::new();
    let mut clerk = Clerk::new(central.account());
    central.be_busy_once();
    let mut context = Context::from_waker(std::task::Waker::noop());
    let jobs = async {
        job(&mut clerk, &mut here).await;
        clerk.check_active().await.unwrap();
    };
    assert!(pin!(jobs).poll(&mut context).is_ready());
    let asked_here = central.asked();
    assert!(central.waited().is_some());
    central.start_over();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let page_at = format!("{origin}/?central={}", central.endpoint().origin());
    central.send_back_to(page_at.clone());
    let _browser = Browser::opened_at(browser, page_at);
    let (mut memory, mut worker) = (Vec::new(), Vec::new());
    let (mut asked, mut waited) = (Vec::new(), None);
    let until = Instant::now() + Duration::from_secs(90);
    let said: serde_json::Value = loop {
        assert!(Instant::now() < until, "the page said nothing");
        let Ok((stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        };
        match serve(stream, &page, central.endpoint().origin()) {
            Some((what, body)) if what == "/memory" => {
                memory = body;
                (asked, waited) = (central.asked(), central.waited());
            }
            Some((what, body)) if what == "/worker-memory" => worker = body,
            Some((what, _)) if what == "/signed-in" => {
                central.forget_what_was_asked();
                central.be_busy_once();
            }
            Some((_, body)) => break serde_json::from_slice(&body).unwrap(),
            None => {}
        }
    };
    assert_eq!(said["error"], serde_json::Value::Null, "{said}");
    // Nobody, then the account: back from the website and after a reload.
    let own = format!("{:?}", central::OWN);
    assert_eq!(
        said["who"],
        serde_json::json!(["nobody", own, own, "nobody"])
    );
    assert_eq!(said["address"], "", "the code left the address");
    assert_eq!(said["listens"], true, "the shipped start script");

    // Only the website's consent page is told where the player comes from.
    assert_eq!(
        central.referrers(),
        [("/authorize-page".to_owned(), format!("{origin}/"))]
    );
    assert_eq!(
        said["beside"],
        serde_json::json!(["https://example.org/", "_blank", "noopener,noreferrer"])
    );

    // The same answers, in the same order, by the same requests.
    let there: Vec<String> = serde_json::from_value(said["answers"].clone()).unwrap();
    assert_eq!(here, there);
    assert_eq!(asked_here, asked);
    assert_eq!(central.asked().last().unwrap()["operation"], "logout");
    assert_eq!(said["order"], serde_json::json!([here.len(), true]));
    // And a busy Central is left in peace as long as it is from a desktop.
    assert!(waited.unwrap() >= Duration::from_millis(100));
    assert_eq!(said["lives"], false, "signed out");

    // What crossed is in the game's memory. The session is in the worker's alone.
    let holds = |memory: &[u8], what: &str| {
        let what = what.as_bytes();
        memory.windows(what.len()).any(|at| at == what)
    };
    assert!(holds(&memory, "https://gate.example"));
    assert!(holds(&worker, central::TOKEN));
    assert!(!holds(&memory, central::TOKEN));

    // What is kept is there after a reload, for its owner alone, and once.
    let kept = &said["kept"];
    assert_eq!(kept["plain_in_the_record"], false, "{kept}");
    assert_eq!(kept["export"], "InvalidAccessError", "{kept}");
    let after = &said["after"];
    assert_eq!(
        after["own"],
        serde_json::json!((1..=96).collect::<Vec<u8>>())
    );
    assert_eq!(after["others"], serde_json::Value::Null);
    assert_eq!(after["own_after_that"], serde_json::Value::Null);
    assert_eq!(after["forgotten"], serde_json::Value::Null);
}

/// Serves one of the page's files, or takes what the page says.
fn serve(mut stream: TcpStream, page: &Path, central: &str) -> Option<(String, Vec<u8>)> {
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") {
        // A browser opens connections it does not use.
        stream.read_exact(&mut byte).ok()?;
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    let mut words = head.split_whitespace();
    let (method, target) = (words.next()?, words.next()?);
    let path = target.split('?').next()?;
    if method == "POST" {
        let length = head
            .lines()
            .find_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length: ")?
                    .parse()
                    .ok()
            })
            .unwrap_or(0);
        let mut body = vec![0; length];
        stream.read_exact(&mut body).unwrap();
        let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
        return Some((path.to_owned(), body));
    }
    let name = if path == "/" {
        "index.html"
    } else {
        &path[1..]
    };
    let body = (!name.contains('/'))
        .then(|| std::fs::read(page.join(name)).ok())
        .flatten();
    let kind = match name.rsplit('.').next() {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        _ => "application/wasm",
    };
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Referrer-Policy: no-referrer\r\n\
         Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; \
         worker-src 'self'; connect-src 'self' {central}\r\nConnection: close\r\n\r\n",
        if body.is_some() {
            "200 OK"
        } else {
            "404 Not Found"
        },
        body.as_ref().map_or(0, Vec::len),
    );
    let _ = stream.write_all(&[head.as_bytes(), &body.unwrap_or_default()].concat());
    None
}
