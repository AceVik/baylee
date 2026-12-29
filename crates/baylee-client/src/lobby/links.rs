//! What the lobby does with a `baylee:` link (`docs/client.md` §"Links from
//! the website"). The link waits in [`crate::links::Arrived`] until the
//! lobby is at rest: never in a game (the lobby's systems do not run there),
//! never over a question already open, never while a request is under way.
//!
//! A link never acts by itself. `open` only brings the window forward.
//! `signin` opens Baylee Central's sign-in where nobody is signed in. A
//! pairing link does that too and starts the sign-in from baylee.app over it
//! (`central::pairing`); where somebody is signed in it says so and is
//! dropped.
//!
//! A gateway link and an invite link ask the player, and a challenge's link
//! opens its page. Where nobody is signed in they wait: Central's sign-in,
//! which they open unless it stands already, names what waits and lets the
//! player drop it (`front::waiting`). What the player does there decides
//! what comes next, by itself and once:
//!
//! - signed in at Central, a gateway joins the account's list, Central is
//!   asked who made the invite (`invites::link`), the challenge opens;
//! - past the form without an account, back with `‹`, playing offline, or
//!   signed in at a gateway with accounts of its own, a gateway joins this
//!   device's list. An invite and a challenge take an account at Central:
//!   the player is told so, unless the form said it, and the link waits on
//!   for a sign-in.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::links::Arrived;
use baylee_client_core::deeplink::Link;

/// How many gateways an account's document holds
/// (`baylee_account::data::AccountData`): a link never asks for one more.
pub(super) const ACCOUNT_GATEWAYS: usize = 128;

/// Where a link that waits for the player finds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    /// Signed in at Central.
    Central,
    /// Before Central's sign-in, which names the link.
    Form,
    /// Anywhere else, signed in or not.
    Past,
}

/// What else can stand over the lobby and ask something.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Over<'w> {
    report: Option<Res<'w, crate::report::ReportDesk>>,
    manage: Option<Res<'w, super::manage::Page>>,
}

impl Over<'_> {
    fn asks(&self) -> bool {
        self.report
            .as_ref()
            .is_some_and(|desk| desk.holds_keyboard())
            || self
                .manage
                .as_ref()
                .is_some_and(|page| page.asks_something())
    }
}

/// Follows the link that waits, once the lobby can. `front::waiting::hear` ran
/// before it.
pub(super) fn follow(
    mut state: ResMut<LobbyState>,
    mut arrived: ResMut<Arrived>,
    mailbox: Res<Mailbox>,
    host: Option<Res<crate::social::SocialHost>>,
    over: Over,
) {
    // An invite link's answers from Central: its question waits, as a
    // link does, until nothing else is open.
    let may_ask = at_rest(&state) && !over.asks();
    super::invites::link::answers(&mut state, host.as_deref(), may_ask);
    // Read through `Deref` first: a frame with nothing to do writes nothing.
    let Some(link) = arrived.link.clone() else {
        return;
    };
    // One pairing at a time: a pairing link that comes while one runs is
    // dropped, not followed the moment its panel closes (as the panel a
    // page firing links would otherwise bring back after every Cancel).
    if matches!(link, Link::Pair(_)) && state.pairing_up() {
        arrived.link = None;
        return;
    }
    if !at_rest(&state) || over.asks() {
        return;
    }
    let done = match link {
        Link::Open => true,
        Link::SignIn => {
            if signed_out_at_the_door(&state) {
                open_central(&mut state);
            }
            true
        }
        Link::AddGateway(url) => match meet(&mut state) {
            At::Form => false,
            At::Central | At::Past => {
                propose(&mut state, &url);
                true
            }
        },
        Link::Challenge(_) | Link::Tower(_) | Link::Invite(_) => match meet(&mut state) {
            At::Form => false,
            At::Past => {
                if !state.link_waits.told {
                    state.link_waits.told = true;
                    let needs = if matches!(link, Link::Invite(_)) {
                        Phrase::InviteLinkSignIn
                    } else {
                        Phrase::ChallengeSignIn
                    };
                    state.lobby.tell_refusal(needs, &[]);
                }
                false
            }
            At::Central => {
                match link {
                    Link::Invite(link) => super::invites::link::look(&mut state, link),
                    Link::Tower(id) => challenge(
                        &mut state,
                        &mailbox,
                        baylee_client_core::challenges::Action::Tower(
                            baylee_client_core::tower::Action::Season(id),
                        ),
                    ),
                    Link::Challenge(id) => challenge(
                        &mut state,
                        &mailbox,
                        baylee_client_core::challenges::Action::Select(id),
                    ),
                    _ => {}
                }
                true
            }
        },
        Link::Pair(link) => {
            pair(&mut state, &mailbox, link);
            true
        }
    };
    if done {
        arrived.link = None;
    }
}

