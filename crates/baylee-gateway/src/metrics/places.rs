//! What fills the disks: how much lies in each place this gateway keeps files in,
//! and how much room the disk under it has. The places are a closed list; nothing
//! an administrator says is ever a path here, and no path is told, only the
//! place's name.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How many files and directories of one place are counted at most.
const MOST: usize = 400_000;
/// How long counting one place may take.
const LONGEST: Duration = Duration::from_secs(30);

/// A place this gateway keeps files in.
/// @openapi rename `DiskPlace`
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// The disk the system lies on. Its files are not this gateway's to count.
    System,
    /// What the supervisor keeps: the record of updates and its choices.
    State,
    /// The programs it fetched, with those of the release before.
    Packages,
    /// Sleeves and playmats players uploaded.
    Pictures,
    /// The mirror of card images.
    Art,
}

impl Place {
    /// Its word, as an answer writes it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::State => "state",
            Self::Packages => "packages",
            Self::Pictures => "pictures",
            Self::Art => "art",
        }
    }
}

/// Where the places are by the environment. One that is switched off, or whose
/// directory nobody named, is none.
pub fn places(env: impl Fn(&str) -> Option<String>) -> Vec<(Place, PathBuf)> {
    let set = |name: &str| env(name).filter(|value| !value.is_empty());
    let kept = |name: &str, unset: &str| {
        let dir = env(name).unwrap_or_else(|| unset.to_owned());
        (!dir.is_empty() && dir != "off").then(|| PathBuf::from(dir))
    };
    let state = set(baylee_companions::wire::SUPERVISED_STATE_VAR)
        .or_else(|| set(baylee_companions::parts::STATE_DIR_VAR))
        .map(PathBuf::from);
    [
        (Place::System, Some(PathBuf::from("/"))),
        (Place::State, state.clone()),
        (
            Place::Packages,
            state.map(|dir| baylee_companions::store::packages(&dir)),
        ),
        (
            Place::Pictures,
            kept("BAYLEE_DECK_IMAGE_PATH", "deck-images"),
        ),
        (Place::Art, kept("BAYLEE_ART_PATH", "art-cache")),
    ]
    .into_iter()
    .filter_map(|(place, dir)| Some((place, dir?)))
    .collect()
}

/// How much lies in a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    /// Its files, in bytes.
    pub bytes: u64,
    /// How many they are.
    pub files: u64,
    /// Whether all of them were counted: a place with too many is said to hold
    /// at least so much.
    pub whole: bool,
}

/// Counts the files under `dir` without following a link, and leaves out the
/// directory `beside`, which is a place of its own. `None` where there is no
/// such directory.
pub fn size(dir: &Path, beside: Option<&Path>) -> Option<Size> {
    size_within(dir, beside, MOST, Instant::now() + LONGEST)
}

fn size_within(dir: &Path, beside: Option<&Path>, most: usize, until: Instant) -> Option<Size> {
    let mut size = Size {
        whole: true,
        ..Size::default()
    };
    let mut left = most;
    let mut open = vec![std::fs::read_dir(dir).ok()?];
    while let Some(entries) = open.last_mut() {
        let Some(entry) = entries.next() else {
            open.pop();
            continue;
        };
        if left == 0 || Instant::now() >= until {
            size.whole = false;
            break;
        }
        left -= 1;
        // The entry itself, not where a link leads.
        let Some((entry, about)) = entry.ok().and_then(|entry| {
            let about = entry.metadata().ok()?;
            Some((entry.path(), about))
        }) else {
            continue;
        };
        if about.is_dir() {
            if beside != Some(&*entry)
                && let Ok(inner) = std::fs::read_dir(&entry)
            {
                open.push(inner);
            }
        } else if about.is_file() {
            size.bytes = size.bytes.saturating_add(about.len());
            size.files += 1;
        }
    }
    Some(size)
}

/// A disk and which of the places lie on it.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Disk {
    /// @description Its size, in bytes, as this process could fill it.
    pub total: u64,
    /// @description Of it in use.
    pub used: u64,
    /// @description The places on it.
    pub places: Vec<Place>,
}

