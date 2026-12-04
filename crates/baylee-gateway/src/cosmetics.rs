//! Deck cosmetics: the sleeve a deck's cards show face-down, and the playmat
//! its seat plays on.
//!
//! Two rules shape the whole module.
//!
//! **Cosmetics never travel through the engine.** `GameStatic` is rules data
//! and a view is what a seat is entitled to know about the game; a sleeve is
//! neither. The gateway already builds every table's `GamePreset` and so knows
//! which deck sits in which chair, which makes `GET /games/{id}/cosmetics` the
//! natural home: one fetch at join, no `VIEW_VERSION` bump, and an engine that
//! stays as ignorant of decoration as it is of card text.
//!
//! **What is stored is normalised, not what was uploaded.** Every upload is
//! decoded, resized to the one size that kind is drawn at and re-encoded, so a
//! 40-megapixel photograph and a 12-pixel thumbnail become the same object and
//! a client cannot be handed anything but a valid image of a known size. The
//! decode is also the validation: a file that does not decode is not an image
//! whatever its bytes claim, and `image` is already in the tree, so this costs
//! no new dependency to audit.
//!
//! Cropping happens in the client, which has the picture on screen and the
//! player's hands on it. What arrives here is the rectangle they chose.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

use crate::{Shared, err};

/// How the browser is told to cache one of these.
///
/// Immutable, like the card art, and for the same reason: the name *is* the
/// content hash, so a changed sleeve is a different URL and can never be a
/// stale one.
const MAX_AGE: &str = "public, max-age=31536000, immutable";

/// Largest upload accepted, before decoding.
///
/// Generous enough for a photograph off a phone and far below anything that
/// would strain the decoder. A body over this is refused without being read
/// into an image at all.
pub const MAX_UPLOAD_BYTES: usize = 8 * 1024 * 1024;

/// The most pixels a picture may say it has, read from its header before
/// anything is decoded.
///
/// [`MAX_UPLOAD_BYTES`] says nothing about this: a flat PNG of a few hundred
/// kilobytes can claim gigabytes once decoded, and this process is the one
/// everybody plays on. Sixty-four megapixels is every phone's ordinary
/// photograph, and at three bytes each it is what bounds a decode.
const MAX_PIXELS: u64 = 64_000_000;

/// The longest side a picture may have, for the decoder's own limits.
const MAX_SIDE: u32 = 16_384;

/// What one decode may allocate, for the decoders that count: the
/// [`MAX_PIXELS`] picture at four bytes a pixel, with room to spare.
const MAX_DECODE_BYTES: u64 = 320 * 1024 * 1024;

/// How many pictures are decoded at once, whoever sent them: decoding is
/// the heavy half of an upload, in memory and in time.
const DECODING_AT_ONCE: usize = 2;

/// How many pictures one account may upload per [`UPLOAD_WINDOW`].
///
/// Cropping a sleeve is one upload per try, so this is a lot of tries; every
/// one of them is a decode, and a kept file if its bytes are new.
const UPLOADS_PER_WINDOW: usize = 60;

/// The window [`UPLOADS_PER_WINDOW`] is counted over.
const UPLOAD_WINDOW: std::time::Duration = std::time::Duration::from_hours(1);

/// What a cosmetic is for, which is the same thing as what size it is stored
/// at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The back of a card in this deck. Card-shaped, and stored at the size
    /// the client's `ArtSize::Normal` art uses so the two are interchangeable
    /// in one material.
    Sleeve,
    /// The mat this deck's seat plays on. Two to one, which is the shape of
    /// the quad the client lays under a seat: a pod is three card-heights
    /// deep and at least twelve units wide, plus a margin on every side.
    ///
    /// That quad no longer carries an *image* — it is drawn by
    /// `baylee-client-table/src/shaders/mat.wesl` from a distance field, because a
    /// stretched picture at this camera was four texels to the pixel. Nothing
    /// therefore renders an uploaded playmat yet; the gateway stores and
    /// serves it, and the client will read it as the mat's ground once the
    /// shader takes a texture. The ratio is what keeps that a drop-in.
    Playmat,
}

