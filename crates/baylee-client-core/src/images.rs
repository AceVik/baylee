//! Card image resolution and cache accounting — policy only, no I/O.
//!
//! # Why this is a separate, I/O-free layer
//!
//! Card art is by far the largest thing a client holds. A commander table with
//! eight seats can easily show 300 permanents; at full card resolution that is
//! several hundred megabytes of decoded texture, which no browser tab and no
//! phone will survive. The rules that keep it bounded — which resolution a
//! card gets, when a texture may be dropped — are decisions, not plumbing, so
//! they live here where they can be tested without a network or a GPU.
//!
//! The renderer asks this module *what* it needs and *what it may drop*; the
//! transport layer does the fetching.

use baylee_core::ids::{CardIndex, PrintRef};
use baylee_view::{Finish, GameStatic, PrintEntry};
use std::collections::HashMap;

/// Which rendition of a card image is wanted.
///
/// The distinction is the client's main memory lever: board cards are drawn at
/// a few hundred pixels and never need more.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ArtSize {
    /// 146×204 — board, hand, and grouped stacks. The default everywhere.
    Small,
    /// 488×680 — the focused card, the stack, and hover previews.
    Normal,
    /// 626×457 crop of the illustration only, for wide summary banners.
    ArtCrop,
}

impl ArtSize {
    /// The path segment Scryfall serves this size under.
    #[must_use]
    pub const fn path_segment(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Normal => "normal",
            Self::ArtCrop => "art_crop",
        }
    }

    /// Pixel dimensions Scryfall guarantees for this size.
    #[must_use]
    pub const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Small => (146, 204),
            Self::Normal => (488, 680),
            Self::ArtCrop => (626, 457),
        }
    }

    /// Decoded RGBA footprint in bytes.
    ///
    /// Budgeting against the *decoded* size rather than the download size is
    /// the whole point: a 40 KB JPEG still costs 1.3 MB of VRAM once uploaded.
    #[must_use]
    pub const fn decoded_bytes(self) -> usize {
        let (w, h) = self.dimensions();
        (w as usize) * (h as usize) * 4
    }
}

/// Which face of a double-faced card.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Face {
    /// The front face; also the only face of a single-faced card.
    Front,
    /// The back face of a transforming or modal double-faced card.
    Back,
}

impl Face {
    /// Maps the engine's face index onto a Scryfall face.
    #[must_use]
    pub const fn from_index(index: u8) -> Self {
        if index == 0 { Self::Front } else { Self::Back }
    }

    /// The path segment Scryfall serves this face under.
    #[must_use]
    pub const fn path_segment(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Back => "back",
        }
    }

    /// The picture a card shows with rules face `face` up.
    ///
    /// The engine's face index is a *rules* face, and only a card printed on
    /// both sides keeps its second one on Scryfall's `back` shelf. An
    /// Adventure cast as its Adventure, a split card cast as its right half,
    /// a prepared spell or a flipped Kamigawa card are face 1 and still one
    /// piece of cardboard with one picture: [`Face::from_index`] sent each of
    /// them to `back`, which answers 404, and the stack drew a spell with no
    /// picture at all (owner, 13.10.2026). `printed_twice` is whether the
    /// card's printing has a second picture (`baylee_cards::sides`).
    #[must_use]
    pub const fn shown(face: u8, printed_twice: bool) -> Self {
        if printed_twice {
            Self::from_index(face)
        } else {
            Self::Front
        }
    }

    /// [`Face::shown`] for `card`, asked of the table the client installed
    /// with [`know_second_pictures`]. Before it is installed — a headless
    /// test of this crate, which links no card pool — the index decides, as
    /// it always did.
    #[must_use]
    pub fn of_card(card: CardIndex, face: u8) -> Self {
        match SECOND_PICTURES.get() {
            Some(printed_twice) => Self::shown(face, printed_twice(card)),
            None => Self::from_index(face),
        }
    }
}

/// Which cards' printings carry a second picture, as the client's card pool
/// answers it.
///
/// Process-wide, for [`ART_BASE`]'s reason: every place that turns a card
/// into a picture needs it, a dozen of them hold nothing but the card, and
/// the answer is one fixed table compiled into the client. This crate does
/// not link the pool, so the client hands its table over once.
static SECOND_PICTURES: std::sync::OnceLock<fn(CardIndex) -> bool> = std::sync::OnceLock::new();

/// Installs the client pool's answer to "does this card print a second
/// picture" (`baylee_cards::sides::has_back_image`). The first call wins,
/// and every later one names the same function.
pub fn know_second_pictures(printed_twice: fn(CardIndex) -> bool) {
    let _ = SECOND_PICTURES.set(printed_twice);
}

/// What a picture belongs to.
///
/// Almost everything on the table is a printing, and a printing is an index
/// into the game's print table. A token is the exception and has to be: it is
/// not in anybody's deck, so there is no printing to point at — the engine
/// stamps it with the id of the token definition that made it
/// (`baylee_view::PublicObject::token`) and that number is the whole handle.
///
/// Both live in one key so a token's picture goes through the same cache, the
/// same budget and the same eviction as every other, rather than growing a
/// second half-implemented path beside them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ImageSource {
    /// A printing in the game's print table.
    Print(PrintRef),
    /// A token, by its stable id in the compiled card registry's token list.
    Token(u16),
    /// A card in the compiled registry, by its rules index.
    ///
    /// The one source that names no *printing*, and it is what a copy wears.
    /// A permanent copying another card keeps its own cardboard — a Clone is
    /// a Clone in every zone it visits — so the print the view carries is the
    /// wrong picture for it, and a token that copies a card has no print at
    /// all. What both have is a projected name, and the registry answers what
    /// card wears it. A copy takes the copiable values of what it copies
    /// (CR 707.2), and a printing is not among them: CR 109.3 lists an
    /// object's characteristics and neither art nor artist is one. So the
    /// reference printing codegen recorded is as true a Llanowar Elves as
    /// any other, and there is no right answer here to get wrong.
    ///
    /// Like [`Self::Token`], it needs the registry to become a URL, which is
    /// why [`resolve`] is handed the lookup instead of linking it.
    Card(baylee_core::ids::CardIndex),
    /// A rules emblem (CR 114), keyed by the source card that created it.
    ///
    /// Resolves to the card's printed emblem art when recorded, falling back
    /// to the source card's own art so an emblem never draws as a blank box.
    Emblem(baylee_core::ids::CardIndex),
    /// The printed back every card in the game shares.
    ///
    /// It carries nothing because there is nothing to carry: one back, one
    /// picture, drawn for every library, every face-down permanent and every
    /// card this seat is not entitled to see.
    Back,
}

