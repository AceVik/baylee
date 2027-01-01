//! Whether Baylee's own page is sent under the headers that
//! `scripts/server/play-app.caddy` names, asked of the server as a browser asks.
//! Reading the snippet proves too little: its policy takes in a file, and a policy
//! with a line break in it is one that HTTP/2 leaves out without a word.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail, ensure};
pub use central_api::Deployment;

/// Where the policy takes the gateways in.
pub const GATEWAYS: &str = "{file./etc/caddy/baylee-page-gateways}";
/// The longest line Caddy is given: a policy the size of a browser's own limits
/// for headers is no policy.
const MOST_LINE: usize = 32 << 10;

/// `scripts/server/play-app.caddy`, which is live's, as `here` serves it: its own page,
/// and in the policy its own Central and its own Tower. Staging is tried under live's
/// very policy, so the addresses are all that differs.
#[must_use]
pub fn block(live: &str, here: Deployment) -> String {
    let host = |origin: &'static str| origin.trim_start_matches("https://");
    [Deployment::play, Deployment::central, Deployment::tower]
        .into_iter()
        .fold(live.to_owned(), |said, name| {
            said.replace(host(name(Deployment::Live)), host(name(here)))
        })
}

/// Which deployment a settings file says it is, by its `DEPLOYMENT`: live where it says
/// nothing, and `staging` is the only word, as in Central's own.
///
/// # Errors
/// Any other word.
pub fn deployment(said: Option<&str>) -> Result<Deployment> {
    match said {
        None => Ok(Deployment::Live),
        Some(word) if word == Deployment::Staging.name() => Ok(Deployment::Staging),
        Some(_) => bail!("DEPLOYMENT is staging or is left out"),
    }
}

/// Headers by name, in the order they stand.
type Headers = Vec<(String, String)>;

/// The headers of a snippet's one `header` block.
///
/// # Errors
/// It has none, or no policy in it.
pub fn named(caddy: &str) -> Result<Headers> {
    let block = caddy
        .split_once("\n\theader {\n")
        .and_then(|(_, rest)| rest.split_once("\n\t}\n"))
        .map(|(block, _)| block)
        .context("the snippet has no header block")?;
    let said = block.lines().map(|line| {
        let (name, value) = line.trim().split_once(' ').context("a header line")?;
        Ok((name.to_owned(), value.trim_matches('"').to_owned()))
    });
    let said = said.collect::<Result<Vec<_>>>()?;
    ensure!(
        said.iter()
            .any(|(name, _)| name == "Content-Security-Policy"),
        "the snippet sets no policy"
    );
    Ok(said)
}

/// What `central-service --page-gateways-stdin` prints, if it is that and nothing
/// else: one line, and for each gateway its origin with `https://` and `wss://`.
///
/// # Errors
/// Anything else.
pub fn gateways(printed: &str) -> Result<&str> {
    let line = printed.strip_suffix('\n').unwrap_or(printed);
    ensure!(line.len() <= MOST_LINE, "the line is too long for a header");
    let words: Vec<&str> = line.split(' ').collect();
    let (pairs, rest) = words.as_chunks::<2>();
    ensure!(rest.is_empty(), "each gateway stands there twice");
    for [page, socket] in pairs {
        let host = page.strip_prefix("https://").unwrap_or_default();
        let (name, port) = host.split_once(':').unwrap_or((host, "443"));
        ensure!(
            name.contains('.')
                && name.split('.').all(|part| {
                    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
                    !part.is_empty() && part.bytes().all(plain)
                })
                && port
                    .parse::<u16>()
                    .is_ok_and(|number| number > 0 && number.to_string() == port)
                && *socket == format!("wss://{host}"),
            "{page:?} {socket:?} is no gateway's origin with https and wss"
        );
    }
    Ok(line)
}

/// Puts the printed line where Caddy reads it, whole or not at all.
///
/// # Errors
/// It is no such line, or the file cannot be written.
pub fn keep(printed: &str, file: &Path) -> Result<()> {
    use std::io::Write as _;
    let line = gateways(printed)?;
    let folder = file.parent().context("a file in a folder")?;
    let mut new = tempfile::NamedTempFile::new_in(folder)?;
    new.write_all(line.as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let readable = std::fs::Permissions::from_mode(0o644);
        new.as_file().set_permissions(readable)?;
    }
    new.as_file().sync_all()?;
    new.persist(file)?;
    Ok(())
}