impl Kind {
    /// The name this kind goes by in a URL.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sleeve => "sleeve",
            Self::Playmat => "playmat",
        }
    }

    /// The kind a URL segment names.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "sleeve" => Some(Self::Sleeve),
            "playmat" => Some(Self::Playmat),
            _ => None,
        }
    }

    /// The one size this kind is stored at.
    #[must_use]
    pub const fn size(self) -> (u32, u32) {
        match self {
            // 63:88, and the same pixels as a `normal` card face.
            Self::Sleeve => (488, 680),
            // Twice the generated mat's resolution, because this one is a
            // photograph rather than arithmetic and will be looked at closely.
            Self::Playmat => (1024, 512),
        }
    }
}

/// Where uploaded cosmetics live, and the ids of the ones that are there.
pub struct Store {
    /// The directory, or `None` when uploads are switched off.
    dir: Option<PathBuf>,
    /// Held by an upload from recording its owner to writing its file, by
    /// an account's deletion from its delete to removing the pictures
    /// nobody claims any more (#292), and by the sweep as the gateway starts
    /// (#301).
    ///
    /// A picture is one file however many players upload it, so a deletion
    /// that found no owner left and an upload of the same bytes must not
    /// interleave: the upload would see the file there, skip writing it, add
    /// its owner, and then lose the file to the deletion.
    ///
    /// The lock is this process's, so one image directory serves one
    /// gateway.
    files: tokio::sync::Mutex<()>,
    /// Whose turn it is to decode ([`DECODING_AT_ONCE`]).
    decoding: tokio::sync::Semaphore,
    /// Each account's uploads ([`UPLOADS_PER_WINDOW`]).
    uploads: crate::auth::RateLimiter,
}

impl Store {
    /// Reads `BAYLEE_DECK_IMAGE_PATH`.
    ///
    /// `off` or an empty value disables uploads entirely, which is what the
    /// end-to-end tests set: a suite that writes image files into its working
    /// directory is a suite that leaves a mess and can fail on a full disk.
    /// Every other value is a directory, created on first use.
    #[must_use]
    pub fn from_env() -> Self {
        let raw = std::env::var("BAYLEE_DECK_IMAGE_PATH").unwrap_or_else(|_| "deck-images".into());
        let dir = (!raw.is_empty() && raw != "off").then(|| PathBuf::from(raw));
        Self::at(dir)
    }

    /// A store in `dir`, or none when that is `None`.
    #[must_use]
    pub fn at(dir: Option<PathBuf>) -> Self {
        Self {
            dir,
            files: tokio::sync::Mutex::new(()),
            decoding: tokio::sync::Semaphore::new(DECODING_AT_ONCE),
            uploads: crate::auth::RateLimiter::new(UPLOAD_WINDOW, UPLOADS_PER_WINDOW),
        }
    }

    /// Holds the store's files still (why: the `files` field). An upload
    /// holds it from recording its owner until its file is written, and a
    /// deletion from deleting the account until the files nobody claims are
    /// gone.
    pub async fn hold(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.files.lock().await
    }

