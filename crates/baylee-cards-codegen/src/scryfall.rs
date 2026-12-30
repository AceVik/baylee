//! Minimal Scryfall card model + cached, rate-limited fetching.
//!
//! Responses are cached as committed JSON files so codegen stays
//! reproducible and CI needs no network.

mod defense_cache;
mod names;
mod pace;
mod paper;
pub use defense_cache::migrate_defense_cache;
pub use names::{NamesReport, fill_names, listed_names};
pub use paper::paper_oracle_ids;

use crate::catalog::{SubtypeCatalogs, module_name};
use crate::error::CodegenError;
use crate::stubgen::slug;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A printed type line in today's words.
///
/// A creature was once printed "Summon Licid", and Scryfall keeps that line
/// where the card has no other printing. It reads "Creature — Licid" (CR
/// Glossary, "Summon (Obsolete)"). "Summon Legend" named a supertype and no
/// creature type, so it is not one of these.
#[must_use]
pub fn current_type_line(line: &str) -> std::borrow::Cow<'_, str> {
    // CR 311.3: everything after the dash is a single planar type.
    // No rule in the first set uses planar types. In particular its
    // words aren't creature or land types, even when a name coincides.
    if line.trim().starts_with("Plane — ") {
        return "Plane".into();
    }
    match line.trim().strip_prefix("Summon ") {
        Some(kind) if kind != "Legend" && !kind.contains('\u{2014}') => {
            format!("Creature \u{2014} {kind}").into()
        }
        _ => line.into(),
    }
}

const API: &str = "https://api.scryfall.com";
/// Scryfall asks every client to identify itself.
const USER_AGENT: &str = "baylee-codegen/0.1 (non-commercial fan project)";
const MAX_ATTEMPTS: u32 = 4;

/// Why a single Scryfall request failed.
#[derive(Debug)]
enum FetchError {
    NotFound,
    Other(String),
}

/// The subset of a Scryfall card object we care about.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScryfallCard {
    /// Scryfall printing UUID.
    pub id: String,
    /// Oracle UUID (rules identity).
    pub oracle_id: Option<String>,
    /// Card name (both faces joined with " // " for multi-face cards).
    pub name: String,
    /// Mana cost (single-face cards).
    pub mana_cost: Option<String>,
    /// Type line (single-face cards).
    pub type_line: Option<String>,
    /// Oracle text (single-face cards).
    pub oracle_text: Option<String>,
    /// Colors.
    pub colors: Option<Vec<String>>,
    /// Color identity letters.
    pub color_identity: Option<Vec<String>>,
    /// Printing-specific watermark; absent means this printing has none.
    #[serde(default)]
    pub watermark: Option<String>,
    /// Actual border, needed for Un-card costs independently of Oracle identity.
    #[serde(default)]
    pub border_color: Option<String>,
    /// Acorn identifies Un cards without a silver border.
    #[serde(default)]
    pub security_stamp: Option<String>,
    /// Set code.
    pub set: Option<String>,
    /// Set name.
    pub set_name: Option<String>,
    /// Collector number.
    pub collector_number: Option<String>,
    /// Rarity.
    pub rarity: Option<String>,
    /// Layout (`normal`, `modal_dfc`, `adventure`, …).
    pub layout: Option<String>,
    /// Power (string, may contain `*`).
    pub power: Option<String>,
    /// Toughness.
    pub toughness: Option<String>,
    /// Loyalty.
    pub loyalty: Option<String>,
    /// Printed defense on a Battle face.
    #[serde(default)]
    pub defense: Option<String>,
    /// Faces for multi-face layouts.
    pub card_faces: Option<Vec<ScryfallFace>>,
    /// Art for the card as a whole, when the printing is one piece of card.
    ///
    /// Scryfall puts the art at **exactly one** of two levels and never both:
    /// here for a printing with one physical face, and on each
    /// [`ScryfallFace`] for one with two. That is the only authoritative
    /// answer to "does this printing have a back", and it is per *printing* —
    /// the layout is not, because an Adventure can be printed double-faced
    /// (`is:dfc layout:adventure` finds three) and would then have a back
    /// while every other Adventure does not.
    #[serde(default)]
    pub image_uris: Option<ScryfallImages>,
    /// How far along Scryfall's scan of this printing is.
    ///
    /// Kept because it is the one thing that tells "Scryfall has published no
    /// picture yet" apart from "this cache file was written before the
    /// pictures were read". Both look like art at neither level, and they
    /// want opposite answers: the first is an honest *no back* and the second
    /// has to stop the run. Measured: 75 printings answering
    /// `image_status: missing` carry `image_uris` on no face and none at the
    /// top either, while every `placeholder` and `lowres` one does.
    #[serde(default)]
    pub image_status: Option<String>,
}

/// One face of a multi-face Scryfall card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScryfallFace {
    /// Printing-specific watermark on this face.
    #[serde(default)]
    pub watermark: Option<String>,
    /// Face name.
    pub name: String,
    /// Mana cost.
    pub mana_cost: Option<String>,
    /// Type line.
    pub type_line: Option<String>,
    /// Oracle text.
    pub oracle_text: Option<String>,
    /// Power.
    pub power: Option<String>,
    /// Toughness.
    pub toughness: Option<String>,
    /// Loyalty.
    pub loyalty: Option<String>,
    /// Printed defense on a Battle face.
    #[serde(default)]
    pub defense: Option<String>,
    /// This face's colors, where Scryfall gives them per face (a
    /// transforming or modal double-faced card); absent on split and
    /// Adventure faces, whose colors are the card's.
    #[serde(default)]
    pub colors: Option<Vec<String>>,
    /// Art for this face alone, when the printing has a face on each side.
    ///
    /// Present on both faces of a `transform` or `modal_dfc` printing and on
    /// neither face of an `adventure`, `split` or `prepare` one, where the two
    /// faces share a single piece of card. See [`ScryfallCard::image_uris`].
    #[serde(default)]
    pub image_uris: Option<ScryfallImages>,
}

/// The art URLs Scryfall serves for one face, or for a whole one-faced card.
///
/// Only `normal` is kept, of the six sizes Scryfall offers: nothing here
/// fetches art — the client and the gateway's mirror both *construct* a URL
/// from the printing id — so this is stored to be **asked a question**, not
/// to be followed. It earns the bytes twice over as the thing a refusal can
/// print, so a person reading a bail can open the picture the generator was
/// arguing about.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScryfallImages {
    /// The `normal`-size art, if Scryfall named one at this level.
    pub normal: Option<String>,
}