/// How long all of the page's answers together may take.
const WITHIN: Duration = Duration::from_secs(10);

/// How `curl` reaches a server of this machine's under the page's name, and how long
/// it may still try.
struct Way {
    port: Option<u16>,
    authority: Option<PathBuf>,
    until: Instant,
}

/// One answer: its headers, names in small letters, and its body.
struct Answer {
    headers: Headers,
    body: String,
}

/// Asks for `url` over HTTP/2 and nothing older.
fn ask(url: &str, way: &Way) -> Result<Answer> {
    let left = way.until.saturating_duration_since(Instant::now());
    // Zero would be no limit at all.
    ensure!(left.as_millis() > 0, "{url}: no answer in time");
    let mut curl = Command::new("curl");
    curl.args(["--http2", "--silent", "--show-error", "--include"])
        .args(["--max-time", &format!("{:.3}", left.as_secs_f64())])
        .args(["--proto", "=https"]);
    if let Some(port) = way.port {
        let host = url.trim_start_matches("https://");
        let host = host.split([':', '/']).next().unwrap_or_default();
        curl.args(["--resolve", &format!("{host}:{port}:127.0.0.1")]);
    }
    if let Some(authority) = &way.authority {
        curl.arg("--cacert").arg(authority);
    }
    let said = curl.arg(url).output().context("curl")?;
    ensure!(
        said.status.success(),
        "{url}: {}",
        String::from_utf8_lossy(&said.stderr).trim()
    );
    let said = String::from_utf8_lossy(&said.stdout);
    let (head, body) = said.split_once("\r\n\r\n").context("an answer")?;
    let mut lines = head.split("\r\n");
    let status = lines.next().unwrap_or_default();
    ensure!(
        status.trim() == "HTTP/2 200",
        "{url} answers {status}, not over HTTP/2 with a page"
    );
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let body = body.to_owned();
    Ok(Answer { headers, body })
}

/// Holds an answer to the headers the snippet names, and gives the line that stands
/// in the place of the gateways' file.
fn compare(named: &[(String, String)], answer: &Answer, what: &str) -> Result<String> {
    let mut reached = String::new();
    for (name, wanted) in named {
        let small = name.to_ascii_lowercase();
        let sent = answer.headers.iter().filter(|(name, _)| *name == small);
        let sent: Vec<&str> = sent.map(|(_, value)| value.as_str()).collect();
        let [sent] = sent[..] else {
            bail!("{what} comes with {} headers {name}, not one", sent.len());
        };
        let Some((before, after)) = wanted.split_once(GATEWAYS) else {
            ensure!(sent == wanted, "{what}: {name} is {sent:?}, not {wanted:?}");
            continue;
        };
        let line = sent
            .strip_prefix(before)
            .and_then(|rest| rest.strip_suffix(after))
            .with_context(|| format!("{what}: {name} is {sent:?}, not {wanted:?}"))?;
        gateways(line)
            .with_context(|| format!("{what}: {name}"))?
            .clone_into(&mut reached);
    }
    Ok(reached)
}

/// Asks the page, its start script and its two workers' scripts at `origin`, and
/// says which gateways they may reach. A worker obeys the policy its own script
/// comes with.
fn asked(caddy: &str, origin: &str, way: &Way, printed: Option<&str>) -> Result<String> {
    let named = named(caddy)?;
    let page = ask(&format!("{origin}/"), way)?;
    let reached = compare(&named, &page, "the page")?;
    if let Some(printed) = printed {
        let wanted = gateways(printed)?;
        ensure!(
            reached == wanted,
            "the page may reach {reached:?}, not {wanted:?}"
        );
    }
    let same_policy = |path: &str| -> Result<()> {
        let script = ask(&format!("{origin}/play/{path}"), way)?;
        let same = compare(&named, &script, path)?;
        ensure!(same == reached, "{path} may reach {same:?}");
        Ok(())
    };
    for attribute in ["src", "data-account", "data-clock"] {
        let path = page
            .body
            .split_once(&format!(" {attribute}=\"/play/"))
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(path, _)| path)
            .with_context(|| format!("the page names no {attribute}"))?;
        same_policy(path)?;
    }
    Ok(reached)
}

