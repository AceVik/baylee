//! Card texture cache.
//!
//! Bevy's asset server does the fetching and, on native, the on-disk caching.
//! What it does not do is decide when to let go, and on a phone that is the
//! decision that matters: a board of three hundred permanents will exhaust a
//! browser tab long before it exhausts the network.
//!
//! So the policy lives in [`baylee_client_core::images::TextureBudget`] — which
//! is pure arithmetic and unit-tested — and this module is the thin part that
//! turns its answers into handle drops.

use baylee_client_core::board::art_in;
use baylee_client_core::images::{ArtSize, ImageKey, TextureBudget};
use baylee_view::GameStatic;
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The web budget must stay below the desktop one, whatever either is tuned
/// to: a browser tab is killed for memory long before a native process is.
/// Checked at compile time so a careless tuning pass cannot invert it.
const _: () = assert!(
    baylee_client_core::images::MOBILE_BUDGET_BYTES
        < baylee_client_core::images::DESKTOP_BUDGET_BYTES
);

/// How much decoded texture the client may hold.
///
/// The web and mobile figure is deliberately conservative: a browser tab that
/// is killed for memory takes the match with it, and a player would much rather
/// see a card pop in a frame late than lose a game.
#[must_use]
pub const fn default_budget_bytes() -> usize {
    if SMALL_MEMORY {
        baylee_client_core::images::MOBILE_BUDGET_BYTES
    } else {
        baylee_client_core::images::DESKTOP_BUDGET_BYTES
    }
}

/// Creates the texture cache at startup.
pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    config: Res<crate::DuelConfig>,
) {
    let cache = CardTextures::new(&mut images, config.texture_budget);
    commands.insert_resource(cache);
}

/// Print references belong to one game; never reuse their art in the next one.
pub fn reset_game(
    textures: Option<ResMut<CardTextures>>,
    preload: Option<ResMut<Preload>>,
    materials: Option<ResMut<crate::cardmat::UiCardMaterials>>,
) {
    // The initial Closed transition can run before Startup creates textures.
    if let Some(mut textures) = textures {
        textures.reset_prints();
    }
    if let Some(mut preload) = preload {
        *preload = Preload::default();
    }
    if let Some(mut materials) = materials {
        materials.clear_game();
    }
}

/// Why a printing's art will not arrive.
///
/// The distinction exists because exactly one of the two is temporary, and
/// treating them alike cost the player a permanently blank card: a seat *earns*
/// print entries as it sees cards (`GameStatic.prints` is a list of holes that
/// fill in), so a card asked for before its entry arrived is unresolvable now
/// and perfectly resolvable a moment later.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    /// The print table had no entry for this printing, or the entry carried no
    /// URL at this size. Cleared by [`CardTextures::forget_unresolved`] when a
    /// new print table arrives.
    Unresolved,
    /// The fetch itself failed, and how many times it has been tried.
    ///
    /// This was once a permanent answer, on the reasoning that a URL which
    /// answered with nothing would answer the same way next time. That is
    /// measurably false: a run of the offline table recorded two of these,
    /// and curling all 194 printings of both decks against the CDN returned
    /// 200 for every one of them. The failures were transient — and a
    /// transient failure that is never retried is a card drawn blank for the
    /// rest of the game, which is exactly the bug this enum was added to fix.
    ///
    /// So it is retried, [`LOAD_TRIES`] times, and only then believed. The
    /// count is what keeps a genuine 404 from becoming a loop.
    Load(u8),
}

/// How many times a failed fetch is tried again before the client accepts that
/// the card has no art.
///
/// Three attempts spaced [`RETRY_AFTER`] apart covers a hiccup at either end
/// without costing a missing printing more than three requests in a game.
const LOAD_TRIES: u8 = 3;

/// The size the printed card back is fetched at.
///
/// One size for every use of it — the table, the hand zone, the zone browser —
/// because there is one back and it is the same picture at every scale a card
/// is ever drawn. `Normal` is a whole card at 488×680, which is what the
/// front of a card is drawn from too.
const BACK_SIZE: ArtSize = ArtSize::Normal;

/// The key the printed card back is held under.
///
/// Deliberately in the ordinary cache: arrival, failure and the retry sweep
/// are the same machinery every other picture goes through, and the back
/// failing to arrive is exactly as ordinary as a printing failing to. It is
/// kept out of the *budget*, though — it is on screen whenever anything is,
/// so it is the one texture that must never be evicted.
const BACK_KEY: ImageKey = ImageKey::card_back(BACK_SIZE);

/// How long a failed fetch is left alone before being tried again.
///
/// Long enough that a network that is down stays cheap, short enough that a
/// player who saw a card come up blank sees it fill in rather than reading it
/// as the way the client looks.
const RETRY_AFTER: f32 = 4.0;

/// Card art held by the client.
#[derive(Resource)]
pub struct CardTextures {
    tower_prints: Option<crate::towerprints::Policy>,
    budget: TextureBudget,
    handles: HashMap<ImageKey, Handle<Image>>,
    /// Drawn whenever the real art is missing, unknown, or still loading.
    card_back: Handle<Image>,
    /// Original sleeve artwork, resident from startup and never fetched.
    procedural_back: Handle<Image>,
    /// Requests issued this frame, for diagnostics and tests.
    issued: usize,
    /// Printings whose art will not arrive, and why.
    ///
    /// A printing with no artwork at the requested size, a 404, or a client
    /// with no network all end here, and every one of them is a card the
    /// player would otherwise see as a blank rectangle. The constructed face
    /// takes over for exactly these.
    ///
    /// The reason is kept because one of the two is temporary — see
    /// [`Failure`], and [`Self::forget_unresolved`] for the way out. This set
    /// had no way out at all, which is how an opponent's land could stay a
    /// blank rectangle for the rest of the game.
    failed: HashMap<ImageKey, Failure>,
    /// Printings whose bytes are actually on the GPU.
    ///
    /// Holding a `Handle<Image>` is not the same as having the image, and the
    /// difference is visible: `art` is an `Option<Handle<Image>>` in an
    /// `AsBindGroup`, so `None` binds the fallback texture but a `Some` whose
    /// bytes have not arrived makes the whole material fail to prepare — and a
    /// card with no prepared material is not drawn at all. Until a key is in
    /// here it is, for drawing purposes, a card with no art.
    arrived: HashSet<ImageKey>,
    /// Bumped whenever `arrived` or `failed` changes — see [`Self::epoch`].
    epoch: u64,
    /// What each [`Surface`] last said it shows, for [`Self::let_go`].
    looked_at: [Vec<ImageKey>; 2],
}