/// A compact, copyable cache key.
///
/// Deliberately not string-keyed: a table holds thousands of these and a
/// `String` per key would cost more than some of the images. The print table
/// in [`GameStatic`] turns it back into a URL when one is actually needed.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ImageKey {
    /// What the picture belongs to.
    pub source: ImageSource,
    /// Which face.
    pub face: Face,
    /// Which rendition.
    pub size: ArtSize,
}

impl ImageKey {
    /// Builds a key for a card face at a size.
    #[must_use]
    pub const fn new(print: PrintRef, face_index: u8, size: ArtSize) -> Self {
        Self {
            source: ImageSource::Print(print),
            face: Face::from_index(face_index),
            size,
        }
    }

    /// Builds a key for the picture of a card the view names, with the face
    /// it shows: [`Face::of_card`], so a rules face that is not a second
    /// picture is drawn from the front.
    #[must_use]
    pub fn of(card: baylee_view::CardIdentity, size: ArtSize) -> Self {
        Self {
            source: ImageSource::Print(card.print),
            face: Face::of_card(card.index, card.face),
            size,
        }
    }

    /// Builds a key for a token's picture at a size.
    ///
    /// Always the front: a token has one side.
    #[must_use]
    pub const fn token(id: u16, size: ArtSize) -> Self {
        Self {
            source: ImageSource::Token(id),
            face: Face::Front,
            size,
        }
    }

    /// Builds a key for a registry card's picture at a size.
    ///
    /// The face is the one the *name* was found on: a copy of a transformed
    /// permanent takes the name of the face that is up, so a lookup that
    /// answered only an index would draw the front of a card the table is
    /// showing the back of.
    #[must_use]
    pub fn card(index: CardIndex, face_index: u8, size: ArtSize) -> Self {
        Self {
            source: ImageSource::Card(index),
            face: Face::of_card(index, face_index),
            size,
        }
    }

    /// Builds a key for a rules emblem's picture at a size.
    ///
    /// Always the front: an emblem has one side.
    #[must_use]
    pub const fn emblem(index: CardIndex, size: ArtSize) -> Self {
        Self {
            source: ImageSource::Emblem(index),
            face: Face::Front,
            size,
        }
    }

    /// Builds a key for the printed card back.
    ///
    /// Always the front: the back of a card has no back of its own.
    #[must_use]
    pub const fn card_back(size: ArtSize) -> Self {
        Self {
            source: ImageSource::Back,
            face: Face::Front,
            size,
        }
    }

    /// The printing this key names, if it names one.
    ///
    /// A token answers `None`, which is the right answer to every question
    /// the print table can be asked about it — its finish, whether this seat
    /// has earned it, whether it is worth preloading. A token is public, has
    /// no finish and is in no deck. So is the back, for the same three
    /// reasons.
    #[must_use]
    pub const fn printing(self) -> Option<PrintRef> {
        match self.source {
            ImageSource::Print(print) => Some(print),
            ImageSource::Token(_)
            | ImageSource::Card(_)
            | ImageSource::Emblem(_)
            | ImageSource::Back => None,
        }
    }

    /// The same card at a different size — used when a card gains focus and
    /// its low-resolution texture must be upgraded.
    #[must_use]
    pub const fn at(self, size: ArtSize) -> Self {
        Self { size, ..self }
    }
}

/// How a printing should be tinted or overlaid once its art is drawn.
///
/// Finish is a *treatment*, not a different image: Scryfall serves one file per
/// printing, and foiling is a shader pass on top. Modelling it separately stops
/// the cache from storing the same bytes twice for a foil and a non-foil copy.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum FinishTreatment {
    /// No overlay.
    #[default]
    Plain,
    /// Animated rainbow sheen.
    Foil,
    /// Etched foil: a duller, engraved sheen.
    Etched,
    /// Cosmetic holographic treatment.
    Holographic,
    /// Cosmetic glitter treatment.
    Glitter,
    /// Cosmetic galaxy treatment.
    Galaxy,
}

impl From<Finish> for FinishTreatment {
    fn from(f: Finish) -> Self {
        match f {
            Finish::Normal => Self::Plain,
            Finish::Foil => Self::Foil,
            Finish::Etched => Self::Etched,
            Finish::Holographic => Self::Holographic,
            Finish::Glitter => Self::Glitter,
            Finish::Galaxy => Self::Galaxy,
        }
    }
}

/// Everything the renderer needs to display one card image.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ImageRequest {
    /// Cache key.
    pub key: ImageKey,
    /// Absolute URL to fetch.
    pub url: String,
    /// Overlay treatment for this printing.
    pub treatment: FinishTreatment,
}

/// Base URL of the Scryfall image CDN.
///
/// Images are served straight from the CDN by printing id, so a client never
/// has to call the Scryfall API to render a board — which also means no rate
/// limit applies to gameplay.
pub const SCRYFALL_CDN: &str = "https://cards.scryfall.io";

/// Base URL of the shelf Scryfall keeps *card backs* on.
///
/// A second host rather than a face of some printing, because that is what it
/// is: the back is one picture belonging to no card in particular, and
/// Scryfall serves it with no face segment in the path.
pub const SCRYFALL_BACKS_CDN: &str = "https://backs.scryfall.io";

/// Base URL of Scryfall's API, which a client asks for a card's printings
/// and localized text when no gateway catalog answers.
///
/// Beside the two image hosts because a browser page has to be allowed all
/// three by name (`scripts/server/play.caddy`'s `connect-src`, held to these
/// constants by `tests/play_caddy.rs`).
pub const SCRYFALL_API: &str = "https://api.scryfall.com";

