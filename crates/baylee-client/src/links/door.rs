//! The door a second client hands its link through, and the arguments.
use super::{DOOR, arrived};

/// At start, before any window: takes a link among the arguments, or hands
/// it to the client already running here and answers `false`, which ends
/// this process before it opens anything. Otherwise opens this client's
/// door and answers `true`.
///
/// Only a client started without a launcher hands over: one the launcher
/// started is the only one its installation runs (the launcher knocked
/// itself if one ran).
#[must_use]
pub fn start() -> bool {
    use baylee_client_core::deployment::{self, Deployment};
    use baylee_update::link::{Door, Knock};
    if deployment::current() == Deployment::Staging {
        return true;
    }
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let link = baylee_update::link::among(&args);
    let launched = crate::update::native::launched_stage();
    let door = match launched {
        Some(stage) => Door::of_stage(stage),
        None => Door::direct(&direct_key()),
    };
    if let (Some(text), None, Ok(door)) = (&link, launched, &door) {
        let knock = Knock {
            link: text.clone(),
            token: None,
        };
        // Short: with nobody behind the door, this client is the one.
        if door
            .knock(&knock, std::time::Duration::from_millis(300))
            .unwrap_or(false)
        {
            return false;
        }
    }
    if let Some(text) = link {
        arrived(text);
    }
    let opened = door
        .and_then(|door| door.open(|knock| arrived(knock.link)))
        .map_err(|err| err.to_string());
    let _ = DOOR.set(opened);
    true
}

/// What tells a client started without a launcher apart: its program and
/// its settings, so two test clients with their own settings never take each
/// other's links.
fn direct_key() -> Vec<u8> {
    let exe = std::env::current_exe().unwrap_or_default();
    let settings = crate::settings::store::folder("").unwrap_or_default();
    [
        exe.as_os_str().as_encoded_bytes(),
        b"\0",
        settings.as_os_str().as_encoded_bytes(),
    ]
    .concat()
}
