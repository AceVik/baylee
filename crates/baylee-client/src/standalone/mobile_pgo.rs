//! A fixed, unattended local match for the instrumented phone build only.
//! The shipping build consumes its profile and contains no training entry point.

use crate::{Duel, host::LocalHost};
use baylee_ai::HeuristicAgent;
use baylee_cards::decks::{load_acceptance, preset_for};
use baylee_core::ids::PlayerId;
use baylee_core::preset::{AIProfile, HouseRules, RULES_REVISION, SeatController};
use std::{fs, io, path::Path};

#[cfg(not(target_arch = "wasm32"))]
pub(super) mod art;

#[cfg(all(
    baylee_mobile_pgo,
    not(all(target_arch = "aarch64", any(target_os = "android", target_os = "ios")))
))]
compile_error!("baylee_mobile_pgo is only for instrumented ARM64 phone builds");
#[cfg(all(baylee_mobile_pgo, feature = "dev-control"))]
compile_error!("on-device PGO must run without dev-control");

/// Keep the same shuffle, in-process engine and bounded AI work every run.
/// The synchronous adapter avoids the worker's wall-clock search budget.
fn host() -> Result<LocalHost, String> {
    const DECKS: &str = include_str!("../../../../data/acceptance-decks.txt");
    let player = load_acceptance(DECKS, "Allytifact")?;
    let house = load_acceptance(DECKS, "Victory")?;
    let mut preset = preset_for(0x5eed_1234, &player, &house);
    preset.seats[0].controller = SeatController::Open;
    preset.house_rules = HouseRules {
        colorless_pays_generic_first: true,
        stack_hold_tracks_objects: true,
        rules_revision: RULES_REVISION,
        ..HouseRules::for_a_table()
    };
    LocalHost::new(&preset, PlayerId::new(0), &["Baylee", "House"])
        .map(|host| host.with_pump_budget(16))
        .ok_or_else(|| "could not start the local training duel".to_owned())
}

/// One answer every few frames leaves time for the HUD, card motion, new
/// views and the regular input queue. A broken table must not publish a
/// profile of an idle loading screen, or keep trying to write every frame.
struct Training {
    agent: HeuristicAgent,
    frames: u32,
    played: bool,
}

const FRAMES: u32 = 600;

impl Training {
    fn new() -> Self {
        Self {
            agent: HeuristicAgent::new(AIProfile::default()),
            frames: 0,
            played: false,
        }
    }

    fn step(
        &mut self,
        duel: &mut Duel,
        capture: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        if self.frames == FRAMES {
            return Ok(());
        }
        self.frames += 1;
        if let Some(view) = &duel.view {
            self.played |= view.turn >= 2 && !view.battlefield.is_empty();
            if self.frames.is_multiple_of(6)
                && duel.curtain_up
                && duel.outbox.is_empty()
                && let Some(prompt) = &duel.interaction
                && prompt.is_mine()
                && !matches!(
                    prompt.pending(),
                    baylee_engine::choice::Pending::GameOver(_)
                )
            {
                duel.submit(self.agent.act(view, prompt.pending()));
            }
        }
        if self.frames == FRAMES {
            if !self.played {
                return Err(io::Error::other("training duel did not advance"));
            }
            capture()?;
        }
        Ok(())
    }
}

/// Only a complete, closed raw profile is visible to the host polling the
/// application container. Both paths are inside the same private directory.
fn publish(dir: &Path, dump: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    // LLVM interprets percent substitutions even in directory names.
    if !dir.is_absolute() || dir.as_os_str().as_encoded_bytes().contains(&b'%') {
        return Err(io::Error::other("invalid training directory"));
    }
    fs::create_dir_all(dir)?;
    let pending = dir.join(".baylee.profraw.tmp");
    // The runtime can append. Discard a partial write from a killed run.
    match fs::remove_file(&pending) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let result = dump(&pending).and_then(|()| {
        let file = fs::OpenOptions::new().write(true).open(&pending)?;
        if file.metadata()?.len() == 0 {
            return Err(io::Error::other("empty training profile"));
        }
        file.sync_all()?;
        fs::rename(&pending, dir.join("baylee.profraw"))
    });
    if result.is_err() {
        let _ = fs::remove_file(pending);
    }
    result
}