/// The three layouts CR 712.1 calls a double-faced card.
///
/// "A double-faced card has a Magic card face on one side and either a Magic
/// card face or half of an oversized card face on the other. (It does not
/// have a Magic card back.) There are three kinds of double-faced cards:
/// nonmodal double-faced cards (previously called 'transforming double-faced
/// cards'), modal double-faced cards, and meld cards." Scryfall's three
/// layout names for those three kinds, in that order.
const DOUBLE_FACED_LAYOUTS: [&str; 3] = ["transform", "modal_dfc", "meld"];

/// What a printing says about its own two sides.
///
/// Two questions rather than one, answered from different places because they
/// *are* different: one is a rule about the card, the other a fact about
/// Scryfall's asset store. In this pool they differ by the two meld cards,
/// which CR 712.1 calls double-faced and which Scryfall serves no back for —
/// a meld back is half of an oversized face and lives as a card of its own
/// rather than as a face of the component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sides {
    /// Scryfall serves a second picture for this printing.
    ///
    /// The question a client is really asking when it offers to turn a card
    /// over, because the URL it would build is Scryfall's `back` shelf.
    pub back_image: bool,
    /// A double-faced card in the sense CR 712.1 gives the words.
    ///
    /// What the deck builder's "double-faced" filter means, which is a claim
    /// about the printed card and not about what this client can draw.
    pub double_faced: bool,
}

impl ScryfallCard {
    /// Reads both sides questions off the payload, or says why it cannot.
    ///
    /// The back is read from **`image_uris`** and not from the layout, because
    /// the layout is not the printing: `is:dfc layout:adventure` finds three,
    /// so a list of layouts that have a back is correct until one of those is
    /// the printing a card pins, and then it is silently wrong. Scryfall puts
    /// the art at exactly one of two levels — on the card for one piece of
    /// cardboard, on each face for two — which is the same question asked of
    /// the authority instead of of a proxy.
    ///
    /// Art at *neither* level has two causes that want opposite answers, and
    /// `image_status` is what tells them apart. Scryfall omits `image_uris`
    /// entirely while a scan is unpublished — measured: 75 printings at
    /// `missing` carry none at either level, every `placeholder` and `lowres`
    /// one carries them — and that is an honest "no back", because there is no
    /// picture on either side to draw. A payload with no `image_status` at all
    /// was written before this generator read these fields, and answering it
    /// would write "no back" for every double-faced card in the pool, so it
    /// stops the run instead.
    ///
    /// # Errors
    ///
    /// A cache file too old to answer, a card whose art is absent for a reason
    /// Scryfall does not give, and a printing that has a back the rules do not
    /// account for — see [`DOUBLE_FACED_LAYOUTS`].
    pub fn sides(&self) -> Result<Sides, String> {
        let layout = self.layout.as_deref().unwrap_or("normal");
        let double_faced = DOUBLE_FACED_LAYOUTS.contains(&layout);
        let faces = self.card_faces.as_deref().unwrap_or_default();
        let per_face = faces.iter().any(|face| face.image_uris.is_some());
        let back_image = if per_face {
            true
        } else if self.image_uris.is_some() {
            false
        } else {
            match self.image_status.as_deref() {
                // No scan published, so no back — and no front either. Correct
                // rather than merely safe: a client that built a back key here
                // would be asking for a picture nobody has.
                Some("missing") => false,
                Some(other) => {
                    return Err(format!(
                        "{}: art at neither level with image_status {other:?}, and Scryfall \
                         omits image_uris only at \"missing\"",
                        self.name
                    ));
                }
                None => {
                    return Err(format!(
                        "{}: this cache file predates image_uris and image_status. Answering it \
                         would write \"no back\" for every double-faced card in the pool, so run \
                         `cargo run -p xtask -- scryfall-cache --refetch` to rewrite the cache \
                         first. The flag is the whole cure: a plain run fills what is *missing*, \
                         and a payload of the wrong shape is not missing.",
                        self.name
                    ));
                }
            }
        };
        if back_image && !double_faced {
            let art = faces
                .iter()
                .find_map(|face| face.image_uris.as_ref()?.normal.as_deref())
                .unwrap_or("(no normal-size art named)");
            return Err(format!(
                "{}: layout {layout:?} has a face on each side ({art}), and CR 712.1 names three \
                 kinds of double-faced card, none of them that one. Read the printing, then \
                 either add the layout to DOUBLE_FACED_LAYOUTS or say why it is not one.",
                self.name
            ));
        }
        Ok(Sides {
            back_image,
            double_faced,
        })
    }
}

impl ScryfallCard {
    /// How each face's picture is turned to be read, in quarter turns
    /// clockwise from the way the scan stands (always portrait: Scryfall's
    /// `normal` is 488 × 680 for every card).
    ///
    /// A presentation fact about the printed card, read off the layout and
    /// the type line, never a rule: a split card (Fire // Ice, a Room) is
    /// printed sideways and read a quarter clockwise; an Aftermath card's
    /// first half stands upright and its second is read a quarter
    /// counter-clockwise (three clockwise); a flip card's flipped half is
    /// upside down; a Battle face and a plane are printed sideways like a
    /// split card, whatever the layout says (the pool's battle is
    /// `transform`, and its back is an upright creature). One entry per
    /// face, the card's single face for a one-faced printing.
    #[must_use]
    pub fn quarter_turns(&self) -> Vec<u8> {
        let layout = self.layout.as_deref().unwrap_or("normal");
        let faces = self.card_faces.as_deref().unwrap_or_default();
        let lines: Vec<(Option<&str>, Option<&str>)> = if faces.is_empty() {
            vec![(self.type_line.as_deref(), self.oracle_text.as_deref())]
        } else {
            faces
                .iter()
                .map(|face| (face.type_line.as_deref(), face.oracle_text.as_deref()))
                .collect()
        };
        let aftermath = lines
            .iter()
            .any(|(_, text)| text.is_some_and(|t| t.lines().any(|l| l.starts_with("Aftermath"))));
        lines
            .iter()
            .enumerate()
            .map(|(at, (types, _))| match layout {
                "split" if aftermath => {
                    if at == 0 {
                        0
                    } else {
                        3
                    }
                }
                "split" | "planar" => 1,
                "flip" => {
                    if at == 0 {
                        0
                    } else {
                        2
                    }
                }
                _ if types.is_some_and(|t| {
                    t.split(" \u{2014} ")
                        .next()
                        .unwrap_or(t)
                        .split(' ')
                        .any(|w| w == "Battle")
                }) =>
                {
                    1
                }
                _ => 0,
            })
            .collect()
    }
}

