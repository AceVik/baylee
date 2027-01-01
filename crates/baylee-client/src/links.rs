//! `baylee:` links from the website (`docs/client/links.md` §"Links from
//! the website"): how they reach this client, and the window coming
//! forward. What the lobby makes of one is `lobby::links`.
//!
//! A link comes in one of these ways, and all of them end in [`arrived`]:
//!
//! - **As an argument**, at a cold start on Windows and Linux: the system
//!   starts the launcher with the link, and the launcher passes its
//!   arguments to the client ([`start`]).
//! - **At the door** ([`baylee_update::link`]), while this client runs: a
//!   second launcher (or a second client started straight from a terminal)
//!   hands the link over and ends, so no second window opens.
//! - **As an Apple Event** on macOS, which sends it to the running app on a
//!   cold start as much as later (`links/macos.rs`).
//! - **In the address** of Baylee's own page, behind the `#`
//!   (`web/boot.js`, `lobby::central`'s `page.rs`).
//! - **As an intent** on Android, which starts the activity with it or hands
//!   it to the one that runs (`activity.rs`).
//!
//! Every link is a stranger's words: [`intake`] reads it strictly
//! ([`deeplink::read`]), at most ten a minute, and keeps the latest for the
//! lobby. The lobby asks the player before anything a link asks for
//! happens; nothing here acts on one. The log names a link's kind, never its
//! text.

use baylee_client_core::deeplink::{self, Link, Origins, Pace};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::collections::VecDeque;
use std::sync::Mutex;

#[cfg(target_os = "macos")]
mod macos;

// PLATFORM(browser, mobile): only a desktop can have a second client started beside this one.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub mod door;

/// Links handed over and not yet read, oldest first. A static, because the
/// door's thread and macOS's Apple Event come from outside the world.
static INBOX: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Which gateways a link may name: a `dev-control` build also takes a local
/// test gateway's numeric loopback address.
const ORIGINS: Origins = if cfg!(feature = "dev-control") {
    Origins::AlsoLoopback
} else {
    Origins::Public
};

/// A link handed to this client, from whichever way it came. One the full
/// inbox has no room for is wiped: it may be a pairing link's secret.
// PLATFORM-TODO(ios): the bundle registers no `baylee:` link yet.
#[cfg(any(not(target_os = "ios"), test))]
pub(crate) fn arrived(text: String) {
    /// How many links wait to be read at most; more are dropped. A page
    /// firing links in a loop is slowed again by [`Pace`].
    const INBOX_CAP: usize = 16;
    let mut text = zeroize::Zeroizing::new(text);
    if let Ok(mut inbox) = INBOX.lock()
        && inbox.len() < INBOX_CAP
    {
        inbox.push_back(std::mem::take(&mut *text));
    }
}

/// The link read last and not yet followed, for the lobby to act on when it
/// can (`lobby::links`): never in a game, never over a question already
/// open. A newer link replaces one that waits.
#[derive(Resource, Debug, Default)]
pub struct Arrived {
    /// The link that waits.
    pub link: Option<Link>,
    /// When it was read: a pairing link waits no longer than the two
    /// minutes its pairing may be claimed in ([`PAIR_WAIT`]).
    read_at: Option<web_time::Instant>,
    /// When it met a player without the account it takes
    /// ([`Arrived::wants_an_account`]).
    unmet_since: Option<web_time::Instant>,
}

/// How long a pairing link waits for the lobby: the two minutes its pairing
/// may be claimed in. After that its secret is worth nothing to anyone, and
/// it is dropped (and wiped) rather than kept through a game.
pub const PAIR_WAIT: std::time::Duration = std::time::Duration::from_mins(2);

/// How long an invite's or a challenge's link waits for a sign-in at Central,
/// once it met a player who is past it. An invite's code is worth something to
/// whoever holds it, and who signs in much later is somebody else, or has
/// forgotten it.
pub const ACCOUNT_WAIT: std::time::Duration = std::time::Duration::from_mins(10);

impl Arrived {
    /// The link takes an account the player is without: from now on it waits
    /// for [`ACCOUNT_WAIT`]. It is no other link for that.
    pub fn wants_an_account(this: &mut ResMut<Self>) {
        if this.unmet_since.is_none() {
            this.bypass_change_detection().unmet_since = Some(web_time::Instant::now());
        }
    }

    /// The same, so long ago that it is over.
    #[cfg(test)]
    pub(crate) fn has_waited_enough(&mut self) {
        self.unmet_since = web_time::Instant::now().checked_sub(ACCOUNT_WAIT);
    }

    /// Whether the link that waits has waited past [`ACCOUNT_WAIT`].
    fn unmet(&self) -> bool {
        self.link.is_some()
            && self
                .unmet_since
                .is_some_and(|at| at.elapsed() >= ACCOUNT_WAIT)
    }

    /// Whether a pairing link waits, and has waited past [`PAIR_WAIT`].
    fn stale_pairing(&self) -> bool {
        matches!(self.link, Some(Link::Pair(_)))
            && self.read_at.is_some_and(|at| at.elapsed() >= PAIR_WAIT)
    }
}

/// How links are read: the pace, by the clock it started on.
#[derive(Resource)]
struct Reading {
    pace: Pace,
    since: web_time::Instant,
}

impl Default for Reading {
    fn default() -> Self {
        Self {
            pace: Pace::default(),
            since: web_time::Instant::now(),
        }
    }
}

/// Reads the links that came in, keeps the last for the lobby, and brings
/// the window forward for each.
pub struct LinksPlugin;