/// Scryfall's own site: a link a player opens in their browser from the front
/// door's colophon and the About sheet. Named here with the hosts, and never
/// one of them: nothing is fetched from it, so no `connect-src` lists it.
pub const SCRYFALL_SITE: &str = "https://scryfall.com";

/// Scryfall's id for the printed Magic card back.
///
/// The one their API hands back as `card_back_id` for every ordinary card.
/// Drawing the real thing rather than something of ours is deliberate:
/// `docs/legal/images.md` §3 lets this client *fetch and cache* card
/// images and commit none of them, and a back that has to be fetched to be
/// seen is a back that is never in the repository.
pub const CARD_BACK_ID: &str = "0aeebaf5-8c7d-4636-9e82-8c27447861f7";

/// The name the back's shelf goes by in the *mirror's* paths.
///
/// The gateway's route is `/art/{size}/{face}/{a}/{b}/{id}.jpg`, and a back
/// has no face to put in the middle — so the middle says which shelf instead.
/// Not one of [`Face`]'s two spellings on purpose: `back` there is the second
/// side of a double-faced card, which is a printing like any other and comes
/// off the ordinary shelf.
pub const BACKS_SEGMENT: &str = "backs";

/// Where card art is actually fetched from, when it is not the CDN.
///
/// A process-wide setting rather than a parameter, and deliberately: the two
/// dozen places that turn a printing into a picture include pure helpers in the
/// deck builder and the lobby preview that have no resource to read and no
/// business knowing where bytes come from. This is configuration — one value,
/// updated on gateway selection, read everywhere — and threading it through every
/// one of those signatures would spread the knowledge rather than contain it.
static ART_BASE: std::sync::RwLock<Option<std::sync::Arc<str>>> = std::sync::RwLock::new(None);

/// Points card art at a gateway's mirror instead of the CDN.
///
/// Called when `GET /auth/config` says the gateway mirrors art. A gateway
/// with the mirror switched off answers 404 for every printing, so this must be
/// told rather than assumed — a client that guessed wrong would draw a whole
/// table of constructed faces.
pub fn use_art_base(base: String) {
    if let Ok(mut current) = ART_BASE.write() {
        *current = Some(base.into());
    }
}

/// The base in force. The CDN until [`use_art_base`] says otherwise, and
/// always the CDN in a browser (see [`base_in_force`]).
#[must_use]
pub fn art_base() -> std::sync::Arc<str> {
    base_in_force(
        cfg!(target_arch = "wasm32"),
        ART_BASE.read().ok().and_then(|base| base.clone()),
    )
}

/// The base a client uses: the mirror it was told of, or the CDN.
///
/// A browser always takes the CDN, because bevy's web reader sends no header
/// and the mirror serves only a session (#273); Scryfall's image hosts have no
/// rate limit, and the browser's cache covers the repeats.
fn base_in_force(browser: bool, told: Option<std::sync::Arc<str>>) -> std::sync::Arc<str> {
    match told {
        Some(mirror) if !browser => mirror,
        _ => SCRYFALL_CDN.into(),
    }
}

/// Clear a previous gateway's mirror when the selected server changes.
pub fn reset_art_base() {
    if let Ok(mut current) = ART_BASE.write() {
        *current = None;
    }
}

/// What a picture's URL says is drawn, whichever host serves it: its path
/// below its base. The disk cache files a picture under this, so a picture
/// fetched from the CDN is the one a draw reads under a mirror's address.
///
/// The two shapes are one but for the back, which the mirror's route gives a
/// middle segment and Scryfall's own host does not ([`back_url_at`]): the
/// CDN's is said in the mirror's shape, so both name one file. A URL under
/// neither base is its own name.
#[must_use]
pub fn art_path<'a>(url: &'a str, base: &str) -> std::borrow::Cow<'a, str> {
    let below = |root: &str| {
        url.strip_prefix(root.trim_end_matches('/'))
            .filter(|rest| rest.starts_with('/'))
    };
    if let Some((size, shelf)) =
        below(SCRYFALL_BACKS_CDN).and_then(|rest| rest.trim_start_matches('/').split_once('/'))
    {
        return format!("/{size}/{BACKS_SEGMENT}/{shelf}").into();
    }
    below(SCRYFALL_CDN)
        .or_else(|| below(base))
        .unwrap_or(url)
        .into()
}

/// The art base for a gateway, from the URL the client already talks to it on.
///
/// `docs/protocol/catalog.md` §"Card art (GET /art/…)" is the shape; the
/// gateway route is a mirror of the CDN's own path, so nothing below this
/// line changes.
#[must_use]
pub fn gateway_art_base(gateway: &str) -> String {
    format!("{}/art", gateway.trim_end_matches('/'))
}

/// Builds the CDN URL for a printing.
///
/// Returns `None` when the printing id is not a plausible Scryfall id; the
/// caller renders a card back rather than issuing a request that will 404.
#[must_use]
pub fn image_url(entry: &PrintEntry, face: Face, size: ArtSize) -> Option<String> {
    image_url_at(&art_base(), entry, face, size)
}

/// The same, against a named base.
///
/// Split out so a test can name the base instead of setting the process-wide
/// one, which would otherwise leak into every other test in the
/// binary.
#[must_use]
pub fn image_url_at(base: &str, entry: &PrintEntry, face: Face, size: ArtSize) -> Option<String> {
    art_url_at(base, entry.scryfall_id.as_str(), face, size)
}

/// The URL for a bare Scryfall id.
///
/// The half of [`image_url_at`] that has nothing to do with the print table,
/// split out because a token has no [`PrintEntry`] and needs exactly this —
/// and because a token's picture is served from the same shelf as a card's,
/// which is the reason none of the transport below had to learn about tokens.
#[must_use]
pub fn art_url_at(base: &str, id: &str, face: Face, size: ArtSize) -> Option<String> {
    // Scryfall shards by the first two characters of the id.
    let mut chars = id.chars();
    let a = chars.next()?;
    let b = chars.next()?;
    // An id comes from a gateway, and what is built here goes on to an asset
    // loader that panics on a path it cannot parse: a `#` and a `://` in the
    // wrong place are enough. Only a UUID's own characters reach it.
    if id.len() != 36 || !id.bytes().all(|c| c == b'-' || c.is_ascii_hexdigit()) {
        return None;
    }
    // The nil UUID is well-formed and always wrong: it is what a preset carries
    // when it has no real print table, and every card in such a game shares it.
    // Letting it through costs one guaranteed 404 per card on the board.
    if id.chars().all(|c| c == '0' || c == '-') {
        return None;
    }
    Some(format!(
        "{base}/{}/{}/{a}/{b}/{id}.jpg",
        size.path_segment(),
        face.path_segment()
    ))
}

