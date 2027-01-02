//! Small art loads only once a row enters its scroller's visible rectangle.
use super::{LobbyState, preview::HoverCard};
use baylee_client_core::deckbuilder::Zone;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, px};
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

#[derive(Component)]
pub(crate) struct Thumbnail(String, baylee_client_core::images::FinishTreatment);

/// One full-size print in the import reader. Its large texture belongs
/// only to the open reader, never to the list's long-lived small cache.
#[derive(Component)]
pub(super) struct Reading;

pub(crate) fn reading(commands: &mut Commands, entity: Entity, card: &HoverCard, back: bool) {
    let url = if back {
        card.back_url.as_ref().or(card.url.as_ref())
    } else {
        card.url.as_ref()
    };
    if let Some(url) = url {
        commands
            .entity(entity)
            .try_remove::<(ImageNode, MaterialNode<crate::cardmat::CardUiMaterial>)>()
            .try_insert((Reading, Thumbnail(url.clone(), card.finish)));
    }
}

/// A set and collector number have resolved after the row was mounted.
/// Retain its layout, click handler and the existing lazy loader.
pub(super) fn replace(commands: &mut Commands, entity: Entity, card: &HoverCard) {
    if let Some(url) = &card.url {
        commands
            .entity(entity)
            .try_remove::<(ImageNode, MaterialNode<crate::cardmat::CardUiMaterial>)>()
            .try_insert(Thumbnail(small(url), card.finish));
    }
}
#[derive(Component)]
pub(crate) struct Quantity(pub usize, pub Zone);
#[derive(Resource, Default)]
pub(crate) struct Cache {
    images: BTreeMap<String, Handle<Image>>,
    order: VecDeque<String>,
}

impl Cache {
    /// Keeps the pictures `kept` names.
    fn let_go(&mut self, kept: impl Fn(&Handle<Image>) -> bool) {
        self.images.retain(|_, held| kept(held));
        self.order.retain(|url| self.images.contains_key(url));
    }
}

#[cfg(feature = "dev-control")]
impl Cache {
    /// Keeps no picture a row drawn earlier had asked for; a row on screen
    /// holds its own (`/images {"start_over":true}`).
    pub(crate) fn start_over(&mut self) {
        *self = Self::default();
    }

    /// How many pictures rows asked for are still on their way.
    pub(crate) fn waiting(&self, assets: &AssetServer) -> usize {
        self.images
            .values()
            .filter(|picture| !assets.is_loaded(picture.id()))
            .count()
    }
}

/// The address a row asks for: the small rendition of a preview's picture.
/// The card cache's fill has to file exactly this
/// (`client_core::cachefill::plan`).
pub(crate) fn small(url: &str) -> String {
    url.replace("/normal/", "/small/")
}

const THUMB_CACHED: usize = 4096;

pub(crate) fn spawn(commands: &mut Commands, card: &HoverCard) -> Entity {
    spawn_sized(commands, card, px(38), px(53), px(4))
}

