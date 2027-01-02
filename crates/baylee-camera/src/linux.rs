//! Linux: V4L2, spoken to directly.
//!
//! A sandbox without `/dev/video*` offers its cameras through its portal and
//! `PipeWire` only. There this lists none, which is a gap to close once the
//! game is shipped in one.
#![allow(unsafe_code)]

mod node;
mod run;
mod v4l2;
mod watch;

use std::{io, path::PathBuf};

pub(crate) use run::Source;
pub(crate) use watch::Watch;

use crate::{Camera, Facing, Permission, Refused};
use node::Node;

/// Every file the kernel has for a camera, or for something like one.
fn files() -> Vec<PathBuf> {
    let Ok(folder) = std::fs::read_dir("/dev") else {
        return vec![];
    };
    let mut files: Vec<(u32, PathBuf)> = folder
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let number = entry.file_name().to_str()?.strip_prefix("video")?.parse();
            Some((number.ok()?, entry.path()))
        })
        .collect();
    files.sort();
    files.into_iter().map(|(_, file)| file).collect()
}

pub(crate) fn list() -> Vec<Camera> {
    let mut cameras = vec![];
    for file in files() {
        let camera = match Node::open(&file) {
            Ok(node) => {
                let mut modes: Vec<_> = node.modes().iter().map(|native| native.mode).collect();
                if modes.is_empty() {
                    // It gives no pictures, or none anybody can look at.
                    continue;
                }
                modes.sort_by(|a, b| {
                    let key = |mode: &crate::Mode| (mode.wide * mode.high, mode.pace);
                    key(b)
                        .partial_cmp(&key(a))
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(a.packed.cmp(&b.packed))
                });
                modes.dedup();
                Camera {
                    id: node::id(&file, Some(&node)),
                    name: node.name(),
                    facing: node.facing(),
                    modes,
                }
            }
            Err(Refused::Denied) => {
                // Said all the same, so that whoever opens it learns why not.
                let Some(name) = node::unread(&file) else {
                    continue;
                };
                Camera {
                    id: node::id(&file, None),
                    name,
                    facing: Facing::Unknown,
                    modes: vec![],
                }
            }
            Err(_) => continue,
        };
        cameras.push(camera);
    }
    cameras
}

pub(crate) fn permission() -> Permission {
    let files = files();
    let denied = |file: &PathBuf| matches!(Node::open(file), Err(Refused::Denied));
    if !files.is_empty() && files.iter().all(denied) {
        Permission::Denied
    } else {
        Permission::Given
    }
}

/// What an error of the kernel means while a camera is opened.
fn refused(what: &'static str, error: &io::Error) -> Refused {
    match error.raw_os_error() {
        Some(libc::EBUSY) => Refused::Busy,
        Some(libc::EACCES | libc::EPERM) => Refused::Denied,
        Some(libc::ENODEV | libc::ENXIO | libc::ENOENT) => Refused::Lost,
        code => Refused::failed(what, code.unwrap_or(0)),
    }
}