/// Who tells the cache what is on screen ([`CardTextures::touch_visible`]).
#[derive(Clone, Copy, Debug)]
pub enum Surface {
    /// The zone dialog's rows.
    Sheet,
    /// The table, the hand and the stack.
    Table,
}

impl CardTextures {
    /// The policy that localizes the Tower's prints, if one is set.
    pub const fn tower_prints(&self) -> Option<crate::towerprints::Policy> {
        self.tower_prints
    }

    /// Sets the Tower print policy and clears the prints already loaded, so they are fetched again under it.
    pub fn localize_tower(&mut self, policy: Option<crate::towerprints::Policy>) {
        self.tower_prints = policy;
        self.reset_prints();
    }

    /// Builds the cache and its placeholder texture.
    pub fn new(images: &mut Assets<Image>, budget_bytes: usize) -> Self {
        Self {
            tower_prints: None,
            budget: TextureBudget::new(budget_bytes),
            handles: HashMap::new(),
            card_back: images.add(solid_texture([26, 30, 38, 255])),
            procedural_back: images.add(procedural_back_texture()),
            issued: 0,
            failed: HashMap::new(),
            arrived: HashSet::new(),
            epoch: 0,
            looked_at: [Vec::new(), Vec::new()],
        }
    }

    /// Only art the opening table can actually show. A failed request has a
    /// fully constructed face; speculative deck preloads never hold entry.
    pub fn table_ready(&self, view: &baylee_view::PlayerView) -> bool {
        let settled = |key| self.has_arrived(key) || self.has_failed(key);
        settled(BACK_KEY)
            && view
                .hand
                .iter()
                .all(|h| settled(ImageKey::of(h.card, ArtSize::Small)))
            && view.command.iter().flatten().all(|o| {
                art_in(o, ArtSize::Small, crate::cardart::registry(), view).is_none_or(settled)
            })
            && view.battlefield.iter().all(|o| {
                art_in(o, ArtSize::Small, crate::cardart::registry(), view).is_none_or(settled)
            })
    }

    /// Lets go of every card picture, so that what is drawn from here on is
    /// asked for again. The harness does it before a picture for publication
    /// is taken: from then on the client holds only what that picture needed,
    /// and nothing an earlier screen had loaded.
    #[cfg(feature = "dev-control")]
    pub fn start_over(&mut self) {
        self.reset_prints();
    }

    fn reset_prints(&mut self) {
        self.budget = TextureBudget::new(self.budget.budget());
        self.handles.retain(|key, _| *key == BACK_KEY);
        self.failed.retain(|key, _| *key == BACK_KEY);
        self.arrived.retain(|key| *key == BACK_KEY);
        self.looked_at = [Vec::new(), Vec::new()];
        self.issued = 0;
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// Whether this printing's art is known not to be coming.
    #[must_use]
    pub fn has_failed(&self, key: ImageKey) -> bool {
        self.failed.contains_key(&key)
    }

    /// Records a printing whose art will not arrive, and why.
    ///
    /// The load-state sweep is the normal caller; a test needs it too, because
    /// there is no way to fail a load without a network.
    pub fn mark_failed(&mut self, key: ImageKey, why: Failure) {
        if self.failed.insert(key, why).is_none() {
            self.epoch += 1;
        }
    }

    /// The failed fetches worth another attempt, with the count each is on.
    ///
    /// Separate from the system that calls it so the policy — which failures
    /// come back, and how many times — is answered without a window.
    #[must_use]
    pub fn due_for_retry(&self) -> Vec<(ImageKey, u8)> {
        self.failed
            .iter()
            .filter_map(|(key, why)| match why {
                Failure::Load(tried) if *tried < LOAD_TRIES => Some((*key, *tried)),
                _ => None,
            })
            .collect()
    }

    /// Issues another attempt at one failed fetch.
    ///
    /// Keep the handle: existing materials and the load-state observer must
    /// see the replacement image arrive. The retry system explicitly reloads
    /// the asset; dropping one clone cannot restart a failed shared handle.
    pub fn retry(&mut self, key: ImageKey) {
        let tried = match self.failed.get(&key) {
            Some(Failure::Load(n)) => *n,
            _ => return,
        };
        self.failed.insert(key, Failure::Load(tried + 1));
    }

    /// Forgets every printing that failed only because the print table had no
    /// entry for it yet.
    ///
    /// Called when a new print table arrives, which is the one event that can
    /// change the answer: a seat is entitled to its own deck's printings and
    /// earns the rest by seeing the cards, so the gamehost re-sends the payload
    /// as entries are earned. Without this the first ask poisoned the key
    /// permanently — the card the entry finally described went on drawing as a
    /// blank rectangle, and the constructed face it fell back to was the only
    /// reason anyone could tell what it was.
    ///
    /// A load failure is kept here, because a new print table says nothing
    /// about a fetch that already failed — that one has its own way back, on a
    /// timer rather than on an event. See [`retry_failed_loads`].
    pub fn forget_unresolved(&mut self) {
        let before = self.failed.len();
        self.failed.retain(|_, why| matches!(why, Failure::Load(_)));
        if self.failed.len() != before {
            self.epoch += 1;
        }
    }

    /// Whether this printing's art is on the GPU and can be drawn.
    ///
    /// False for a key nobody has asked for yet, false while the load is in
    /// flight, false forever for one that failed, and false again if the
    /// budget evicted it — every case in which asking for the art would draw
    /// nothing.
    #[must_use]
    pub fn has_arrived(&self, key: ImageKey) -> bool {
        self.arrived.contains(&key)
    }

    /// Records a printing whose art is now on the GPU.
    ///
    /// The load-state sweep is the normal caller; a test needs it too, because
    /// there is no way to finish a load without a network.
    pub fn mark_arrived(&mut self, key: ImageKey) {
        if self.arrived.insert(key) {
            self.epoch += 1;
        }
    }

    /// How many times art has arrived, failed or been evicted.
    ///
    /// The HUD is a *retained* tree: [`hud::sync_overlay`] rebuilds it only
    /// when something in `HudRevision` changed, and a load finishing is not a
    /// new snapshot. On the table that does not matter — `sync_scene` decides
    /// per frame and the material flips to the art the frame after it lands —
    /// but a hand card would keep whatever it was built with until the
    /// opponent did something. So the gate compares this, and a counter rather
    /// than a `Changed` flag because [`Self::get`] takes `&mut self` and the
    /// table calls it every frame.
    ///
    /// Eviction counts as well, and that is the one case with a cost: a board
    /// big enough to thrash the budget bumps this every frame and rebuilds the
    /// overlay with it. It is still the right answer — a HUD card holds a
    /// *clone* of the handle, so an eviction frees nothing until the tree that
    /// holds it is rebuilt — but if a phone ever shows it, the fix is to read
    /// the counter at the end of `sync_overlay` rather than at its start.
    ///
    /// [`hud::sync_overlay`]: crate::hud::sync_overlay
    #[must_use]
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// What the back of a card looks like.
    ///
    /// Two answers, and which one comes out matters more than it sounds. The
    /// printed back is a picture like every other, fetched from Scryfall's
    /// own shelf for it (`docs/legal/images.md` §3: fetched and cached,
    /// never committed) — so for the first moments of a game it is not here
    /// yet, and a material bound to a texture whose bytes have not arrived
    /// does not prepare at all, which draws *no card*. Until it lands, the
    /// flat colour stands in.
    #[must_use]
    pub fn card_back(&self) -> Handle<Image> {
        match self.handles.get(&BACK_KEY) {
            Some(handle) if self.arrived.contains(&BACK_KEY) => handle.clone(),
            _ => self.card_back.clone(),
        }
    }

    /// The original midnight sleeve, ready without a network round trip.
    ///
    /// Unlike [`Self::card_back`], this handle never changes when a downloaded
    /// back arrives. Bind it directly for library slabs and their hover fan;
    /// it needs no `card_back_is_printed` gate and holds no printing identity.
    #[must_use]
    pub fn procedural_back(&self) -> Handle<Image> {
        self.procedural_back.clone()
    }

    /// Whether [`Self::card_back`] is the printed back yet.
    #[must_use]
    pub fn card_back_is_printed(&self) -> bool {
        self.arrived.contains(&BACK_KEY)
    }

    /// Starts the one fetch this cache makes without being asked.
    ///
    /// Everything else here is pulled by something on screen; the back is
    /// pushed, because the things that wear it — a library, a face-down
    /// permanent, a card in a zone this seat may not read — draw it through a
    /// material rather than through a key, and none of them would ever ask.
    ///
    /// It goes into the ordinary `handles` map so that arrival, failure and
    /// the retry sweep all treat it like any other picture. It needs no print
    /// table to resolve, which is why this does not go through
    /// [`Self::get`]: the back belongs to no printing.
    pub fn load_card_back(&mut self, assets: &AssetServer) {
        if self.handles.contains_key(&BACK_KEY) {
            return;
        }
        self.hold_card_back(assets.load(baylee_client_core::images::back_url(BACK_SIZE)));
    }

    /// Where the back is kept, which is the whole of the policy: in the
    /// ordinary map, so arrival, failure and the retry sweep treat it like
    /// any other picture — and in no budget, so nothing can evict the one
    /// texture that is on screen whenever anything is. Split from the fetch
    /// above so a test can exercise it without a network.
    fn hold_card_back(&mut self, handle: Handle<Image>) {
        self.handles.insert(BACK_KEY, handle);
        self.issued += 1;
    }

    /// Bytes currently accounted for.
    #[must_use]
    pub fn used_bytes(&self) -> usize {
        self.budget.used()
    }

    /// Current decoded texture budget, including any renderer override.
    #[must_use]
    pub const fn budget_bytes(&self) -> usize {
        self.budget.budget()
    }

    /// How many pictures asked for are not here: still on their way, or
    /// given up on. A picture for publication is taken at zero.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.handles
            .keys()
            .filter(|key| !self.has_arrived(**key) && !self.has_failed(**key))
            .count()
            + self.failed.len()
    }