/// `cargo tools web site` and every deploy ([`crate::deploy`]): the page at `origin`
/// against the snippet `caddy`, and against the printed line where one is given.
/// Which gateways it may reach.
///
/// # Errors
/// The page is not sent as the snippet says, or reaches other gateways.
pub fn check(caddy: &str, origin: &str, printed: Option<&Path>) -> Result<String> {
    let printed = printed
        .map(|file| std::fs::read_to_string(file).with_context(|| file.display().to_string()))
        .transpose()?;
    let origin = origin.trim_end_matches('/');
    let way = Way {
        port: None,
        authority: None,
        until: Instant::now() + WITHIN,
    };
    asked(caddy, origin, &way, printed.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = "https://gateway.baylee.app wss://gateway.baylee.app \
                        https://a.example:8443 wss://a.example:8443";

    fn snippet() -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::read_to_string(root.join("scripts/server/play-app.caddy")).unwrap()
    }

    /// What each deployment's page may reach is its own Central's listener and its own
    /// Tower, and no name of the other stands anywhere in its block.
    #[test]
    fn each_deployments_page_reaches_its_own_central_and_tower() {
        let live = snippet();
        assert_eq!(block(&live, Deployment::Live), live, "live's is the file");
        for (here, other) in [
            (Deployment::Live, Deployment::Staging),
            (Deployment::Staging, Deployment::Live),
        ] {
            let said = block(&live, here);
            let site = format!("{} {{", here.play().trim_start_matches("https://"));
            assert_eq!(said.lines().filter(|line| **line == site).count(), 1);
            for name in [other.play(), other.central(), other.tower()] {
                let host = name.trim_start_matches("https://");
                assert!(!said.contains(host), "{here:?}: {host}");
            }
            let headers = named(&said).unwrap();
            let (_, policy) = &headers[0];
            let (_, allowed) = policy.split_once("connect-src ").unwrap();
            let allowed: Vec<&str> = allowed.split(';').next().unwrap().split(' ').collect();
            let central = central_api::Endpoint::from(here);
            for url in [
                central.page_url(),
                central.page_picture_url(),
                central.page_socket_url(),
                here.tower().replace("https", "wss") + "/v2/player/page/ws/8",
            ] {
                assert!(
                    allowed
                        .iter()
                        .any(|to| url == *to || to.ends_with('/') && url.starts_with(to)),
                    "{here:?}: {url}"
                );
            }
        }
    }

    #[test]
    fn a_server_is_lives_unless_it_says_staging() {
        assert_eq!(deployment(None).unwrap(), Deployment::Live);
        assert_eq!(deployment(Some("staging")).unwrap(), Deployment::Staging);
        for slip in ["live", "Staging", "", "stage"] {
            assert!(deployment(Some(slip)).is_err(), "{slip:?}");
        }
    }

    #[test]
    fn only_the_printers_one_line_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("baylee-page-gateways");
        keep(&format!("{LINE}\n"), &file).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), LINE);
        for wrong in [
            "",
            "\n",
            "https:",
            "https://gateway.baylee.app",
            "https://gateway.baylee.app wss://other.example",
            "https://* wss://*",
            "https://*.example wss://*.example",
            "https://a.example wss://a.example; script-src",
            "https://a.example/x wss://a.example/x",
            "http://a.example ws://a.example",
            "https://a.example:0 wss://a.example:0",
            "https://a.example:08443 wss://a.example:08443",
            "https://a.example:+8443 wss://a.example:+8443",
            "https://a.example:65536 wss://a.example:65536",
            "https://a.example: wss://a.example:",
            "https://a.example wss://a.example\nhttps://b.example wss://b.example\n",
            "https://a.example wss://a.example\r\n",
            "https://a.example  wss://a.example",
        ] {
            assert!(keep(wrong, &file).is_err(), "{wrong:?}");
        }
        assert_eq!(std::fs::read_to_string(&file).unwrap(), LINE);
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn every_header_is_held_to_the_snippet() {
        let caddy = snippet();
        let named = named(&caddy).unwrap();
        let sent = |change: &dyn Fn(&mut Headers)| {
            let mut headers: Vec<_> = named
                .iter()
                .map(|(name, value)| (name.to_ascii_lowercase(), value.replace(GATEWAYS, LINE)))
                .collect();
            change(&mut headers);
            let body = String::new();
            compare(&named, &Answer { headers, body }, "the page")
        };
        assert_eq!(sent(&|_| {}).unwrap(), LINE);
        for at in 0..named.len() {
            assert!(sent(&|sent| drop(sent.remove(at))).is_err(), "gone: {at}");
            assert!(sent(&|sent| sent[at].1.push('x')).is_err(), "other: {at}");
            assert!(
                sent(&|sent| sent.push(sent[at].clone())).is_err(),
                "twice: {at}"
            );
        }
        // Without the file no gateway is reached, which is no finished page.
        assert!(
            sent(&|sent| {
                for (_, value) in sent {
                    *value = value.replace(LINE, "");
                }
            })
            .is_err()
        );
    }

    /// The snippet in a real Caddy, with the placeholder Caddy itself fills in: only
    /// the folders and the port are this machine's.
    #[test]
    #[ignore = "needs a Caddy: BAYLEE_CADDY=/path/to/caddy, and a curl with HTTP/2"]
    fn a_real_caddy_sends_the_policy_over_http2() {
        struct Stop(std::process::Child);
        impl Drop for Stop {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let program = std::env::var_os("BAYLEE_CADDY").expect("BAYLEE_CADDY");
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        let page = at("play");
        std::fs::create_dir(&page).unwrap();
        for (name, body) in [
            (
                "index.html",
                r#"<script src="/play/boot.js" data-account="/play/account-1.js" data-clock="/play/clock-1.js"></script>"#,
            ),
            ("boot.js", "1"),
            ("clock-1.js", "1"),
            ("account-1.js", "1"),
        ] {
            std::fs::write(page.join(name), body).unwrap();
        }
        let free = || {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let (http, https) = (free(), free());
        let line = at("gateways");
        std::fs::write(&line, format!("{LINE}\n")).unwrap();
        let site = snippet()
            .replace("/opt/baylee/web/play", page.to_str().unwrap())
            .replace("/etc/caddy/baylee-page-gateways", line.to_str().unwrap());
        assert!(site.contains(&format!("{{file.{}}}", line.display())));
        let settings = format!(
            "{{\n\tadmin off\n\tlocal_certs\n\tskip_install_trust\n\thttp_port {http}\n\t\
             https_port {https}\n\tdefault_bind 127.0.0.1\n\tstorage file_system {}\n}}\n{site}",
            at("storage").display()
        );
        std::fs::write(at("Caddyfile"), settings).unwrap();
        let _caddy = Stop(
            Command::new(program)
                .args(["run", "--adapter", "caddyfile", "--config"])
                .arg(at("Caddyfile"))
                .env("HOME", folder.path())
                .stderr(std::fs::File::create(at("log")).unwrap())
                .spawn()
                .unwrap(),
        );
        let origin = format!("https://play.baylee.app:{https}");
        let ask = |printed| {
            let way = Way {
                port: Some(https),
                authority: Some(at("storage/pki/authorities/local/root.crt")),
                until: Instant::now() + WITHIN,
            };
            asked(&snippet(), &origin, &way, printed)
        };
        let mut said = ask(Some(LINE));
        for _ in 0..100 {
            if said.is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
            said = ask(Some(LINE));
        }
        let log = || std::fs::read_to_string(at("log")).unwrap_or_default();
        assert_eq!(
            said.unwrap_or_else(|why| panic!("{why:#}\n{}", log())),
            LINE
        );
        // Another list than the one that was meant is seen, without a reload.
        let other = "https://b.example wss://b.example";
        std::fs::write(&line, other).unwrap();
        assert_eq!(ask(Some(other)).unwrap(), other);
        assert!(ask(Some(LINE)).is_err());
        // So is a file nobody checked: with a line break in it no policy comes at
        // all, and without one no gateway is reached.
        std::fs::write(&line, format!("{LINE}\n{other}\n")).unwrap();
        let why = ask(None).unwrap_err().to_string();
        assert!(why.contains("Content-Security-Policy"), "{why}");
        std::fs::remove_file(&line).unwrap();
        assert!(ask(None).is_err());
    }
}