impl Plugin for LinksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arrived>()
            .init_resource::<Reading>()
            .add_systems(Startup, say_how_links_come)
            .add_systems(PreUpdate, (forget_what_waited_too_long, intake).chain());
    }

    /// Before the event loop runs: macOS delivers a cold start's link while
    /// the app finishes launching.
    #[cfg(target_os = "macos")]
    fn finish(&self, _app: &mut App) {
        use baylee_client_core::deployment::{self, Deployment};
        if deployment::current() == Deployment::Live {
            macos::listen();
        }
    }
}

/// Lets a pairing link that waited past [`PAIR_WAIT`] go, and one that waited
/// for an account past [`ACCOUNT_WAIT`]. In a game too, where the lobby does
/// not follow links.
fn forget_what_waited_too_long(mut arrived: ResMut<Arrived>) {
    // Read through `Deref` first: a frame with nothing to drop writes nothing.
    if arrived.stale_pairing() || arrived.unmet() {
        *arrived = Arrived::default();
        info!("links: a link waited too long, dropped");
    }
}

/// The same, for a test without the plugin.
#[cfg(test)]
pub(crate) fn forget_for_test(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce as _;
    let _ = world.run_system_once(forget_what_waited_too_long);
}

/// Reads what came in since the last frame.
fn intake(
    mut reading: ResMut<Reading>,
    mut arrived: ResMut<Arrived>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let texts: Vec<zeroize::Zeroizing<String>> = match INBOX.lock() {
        Ok(mut inbox) if !inbox.is_empty() => {
            inbox.drain(..).map(zeroize::Zeroizing::new).collect()
        }
        _ => return,
    };
    // Each text is wiped when dropped: a pairing link's holds the page's
    // secret.
    for text in texts {
        let Some(link) = deeplink::read(&text, ORIGINS) else {
            info!("links: not a link this client reads, dropped");
            continue;
        };
        let now = reading.since.elapsed();
        if !reading.pace.admit(now) {
            continue;
        }
        info!("links: {}", link.kind());
        arrived.link = Some(link);
        arrived.read_at = Some(web_time::Instant::now());
        arrived.unmet_since = None;
        for mut window in &mut windows {
            come_forward(&mut window);
        }
    }
}

/// The player clicked a link meant for this window: it comes forward,
/// unless it is not shown yet (a cold start shows it anyway) or it is a
/// watched agent run's, which never takes the focus.
fn come_forward(window: &mut Window) {
    #[cfg(feature = "dev-control")]
    if crate::devctl::passive() {
        return;
    }
    if !window.visible {
        return;
    }
    window.set_minimized(false);
    if !window.focused {
        window.focused = true;
    }
}

/// What became of the door at [`start`], said once the log is up.
static DOOR: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();

fn say_how_links_come() {
    match DOOR.get() {
        Some(Ok(())) => info!("links: the door is open"),
        Some(Err(why)) => info!("links: no door ({why}); links reach only a starting client"),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<Arrived>()
            .init_resource::<Reading>()
            .add_systems(Update, intake);
        app
    }

    /// One test, because the inbox is the process's: tests running beside
    /// each other would read each other's links.
    #[test]
    fn a_link_is_read_strictly_and_the_latest_waits_for_the_lobby() {
        let mut app = app();
        app.update();
        assert_eq!(app.world().resource::<Arrived>().link, None);
        arrived("baylee://gateway/add?origin=https%3A%2F%2Fa.example.org".into());
        arrived("baylee://gateway/add?origin=http%3A%2F%2Fnot-https.example".into());
        app.update();
        assert_eq!(
            app.world().resource::<Arrived>().link,
            Some(Link::AddGateway("https://a.example.org".into())),
            "the link that is one, and not the one that is not"
        );
        arrived("baylee://signin".into());
        app.update();
        assert_eq!(app.world().resource::<Arrived>().link, Some(Link::SignIn));
        // Ten a minute: the rest are dropped, not kept for later.
        for _ in 0..20 {
            arrived("baylee://open".into());
        }
        app.update();
        assert_eq!(app.world().resource::<Arrived>().link, Some(Link::Open));
        app.world_mut().resource_mut::<Arrived>().link = None;
        arrived("baylee://signin".into());
        app.update();
        assert_eq!(
            app.world().resource::<Arrived>().link,
            None,
            "the eleventh link within the minute is not read"
        );
        assert!(INBOX.lock().unwrap().is_empty());
    }

    /// A pairing link waits no longer than its two minutes, game or not, and
    /// one that takes an account ten once it met nobody who has one; any other
    /// link waits until the lobby can follow it.
    #[test]
    fn a_pairing_link_waits_no_longer_than_its_claim_window() {
        let pairing = Link::Pair(deeplink::PairLink::new([1; 32], [2; 32]));
        let waited = |link: Link, secs: u64| {
            let mut app = App::new();
            let since = web_time::Instant::now().checked_sub(std::time::Duration::from_secs(secs));
            app.insert_resource(Arrived {
                unmet_since: since.filter(|_| matches!(link, Link::Challenge(_))),
                link: Some(link),
                read_at: since,
            })
            .add_systems(Update, forget_what_waited_too_long);
            app.update();
            app.world().resource::<Arrived>().link.clone()
        };
        assert_eq!(waited(pairing.clone(), 60), Some(pairing.clone()));
        assert_eq!(waited(pairing, PAIR_WAIT.as_secs()), None);
        assert_eq!(waited(Link::SignIn, 3600), Some(Link::SignIn));
        let challenge = Link::Challenge([7; 16]);
        assert_eq!(waited(challenge.clone(), 590), Some(challenge.clone()));
        assert_eq!(waited(challenge, ACCOUNT_WAIT.as_secs()), None);
    }
}
