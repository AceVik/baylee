//! Development pictures use a synthetic landscape and a memory-only conversation.
use super::{
    ChatUi, ConvId, Failure, Files, LineKey, LobbyState, Opened, P, Page, Sealed, Sheet,
    SocialHost, Transfer, api,
    edit::{Change, Edit},
    picture, sized,
};
use crate::social::{now_ms, window};
use baylee_client_core::social::media::voice as codec;
use baylee_client_core::social::{ChatView, Intent};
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
        let pixels = landscape();
        let sound = matches!(
            scene.chat_media.as_str(),
            "voice" | "listen" | "recording" | "refused"
        );
        let samples = sound.then(synthetic);
        let (word, description) = if let Some(samples) = &samples {
            let Some((info, _)) = codec::encode(samples) else {
                return;
            };
            (P::VoiceMessage, info)
        } else {
            (P::MediaPicture, picture::describe(&pixels))
        };
        let Some(encoded) = Sealed::new(description.clone(), b"fixture") else {
            return;
        };
        let Some(media) = encoded.stored(api::Stored {
            id: uuid::Uuid::now_v7().into_bytes(),
            expires: 1,
        }) else {
            return;
        };
        let Some(body) = media.body(word.text(lang), &scene.query) else {
            return;
        };
        let Some(mut images) = world.get_resource_mut::<Assets<Image>>() else {
            return;
        };
        let texture = images.add(sized(&pixels));
        let mut files = Files::default();
        let mut sheet = None;
        let mut page = Page {
            source: Some(Arc::new(pixels.clone())),
            image: Some(texture.clone()),
            edit: Edit::all(pixels.dimensions()),
            ..default()
        };
        match scene.chat_media.as_str() {
            "voice" => {
                files.keep(
                    key.clone(),
                    Opened {
                        samples: samples.map(Arc::new),
                        at: now_ms(),
                        pixels: default(),
                        tile: default(),
                        cipher: Arc::new(encoded.bytes),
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
            "sheet" | "crop" | "sending" | "failed" => {
                page.target = Some(conv.clone());
                page.input = baylee_client_core::textbuf::TextBuffer::new(&scene.query);
                page.transfer = match scene.chat_media.as_str() {
                    "sending" => Transfer::Sending(62, 100),
                    "failed" => Transfer::Failed(Failure::Busy),
                    _ => Transfer::Prepared,
                };
                if scene.chat_media == "crop" {
                    page.crop = true;
                    page.edit
                        .change(pixels.dimensions(), Change::Ratio(Some((1, 1))));
                }
                files.page = page;
                sheet = Some(Sheet::Media);
            }
            "picture" | "full" | "report" => {
                files.once.insert(key.clone());
                files.keep(
                    key.clone(),
                    Opened {
                        samples: None,
                        at: now_ms(),
                        pixels: Arc::new(pixels),
                        tile: texture,
                        cipher: Arc::new(encoded.bytes),
                    },
                );
                if scene.chat_media != "picture" {
                    page.line = Some(key.clone());
                    page.report = scene.chat_media == "report";
                    files.page = page;
                    sheet = Some(Sheet::Media);
                }
            }
            "blurred" => (),
            "gone" | "broken" => {
                files.failed.insert(
                    key.clone(),
                    if scene.chat_media == "gone" {
                        Failure::Gone
                    } else {
                        Failure::Broken
                    },
                );
            }
            _ => return,
        }
        world.resource_scope(|world, mut host: Mut<SocialHost>| {
            host.act(Intent::NoticeSeen);
            if let Some(m) = host.machine.as_mut() {
                m.file_seeded_body(&conv, &from, &body, now_ms(), &key.id);
            }
            host.files = files;
            let mut ui = world.resource_mut::<ChatUi>();
            ui.open = true;
            ui.minimised = false;
            ui.drawer = false;
            window::select(&mut host, &mut ui, ChatView::With(conv));
            ui.sheet = sheet;
            ui.typing = false;
            ui.follow = true;
        });
    });
}
