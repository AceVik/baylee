use super::{
    ChatUi, Failure, Files, LineKey, LobbyState, Page, Policy, Sheet, SocialHost, Work,
    destination,
    edit::{Change, Edit},
    filepick, line,
    video::{Act, Video},
    viewer,
    worker::{Reel, whole},
};
use crate::{social::window, ui_button::Clicks};
use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
use baylee_client_table::beside::Beside;
use bevy::{input::keyboard::Key, prelude::*, ui::RelativeCursorPosition, window::FileDragAndDrop};

#[derive(Component, Clone, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(in crate::social) enum Press {
    Pick,
    Play(Option<LineKey>),
    Seek(Option<LineKey>),
    Stop,
    Speed,
    Show(LineKey, bool),
    Again(LineKey),
    /// A file on its way out: again, or not at all.
    Parcel(u64, bool),
    Full(LineKey),
    /// The picture of this conversation after the open one, or before it.
    Beside(bool),
    /// Nearer, or farther away.
    Near(bool),
    Crop(bool),
    Edit(Change),
    Send,
    Save,
    Copy,
    /// What the video on the glass does.
    Act(super::video::Act),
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

/// Ask about a line's file without opening it first: to report it, or to take
/// it back for everybody.
pub(in crate::social) fn question(
    host: &mut SocialHost,
    key: &LineKey,
    report: bool,
    ui: &mut ChatUi,
) {
    let Some(m) = &host.machine else { return };
    let Some((file, sender)) = line(m, key) else {
        return;
    };
    if ui.sheet.is_some() || !host.files.ready || (sender == m.me().tag) == report {
        return;
    }
    host.files.page = Page {
        line: Some(key.clone()),
        sound: file.description.what == super::api::Kind::Voice,
        film: file.description.what == super::api::Kind::Video,
        report,
        delete: !report,
        ..default()
    };
    host.files.touch();
    ui.typing = false;
    ui.sheet = Some(Sheet::Media);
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
    host.files.touch();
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
    let keyed = std::mem::take(&mut host.bypass_change_detection().files.keyed);
    for action in keyed.into_iter().chain(clicks.read()) {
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
                // A recording is fetched once somebody wants to hear it.
                if let Some(key) = key
                    && !host.files.history.contains_key(key)
                {
                    host.files.want(key);
                }
                host.files.voice.play(key.clone(), bar);
                host.files.bump();
            }
            Press::Pick => {
                if let Some(lobby) = lobby.as_deref_mut()
                    && begin(&mut host, &mut ui, None)
                {
                    lobby.files.ask(
                        filepick::Kind::Chat,
                        filepick::title().text(lobby.lobby.lang()),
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
                    // Who is no friend any more starts from the question again.
                    chat.pictures
                        .allowed
                        .retain(|tag| m.contacts().is_friend(tag));
                    window::save_prefs(&mut host, prefs.as_deref_mut(), chat);
                }
                let host = &mut *host;
                host.files.watch(host.machine.as_ref(), &key);
            }
            Press::Again(key) => {
                let host = &mut *host;
                host.files.watch(host.machine.as_ref(), &key);
            }
            Press::Act(act) if ui.sheet == Some(Sheet::Media) => host.files.act(act),
            Press::Parcel(id, again) => host.files.parcel(id, again),
            Press::Full(key) => {
                let host = &mut *host;
                if ui.sheet.is_none()
                    && let Some(m) = &host.machine
                    && host.files.look_at(m, &key)
                {
                    ui.sheet = Some(Sheet::Media);
                }
            }
            Press::Beside(on) => {
                let host = &mut *host;
                if let Some(m) = &host.machine
                    && host.files.full()
                    && let Some(key) = host.files.beside(m, on)
                {
                    host.files.look_at(m, &key);
                }
            }
            Press::Near(near) => viewer::step(&mut host.files.page, Some(near), Vec2::ZERO),
            Press::Cancel => {
                if !host.files.back() {
                    host.files.close(&mut ui);
                }
            }
            Press::Crop(on) if ui.sheet == Some(Sheet::Media) => {
                let files = &mut host.files;
                if files.task.is_none() {
                    files.page.crop = on && files.page.target.is_some();
                    files.touch();
                }
            }
            Press::Edit(change) if ui.sheet == Some(Sheet::Media) => {
                let files = &mut host.files;
                if files.page.target.is_some()
                    && files.task.is_none()
                    && files.page.source.is_some()
                {
                    let size = files.page.size();
                    files.page.edit.change(size, change);
                    files.touch();
                }
            }
            _ if ui.sheet == Some(Sheet::Media) => {
                let host = &mut *host;
                if let (Some(m), Some(bridge)) = (&host.machine, &host.central)
                    && host.files.task.is_none()
                    && host.files.ready
                {
                    if action == Press::Send {
                        host.files.voice.stop();
                        host.files.send(m, &mut ui);
                    } else {
                        host.files.action(m, &bridge.handle, &action);
                    }
                }
            }
            _ => (),
        }
    }
}