pub(crate) fn spawn_sized(
    commands: &mut Commands,
    card: &HoverCard,
    width: Val,
    height: Val,
    radius: Val,
) -> Entity {
    let mut entity = commands.spawn((
        Node {
            width,
            height,
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(radius),
            ..default()
        },
        BackgroundColor(crate::shellkit::tokens::PANEL),
        Pickable::IGNORE,
    ));
    if let Some(url) = &card.url {
        entity.insert(Thumbnail(small(url), card.finish));
    }
    let id = entity.id();
    if let Some(why) = card.waiting {
        let words = match width {
            Val::Px(width) => width >= crate::shellkit::waiting::WORDS_FROM,
            // As wide as its card on the deck board.
            _ => true,
        };
        commands.queue(move |world: &mut World| sign(world, id, why, radius, words));
    }
    if let Some(url) = &card.url {
        let url = small(url);
        let finish = card.finish;
        // Recycled and newly mounted rows get their picture or special-finish
        // material before the next layout/render when already cached in memory,
        // while uncached rows wait for `thumbnails::load` once inside the
        // visible viewport so fast scrollbar drags never flood AssetServer.
        commands.queue(move |world: &mut World| {
            let handle = world
                .get_resource::<Cache>()
                .and_then(|cache| cache.images.get(&url))
                .cloned();
            let Some(handle) = handle else {
                return;
            };
            let special = finish != baylee_client_core::images::FinishTreatment::Plain
                && world.contains_resource::<crate::cardmat::UiCardMaterials>()
                && world.contains_resource::<Assets<crate::cardmat::CardUiMaterial>>();
            if special {
                let material = world.resource_scope(
                    |world, mut materials: Mut<crate::cardmat::UiCardMaterials>| {
                        let mut assets =
                            world.resource_mut::<Assets<crate::cardmat::CardUiMaterial>>();
                        materials.preview(&url, finish, handle, &mut assets)
                    },
                );
                if let Ok(mut entity) = world.get_entity_mut(id) {
                    entity.insert(MaterialNode(material));
                }
            } else if let Ok(mut entity) = world.get_entity_mut(id) {
                // Headless tests have no material store; their readable
                // fallback is the same plain picture as before.
                entity.insert(ImageNode::new(handle));
            }
        });
    }
    id
}

/// Puts the red sign on a picture whose card no game takes.
fn sign(
    world: &mut World,
    picture: Entity,
    why: baylee_client_core::deckbuilder::Waiting,
    radius: Val,
    words: bool,
) {
    let Some(fonts) = world.get_resource::<crate::hud::UiFonts>() else {
        return;
    };
    let lang = world
        .get_resource::<LobbyState>()
        .map_or(baylee_client_core::Lang::En, |state| state.lobby.lang());
    let marks = crate::shellkit::waiting::on_picture(fonts, lang, why, radius, words);
    if world.get_entity(picture).is_ok() {
        world.commands().entity(picture).with_children(marks);
        world.flush();
    }
}

#[allow(clippy::type_complexity)] // Bevy query: visible image placeholders
pub(super) fn load(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    mut cache: ResMut<Cache>,
    materials: Option<ResMut<crate::cardmat::UiCardMaterials>>,
    store: Option<ResMut<Assets<crate::cardmat::CardUiMaterial>>>,
    rows: Query<
        (
            Entity,
            &Thumbnail,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&CalculatedClip>,
            Has<Reading>,
        ),
        (
            Without<ImageNode>,
            Without<MaterialNode<crate::cardmat::CardUiMaterial>>,
        ),
    >,
) {
    let Some(assets) = assets else {
        return;
    };
    let mut materials = materials;
    let mut store = store;
    let mut budget = 64;
    for (entity, thumb, node, transform, clip, reading) in &rows {
        if node.size.min_element() <= 0.0 {
            continue;
        }
        let bounds = Rect::from_center_size(transform.translation, node.size);
        if clip
            .and_then(crate::shellkit::clip_bounds)
            .is_some_and(|visible| bounds.intersect(visible).is_empty())
        {
            continue;
        }
        let handle = if reading {
            assets.load(thumb.0.clone())
        } else if let Some(handle) = cache.images.get(&thumb.0) {
            handle.clone()
        } else {
            if budget == 0 {
                continue;
            }
            budget -= 1;
            let handle = assets.load(thumb.0.clone());
            if cache.images.len() >= THUMB_CACHED
                && let Some(old) = cache.order.pop_front()
            {
                cache.images.remove(&old);
            }
            cache.order.push_back(thumb.0.clone());
            cache.images.insert(thumb.0.clone(), handle.clone());
            handle
        };
        if thumb.1 != baylee_client_core::images::FinishTreatment::Plain
            && let (Some(materials), Some(store)) = (materials.as_deref_mut(), store.as_deref_mut())
        {
            let material = materials.preview(&thumb.0, thumb.1, handle, store);
            commands.entity(entity).try_insert(MaterialNode(material));
        } else {
            commands.entity(entity).try_insert(ImageNode::new(handle));
        }
    }
}