    /// How many textures are resident.
    #[must_use]
    pub fn resident(&self) -> usize {
        self.handles.len()
    }

    /// The texture for a key, starting a load if this is the first request.
    ///
    /// An unresolvable printing yields the card back. A load still in flight
    /// yields its handle, which is *not* drawable yet — ask [`Self::has_arrived`]
    /// before building a material out of it, or draw the constructed face
    /// instead, which is what the board does.
    pub fn get(
        &mut self,
        key: ImageKey,
        statics: &GameStatic,
        assets: &AssetServer,
    ) -> Handle<Image> {
        if let Some(handle) = self.handles.get(&key) {
            self.budget.touch(key);
            return handle.clone();
        }
        let request = self
            .tower_prints
            .and_then(|policy| policy.request(statics, key))
            .or_else(|| {
                baylee_client_core::images::resolve_with_emblems(
                    statics,
                    key,
                    crate::tokenart::of,
                    crate::cardart::of,
                    crate::cardart::emblem_of,
                )
            });
        let Some(request) = request else {
            // An unresolvable printing never even becomes a request, so no
            // load state will ever report it — which is why it has to be
            // recorded here, and why this is the one failure that says so out
            // loud. The other path logs; this one did not, and a print table
            // that had not caught up yet was therefore indistinguishable from
            // a card whose art does not exist.
            if self.failed.insert(key, Failure::Unresolved).is_none() {
                self.epoch += 1;
                bevy::log::debug!(
                    ?key,
                    known = key.printing().is_some_and(|p| statics.print(p).is_some()),
                    "card art unresolvable; the print table has no URL for it yet"
                );
            }
            return self.card_back.clone();
        };
        let handle: Handle<Image> = assets.load(request.url);
        self.handles.insert(key, handle.clone());
        self.issued += 1;
        let evicted = self.budget.insert(key);
        self.drop_all(evicted);
        handle
    }

    fn drop_all(&mut self, evicted: Vec<ImageKey>) {
        for evicted in evicted {
            self.handles.remove(&evicted);
            // Dropping the handle drops the image, so the art is no longer
            // there to draw. Leaving the key in `arrived` would tell the board
            // to build a material around a texture that has to be fetched
            // again, which is the invisible card this set exists to prevent.
            // Nor is it known any more not to come: the retry goes by the
            // handle, so a failure kept without one would never be tried again.
            let arrived = self.arrived.remove(&evicted);
            let failed = self.failed.remove(&evicted).is_some();
            if arrived || failed {
                self.epoch += 1;
            }
        }
    }

    /// Keeps a quarter of what the cache may hold: first what is on screen,
    /// then what is still on its way, then the youngest.
    ///
    /// On screen is what somebody beside the cache holds, for not every
    /// surface tells it what it shows. A material dropped a moment ago holds
    /// its picture until the frame is over, though, so what the surfaces did
    /// tell it comes before the rest.
    pub fn let_go(&mut self) {
        let mut held: Vec<ImageKey> = self
            .handles
            .iter()
            .filter(|(key, handle)| {
                let coming = !self.arrived.contains(*key) && !self.failed.contains_key(*key);
                coming || crate::memory::shown(handle)
            })
            .map(|(key, _)| *key)
            .collect();
        held.sort_unstable();
        let looked_at = self.looked_at.iter().flatten();
        let looked_at: Vec<ImageKey> = looked_at
            .filter(|key| held.binary_search(key).is_ok())
            .copied()
            .collect();
        self.budget.touch_all(held.into_iter().chain(looked_at));
        let evicted = self.budget.shrink_to(self.budget.budget() / 4);
        self.drop_all(evicted);
    }