impl Files {
    /// Fetch what was let go of, failed for now, or waits to be asked for.
    fn want(&mut self, key: &LineKey) {
        self.parked.remove(key);
        self.later.remove(key);
        if self.failed.get(key) == Some(&Failure::Busy) {
            self.failed.remove(key);
        }
        self.once.insert(key.clone());
        self.bump();
    }

    /// The same for a line's file, and a video is shown once it is here.
    fn watch(&mut self, m: Option<&super::Social>, key: &LineKey) {
        self.want(key);
        let file = m.and_then(|m| line(m, key));
        if file.is_some_and(|(file, _)| file.description.what == super::api::Kind::Video) {
            self.opening = Some(key.clone());
        }
    }

    /// Open a picture or a video of the conversation over the whole window.
    pub(super) fn look_at(&mut self, m: &super::Social, key: &LineKey) -> bool {
        let Some(view) = self.history.get(key).filter(|v| v.samples.is_none()) else {
            return false;
        };
        let Some((media, _)) = line(m, key) else {
            return false;
        };
        let about = &media.description;
        let dims = (about.width, about.height);
        let film = about.what == super::api::Kind::Video;
        let moves = !film && about.frames > 1;
        let (media, cipher) = (media.clone(), view.cipher.clone());
        let (mut reel, mut sharp, mut video) = (None, None, None);
        if film {
            self.voice.stop();
            // More of it is asked for once it is known how large it stands.
            video = Video::received(media, cipher, (1920, 1920));
        } else if moves {
            reel = Reel::received(media, cipher, u32::MAX);
        } else {
            sharp = Some(Beside::start(async move |_| {
                let pixels = whole(&media, &cipher)?;
                let drawn = super::sized(&pixels);
                Some((pixels, drawn))
            }));
        }
        self.page = Page {
            line: Some(key.clone()),
            dims,
            edit: Edit::all(dims),
            image: Some(view.tile.clone()),
            moves,
            film,
            video,
            reel,
            sharp,
            room: self.page.room,
            ..default()
        };
        self.touch();
        true
    }

    /// A key that moves the picture or its frame instead of writing.
    pub(in crate::social) fn steer(&mut self, key: &Key, shift: bool) -> bool {
        let (crop, full) = (self.page.crop, self.full());
        if full && self.page.film && !shift {
            let act = match key {
                Key::Space => Some(Act::Toggle),
                Key::ArrowLeft => Some(Act::Jump(-5000)),
                Key::ArrowRight => Some(Act::Jump(5000)),
                Key::Character(c) if c.eq_ignore_ascii_case("m") => Some(Act::Mute),
                Key::Character(c) if c.eq_ignore_ascii_case("k") => Some(Act::Toggle),
                _ => None,
            };
            if let Some(act) = act {
                self.act(act);
                return true;
            }
        }
        let way = match key {
            Key::ArrowLeft => (-1, 0),
            Key::ArrowRight => (1, 0),
            Key::ArrowUp => (0, -1),
            Key::ArrowDown => (0, 1),
            _ => (0, 0),
        };
        let sign = match key {
            Key::Character(c) => c.as_str(),
            _ => "",
        };
        let press = match (key, sign) {
            (Key::Enter, _) if crop => Press::Crop(false),
            (Key::Enter, _) if !full && self.page.line.is_none() && self.again().is_some() => {
                Press::Send
            }
            (_, "+" | "=") if full => Press::Near(true),
            (_, "-" | "0") if full => Press::Near(false),
            (_, "+" | "=") if crop => Press::Edit(Change::Grow(true)),
            (_, "-") if crop => Press::Edit(Change::Grow(false)),
            _ if way == (0, 0) => return crop || full,
            _ if crop && shift => Press::Edit(Change::Grow(way.0 + way.1 > 0)),
            _ if crop => Press::Edit(Change::Move(way.0, way.1)),
            _ if full && way.1 == 0 && self.page.look.whole() => Press::Beside(way.0 > 0),
            _ if full => {
                let by = -bevy::math::IVec2::new(way.0, way.1).as_vec2() * 80.;
                viewer::step(&mut self.page, None, by);
                return true;
            }
            _ => return false,
        };
        self.keyed.push(press);
        true
    }

    fn action(&mut self, m: &super::Social, account: &super::Account, action: &Press) {
        self.touch();
        let p = &mut self.page;
        p.notice = None;
        let work = match action {
            Press::Save | Press::Copy => {
                let Some(key) = p.line.as_ref() else {
                    return;
                };
                let dir = user_dir(Kind::Downloads, Os::current(), &real_env);
                let name = |ending| format!("Baylee-{}.{ending}", uuid::Uuid::now_v7());
                match (&p.source, dir) {
                    (Some(image), _) if *action == Press::Copy => Work::Copy(image.clone()),
                    (Some(image), Some(dir)) => Work::Save(image.clone(), dir.join(name("png"))),
                    (None, Some(dir)) if (p.moves || p.film) && *action == Press::Save => {
                        let (Some((file, _)), Some(view)) = (line(m, key), self.history.get(key))
                        else {
                            return;
                        };
                        Work::Keep(file.clone(), view.cipher.clone(), dir.join(name("avif")))
                    }
                    (_, None) => {
                        self.refuse(Failure::Broken);
                        return;
                    }
                    _ => return,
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