pub(super) fn quantities(state: Res<LobbyState>, mut labels: Query<(&Quantity, &mut Text)>) {
    if !state.is_changed() {
        return;
    }
    let deck = state.lobby.builder();
    for (quantity, mut text) in &mut labels {
        let value = deck.count_of(quantity.0, quantity.1).to_string();
        if text.0 != value {
            text.0 = value;
        }
    }
}

// ------------------------------------------------------------ the art band

/// A deck's picture (the shell design, §2.4 Tile, §6): Scryfall's
/// `art_crop`, whole at its own aspect, credited beside it by the caller.
/// Nothing is ever drawn on it (#274): the node is the image and nothing
/// else.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ArtBand(pub String);

/// The art bands' own cache: up to [`ART_CACHED`] pictures, oldest out
/// first, and which of them have been on screen once (those come back at
/// once; a first showing fades in).
#[derive(Resource, Default)]
pub(crate) struct ArtCache {
    images: BTreeMap<String, Handle<Image>>,
    order: VecDeque<String>,
    /// One end time per printing, shared by every tile and every rebuild.
    seen: BTreeMap<String, ArtFade>,
    /// Addresses asked for ahead of the screen that shows them.
    queued: VecDeque<String>,
}

/// How many pictures the art cache holds (§10 #5): each is 1.1 MB once
/// decoded, so a phone and a page keep the last few screens of them.
pub(crate) const ART_CACHED: usize = if crate::textures::SMALL_MEMORY {
    96
} else {
    1024
};

/// How many new pictures are asked for per frame, so a shelf of forty decks
/// does not ask forty at once.
const ART_PER_FRAME: usize = 32;

/// How long a first showing takes to fade in.
const ART_FADE: Duration = Duration::from_millis(250);

/// Remembering a deadline instead of a per-entity alpha prevents a late
/// credit on another tile from cutting this tile's animation short.
#[derive(Component, Clone, Copy)]
pub(crate) struct ArtFade(Duration);

impl ArtFade {
    fn alpha(self, now: Duration) -> f32 {
        let remaining = self.0.saturating_sub(now).as_secs_f32();
        let t = (1.0 - remaining / ART_FADE.as_secs_f32()).max(0.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn image(self, handle: Handle<Image>, now: Duration) -> ImageNode {
        ImageNode::new(handle).with_color(Color::WHITE.with_alpha(self.alpha(now)))
    }
}

impl ArtCache {
    /// Keeps the pictures `kept` names, and asks for no more.
    fn let_go(&mut self, kept: impl Fn(&Handle<Image>) -> bool) {
        self.images.retain(|_, held| kept(held));
        self.order.retain(|url| self.images.contains_key(url));
        self.seen.retain(|url, _| self.images.contains_key(url));
        self.queued.clear();
    }

    fn remember(&mut self, url: &str, handle: Handle<Image>) {
        if self.images.len() >= ART_CACHED
            && let Some(old) = self.order.pop_front()
        {
            self.images.remove(&old);
            self.seen.remove(&old);
        }
        self.order.push_back(url.to_string());
        self.images.insert(url.to_string(), handle);
    }

    /// Asks for these pictures ahead of the screen that shows them (the
    /// deck list landed: Play's hero and the shelf are a press away).
    pub(crate) fn prefetch<'a>(&mut self, urls: impl IntoIterator<Item = &'a str>) {
        // More than it holds would push its own first pictures out again.
        for url in urls.into_iter().take(ART_CACHED) {
            if !self.images.contains_key(url) && !self.queued.iter().any(|u| u == url) {
                self.queued.push_back(url.to_string());
            }
        }
    }

    /// Whether a picture has been asked for (a test's question).
    #[cfg(test)]
    pub(crate) fn holds(&self, url: &str) -> bool {
        self.images.contains_key(url)
    }
}

/// An art band's node: `width` × `height` logical pixels, the picture laid
/// in once it is loaded. A cached picture already shown once is in place
/// before the first layout, so a rebuilt tile never blinks.
pub(crate) fn art_band(commands: &mut Commands, url: &str, width: Val, height: Val) -> Entity {
    let id = commands
        .spawn((
            Node {
                width,
                height,
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(6)),
                overflow: Overflow::clip(),
                ..default()
            },
            ArtBand(url.to_string()),
            crate::shellkit::Role::Art,
            Pickable::IGNORE,
        ))
        .id();
    let url = url.to_string();
    commands.queue(move |world: &mut World| {
        let shown = world
            .get_resource::<ArtCache>()
            .and_then(|cache| Some((cache.images.get(&url)?.clone(), *cache.seen.get(&url)?)));
        let now = world
            .get_resource::<Time>()
            .map_or(Duration::ZERO, Time::elapsed);
        if let Some((handle, fade)) = shown
            && let Ok(mut entity) = world.get_entity_mut(id)
        {
            entity.insert(fade.image(handle, now));
            if now < fade.0 {
                entity.insert(fade);
            }
        }
    });
    id
}

