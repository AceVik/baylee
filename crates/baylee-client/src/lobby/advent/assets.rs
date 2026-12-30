//! Bounded, privately scoped render textures. Each cold request obtains
//! fresh authorization before two scopes can share their displayed pixels.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) mod motion;
#[cfg(test)]
mod tests;
use super::{
    AccountHandle, AssetMeta, AssetScope, Book, COLLECTION_PAGE_SIZE, DecodeCasual, Error,
    ForgetMatch, Item, LoadReward, LoadScoped, Screen,
};
use bevy::{prelude::*, render::render_resource::TextureUsages};
use std::{
    collections::VecDeque,
    io::Cursor,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

struct Task {
    scope: AssetScope,
    meta: AssetMeta,
    bytes: Option<(AssetMeta, Vec<u8>)>,
}
struct Pending {
    scope: AssetScope,
    meta: AssetMeta,
    cancelled: Arc<AtomicBool>,
    rx: Mutex<mpsc::Receiver<Result<Decoded, Error>>>,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}
struct Ready {
    scope: AssetScope,
    // The equipment selector stays stable across devices. Only share pixels
    // if the separately verified downloaded file has the same digest too.
    meta: AssetMeta,
    rendition: AssetMeta,
    image: Handle<Image>,
}
struct Decoded {
    rendition: AssetMeta,
    poster: Image,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    carrier: Option<Arc<[u8]>>,
}

impl Decoded {
    fn read(bytes: &[u8], meta: AssetMeta) -> Result<Self, Error> {
        Ok(Self {
            rendition: meta,
            poster: decode(bytes, meta)?,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            carrier: motion::carrier(bytes, meta),
        })
    }
}
#[derive(Default)]
pub(super) struct Library {
    queue: VecDeque<Task>,
    pending: Option<Pending>,
    ready: VecDeque<Ready>,
    errors: VecDeque<(AssetScope, Error)>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    clips: motion::Clips,
}

impl Library {
    pub(super) fn error(&self, scope: AssetScope) -> Option<Error> {
        self.errors
            .iter()
            .find_map(|(s, e)| (*s == scope).then_some(*e))
    }
    fn failed(&mut self, scope: AssetScope, error: Error) {
        self.errors.retain(|(s, _)| *s != scope);
        if self.errors.len() == 20 {
            self.errors.pop_front();
        }
        self.errors.push_back((scope, error));
    }
    #[cfg(any(test, feature = "dev-control"))]
    pub(super) fn insert_ready_for_test(
        &mut self,
        scope: AssetScope,
        meta: AssetMeta,
        image: Handle<Image>,
    ) {
        self.ready.push_back(Ready {
            scope,
            meta,
            rendition: meta,
            image,
        });
    }
    #[cfg(all(
        feature = "dev-control",
        not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
    ))]
    pub(super) fn insert_from_webp(
        &mut self,
        scope: AssetScope,
        meta: AssetMeta,
        image: Handle<Image>,
        bytes: &[u8],
    ) {
        let image = self.shared(&meta).unwrap_or(image);
        if let Some(carrier) = motion::carrier(bytes, meta) {
            self.clips.add(
                image.id(),
                meta,
                carrier,
                matches!(scope, AssetScope::Owned { .. }),
            );
        }
        self.ready.push_back(Ready {
            scope,
            meta,
            rendition: meta,
            image,
        });
    }

    // Called after the new scope's complete authorization and verification.
    // Finish, framing and seat are material properties, independent of pixels.
    fn shared(&self, meta: &AssetMeta) -> Option<Handle<Image>> {
        self.ready
            .iter()
            .find(|r| {
                !matches!(r.scope, AssetScope::Calendar { .. })
                    && r.rendition.digest == meta.digest
                    && r.rendition.width == meta.width
                    && r.rendition.height == meta.height
                    && r.rendition.size == meta.size
            })
            .map(|r| r.image.clone())
    }

    fn publish(
        &mut self,
        images: &mut Assets<Image>,
        scope: AssetScope,
        meta: AssetMeta,
        decoded: Decoded,
    ) {
        let calendar = matches!(scope, AssetScope::Calendar { .. });
        let rendition = decoded.rendition;
        let image = if calendar {
            images.add(decoded.poster)
        } else {
            let shared = self.shared(&rendition);
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            let shared = shared.or_else(|| self.clips.pinned(images, &rendition));
            shared.unwrap_or_else(|| images.add(decoded.poster))
        };
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(carrier) = decoded.carrier {
            self.clips.add(
                image.id(),
                rendition,
                carrier,
                matches!(scope, AssetScope::Owned { .. }),
            );
        }
        self.ready.retain(|r| r.scope != scope);
        self.ready.push_back(Ready {
            scope,
            meta,
            rendition,
            image,
        });
    }
    /// Every picture fetched, with what it is the picture of.
    pub(super) fn ready(&self) -> impl Iterator<Item = (&AssetScope, &AssetMeta, &Handle<Image>)> {
        self.ready.iter().map(|r| (&r.scope, &r.meta, &r.image))
    }
    pub(super) fn image(&self, scope: &AssetScope, meta: &AssetMeta) -> Option<&Handle<Image>> {
        self.ready
            .iter()
            .find(|r| &r.scope == scope && &r.meta == meta)
            .map(|r| &r.image)
    }
    pub(super) fn want(&mut self, scope: AssetScope, meta: AssetMeta) {
        self.queue(scope, meta, None);
    }

    /// The six collection tiles rebuild together as images arrive. Keep
    /// this page warm and one slot free for a newly earned reward. A failed
    /// tile waits for an explicit item open instead of retrying every frame.
    fn collection(&mut self, page: &[Item]) {
        for item in page {
            let scope = AssetScope::Owned { item: item.id };
            if self.error(scope).is_none() {
                self.want(scope, item.asset);
            }
        }
        let capacity = 4.max(page.len() + 1);
        let mut count = self
            .ready
            .iter()
            .filter(|r| matches!(r.scope, AssetScope::Owned { .. }))
            .count();
        if count <= capacity {
            return;
        }
        self.ready.retain(|ready| {
            let AssetScope::Owned { item } = ready.scope else {
                return true;
            };
            if count <= capacity || page.iter().any(|entry| entry.id == item) {
                return true;
            }
            count -= 1;
            false
        });
    }

    fn queue(&mut self, scope: AssetScope, meta: AssetMeta, bytes: Option<(AssetMeta, Vec<u8>)>) {
        if self.image(&scope, &meta).is_some()
            || self
                .pending
                .as_ref()
                .is_some_and(|p| p.scope == scope && p.meta == meta)
            || self
                .queue
                .iter()
                .any(|p| p.scope == scope && p.meta == meta)
            // A replacement consumes the previous entry's slot. Refusing
            // it would load obsolete art and lose the replacement bytes.
            || (self.queue.len() >= 20 && !self.queue.iter().any(|q| q.scope == scope))
        {
            return;
        }
        self.errors.retain(|(s, _)| *s != scope);
        if self.pending.as_ref().is_some_and(|p| p.scope == scope) {
            self.pending = None;
        }
        self.queue.retain(|p| p.scope != scope);
        self.ready.retain(|r| r.scope != scope);
        self.queue.push_back(Task { scope, meta, bytes });
    }
    fn retain(&mut self, keep: impl Fn(&AssetScope) -> bool) {
        self.errors.retain(|(s, _)| keep(s));
        self.ready.retain(|r| keep(&r.scope));
        self.queue.retain(|q| keep(&q.scope));
        if self.pending.as_ref().is_some_and(|p| !keep(&p.scope)) {
            self.pending = None;
        }
    }
    fn start(&mut self, account: Option<&AccountHandle>) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let Some(task) = self.queue.pop_front() else {
            return false;
        };
        let (tx, rx) = mpsc::sync_channel(1);
        let scope = task.scope;
        let meta = task.meta;
        let account = account.cloned();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&cancelled);
        if !crate::beside::run("advent-image", async move || {
            let bytes = match (task.bytes, account) {
                (Some(bytes), _) => Ok(bytes),
                (None, Some(account)) => {
                    crate::lobby::advent_table::load_asset(&account, scope, &meta, &stop).await
                }
                (None, None) => Err(Error::Unavailable),
            };
            if !stop.load(Ordering::Acquire) {
                let _ = tx.send(bytes.and_then(|(actual, bytes)| Decoded::read(&bytes, actual)));
            }
        }) {
            self.failed(scope, Error::Unavailable);
            return true;
        }
        self.pending = Some(Pending {
            scope,
            meta,
            cancelled,
            rx: Mutex::new(rx),
        });
        false
    }
}