/// The URL of the printed card back, against the base in force.
#[must_use]
pub fn back_url(size: ArtSize) -> String {
    back_url_at(&art_base(), size)
}

/// The same, against a named base.
///
/// The two shapes differ, and they have to: Scryfall keeps backs on their own
/// host with no face segment, while the gateway's mirror is one route whose
/// middle segment names the shelf ([`BACKS_SEGMENT`]). Everything else — the
/// size, the two sharded directories, the `.jpg` — is identical, so a mirror
/// stores the back beside the printings rather than in a scheme of its own.
#[must_use]
pub fn back_url_at(base: &str, size: ArtSize) -> String {
    let id = CARD_BACK_ID;
    let (a, b) = (&id[..1], &id[1..2]);
    let size = size.path_segment();
    if base == SCRYFALL_CDN {
        format!("{SCRYFALL_BACKS_CDN}/{size}/{a}/{b}/{id}.jpg")
    } else {
        format!("{base}/{size}/{BACKS_SEGMENT}/{a}/{b}/{id}.jpg")
    }
}

/// Resolves a key against the game's print table into a fetchable request.
///
/// `token_art` answers a token id with the Scryfall id of the printed token
/// card whose picture it wears. It is a parameter rather than a lookup made
/// here because that table lives in the compiled card registry, which this
/// crate deliberately does not link (the same seam
/// `baylee_client_core::manaplan` and `manasources` are split along) — and a
/// parameter rather than a process-wide cell because a cell set on one path
/// and quietly missing on the others is what entry 2 of
/// `docs/dev/observed-faults.md` already is.
///
/// `card_art` is the same seam for [`ImageSource::Card`], which is what a
/// copy wears: a registry index rather than a printing. Two closures rather
/// than one because the two ids are different things and a caller that could
/// only supply one of them would be a caller drawing half the table.
#[must_use]
pub fn resolve(
    statics: &GameStatic,
    key: ImageKey,
    token_art: impl Fn(u16) -> Option<&'static str>,
    card_art: impl Fn(baylee_core::ids::CardIndex) -> Option<&'static str>,
) -> Option<ImageRequest> {
    resolve_with_emblems(statics, key, token_art, card_art, |_| None)
}

/// [`resolve`], also resolving [`ImageSource::Emblem`] through `emblem_art`
/// before falling back to `card_art`.
#[must_use]
pub fn resolve_with_emblems(
    statics: &GameStatic,
    key: ImageKey,
    token_art: impl Fn(u16) -> Option<&'static str>,
    card_art: impl Fn(baylee_core::ids::CardIndex) -> Option<&'static str>,
    emblem_art: impl Fn(baylee_core::ids::CardIndex) -> Option<&'static str>,
) -> Option<ImageRequest> {
    match key.source {
        ImageSource::Print(print) => {
            let entry = statics.print(print)?;
            Some(ImageRequest {
                key,
                url: image_url(entry, key.face, key.size)?,
                treatment: entry.finish.into(),
            })
        }
        // A token is not a piece of cardboard anybody opened, so it has no
        // finish: it is drawn plain however the deck it came out of was
        // printed.
        ImageSource::Token(id) => Some(ImageRequest {
            key,
            url: art_url_at(&art_base(), token_art(id)?, key.face, key.size)?,
            treatment: FinishTreatment::Plain,
        }),
        // A copy is drawn as the card it copies and never as a printing, so
        // there is no finish to read: the cardboard on the table is the
        // copy's own, and wearing its foil over another card's picture would
        // be saying something true about neither.
        ImageSource::Card(index) => Some(ImageRequest {
            key,
            url: art_url_at(&art_base(), card_art(index)?, key.face, key.size)?,
            treatment: FinishTreatment::Plain,
        }),
        // An emblem wears its printed emblem card when one is known, and falls
        // back to the source card's art otherwise.
        ImageSource::Emblem(index) => {
            let scryfall_id = emblem_art(index).or_else(|| card_art(index))?;
            Some(ImageRequest {
                key,
                url: art_url_at(&art_base(), scryfall_id, key.face, key.size)?,
                treatment: FinishTreatment::Plain,
            })
        }
        // The back needs no table to be looked up in and can never fail to
        // resolve: it is one known id, and the only card in the game that is
        // the same picture for everybody.
        ImageSource::Back => Some(ImageRequest {
            key,
            url: back_url(key.size),
            treatment: FinishTreatment::Plain,
        }),
    }
}

// ------------------------------------------------------------------- budget

/// Default texture budget for a desktop client.
pub const DESKTOP_BUDGET_BYTES: usize = 256 * 1024 * 1024;
/// Default texture budget for a browser or mobile client, where the whole tab
/// may be capped well below a native process.
pub const MOBILE_BUDGET_BYTES: usize = 96 * 1024 * 1024;

#[derive(Clone, Copy, Debug)]
struct Entry {
    bytes: usize,
    last_used: u64,
    pinned: bool,
}

/// A least-recently-used texture budget.
///
/// Tracks what the renderer holds and decides what to drop when the budget is
/// exceeded. It never owns pixels — the renderer owns those and acts on the
/// eviction list — which is what keeps this testable.
///
/// Eviction is deterministic: ties on last-use are broken by key, so two
/// clients in the same state make the same decision. That matters less for
/// correctness than for reproducing a memory bug from a report.
#[derive(Debug)]
pub struct TextureBudget {
    entries: HashMap<ImageKey, Entry>,
    budget: usize,
    used: usize,
    clock: u64,
}