/// Opens a challenge's page, or an expedition's.
fn challenge(
    state: &mut LobbyState,
    mailbox: &Mailbox,
    action: baylee_client_core::challenges::Action,
) {
    state.hub = Hub::Challenges;
    state.ensure_central_lobby(mailbox);
    super::challenges::ask(state, action);
}

/// Where the link finds the player. Nobody signed in anywhere is brought to
/// Central's sign-in, once a link.
fn meet(state: &mut ResMut<LobbyState>) -> At {
    if state.central_ready() {
        return At::Central;
    }
    // Offline play leaves the form a launch opened standing behind it, so
    // that Central's sign-in is pending is not enough.
    let before_the_form = before_a_sign_in(state);
    if !before_the_form || (state.link_waits.told && !state.central_pending()) {
        return At::Past;
    }
    if !state.central_pending() {
        open_central(state);
    }
    if !state.link_waits.told {
        state.link_waits.told = true;
    }
    At::Form
}

/// A pairing link: the sign-in from baylee.app, where nobody is signed in,
/// over Central's sign-in. Anyone signed in (at Central, at a gateway, or
/// playing offline) is told so, and the pairing then runs out on the page.
fn pair(state: &mut LobbyState, mailbox: &Mailbox, link: baylee_client_core::deeplink::PairLink) {
    // A link this client claimed already (a second click on the page, or
    // the link again after the sign-in it gave): nothing to do, nothing to
    // say.
    if state.claimed_pairings.contains(link.handle()) {
        return;
    }
    // Central's sign-in may stand already (the form a launch opens): the
    // pairing comes over it.
    let nobody = !state.central_ready() && before_a_sign_in(state);
    if !nobody {
        // Already signed in inside the client and the link targets a gateway:
        // preserve a clean fallback without re-pairing or dropping the target.
        if let Some(origin) = link.gateway() {
            let url = gateway_list::moved(origin).to_string();
            if state.central_ready() {
                if state.gateway_selected && state.gateway == url && state.lobby.token().is_some() {
                    state.lobby.tell(Phrase::LinkGatewayKnown, &[&url]);
                    return;
                }
                if matches!(state.lobby.screen(), Screen::SignIn { .. }) {
                    if let Some(index) = state.gateways.iter().position(|g| g == &url) {
                        if state.select_gateway(index) {
                            http::probe_registration(state, mailbox);
                            if !super::central::terms_pending(state) {
                                super::central::admit(state, mailbox);
                            }
                        }
                        return;
                    }
                    if state.gateways.len() >= ACCOUNT_GATEWAYS {
                        state.lobby.tell_refusal(Phrase::LinkGatewayListFull, &[]);
                    } else {
                        state.confirmation = Some(confirm::Destructive::AddGateway(url));
                    }
                    return;
                }
            }
            propose(state, &url);
            return;
        }
        state.lobby.tell_refusal(Phrase::PairSignedIn, &[]);
        return;
    }
    open_central(state);
    super::central::pairing::start(state, mailbox, link);
}

/// Nothing is open over the lobby and nothing is under way: a question may
/// stand up now without hiding another or being hidden by one.
fn at_rest(state: &LobbyState) -> bool {
    state.confirmation.is_none()
        && !state.pairing_up()
        && state.lobby.deleting_account().is_none()
        && !state.about_open
        && !state.memorial.open
        && state.community_dialog.is_none()
        && !state.giving.open
        && !state.terms.up()
        && !super::central::terms_pending(state)
        && !state.lobby.busy()
        && !state.challenges.model.busy
        && state.challenges.model.confirmation.is_none()
        && !state.challenges.model.tower.abandoning
        && state.challenges.model.tower.upgrade.is_none()
        && state.adding.is_none()
        && matches!(
            state.lobby.screen(),
            Screen::SignIn { .. } | Screen::Table | Screen::Build
        )
}

/// The player stands before a sign-in: with no session at a gateway, and not
/// playing offline.
fn before_a_sign_in(state: &LobbyState) -> bool {
    state.lobby.token().is_none()
        && state.offline.is_none()
        && matches!(state.lobby.screen(), Screen::SignIn { .. })
}