/// Asks the API for one document, at the pace its route allows
/// ([`pace::pause_before`]). A 429 is waited out as long as it says
/// ([`pace::wait_after_refusal`]) and asked again, [`MAX_ATTEMPTS`] times.
fn get_json<T: for<'de> Deserialize<'de>>(agent: &ureq::Agent, url: &str) -> Result<T, FetchError> {
    for attempt in 1..=MAX_ATTEMPTS {
        std::thread::sleep(pace::pause_before(url));
        // A refusal has to arrive as an answer: as an error it has no headers.
        let mut resp = agent
            .get(url)
            .config()
            .http_status_as_error(false)
            .build()
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/json")
            .call()
            .map_err(|e| FetchError::Other(e.to_string()))?;
        let status = resp.status();
        if status.as_u16() == 404 {
            return Err(FetchError::NotFound);
        }
        if status.as_u16() == 429 {
            let retry_after = resp
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok());
            let wait =
                pace::wait_after_refusal(retry_after, SystemTime::now()).map_err(|wait| {
                    FetchError::Other(format!(
                        "rate limited for {}s; run again after that",
                        wait.as_secs()
                    ))
                })?;
            eprintln!(
                "scryfall: rate limited, backing off {}s (attempt {attempt}/{MAX_ATTEMPTS})",
                wait.as_secs()
            );
            std::thread::sleep(wait);
            continue;
        }
        if !status.is_success() {
            return Err(FetchError::Other(format!("http status: {status}")));
        }
        return resp
            .body_mut()
            .read_json::<T>()
            .map_err(|e| FetchError::Other(e.to_string()));
    }
    Err(FetchError::Other("rate limited repeatedly".to_string()))
}

