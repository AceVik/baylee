//! The browser client as a player meets it: the built page in a real browser,
//! behind the headers Caddy puts on it (`docs/client/browser.md` §"Serving it
//! at /play/").

mod chrome;
mod drive;
mod keep;
mod page;
mod play;
mod profile;
mod table;
mod typing;
mod visit;

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use baylee_ops::page_site::{self, Deployment};
use chrome::{Browser, Tab};
use clap::{Parser, Subcommand};
use page::{Server, WEBSITE};
use serde_json::Value;

#[derive(Parser)]
#[command(name = "cargo tools web")]
struct Args {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Start a built client (trunk's dist) in headless Chrome and walk through
    /// its first minute: it draws, it keeps to its policy, it finishes a
    /// sign-in, and a second tab stands back.
    Smoke {
        /// trunk's dist, built for `/play/`.
        dist: PathBuf,
        /// The browser; by default the first of the usual ones that is there.
        #[arg(long)]
        chrome: Option<PathBuf>,
        /// How long the first picture may take. A machine without a GPU draws
        /// in software.
        #[arg(long, default_value_t = 240)]
        seconds: u64,
        /// Draw in software even where there is a GPU, as CI does.
        #[arg(long)]
        software: bool,
        /// Keep the first picture here, as PNG.
        #[arg(long)]
        picture: Option<PathBuf>,
    },
    /// Play the first turns against the house on a gateway of this machine,
    /// and fail on an error in the console, a missing file or the clock.
    Play {
        /// trunk's dist, built for `/play/`.
        dist: PathBuf,
        /// A test gateway with guests, `127.0.0.1:28766`.
        #[arg(long)]
        gateway: std::net::SocketAddr,
        #[arg(long)]
        chrome: Option<PathBuf>,
        /// For all of it, on a machine as slow as you have.
        #[arg(long, default_value_t = 420)]
        seconds: u64,
        /// Where the picture of a failure goes.
        #[arg(long, default_value = "target/web-shots")]
        shots: PathBuf,
    },
    /// Look at what a page keeps, over three visits: a game against the house
    /// is played, listed, watched and archived, a report carries a picture, a
    /// newer signed film is taken and a forged one refused.
    Keep {
        /// trunk's dist, built for `/play/` from this checkout.
        dist: PathBuf,
        #[arg(long)]
        chrome: Option<PathBuf>,
        /// For all of it, on a machine as slow as you have.
        #[arg(long, default_value_t = 240)]
        seconds: u64,
        /// Where the pictures of the replay and of a failure go.
        #[arg(long, default_value = "target/web-shots")]
        shots: PathBuf,
    },
    /// Ask Baylee's own page over HTTP/2 and hold it to
    /// `scripts/server/play-app.caddy`: every header, and which gateways the policy
    /// lets it reach.
    Site {
        /// Where it is served; the deployment's own page where nothing is said.
        origin: Option<String>,
        /// Hold it to staging's addresses instead of live's.
        #[arg(long)]
        staging: bool,
        /// The line the policy is to hold, as `gateways` kept it.
        #[arg(long, value_name = "FILE")]
        gateways: Option<PathBuf>,
    },
    /// Print the site block of Baylee's own page for Caddy:
    /// `scripts/server/play-app.caddy`, with staging's addresses if asked.
    Block {
        #[arg(long)]
        staging: bool,
    },
    /// Keep the line of gateways that `central-service --page-gateways-stdin` prints
    /// (standard input) for Caddy, if it is one line and nothing else.
    Gateways {
        /// `/etc/caddy/baylee-page-gateways`, or a file to copy there.
        file: PathBuf,
    },
    /// Serve a built client on this machine under its page's own headers, for a
    /// browser of your choice, until standard input ends.
    Serve {
        /// trunk's dist, built for `/play/`.
        dist: PathBuf,
        #[command(flatten)]
        own: page::Own,
    },
    /// Type into a build by finger, on a phone's 844 × 390: a tap raises the
    /// keyboard and the field stands above it, and composed words, accents,
    /// emoji, corrections, a paste, Enter and Escape arrive.
    Type {
        /// trunk's dist, built for `/play/`.
        dist: PathBuf,
        #[arg(long)]
        chrome: Option<PathBuf>,
        /// For all of it, on a machine as slow as you have.
        #[arg(long, default_value_t = 180)]
        seconds: u64,
        /// Where the picture of a failure goes.
        #[arg(long, default_value = "target/web-shots")]
        shots: PathBuf,
    },
    /// Drive a built client by hand: orders on standard input, one a line
    /// (`docs/dev/tools.md`).
    Drive {
        /// trunk's dist, built for `/play/`.
        dist: PathBuf,
        #[arg(long)]
        chrome: Option<PathBuf>,
        /// A gateway on this machine behind the page, `127.0.0.1:28766`.
        #[arg(long)]
        gateway: Option<std::net::SocketAddr>,
        #[command(flatten)]
        own: page::Own,
        #[arg(long, default_value_t = 1920)]
        width: u32,
        #[arg(long, default_value_t = 1080)]
        height: u32,
        /// The device pixel ratio.
        #[arg(long, default_value_t = 1.0)]
        scale: f64,
        /// Draw in software even where there is a GPU.
        #[arg(long)]
        software: bool,
        /// Where `shot` puts its pictures.
        #[arg(long, default_value = "target/web-shots")]
        shots: PathBuf,
    },
}

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let args =
        Args::parse_from(std::iter::once("cargo tools web").chain(args.iter().map(String::as_str)));
    match args.task {
        Task::Smoke {
            dist,
            chrome,
            seconds,
            software,
            picture,
        } => {
            let program = chrome.map_or_else(chrome::find, Ok)?;
            let browser = Browser::start(&program, software)?;
            let patience = Duration::from_secs(seconds);
            smoke(
                &Server::start(root, &dist)?,
                browser,
                patience,
                picture.as_deref(),
            )
        }
        Task::Play {
            dist,
            gateway,
            chrome,
            seconds,
            shots,
        } => {
            ensure!(
                gateway.ip().is_loopback(),
                "only a gateway on this machine is played on"
            );
            let program = chrome.map_or_else(chrome::find, Ok)?;
            let mut drive = drive::Drive::start(
                root,
                &dist,
                &program,
                Some(gateway),
                None,
                &play::LOOK,
                shots,
            )?;
            play::play(&mut drive, Duration::from_secs(seconds))
        }
        Task::Keep {
            dist,
            chrome,
            seconds,
            shots,
        } => {
            let program = chrome.map_or_else(chrome::find, Ok)?;
            let limit = Duration::from_secs(seconds);
            keep::keep(root, &dist, &program, limit, shots)
        }
        Task::Site {
            origin,
            staging,
            gateways,
        } => site(root, deployment(staging), origin, gateways.as_deref()),
        Task::Block { staging } => block(root, deployment(staging)).map(|said| print!("{said}")),
        Task::Gateways { file } => {
            let printed = std::io::read_to_string(std::io::stdin())?;
            page_site::keep(&printed, &file)
        }
        Task::Serve { dist, own } => serve(root, &dist, own),
        Task::Type {
            dist,
            chrome,
            seconds,
            shots,
        } => {
            let program = chrome.map_or_else(chrome::find, Ok)?;
            let limit = Duration::from_secs(seconds);
            typing::typing(root, &dist, &program, limit, shots)
        }
        Task::Drive {
            dist,
            chrome,
            gateway,
            own,
            width,
            height,
            scale,
            software,
            shots,
        } => {
            ensure!(
                gateway.is_none_or(|at| at.ip().is_loopback()),
                "only a gateway on this machine is driven"
            );
            let program = chrome.map_or_else(chrome::find, Ok)?;
            let look = drive::Look {
                size: (width, height),
                scale,
                software,
            };
            let orders = drive::orders()?;
            drive::Drive::start(root, &dist, &program, gateway, Some(own), &look, shots)?
                .obey(orders)
        }
    }
}