/// Nobody is signed in, anywhere: not at Central (nor on its way), not at a
/// gateway, not playing offline.
fn signed_out_at_the_door(state: &LobbyState) -> bool {
    !state.central_ready() && !state.central_pending() && before_a_sign_in(state)
}

/// Central's sign-in, with `‹` back to the device's gateways.
fn open_central(state: &mut LobbyState) {
    if state.gateway_selected {
        state.leave_gateway();
    }
    super::central::from_link(state);
}

/// A gateway link's question, or why there is none. Signed in at Central the
/// gateway joins the account's list, otherwise the device's.
fn propose(state: &mut LobbyState, url: &str) {
    // The live gateway's former address is asked about, and saved, by
    // today's (`gateway_list::moved`), as a typed one is.
    let url = gateway_list::moved(url).to_string();
    let account = state.central_ready();
    let list = if account {
        &state.gateways[..]
    } else {
        state.device_gateways()
    };
    if list.contains(&url) {
        state.lobby.tell(Phrase::LinkGatewayKnown, &[&url]);
    } else if account && list.len() >= ACCOUNT_GATEWAYS {
        state.lobby.tell_refusal(Phrase::LinkGatewayListFull, &[]);
    } else {
        state.confirmation = Some(confirm::Destructive::AddGateway(url));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::gateway_info::Probe;

    fn lobby() -> App {
        let mut app = App::new();
        app.insert_resource(LobbyState::from_settings(
            crate::settings::ClientSettings::default(),
        ))
        .init_resource::<Arrived>()
        .init_resource::<Mailbox>()
        .add_systems(Update, (front::waiting::hear, follow).chain());
        app
    }

    fn send(app: &mut App, link: Link) {
        app.world_mut().resource_mut::<Arrived>().link = Some(link);
        app.update();
    }

    /// The link meets nobody, and the player goes back from the sign-in it
    /// opened.
    fn send_and_go_back(app: &mut App, link: Link) {
        send(app, link);
        app.world_mut().resource_mut::<LobbyState>().leave_gateway();
        app.update();
    }

    fn state(app: &App) -> &LobbyState {
        app.world().resource::<LobbyState>()
    }

    const ORIGIN: &str = "https://gateway.example.org";

    fn asking(app: &App) -> Option<&str> {
        match &state(app).confirmation {
            Some(confirm::Destructive::AddGateway(url)) => Some(url.as_str()),
            _ => None,
        }
    }

    #[test]
    fn signed_out_a_gateway_link_opens_central_first_and_keeps_the_link() {
        let mut app = lobby();
        send(&mut app, Link::AddGateway(ORIGIN.into()));
        assert!(state(&app).central_pending(), "Central's sign-in is up");
        assert!(state(&app).central_bound(), "with a way back");
        assert!(
            state(&app).link_waits.told,
            "the form says which gateway waits"
        );
        assert_eq!(asking(&app), None, "nothing is asked over the sign-in");
        assert!(
            app.world().resource::<Arrived>().link.is_some(),
            "the link is kept"
        );
        // Still waiting, frame after frame, while the player signs in.
        app.update();
        app.update();
        assert_eq!(asking(&app), None);
        assert!(app.world().resource::<Arrived>().link.is_some());
    }

    #[test]
    fn back_from_that_sign_in_the_device_list_is_asked_about() {
        let mut app = lobby();
        let device = state(&app).gateways.clone();
        send(&mut app, Link::AddGateway(ORIGIN.into()));
        app.world_mut().resource_mut::<LobbyState>().leave_gateway();
        assert!(!state(&app).central_pending());
        assert_eq!(
            state(&app).gateways,
            device,
            "the device's own list is back"
        );
        app.update();
        assert_eq!(asking(&app), Some(ORIGIN));
        assert!(app.world().resource::<Arrived>().link.is_none());
        // Nothing is added by asking.
        assert!(!state(&app).gateways.iter().any(|g| g == ORIGIN));
    }

    #[test]
    fn signed_in_at_central_the_question_comes_at_once() {
        let mut app = lobby();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::super::central::restored_for_test(&mut state, vec![gateway_list::PINNED.into()]);
        }
        assert!(state(&app).central_ready());
        send(&mut app, Link::AddGateway(ORIGIN.into()));
        assert_eq!(asking(&app), Some(ORIGIN));
        assert_eq!(state(&app).gateways, vec![gateway_list::PINNED.to_string()]);
    }

    #[test]
    fn a_gateway_already_saved_is_said_and_not_asked_about() {
        let mut app = lobby();
        app.world_mut()
            .resource_mut::<LobbyState>()
            .gateways
            .push(ORIGIN.into());
        send_and_go_back(&mut app, Link::AddGateway(ORIGIN.into()));
        assert_eq!(asking(&app), None);
        assert!(app.world().resource::<Arrived>().link.is_none());
        assert!(state(&app).lobby.status().contains(ORIGIN));
    }

    /// A link to the live gateway's former address finds it saved by
    /// today's.
    #[test]
    fn a_link_to_the_former_address_finds_the_live_gateway_saved() {
        let mut app = lobby();
        app.world_mut()
            .resource_mut::<LobbyState>()
            .gateways
            .push(gateway_list::PINNED.into());
        send_and_go_back(&mut app, Link::AddGateway(gateway_list::KEYED.into()));
        assert_eq!(asking(&app), None);
        assert!(app.world().resource::<Arrived>().link.is_none());
        assert!(state(&app).lobby.status().contains(gateway_list::PINNED));
    }

    #[test]
    fn a_full_account_list_refuses_a_link() {
        let mut app = lobby();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let full = (0..ACCOUNT_GATEWAYS)
                .map(|n| format!("https://g{n}.example.org"))
                .collect();
            super::super::central::restored_for_test(&mut state, full);
        }
        send(&mut app, Link::AddGateway(ORIGIN.into()));
        assert_eq!(asking(&app), None);
        assert_eq!(state(&app).gateways.len(), ACCOUNT_GATEWAYS);
    }

    #[test]
    fn a_link_waits_while_another_question_is_open() {
        let mut app = lobby();
        app.world_mut().resource_mut::<LobbyState>().confirmation = Some(
            confirm::Destructive::ForgetGateway(gateway_list::PINNED.into()),
        );
        send(&mut app, Link::SignIn);
        assert!(
            !state(&app).central_pending(),
            "nothing moved under the question"
        );
        assert_eq!(app.world().resource::<Arrived>().link, Some(Link::SignIn));
        app.world_mut().resource_mut::<LobbyState>().confirmation = None;
        app.update();
        assert!(state(&app).central_pending());
        assert_eq!(app.world().resource::<Arrived>().link, None);
    }

    #[test]
    fn a_sign_in_link_never_moves_a_player_who_is_signed_in() {
        let mut app = lobby();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::super::central::restored_for_test(&mut state, vec![gateway_list::PINNED.into()]);
        }
        send(&mut app, Link::SignIn);
        assert!(state(&app).central_ready());
        assert_eq!(app.world().resource::<Arrived>().link, None);
        send(&mut app, Link::Open);
        assert_eq!(app.world().resource::<Arrived>().link, None);
    }

    fn pair_link() -> Link {
        Link::Pair(baylee_client_core::deeplink::PairLink::new(
            [1; 32], [2; 32],
        ))
    }

    /// Signed out at the door, a pairing link opens Central's sign-in with
    /// its way back and starts the sign-in from baylee.app over it. A unit
    /// test's Central is a loopback port nobody answers on, so the pairing
    /// ends there, said as Central out of reach: the failure path whole,
    /// through the SDK.
    #[test]
    fn signed_out_a_pairing_link_starts_the_sign_in_from_the_website() {
        let mut app = lobby();
        send(&mut app, pair_link());
        assert!(
            state(&app).central_bound(),
            "Central's sign-in, with a way back"
        );
        assert!(
            state(&app).pairing_up(),
            "the pairing's panel stands over it"
        );
        assert!(app.world().resource::<Arrived>().link.is_none());
        // Another pairing link is dropped while the panel stands; any other
        // link waits.
        send(
            &mut app,
            Link::Pair(baylee_client_core::deeplink::PairLink::new(
                [3; 32], [4; 32],
            )),
        );
        assert!(app.world().resource::<Arrived>().link.is_none());
        assert!(state(&app).pairing_up(), "the first pairing stands");
        send(&mut app, Link::SignIn);
        assert_eq!(app.world().resource::<Arrived>().link, Some(Link::SignIn));
        let mailbox = app.world().resource::<Mailbox>().clone();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let ended = loop {
            let replies = std::mem::take(&mut *mailbox.0.lock().unwrap());
            if let Some(ending) = replies.into_iter().find_map(|reply| match reply {
                Reply::Pairing(_, super::super::central::pairing::News::Ended(ending)) => {
                    Some(ending)
                }
                _ => None,
            }) {
                break ending;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the worker said nothing"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(ended, super::super::central::pairing::Ending::Unavailable);
    }

    /// Signed in, a pairing link is told and dropped: the pairing then runs
    /// out on the page.
    #[test]
    fn signed_in_a_pairing_link_is_said_and_dropped() {
        let mut app = lobby();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::super::central::restored_for_test(&mut state, vec![gateway_list::PINNED.into()]);
        }
        send(&mut app, pair_link());
        assert!(!state(&app).pairing_up());
        assert!(state(&app).central_ready());
        assert!(app.world().resource::<Arrived>().link.is_none());
        assert_eq!(
            state(&app).lobby.status(),
            Phrase::PairSignedIn.text(state(&app).lobby.lang())
        );
        // Signed out, as the sentence asks, the same link is followed: a
        // link refused is not used up.
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::super::central::logout(&mut state, &mut crate::prefs::Prefs::default());
        }
        send(&mut app, pair_link());
        assert!(state(&app).pairing_up(), "the refused link is followed now");
    }

    /// A link this client claimed is not claimed again (a second claim
    /// would read at Central as another program's): a second click on the
    /// page, or the link once more after its panel closed, is dropped
    /// without a word; another pairing is followed.
    #[test]
    fn a_claimed_pairing_link_is_not_claimed_again() {
        let mut app = lobby();
        send(&mut app, pair_link());
        assert!(state(&app).pairing_up());
        super::super::central::pairing::cancel(&mut app.world_mut().resource_mut::<LobbyState>());
        assert!(!state(&app).pairing_up());
        let said = state(&app).lobby.status().to_string();
        send(&mut app, pair_link());
        assert!(
            !state(&app).pairing_up(),
            "the same link is not claimed again"
        );
        assert!(app.world().resource::<Arrived>().link.is_none());
        assert_eq!(state(&app).lobby.status(), said, "and nothing more is said");
        send(
            &mut app,
            Link::Pair(baylee_client_core::deeplink::PairLink::new(
                [5; 32], [6; 32],
            )),
        );
        assert!(state(&app).pairing_up(), "another pairing is followed");
    }

    /// The whole of yes: the question's answer asks the address about
    /// itself, and only an answering gateway joins the list.
    #[test]
    fn yes_asks_the_address_and_only_a_gateway_that_answers_is_saved() {
        let mut app = lobby();
        send_and_go_back(&mut app, Link::AddGateway(ORIGIN.into()));
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let Some(confirm::Destructive::AddGateway(url)) = state.confirmation.take() else {
            panic!("asked");
        };
        let asked = state.ask_gateway(url).expect("asked about itself");
        assert!(!state.gateway_answered(asked.clone(), Probe::Silent));
        assert!(!state.gateways.contains(&asked));
        let asked = state.ask_gateway(asked).expect("asked again");
        assert!(state.gateway_answered(asked.clone(), Probe::Older));
        assert!(state.gateways.contains(&asked));
    }

    #[test]
    fn signed_out_a_pairing_link_with_gateway_carries_the_gateway_into_pairing() {
        let mut app = lobby();
        send(
            &mut app,
            Link::Pair(baylee_client_core::deeplink::PairLink::with_gateway(
                [7; 32],
                [8; 32],
                ORIGIN.into(),
            )),
        );
        assert!(state(&app).pairing_up());
        assert_eq!(
            state(&app).pairing().and_then(|p| p.gateway.as_deref()),
            Some(ORIGIN)
        );
    }

    #[test]
    fn signed_in_at_central_a_pairing_link_with_known_gateway_selects_it_without_re_pairing() {
        let mut app = lobby();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::super::central::restored_for_test(
                &mut state,
                vec![gateway_list::PINNED.into(), ORIGIN.into()],
            );
        }
        send(
            &mut app,
            Link::Pair(baylee_client_core::deeplink::PairLink::with_gateway(
                [9; 32],
                [10; 32],
                ORIGIN.into(),
            )),
        );
        assert!(!state(&app).pairing_up());
        assert!(state(&app).gateway_selected);
        assert_eq!(state(&app).gateway, ORIGIN);
    }

    #[test]
    fn signed_in_at_central_a_pairing_link_with_new_gateway_proposes_adding_it() {
        let mut app = lobby();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::super::central::restored_for_test(&mut state, vec![gateway_list::PINNED.into()]);
        }
        send(
            &mut app,
            Link::Pair(baylee_client_core::deeplink::PairLink::with_gateway(
                [11; 32],
                [12; 32],
                ORIGIN.into(),
            )),
        );
        assert!(!state(&app).pairing_up());
        assert_eq!(asking(&app), Some(ORIGIN));
    }
}