/// Percent-encodes everything except unreserved characters.
#[must_use]
pub fn url_encode(s: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// Fetches a card by exact name (fuzzy fallback), using the JSON cache.
///
/// # Errors
/// [`CodegenError::CardNotFound`] when neither exact nor fuzzy match exists,
/// or an HTTP/IO/JSON error.
pub fn fetch_named(
    name: &str,
    agent: &ureq::Agent,
    cache_dir: &Path,
) -> Result<ScryfallCard, CodegenError> {
    let file = cache_dir.join(format!("{}.json", slug(name)));
    if file.exists() {
        let text = fs::read_to_string(&file).map_err(CodegenError::io(&file))?;
        return Ok(serde_json::from_str(&text)?);
    }
    let card = match ask_named("exact", name, agent) {
        Err(CodegenError::CardNotFound(_)) => ask_named("fuzzy", name, agent)?,
        answer => answer?,
    };
    write_payload(&card, name, cache_dir)?;
    Ok(card)
}

/// Fetches a card by its exact name into the cache, held or not, and leaves a
/// name Scryfall does not know at that.
fn fetch_exact(name: &str, agent: &ureq::Agent, cache_dir: &Path) -> Result<(), CodegenError> {
    let card = ask_named("exact", name, agent)?;
    write_payload(&card, name, cache_dir)
}

/// One `/cards/named` request; `how` is `exact` or `fuzzy`.
fn ask_named(how: &str, name: &str, agent: &ureq::Agent) -> Result<ScryfallCard, CodegenError> {
    let url = format!("{API}/cards/named?{how}={}", url_encode(name));
    get_json(agent, &url).map_err(|e| match e {
        FetchError::NotFound => CodegenError::CardNotFound(name.to_string()),
        FetchError::Other(message) => CodegenError::Http { url, message },
    })
}

/// Fetches one *printing* by its Scryfall id, using the JSON cache.
///
/// [`fetch_named`] answers with whatever Scryfall currently **defaults** to for
/// a name, which is a moving target: a reprint set makes the new printing the
/// default, and a card header that named the old one is suddenly "wrong"
/// without anybody touching the repository. A printing id never moves, so this
/// cache entry is correct forever once written, and a header held against it
/// is held against the piece of cardboard it was written from.
///
/// `xtask`'s `Pinned` carries the measurement that made this necessary and the
/// reason it is deliberately **not** filled from a bulk feed.
///
/// # Errors
/// [`CodegenError::CardNotFound`] for an id Scryfall does not know, or an
/// HTTP/IO/JSON error.
pub fn fetch_printing(
    id: &str,
    agent: &ureq::Agent,
    cache_dir: &Path,
) -> Result<ScryfallCard, CodegenError> {
    let file = printing_cache_path(cache_dir, id);
    if file.exists() {
        let text = fs::read_to_string(&file).map_err(CodegenError::io(&file))?;
        let held: ScryfallCard = serde_json::from_str(&text)?;
        if held.border_color.is_some() {
            return Ok(held);
        }
    }
    let url = format!("{API}/cards/{id}");
    let card: ScryfallCard = get_json(agent, &url).map_err(|e| match e {
        FetchError::NotFound => CodegenError::CardNotFound(id.to_string()),
        FetchError::Other(message) => CodegenError::Http {
            url: url.clone(),
            message,
        },
    })?;
    fs::create_dir_all(cache_dir).map_err(CodegenError::io(cache_dir))?;
    let tmp: PathBuf = file.with_extension("part");
    fs::write(&tmp, serde_json::to_string_pretty(&card)?).map_err(CodegenError::io(&tmp))?;
    fs::rename(&tmp, &file).map_err(CodegenError::io(&file))?;
    Ok(card)
}

/// Where [`fetch_printing`] keeps a printing, and where a reader looks for one.
///
/// Prefixed rather than bare, because the name-keyed cache lives in the same
/// directory and a card called `abc123` is not impossible.
#[must_use]
pub fn printing_cache_path(cache_dir: &Path, id: &str) -> PathBuf {
    cache_dir.join(format!("printing-{id}.json"))
}

#[derive(Deserialize)]
struct CatalogResponse {
    data: Vec<String>,
}

/// Fetches a Scryfall catalog (`/catalog/<name>`) with caching.
///
/// # Errors
/// HTTP/IO/JSON errors.
pub fn fetch_catalog(
    name: &str,
    agent: &ureq::Agent,
    cache_dir: &Path,
) -> Result<Vec<String>, CodegenError> {
    let file = cache_dir.join(format!("catalog-{name}.json"));
    if file.exists() {
        let text = fs::read_to_string(&file).map_err(CodegenError::io(&file))?;
        return Ok(serde_json::from_str(&text)?);
    }
    let url = format!("{API}/catalog/{name}");
    let resp: CatalogResponse = get_json(agent, &url).map_err(|e| match e {
        FetchError::NotFound => CodegenError::Http {
            url: url.clone(),
            message: "catalog not found".to_string(),
        },
        FetchError::Other(message) => CodegenError::Http {
            url: url.clone(),
            message,
        },
    })?;
    fs::create_dir_all(cache_dir).map_err(CodegenError::io(cache_dir))?;
    fs::write(&file, serde_json::to_string_pretty(&resp.data)?).map_err(CodegenError::io(&file))?;
    Ok(resp.data)
}

/// One set as Scryfall's `/sets` lists it: its code and the day it was
/// released. That day decides which group of `crates/cards/sets` a card first
/// printed in it belongs to ([`crate::layout`]).
#[derive(Debug, Clone, Deserialize)]
pub struct ScryfallSet {
    /// Lower-case set code (`lea`, `10e`).
    pub code: String,
    /// `YYYY-MM-DD`; absent for a set Scryfall has not dated.
    pub released_at: Option<String>,
}

#[derive(Deserialize)]
struct SetList {
    data: Vec<ScryfallSet>,
}

/// Fetches Scryfall's `/sets` with caching (`sets.json` in `cache_dir`).
///
/// # Errors
/// HTTP/IO/JSON errors.
pub fn fetch_sets(agent: &ureq::Agent, cache_dir: &Path) -> Result<Vec<ScryfallSet>, CodegenError> {
    let file = cache_dir.join("sets.json");
    if file.exists() {
        let text = fs::read_to_string(&file).map_err(CodegenError::io(&file))?;
        return Ok(serde_json::from_str::<SetList>(&text)?.data);
    }
    let url = format!("{API}/sets");
    let text: serde_json::Value = get_json(agent, &url).map_err(|e| CodegenError::Http {
        url: url.clone(),
        message: match e {
            FetchError::NotFound => "no set listing".to_string(),
            FetchError::Other(message) => message,
        },
    })?;
    fs::create_dir_all(cache_dir).map_err(CodegenError::io(cache_dir))?;
    fs::write(&file, serde_json::to_string_pretty(&text)?).map_err(CodegenError::io(&file))?;
    Ok(serde_json::from_value::<SetList>(text)?.data)
}

/// Fetches every subtype catalog there is, in id-assignment order, normalized.
///
/// Six callers used to spell the six catalogs out, one `fetch_catalog` line
/// each, and every one of them was a list of the kinds standing beside the
/// list of the kinds. Adding battle meant editing all six — and a caller that
/// had been missed would have compiled for as long as the struct had a
/// `..Default::default()` in it. The catalog's Scryfall name is the module
/// name plus `-types`, which is Scryfall's own spelling for all seven, so the
/// name is derived here rather than typed.
///
/// # Errors
/// HTTP/IO/JSON errors from any one catalog.
pub fn fetch_subtype_catalogs(
    agent: &ureq::Agent,
    cache_dir: &Path,
) -> Result<SubtypeCatalogs, CodegenError> {
    let mut cats = SubtypeCatalogs::default();
    for (kind, list) in cats.ordered_mut() {
        *list = fetch_catalog(&format!("{}-types", module_name(kind)), agent, cache_dir)?;
    }
    // CR 205.3g (2026-09-25) and printed token type lines already include
    // these artifact types; Scryfall's catalog endpoint still omits them.
    // Keep the cached response unmodified and merge the documented supplement.
    cats.artifact.extend(
        [
            "Communicator",
            "Heartwood",
            "Lander",
            "Mutagen",
            "Vibranium",
        ]
        .map(str::to_owned),
    );
    cats.creature.extend(
        [
            "Aenar",
            "Android",
            "Bajoran",
            "Betazoid",
            "Bolian",
            "Brikar",
            "Cardassian",
            "Denobulan",
            "Edosian",
            "El-Aurian",
            "Excalbian",
            "Ferengi",
            "Hirogen",
            "Illyrian",
            "Jem'Hadar",
            "Kwejian",
            "Medusan",
            "Melkotian",
            "Mindless-One",
            "Na'kuhl",
            "Ocampa",
            "Romulan",
            "Talaxian",
            "Tamarian",
            "Tribble",
            "Trill",
            "Vau-N'Akat",
        ]
        .map(str::to_owned),
    );
    // Printed in the previews of Darkhold Destiny (April 2027) and in neither
    // the catalogs nor the Comprehensive Rules of 2026-09-25: the type of Dark
    // Tutor, and the Dimension that Temple of Khonshu asks for.
    //
    // That Dimension is an enchantment type is a guess: no card is one yet.
    // Correct it when a card shows whose type it is. A land type it must not
    // be for a guess's sake: "every land type" (Planar Nexus) and "choose a
    // land type" would take it in, in recorded games as well.
    cats.spell.push("Vengeance".to_owned());
    cats.enchantment.push("Dimension".to_owned());
    cats.normalize();
    Ok(cats)
}

/// One entry of Scryfall's `/bulk-data` listing.
#[derive(Deserialize)]
struct BulkEntry {
    #[serde(rename = "type")]
    kind: String,
    jsonl_download_uri: String,
}

#[derive(Deserialize)]
struct BulkList {
    data: Vec<BulkEntry>,
}

/// The bulk feed whose choice of printing is the one `/cards/named?exact=`
/// makes — one row per *oracle* card, Scryfall's own default printing.
///
/// `default_cards` is the wrong feed for this and the difference is not a
/// preference: it carries every English printing, so 1097 of the pool's 1365
/// names match several rows there and nothing in the file says which one the
/// API would have picked. Measured against the 1365 payloads this cache was
/// filled with one request at a time, `oracle_cards` agrees on 1359 ids with
/// no ambiguity at all, and the six it disagrees on are the six the *live
/// API* has since moved too (Deserted Beach INR 276 → FRA 176, and five
/// like it). So the feed is API-equivalent: it introduces no printing this
/// repo would not have fetched anyway.
const BULK_FEED: &str = "oracle_cards";

/// Below this many missing payloads, one 25 MB download costs more than the
/// requests it saves.
const BULK_THRESHOLD: usize = 50;

/// What shape a held payload has to be in for the readers above to answer.
///
/// The cache is a **typed projection** of Scryfall's rows and not a copy of
/// them: what lands on disk is whatever [`ScryfallCard`] declares, so teaching
/// that struct a field the readers then depend on leaves every held file
/// unreadable while looking perfectly present. That is not hypothetical — the
/// whole cache went that way the day [`ScryfallCard::sides`] started reading
/// `image_uris`, and 3052 of 3052 payloads carried none of it.
///
/// **Bump this whenever a reader starts depending on a field the payloads may
/// not carry.** The number is the only thing that turns "I am missing a field"
/// into a repair somebody's machine performs by itself.
///
/// | version | what it added |
/// |---|---|
/// | 1 | `image_uris` / `image_status`, which [`ScryfallCard::sides`] reads |
/// | 2 | Physical `watermark`, `border_color`, and `security_stamp` rules facts |
/// | 3 | Printed Battle `defense` on top-level cards and individual faces |
pub const PAYLOAD_SCHEMA: u32 = 3;

/// Where the stamp sits. A leading dot, because [`slug`] never writes one, so
/// this name can never collide with a card called "Schema".
const STAMP_FILE: &str = ".schema";

/// Whether a stamp's contents promise payloads *this* reader can answer.
///
/// Older than the code is stale; **newer than the code is not**. Serde ignores
/// a field this version does not know, so a cache written by a later branch
/// reads perfectly here — and treating it as stale would make two branches
/// sharing one cache rewrite it past each other on every switch.
fn stamp_is_current(text: &str) -> bool {
    let first = text.lines().next().unwrap_or_default().trim();
    matches!(first.parse::<u32>(), Ok(held) if held >= PAYLOAD_SCHEMA)
}

/// Whether the held payloads predate what the readers now ask of them.
///
/// Missing, unparsable and too old all answer the same way, because all three
/// mean the same thing: nothing has promised these files carry today's fields.
/// A cache directory that does not exist yet is stale for free, which costs
/// nothing — everything in it is missing anyway.
///
/// The limit worth knowing: the stamp speaks for the last *full* rewrite. A
/// single payload fetched one at a time by an older branch lands in a stamped
/// cache without lowering the stamp, so a shared cache across branches is
/// approximate. Rewriting is one bulk download, so when in doubt, `--refetch`.
#[must_use]
pub fn schema_stale(cache_dir: &Path) -> bool {
    !fs::read_to_string(cache_dir.join(STAMP_FILE)).is_ok_and(|text| stamp_is_current(&text))
}

/// Records that every payload here was written by this version of the reader.
///
/// Written **after** a fill rather than before, so a run that dies halfway
/// leaves the cache stale and the next run repairs it. Exactly
/// [`PAYLOAD_SCHEMA`] and never the higher of the two: an older branch that
/// rewrites the cache has genuinely made it older, and saying so is what makes
/// the next run on the newer branch repair it.
pub fn write_schema_stamp(cache_dir: &Path) {
    let path = cache_dir.join(STAMP_FILE);
    let body = format!(
        "{PAYLOAD_SCHEMA}\n\n\
         The payload schema every file beside this one was written with.\n\
         Written by `xtask scryfall-cache`; see `scryfall::PAYLOAD_SCHEMA`.\n"
    );
    if let Err(message) = fs::write(&path, body) {
        eprintln!("scryfall: cannot stamp {}: {message}", path.display());
    }
}

/// Fills the cache from one bulk download instead of one request per card.
///
/// The cold cache is the expensive case: Scryfall allows two named lookups a
/// second, so 1365 of them are eleven minutes at best, and hosted runners
/// share an IP, so four concurrent CI runs earned thirteen 60-second backoffs
/// — 13 of 28 minutes spent asleep. Scryfall asks in its own guidelines that
/// bulk data be used for exactly this. Every command that asks for a list of
/// names calls this first; fewer than [`BULK_THRESHOLD`] missing names are
/// left to the per-card path.
///
/// Cards are matched on **`oracle_id`**, taken from the ledger, and never on
/// the name. A name is ambiguous in the feed — three cards in this pool share
/// theirs with a token (Mutavault, Llanowar Elves, Savage Lands) — while
/// `oracle_id` matched all 1365 with nothing left over. The payload is
/// written through the same [`ScryfallCard`] as [`fetch_named`] writes, so
/// the two paths cannot emit different files for one card.
///
/// It returns how many payloads it wrote and **never fails**: anything that
/// goes wrong is reported and leaves the per-card path behind it to fill what
/// is still missing, which is what makes the pair self-healing. A stream that
/// dies halfway leaves the cards it did write, and they are correct.
pub fn fill_from_bulk(
    names: &[String],
    agent: &ureq::Agent,
    cache_dir: &Path,
    refetch: bool,
) -> usize {
    bulk_fill(names, agent, cache_dir, refetch).unwrap_or_else(|error| {
        eprintln!("scryfall: no bulk download ({error}), fetching the rest one by one");
        0
    })
}

/// [`fill_from_bulk`] for a caller that has to know when the download failed.
fn bulk_fill(
    names: &[String],
    agent: &ureq::Agent,
    cache_dir: &Path,
    refetch: bool,
) -> Result<usize, CodegenError> {
    // `refetch` is for a change to *this* struct rather than to Scryfall's
    // rows: the cache holds whatever `ScryfallCard` declares, so a new field
    // leaves every held file without it and a run that fills only what is
    // missing fills nothing at all. Non-destructive on purpose — the files
    // are replaced one at a time as the stream arrives, so a download that
    // dies halfway leaves a cache that is older than it should be rather
    // than one that is empty.
    let Some(wanted) = names::choose_for_bulk(names, cache_dir, refetch) else {
        return Ok(0);
    };
    eprintln!(
        "scryfall: {} payloads {}, one {BULK_FEED} download instead of a request each",
        wanted.len(),
        if refetch { "to rewrite" } else { "missing" },
    );
    fs::create_dir_all(cache_dir).map_err(CodegenError::io(cache_dir))?;
    let url = bulk_uri(agent, BULK_FEED).map_err(|message| CodegenError::Http {
        url: format!("{API}/bulk-data"),
        message,
    })?;
    let written = stream_bulk(&url, agent, &wanted, cache_dir)
        .map_err(|message| CodegenError::Http { url, message })?;
    eprintln!("scryfall: {written} payloads written from the bulk feed");
    Ok(written)
}

/// Resolves a bulk feed to its current download URL.
fn bulk_uri(agent: &ureq::Agent, kind: &str) -> Result<String, String> {
    let url = format!("{API}/bulk-data");
    let list: BulkList = get_json(agent, &url).map_err(|e| match e {
        FetchError::NotFound => "no bulk-data listing".to_string(),
        FetchError::Other(message) => message,
    })?;
    list.data
        .into_iter()
        .find(|e| e.kind == kind)
        .map(|e| e.jsonl_download_uri)
        .ok_or_else(|| format!("Scryfall has no {kind} feed"))
}

/// Streams the feed line by line, writing the payloads that were asked for.
///
/// The feed is JSONL and is never held whole: 30 000 cards decompress to
/// several hundred megabytes, and only the 1365 lines this pool asked for are
/// ever turned into a [`ScryfallCard`].
fn stream_bulk(
    url: &str,
    agent: &ureq::Agent,
    wanted: &HashMap<&str, &str>,
    cache_dir: &Path,
) -> Result<usize, String> {
    use std::io::{BufRead as _, BufReader};

    let response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| e.to_string())?;
    let decoder = flate2::read::GzDecoder::new(response.into_body().into_reader());
    let mut written = 0usize;
    for line in BufReader::new(decoder).lines() {
        let line = line.map_err(|e| e.to_string())?;
        let line = line.trim().trim_end_matches(',');
        // JSONL, but the older bracketed form costs nothing to tolerate.
        if line.is_empty() || line == "[" || line == "]" {
            continue;
        }
        // Read the oracle id before paying for the whole card: this loop runs
        // thirty thousand times and keeps at most 1365 of them.
        let Some(oracle_id) = peek_oracle_id(line) else {
            continue;
        };
        let Some(name) = wanted.get(oracle_id) else {
            continue;
        };
        let card: ScryfallCard = match serde_json::from_str(line) {
            Ok(card) => card,
            Err(message) => {
                eprintln!("scryfall: {name} unreadable in the bulk feed ({message})");
                continue;
            }
        };
        if let Err(message) = write_payload(&card, name, cache_dir) {
            eprintln!("scryfall: {name} not written ({message})");
            continue;
        }
        written += 1;
    }
    Ok(written)
}

