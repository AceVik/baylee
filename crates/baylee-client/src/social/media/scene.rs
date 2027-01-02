//! Development pictures in a memory-only conversation: a synthetic landscape,
//! or a file of this machine. Both take the whole way of a real one, through
//! the encoder, the seal and the decoder.
use super::{
    ChatUi, Cipher, ConvId, Failure, Files, LineKey, LobbyState, Media, Opened, P, Page, Sealed,
    Sheet, SocialHost, Transfer, api,
    edit::{Change, Edit},
    film::film_image,
    pictures::small,
    sized,
    worker::reader::PLACE,
    worker::{
        Reel,
        apart::{self, Order},
    },
};
use crate::social::{now_ms, window};
use baylee_client_core::social::media::voice as codec;
use baylee_client_core::social::{
    Body, ChatView, Intent,
    media::{Description, most},
};
use baylee_protocol::social::Person;
use bevy::prelude::*;
use image::{Rgba, RgbaImage};
use std::sync::Arc;

fn synthetic() -> Vec<i16> {
    (0..192_000_i32)
        .map(|i| {
            let amplitude = 20 + (i / 4000 * 53 % 175);
            let signal = (i % 320 - 160).abs() / 2 - 40;
            i16::try_from(amplitude * signal * 3).unwrap_or_default()
        })
        .collect()
}

#[derive(serde::Deserialize)]
struct Scene {
    chat_media: String,
    #[serde(default)]
    query: String,
    /// A picture of this machine instead of the landscape.
    #[serde(default)]
    file: Option<std::path::PathBuf>,
}

/// The file behind a scene, as somebody would have chosen it.
fn chosen(scene: &Scene) -> Option<Arc<Vec<u8>>> {
    if let Some(path) = &scene.file {
        return std::fs::read(path).ok().map(Arc::new);
    }
    let mut png = std::io::Cursor::new(Vec::new());
    landscape()
        .write_to(&mut png, image::ImageFormat::Png)
        .ok()?;
    Some(Arc::new(png.into_inner()))
}

/// Made as it would be sent.
fn coded(file: &Arc<Vec<u8>>, size: (u32, u32)) -> Option<(Description, Vec<u8>)> {
    let limit = most(api::Kind::Picture) as usize;
    let cut = Edit::all(size).cut();
    let made = apart::made(file.clone(), cut, limit, &|_| (), || false)?;
    let about = Description {
        what: api::Kind::Picture,
        width: made.size.0,
        height: made.size.1,
        ms: made.ms,
        frames: u32::try_from(made.frames).ok()?,
        preview: made.preview,
    };
    Some((about, made.bytes))
}

fn landscape() -> RgbaImage {
    RgbaImage::from_fn(540, 360, |x, y| {
        let tide = u8::try_from(y / 3).unwrap_or_default();
        let ridge = x.abs_diff(350) / 2;
        let rgb = if y > 250 {
            [23 + tide / 2, 104 + tide / 3, 155 + tide / 4]
        } else if y > 92 + ridge {
            [31, 76, 96]
        } else if y > 125 + x.abs_diff(127) / 2 {
            [81, 108, 140]
        } else if x.abs_diff(209).pow(2) + y.abs_diff(113).pow(2) < 2304 {
            [255, 238, 167]
        } else {
            [121 + tide, 130 + tide, 208 - tide]
        };
        Rgba([rgb[0], rgb[1], rgb[2], 255])
    })
}

/// A video of this machine in the line, on the glass, or about to go out.
fn video(
    world: &mut World,
    scene: &Scene,
    conv: &ConvId,
    key: &LineKey,
) -> Option<(Files, Media, bool)> {
    let path = scene.file.clone()?;
    let mut files = Files::default();
    if scene.chat_media == "video-sheet" {
        // Nobody sees a line of it.
        files.page.target = Some(conv.clone());
        files.page.input = baylee_client_core::textbuf::TextBuffer::new(&scene.query);
        files.clip(path);
        return Some((files, Media::clone(&stand_in()?), true));
    }
    let limit = most(api::Kind::Video);
    let part = (0, baylee_client_core::social::media::MAX_VIDEO_MS);
    let made = baylee_video::apart::made(path, part, limit, || false, PLACE, |_| ())?;
    let about = Description {
        what: api::Kind::Video,
        width: made.size.0,
        height: made.size.1,
        ms: made.ms,
        frames: made.pictures,
        preview: made.preview,
    };
    let sealed = Sealed::new(about, &made.file)?;
    let media = sealed.stored(receipt())?;
    if scene.chat_media == "video-waiting" {
        return Some((files, media, false));
    }
    let first =
        baylee_video::apart::stills(move || Some(made.file), (1, super::TILE), || false, PLACE)
            .pop()?;
    let first = RgbaImage::from_raw(first.size.0, first.size.1, first.rgba)?;
    let tile = world
        .get_resource_mut::<Assets<Image>>()?
        .add(sized(&first));
    files.once.insert(key.clone());
    files.keep(
        key.clone(),
        Opened {
            samples: None,
            at: now_ms(),
            tile,
            cipher: Cipher::of(sealed.bytes, None),
        },
    );
    Some((files, media, false))
}