/// Lays each visible art band's picture in, from the cache or by asking for
/// it, and works through the prefetch queue.
#[allow(clippy::type_complexity)] // Bevy query: visible bands without a picture
pub(super) fn load_art(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<AssetServer>>,
    images: Option<Res<Assets<Image>>>,
    mut cache: ResMut<ArtCache>,
    prefs: Res<crate::prefs::Prefs>,
    bands: Query<
        (
            Entity,
            &ArtBand,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&CalculatedClip>,
        ),
        Without<ImageNode>,
    >,
) {
    let Some(assets) = assets else {
        return;
    };
    let mut budget = ART_PER_FRAME;
    for (entity, band, node, place, clip) in &bands {
        if node.size.min_element() <= 0.0 {
            continue;
        }
        let bounds = Rect::from_center_size(place.translation, node.size);
        if clip
            .and_then(crate::shellkit::clip_bounds)
            .is_some_and(|visible| bounds.intersect(visible).is_empty())
        {
            continue;
        }
        let handle = if let Some(handle) = cache.images.get(&band.0) {
            handle.clone()
        } else {
            if budget == 0 {
                continue;
            }
            budget -= 1;
            let handle = assets.load(band.0.clone());
            cache.remember(&band.0, handle.clone());
            handle
        };
        // Laid in only once decoded, so the fade starts with the picture.
        if !images.as_ref().is_some_and(|i| i.contains(&handle)) {
            continue;
        }
        let now = time.elapsed();
        let fade = *cache.seen.entry(band.0.clone()).or_insert_with(|| {
            ArtFade(if prefs.all().reduce_motion {
                Duration::ZERO
            } else {
                now + ART_FADE
            })
        });
        commands.entity(entity).try_insert(fade.image(handle, now));
        if now < fade.0 {
            commands.entity(entity).try_insert(fade);
        }
    }
    while budget > 0
        && let Some(url) = cache.queued.pop_front()
    {
        if cache.images.contains_key(&url) {
            continue;
        }
        budget -= 1;
        let handle = assets.load(url.clone());
        cache.remember(&url, handle);
    }
}

/// The system is short of memory (`crate::memory`), with the lobby on screen
/// or a game: what a tile or a row shows stays, and what is still on its way.
/// A band shows its picture only once it is here, so this runs after
/// [`load_art`] has laid in what arrived.
pub(super) fn let_go(
    mut asked: MessageReader<crate::memory::LetGo>,
    assets: Option<Res<AssetServer>>,
    mut art: ResMut<ArtCache>,
    mut rows: ResMut<Cache>,
) {
    if asked.read().count() == 0 {
        return;
    }
    let coming = |picture: &Handle<Image>| {
        let assets = assets.as_deref();
        assets.is_some_and(|assets| assets.load_state(picture).is_loading())
    };
    let kept = |picture: &Handle<Image>| crate::memory::shown(picture) || coming(picture);
    art.let_go(kept);
    rows.let_go(kept);
}