    /// Whether uploads are accepted at all.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.dir.is_some()
    }

    /// The path one id is stored at, or `None` when uploads are off.
    fn path(&self, id: &str) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(format!("{id}.jpg")))
    }

    /// Normalises `bytes` as `kind`, ready to be kept, without writing
    /// anything.
    ///
    /// The id is the hash of the *stored* bytes rather than of the upload, so
    /// two players who crop the same picture the same way share one file — and
    /// re-uploading an unchanged image writes nothing new.
    ///
    /// Apart from [`Self::keep`] so that the slow half runs before the
    /// store's lock is taken and the owner is recorded before the file is
    /// written: a picture that is on disk always has an owner (#292).
    ///
    /// # Errors
    /// [`Rejected`] when uploads are off, the body is too large or it does
    /// not decode.
    pub fn prepare(&self, kind: Kind, bytes: &[u8]) -> Result<Prepared, Rejected> {
        if self.dir.is_none() {
            return Err(Rejected::Disabled);
        }
        if bytes.len() > MAX_UPLOAD_BYTES {
            return Err(Rejected::TooLarge);
        }
        let encoded = normalise(kind, bytes)?;
        Ok(Prepared {
            id: hex(&Sha256::digest(&encoded)),
            encoded,
        })
    }

    /// Writes a prepared picture, unless its file is there already.
    ///
    /// # Errors
    /// [`Rejected`] when uploads are off or the directory cannot be written.
    pub fn keep(&self, prepared: &Prepared) -> Result<(), Rejected> {
        let dir = self.dir.as_ref().ok_or(Rejected::Disabled)?;
        std::fs::create_dir_all(dir).map_err(|_| Rejected::Storage)?;
        let path = dir.join(format!("{}.jpg", prepared.id));
        if !path.exists() {
            std::fs::write(&path, &prepared.encoded).map_err(|_| Rejected::Storage)?;
        }
        Ok(())
    }

    /// Normalises and writes in one call, answering the id.
    #[cfg(test)]
    pub fn put(&self, kind: Kind, bytes: &[u8]) -> Result<String, Rejected> {
        let prepared = self.prepare(kind, bytes)?;
        self.keep(&prepared)?;
        Ok(prepared.id)
    }

    /// Removes one stored picture (#292). One that is not there, or an id
    /// that names no picture, is nothing to remove.
    ///
    /// # Errors
    /// When the file is there and cannot be removed.
    pub fn remove(&self, id: &str) -> std::io::Result<()> {
        if !well_formed(id) {
            return Ok(());
        }
        let Some(path) = self.path(id) else {
            return Ok(());
        };
        match std::fs::remove_file(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            done => done,
        }
    }

    /// Removes every stored picture that is not in `claimed` (#301),
    /// answering how many went and how many would not.
    ///
    /// Only files this store could have written are looked at, `{id}.jpg`
    /// with a [`well_formed`] id; anything else in the directory is not
    /// ours to judge. No directory, or none yet, is nothing to sweep. The
    /// caller holds [`Self::hold`] from reading what is claimed until this
    /// answers.
    ///
    /// # Errors
    /// When the directory is there and cannot be read.
    pub fn sweep(&self, claimed: &BTreeSet<String>) -> std::io::Result<Swept> {
        let mut swept = Swept::default();
        let Some(dir) = &self.dir else {
            return Ok(swept);
        };
        let entries = match std::fs::read_dir(dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(swept),
            listed => listed?,
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|n| n.strip_suffix(".jpg")) else {
                continue;
            };
            if !well_formed(id) || claimed.contains(id) {
                continue;
            }
            match std::fs::remove_file(entry.path()) {
                Ok(()) => swept.removed += 1,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => swept.failed += 1,
            }
        }
        Ok(swept)
    }

    /// Reads one back, or `None` when it is not there.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<Vec<u8>> {
        if !well_formed(id) {
            return None;
        }
        std::fs::read(self.path(id)?).ok()
    }
}

/// What [`Store::sweep`] did.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Swept {
    /// Files removed.
    pub removed: usize,
    /// Files that were to go and would not.
    pub failed: usize,
}

/// A picture normalised for storing: [`Store::prepare`], then [`Store::keep`].
pub struct Prepared {
    /// Its id, the hash of `encoded`.
    pub id: String,
    /// The JPEG to store.
    encoded: Vec<u8>,
}

/// Why an upload was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rejected {
    /// The gateway is running without an image directory.
    Disabled,
    /// Over [`MAX_UPLOAD_BYTES`].
    TooLarge,
    /// The bytes are not an image this build can read.
    NotAnImage,
    /// The picture says it is bigger than [`MAX_PIXELS`] or [`MAX_SIDE`], or
    /// would take more than [`MAX_DECODE_BYTES`] to decode.
    TooManyPixels,
    /// The directory could not be written.
    Storage,
}

impl Rejected {
    /// The status and message this becomes on the wire.
    #[must_use]
    pub const fn parts(self) -> (StatusCode, &'static str) {
        match self {
            Self::Disabled => (StatusCode::SERVICE_UNAVAILABLE, "image uploads are off"),
            Self::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "image too large"),
            Self::TooManyPixels => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "the picture has too many pixels",
            ),
            // Named formats, because the common failure is a picture that is
            // perfectly good and simply not one of them — a phone photograph
            // is often HEIC and a browser export often WebP. "Not an image"
            // would send that player looking for a corrupt file.
            Self::NotAnImage => (
                StatusCode::BAD_REQUEST,
                "the picture must be a PNG or a JPEG",
            ),
            Self::Storage => (StatusCode::INTERNAL_SERVER_ERROR, "could not store image"),
        }
    }
}

