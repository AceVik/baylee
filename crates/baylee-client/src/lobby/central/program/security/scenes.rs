//! Explicit, offline dev-control pictures. The system provider is never opened.
use super::{DevicePlatform, Field, LobbyState, Outcome, Phrase, central, mpsc};
use crate::lobby::SettingsPane;
use baylee_account::device::DeviceInfo;
use baylee_quick::{Sealer, Secret, Software};

fn unlock(scene: &str) -> Option<Outcome> {
    let mut sealer = Software::default();
    let key = Secret::generate().ok()?;
    let blob = sealer.seal(key.bytes()).ok()?;
    match scene {
        "locked" => sealer.respond(Outcome::LockedOut),
        "changed" => sealer.respond(Outcome::KeyDead),
        _ => (),
    }
    sealer.unseal(&blob, None, "test").poll()
}

pub(crate) fn device_scene(state: &mut LobbyState, scene: &str, phone: bool) -> bool {
    let Some(answer) = unlock(scene) else {
        return false;
    };
    let lang = state.lobby.lang();
    state.settings = SettingsPane::Closed;
    state.central = None;
    state.lobby = baylee_client_core::lobby::Lobby::new();
    state.lobby.set_lang(lang);
    central::enable(state);
    let table = scene.starts_with("table-");
    let scene = scene.strip_prefix("table-").unwrap_or(scene);
    let account = matches!(scene, "devices" | "off" | "proof" | "full" | "limit");
    let signed = account || matches!(scene, "offer" | "renew");
    if signed {
        crate::account::show_sample(state, true, Some("all"));
        state
            .gateways
            .retain(|url| url.starts_with("http://127.0.0.1"));
        if account && !table {
            state.settings = SettingsPane::Open;
            crate::settingsui::show(state, baylee_client_core::settings_map::Section::Account);
        }
    }
    let Some(central) = &mut state.central else {
        return false;
    };
    let (platform, method) = if phone {
        (DevicePlatform::Android, Phrase::QuickFace)
    } else {
        super::method(std::env::consts::OS).unwrap_or((DevicePlatform::Macos, Phrase::QuickTouch))
    };
    let view = &mut central.quick;
    view.at_table = table;
    view.method = Some(method);
    if !signed {
        state.lobby.set_field(Field::Username, "robin");
        view.names.push("robin".into());
        if scene == "names" {
            view.names.push("kim".into());
        }
        view.focus = true;
        let why = match answer {
            Outcome::LockedOut => Some(Phrase::QuickLocked),
            Outcome::KeyDead => Some(if phone {
                Phrase::QuickChangedFace
            } else {
                Phrase::QuickChanged
            }),
            _ if scene == "removed" => Some(Phrase::QuickPassword),
            _ if scene == "busy" => Some(Phrase::QuickFailed),
            _ => None,
        };
        if let Some(why) = why {
            if matches!(scene, "changed" | "removed") {
                view.names.clear();
            }
            state.lobby.tell(why, &[]);
            state.lobby.focus_on(Field::Password);
            view.focus = false;
        }
    }
    view.offer = scene == "offer";
    view.renew = scene == "renew";
    if scene == "proof"
        && let Some(h) = &central.handle
        && let Ok(mut proof) = h.line.proof.lock()
    {
        *proof = Some(mpsc::sync_channel(1).0);
    }
    if matches!(scene, "devices" | "renew" | "limit") {
        view.here = Some([1; 16]);
        for i in 1..=if scene == "limit" { 5 } else { 2 } {
            view.devices.push(DeviceInfo {
                id: [i; 16],
                label: if i == 1 {
                    method.text(lang).into()
                } else {
                    format!("Mac {i}")
                },
                platform: if i == 1 {
                    platform
                } else {
                    DevicePlatform::Macos
                },
                added_at: 1_798_000_000,
                last_used_at: (i == 1).then_some(1_798_086_400),
            });
        }
    }
    view.notice = match scene {
        "full" => Some(Phrase::QuickFull),
        "limit" => Some(Phrase::QuickLimit),
        _ => None,
    };
    true
}