    /// Marks everything currently on screen as used, so that what is *not* on
    /// screen is what the next fetch evicts.
    ///
    /// It does not evict, and the doc above it said it did for as long as it
    /// existed. Eviction belongs to `ImageBudget::insert`, which is the only
    /// moment the cache grows and therefore the only moment it can be over
    /// budget. All this does is push what is being looked at to the young end
    /// of the queue, so that the eviction, when it comes, takes something
    /// else.
    ///
    /// **Every system that draws cards calls it with its own**, which is the
    /// other half of the same finding. It was called once, by
    /// `table::sync_scene`, with the table's placements — so the hand, the
    /// zone dialog's rows and a hover preview of a card in neither were never
    /// touched at all, which makes exactly the cards the player is looking at
    /// the oldest things in the cache and the first to go. Harmless today
    /// (256 MB holds some 2250 `Small` textures and a duel wants a few dozen)
    /// and harmless for the wrong reason: not because the list was right, but
    /// because the queue has never been long enough to reach the end of it.
    ///
    /// Each says so when it changes, so the cache keeps the answer: when the
    /// system asks for memory, that is what [`Self::let_go`] spares first.
    pub fn touch_visible(&mut self, surface: Surface, visible: &[ImageKey]) {
        self.budget.touch_all(visible.iter().copied());
        let known = &mut self.looked_at[surface as usize];
        known.clear();
        known.extend_from_slice(visible);
    }

    /// Requests are counted so a test can assert that a redraw of an unchanged
    /// board issues none.
    #[must_use]
    pub const fn issued(&self) -> usize {
        self.issued
    }

    /// Which size a card should be fetched at for a given role.
    ///
    /// The single most important memory decision in the client: the board is
    /// drawn small, and only the card a player is actually reading is fetched
    /// at a legible resolution.
    #[must_use]
    pub const fn size_for(focused: bool) -> ArtSize {
        if focused {
            ArtSize::Normal
        } else {
            ArtSize::Small
        }
    }
}

/// Keeps the printed card back fetched.
///
/// Every frame rather than once at startup, because the retry sweep drops a
/// handle to re-fetch it and something has to ask again — the same reason
/// [`CardTextures::get`] is what re-issues a printing.
pub fn load_the_card_back(mut textures: ResMut<CardTextures>, assets: Res<AssetServer>) {
    if !textures.handles.contains_key(&BACK_KEY) {
        textures.load_card_back(&assets);
    }
}

/// Notes which loads have finished and which have failed, so the renderer
/// knows which cards have art to draw.
///
/// Bevy reports both only through the asset server, and nothing asked it
/// before: a 404 left a card as an untextured rectangle for the rest of the
/// game, and a load merely in flight left one as nothing at all. Checking once
/// per frame is cheap — the map holds at most a board's worth of handles — and
/// it is the only signal that separates the three states a request can be in.
pub fn note_load_states(mut textures: ResMut<CardTextures>, assets: Res<AssetServer>) {
    let mut newly_failed: Vec<ImageKey> = Vec::new();
    let mut newly_arrived: Vec<ImageKey> = Vec::new();
    for (key, handle) in &textures.handles {
        match assets.get_load_state(handle) {
            Some(bevy::asset::LoadState::Failed(_)) if !textures.failed.contains_key(key) => {
                newly_failed.push(*key);
            }
            Some(bevy::asset::LoadState::Loaded) if !textures.arrived.contains(key) => {
                newly_arrived.push(*key);
            }
            _ => {}
        }
    }
    for key in newly_failed {
        bevy::log::debug!(
            ?key,
            "card art failed to load; falling back to the card face"
        );
        textures.failed.insert(key, Failure::Load(1));
        textures.epoch += 1;
    }
    for key in newly_arrived {
        textures.arrived.insert(key);
        // A retry that landed. Without this the art would be on the GPU and
        // the card would go on drawing its constructed face, because
        // `has_failed` is the question the board asks first.
        textures.failed.remove(&key);
        textures.epoch += 1;
    }
}

/// Tries failed fetches again, a few times, slowly.
///
/// The measurement that made this necessary: an offline table recorded two
/// load failures while all 194 printings of both decks answered `200` to a
/// plain `curl`. A fetch can simply not land, and until this existed that card
/// was blank for the rest of the game — the client had recorded an opinion
/// about the network and never revisited it.
///
/// Explicitly reload shared handles. The entry stays in `failed` meanwhile,
/// so the card keeps drawing its fallback until `note_load_states` sees success.
pub fn retry_failed_loads(
    mut textures: ResMut<CardTextures>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    mut next_sweep: Local<f32>,
) {
    let now = time.elapsed_secs();
    if now < *next_sweep {
        return;
    }
    *next_sweep = now + RETRY_AFTER;
    for (key, tried) in textures.due_for_retry() {
        let Some(handle) = textures.handles.get(&key) else {
            continue;
        };
        if !matches!(
            assets.get_load_state(handle),
            Some(bevy::asset::LoadState::Failed(_))
        ) {
            continue;
        }
        let Some(path) = handle.path() else {
            continue;
        };
        assets.reload(path.clone());
        textures.retry(key);
        bevy::log::debug!(?key, attempt = tried + 1, "retrying a card image");
    }
}

/// Background image warming: up to 15 loads in flight, priority-ordered
/// (hand → command zones → battlefield → the rest of the print table,
/// deterministically shuffled). Anything the renderer asks for directly
/// jumps the queue by loading immediately — this only fills ahead.
#[derive(Resource, Default)]
pub struct Preload {
    /// Every key ever queued, so the sweep can run again without asking twice.
    queued: HashSet<ImageKey>,
    /// How many print entries this seat held when the print table was last
    /// swept.
    ///
    /// A seat is entitled to its own deck's printings and earns the rest by
    /// seeing the cards, so this grows during a game. The sweep used to run
    /// exactly once — on the first frame a view existed, when the battlefield
    /// is empty and every printing but the player's own deck is still a hole —
    /// and every card earned after that was never warmed at all.
    swept: usize,
    in_flight: Vec<Handle<Image>>,
    queue: std::collections::VecDeque<ImageKey>,
    /// Seconds left in which nothing is fetched ahead ([`PRELOAD_REST`]).
    rest: f32,
}