/// Decodes, cuts to `kind`'s shape, scales to its one size, and re-encodes as
/// JPEG.
///
/// A picture of the wrong shape has to lose something, and of the three ways
/// to make it fit, two lose more than they need to. Letterboxing puts grey
/// bars on a card back, which every card at the table then wears; stretching
/// keeps every pixel and ruins all of them. A centred crop loses the edges of
/// one photograph and leaves everything inside them exactly as it was.
///
/// JPEG on the way out whatever came in, because the store is addressed by the
/// hash of what it holds: one encoding is what makes the same picture uploaded
/// twice the same file.
fn normalise(kind: Kind, bytes: &[u8]) -> Result<Vec<u8>, Rejected> {
    let decoded = decode(bytes)?;
    let (w, h) = kind.size();
    // Crop to the target's shape *before* scaling to its size. `resize_exact`
    // on its own stretches, and a sleeve is the one place that is impossible
    // to miss: every card at the table wears it, so a portrait photograph
    // squeezed into 488×680 is wrong forty times over on one screen.
    //
    // The client's own tool sends an image already cut to shape, so this
    // agrees with it rather than overriding it — a crop of the right shape is
    // its own centred crop, and the arithmetic below is a no-op. It is here
    // for everything that did not come through that tool.
    let (sw, sh) = (decoded.width(), decoded.height());
    let (cw, ch) = centred_crop(sw, sh, w, h);
    let decoded = decoded.crop_imm((sw - cw) / 2, (sh - ch) / 2, cw, ch);
    let resized = decoded.resize_exact(w, h, image::imageops::FilterType::Lanczos3);
    let mut out = Vec::new();
    resized
        .to_rgb8()
        .write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(
            &mut out, 88,
        ))
        // Not `NotAnImage`: the picture decoded a moment ago, so a failure
        // here is ours and telling the player their file is bad would send
        // them off to convert a picture that was fine.
        .map_err(|_| Rejected::Storage)?;
    Ok(out)
}

/// `bytes` as a picture, once its header says it is one this process can
/// afford to decode.
///
/// The header is read on its own first because the decoders' limits are not
/// all strict (`max_alloc` is a hint some ignore), and the size a header
/// claims is the one thing that is known before anything is allocated.
fn decode(bytes: &[u8]) -> Result<image::DynamicImage, Rejected> {
    // By name, and not whatever the build can read: a workspace build unifies
    // `image`'s features, so more decoders may be linked than this route takes.
    let reader = || {
        image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .ok()
            .filter(|reader| {
                matches!(
                    reader.format(),
                    Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)
                )
            })
            .ok_or(Rejected::NotAnImage)
    };
    let refused = |e: image::ImageError| match e {
        image::ImageError::Limits(_) => Rejected::TooManyPixels,
        _ => Rejected::NotAnImage,
    };
    let (width, height) = reader()?.into_dimensions().map_err(refused)?;
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(Rejected::TooManyPixels);
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    let mut reader = reader()?;
    reader.limits(limits);
    reader.decode().map_err(refused)
}

/// The largest rectangle of the target's shape that fits inside a source of
/// `sw × sh`, which is then taken from its middle.
///
/// The comparison is the cross-multiplication in `u64` rather than a ratio in
/// `f32`, for the ordinary reason: two 20 000-pixel sides multiply past `u32`
/// long before an 8 MB upload runs out of room, and a float ratio would
/// decide a square image's shape by rounding.
fn centred_crop(sw: u32, sh: u32, tw: u32, th: u32) -> (u32, u32) {
    if sw == 0 || sh == 0 || tw == 0 || th == 0 {
        return (sw, sh);
    }
    if u64::from(sw) * u64::from(th) > u64::from(sh) * u64::from(tw) {
        // Wider than the target: keep every row, trim the sides.
        let width = u64::from(sh) * u64::from(tw) / u64::from(th);
        (u32::try_from(width).unwrap_or(sw).clamp(1, sw), sh)
    } else {
        let height = u64::from(sw) * u64::from(th) / u64::from(tw);
        (sw, u32::try_from(height).unwrap_or(sh).clamp(1, sh))
    }
}

