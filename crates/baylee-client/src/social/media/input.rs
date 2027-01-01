use super::{
    ChatUi, Failure, Files, LineKey, LobbyState, P, Page, Policy, Sheet, SocialHost, Transfer,
    Work, destination,
    edit::{Change, Edit},
    filepick, line,
};
use crate::{social::window, ui_button::Clicks};
use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
use bevy::{prelude::*, ui::RelativeCursorPosition, window::FileDragAndDrop};

#[derive(Component, Clone, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(in crate::social) enum Press {
    Pick,
    Play(Option<LineKey>),
    Seek(Option<LineKey>),
    Stop,
    Speed,
    Show(LineKey, bool),
    Full(LineKey),
    Edit(Change),
    Send,
    Save,
    Copy,
    Delete,
    Report,
    Consent,
    Submit,
    Cancel,
}

pub(in crate::social) fn paste(host: &mut SocialHost, ui: &mut ChatUi) {
    if filepick::takes_drops() {
        begin(host, ui, Some(Work::Paste));
    }
}

fn begin(host: &mut SocialHost, ui: &mut ChatUi, work: Option<Work>) -> bool {
    if !ui.media_ready || !host.files.ready || ui.sheet.is_some() || !ui.shown() {
        return false;
    }
    let Some(target) = host.machine().and_then(destination) else {
        return false;
    };
    let Some(bridge) = host.central.as_ref() else {
        return false;
    };
    if bridge.trouble().is_some() || host.files.task.is_some() {
        return false;
    }
    let picking = work.is_none();
    host.files.page = Page {
        target: Some(target),
        picking,
        ..default()
    };
    if let Some(m) = host.machine.as_mut() {
        m.composer_mut().dismiss();
    }
    ui.typing = false;
    ui.sheet = Some(Sheet::Media);
    if let Some(work) = work
        && !host.files.start(&bridge.handle, work)
    {
        host.files.refuse(Failure::Busy);
    }
    host.files.bump();
    true
}

pub(super) fn drops(
    mut events: MessageReader<FileDragAndDrop>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    panels: Query<&RelativeCursorPosition, With<window::ChatSurface>>,
) {
    for event in events.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = event
            && ui.media_ready
            && panels.iter().any(RelativeCursorPosition::cursor_over)
            && begin(&mut host, &mut ui, Some(Work::Drop(path_buf.clone())))
        {
            break;
        }
    }
}

#[allow(clippy::too_many_lines)] // One dispatch for buttons in the conversation and the sheet.
pub(super) fn presses(
    mut clicks: Clicks<Press>,
    locator: super::voice::Locator,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut lobby: Option<ResMut<LobbyState>>,
    mut prefs: Option<ResMut<crate::prefs::Prefs>>,
) {
    for action in clicks.read() {
        match action {
            Press::Stop => {
                if let Some(recording) = &host.files.page.recording {
                    recording.stop();
                }
            }
            Press::Speed => {
                host.files.voice.speed = (host.files.voice.speed + 1) % 3;
                host.files.bump();
            }
            Press::Play(ref key) | Press::Seek(ref key) => {
                if ui.sheet.is_some()
                    && (ui.sheet != Some(Sheet::Media) || *key != host.files.page.line)
                {
                    continue;
                }
                let bar = if matches!(action, Press::Seek(_)) {
                    Some(locator.bar(key.as_ref()).unwrap_or_default())
                } else {
                    None
                };
                host.files.voice.play(key.clone(), bar);
                host.files.bump();
            }
            Press::Pick => {
                if let Some(lobby) = lobby.as_deref_mut()
                    && begin(&mut host, &mut ui, None)
                {
                    lobby.files.ask(
                        filepick::Kind::Chat,
                        P::MediaPicture.text(lobby.lobby.lang()),
                    );
                }
            }
            Press::Show(key, always) => {
                let Some(m) = host.machine() else {
                    continue;
                };
                let Some((_, sender)) = line(m, &key) else {
                    continue;
                };
                let mut chat = m.prefs().clone();
                if chat.pictures.policy == Policy::Never {
                    continue;
                }
                if always && m.contacts().is_friend(sender) {
                    chat.pictures.allowed.insert(sender.to_owned());
                    window::save_prefs(&mut host, prefs.as_deref_mut(), chat);
                }
                host.files.once.insert(key);
                host.files.bump();
            }
            Press::Full(key) => {
                if ui.sheet.is_some() {
                    continue;
                }
                let Some(view) = host.files.history.get(&key) else {
                    continue;
                };
                let description = host
                    .machine()
                    .and_then(|m| line(m, &key))
                    .map(|(f, _)| &f.description);
                let page = Page {
                    time_ms: description.map_or(0, |d| d.ms),
                    levels: description.map_or_else(Vec::new, |d| d.preview.clone()),
                    line: Some(key),
                    edit: Edit::all(view.pixels.dimensions()),
                    image: view.samples.is_none().then(|| view.texture.clone()),
                    source: view.samples.is_none().then(|| view.pixels.clone()),
                    samples: view.samples.clone(),
                    ..default()
                };
                host.files.page = page;
                host.files.bump();
                ui.sheet = Some(Sheet::Media);
            }
            Press::Cancel => host.files.close(&mut ui),
            Press::Edit(change) if ui.sheet == Some(Sheet::Media) => {
                let files = &mut host.files;
                if files.page.sealed.is_none()
                    && files.task.is_none()
                    && let Some(pixels) = &files.page.source
                {
                    files.page.edit.change(pixels.dimensions(), change);
                    files.page.crop = !matches!(change, Change::Reset)
                        && (files.page.crop || matches!(change, Change::Square | Change::Free));
                    files.bump();
                }
            }
            _ if ui.sheet == Some(Sheet::Media) => {
                let host = &mut *host;
                if let (Some(m), Some(bridge)) = (&host.machine, &host.central)
                    && host.files.task.is_none()
                    && host.files.ready
                {
                    host.files.action(m, &bridge.handle, &action);
                }
            }
            _ => (),
        }
    }
}