/// How long nothing is fetched ahead once the system asked for memory, in
/// seconds the client is awake. To begin again at once would fetch what was
/// just let go of. A system that stays short of memory asks again before it
/// is over.
const PRELOAD_REST: f32 = 30.0;

impl Preload {
    /// Queues a key, unless it has been queued before.
    fn want(&mut self, key: ImageKey) {
        if self.queued.insert(key) {
            self.queue.push_back(key);
        }
    }

    /// Fetches nothing ahead for a while, and after it all that is wanted
    /// and not `here`.
    fn rest(&mut self, here: impl Fn(ImageKey) -> bool) {
        self.queue.clear();
        self.queued.retain(|key| here(*key));
        self.swept = 0;
        self.rest = PRELOAD_REST;
    }
}

/// The system is short of memory: the cache shrinks, and for a while nothing
/// is fetched on the chance that it will be looked at.
pub(crate) fn let_go(
    mut asked: MessageReader<crate::memory::LetGo>,
    mut textures: ResMut<CardTextures>,
    preload: Option<ResMut<Preload>>,
) {
    if asked.read().count() == 0 {
        return;
    }
    textures.let_go();
    if let Some(mut preload) = preload {
        preload.rest(|key| textures.handles.contains_key(&key));
    }
}

/// Whether this build runs where memory is short: a phone or a page.
pub const SMALL_MEMORY: bool = cfg!(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
));

/// Keep headroom for a selected card and the next handful of visible
/// cards. Only speculative fetches are throttled, never foreground draws.
const fn preload_parallel(constrained: bool, bytes: usize) -> usize {
    if !constrained {
        15
    } else if bytes >= baylee_client_core::images::MOBILE_BUDGET_BYTES / 4 * 3 {
        2
    } else {
        6
    }
}

/// Builds and drains the preload queue.
pub fn drive_preloads(
    mut preload: ResMut<Preload>,
    duel: Res<crate::Duel>,
    mut textures: ResMut<CardTextures>,
    assets: Res<AssetServer>,
    time: Res<Time>,
) {
    // Retire finished loads.
    let settled = |h: &Handle<Image>| {
        matches!(
            assets.get_load_state(h),
            Some(bevy::asset::LoadState::Loaded | bevy::asset::LoadState::Failed(_))
        )
    };
    if preload.in_flight.iter().any(settled) {
        preload.in_flight.retain(|h| !settled(h));
    }
    if preload.rest > 0.0 {
        preload.rest -= time.delta_secs();
        return;
    }
    let mut want = |key: ImageKey| {
        if !preload.queued.contains(&key) {
            preload.want(key);
        }
    };
    if let (Some(statics), Some(view)) = (duel.statics.as_ref(), duel.view.as_ref()) {
        // P1: the local hand, every command zone, the whole battlefield —
        // everything a player is looking at *now*. Swept every frame rather
        // than once: on the first frame a view exists the battlefield is
        // empty, so a queue built there and never rebuilt holds nothing a
        // player will be looking at a minute later. `want` makes the repeat
        // free.
        for h in baylee_client_core::decision::known_cards(view) {
            want(ImageKey::of(h.card, ArtSize::Small));
        }
        for cmds in &view.command {
            for o in cmds {
                if let Some(key) = art_in(o, ArtSize::Small, crate::cardart::registry(), view) {
                    want(key);
                }
            }
        }
        for o in &view.battlefield {
            // One call rather than the card/token pair that used to be here,
            // and `art_of` is why: a permanent wearing another card's face
            // fetches *that* card, so warming the cardboard underneath it
            // would warm the one picture the player is never shown. A token
            // is on nobody's print table either, so the sweep below can never
            // reach one: if it is not asked for here it is only ever fetched
            // at the moment it is first drawn.
            // `art_in`, as the board draws it: a copy wears its original's
            // printing where the view shows one (report 02).
            if let Some(key) = art_in(o, ArtSize::Small, crate::cardart::registry(), view) {
                want(key);
            }
        }
        // P2: the same cards at the size the hover preview reads them at.
        //
        // The preview rewrites whatever key it was handed to `ArtSize::Normal`
        // (`hud::overlay`), and it does so at the moment the pointer arrives —
        // far too late to fetch. That is why a card a player could already see
        // in their hand still flashed the constructed face when they looked at
        // it: the hand draws `Small`, and the two are different keys.
        //
        // Only the hand and the *local* command zone, which are the two zones
        // the preview can point at that the rules keep small — a hand is about
        // seven cards (CR 514.1) and a command zone at most a pair. A
        // battlefield has no such bound, and queueing eighty permanents at
        // 1.3 MB each would spend the whole mobile budget on a convenience and
        // then thrash it. Hovering a permanent still fetches on the spot; it
        // is one image, and the face it falls back to meanwhile is correct.
        for h in baylee_client_core::decision::known_cards(view) {
            want(ImageKey::of(h.card, ArtSize::Normal));
        }
        if let Some(cmds) = view.command.get(view.seat.get() as usize) {
            for o in cmds {
                if let Some(key) = art_in(o, ArtSize::Normal, crate::cardart::registry(), view) {
                    want(key);
                }
            }
        }
        // P3: the rest of the print table, deterministically shuffled
        // (xorshift*, fixed seed — same order on every client). Re-swept
        // whenever this seat has earned entries it did not have last time,
        // which is the only event that can add to it.
        let known = statics.prints.iter().flatten().count();
        if known != preload.swept {
            preload.swept = known;
            let mut rest: Vec<ImageKey> = (0..statics.prints.len())
                .map(|i| baylee_core::ids::PrintRef::new(i as u16))
                // A hole in the print table is a card this seat has not been
                // shown. Preloading it would be fetching the art of a card the
                // player is not entitled to know is in the game at all.
                .filter(|print| statics.print(*print).is_some())
                // One an administrator is lent is a card in a hand or a
                // library: it is fetched when it is looked at.
                .filter(|print| {
                    let lender = duel.administrator.as_ref();
                    !lender.is_some_and(|lender| lender.lent(*print))
                })
                .map(|print| ImageKey::new(print, 0, ArtSize::Small))
                .filter(|k| !preload.queued.contains(k))
                .collect();
            let mut s = 0x9e37_79b9_7f4a_7c15u64;
            for i in (1..rest.len()).rev() {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let j = (s % (i as u64 + 1)) as usize;
                rest.swap(i, j);
            }
            for key in rest {
                preload.want(key);
            }
        }
    }

    // Keep the pipe full.
    let Some(statics) = duel.statics.as_ref() else {
        return;
    };
    let parallel = preload_parallel(SMALL_MEMORY, textures.used_bytes());
    while preload.in_flight.len() < parallel && !preload.queue.is_empty() {
        let Some(key) = preload.queue.pop_front() else {
            break;
        };
        let handle = textures.get(key, statics, &assets);
        preload.in_flight.push(handle);
    }
}