/// Whether `id` is one this module could have written.
///
/// Sixty-four lowercase hex characters and nothing else — which is what makes
/// [`Store::path`] safe: no separator, no `.`, so no id can name a file
/// outside the directory however it was typed into a URL.
#[must_use]
pub fn well_formed(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Lowercase hex of a digest.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// The sleeve and playmat one seat is playing with.
/// @openapi
#[derive(Clone, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct SeatCosmetics {
    /// @description The image id of the seat's sleeve (`GET /images/{id}`),
    /// absent for the generated card back.
    /// @internal
    /// Image id of the deck's sleeve, if it set one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sleeve: Option<String>,
    /// @description The image id of the seat's playmat, absent for none.
    /// @internal
    /// Image id of the deck's playmat, if it set one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playmat: Option<String>,
    /// @description Metadata for a released event sleeve equipped at this table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_sleeve: Option<central_api::advent::AssetMeta>,
    /// @description Metadata for a released event playmat equipped at this table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_playmat: Option<central_api::advent::AssetMeta>,
}

impl SeatCosmetics {
    /// Whether this seat set anything at all.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.sleeve.is_none()
            && self.playmat.is_none()
            && self.event_sleeve.is_none()
            && self.event_playmat.is_none()
    }
}

/// What every seat at one table is playing with, by seat number.
///
/// Keyed the way `lobby::Seat` numbers itself, so the map is built by moving
/// seats into it rather than by converting each one — a narrower key would
/// make every caller prove a bound the lobby has already enforced.
pub type TableCosmetics = HashMap<usize, SeatCosmetics>;

// ------------------------------------------------------------------- routes

/// `POST /images?kind=sleeve|playmat` — one raw image body, normalised and
/// stored.
///
/// Raw rather than multipart: there is exactly one field, and a form encoding
/// would be a parser and a dependency for no gain. The account is required so
/// that filling the disk takes an account first, and a registered one (#269):
/// a guest is an account anybody gets by asking, and a picture from nobody
/// in particular is one this gateway would be the only one answerable for.
///
/// @route POST /images
/// @scope public
/// @summary Upload a sleeve or playmat
/// @description Stores one picture, sent as the raw body, for the decks of
/// the account that uploaded it. It is centre-cropped to its kind's shape
/// and stored as a JPEG at one size (a sleeve 488×680, a playmat 1024×512);
/// the answer's `id`, a hash of what is stored, is what a deck's `sleeve`
/// or `playmat` names. A registered account only, never a guest.
/// @tag Decks
/// @operation-id `upload_image`
/// @security bearer
/// @insert `SessionRefusals`
/// @no-infer
/// @query-param kind: String required enum=[sleeve, playmat] "What the picture is for"
/// @body { type: string, format: binary } image/png image/jpeg
/// @return 200: `$ImageUploaded`
/// @return 400: `$ErrorBody` "The body is not a PNG or a JPEG"
/// @return 403: `$ErrorBody` "A guest (`guests cannot upload images`), a banned account (`ban`), or one that must accept the terms in force first (`terms_required`)"
/// @return 404: `$ErrorBody` "No `kind`, or one that is neither `sleeve` nor `playmat`"
/// @return 413: String text/plain "A body over 8 mebibytes (axum's rejection), or as an `$ErrorBody` a picture of over 64 megapixels or 16384 pixels a side"
/// @return 429: `$ErrorBody` "More than 60 uploads by this account in an hour"
/// @return 500: `$ErrorBody` "The picture could not be stored"
/// @return 503: `$ErrorBody` "Uploads are off on this gateway (`BAYLEE_DECK_IMAGE_PATH=off`), or its account store is unavailable"
pub async fn upload(
    State(state): State<Shared>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    let owner = match crate::authed_session(&state, &headers).await {
        Err(e) => return e.into_response(),
        Ok(session) if session.guest => {
            return err(StatusCode::FORBIDDEN, "guests cannot upload images").into_response();
        }
        Ok(session) => session.account_id,
    };
    // A missing `kind` and an unknown one are the same answer on purpose:
    // both mean the caller named a kind of picture this gateway does not
    // draw, and neither is worth a second error code.
    let Some(kind) = params.get("kind").and_then(|k| Kind::parse(k)) else {
        return err(StatusCode::NOT_FOUND, "no such image kind").into_response();
    };
    if !state.deck_images.uploads.allow(&owner) {
        return err(StatusCode::TOO_MANY_REQUESTS, "too many uploads").into_response();
    }
    let Ok(turn) = state.deck_images.decoding.acquire().await else {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "upload failed").into_response();
    };
    let store = Arc::clone(&state.deck_images);
    let bytes = body.to_vec();
    // Decoding and rescaling a photograph is not something to do on the async
    // runtime's thread: one upload would stall every socket the gateway is
    // holding, and it holds all of them.
    let prepared = match tokio::task::spawn_blocking(move || store.prepare(kind, &bytes)).await {
        Ok(Ok(prepared)) => prepared,
        Ok(Err(rejected)) => return refused(rejected),
        Err(_) => return err(StatusCode::INTERNAL_SERVER_ERROR, "upload failed").into_response(),
    };
    drop(turn);
    let id = prepared.id.clone();
    // The owner first and then the file, both under the store's lock, which
    // an account's deletion holds from its delete until the files nobody
    // claims are gone (#292). So a file on disk always has an owner: an
    // upload racing its own account's deletion fails on the missing
    // account before it writes, and one of the same picture as a deleted
    // account's waits, then writes the file anew.
    let _files = state.deck_images.hold().await;
    if let Err(e) = crate::store::own_upload(&state.db, &id, &owner, kind.as_str()).await {
        return crate::db_down(&e).into_response();
    }
    let store = Arc::clone(&state.deck_images);
    match tokio::task::spawn_blocking(move || store.keep(&prepared)).await {
        // The kind comes back with the id because the client uploads both
        // through one path and files the answer under what it asked for; a
        // reply that only said `id` would make the caller remember which
        // request this was.
        Ok(Ok(())) => axum::Json(ImageUploaded {
            id,
            kind: kind.as_str(),
        })
        .into_response(),
        Ok(Err(rejected)) => refused(rejected),
        Err(_) => err(StatusCode::INTERNAL_SERVER_ERROR, "upload failed").into_response(),
    }
}