impl TextureBudget {
    /// A budget holding at most `budget` bytes of decoded texture.
    #[must_use]
    pub fn new(budget: usize) -> Self {
        Self {
            entries: HashMap::new(),
            budget,
            used: 0,
            clock: 0,
        }
    }

    /// Bytes currently accounted for.
    #[must_use]
    pub const fn used(&self) -> usize {
        self.used
    }

    /// The configured budget.
    #[must_use]
    pub const fn budget(&self) -> usize {
        self.budget
    }

    /// How many textures are held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether a texture is already resident.
    #[must_use]
    pub fn contains(&self, key: ImageKey) -> bool {
        self.entries.contains_key(&key)
    }

    /// Marks a texture as used now, so it survives the next eviction.
    pub fn touch(&mut self, key: ImageKey) {
        self.clock += 1;
        let clock = self.clock;
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.last_used = clock;
        }
    }

    /// Marks every currently visible texture as used in one pass.
    pub fn touch_all(&mut self, keys: impl IntoIterator<Item = ImageKey>) {
        for key in keys {
            self.touch(key);
        }
    }

    /// Pins a texture so it is never evicted.
    ///
    /// Used for the card backs and the placeholder: evicting those would make
    /// the client flicker precisely when it is already under memory pressure.
    pub fn pin(&mut self, key: ImageKey) {
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.pinned = true;
        }
    }

    /// Records a newly decoded texture and returns everything that must be
    /// dropped to stay inside the budget, least-recently-used first.
    ///
    /// The newly inserted texture is never itself evicted — a client that just
    /// decoded an image is about to draw it.
    pub fn insert(&mut self, key: ImageKey) -> Vec<ImageKey> {
        self.clock += 1;
        let bytes = key.size.decoded_bytes();
        if let Some(existing) = self.entries.insert(
            key,
            Entry {
                bytes,
                last_used: self.clock,
                pinned: false,
            },
        ) {
            self.used -= existing.bytes;
        }
        self.used += bytes;
        self.evict_down_to(self.budget, Some(key))
    }

    /// Lets go of the least recently used until at most `keep` bytes are held,
    /// and returns what must be dropped. The budget stays what it was.
    pub fn shrink_to(&mut self, keep: usize) -> Vec<ImageKey> {
        self.evict_down_to(keep, None)
    }

    /// Drops a texture the renderer no longer holds.
    pub fn remove(&mut self, key: ImageKey) {
        if let Some(entry) = self.entries.remove(&key) {
            self.used -= entry.bytes;
        }
    }

    /// Everything currently held, for diagnostics.
    pub fn keys(&self) -> impl Iterator<Item = ImageKey> + '_ {
        self.entries.keys().copied()
    }

    fn evict_down_to(&mut self, most: usize, protect: Option<ImageKey>) -> Vec<ImageKey> {
        if self.used <= most {
            return Vec::new();
        }
        let mut candidates: Vec<(u64, ImageKey)> = self
            .entries
            .iter()
            .filter(|(k, e)| Some(**k) != protect && !e.pinned)
            .map(|(k, e)| (e.last_used, *k))
            .collect();
        // Oldest first; the key breaks ties so eviction is reproducible.
        candidates.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        let mut evicted = Vec::new();
        for (_, key) in candidates {
            if self.used <= most {
                break;
            }
            if let Some(entry) = self.entries.remove(&key) {
                self.used -= entry.bytes;
                evicted.push(key);
            }
        }
        evicted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    fn statics() -> GameStatic {
        GameStatic {
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 0,
            view_version: baylee_view::VIEW_VERSION,
            game_id: "g".into(),
            your_seat: PlayerId::new(0),
            seats: vec![],
            prints: vec![
                Some(PrintEntry {
                    scryfall_id: "f333ea01-124f-4125-87ab-609be40e774c".into(),
                    lang: "EN".into(),
                    finish: Finish::Normal,
                }),
                Some(PrintEntry {
                    scryfall_id: "1ed4c0bb-b710-44a1-b8bc-6bd11c27b8b8".into(),
                    lang: "DE".into(),
                    finish: Finish::Foil,
                }),
                Some(PrintEntry {
                    scryfall_id: "not-an-id".into(),
                    lang: "EN".into(),
                    finish: Finish::Normal,
                }),
            ],
        }
    }

    /// The token table a test that is not about tokens brings: empty.
    fn no_token_art(_: u16) -> Option<&'static str> {
        None
    }

    /// The registry a test that is not about copies brings: empty.
    fn no_card_art(_: baylee_core::ids::CardIndex) -> Option<&'static str> {
        None
    }

    fn key(print: u16, size: ArtSize) -> ImageKey {
        ImageKey::new(PrintRef::new(print), 0, size)
    }

    /// A rules face is a picture only on a card printed on both sides: face 1
    /// of an Adventure, a split card or a prepared spell is one piece of
    /// cardboard with one picture, and sending it to the `back` shelf was a
    /// certain 404. Both branches: the second face of a two-sided card does
    /// reach the back, and the first face never does.
    #[test]
    fn a_rules_face_is_the_back_picture_only_on_a_card_printed_twice() {
        assert_eq!(Face::shown(0, false), Face::Front);
        assert_eq!(Face::shown(1, false), Face::Front, "one picture, face 1");
        assert_eq!(Face::shown(0, true), Face::Front);
        assert_eq!(Face::shown(1, true), Face::Back, "a transform back");
    }

    #[test]
    fn url_follows_the_scryfall_cdn_sharding_scheme() {
        let s = statics();
        let req = resolve(&s, key(0, ArtSize::Small), no_token_art, no_card_art).expect("resolves");
        assert_eq!(
            req.url,
            "https://cards.scryfall.io/small/front/f/3/f333ea01-124f-4125-87ab-609be40e774c.jpg"
        );
        assert_eq!(req.treatment, FinishTreatment::Plain);
    }

    /// The gateway's `/art` route is a *mirror* of the CDN's path, so pointing
    /// the client at it changes the base and nothing else. `baylee-gateway`
    /// cannot see this crate and this crate cannot see it, so each side tests
    /// its half of the shape written down in `docs/protocol/catalog.md` §"Card
    /// art (GET /art/…)" — spelled out here rather than computed, because a
    /// test that rebuilt the string the same way the code does would agree
    /// with it however wrong both were. That is not hypothetical: the
    /// gateway's half lost the `.jpg` the first time it was written inline.
    #[test]
    fn a_gateway_mirror_changes_the_base_and_nothing_else() {
        let entry = PrintEntry {
            scryfall_id: "f333ea01-124f-4125-87ab-609be40e774c".into(),
            lang: "EN".into(),
            finish: Finish::Normal,
        };
        let base = gateway_art_base("http://127.0.0.1:28766");
        assert_eq!(base, "http://127.0.0.1:28766/art");
        assert_eq!(
            image_url_at(&base, &entry, Face::Front, ArtSize::Small).expect("resolves"),
            "http://127.0.0.1:28766/art/small/front/f/3/f333ea01-124f-4125-87ab-609be40e774c.jpg"
        );
        // A gateway URL a player typed with a trailing slash is the same
        // gateway, and a doubled separator is a different path to a router.
        assert_eq!(
            gateway_art_base("http://127.0.0.1:28766/"),
            "http://127.0.0.1:28766/art"
        );
        // Nothing set the process-wide base, so the default is still the CDN —
        // which is also what makes every other test in this file independent
        // of this one.
        assert_eq!(art_base().as_ref(), SCRYFALL_CDN);
    }

    /// A browser build takes art from Scryfall even when a gateway offers its
    /// mirror (#273): the mirror serves only a session, and a browser cannot
    /// show it one. Everywhere else the mirror, once told of, is used.
    #[test]
    fn a_browser_takes_art_from_scryfall_and_everything_else_from_the_mirror() {
        let mirror: std::sync::Arc<str> = gateway_art_base("http://127.0.0.1:28766").into();
        assert_eq!(
            base_in_force(true, Some(mirror.clone())).as_ref(),
            SCRYFALL_CDN
        );
        assert_eq!(base_in_force(true, None).as_ref(), SCRYFALL_CDN);
        assert_eq!(base_in_force(false, Some(mirror.clone())), mirror);
        assert_eq!(base_in_force(false, None).as_ref(), SCRYFALL_CDN);
        assert!(SCRYFALL_CDN.starts_with("https://cards.scryfall.io"));
    }

    /// The printed back comes off a shelf of its own, and both halves of the
    /// path are written out for the same reason the printing's are: a test
    /// that rebuilt the string the way the code does would agree with a wrong
    /// one. Scryfall's own shape has no face segment in it; the mirror's has
    /// the shelf's name where a face would be, because the gateway's route is
    /// one route and its middle segment has to say something.
    #[test]
    fn the_card_back_has_its_own_shelf_on_the_cdn_and_in_a_mirror() {
        assert_eq!(
            back_url_at(SCRYFALL_CDN, ArtSize::Normal),
            "https://backs.scryfall.io/normal/0/a/0aeebaf5-8c7d-4636-9e82-8c27447861f7.jpg"
        );
        assert_eq!(
            back_url_at(&gateway_art_base("http://127.0.0.1:28766"), ArtSize::Normal),
            "http://127.0.0.1:28766/art/normal/backs/0/a/\
             0aeebaf5-8c7d-4636-9e82-8c27447861f7.jpg"
        );
    }

    /// A picture has one name whichever host serves it, the printed back
    /// included, whose two shapes differ: the disk cache depends on it. Two
    /// sizes, faces or printings never share one.
    #[test]
    fn a_picture_is_named_alike_on_the_cdn_and_in_a_mirror() {
        let mirror = gateway_art_base("http://127.0.0.1:28766");
        let id = "f333ea01-124f-4125-87ab-609be40e774c";
        let other = "a333ea01-124f-4125-87ab-609be40e774c";
        let at = |base: &str, id, face, size| art_url_at(base, id, face, size).expect("a url");
        for size in [ArtSize::Small, ArtSize::Normal, ArtSize::ArtCrop] {
            for face in [Face::Front, Face::Back] {
                let (cdn, near) = (
                    at(SCRYFALL_CDN, id, face, size),
                    at(&mirror, id, face, size),
                );
                assert_eq!(art_path(&cdn, &mirror), art_path(&near, &mirror));
                assert_eq!(art_path(&cdn, SCRYFALL_CDN), art_path(&near, &mirror));
            }
            let (cdn, near) = (back_url_at(SCRYFALL_CDN, size), back_url_at(&mirror, size));
            assert_eq!(art_path(&cdn, SCRYFALL_CDN), art_path(&near, &mirror));
        }
        assert_eq!(
            art_path(&at(SCRYFALL_CDN, id, Face::Front, ArtSize::Small), &mirror),
            format!("/small/front/f/3/{id}.jpg")
        );
        let names: std::collections::BTreeSet<_> = [
            at(SCRYFALL_CDN, id, Face::Front, ArtSize::Small),
            at(SCRYFALL_CDN, id, Face::Front, ArtSize::Normal),
            at(SCRYFALL_CDN, id, Face::Back, ArtSize::Small),
            at(SCRYFALL_CDN, other, Face::Front, ArtSize::Small),
            back_url_at(SCRYFALL_CDN, ArtSize::Small),
        ]
        .iter()
        .map(|url| art_path(url, SCRYFALL_CDN).into_owned())
        .collect();
        assert_eq!(names.len(), 5);
        assert_eq!(
            art_path("https://elsewhere.example/x.jpg", &mirror),
            "https://elsewhere.example/x.jpg",
            "under neither base it is its own name"
        );
    }

    /// A back is nobody's printing, and asking the print table about one is
    /// the mistake worth making impossible: it has no finish to read, no seat
    /// has to earn it, and it resolves in a game whose print table is empty —
    /// which every game's is until the first `GameStatic` arrives.
    #[test]
    fn the_card_back_needs_no_print_table() {
        let key = ImageKey::card_back(ArtSize::Normal);
        assert_eq!(key.printing(), None);
        let empty = GameStatic {
            decision_secs: None,
            reconnect_secs: None,
            prints: vec![],
            ..statics()
        };
        let req = resolve(&empty, key, no_token_art, no_card_art).expect("resolves");
        assert_eq!(req.treatment, FinishTreatment::Plain);
        assert!(
            req.url
                .ends_with("0aeebaf5-8c7d-4636-9e82-8c27447861f7.jpg")
        );
    }

    #[test]
    fn back_faces_and_sizes_select_different_paths() {
        let s = statics();
        let back = ImageKey::new(PrintRef::new(0), 1, ArtSize::Normal);
        let req = resolve(&s, back, no_token_art, no_card_art).expect("resolves");
        assert!(req.url.contains("/normal/back/"));
    }

    #[test]
    fn finish_travels_as_a_treatment_not_a_separate_image() {
        let s = statics();
        let foil =
            resolve(&s, key(1, ArtSize::Small), no_token_art, no_card_art).expect("resolves");
        let plain =
            resolve(&s, key(0, ArtSize::Small), no_token_art, no_card_art).expect("resolves");
        assert_eq!(foil.treatment, FinishTreatment::Foil);
        // Same size and face, different printings: different files.
        assert_ne!(foil.url, plain.url);
    }

    /// An id reaches an asset loader that panics on a path it cannot parse,
    /// so a gateway's print table cannot put anything in one but a UUID.
    #[test]
    fn only_a_uuid_s_characters_become_a_url() {
        let at = |id| art_url_at("https://gw/art", id, Face::Front, ArtSize::Small);
        assert!(at("f333ea01-124f-4125-87ab-609be40e774c").is_some());
        for id in [
            "xx#://-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "f333ea01-124f-4125-87ab-609be40e774#",
            "f333ea01-124f-4125-87ab-609be40e77/c",
            "../../../../../../../../etc/passwd-aa",
            "urn:uuid:f333ea01-124f-4125-87ab-609be40e774c",
            "f333ea01-124f-4125-87ab-609be40e774",
            "",
        ] {
            assert_eq!(at(id), None, "{id}");
        }
    }

    #[test]
    fn the_nil_uuid_is_not_a_printing() {
        // A preset with no real print table carries `Uuid::nil()`, and every
        // card in the game points at it — so this is one 404 per card, not one
        // per game.
        let mut s = statics();
        s.prints.push(Some(PrintEntry {
            scryfall_id: "00000000-0000-0000-0000-000000000000".into(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }));
        let nil = key(3, ArtSize::Small);
        assert!(
            resolve(&s, nil, no_token_art, no_card_art).is_none(),
            "the renderer must draw a card back rather than fetch a certain 404"
        );
    }

    #[test]
    fn a_token_is_fetched_from_the_same_shelf_as_a_card() {
        // Nothing in the print table, and a picture all the same: the whole
        // point of a token key. Tokens used to resolve to nothing, so every
        // one of them was drawn as a flat coloured rectangle with its name
        // written across it.
        let s = statics();
        let key = ImageKey::token(9, ArtSize::Small);
        let req = resolve(
            &s,
            key,
            |id| (id == 9).then_some("2f40613b-1bde-4939-86ad-6bd40f9db0d6"),
            no_card_art,
        )
        .expect("resolves");
        assert_eq!(
            req.url,
            "https://cards.scryfall.io/small/front/2/f/2f40613b-1bde-4939-86ad-6bd40f9db0d6.jpg"
        );
        // A token is nobody's printing, so it is nobody's foil either.
        assert_eq!(req.treatment, FinishTreatment::Plain);
        assert_eq!(key.printing(), None, "a token names no printing");
    }

    #[test]
    fn a_token_with_no_picture_is_drawn_rather_than_fetched() {
        // The counter-test, and the reason `TokenDef::scryfall_id` may be
        // empty at all: a token nobody has chosen art for must fall back to
        // its own face, not issue a request built out of an empty id.
        let s = statics();
        assert!(
            resolve(
                &s,
                ImageKey::token(9, ArtSize::Small),
                |_| Some(""),
                no_card_art
            )
            .is_none()
        );
        assert!(
            resolve(
                &s,
                ImageKey::token(9, ArtSize::Small),
                no_token_art,
                no_card_art
            )
            .is_none()
        );
    }

    #[test]
    fn a_copy_wears_a_registry_card_and_never_a_printing() {
        // What a Clone-as-Llanowar-Elves needs and no other key can give it:
        // the picture of a card that is in nobody's deck at this table, so
        // the print table cannot name it and the token table does not know
        // it. The face travels, because a copy of a transformed permanent
        // takes the name the *back* is printed with.
        let s = statics();
        let idx = baylee_core::ids::CardIndex::new(714);
        let key = ImageKey::card(idx, 1, ArtSize::Small);
        let req = resolve(&s, key, no_token_art, |i| {
            (i == idx).then_some("2f40613b-1bde-4939-86ad-6bd40f9db0d6")
        })
        .expect("resolves");
        assert_eq!(
            req.url,
            "https://cards.scryfall.io/small/back/2/f/2f40613b-1bde-4939-86ad-6bd40f9db0d6.jpg"
        );
        // The cardboard on the table may well be a foil Clone. The picture
        // drawn over it is another card's, so it carries no finish at all.
        assert_eq!(req.treatment, FinishTreatment::Plain);
        assert_eq!(key.printing(), None, "a copy names no printing");
    }

    #[test]
    fn a_copy_of_a_card_the_registry_does_not_know_is_drawn_rather_than_fetched() {
        // The counter-test, and the case that actually happens: a projected
        // name the registry has no card for — a token some effect named
        // itself, a card outside this pool — must fall back to the drawn
        // face instead of building a request out of nothing.
        let s = statics();
        let key = ImageKey::card(baylee_core::ids::CardIndex::new(714), 0, ArtSize::Small);
        assert!(resolve(&s, key, no_token_art, no_card_art).is_none());
        assert!(resolve(&s, key, no_token_art, |_| Some("")).is_none());
    }
    #[test]
    fn an_implausible_printing_id_yields_no_request() {
        let s = statics();
        assert!(resolve(&s, key(2, ArtSize::Small), no_token_art, no_card_art).is_none());
        assert!(resolve(&s, key(99, ArtSize::Small), no_token_art, no_card_art).is_none());
    }

    #[test]
    fn small_art_is_an_order_of_magnitude_cheaper_than_full_size() {
        // The reason the board never requests `Normal`.
        assert!(ArtSize::Normal.decoded_bytes() > 10 * ArtSize::Small.decoded_bytes());
        assert_eq!(ArtSize::Small.decoded_bytes(), 146 * 204 * 4);
    }

    #[test]
    fn budget_evicts_least_recently_used_first() {
        // Room for exactly three small textures.
        let mut budget = TextureBudget::new(ArtSize::Small.decoded_bytes() * 3);
        for i in 0..3 {
            assert!(budget.insert(key(i, ArtSize::Small)).is_empty());
        }
        assert_eq!(budget.len(), 3);

        // Re-use the two newest, leaving print 0 as the coldest.
        budget.touch(key(1, ArtSize::Small));
        budget.touch(key(2, ArtSize::Small));

        let evicted = budget.insert(key(3, ArtSize::Small));
        assert_eq!(evicted, vec![key(0, ArtSize::Small)]);
        assert!(!budget.contains(key(0, ArtSize::Small)));
        assert!(budget.contains(key(3, ArtSize::Small)));
        assert!(budget.used() <= budget.budget());
    }

    #[test]
    fn a_freshly_inserted_texture_is_never_evicted_to_make_room_for_itself() {
        // Budget smaller than a single normal texture: the insert cannot fit,
        // but the renderer is about to draw it, so it must survive.
        let mut budget = TextureBudget::new(1);
        let k = key(0, ArtSize::Normal);
        budget.insert(k);
        assert!(budget.contains(k));
    }

    #[test]
    fn pinned_textures_survive_pressure() {
        let mut budget = TextureBudget::new(ArtSize::Small.decoded_bytes() * 2);
        let back = key(0, ArtSize::Small);
        budget.insert(back);
        budget.pin(back);
        budget.insert(key(1, ArtSize::Small));
        // Third insert must evict, but the pinned card back is off limits.
        let evicted = budget.insert(key(2, ArtSize::Small));
        assert_eq!(evicted, vec![key(1, ArtSize::Small)]);
        assert!(budget.contains(back));
    }

    /// The system is short of memory: the youngest stay, the card back always,
    /// and the budget is what it was.
    #[test]
    fn shrinking_keeps_the_youngest_and_the_pinned() {
        let small = ArtSize::Small.decoded_bytes();
        let mut budget = TextureBudget::new(small * 8);
        for i in 0..6 {
            budget.insert(key(i, ArtSize::Small));
        }
        budget.pin(key(0, ArtSize::Small));
        let gone = budget.shrink_to(small * 2);
        assert_eq!(gone, [1, 2, 3, 4].map(|i| key(i, ArtSize::Small)));
        assert!(budget.contains(key(0, ArtSize::Small)) && budget.contains(key(5, ArtSize::Small)));
        assert_eq!((budget.used(), budget.budget()), (small * 2, small * 8));
        assert!(budget.shrink_to(small * 2).is_empty());
    }

    #[test]
    fn re_inserting_the_same_key_does_not_double_count() {
        let mut budget = TextureBudget::new(ArtSize::Small.decoded_bytes() * 4);
        let k = key(0, ArtSize::Small);
        budget.insert(k);
        budget.insert(k);
        assert_eq!(budget.len(), 1);
        assert_eq!(budget.used(), ArtSize::Small.decoded_bytes());
    }

    #[test]
    fn upgrading_a_card_to_focus_resolution_is_a_distinct_entry() {
        let small = key(0, ArtSize::Small);
        let normal = small.at(ArtSize::Normal);
        assert_ne!(small, normal);
        assert_eq!(small.printing(), normal.printing());

        let mut budget = TextureBudget::new(DESKTOP_BUDGET_BYTES);
        budget.insert(small);
        budget.insert(normal);
        // Both are held: the board keeps drawing the cheap one while the
        // focused card uses the expensive one.
        assert_eq!(budget.len(), 2);
    }

    #[test]
    fn removal_frees_the_accounted_bytes() {
        let mut budget = TextureBudget::new(DESKTOP_BUDGET_BYTES);
        let k = key(0, ArtSize::Normal);
        budget.insert(k);
        assert!(budget.used() > 0);
        budget.remove(k);
        assert_eq!(budget.used(), 0);
        assert!(budget.is_empty());
    }

    #[test]
    fn a_full_eight_seat_board_fits_the_mobile_budget_at_small_size() {
        // 8 seats x 40 permanents, all distinct printings.
        let mut budget = TextureBudget::new(MOBILE_BUDGET_BYTES);
        for i in 0..320u16 {
            budget.insert(key(i, ArtSize::Small));
        }
        assert_eq!(budget.len(), 320, "no eviction should have been needed");
        assert!(budget.used() < MOBILE_BUDGET_BYTES);
    }

    #[test]
    fn emblem_key_resolves_emblem_art_and_falls_back_to_source_card() {
        let statics = statics();
        let venser = CardIndex::new(11480);
        let unprinted = CardIndex::new(42);
        let emblem_id = "c9ad6e7a-8ad8-4a35-b6c9-151720d88af9";
        let fallback_id = "11111111-2222-3333-4444-555555555555";

        let resolved = resolve_with_emblems(
            &statics,
            ImageKey::emblem(venser, ArtSize::Normal),
            |_| None,
            |_| Some(fallback_id),
            |c| (c == venser).then_some(emblem_id),
        )
        .expect("emblem art resolves");
        assert!(
            resolved.url.contains(emblem_id),
            "expected emblem id in {}",
            resolved.url
        );

        let fallback = resolve_with_emblems(
            &statics,
            ImageKey::emblem(unprinted, ArtSize::Small),
            |_| None,
            |c| (c == unprinted).then_some(fallback_id),
            |_| None,
        )
        .expect("unprinted emblem falls back to source card art");
        assert!(
            fallback.url.contains(fallback_id),
            "expected source card fallback id in {}",
            fallback.url
        );
    }
}