/// The disks under `places`, each once.
#[cfg(unix)]
pub fn disks(places: &[(Place, PathBuf)]) -> Vec<Disk> {
    use std::os::unix::fs::MetadataExt as _;
    let mut found: Vec<(u64, Disk)> = Vec::new();
    for (place, dir) in places {
        let (Ok(about), Ok(fs)) = (std::fs::metadata(dir), rustix::fs::statvfs(dir.as_path()))
        else {
            continue;
        };
        if let Some((_, disk)) = found.iter_mut().find(|(device, _)| *device == about.dev()) {
            disk.places.push(*place);
            continue;
        }
        let total = fs.f_blocks.saturating_mul(fs.f_frsize);
        let disk = Disk {
            total,
            used: total.saturating_sub(fs.f_bavail.saturating_mul(fs.f_frsize)),
            places: vec![*place],
        };
        found.push((about.dev(), disk));
    }
    found.into_iter().map(|(_, disk)| disk).collect()
}

#[cfg(not(unix))]
pub fn disks(_: &[(Place, PathBuf)]) -> Vec<Disk> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soon() -> Instant {
        Instant::now() + LONGEST
    }

    #[test]
    fn a_place_is_where_the_gateway_keeps_it_and_none_where_it_does_not() {
        let named = |set: &'static [(&str, &str)]| {
            places(|name| {
                set.iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| (*v).to_owned())
            })
        };
        assert_eq!(
            named(&[]),
            [
                (Place::System, "/".into()),
                (Place::Pictures, "deck-images".into()),
                (Place::Art, "art-cache".into()),
            ]
        );
        assert_eq!(
            named(&[
                ("BAYLEE_SUPERVISED_STATE", "/srv/state"),
                ("BAYLEE_STATE_DIR", "/elsewhere"),
                ("BAYLEE_DECK_IMAGE_PATH", "off"),
                ("BAYLEE_ART_PATH", ""),
            ]),
            [
                (Place::System, "/".into()),
                (Place::State, "/srv/state".into()),
                (Place::Packages, "/srv/state/packages".into()),
            ]
        );
    }

    #[test]
    fn files_are_counted_once_and_no_link_is_followed() {
        let dir = tempfile::tempdir().unwrap();
        let at = |path: &str| dir.path().join(path);
        std::fs::create_dir_all(at("state/packages/old")).unwrap();
        std::fs::create_dir_all(at("elsewhere")).unwrap();
        std::fs::write(at("state/record"), [0; 10]).unwrap();
        std::fs::write(at("state/packages/one"), [0; 100]).unwrap();
        std::fs::write(at("state/packages/old/two"), [0; 1000]).unwrap();
        std::fs::write(at("elsewhere/much"), [0; 9999]).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(at("elsewhere"), at("state/link")).unwrap();
            std::os::unix::fs::symlink(at("elsewhere/much"), at("state/linked")).unwrap();
        }
        let packages = at("state/packages");
        let of = |bytes, files| {
            Some(Size {
                bytes,
                files,
                whole: true,
            })
        };
        assert_eq!(size(&at("state"), Some(&packages)), of(10, 1));
        assert_eq!(size(&packages, None), of(1100, 2));
        assert_eq!(size(&at("state"), None), of(1110, 3));
        assert_eq!(size(&at("nowhere"), None), None);
        let some = size_within(&at("state"), None, 2, soon()).unwrap();
        assert!(!some.whole && some.bytes <= 1110, "{some:?}");
    }

    #[cfg(unix)]
    #[test]
    fn places_on_one_disk_are_one_disk() {
        let dir = tempfile::tempdir().unwrap();
        let (one, two) = (dir.path().join("one"), dir.path().join("two"));
        std::fs::create_dir(&one).unwrap();
        std::fs::create_dir(&two).unwrap();
        let found = disks(&[
            (Place::Pictures, one),
            (Place::Art, two),
            (Place::State, dir.path().join("nowhere")),
        ]);
        let [disk] = &found[..] else {
            panic!("one disk: {found:?}");
        };
        assert_eq!(disk.places, [Place::Pictures, Place::Art]);
        assert!(disk.used <= disk.total && disk.total > 0);
    }
}