/// A file nobody opens, where only the sheet over it is looked at.
fn stand_in() -> Option<Media> {
    let about = Description {
        what: api::Kind::Picture,
        width: 1200,
        height: 900,
        ms: 0,
        frames: 1,
        preview: vec![60; 36],
    };
    Sealed::new(about, b"picture")?.stored(receipt())
}

fn receipt() -> api::Stored {
    api::Stored {
        id: uuid::Uuid::now_v7().into_bytes(),
        expires: 1,
    }
}

#[allow(clippy::too_many_lines)] // One queued update builds both the history and its matching view.
pub(crate) fn stage(body: &str, commands: &mut Commands) {
    let Ok(scene) = serde_json::from_str::<Scene>(body) else {
        return;
    };
    commands.queue(move |world: &mut World| {
        let Some(lobby) = world
            .get_resource::<LobbyState>()
            .filter(|l| l.lobby.offline())
        else {
            return;
        };
        let lang = lobby.lobby.lang();
        let Some(m) = world
            .get_resource::<SocialHost>()
            .and_then(SocialHost::machine)
            .filter(|m| m.me().gateway.is_empty())
        else {
            return;
        };
        let Some(from) = m.contacts().friends.first().map(|f| f.person.clone()) else {
            return;
        };
        let Some(conv) = ConvId::dm(&m.me().tag, &from.tag) else {
            return;
        };
        let key = LineKey {
            conv: conv.clone(),
            id: uuid::Uuid::now_v7().to_string(),
        };
        if scene.chat_media.starts_with("files") {
            let mut files = Files {
                armed: scene.chat_media == "files-empty",
                ..default()
            };
            files.stage_kept(312_400_000);
            world.resource_mut::<SocialHost>().files = files;
            let mut ui = world.resource_mut::<ChatUi>();
            (ui.open, ui.minimised) = (true, false);
            ui.sheet = Some(Sheet::Privacy);
            return;
        }
        // The days of a file are counted from its message.
        let at = if scene.chat_media == "expired" {
            now_ms() - 40 * 86_400_000
        } else {
            now_ms()
        };
        if scene.chat_media.starts_with("video") {
            let Some((files, media, sheet)) = video(world, &scene, &conv, &key) else {
                return;
            };
            let words = if sheet { "" } else { scene.query.as_str() };
            let Some(body) = media.body(P::VideoMessage.text(lang), words) else {
                return;
            };
            let full = scene.chat_media == "video-full";
            show(world, files, (conv, from, body, key, at), sheet, full);
            return;
        }
        let Some(file) = chosen(&scene) else { return };
        let Some((pixels, moves)) = apart::first(Order::Open, file.clone(), || false) else {
            return;
        };
        let sound = matches!(
            scene.chat_media.as_str(),
            "voice" | "listen" | "recording" | "refused"
        );
        let samples = sound.then(synthetic);
        let (word, made) = if let Some(samples) = &samples {
            (P::VoiceMessage, codec::encode(samples))
        } else {
            (P::MediaPicture, coded(&file, pixels.dimensions()))
        };
        let Some((description, bytes)) = made else {
            return;
        };
        let Some(encoded) = Sealed::new(description.clone(), &bytes) else {
            return;
        };
        let Some(media) = encoded.stored(receipt()) else {
            return;
        };
        let seen = media.clone();
        let Some(body) = media.body(word.text(lang), &scene.query) else {
            return;
        };
        let Some(mut images) = world.get_resource_mut::<Assets<Image>>() else {
            return;
        };
        let (dims, tile) = (pixels.dimensions(), |side| {
            let order = Order::show(&description, side);
            apart::first(order, Arc::new(bytes.clone()), || false)
        });
        let side = if moves { small(dims) } else { super::TILE };
        let texture = if sound {
            Handle::default()
        } else {
            let Some((little, _)) = tile(side) else {
                return;
            };
            images.add(if moves {
                film_image(little.dimensions(), little.into_raw())
            } else {
                sized(&little)
            })
        };
        let whole = images.add(if moves {
            film_image(dims, pixels.as_raw().clone())
        } else {
            sized(&pixels)
        });
        let mut files = Files::default();
        let mut sheet = None;
        let mut page = Page {
            source: Some(Arc::new(pixels)),
            image: Some(whole),
            own: true,
            dims,
            moves,
            edit: Edit::all(dims),
            ..default()
        };
        match scene.chat_media.as_str() {
            "voice" => {
                files.keep(
                    key.clone(),
                    Opened {
                        samples: samples.map(Arc::new),
                        at: now_ms(),
                        tile: default(),
                        cipher: Cipher::of(encoded.bytes, None),
                    },
                );
            }
            "listen" | "recording" | "refused" => {
                files.page = Page {
                    target: Some(conv.clone()),
                    sound: true,
                    levels: description.preview,
                    time_ms: description.ms,
                    ..default()
                };
                match scene.chat_media.as_str() {
                    "listen" => {
                        files.page.samples = samples.map(Arc::new);
                        files.page.transfer = Transfer::Prepared;
                    }
                    "recording" => {
                        files.page.recording = Some(super::voice::Recording::synthetic());
                    }
                    _ => files.page.refused = true,
                }
                sheet = Some(Sheet::Media);
            }
            "sending" | "failed" => {
                page.file = Some(file);
                page.input = baylee_client_core::textbuf::TextBuffer::new(&scene.query);
                files.stand(&conv, page, scene.chat_media == "failed");
            }
            "sheet" | "crop" => {
                page.target = Some(conv.clone());
                page.reel = moves.then(|| Reel::chosen(file.clone())).flatten();
                page.file = Some(file);
                page.input = baylee_client_core::textbuf::TextBuffer::new(&scene.query);
                page.transfer = Transfer::Prepared;
                if scene.chat_media == "crop" {
                    page.crop = true;
                    page.edit.change(dims, Change::Ratio(Some((1, 1))));
                }
                files.page = page;
                sheet = Some(Sheet::Media);
            }
            "picture" | "full" | "report" => {
                files.once.insert(key.clone());
                let sealed = Cipher::of(encoded.bytes, None);
                files.keep(
                    key.clone(),
                    Opened {
                        samples: None,
                        at: now_ms(),
                        tile: texture,
                        cipher: sealed.clone(),
                    },
                );
                if scene.chat_media != "picture" {
                    page.line = Some(key.clone());
                    page.reel = moves
                        .then(|| Reel::received(seen, sealed, u32::MAX))
                        .flatten();
                    page.report = scene.chat_media == "report";
                    files.page = page;
                    sheet = Some(Sheet::Media);
                }
            }
            "blurred" => (),
            "gone" | "expired" | "broken" => {
                files.failed.insert(
                    key.clone(),
                    if scene.chat_media == "broken" {
                        Failure::Broken
                    } else {
                        Failure::Gone
                    },
                );
            }
            _ => return,
        }
        show(
            world,
            files,
            (conv, from, body, key, at),
            sheet.is_some(),
            false,
        );
    });
}

/// Puts the line into its conversation and the sheet over it, `full` with the
/// line's own file.
fn show(
    world: &mut World,
    files: Files,
    (conv, from, body, key, at): (ConvId, Person, Body, LineKey, u64),
    sheet: bool,
    full: bool,
) {
    world.resource_scope(|world, mut host: Mut<SocialHost>| {
        host.act(Intent::NoticeSeen);
        if let Some(m) = host.machine.as_mut() {
            m.file_seeded_body(&conv, &from, &body, at, &key.id);
        }
        host.files = files;
        let mut ui = world.resource_mut::<ChatUi>();
        ui.open = true;
        ui.minimised = false;
        ui.drawer = false;
        window::select(&mut host, &mut ui, ChatView::With(conv));
        let host = &mut *host;
        let opened = full
            && host
                .machine
                .as_ref()
                .is_some_and(|m| host.files.look_at(m, &key));
        ui.sheet = (sheet || opened).then_some(Sheet::Media);
        host.files.tell(&mut ui);
        ui.typing = false;
        ui.follow = true;
    });
}