pub(super) fn decode(bytes: &[u8], meta: AssetMeta) -> Result<Image, Error> {
    baylee_account::check_advent_image(&meta, bytes)?;
    let expected = (u32::from(meta.width), u32::from(meta.height));
    let mut source = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::WebP);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(expected.0);
    limits.max_image_height = Some(expected.1);
    limits.max_alloc = Some(128 * 1024 * 1024);
    source.limits(limits);
    let image = source.decode().map_err(|_| Error::Rejected)?;
    let mut image = Image::from_dynamic(image, true, default());
    // A page draws the moving form into it, where the desktop copies.
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    Ok(image)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn poll(
    mut b: ResMut<Book>,
    mut owned: MessageReader<LoadReward>,
    mut scoped: MessageReader<LoadScoped>,
    mut casual: MessageMutator<DecodeCasual>,
    mut forget: MessageReader<ForgetMatch>,
    table: Option<Res<crate::event_cosmetics::MatchLooks>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let Some(mut images) = images else { return };
    let book = b.bypass_change_detection();
    let ready_before = book.media.ready.len();
    let mut changed = false;
    let account = book.owner.clone();
    let season = book.released().then(|| book.year());
    book.media
        .retain(|s| !matches!(s,AssetScope::Calendar{year} if Some(*year)!=season));
    let current = table
        .as_deref()
        .and_then(crate::event_cosmetics::MatchLooks::table);
    for event in forget.read() {
        book.media
            .retain(|s| !matches!(s,AssetScope::Equipped{match_id,..} if *match_id==event.0));
    }
    book.media
        .retain(|s| !matches!(s,AssetScope::Equipped{match_id,..} if Some(*match_id)!=current));
    for LoadReward(item) in owned.read() {
        book.load_owned(*item);
    }
    for event in scoped.read() {
        if matches!(event.scope,AssetScope::Equipped{match_id,..} if Some(match_id)==current) {
            book.media.want(event.scope, event.asset);
        }
    }
    for event in casual.read() {
        if matches!(event.scope,AssetScope::Equipped{match_id,..} if Some(match_id)==current)
            && event.bytes.len()
                <= usize::try_from(baylee_account::advent::MAX_ART_BYTES).unwrap_or(0)
        {
            book.media.queue(
                event.scope,
                event.asset,
                Some((event.rendition, std::mem::take(&mut event.bytes))),
            );
        }
    }
    let result = book
        .media
        .pending
        .as_mut()
        .and_then(|p| match p.rx.get_mut().ok()?.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(Error::Unavailable)),
        });
    if let Some(result) = result
        && let Some(p) = book.media.pending.take()
    {
        match result {
            Ok(decoded) => {
                changed = true;
                book.media.publish(&mut images, p.scope, p.meta, decoded);
            }
            Err(error) => book.media.failed(p.scope, error),
        }
        if matches!(
            p.scope,
            AssetScope::Calendar { .. } | AssetScope::Owned { .. }
        ) {
            book.touch();
            changed = true;
        }
    }
    if account.as_ref().is_some_and(AccountHandle::is_active) {
        let page = if book.screen == Screen::Gallery {
            let start = book.inventory_page.min(book.max_page()) * COLLECTION_PAGE_SIZE;
            &book.inventory[start..(start + COLLECTION_PAGE_SIZE).min(book.inventory.len())]
        } else {
            &[]
        };
        book.media.collection(page);
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    book.media.clips.prune(&images, &book.media.ready);
    changed |= book.media.ready.len() != ready_before;
    // A worker that cannot start has already recorded a failure. No reply
    // will arrive later to refresh the inventory or unlock the retry.
    if book.media.start(account.as_ref()) {
        book.touch();
        changed = true;
    }
    // The table borrows this catalogue through `lend_the_advent_art`.
    // Equipped pictures finish independently of any inventory UI update.
    if changed {
        b.set_changed();
    }
}
