//! Native sign-in. Only the render thread starts and polls a system request.
//! A job belongs to one form or one live account, even across a redraw.
use super::{Account, Endpoint, Error, Line, LobbyState, Mailbox, Restored};
use crate::lobby::{Field, auto_login::AutoLogin, central, quick::Act};
use baylee_account::{
    device::DevicePlatform,
    quick::{Failure, List, Local as Installation},
};
use baylee_client_core::{i18n::Phrase, lobby::Face};
use baylee_quick::{Binding, Blob, Outcome, Request};
use bevy::prelude::*;
use std::{
    sync::{Arc, Mutex, atomic::Ordering, mpsc},
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

mod dialog;
#[cfg(feature = "dev-control")]
mod scenes;
#[cfg(test)]
mod tests;
#[cfg(feature = "dev-control")]
pub(crate) use scenes::device_scene;

// Release requires the owner's approval of the privacy wording.
const DEVICE_SIGN_IN: bool = true;
const WAIT: Duration = Duration::from_mins(2);
const RENEW: Duration = Duration::from_mins(12 * 60 - 2);

fn renewal_due(view: &crate::lobby::quick::View, age: Duration) -> bool {
    view.here.is_some() && !view.renew && !view.proof_open && !view.waiting && age >= RENEW
}

pub(in crate::lobby) fn install_security(app: &mut App) {
    dialog::install(app);
    app.add_systems(Update, drive.before(central::sync_gateways));
}

pub(super) fn password(line: &Line) -> Result<Zeroizing<String>, Error> {
    let (send, receive) = mpsc::sync_channel(1);
    *line.proof.lock().map_err(|_| Error::Unavailable)? = Some(send);
    let began = Instant::now();
    while line.active.load(Ordering::Acquire) && began.elapsed() < WAIT {
        match receive.recv_timeout(Duration::from_millis(100)) {
            Ok(secret) if line.active.load(Ordering::Acquire) => return Ok(secret),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
            _ => break,
        }
    }
    if let Ok(mut question) = line.proof.lock() {
        question.take();
    }
    Err(Error::Rejected)
}

fn method(os: &str) -> Option<(DevicePlatform, Phrase)> {
    match os {
        "macos" => Some((DevicePlatform::Macos, Phrase::QuickTouch)),
        "android" => Some((DevicePlatform::Android, Phrase::QuickFace)),
        "windows" => Some((DevicePlatform::Windows, Phrase::QuickHello)),
        _ => None,
    }
}

fn enrolment_label(fallback: &str, machine: Option<&str>) -> String {
    machine
        .and_then(baylee_account::device::label_from)
        .unwrap_or_else(|| fallback.to_owned())
}

fn enabled(automatic: bool, controlled: bool) -> bool {
    DEVICE_SIGN_IN && !automatic && !controlled
}

fn same_form(
    view: &crate::lobby::quick::View,
    scope: &Arc<std::sync::atomic::AtomicBool>,
    chosen: Option<&str>,
    name: &str,
) -> bool {
    !scope.load(Ordering::Acquire)
        && Arc::ptr_eq(&view.scope, scope)
        && chosen.is_none_or(|selected| selected == name)
}

fn notice(error: Failure, method: Phrase) -> Option<Phrase> {
    Some(match error {
        Failure::Cancelled => return None,
        Failure::Locked => Phrase::QuickLocked,
        Failure::Changed if method == Phrase::QuickFace => Phrase::QuickChangedFace,
        Failure::Changed => Phrase::QuickChanged,
        Failure::Password => Phrase::QuickPassword,
        Failure::Full => Phrase::QuickFull,
        Failure::Limit => Phrase::QuickLimit,
        Failure::Storage | Failure::Central(_) => Phrase::QuickFailed,
    })
}

enum Answer {
    Names(Vec<Binding>),
    Listed(Result<List, Failure>, bool),
    Ask(Blob, mpsc::SyncSender<Outcome>),
    Login(Result<Box<Restored>, Failure>),
}

fn ask(
    sender: &mpsc::Sender<Answer>,
    blob: &Blob,
    closed: &std::sync::atomic::AtomicBool,
) -> Outcome {
    if closed.load(Ordering::Acquire) {
        return Outcome::Cancelled;
    }
    let (reply, receive) = mpsc::sync_channel(1);
    let _ = sender.send(Answer::Ask(blob.clone(), reply));
    let result = receive.recv_timeout(WAIT).unwrap_or(Outcome::Cancelled);
    if closed.load(Ordering::Acquire) {
        Outcome::Cancelled
    } else {
        result
    }
}

struct Desk {
    scope: Arc<std::sync::atomic::AtomicBool>,
    local: Installation,
    platform: DevicePlatform,
    label: Phrase,
    opened: Instant,
    settings: bool,
    names: Vec<Binding>,
    selected: Option<String>,
    matched: bool,
    receive: Option<mpsc::Receiver<Answer>>,
    prompt: Option<(Request, mpsc::SyncSender<Outcome>)>,
}

impl Desk {
    fn start(state: &LobbyState) -> Option<Self> {
        let (platform, label) = method(std::env::consts::OS)?;
        let local = Installation::native(crate::settings::store::folder("")?).ok()?;
        let central = state.central.as_ref()?;
        let mut desk = Self {
            scope: central.quick.scope.clone(),
            local,
            platform,
            label,
            opened: Instant::now(),
            settings: false,
            names: Vec::new(),
            selected: None,
            matched: false,
            receive: None,
            prompt: None,
        };
        let endpoint = central.door.clone().ok()?;
        if let Some(handle) = &central.handle {
            desk.submit(handle, endpoint, None, None, state.lobby.lang());
        } else {
            let local = desk.local.clone();
            let sender = desk.channel();
            std::thread::Builder::new()
                .name("device-names".into())
                .spawn(move || {
                    let _ =
                        sender.send(Answer::Names(local.choices(&endpoint).unwrap_or_default()));
                })
                .ok()?;
        }
        Some(desk)
    }

    fn channel(&mut self) -> mpsc::Sender<Answer> {
        let (sender, receiver) = mpsc::channel();
        self.receive = Some(receiver);
        sender
    }

    fn login(&mut self, endpoint: Endpoint, name: &str) -> bool {
        let Some(binding) = self.names.iter().find(|b| b.name == name).cloned() else {
            return false;
        };
        let local = self.local.clone();
        let sender = self.channel();
        self.selected = Some(name.into());
        let closed = self.scope.clone();
        std::thread::Builder::new()
            .name("device-login".into())
            .spawn(move || {
                let login = Account::device_login(endpoint, &local, &binding, |blob| {
                    ask(&sender, blob, &closed)
                })
                .and_then(|(account, handle)| Ok(Box::new(super::restored(account, handle)?)));
                let _ = sender.send(Answer::Login(login));
            })
            .is_ok()
    }

    fn submit(
        &mut self,
        handle: &central::Handle,
        endpoint: Endpoint,
        action: Option<Act>,
        here: Option<[u8; 16]>,
        lang: baylee_client_core::i18n::Lang,
    ) -> bool {
        let local = self.local.clone();
        let sender = self.channel();
        let platform = self.platform;
        let fallback = crate::lobby::quick::platform_name(platform, lang);
        let id = handle.public_id;
        let closed = self.scope.clone();
        handle.submit(async move |clerk| {
            if closed.load(Ordering::Acquire) {
                return;
            }
            let result = match action {
                Some(Act::Enable) => {
                    let label = enrolment_label(fallback, local.device_name().as_deref());
                    clerk.enable_device(&local, platform, &label, |b| ask(&sender, b, &closed))
                }
                Some(Act::Remove(id)) => clerk.remove_device(&local, id),
                Some(Act::Login) => here.ok_or(Failure::Password).and_then(|device| {
                    clerk.renew_device(&local, endpoint, device, |b| ask(&sender, b, &closed))
                }),
                _ => Ok(()),
            };
            let list = result
                .and_then(|()| clerk.devices_here(&local))
                .and_then(|mut list| {
                    if list.offer
                        && let Some(id) = id
                    {
                        local.offered(id)?;
                        list.offer = action.is_none();
                    }
                    Ok(list)
                });
            let _ = sender.send(Answer::Listed(list, action.is_some()));
        })
    }

    fn cancel(&mut self) {
        self.prompt.take();
        self.receive.take();
        self.selected = None;
    }

    fn poll(
        &mut self,
        state: &mut LobbyState,
        prefs: &mut crate::prefs::Prefs,
        mailbox: &Mailbox,
    ) -> bool {
        let Some(central) = &mut state.central else {
            return false;
        };
        let view = &mut central.quick;
        if !same_form(
            view,
            &self.scope,
            self.selected.as_deref(),
            state.lobby.field(Field::Username),
        ) || self.selected.is_some()
            && (state.lobby.busy()
                || state.lobby.face() != Face::SignIn
                || central.pairing.is_some())
        {
            self.cancel();
            view.waiting = false;
            return true;
        }
        let lang = state.lobby.lang();
        if let Some((request, sender)) = self.prompt.as_mut()
            && let Some(result) = request.poll()
        {
            let _ = sender.send(result);
            self.prompt = None;
        }
        let message = self.receive.as_ref().map(mpsc::Receiver::try_recv);
        match message {
            Some(Ok(Answer::Ask(blob, sender))) => {
                self.prompt = Some((
                    self.local.prompt(&blob, Phrase::QuickReason.text(lang)),
                    sender,
                ));
            }
            Some(Ok(Answer::Names(names))) => {
                self.receive = None;
                if let Some(first) = names.first() {
                    view.method = Some(self.label);
                    view.names = names.iter().map(|b| b.name.clone()).collect();
                    if state.lobby.field(Field::Password).is_empty()
                        && state.lobby.face() == Face::SignIn
                        && !state.lobby.busy()
                    {
                        if state.lobby.field(Field::Username).is_empty() {
                            state.lobby.set_field(Field::Username, &first.name);
                        }
                        view.focus = view.selected(state.lobby.field(Field::Username));
                    }
                }
                self.names = names;
                return true;
            }
            Some(Ok(Answer::Listed(result, explicit))) => {
                self.cancel();
                view.waiting = false;
                match result {
                    Ok(list) => {
                        view.method = Some(self.label);
                        view.devices = list.devices;
                        view.here = list.here;
                        view.offer = list.offer || (view.offer && list.here.is_none());
                        if explicit {
                            view.renew = false;
                        }
                    }
                    Err(error) if explicit => view.notice = notice(error, self.label),
                    Err(_) => (),
                }
                return true;
            }
            Some(Ok(Answer::Login(result))) => {
                let name = self.selected.take();
                self.cancel();
                view.waiting = false;
                match result {
                    Ok(restored) => central::receive(state, prefs, mailbox, Ok(restored)),
                    Err(error) => {
                        if matches!(error, Failure::Changed | Failure::Password) {
                            view.names.retain(|n| Some(n) != name.as_ref());
                            self.names.retain(|b| Some(&b.name) != name.as_ref());
                        }
                        if let Some(why) = notice(error, self.label) {
                            state.lobby.tell(why, &[]);
                            state.lobby.focus_on(Field::Password);
                        }
                    }
                }
                return true;
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.cancel();
                view.waiting = false;
                return true;
            }
            _ => (),
        }
        false
    }

    fn act(&mut self, state: &mut LobbyState) -> bool {
        let settings = state.settings_open();
        let Some(central) = &mut state.central else {
            return false;
        };
        let view = &mut central.quick;
        let name = state.lobby.field(Field::Username);
        let matched = view.selected(name);
        let changed = self.matched != matched;
        self.matched = matched;
        if self.receive.is_some() {
            return changed;
        }
        let opening = settings && !self.settings;
        self.settings = settings;
        if renewal_due(view, self.opened.elapsed()) {
            view.renew = true;
            self.opened = Instant::now();
            return true;
        }
        let action = view.intent.take();
        if action.is_none() && !(opening && central.handle.is_some()) {
            return changed;
        }
        let Ok(endpoint) = central.door.clone() else {
            return changed;
        };
        view.waiting = if let Some(handle) = &central.handle {
            self.submit(handle, endpoint, action, view.here, state.lobby.lang()) && action.is_some()
        } else {
            action == Some(Act::Login)
                && matched
                && !state.lobby.busy()
                && state.lobby.face() == Face::SignIn
                && central.pairing.is_none()
                && self.login(endpoint, name)
        };
        true
    }
}

fn drive(
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mailbox: Res<Mailbox>,
    automatic: Option<Res<AutoLogin>>,
    mut held: Local<Mutex<Option<Desk>>>,
) {
    let slot = held
        .get_mut()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(central) = &state.central else {
        *slot = None;
        return;
    };
    if let Some(handle) = central.handle.clone() {
        if !handle.is_active() {
            *slot = None;
            return;
        }
        let unproven = handle.line.unproven.load(Ordering::Acquire);
        if state.quick().is_some_and(|view| view.unproven != unproven)
            && let Some(central) = &mut state.central
        {
            central.quick.unproven = unproven;
        }
        if handle.line.refresh.swap(false, Ordering::AcqRel) && state.lobby.token().is_some() {
            central::refresh_gateway(&state, &mailbox);
        }
    }
    if state
        .quick()
        .is_some_and(|view| view.intent == Some(Act::CheckAdministration))
        || !enabled(
            automatic.is_some(),
            cfg!(any(test, feature = "dev-control")),
        )
    {
        return;
    }
    if slot.as_ref().is_none_or(|desk| {
        !state
            .quick()
            .is_some_and(|v| Arc::ptr_eq(&desk.scope, &v.scope))
    }) {
        *slot = Desk::start(&state);
    }
    if let Some(desk) = slot
        && (desk.poll(state.bypass_change_detection(), &mut prefs, &mailbox)
            || desk.act(state.bypass_change_detection()))
    {
        state.set_changed();
    }
}
