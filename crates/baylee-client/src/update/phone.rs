//! The updater on Android: it says that a newer version is out, and no more.
//!
//! Android replaces an app only when its player installs the new package, so
//! nothing is downloaded here. The same thread as a desktop's
//! (`baylee_update::service`) asks GitHub at the same times and
//! answers the newest release that has an Android package: that one is
//! signed by hand and joins its release later than the rest
//! (`docs/mobile/package.md` §"The Android package of a release"), so a
//! release without it is not offered. The card then leads to
//! [`DOWNLOAD_PAGE`].

use super::{Offered, Shown, UpdateNotice, UpdatePlugin, UpdatePrefs, UpdateRequest, Why};
use baylee_update::apply::Unplaceable;
use baylee_update::check::{Context, GITHUB_RELEASES, Manual, Outcome};
use baylee_update::pace::Pace;
use baylee_update::progress::Stage;
use baylee_update::service::{Command, Report, Service, Settings};
use baylee_update::{Version, release};
use bevy::prelude::*;
use std::sync::Mutex;

/// Where a new version is: the page names the newest one, whichever it is.
pub(super) const DOWNLOAD_PAGE: &str = "https://baylee.app/download";

/// The face, and the check behind it.
pub struct PhoneUpdatePlugin;

#[derive(Resource)]
struct Checks(Mutex<Service>);

impl Plugin for PhoneUpdatePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UpdatePlugin);
        let prefs = *app.world().resource::<UpdatePrefs>();
        match start(prefs) {
            Ok(checks) => {
                app.insert_resource(checks)
                    .add_systems(Update, (forward, receive).chain());
            }
            Err(err) => warn!("updates: no check: {err}"),
        }
    }
}

fn settings(prefs: UpdatePrefs) -> Settings {
    Settings {
        check: prefs.check,
        install: false,
        parallel: false,
    }
}

fn start(prefs: UpdatePrefs) -> std::io::Result<Checks> {
    let current = Version::parse(baylee_build::VERSION).map_err(std::io::Error::other)?;
    let context = Context {
        current,
        target: release::ANDROID.to_owned(),
        install: Err(Unplaceable::NotLaunched),
        keys: Vec::new(),
        installs: Err(Manual::Off),
    };
    let api = GITHUB_RELEASES.to_owned();
    Service::start(api, context, settings(prefs), false, Pace::default())
        .map(|service| Checks(Mutex::new(service)))
}

fn forward(mut requests: MessageReader<UpdateRequest>, checks: Res<Checks>) {
    for request in requests.read() {
        let command = match request {
            UpdateRequest::CheckNow => Command::CheckNow,
            UpdateRequest::Prefs(prefs) => Command::Settings(settings(*prefs)),
            UpdateRequest::Hint(version) => match Version::parse(version) {
                Ok(version) => Command::Hint(version),
                Err(_) => continue,
            },
            _ => continue,
        };
        if let Ok(service) = checks.0.lock() {
            service.send(command);
        }
    }
}

fn receive(checks: Res<Checks>, mut notice: ResMut<UpdateNotice>) {
    let Ok(service) = checks.0.lock() else { return };
    while let Ok(report) = service.reports.try_recv() {
        take(&mut notice, report);
    }
}

fn take(notice: &mut UpdateNotice, report: Report) {
    match report {
        Report::Stage(Stage::Offered(details)) => {
            notice.offered = Some(Offered {
                version: details.version,
                notes: details.notes,
                published: details.published,
                size: details.size,
                asset: details.asset,
                target: details.target,
            });
        }
        Report::Expecting(version) => notice.expecting = version,
        Report::Done(outcome) => {
            notice.checked = Some(std::time::SystemTime::now());
            match outcome {
                Outcome::Available { version, .. } => notice.show(Shown::Available {
                    version,
                    page: DOWNLOAD_PAGE.to_owned(),
                    why: Why::Phone,
                }),
                Outcome::Unknown(why) => info!("updates: could not check: {why}"),
                _ => notice.shown = None,
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a check finds becomes a link to the download page, whatever page
    /// the release names, and a failed check says nothing.
    #[test]
    fn a_newer_version_is_a_link_to_the_download_page() {
        let mut notice = UpdateNotice::default();
        take(
            &mut notice,
            Report::Done(Outcome::Unknown("offline".into())),
        );
        assert_eq!(notice.shown, None);
        take(
            &mut notice,
            Report::Done(Outcome::Available {
                version: "9.9.9".into(),
                page: "https://example.org/elsewhere".into(),
                why: Manual::Off,
            }),
        );
        let shown = notice.shown.clone().unwrap();
        assert_eq!(shown.page(), Some("https://baylee.app/download"));
        assert!(super::super::openable(DOWNLOAD_PAGE));
        assert!(matches!(
            shown,
            Shown::Available {
                why: Why::Phone,
                ..
            }
        ));
        take(&mut notice, Report::Done(Outcome::UpToDate));
        assert_eq!(notice.shown, None);
    }

    #[test]
    fn a_phone_never_downloads_an_update() {
        assert!(!settings(UpdatePrefs::default()).install);
    }
}