const fn deployment(staging: bool) -> Deployment {
    if staging {
        Deployment::Staging
    } else {
        Deployment::Live
    }
}

/// The site block in this checkout as `here` serves it.
fn block(root: &Path, here: Deployment) -> Result<String> {
    let live = std::fs::read_to_string(root.join("scripts/server/play-app.caddy"))?;
    Ok(page_site::block(&live, here))
}

/// Holds the page at `origin` to the site block in this checkout.
fn site(
    root: &Path,
    here: Deployment,
    origin: Option<String>,
    gateways: Option<&Path>,
) -> Result<()> {
    let origin = origin.unwrap_or_else(|| here.play().to_owned());
    let caddy = block(root, here)?;
    let reached = page_site::check(&caddy, &origin, gateways)?;
    println!("{origin} is sent as play-app.caddy says, and may reach:\n{reached}");
    Ok(())
}

/// Serves `dist` as Baylee's own page until standard input ends.
fn serve(root: &Path, dist: &Path, own: page::Own) -> Result<()> {
    let server = Server::before(root, dist, None, Some(own), HashMap::new())?;
    println!("{}", server.url(server.door()));
    std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink())?;
    Ok(())
}

/// Every walk of [`Walk`], one after the other in one browser.
fn smoke(
    server: &Server,
    browser: Browser,
    patience: Duration,
    picture: Option<&Path>,
) -> Result<()> {
    let mut walk = Walk {
        server,
        browser,
        patience,
    };
    walk.it_draws(picture)?;
    walk.a_plainer_browser_is_spoken_to()?;
    walk.the_way_to_the_website()?;
    walk.a_sign_in_nobody_began_here_is_spent()?;
    walk.a_sign_in_is_finished()?;
    walk.one_tab_plays()?;
    walk.a_phone_is_asked_first()?;
    println!("web smoke: ok");
    Ok(())
}