/// A single resident sleeve, generated once rather than shaded per fragment.
/// No emblem, lettering or external image: just bevels cut into dark leather
/// and five mineral inlays across an elongated geometric seal.
fn procedural_back_texture() -> Image {
    const WIDTH: u16 = 252;
    const HEIGHT: u16 = 352;
    let mut pixels = Vec::with_capacity(usize::from(WIDTH) * usize::from(HEIGHT) * 4);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let p = Vec2::new(
                (f32::from(x) + 0.5) / f32::from(WIDTH) - 0.5,
                (f32::from(y) + 0.5 - f32::from(HEIGHT) * 0.5) / f32::from(WIDTH),
            );
            pixels.extend_from_slice(&procedural_back_pixel(p, x, y));
        }
    }
    Image::new(
        Extent3d {
            width: u32::from(WIDTH),
            height: u32::from(HEIGHT),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// All colours here are sRGB bytes, not linear material values. The grain's
/// integer hash is fixed, so no card, seat or hidden identity changes a back.
fn procedural_back_pixel(p: Vec2, x: u16, y: u16) -> [u8; 4] {
    let brass = Vec3::new(155.0, 129.0, 91.0);
    let champagne = Vec3::new(214.0, 193.0, 151.0);
    let ink = Vec3::new(10.0, 15.0, 22.0);
    let cover = |distance: f32, width: f32| {
        let t = ((width + 0.002 - distance) / 0.004).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let q = p.abs() - Vec2::new(0.421, 0.619);
    let frame = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.026;
    let mut hash = u32::from(x).wrapping_mul(374_761_393)
        ^ u32::from(y).wrapping_mul(668_265_263)
        ^ 0x5a17_9c31;
    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
    let grain = f32::from((hash >> 24) as u8) / 255.0 - 0.5;
    let pool = (1.0 - p.length() * 1.2).clamp(0.0, 1.0);
    let mut color = Vec3::new(21.0, 28.0, 38.0) + Vec3::splat(pool * 8.0 + grain * 4.0);
    color = ink.lerp(color, cover(frame, 0.0));
    color = color.lerp(brass * 0.50, cover(frame.abs(), 0.006));
    color = color.lerp(champagne * 0.85, cover((frame + 0.006).abs(), 0.0015));
    color = color.lerp(brass * 0.48, cover((frame + 0.027).abs(), 0.0015));

    // A quiet diamond tooling pattern stays well below the seal's contrast.
    let tooling = ((p.x.abs() + p.y.abs() * 0.58) * 24.0).fract();
    let emboss = cover((tooling - 0.5).abs() / 24.0, 0.001);
    color += Vec3::splat(emboss * 3.0 * cover(frame + 0.040, 0.0));
    let seal = p.x.abs() + p.y.abs() * 0.64;
    color = color.lerp(ink, cover(seal, 0.307));
    color = color.lerp(brass * 0.75, cover((seal - 0.307).abs(), 0.003));
    color = color.lerp(champagne * 0.85, cover((seal - 0.283).abs(), 0.0015));
    color = color.lerp(brass * 0.32, cover((seal - 0.248).abs(), 0.0015));

    // W/U/B/R/G is a row of cut stones, not the familiar oval card-back mark.
    let stones = [
        (-0.208, Vec3::new(204.0, 189.0, 150.0)),
        (-0.104, Vec3::new(64.0, 119.0, 168.0)),
        (0.0, Vec3::new(83.0, 72.0, 102.0)),
        (0.104, Vec3::new(170.0, 74.0, 63.0)),
        (0.208, Vec3::new(65.0, 132.0, 106.0)),
    ];
    for (at, tint) in stones {
        let local = p - Vec2::new(at, 0.0);
        let cut = local.x.abs() + local.y.abs();
        color = color.lerp(brass, cover(cut, 0.035));
        color = color.lerp(ink, cover(cut, 0.029));
        let facet = if local.y < -local.x { 1.18 } else { 0.72 };
        color = color.lerp(tint * facet, cover(cut, 0.024));
    }
    [color.x as u8, color.y as u8, color.z as u8, 255]
}

/// A 1×1 texture of a solid colour, used for placeholders and table felt.
fn solid_texture(rgba: [u8; 4]) -> Image {
    Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

#[cfg(test)]
mod let_go_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speculative_art_concurrency_reserves_room_for_the_players_next_click() {
        use baylee_client_core::images::{DESKTOP_BUDGET_BYTES, MOBILE_BUDGET_BYTES};
        assert_eq!(
            default_budget_bytes(),
            if SMALL_MEMORY {
                MOBILE_BUDGET_BYTES
            } else {
                DESKTOP_BUDGET_BYTES
            }
        );
        assert_eq!(preload_parallel(false, DESKTOP_BUDGET_BYTES), 15);
        assert_eq!(preload_parallel(true, 0), 6);
        assert_eq!(preload_parallel(true, MOBILE_BUDGET_BYTES), 2);
    }
    use baylee_client_core::images::ArtSize;

    /// The sleeve must stay original even after the remote back arrives.
    #[derive(TypePath)]
    struct FlakyImage(std::sync::Arc<std::sync::atomic::AtomicUsize>);

    impl bevy::asset::AssetLoader for FlakyImage {
        type Asset = Image;
        type Settings = ();
        type Error = std::io::Error;
        async fn load(
            &self,
            reader: &mut dyn bevy::asset::io::Reader,
            _settings: &(),
            _context: &mut bevy::asset::LoadContext<'_>,
        ) -> Result<Image, Self::Error> {
            reader.read_to_end(&mut Vec::new()).await?;
            if self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                Err(std::io::Error::other("temporary image failure"))
            } else {
                Ok(Image::default())
            }
        }
        fn extensions(&self) -> &[&str] {
            &["flaky"]
        }
    }

    #[test]
    fn entry_requires_visible_art_at_its_drawn_size_or_a_constructed_fallback() {
        use baylee_client_core::test_support::ViewBuilder;
        let view = ViewBuilder::new(2).with_hand(vec![("Card", 1, 7)]).build();
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, 1 << 20);
        textures.mark_failed(BACK_KEY, Failure::Load(1));
        let card = view.hand[0].card;
        textures.mark_arrived(ImageKey::of(card, ArtSize::Normal));
        assert!(
            !textures.table_ready(&view),
            "a preview is not the hand's texture"
        );
        let visible = ImageKey::of(card, ArtSize::Small);
        textures.mark_failed(visible, Failure::Load(1));
        assert!(
            textures.table_ready(&view),
            "the existing constructed face is renderable"
        );
        textures.mark_arrived(visible);
        assert!(
            textures.table_ready(&view),
            "speculative deck preloads are not prerequisites"
        );
    }

    #[test]
    fn failed_images_reload_even_while_materials_retain_the_handle() {
        use bevy::asset::io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        };
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        let dir = Dir::default();
        dir.insert_asset_text(std::path::Path::new("card.flaky"), "image");
        let attempts = Arc::new(AtomicUsize::new(0));
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: dir.clone() })),
        )
        .add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<Image>()
        .init_resource::<Time>()
        .register_asset_loader(FlakyImage(attempts.clone()));
        let mut store = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut store, default_budget_bytes());
        let key = ImageKey::new(baylee_core::ids::PrintRef::new(0), 0, ArtSize::Small);
        let retained: Handle<Image> = app.world().resource::<AssetServer>().load("card.flaky");
        textures.handles.insert(key, retained.clone());
        app.insert_resource(textures)
            .add_systems(Update, (note_load_states, retry_failed_loads).chain());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::time::Instant::now() < until {
            // Deterministic test clock: one retry sweep, and only once the
            // failure is recorded and nothing has been retried yet. The clock
            // used to move past `RETRY_AFTER` on every frame, so every frame
            // swept, and a reload the task pool had not started by the next
            // frame still read `Failed` and was queued a second time: three
            // attempts under a loaded machine (gate-features, 24.09.2026).
            let untried = app
                .world()
                .resource::<CardTextures>()
                .due_for_retry()
                .contains(&(key, 1));
            if untried {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(std::time::Duration::from_secs(5));
            }
            app.update();
            if app.world().resource::<CardTextures>().has_arrived(key) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert!(
            app.world()
                .resource::<Assets<Image>>()
                .contains(retained.id())
        );
        assert!(app.world().resource::<CardTextures>().has_arrived(key));
        assert!(!app.world().resource::<CardTextures>().has_failed(key));
    }

    #[test]
    fn new_game_discards_print_ids_but_preserves_the_card_back() {
        let mut images = Assets::<Image>::default();
        let mut cache = CardTextures::new(&mut images, default_budget_bytes());
        let key = ImageKey::new(baylee_core::ids::PrintRef::new(0), 0, ArtSize::Small);
        let old = images.add(solid_texture([255, 0, 0, 255]));
        cache.handles.insert(key, old.clone());
        cache.handles.insert(BACK_KEY, old);
        cache.budget.insert(key);
        cache.mark_arrived(key);
        cache.mark_arrived(BACK_KEY);
        let epoch = cache.epoch();
        cache.reset_prints();
        assert!(!cache.handles.contains_key(&key));
        assert!(!cache.has_arrived(key));
        assert!(cache.handles.contains_key(&BACK_KEY));
        assert!(cache.has_arrived(BACK_KEY));
        assert_eq!(cache.used_bytes(), 0);
        assert!(cache.epoch() > epoch);
    }

    #[test]
    fn the_procedural_back_is_resident_and_independent_of_downloaded_art() {
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, default_budget_bytes());
        let sleeve = textures.procedural_back();
        let image = images
            .get(&sleeve)
            .expect("the sleeve is generated at startup");
        assert_eq!(image.texture_descriptor.size.width, 252);
        assert_eq!(image.texture_descriptor.size.height, 352);
        assert_eq!(textures.issued(), 0);
        assert_eq!(textures.used_bytes(), 0);
        assert_ne!(sleeve, textures.card_back());

        let printed = images.add(solid_texture([1, 2, 3, 255]));
        textures.hold_card_back(printed.clone());
        textures.mark_arrived(BACK_KEY);
        assert_eq!(textures.card_back(), printed);
        assert_eq!(textures.procedural_back(), sleeve);
        assert_ne!(textures.procedural_back(), printed);
    }

    /// Bound both the dark leather and its small bright inlays; a uniformly
    /// black or uniformly brass image satisfies neither side of the contract.
    #[test]
    fn the_procedural_back_is_repeatable_dark_and_finely_inlaid() {
        let first = procedural_back_texture().data.expect("generated pixels");
        let second = procedural_back_texture().data.expect("generated pixels");
        assert_eq!(first, second);
        assert_eq!(first.len(), 252 * 352 * 4);
        let (pixels, rest) = first.as_chunks::<4>();
        assert!(rest.is_empty(), "the buffer is not whole RGBA pixels");
        assert!(pixels.iter().all(|pixel| pixel[3] == 255));
        let bright = pixels
            .iter()
            .filter(|pixel| pixel[..3].iter().any(|channel| *channel > 100))
            .count();
        assert!((500..10_000).contains(&bright));
        let leather = procedural_back_pixel(Vec2::new(0.1, 0.4), 151, 277);
        assert!((15..=45).contains(&leather[0]));
        assert!((22..=50).contains(&leather[1]));
        assert!((30..=60).contains(&leather[2]));
    }

    /// Every scheme a card picture can arrive over has to be a source the
    /// asset server knows about.
    ///
    /// A native client registers both through its own reader
    /// ([`crate::artreader::ArtReaderPlugin`]); a browser gets them from bevy's
    /// two cargo features. A scheme with no source does not fail the
    /// way a missing file does — the request never leaves, the load never
    /// settles, and `Failure` never hears about it. The table simply draws
    /// constructed faces on grey slabs, which reads as "the art is slow"
    /// rather than as a build that cannot fetch.
    ///
    /// `http` is the half that is easy to leave out and the half that matters
    /// most here: the gateway's mirror is what a signed-in client is *told*
    /// to use ([`baylee_client_core::images::use_art_base`]), and a
    /// development gateway is `http://127.0.0.1:28766`. With `https` alone,
    /// every picture in the game was missing the moment the mirror was
    /// adopted — while an unsigned-in client, still on the CDN, looked
    /// perfectly healthy.
    #[test]
    fn a_card_picture_can_arrive_over_either_scheme() {
        let mut app = App::new();
        app.add_plugins(crate::artreader::ArtReaderPlugin {
            cache: None,
            ..default()
        })
        .add_plugins(bevy::asset::AssetPlugin::default());
        let server = app.world().resource::<AssetServer>();
        for scheme in ["http", "https"] {
            assert!(
                server.get_source(scheme).is_ok(),
                "no `{scheme}` asset source: every card picture served over \
                 {scheme}:// is silently unfetchable"
            );
        }
    }

    /// The back of a card is a fetched picture like every other one, and the
    /// order of the two answers is what keeps a face-down card on the table:
    /// a material bound to a texture whose bytes have not arrived does not
    /// prepare at all, so handing out the printed handle early would draw no
    /// card rather than an early one.
    ///
    /// The handle goes in by hand rather than through
    /// [`CardTextures::load_card_back`], which would issue a real request —
    /// this suite reaches no network.
    #[test]
    fn the_card_back_is_a_flat_colour_until_the_printed_one_has_arrived() {
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, default_budget_bytes());
        let flat = textures.card_back();
        assert!(!textures.card_back_is_printed());

        let printed = images.add(solid_texture([1, 2, 3, 255]));
        textures.hold_card_back(printed.clone());
        assert_eq!(
            textures.card_back(),
            flat,
            "asked for is not arrived, and a card drawn from bytes that are \
             not here is a card not drawn"
        );

        textures.mark_arrived(BACK_KEY);
        assert!(textures.card_back_is_printed());
        assert_eq!(textures.card_back(), printed);
    }

    /// It is on screen whenever anything is — every library, every face-down
    /// permanent, every card in a zone this seat may not read — so it is the
    /// one texture the budget must never be able to evict. It is kept out of
    /// the budget entirely rather than touched every frame, because "touched
    /// often enough" is a race and "not in the collection" is not.
    #[test]
    fn the_card_back_is_not_in_the_budget() {
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, default_budget_bytes());
        textures.hold_card_back(images.add(solid_texture([0; 4])));
        assert!(
            !textures.budget.contains(BACK_KEY),
            "the back is in the budget, so a big enough board can evict it"
        );
    }

    #[test]
    fn the_board_asks_for_cheap_art_and_only_focus_asks_for_readable_art() {
        assert_eq!(CardTextures::size_for(false), ArtSize::Small);
        assert_eq!(CardTextures::size_for(true), ArtSize::Normal);
    }

    /// The signal the retained HUD redraws on.
    ///
    /// `hud::sync_overlay` rebuilds only when something in `HudRevision`
    /// changed, and it compares [`CardTextures::epoch`] for exactly this: what
    /// a card should draw — its art or its constructed face — changes when a
    /// load lands or fails, and neither of those is a new snapshot. A counter
    /// that stood still would leave a cold-cache hand showing text faces until
    /// the opponent did something; one that moved for nothing would rebuild
    /// two hundred rows a frame.
    #[test]
    fn the_epoch_moves_when_what_a_card_can_draw_does_and_not_otherwise() {
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, default_budget_bytes());
        let art = ImageKey::new(baylee_core::ids::PrintRef::new(0), 0, ArtSize::Small);
        let lost = ImageKey::new(baylee_core::ids::PrintRef::new(1), 0, ArtSize::Small);

        let start = textures.epoch();
        textures.mark_arrived(art);
        let arrived = textures.epoch();
        assert!(arrived > start, "art landing is a redraw");

        textures.mark_arrived(art);
        assert_eq!(
            textures.epoch(),
            arrived,
            "the same art landing twice is not a second redraw"
        );

        textures.mark_failed(lost, Failure::Load(1));
        assert!(
            textures.epoch() > arrived,
            "a load giving up is a redraw too — that card switches to its face"
        );
    }

    /// A seat earns print entries as it sees cards, so a printing that could
    /// not be resolved a moment ago can be resolvable now. Nothing said so:
    /// `failed` had no way out, and an opponent's land whose entry arrived a
    /// frame after the permanent did stayed a blank rectangle for the rest of
    /// the game.
    ///
    /// The two failures have to part company here or the fix would be worse
    /// than the bug — retrying every 404 on every earned printing is a fetch
    /// storm, and a URL that answered with nothing will answer the same way
    /// however many print tables arrive.
    #[test]
    fn a_new_print_table_forgives_the_unresolved_and_not_the_unreachable() {
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, default_budget_bytes());
        let early = ImageKey::new(baylee_core::ids::PrintRef::new(0), 0, ArtSize::Small);
        let gone = ImageKey::new(baylee_core::ids::PrintRef::new(1), 0, ArtSize::Small);

        textures.mark_failed(early, Failure::Unresolved);
        textures.mark_failed(gone, Failure::Load(1));
        assert!(textures.has_failed(early) && textures.has_failed(gone));

        let before = textures.epoch();
        textures.forget_unresolved();
        assert!(
            !textures.has_failed(early),
            "the print table caught up, so the card gets another chance"
        );
        assert!(
            textures.has_failed(gone),
            "a 404 is still a 404 after a new print table"
        );
        assert!(
            textures.epoch() > before,
            "those cards can draw something else now, so the HUD has to rebuild"
        );

        let steady = textures.epoch();
        textures.forget_unresolved();
        assert_eq!(
            textures.epoch(),
            steady,
            "a print table that forgives nothing is not a redraw"
        );
    }

    /// The measurement this exists for: an offline table recorded two load
    /// failures in one game while all 194 printings of both decks answered
    /// `200` to a plain `curl`. A fetch can simply not land — so treating the
    /// first failure as the final answer blanks a card for the whole game,
    /// which is the bug the player actually reported.
    ///
    /// It has to stop, though. A printing whose art really is gone must cost a
    /// bounded number of requests, not one every four seconds forever.
    #[test]
    fn a_failed_fetch_is_tried_again_a_few_times_and_then_believed() {
        let mut images = Assets::<Image>::default();
        let mut textures = CardTextures::new(&mut images, default_budget_bytes());
        let flaky = ImageKey::new(baylee_core::ids::PrintRef::new(0), 0, ArtSize::Small);
        let absent = ImageKey::new(baylee_core::ids::PrintRef::new(1), 0, ArtSize::Small);

        textures.mark_failed(flaky, Failure::Load(1));
        textures.mark_failed(absent, Failure::Unresolved);

        // An unresolvable printing is not a fetch that failed, and retrying it
        // would be asking the network about a decision the print table makes.
        assert_eq!(
            textures.due_for_retry(),
            vec![(flaky, 1)],
            "only a failed fetch comes back, and only with its own count"
        );

        // Each sweep spends one attempt, and the card keeps drawing its face
        // throughout — a key that left `failed` between sweeps would flicker.
        for attempt in 1..LOAD_TRIES {
            assert_eq!(textures.due_for_retry(), vec![(flaky, attempt)]);
            textures.retry(flaky);
            assert!(
                textures.has_failed(flaky),
                "a retry in flight is still a card with no art to draw"
            );
        }
        assert!(
            textures.due_for_retry().is_empty(),
            "after {LOAD_TRIES} attempts the client believes the art is gone"
        );

        // And a retry that lands clears it, which is `note_load_states`' job —
        // done here by hand, because there is no way to finish a load without a
        // network.
        textures.mark_arrived(flaky);
        textures.failed.remove(&flaky);
        assert!(!textures.has_failed(flaky));
    }
}