#[cfg(baylee_mobile_pgo)]
fn dump(path: &Path) -> io::Result<()> {
    use std::ffi::{CString, c_char, c_int};

    // SAFETY: compiler-rt/lib/profile/InstrProfiling.h declares these exact
    // C signatures. Rust's -Cprofile-generate links the matching runtime.
    unsafe extern "C" {
        fn __llvm_profile_set_filename(filename: *const c_char);
        fn __llvm_profile_dump() -> c_int;
    }

    let name = CString::new(path.as_os_str().as_encoded_bytes())?;
    // SAFETY: the NUL-terminated string lives through both calls and the
    // runtime copies it. Only this one-shot system configures the runtime.
    // dump() flushes counters and indirect-call values synchronously and
    // marks the profile dumped, preventing a second write on process exit.
    let status = unsafe {
        __llvm_profile_set_filename(name.as_ptr());
        __llvm_profile_dump()
    };
    if status != 0 {
        return Err(io::Error::other("LLVM profile dump failed"));
    }
    Ok(())
}

#[cfg(baylee_mobile_pgo)]
fn directory() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    {
        bevy::android::ANDROID_APP.get()?.internal_data_path()
    }
    #[cfg(target_os = "ios")]
    {
        Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join("Documents"))
    }
}

#[cfg(baylee_mobile_pgo)]
pub(super) fn run() {
    use bevy::prelude::*;

    let mut app = super::client_app(true);
    let Some(dir) = directory() else {
        error!("mobile PGO: missing private profile directory");
        return;
    };
    let host = match host() {
        Ok(host) => host,
        Err(reason) => {
            error!("mobile PGO: {reason}");
            return;
        }
    };
    // Embedded English text is sufficient. Never send localization queries
    // to the fallback service, including on phones with another locale.
    let offline = |mut settings: ResMut<crate::settings::ClientSettings>| {
        if settings.lang != "en" {
            settings.lang = "en".into();
        }
    };
    let mut training = Training::new();
    app.insert_resource(crate::InstalledHost(Box::new(host)))
        .add_systems(Startup, super::open_duel)
        .add_systems(Update, offline.before(crate::cardtext::request))
        .add_systems(Last, move |mut duel: ResMut<Duel>| {
            if let Err(reason) = training.step(&mut duel, || publish(&dir, dump)) {
                error!("mobile PGO: {reason}");
            }
        })
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{DuelHost, HostMessage};

    #[test]
    fn a_local_duel_advances_and_captures_once_without_input() {
        let mut host = host().unwrap();
        let mut duel = Duel::default();
        let mut training = Training::new();
        let mut captures = 0;
        for frame in 1..=FRAMES + 12 {
            for message in host.poll() {
                match message {
                    HostMessage::Static(data) => duel.statics = Some(*data),
                    HostMessage::View(view, _) => duel.receive_view(*view),
                    HostMessage::Choice(prompt, _) => duel.receive_choice(*prompt),
                    HostMessage::Curtain => duel.curtain_up = true,
                    HostMessage::Failed(reason) => panic!("training action failed: {reason}"),
                    _ => {}
                }
            }
            training
                .step(&mut duel, || {
                    assert_eq!(frame, FRAMES);
                    captures += 1;
                    Ok(())
                })
                .unwrap();
            for action in duel.outbox.drain(..) {
                host.submit(action);
                duel.interaction = None;
            }
        }
        assert_eq!(captures, 1);
    }

    #[test]
    fn a_stalled_table_cannot_publish_an_idle_profile() {
        let mut training = Training::new();
        let mut duel = Duel::default();
        for frame in 1..=FRAMES + 1 {
            let result = training.step(&mut duel, || panic!("idle training must never publish"));
            assert_eq!(result.is_err(), frame == FRAMES);
        }
    }

    #[test]
    fn publication_hides_partial_writes_and_never_appends_to_old_data() {
        let dir = std::env::temp_dir().join(format!("baylee-pgo-{}", uuid::Uuid::now_v7()));
        fs::create_dir(&dir).unwrap();
        let profile = dir.join("baylee.profraw");
        let pending = dir.join(".baylee.profraw.tmp");
        fs::write(&pending, b"interrupted").unwrap();
        publish(&dir, |path| {
            assert!(!path.exists());
            fs::write(path, b"finished")?;
            assert!(!profile.exists());
            Ok(())
        })
        .unwrap();
        assert_eq!(fs::read(&profile).unwrap(), b"finished");
        assert!(
            publish(&dir, |path| {
                fs::write(path, b"incomplete")?;
                Err(io::Error::other("write failed"))
            })
            .is_err()
        );
        assert!(publish(&dir, |path| fs::write(path, b"")).is_err());
        assert_eq!(fs::read(&profile).unwrap(), b"finished");
        assert!(!pending.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_paths_never_reach_the_profiler() {
        let pattern = std::env::temp_dir().join("%p");
        for path in [Path::new("relative"), pattern.as_path()] {
            assert!(publish(path, |_| panic!("invalid profile path accepted")).is_err());
        }
    }
}