/// What the client does of itself once it stands, it has done by then.
const SETTLES: Duration = Duration::from_secs(20);

/// Where the page stands, read from its own two elements (`web/boot.js`).
const STAGE: &str = "document.getElementById('baylee-unsupported')?.dataset.reason \
     ?? (document.querySelector('canvas') && !document.getElementById('baylee-loading') \
         ? 'drawn' : 'loading')";

/// A shader as Bevy's material has it, through `web/wgsl.js`.
const PLAINER: &str = r#"(async () => {
  const { withoutHandleLets } = await import("/play/wgsl.js");
  const code = `
@group(0) @binding(0) var pic: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
struct S { texture: vec4<f32> }
fn one(uv: vec2<f32>) -> vec4<f32> {
  var s: S;
  if (uv.x > 0.0) {
    let texture = pic;
    let sampler_ = smp;
    let coords = uv;
    if (uv.y > 0.0) { s.texture = textureSampleLevel(texture, sampler_, coords, 0.0); }
  }
  let texture = s.texture;
  return texture;
}
@fragment fn f(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> { return one(uv); }`;
  const plain = withoutHandleLets(code);
  if (/let\s+(texture|sampler_)\s*=\s*(pic|smp)/.test(plain)) return "a handle kept its name: " + plain;
  if (!plain.includes("textureSampleLevel(pic, smp, coords, 0.0)")) return "not in its place: " + plain;
  if (!plain.includes("s.texture =") || !plain.includes("let texture = s.texture;")) return "took too much: " + plain;
  const device = await (await navigator.gpu.requestAdapter()).requestDevice();
  const { messages } = await device.createShaderModule({ code: plain }).getCompilationInfo();
  device.destroy();
  return messages.map(m => m.message).join("; ") || "ok";
})()"#;

struct Walk<'a> {
    server: &'a Server,
    browser: Browser,
    patience: Duration,
}