/// Fades a first showing in over a quarter second.
pub(super) fn fade_art(
    mut commands: Commands,
    time: Res<Time>,
    mut fading: Query<(Entity, &ArtFade, &mut ImageNode)>,
) {
    for (entity, fade, mut image) in &mut fading {
        image.color = Color::WHITE.with_alpha(fade.alpha(time.elapsed()));
        if time.elapsed() >= fade.0 {
            commands.entity(entity).try_remove::<ArtFade>();
        }
    }
}

const ARTISTS_FILE: &str = "artists.json";

pub(super) mod artists;
pub(super) mod palette;

/// Reads cached `scryfall_id -> artist` credits from disk.
pub(crate) fn cached_artists() -> BTreeMap<String, String> {
    crate::settings::store::read_named(ARTISTS_FILE)
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Queues every deck's picture once a deck list lands (§10 #5: the shelf
/// and Play's hero are a press away from it), and resolves any missing
/// artist credit from the local cache or Scryfall so `art_crop` + `Illustrator`
/// can be shown (`docs/legal/images.md` §3).
pub(super) fn prefetch_art(
    mut state: ResMut<LobbyState>,
    mut cache: ResMut<ArtCache>,
    mut portraits: Local<super::central::decks::portraits::Backfill>,
    mut wanted: Local<super::central::decks::wanted::Wanted>,
    time: Option<Res<Time<Real>>>,
    mut asked: Local<Vec<String>>,
    mut artists: ResMut<artists::Lookup>,
) {
    portraits.poll(&mut state);
    let now = time.map_or(0.0, |time| time.elapsed_secs_f64());
    wanted.poll(&state, &portraits, now);
    artists.poll(&mut state);
    if !state.is_changed() {
        return;
    }
    let lobby = &state.lobby;
    if lobby.offline() {
        // Only the visible bands in `load_art` should ask for pictures.
        return;
    }
    let urls: Vec<String> = lobby
        .decks()
        .iter()
        .filter_map(baylee_client_core::lobby::DeckSummary::art)
        .chain(
            lobby
                .library()
                .house
                .iter()
                .filter_map(baylee_client_core::lobby::library::HouseDeck::art),
        )
        .map(|art| art.url)
        .collect();
    if *asked == urls {
        return;
    }
    cache.prefetch(urls.iter().map(String::as_str));
    *asked = urls;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Offline only what is on screen may be asked for.
    #[test]
    fn an_offline_lobby_fetches_no_picture_ahead() {
        use baylee_client_core::lobby::{DeckSummary, LobbyEvent};
        let deck = DeckSummary {
            id: "starter".into(),
            name: "Starter".into(),
            cards: 60,
            signature: Some(baylee_core::deckdigest::Leader {
                name: "Forest".into(),
                scryfall_id: "01958c3a-6c00-7000-8000-000000000001".into(),
                artist: "Artist".into(),
                ..default()
            }),
            ..default()
        };
        let url = deck.art().unwrap().url;
        for offline in [false, true] {
            let mut app = crate::lobby::tests::headless();
            if offline {
                let mut state = app.world_mut().resource_mut::<LobbyState>();
                let _ = state.lobby.play_offline();
            } else {
                crate::lobby::tests::stocked(&mut app);
            }
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.apply(LobbyEvent::Decks(vec![deck.clone()]));
            app.world_mut().run_system_cached(prefetch_art).unwrap();
            let cache = app.world().resource::<ArtCache>();
            let asked = cache.queued.iter().any(|u| *u == url) || cache.images.contains_key(&url);
            assert_eq!(asked, !offline);
        }
    }

    /// A picture shown once comes back in place before the first layout.
    #[test]
    fn a_rebuilt_band_has_its_seen_picture_before_layout() {
        let mut world = World::new();
        world.init_resource::<ArtCache>();
        let handle = Handle::<Image>::default();
        {
            let mut cache = world.resource_mut::<ArtCache>();
            cache.remember("u", handle.clone());
            cache.seen.insert("u".into(), ArtFade(Duration::ZERO));
        }
        let id = art_band(&mut world.commands(), "u", px(82), px(60));
        world.flush();
        assert_eq!(world.entity(id).get::<ImageNode>().unwrap().image, handle);
        // One never shown is not laid in yet: it fades in when it loads.
        let fresh = art_band(&mut world.commands(), "v", px(82), px(60));
        world.flush();
        assert!(world.entity(fresh).get::<ImageNode>().is_none());
    }

    #[test]
    fn a_rebuild_keeps_the_same_art_fade_in_progress() {
        let mut world = World::new();
        world.init_resource::<ArtCache>();
        let mut time = Time::<()>::default();
        time.advance_by(ART_FADE / 2);
        world.insert_resource(time);
        {
            let mut cache = world.resource_mut::<ArtCache>();
            cache.remember("u", Handle::default());
            cache.seen.insert("u".into(), ArtFade(ART_FADE));
        }
        let band = art_band(&mut world.commands(), "u", px(82), px(60));
        world.flush();
        let alpha = world.get::<ImageNode>(band).unwrap().color.alpha();
        assert!((alpha - 0.5).abs() < 0.001);
        assert_eq!(world.get::<ArtFade>(band).unwrap().0, ART_FADE);
    }

    /// The cache holds its bound and drops the oldest first.
    #[test]
    fn the_art_cache_drops_the_oldest_past_its_bound() {
        let mut cache = ArtCache::default();
        for i in 0..=ART_CACHED {
            cache.remember(&i.to_string(), Handle::default());
        }
        assert!(!cache.holds("0"));
        assert!(cache.holds("1"));
        assert!(cache.holds(&ART_CACHED.to_string()));
        cache.prefetch(["1", "new", "new"]);
        assert_eq!(
            cache.queued.len(),
            1,
            "held and repeated ones are not queued"
        );
    }

    fn remember(world: &mut World, url: &str, picture: &Handle<Image>) {
        let mut art = world.resource_mut::<ArtCache>();
        art.remember(url, picture.clone());
        art.seen.insert(url.into(), ArtFade(Duration::ZERO));
        let mut rows = world.resource_mut::<Cache>();
        rows.images.insert(url.into(), picture.clone());
        rows.order.push_back(url.into());
    }

    fn remembered(world: &World) -> [Vec<&str>; 4] {
        let (art, rows) = (world.resource::<ArtCache>(), world.resource::<Cache>());
        [
            art.images.keys().map(String::as_str).collect(),
            art.order.iter().map(String::as_str).collect(),
            rows.images.keys().map(String::as_str).collect(),
            rows.order.iter().map(String::as_str).collect(),
        ]
    }

    /// The lobby is not on screen then, and it is when the system is likeliest
    /// to run short. What is still shown, over the table say, stays.
    #[test]
    fn a_warning_during_a_game_frees_the_lobbys_pictures() {
        use crate::lobby::tests::{headless, phase};
        let mut app = headless();
        phase(&mut app, crate::DuelPhase::Playing);
        let mut images = Assets::<Image>::default();
        let shown = images.add(Image::default());
        remember(app.world_mut(), "shown", &shown);
        let art = images.add(Image::default());
        app.world_mut()
            .resource_mut::<ArtCache>()
            .remember("gone", art);
        let row = images.add(Image::default());
        let mut rows = app.world_mut().resource_mut::<Cache>();
        rows.images.insert("gone".into(), row);
        rows.order.push_back("gone".into());
        app.world_mut()
            .resource_mut::<ArtCache>()
            .prefetch(["later"]);

        app.world_mut().write_message(crate::memory::LetGo);
        app.update();
        assert_eq!(remembered(app.world()), [["shown"]; 4].map(Vec::from));
        assert!(app.world().resource::<ArtCache>().queued.is_empty());
    }

    /// The load itself holds the picture until it is over. From then until
    /// the server has heard of it only the cache does, and to drop it would
    /// be to ask for it twice.
    #[test]
    fn a_picture_on_its_way_is_not_let_go() {
        use bevy::ecs::system::RunSystemOnce as _;
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_resource::<ArtCache>()
            .init_resource::<Cache>()
            .add_message::<crate::memory::LetGo>();
        let world = app.world_mut();
        let coming = world.resource::<AssetServer>().load("coming.png");
        world.resource_mut::<ArtCache>().remember("coming", coming);
        // There is no such file, which is found out soon, and told to the
        // server's own system, which never runs here.
        let until = std::time::Instant::now() + Duration::from_secs(20);
        while crate::memory::shown(&world.resource::<ArtCache>().images["coming"]) {
            assert!(std::time::Instant::now() < until, "it is still loading");
            std::thread::sleep(Duration::from_millis(1));
        }
        let here = world.resource_mut::<Assets<Image>>().add(Image::default());
        world.resource_mut::<ArtCache>().remember("here", here);
        world.write_message(crate::memory::LetGo);
        world.run_system_once(let_go).expect("it runs");
        assert!(world.resource::<ArtCache>().holds("coming"));
        assert!(!world.resource::<ArtCache>().holds("here"));
    }

    #[test]
    fn a_remounted_thumbnail_has_its_cached_image_before_layout() {
        let mut world = World::new();
        world.init_resource::<Cache>();
        let handle = Handle::<Image>::default();
        world
            .resource_mut::<Cache>()
            .images
            .insert("test/small/art".into(), handle.clone());
        let id = spawn(
            &mut world.commands(),
            &HoverCard {
                url: Some("test/normal/art".into()),
                back_url: None,
                finish: default(),
                index: None,
                waiting: None,
            },
        );
        world.flush();
        assert_eq!(world.entity(id).get::<ImageNode>().unwrap().image, handle);
    }

    /// Special finishes need their material just as early as plain rows need
    /// their image: waiting for the visibility-driven loader leaves one blank
    /// frame when the retained deck body remounts every visible row.
    #[test]
    fn a_remounted_special_finish_has_its_cached_material_before_layout() {
        for finish in [
            baylee_client_core::images::FinishTreatment::Foil,
            baylee_client_core::images::FinishTreatment::Etched,
        ] {
            let mut world = World::new();
            world.init_resource::<Cache>();
            world.init_resource::<crate::cardmat::UiCardMaterials>();
            world.init_resource::<Assets<crate::cardmat::CardUiMaterial>>();
            let handle = Handle::<Image>::default();
            world
                .resource_mut::<Cache>()
                .images
                .insert("test/small/art".into(), handle.clone());
            let material = world.resource_scope(
                |world, mut materials: Mut<crate::cardmat::UiCardMaterials>| {
                    let mut assets = world.resource_mut::<Assets<crate::cardmat::CardUiMaterial>>();
                    materials.preview("test/small/art", finish, handle, &mut assets)
                },
            );
            let id = spawn(
                &mut world.commands(),
                &HoverCard {
                    url: Some("test/normal/art".into()),
                    back_url: None,
                    finish,
                    index: None,
                    waiting: None,
                },
            );
            world.flush();
            let shown = world
                .entity(id)
                .get::<MaterialNode<crate::cardmat::CardUiMaterial>>()
                .expect("the warm special finish is mounted immediately");
            assert_eq!(shown.0, material);
        }
    }
}