impl Files {
    fn action(&mut self, m: &super::Social, account: &super::Account, action: &Press) {
        self.bump();
        let p = &mut self.page;
        p.notice = None;
        let work = match action {
            Press::Send => {
                if !p
                    .target
                    .as_ref()
                    .is_some_and(|target| m.media_allowed(target))
                {
                    return;
                }
                if let Some(file) = p.sealed.clone() {
                    let reconcile = p.transfer == Transfer::Failed(Failure::Uncertain);
                    self.upload(account, file, reconcile);
                    return;
                }
                self.voice.stop();
                if serde_json::to_string(p.input.text()).map_or(true, |s| s.len() > 1902)
                    || baylee_client_core::social::text::needs_cleaning(p.input.text())
                {
                    p.notice = Some(P::LinkTooBig);
                    return;
                }
                p.transfer = Transfer::Sealing;
                if let Some(samples) = &p.samples {
                    Work::Voice(samples.clone())
                } else if let Some(image) = &p.source {
                    Work::Seal(image.clone(), p.edit)
                } else {
                    return;
                }
            }
            Press::Save | Press::Copy => {
                let Some(image) = p.source.as_ref().filter(|_| p.line.is_some()) else {
                    return;
                };
                if *action == Press::Copy {
                    Work::Copy(image.clone())
                } else if let Some(dir) = user_dir(Kind::Downloads, Os::current(), &real_env) {
                    Work::Save(
                        image.clone(),
                        dir.join(format!("Baylee-{}.png", uuid::Uuid::now_v7())),
                    )
                } else {
                    self.refuse(Failure::Broken);
                    return;
                }
            }
            Press::Consent if p.report => {
                p.share = !p.share;
                return;
            }
            _ => {
                let Some(key) = p.line.as_ref() else {
                    return;
                };
                let Some((file, sender)) = line(m, key) else {
                    return;
                };
                let own = sender == m.me().tag;
                match action {
                    Press::Delete if own && p.delete => Work::Delete(file.id),
                    Press::Delete if own => {
                        p.delete = true;
                        return;
                    }
                    Press::Report if !own => {
                        p.report = true;
                        p.share = false;
                        p.input.clear();
                        return;
                    }
                    Press::Submit if !own && p.report && !p.input.text().trim().is_empty() => {
                        let copy = if p.share {
                            let Some(view) = self.history.get(key) else {
                                return;
                            };
                            Some(view.cipher.clone())
                        } else {
                            None
                        };
                        Work::Report(file.clone(), p.input.text().trim().into(), copy)
                    }
                    _ => return,
                }
            }
        };
        if !self.start(account, work) {
            self.refuse(Failure::Busy);
        }
    }
}