impl Walk<'_> {
    fn it_draws(&mut self, picture: Option<&Path>) -> Result<()> {
        let began = Instant::now();
        let tab = self.browser.open(&self.server.url("/play/"))?;
        self.reaches(&tab, "drawn")?;
        let took = began.elapsed();
        // A few frames on, so the picture is the door and not its first blank.
        std::thread::sleep(Duration::from_secs(5));
        let png = self.browser.picture(&tab)?;
        if let Some(path) = picture {
            std::fs::write(path, &png).with_context(|| path.display().to_string())?;
        }
        let colours = colours(&png)?;
        ensure!(
            colours > 64,
            "the page drew {colours} colours: an empty canvas"
        );
        self.kept_to_its_policy(&tab)?;
        println!(
            "web smoke: first picture after {:.1} s, {colours} colours, {} files, {} kB",
            took.as_secs_f64(),
            self.server.files(),
            self.server.bytes() / 1000,
        );
        self.browser.close(&tab)
    }

    /// `web/wgsl.js` for the browsers without a feature this one has: what it
    /// makes of a shader that names its bindings is the same shader, and this
    /// browser compiles it.
    fn a_plainer_browser_is_spoken_to(&mut self) -> Result<()> {
        let tab = self.browser.open(&self.server.url("/play/keep"))?;
        let said = self.browser.evaluate(&tab, PLAINER)?;
        ensure!(said == "ok", "web/wgsl.js: {said}");
        self.browser.close(&tab)
    }

    /// The press on "Sign in" goes to the website's page with the request in the
    /// fragment, and names the origin it left as baylee.app asks for. What the
    /// way back needs stays in the tab.
    fn the_way_to_the_website(&mut self) -> Result<()> {
        let site = self.server.url("");
        let site = site.trim_end_matches('/');
        let play = self.server.url(&format!("/play/?website={site}"));
        let tab = self.browser.open(&self.server.url("/play/keep"))?;
        let arrived = format!("location.pathname === '{WEBSITE}'");
        let deadline = Instant::now() + self.patience;
        // A key that came before the door stood there went nowhere: once more,
        // on a new page.
        'left: loop {
            let configs = self.server.configs();
            self.browser.go(&tab, &play)?;
            self.reaches(&tab, "drawn")?;
            while self.server.configs() == configs && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(50));
            }
            std::thread::sleep(Duration::from_secs(2));
            self.browser.tab_on(&tab)?;
            self.browser.enter(&tab)?;
            let settled = Instant::now() + SETTLES;
            while Instant::now() < settled {
                if self.browser.evaluate(&tab, &arrived).ok() == Some(Value::from(true)) {
                    break 'left;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            if Instant::now() > deadline {
                return Err(self.failed(&tab, "the press on \"Sign in\" led nowhere"));
            }
        }
        let (named, wanted) = (self.server.left_from(), format!("{site}/"));
        ensure!(
            !named.is_empty() && named.iter().all(|name| *name == wanted),
            "the page left for the website as {named:?}"
        );
        let asked = "(() => { const asked = new URLSearchParams(location.hash.slice(1)); \
                     const kept = JSON.parse(sessionStorage.getItem('baylee:sign-in')); \
                     return [[...asked.keys()].sort().join(), asked.get('gateway'), \
                     /^[0-9a-f]{64}$/.test(asked.get('challenge')), \
                     asked.get('state') === kept.state, \
                     location.hash.includes(kept.verifier)].join(' '); })()";
        let asked = self.browser.evaluate(&tab, asked)?;
        let wanted = format!("challenge,gateway,state {site} true true false");
        ensure!(asked == wanted.as_str(), "the page asked for {asked}");
        self.browser.close(&tab)
    }

    /// A code in the address proves nothing: anyone can write a link. Without
    /// what this tab put away when its player left, with another state, or long
    /// after, it signs nobody in, and leaves the address all the same. The
    /// gateway hears of it, without this tab's verifier: that spends it. One at
    /// a full moment comes again, as a player's own does.
    fn a_sign_in_nobody_began_here_is_spent(&mut self) -> Result<()> {
        let (code, state, verifier) = ("c0".repeat(32), "5a".repeat(32), "7e".repeat(32));
        let kept = |state: &str, age: u32| {
            format!(
                "JSON.stringify({{state:'{state}',verifier:'{verifier}',\
                 at:Date.now()-{age}*60000}})"
            )
        };
        let tab = self.browser.open(&self.server.url("/play/keep"))?;
        let (mut spent, mut beside) = (0, BTreeSet::new());
        for (what, kept, times) in [
            ("nothing kept", None, 1),
            ("another state", Some(kept(&"a5".repeat(32), 0)), 1),
            ("eleven minutes", Some(kept(&state, 11)), 1),
            ("no sign-in of ours", Some("'{'".to_owned()), 1),
            ("nothing kept, at a full moment,", None, 2),
        ] {
            self.browser.go(&tab, &self.server.url("/play/keep"))?;
            let keep = kept.map_or_else(
                || "sessionStorage.clear()".to_owned(),
                |kept| format!("sessionStorage.setItem('baylee:sign-in', {kept})"),
            );
            self.browser.evaluate(&tab, &keep)?;
            if times > 1 {
                self.server.is_full();
            }
            let back = format!("/play/#code={code}&state={state}");
            self.browser.go(&tab, &self.server.url(&back))?;
            // What the client reads when it starts, which is seconds away.
            let said = "window.bayleeSignIn + '|' + location.hash + '|' \
                        + sessionStorage.getItem('baylee:sign-in')";
            let deadline = Instant::now() + SETTLES;
            while self.browser.evaluate(&tab, said).ok() != Some(Value::from("stale||null")) {
                ensure!(
                    Instant::now() < deadline,
                    "a code with {what}: {:?}",
                    self.browser.evaluate(&tab, said)
                );
                std::thread::sleep(Duration::from_millis(50));
            }
            spent += times;
            let deadline = Instant::now() + SETTLES;
            while self.server.signed_in().len() < spent {
                ensure!(
                    Instant::now() < deadline,
                    "a code with {what} was not spent"
                );
                std::thread::sleep(Duration::from_millis(50));
            }
            let asked = self.server.signed_in();
            ensure!(
                asked.len() == spent
                    && asked[spent - times..]
                        .iter()
                        .all(|a| a == &asked[spent - 1]),
                "a code with {what} was sent as {:?}",
                &asked[spent - times..]
            );
            let sent = &asked[spent - 1];
            ensure!(sent["code"] == code, "a code with {what} became {sent}");
            let other = sent["verifier"].as_str().unwrap_or_default().to_owned();
            ensure!(
                other.len() == 64 && other != verifier && beside.insert(other),
                "a code with {what} went beside a verifier that is somebody's"
            );
        }
        // What is no code at all is not sent, and no answer to one that was
        // spent leaves a session here.
        self.browser.go(&tab, &self.server.url("/play/keep"))?;
        let nonsense = format!("/play/#code={}&state={state}", "C0".repeat(32));
        self.browser.go(&tab, &self.server.url(&nonsense))?;
        self.reaches(&tab, "drawn")?;
        ensure!(
            self.server.signed_in().len() == spent,
            "what is no code was sent to the gateway"
        );
        let ask = "fetch('/auth/browser/resume', {method: 'POST'}).then(answer => answer.status)";
        self.browser.evaluate(&tab, ask)?;
        ensure!(
            self.server.cookies() == 0,
            "a code nobody here asked for left a session"
        );
        self.browser.close(&tab)
    }

    /// The way back from baylee.app (`web/boot.js`): the code leaves the
    /// address at once, and reaches the gateway with the verifier its tab kept.
    fn a_sign_in_is_finished(&mut self) -> Result<()> {
        let (code, state, verifier) = ("c0".repeat(32), "5a".repeat(32), "7e".repeat(32));
        let tab = self.browser.open(&self.server.url("/play/keep"))?;
        let keep = format!(
            "sessionStorage.setItem('baylee:sign-in', \
             JSON.stringify({{state:'{state}',verifier:'{verifier}',at:Date.now()}}))"
        );
        self.browser.evaluate(&tab, &keep)?;
        let back = format!("/play/#code={code}&state={state}");
        let before = self.server.signed_in().len();
        self.server.is_full();
        self.browser.go(&tab, &self.server.url(&back))?;
        self.reaches(&tab, "drawn")?;
        let asked = self.server.signed_in().split_off(before);
        let wanted = serde_json::json!({"code": code, "verifier": verifier});
        ensure!(
            asked == [wanted.clone(), wanted.clone()],
            "the gateway, full at first, was asked {asked:?}"
        );
        let address = self.browser.evaluate(&tab, "location.href")?;
        ensure!(
            address == Value::String(self.server.url("/play/")),
            "the address still says {address}"
        );
        // Asked for a moment after the door stands.
        let deadline = Instant::now() + SETTLES;
        while self.server.cookies() == 0 {
            ensure!(
                Instant::now() < deadline,
                "the client never asked for its session with the sign-in's cookie"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        // The same address again, as from the history: this tab's verifier went
        // with the first one, and is not sent again.
        self.browser.go(&tab, &self.server.url("/play/keep"))?;
        self.browser.go(&tab, &self.server.url(&back))?;
        self.reaches(&tab, "drawn")?;
        let asked = self.server.signed_in().split_off(before + 2);
        ensure!(
            asked.len() == 1 && asked[0]["code"] == code && asked[0] != wanted,
            "a spent code was sent to the gateway again as {asked:?}"
        );
        self.kept_to_its_policy(&tab)?;
        self.browser.close(&tab)
    }

    fn one_tab_plays(&mut self) -> Result<()> {
        let first = self.browser.open(&self.server.url("/play/"))?;
        self.reaches(&first, "drawn")?;
        let second = self.browser.open(&self.server.url("/play/"))?;
        self.reaches(&second, "onetab")?;
        self.browser
            .evaluate(&second, "document.querySelector('button').click()")?;
        // The page loads again, and until it has gone it still says why it waited.
        self.reaches_from(&second, "drawn", "onetab")?;
        self.reaches(&first, "onetab")?;
        self.browser.close(&first)?;
        self.browser.close(&second)
    }

    /// A phone is told of the memory the game takes, and downloads nothing
    /// before its player says so; on the next visit it goes straight in, unless
    /// its page died. What every other walk here opens is a desktop, which is
    /// asked nothing: "memory" is no stage one of them may reach.
    fn a_phone_is_asked_first(&mut self) -> Result<()> {
        let tab = self.browser.open(&self.server.url("/play/keep"))?;
        self.browser.is_touched(&tab)?;
        let before = self.server.games();
        self.browser.go(&tab, &self.server.url("/play/"))?;
        self.reaches(&tab, "memory")?;
        std::thread::sleep(Duration::from_secs(3));
        ensure!(
            self.server.games() == before,
            "the game was fetched before its player was asked"
        );
        let button = self.browser.evaluate(
            &tab,
            "(() => { const b = document.activeElement, r = b.getBoundingClientRect(); \
              return `${b.tagName} ${r.height >= 44 && r.width >= 44} \
              ${b.parentElement.getAttribute('role')}`; })()",
        )?;
        ensure!(button == "BUTTON true alert", "the way on is {button}");
        // With the keyboard, as whoever cannot tap does.
        self.browser.enter(&tab)?;
        self.reaches_from(&tab, "drawn", "memory")?;
        self.browser.go(&tab, &self.server.url("/play/keep"))?;
        self.browser.go(&tab, &self.server.url("/play/"))?;
        self.reaches(&tab, "drawn")?;
        // The browser threw the page away: nothing told it that it was left.
        self.browser.go(&tab, &self.server.url("/play/keep"))?;
        self.browser
            .evaluate(&tab, "sessionStorage.setItem('baylee:playing', '1')")?;
        self.browser.go(&tab, &self.server.url("/play/"))?;
        self.reaches(&tab, "memory")?;
        self.browser.close(&tab)
    }

    fn reaches(&mut self, tab: &Tab, wanted: &str) -> Result<()> {
        self.reaches_from(tab, wanted, "loading")
    }

    /// Waits for the stage `wanted`, over `on_the_way` and no other.
    fn reaches_from(&mut self, tab: &Tab, wanted: &str, on_the_way: &str) -> Result<()> {
        let deadline = Instant::now() + self.patience;
        let mut stage = String::new();
        while Instant::now() < deadline {
            // Between two pages there is nothing to ask.
            if let Ok(Value::String(now)) = self.browser.evaluate(tab, STAGE) {
                if now.contains(wanted) {
                    return Ok(());
                }
                if now != "loading" && now != "drawn" && now != on_the_way {
                    return Err(self.failed(tab, &format!("the page says {now:?}, not {wanted:?}")));
                }
                stage = now;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        let waited = self.patience.as_secs();
        let what = format!("still {stage:?} after {waited} s, not {wanted:?}");
        Err(self.failed(tab, &what))
    }

    /// Still drawing, with nothing the policy refused, no script that fell over
    /// and no file missing.
    fn kept_to_its_policy(&mut self, tab: &Tab) -> Result<()> {
        self.reaches(tab, "drawn")?;
        if !self.browser.complaints(tab).is_empty() {
            return Err(self.failed(tab, "the browser complained"));
        }
        let missing = self.server.missing();
        ensure!(missing.is_empty(), "the build lacks {missing:?}");
        Ok(())
    }

    /// What went wrong, with what the browser and the client said of it.
    fn failed(&mut self, tab: &Tab, what: &str) -> anyhow::Error {
        let said = self.browser.complaints(tab).join("\n");
        let log = self.browser.log(tab);
        let short: Vec<String> = format!("{said}\n--- the client's log\n{log}")
            .lines()
            .map(|line| line.chars().take(600).collect())
            .collect();
        anyhow::anyhow!("{what}\n{}", short.join("\n"))
    }
}

/// How many different colours a picture holds, counted coarsely so that dither
/// and compression do not make many of one.
fn colours(png: &[u8]) -> Result<usize> {
    let picture = image::load_from_memory(png)?.to_rgb8();
    let seen: std::collections::HashSet<[u8; 3]> = picture
        .pixels()
        .map(|pixel| pixel.0.map(|channel| channel >> 3))
        .collect();
    Ok(seen.len())
}
