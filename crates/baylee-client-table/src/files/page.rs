//! A page's half: the origin's private file system, one directory for each
//! part of a folder's path.
//!
//! A file's writer works on a copy that takes its place when it is closed, so
//! a page that is thrown away in the middle of a write leaves the file as it
//! was. `boot.js` lets one tab play, so nobody else writes here.
//!
//! That copy makes an addition cost what the whole file does. Behind the 1,500
//! steps of a very long game (172 kB) it takes 3 ms in Chrome and 4 ms in
//! Firefox, the browser's and not the frame's, and the store holds the file
//! twice for that long; behind 2 MB, 8 ms and 4 ms.

use std::path::{Component, Path, PathBuf};

use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Reflect, Uint8Array};
use web_sys::{
    DomException, File, FileSystemCreateWritableOptions, FileSystemDirectoryHandle,
    FileSystemFileHandle, FileSystemGetDirectoryOptions, FileSystemGetFileOptions,
    FileSystemWritableFileStream,
};

use super::Kept;
use crate::settings::Refused;

pub(super) fn beside_settings(name: &str) -> Option<PathBuf> {
    crate::settings::store_is_open().then(|| PathBuf::from(name))
}

/// The browser's reason, as the player is told it.
#[allow(clippy::needless_pass_by_value)] // `map_err` hands it over
fn why(error: JsValue) -> Refused {
    let name = error
        .dyn_ref::<DomException>()
        .map(DomException::name)
        .unwrap_or_default();
    if name == "QuotaExceededError" {
        Refused::Full
    } else {
        Refused::Shut
    }
}

/// The directory of `path`, made where it is missing if `make` says so.
async fn open(path: &Path, make: bool) -> Result<FileSystemDirectoryHandle, JsValue> {
    let storage = web_sys::window()
        .ok_or(JsValue::NULL)?
        .navigator()
        .storage();
    // A page without a secure origin has no such thing, and a browser of
    // before 2023 one without folders.
    if storage.is_undefined() || !Reflect::has(&storage, &"getDirectory".into())? {
        return Err(JsValue::NULL);
    }
    let mut folder: FileSystemDirectoryHandle =
        JsFuture::from(storage.get_directory()).await?.dyn_into()?;
    let options = FileSystemGetDirectoryOptions::new();
    options.set_create(make);
    for part in path.components() {
        let Component::Normal(part) = part else {
            return Err(JsValue::NULL);
        };
        let part = part.to_str().ok_or(JsValue::NULL)?;
        folder = JsFuture::from(folder.get_directory_handle_with_options(part, &options))
            .await?
            .dyn_into()?;
    }
    Ok(folder)
}

async fn file(
    folder: &FileSystemDirectoryHandle,
    name: &str,
    make: bool,
) -> Result<FileSystemFileHandle, JsValue> {
    let options = FileSystemGetFileOptions::new();
    options.set_create(make);
    JsFuture::from(folder.get_file_handle_with_options(name, &options))
        .await?
        .dyn_into()
}

/// What lies in `file` now.
async fn content(file: &FileSystemFileHandle) -> Result<File, JsValue> {
    JsFuture::from(file.get_file()).await?.dyn_into()
}

/// A number of the browser's as a whole one.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // bytes and milliseconds
const fn whole(number: f64) -> u64 {
    number as u64
}

pub(super) async fn list(folder: &Path) -> Vec<Kept> {
    listed(folder).await.unwrap_or_default()
}

async fn listed(folder: &Path) -> Result<Vec<Kept>, JsValue> {
    let entries = open(folder, false).await?.values();
    let mut kept = Vec::new();
    loop {
        let entry = JsFuture::from(entries.next()?).await?;
        if Reflect::get(&entry, &"done".into())?.is_truthy() {
            return Ok(kept);
        }
        let entry = Reflect::get(&entry, &"value".into())?;
        // A folder among them, or a file that went meanwhile.
        let Ok(handle) = entry.dyn_into::<FileSystemFileHandle>() else {
            continue;
        };
        let Ok(file) = content(&handle).await else {
            continue;
        };
        kept.push(Kept {
            name: file.name(),
            bytes: whole(file.size()),
            since_ms: whole(file.last_modified()),
        });
    }
}

pub(super) async fn read(folder: &Path, name: &str, most: usize) -> Option<Vec<u8>> {
    let folder = open(folder, false).await.ok()?;
    let file = content(&file(&folder, name, false).await.ok()?)
        .await
        .ok()?;
    if whole(file.size()) > most as u64 {
        return None;
    }
    let bytes = JsFuture::from(file.array_buffer()).await.ok()?;
    Some(Uint8Array::new(&bytes).to_vec())
}

pub(super) async fn write(folder: &Path, name: &str, bytes: &[u8]) -> Result<(), Refused> {
    put(folder, name, bytes, false).await.map_err(why)
}

pub(super) async fn append(folder: &Path, name: &str, bytes: &[u8]) -> Result<(), Refused> {
    put(folder, name, bytes, true).await.map_err(why)
}

async fn put(folder: &Path, name: &str, bytes: &[u8], behind: bool) -> Result<(), JsValue> {
    let folder = open(folder, true).await?;
    let file = file(&folder, name, true).await?;
    let options = FileSystemCreateWritableOptions::new();
    options.set_keep_existing_data(behind);
    let from = if behind {
        content(&file).await?.size()
    } else {
        0.0
    };
    let output: FileSystemWritableFileStream =
        JsFuture::from(file.create_writable_with_options(&options))
            .await?
            .dyn_into()?;
    // The browser reads the bytes later than this call, when the client's
    // memory may have grown and moved: it is handed a copy.
    let bytes = Uint8Array::from(bytes);
    let written = async {
        JsFuture::from(output.seek_with_f64(from)?).await?;
        JsFuture::from(output.write_with_js_u8_array(&bytes)?).await
    }
    .await;
    if let Err(error) = written {
        // Given up: what the file held stands.
        let _ = JsFuture::from(output.abort()).await;
        return Err(error);
    }
    JsFuture::from(output.close()).await.map(drop)
}

pub(super) async fn remove(folder: &Path, name: &str) {
    if let Ok(folder) = open(folder, false).await {
        let _ = JsFuture::from(folder.remove_entry(name)).await;
    }
}

pub(super) async fn hand_over(folder: &Path, name: &str, to: &Path) -> Result<(), Refused> {
    // No browser moves a file into another folder in a way all of them know.
    let bytes = read(folder, name, usize::MAX).await.ok_or(Refused::Shut)?;
    write(to, name, &bytes).await?;
    remove(folder, name).await;
    Ok(())
}