/// `POST /images`.
/// @openapi
#[derive(serde::Serialize)]
pub struct ImageUploaded {
    /// @description The picture's id: 64 lower-case hex digits, the same for
    /// the same picture however often it is uploaded.
    /// @openapi pattern: ^[0-9a-f]{64}$
    id: String,
    /// @description The kind it was stored as, as asked.
    /// @openapi enum: [sleeve, playmat]
    kind: &'static str,
}

/// A refused upload, as the wire says it.
fn refused(rejected: Rejected) -> Response {
    let (status, message) = rejected.parts();
    err(status, message).into_response()
}

/// `GET /images/{id}` — one stored cosmetic.
///
/// Unauthenticated on purpose: everyone at a table sees everyone's sleeves,
/// they are our own players' uploads rather than anybody else's data, and the
/// id is a content hash nobody can guess their way through. The card-art
/// mirror next door is the opposite case (#273): its pictures are Scryfall's,
/// and it serves only this gateway's players.
///
/// The path is the bare id, with no `.jpg` on the end — which is where this
/// differs from [`crate::art`] next door, and the difference is a decision
/// rather than an oversight. An art URL mirrors Scryfall's own path and
/// inherits the extension from it; this id is our own digest and is what a
/// deck stores in one field, so making the URL the id and nothing else means
/// a client appends the field it already has instead of building a string
/// around it. The first version did carry the suffix, and the very first
/// fetch of an uploaded sleeve answered 404: `upload` handed back an id and
/// `serve` wanted a filename. The type is named in a header, which is the
/// only place a type binds anything; the extension on disk is the store's
/// business and stays there.
///
/// @route GET /images/{id}
/// @scope public
/// @summary One stored sleeve or playmat
/// @description The stored JPEG of an uploaded sleeve or playmat. Anyone
/// may fetch one: every seat at a table is told its decks' picture ids
/// (`GET /games/{id}/cosmetics`), and an id is a content hash, so the
/// image never changes.
/// @tag Decks
/// @operation-id `get_image`
/// @security none
/// @path-param id: String pattern=^[0-9a-f]{64}$ "The picture's id, as `POST /images` answered it"
/// @return 200: { type: string, format: binary } image/jpeg
/// @return-header 200 Cache-Control: String "`public, max-age=31536000, immutable`"
/// @return 404: `$ErrorBody` "No such image"
pub async fn serve(State(state): State<Shared>, UrlPath(id): UrlPath<String>) -> Response {
    if !well_formed(&id) {
        return err(StatusCode::NOT_FOUND, "no such image").into_response();
    }
    let store = Arc::clone(&state.deck_images);
    let found = tokio::task::spawn_blocking(move || store.get(&id)).await;
    match found {
        Ok(Some(bytes)) => (
            [
                (header::CONTENT_TYPE, "image/jpeg"),
                (header::CACHE_CONTROL, MAX_AGE),
                (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            ],
            bytes,
        )
            .into_response(),
        _ => err(StatusCode::NOT_FOUND, "no such image").into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a_picture(w: u32, h: u32) -> Vec<u8> {
        let mut buf = image::RgbImage::new(w, h);
        for (x, y, pixel) in buf.enumerate_pixels_mut() {
            *pixel = image::Rgb([(x % 256) as u8, (y % 256) as u8, 128]);
        }
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(buf)
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .expect("encode a png");
        out
    }

    fn temp_store(label: &str) -> Store {
        let dir =
            std::env::temp_dir().join(format!("baylee-cosmetics-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Store::at(Some(dir))
    }

    #[test]
    fn every_upload_comes_out_at_the_one_size_its_kind_is_drawn_at() {
        for (kind, expected) in [(Kind::Sleeve, (488, 680)), (Kind::Playmat, (1024, 512))] {
            // Deliberately the wrong shape *and* the wrong scale on the way in.
            let encoded = normalise(kind, &a_picture(300, 100)).expect("a png decodes");
            let out = image::load_from_memory(&encoded).expect("and comes back out");
            assert_eq!(
                (out.width(), out.height()),
                expected,
                "{} is stored at one size whatever arrives",
                kind.as_str()
            );
        }
    }

    /// The defect this half was written with: `resize_exact` alone squeezes a
    /// picture into the target's shape. A sleeve is the one place that cannot
    /// be missed — every card at the table wears it, so one squashed portrait
    /// is wrong forty times on a single screen.
    #[test]
    fn a_picture_of_the_wrong_shape_is_cut_to_shape_and_not_squashed() {
        // Far too wide: one card's height of the middle is all that survives.
        assert_eq!(centred_crop(2000, 100, 488, 680), (71, 100));
        // Far too tall: the full width, and the middle of the column.
        assert_eq!(centred_crop(100, 2000, 488, 680), (100, 139));
        // A landscape photograph onto the playmat's 2:1.
        assert_eq!(centred_crop(800, 800, 1024, 512), (800, 400));
        // And the case that matters most, because the client's own crop tool
        // produces it: a picture already of the target's shape is its own
        // centred crop, so the tool's decision is kept rather than re-taken.
        assert_eq!(centred_crop(976, 1360, 488, 680), (976, 1360));
        assert_eq!(centred_crop(488, 680, 488, 680), (488, 680));
    }

    /// The sweep (#301) takes the stored pictures nothing claims and only
    /// those: a claimed one stays, a file the store never wrote stays, and a
    /// second sweep has nothing left to do.
    #[test]
    fn a_sweep_takes_only_the_pictures_nothing_claims_and_only_once() {
        let store = temp_store("sweep");
        let kept = store
            .put(Kind::Sleeve, &a_picture(400, 400))
            .expect("stored");
        let loose = store
            .put(Kind::Playmat, &a_picture(300, 200))
            .expect("stored");
        let dir = store.dir.clone().expect("a directory");
        let stranger = dir.join("notes.txt");
        std::fs::write(&stranger, b"not a picture").expect("written");
        let claimed = BTreeSet::from([kept.clone()]);

        let first = store.sweep(&claimed).expect("swept");
        assert_eq!(
            first,
            Swept {
                removed: 1,
                failed: 0
            }
        );
        assert!(store.get(&kept).is_some(), "a claimed picture stays");
        assert!(store.get(&loose).is_none(), "one nothing claims goes");
        assert!(stranger.exists(), "a file the store never wrote is not its");
        assert_eq!(
            store.sweep(&claimed).expect("swept"),
            Swept::default(),
            "a second sweep finds nothing to do"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_store_with_no_directory_has_nothing_to_sweep() {
        let none = BTreeSet::new();
        let unmade = temp_store("sweep-unmade");
        assert_eq!(unmade.sweep(&none).expect("swept"), Swept::default());
        let off = Store::at(None);
        assert_eq!(off.sweep(&none).expect("swept"), Swept::default());
    }

    #[test]
    fn the_id_is_the_hash_of_what_was_stored_so_the_same_picture_is_one_file() {
        let store = temp_store("dedup");
        let a = store
            .put(Kind::Sleeve, &a_picture(400, 400))
            .expect("stored");
        let b = store
            .put(Kind::Sleeve, &a_picture(400, 400))
            .expect("stored");
        assert_eq!(a, b, "the same picture twice is one id");
        assert!(well_formed(&a));
        assert!(store.get(&a).is_some(), "and it can be read back");
    }

    /// The same picture as a sleeve and as a playmat is two different files,
    /// because they are stored at two different sizes — hashing the *upload*
    /// would have collapsed them and served a card back as a mat.
    #[test]
    fn one_picture_under_two_kinds_is_two_images() {
        let store = temp_store("kinds");
        let sleeve = store
            .put(Kind::Sleeve, &a_picture(400, 400))
            .expect("stored");
        let mat = store
            .put(Kind::Playmat, &a_picture(400, 400))
            .expect("stored");
        assert_ne!(sleeve, mat);
    }

    #[test]
    fn something_that_is_not_an_image_is_refused_however_it_is_labelled() {
        let store = temp_store("garbage");
        assert_eq!(
            store.put(Kind::Sleeve, b"GIF89a this is not a picture"),
            Err(Rejected::NotAnImage)
        );
    }

    #[test]
    fn an_oversized_body_is_refused_before_it_is_decoded() {
        let store = temp_store("toobig");
        let huge = vec![0u8; MAX_UPLOAD_BYTES + 1];
        assert_eq!(store.put(Kind::Sleeve, &huge), Err(Rejected::TooLarge));
    }

    #[test]
    fn a_disabled_store_accepts_nothing_and_serves_nothing() {
        let store = Store::at(None);
        assert!(!store.enabled());
        assert_eq!(
            store.put(Kind::Sleeve, &a_picture(100, 100)),
            Err(Rejected::Disabled)
        );
        assert!(store.get(&"a".repeat(64)).is_none());
    }

    /// The id goes straight into a filename, so it has to be impossible to
    /// name anything but a file in the directory.
    #[test]
    fn an_id_cannot_climb_out_of_the_image_directory() {
        assert!(!well_formed("../../etc/passwd"));
        assert!(!well_formed(&"../".repeat(21)));
        assert!(
            !well_formed(&"A".repeat(64)),
            "uppercase is not what we write"
        );
        assert!(!well_formed(&"a".repeat(63)), "and the length is exact");
        assert!(!well_formed(&"a".repeat(65)), "at both ends");
        assert!(
            !well_formed(&format!("{}g", "a".repeat(63))),
            "a letter past f is not hex"
        );
        assert!(
            !well_formed(&format!("{}.", "a".repeat(63))),
            "and a trailing dot is what would pick the extension"
        );
        assert!(well_formed(&"0123456789abcdef".repeat(4)));
    }

    #[test]
    fn a_kind_survives_the_round_trip_through_a_url() {
        for kind in [Kind::Sleeve, Kind::Playmat] {
            assert_eq!(Kind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(Kind::parse("avatar"), None);
    }

    /// **The guard is asked before the filesystem is**, and the id that
    /// proves it has to be sixty-four characters long: an id refused for
    /// its length passes this test whatever else is wrong with it, which is
    /// what the table above cannot say.
    ///
    /// `../` and sixty-one more characters is exactly sixty-four, so the
    /// only thing refusing it is that a separator and a dot are not hex —
    /// and the file it names is written here rather than hoped for, because
    /// a traversal that found nothing would pass against a store with no
    /// guard at all.
    #[test]
    fn a_traversal_of_the_right_length_does_not_read_the_file_it_names() {
        let store = temp_store("traversal");
        let mine = store
            .put(Kind::Sleeve, &a_picture(200, 300))
            .expect("stored");
        let dir = store.dir.clone().expect("a directory");

        let climb = format!("../{}", "a".repeat(61));
        assert_eq!(climb.len(), 64, "the length is not what refuses this one");
        let named = dir.join(format!("{climb}.jpg"));
        std::fs::write(&named, b"not this gateway's to serve").expect("a file to reach");

        assert!(store.get(&mine).is_some(), "its own file reads");
        assert!(
            store.get(&climb).is_none(),
            "and the one it climbs to does not, although it is there"
        );

        let _ = std::fs::remove_file(&named);
    }
}