/// The `"oracle_id"` of one JSONL line, without parsing the rest of it.
fn peek_oracle_id(line: &str) -> Option<&str> {
    const KEY: &str = "\"oracle_id\":\"";
    let at = line.find(KEY)? + KEY.len();
    let rest = &line[at..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

/// Files one payload under `name`, through a `.part` file of this process: a
/// reader never sees half a payload under the name it looks a card up by, and
/// two runs filling one cache never write into each other's.
fn write_payload(card: &ScryfallCard, name: &str, cache_dir: &Path) -> Result<(), CodegenError> {
    let file = cache_dir.join(format!("{}.json", slug(name)));
    let tmp = file.with_extension(format!("{}.part", std::process::id()));
    fs::create_dir_all(cache_dir).map_err(CodegenError::io(cache_dir))?;
    fs::write(&tmp, serde_json::to_string_pretty(card)?).map_err(CodegenError::io(&tmp))?;
    fs::rename(&tmp, &file).map_err(CodegenError::io(&file))
}

/// One page of `/cards/search`.
#[derive(Deserialize)]
struct SearchPage {
    data: Vec<serde_json::Value>,
    #[serde(default)]
    has_more: bool,
    next_page: Option<String>,
}

/// The most pages one search may take: Scryfall pages by 175, so this is
/// some seven thousand printings, more than every token Scryfall lists.
const SEARCH_PAGE_LIMIT: usize = 60;

/// Every card `/cards/search?q=<query>&unique=prints` lists, page by page,
/// at the module's rate limit. A next page is followed only while it stays on
/// the API's own origin.
///
/// # Errors
/// HTTP/JSON errors, a next page elsewhere, or more pages than
/// [`SEARCH_PAGE_LIMIT`].
pub fn fetch_search(
    agent: &ureq::Agent,
    query: &str,
) -> Result<Vec<serde_json::Value>, CodegenError> {
    let mut url = format!(
        "{API}/cards/search?q={}&unique=prints&order=set",
        url_encode(query)
    );
    let mut cards = Vec::new();
    for _ in 0..SEARCH_PAGE_LIMIT {
        let page: SearchPage = get_json(agent, &url).map_err(|e| CodegenError::Http {
            url: url.clone(),
            message: match e {
                FetchError::NotFound => "no card matches".to_string(),
                FetchError::Other(message) => message,
            },
        })?;
        cards.extend(page.data);
        match page.next_page {
            Some(next) if page.has_more => {
                if !next.starts_with(&format!("{API}/cards/search?")) {
                    return Err(CodegenError::Http {
                        url: next,
                        message: "next page leaves the API's search route".to_string(),
                    });
                }
                url = next;
            }
            _ => return Ok(cards),
        }
    }
    Err(CodegenError::Http {
        url,
        message: format!("more than {SEARCH_PAGE_LIMIT} pages"),
    })
}

#[cfg(test)]
mod tests {
    use super::{PAYLOAD_SCHEMA, ScryfallCard, Sides, stamp_is_current};
    use std::collections::HashMap;

    /// A payload, built the way the cache holds one — from JSON, so the
    /// field names this reader depends on are pinned here too.
    fn card(json: &str) -> ScryfallCard {
        serde_json::from_str(json).expect("a payload the reader understands")
    }

    #[test]
    fn defense_round_trips_without_leaking_from_front_to_back() {
        let dfc = card(
            r#"{"id":"1","name":"Siege // Anthem","layout":"transform",
            "card_faces":[{"name":"Siege","type_line":"Battle — Siege","defense":"5"},
                          {"name":"Anthem","type_line":"Enchantment"}]}"#,
        );
        let faces = dfc.card_faces.as_ref().unwrap();
        assert_eq!(faces[0].defense.as_deref(), Some("5"));
        assert_eq!(faces[1].defense, None);
        assert_eq!(dfc.defense, None);
        let reread: ScryfallCard =
            serde_json::from_str(&serde_json::to_string(&dfc).unwrap()).unwrap();
        assert_eq!(
            reread.card_faces.as_ref().unwrap()[0].defense.as_deref(),
            Some("5")
        );
        assert_eq!(reread.card_faces.as_ref().unwrap()[1].defense, None);
        let single = card(r#"{"id":"2","name":"Battle","type_line":"Battle","defense":"7"}"#);
        assert_eq!(single.defense.as_deref(), Some("7"));
    }

    /// The two questions `sides` answers are asked of different authorities,
    /// and the art is the one that is per *printing*. Scryfall puts it at
    /// exactly one of two levels — on the card for one piece of cardboard, on
    /// each face for two — so that is what is read, rather than the layout,
    /// which an Adventure printed double-faced would make silently wrong.
    #[test]
    fn a_printing_with_a_face_on_each_side_says_so_through_its_art() {
        let dfc = card(
            r#"{
                "id": "1", "name": "Front // Back", "layout": "transform",
                "card_faces": [
                    {"name": "Front", "image_uris": {"normal": "front.jpg"}},
                    {"name": "Back", "image_uris": {"normal": "back.jpg"}}
                ]
            }"#,
        );
        assert_eq!(
            dfc.sides().expect("a transform card is readable"),
            Sides {
                back_image: true,
                double_faced: true,
            }
        );

        let one_piece = card(
            r#"{
                "id": "2", "name": "Lightning Bolt", "layout": "normal",
                "image_uris": {"normal": "bolt.jpg"}
            }"#,
        );
        assert_eq!(
            one_piece.sides().expect("an ordinary card is readable"),
            Sides {
                back_image: false,
                double_faced: false,
            }
        );
    }

    /// The two answers are not one answer, and the pool holds the case that
    /// proves it: a meld card is double-faced by CR 712.1 and Scryfall serves
    /// no back for it, because a meld back is half of an oversized face and
    /// lives as a card of its own.
    #[test]
    fn a_meld_card_is_double_faced_with_no_second_picture() {
        let meld = card(
            r#"{
                "id": "3", "name": "Bruna, the Fading Light", "layout": "meld",
                "image_uris": {"normal": "bruna.jpg"}
            }"#,
        );
        assert_eq!(
            meld.sides().expect("a meld card is readable"),
            Sides {
                back_image: false,
                double_faced: true,
            }
        );
    }

    /// Art at neither level has two causes that want opposite answers, and
    /// `image_status` is what tells them apart. An unpublished scan is an
    /// honest "no back" — there is no picture on either side to draw — and
    /// anything else stops the run rather than guessing.
    #[test]
    fn a_printing_with_no_art_is_answered_only_where_scryfall_says_why() {
        let unscanned = card(r#"{"id": "4", "name": "Brand New", "image_status": "missing"}"#);
        assert_eq!(
            unscanned.sides().expect("missing art is an answer"),
            Sides {
                back_image: false,
                double_faced: false,
            }
        );

        let odd = card(r#"{"id": "5", "name": "Odd One", "image_status": "lowres"}"#);
        let refusal = odd.sides().expect_err("a status that cannot mean no art");
        assert!(
            refusal.contains("Odd One") && refusal.contains("lowres"),
            "the refusal names the card and the status it could not read: {refusal}"
        );
    }

    /// A payload written before this reader existed carries no
    /// `image_status` at all, and answering it would write "no back" for
    /// every double-faced card in the pool. It stops the run instead, and the
    /// message names the flag that repairs it — a plain fill writes what is
    /// *missing*, and a payload of the wrong shape is not missing.
    #[test]
    fn a_payload_older_than_this_reader_stops_the_run_and_names_the_cure() {
        let old = card(r#"{"id": "6", "name": "Ancestral Recall"}"#);
        let refusal = old.sides().expect_err("an unanswerable payload");
        assert!(
            refusal.contains("--refetch"),
            "the refusal has to say what to run: {refusal}"
        );
        assert!(refusal.contains("Ancestral Recall"));
    }

    /// A printing with a face on each side and a layout the rules do not
    /// account for is a refusal rather than a guess: CR 712.1 names three
    /// kinds of double-faced card, and a fourth is a decision a person makes
    /// after reading the printing.
    #[test]
    fn a_two_sided_printing_of_an_unknown_layout_is_refused() {
        let surprise = card(
            r#"{
                "id": "7", "name": "Curious Thing", "layout": "adventure",
                "card_faces": [
                    {"name": "Curious Thing", "image_uris": {"normal": "front.jpg"}},
                    {"name": "Curious Deed", "image_uris": {"normal": "back.jpg"}}
                ]
            }"#,
        );
        let refusal = surprise
            .sides()
            .expect_err("a layout with an unexpected back");
        for wanted in ["Curious Thing", "adventure", "front.jpg", "712.1"] {
            assert!(
                refusal.contains(wanted),
                "the refusal has to carry {wanted:?} so a person can read the printing: \
                 {refusal}"
            );
        }
    }

    /// An ordinary Adventure — one piece of cardboard with two faces printed
    /// on the front — is not double-faced and has no back, which is the case
    /// the layout list would have got wrong in the other direction.
    #[test]
    fn an_adventure_printed_on_one_side_has_no_back() {
        let adventure = card(
            r#"{
                "id": "8", "name": "Bonecrusher Giant // Stomp",
                "layout": "adventure",
                "image_uris": {"normal": "giant.jpg"},
                "card_faces": [
                    {"name": "Bonecrusher Giant"},
                    {"name": "Stomp"}
                ]
            }"#,
        );
        assert_eq!(
            adventure.sides().expect("an adventure is readable"),
            Sides {
                back_image: false,
                double_faced: false,
            }
        );
    }

    /// The stamp is read from its **first line**, because the file it is read
    /// out of carries prose under the number — a person who opens the cache
    /// directory should find out what the file is for without going to the
    /// source. A reader that parsed the whole body would call every stamp it
    /// ever wrote unparsable, which fails in the safe direction and would
    /// therefore have gone unnoticed as one bulk download per run, forever.

    #[test]
    fn a_stamp_is_read_out_of_its_first_line() {
        assert!(stamp_is_current(&format!("{PAYLOAD_SCHEMA}")));
        assert!(stamp_is_current(&format!(
            "{PAYLOAD_SCHEMA}\n\nprose under it\n"
        )));
        assert!(stamp_is_current(&format!("  {PAYLOAD_SCHEMA}  \n")));
    }

    /// Older is stale, **newer is not**. Two worktrees share one cache here,
    /// and a `!=` comparison would have each of them rewrite it on every
    /// switch: serde drops a field this version does not know, so a payload
    /// from a later branch answers every question this one asks.
    #[test]
    fn a_newer_stamp_is_not_stale_and_an_older_one_is() {
        assert!(stamp_is_current(&format!("{}", PAYLOAD_SCHEMA + 1)));
        assert!(!stamp_is_current(""));
        assert!(!stamp_is_current("no number here"));
        if PAYLOAD_SCHEMA > 0 {
            assert!(!stamp_is_current(&format!("{}", PAYLOAD_SCHEMA - 1)));
        }
    }

    /// The error a pre-schema payload raises has to name the flag, because the
    /// command without it fills what is *missing* and nothing is missing. This
    /// is the whole of #146: the cure was reachable and the message sent every
    /// session that hit it to a no-op.
    #[test]
    fn the_stale_payload_error_names_the_flag_that_repairs_it() {
        let card: ScryfallCard =
            serde_json::from_str(r#"{"id":"x","name":"A.I.M. Labs","layout":"normal"}"#)
                .expect("a payload from before the fields existed still parses");
        let message = card
            .sides()
            .expect_err("a payload with no image_status stops the run");
        assert!(
            message.contains("scryfall-cache --refetch"),
            "the error has to name the flag, not just the command: {message}"
        );
    }

    /// [`super::fill_from_bulk`] looks a pool name up in the ledger twice — the
    /// whole name, then the front face of a multi-part one — and hands the
    /// matching row's payload to that card. Both tiers were *measured* exact
    /// when they were written, and the ledger is append-only: the next set can
    /// print a card whose whole name is some other card's front face, and the
    /// failure that follows is silent, one card written another card's oracle
    /// text. So the measurement is a test rather than a sentence in a comment.
    #[test]
    fn a_pool_name_reaches_exactly_one_ledger_row() {
        let mut by_name: HashMap<&str, &str> = HashMap::new();
        let mut by_front: HashMap<&str, &str> = HashMap::new();
        for row in &baylee_cards_index::ROWS {
            if let Some(other) = by_name.insert(row.name, row.oracle_id) {
                panic!(
                    "two ledger rows are named {}: {other}, {}",
                    row.name, row.oracle_id
                );
            }
            if let Some(front) = row.name.split_once(" // ").map(|(front, _)| front)
                && let Some(other) = by_front.insert(front, row.oracle_id)
            {
                panic!(
                    "two ledger rows share the front face {front}: {other}, {}",
                    row.oracle_id
                );
            }
        }
        for (front, oracle_id) in &by_front {
            assert!(
                !by_name.contains_key(front),
                "{front} is a whole card and another card's front face ({oracle_id}), \
                 so the front-face tier of fill_from_bulk can hand it the wrong payload"
            );
        }
    }

    /// `ScryfallCard::quarter_turns`, one layout at a time.
    mod quarter_turns {
        use super::card;

        /// The turns of a card built from the JSON of its faces, so the fields
        /// the reader depends on (`layout`, `type_line`, `oracle_text`) are pinned.
        fn turns(layout: &str, faces: &[(&str, &str)]) -> Vec<u8> {
            let faces: Vec<serde_json::Value> = faces
                .iter()
                .map(|(type_line, oracle_text)| {
                    serde_json::json!({
                        "name": "Face",
                        "type_line": type_line,
                        "oracle_text": oracle_text,
                    })
                })
                .collect();
            card(
                &serde_json::json!({
                    "id": "1", "name": "Card", "layout": layout, "card_faces": faces,
                })
                .to_string(),
            )
            .quarter_turns()
        }

        /// An ordinary card, one face as the top-level fields, is read upright.
        #[test]
        fn an_ordinary_card_is_read_upright() {
            let bolt = card(
                r#"{
                    "id": "1", "name": "Lightning Bolt", "layout": "normal",
                    "type_line": "Instant", "oracle_text": "Lightning Bolt deals 3 damage."
                }"#,
            );
            assert_eq!(bolt.quarter_turns(), vec![0]);
        }

        /// An Adventure is two names on one upright card; its layout is not the
        /// reason a card is turned.
        #[test]
        fn an_adventure_is_read_upright_on_both_faces() {
            assert_eq!(
                turns(
                    "adventure",
                    &[
                        ("Creature \u{2014} Human Knight", "Flying"),
                        ("Instant \u{2014} Adventure", "Draw a card."),
                    ]
                ),
                vec![0, 0]
            );
        }

        /// A split card is printed sideways, both halves read a quarter clockwise.
        #[test]
        fn a_split_card_reads_a_quarter_clockwise_on_both_halves() {
            assert_eq!(
                turns(
                    "split",
                    &[
                        ("Instant", "Fire deals 2 damage divided as you choose."),
                        ("Instant", "Tap two target permanents. Draw a card."),
                    ]
                ),
                vec![1, 1]
            );
        }

        /// An Aftermath card is a split layout whose second half runs the other
        /// way: the first stands upright, the second is three quarters clockwise.
        #[test]
        fn an_aftermath_card_reads_its_second_half_counter_clockwise() {
            assert_eq!(
                turns(
                    "split",
                    &[
                        ("Sorcery", "Deal 2 damage to any target."),
                        (
                            "Sorcery",
                            "Aftermath (Cast this spell only from your graveyard. Then exile it.)\nReturn target creature card from your graveyard to your hand."
                        ),
                    ]
                ),
                vec![0, 3]
            );
        }

        /// Only a line that *starts* with Aftermath makes the layout Aftermath: a
        /// split card whose text merely mentions the word stays sideways.
        #[test]
        fn a_split_card_that_only_mentions_aftermath_is_still_sideways() {
            assert_eq!(
                turns(
                    "split",
                    &[
                        ("Instant", "Exile target card named Aftermath."),
                        ("Instant", "Draw a card."),
                    ]
                ),
                vec![1, 1]
            );
        }

        /// A flip card's second half is printed upside down.
        #[test]
        fn a_flip_card_reads_its_flipped_half_upside_down() {
            assert_eq!(
                turns(
                    "flip",
                    &[
                        ("Legendary Creature \u{2014} Human Monk", ""),
                        ("Legendary Creature \u{2014} Spirit", ""),
                    ]
                ),
                vec![0, 2]
            );
        }

        /// A plane is printed sideways like a split card.
        #[test]
        fn a_plane_reads_a_quarter_clockwise() {
            let plane = card(
                r#"{
                    "id": "1", "name": "Plane", "layout": "planar",
                    "type_line": "Plane \u2014 Dominaria", "oracle_text": ""
                }"#,
            );
            assert_eq!(plane.quarter_turns(), vec![1]);
        }

        /// A battle is `transform`, so it is its type line that turns the front;
        /// the creature on its back stands upright.
        #[test]
        fn a_battle_is_sideways_and_its_back_is_upright() {
            assert_eq!(
                turns(
                    "transform",
                    &[
                        ("Battle \u{2014} Siege", "When Invasion enters, ..."),
                        ("Legendary Creature \u{2014} Dinosaur", "Trample"),
                    ]
                ),
                vec![1, 0]
            );
        }

        /// "Battle" is read as a word of the type line before its dash: a
        /// Battlemage, or a creature whose subtypes mention a battle, is upright.
        #[test]
        fn only_the_word_battle_in_the_types_turns_a_card() {
            for types in [
                "Creature \u{2014} Human Battlemage",
                "Creature \u{2014} Battle Beast",
                "Enchantment \u{2014} Battlefield",
            ] {
                let c = card(
                    &serde_json::json!({
                        "id": "1", "name": "C", "layout": "normal",
                        "type_line": types, "oracle_text": "",
                    })
                    .to_string(),
                );
                assert_eq!(c.quarter_turns(), vec![0], "{types} stands upright");
            }
            let single = card(
                r#"{
                    "id": "1", "name": "B", "layout": "normal",
                    "type_line": "Battle \u2014 Siege", "oracle_text": ""
                }"#,
            );
            assert_eq!(single.quarter_turns(), vec![1], "a one-faced battle");
        }
    }
}
