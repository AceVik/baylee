//! The deck shelf (the shell design, `docs/client/decks.md`): what a deck tile
//! shows and in which order, decided without a window.
//!
//! - A deck's **picture** is its first commander, else its signature card
//!   (WG-3); its **art** is that printing's Scryfall `art_crop` — and only
//!   with a known artist, who is credited beside it. While waiting for the
//!   credit, the tile reserves its area (principle 4, `docs/legal.md`).
//! - The shelf's **order**: a search over title, lead, credit, plan and format, then
//!   one of four sorts. A deck whose deletion is waiting for its Undo is not
//!   on the shelf.
//! - The tile's **lines**: the meta line (cards, sideboard, when saved) and
//!   the badge line (format, next game, what will not play), never one line.

use std::collections::BTreeMap;

use super::DeckSummary;
use crate::deckled::Led;
use crate::i18n::{Lang, Phrase};
use crate::images::{self, ArtSize, Face};
use baylee_core::deckdigest::Leader;

pub mod labels;
pub mod portrait;

/// A picture a tile may show: Scryfall's `art_crop`, whole, and who painted
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckArt {
    /// The `art_crop` address, against the art base in force.
    pub url: String,
    /// The artist, credited under the picture.
    pub artist: String,
}

/// The art for a printing, against `base`: `None` without an artist or
/// without a well-formed printing id.
#[must_use]
pub fn art_at(base: &str, picture: &Leader) -> Option<DeckArt> {
    let artist = picture.artist.trim();
    if artist.is_empty() {
        return None;
    }
    let url = images::art_url_at(base, &picture.scryfall_id, Face::Front, ArtSize::ArtCrop)?;
    Some(DeckArt {
        url,
        artist: artist.to_string(),
    })
}

impl DeckSummary {
    /// What pictures this deck: its first commander, else its signature.
    #[must_use]
    pub fn picture(&self) -> Option<&Leader> {
        self.leaders.first().or(self.signature.as_ref())
    }

    /// Whether a game may take it as it stands: no card blocked on the gateway
    /// and none that cannot be played yet ([`not_ready`] says which).
    #[must_use]
    pub fn ready(&self) -> bool {
        self.blocked.is_empty() && self.unplayable == 0
    }

    /// The art its tile shows, against the art base in force.
    #[must_use]
    pub fn art(&self) -> Option<DeckArt> {
        self.picture().and_then(|p| art_at(&images::art_base(), p))
    }
}

/// How the shelf is ordered.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sort {
    /// Newest save first: the gateway's own order.
    #[default]
    LastSaved,
    /// By name, A to Z.
    Name,
    /// By format, then name.
    Format,
    /// By colour identity in WUBRG order, then name.
    Colours,
}

impl Sort {
    /// Every sort, in the menu's order.
    pub const ALL: [Self; 4] = [Self::LastSaved, Self::Name, Self::Format, Self::Colours];

    /// The sort's name in the menu.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::LastSaved => Phrase::DecksSortSaved,
            Self::Name => Phrase::DecksSortName,
            Self::Format => Phrase::DecksSortFormat,
            Self::Colours => Phrase::DecksSortColours,
        }
    }
}

/// Folds text for a search: lower case, the common accents off.
#[must_use]
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Search the words visible in the tile as well as the stable format key.
/// The caller folds the query once before filtering a shelf.
#[must_use]
pub fn matches(deck: &DeckSummary, query: &str, lang: Lang) -> bool {
    let label = |phrase: Phrase| {
        fold(phrase.text(lang)).contains(query)
            || (lang != Lang::En && fold(phrase.text(Lang::En)).contains(query))
    };
    query.is_empty()
        || fold(&deck.name).contains(query)
        || deck.commanders.iter().any(|c| fold(c).contains(query))
        || fold(&deck.format).contains(query)
        || deck.picture().is_some_and(|lead| {
            fold(&lead.name).contains(query) || fold(&lead.artist).contains(query)
        })
        || deck
            .style
            .and_then(portrait::Style::label)
            .is_some_and(label)
        || crate::deckcheck::format_phrase(&deck.format).is_some_and(label)
}

/// The identity's place in WUBRG order, colourless last.
fn colour_key(identity: &str) -> (usize, Vec<usize>) {
    let order = |c: char| "WUBRG".find(c).unwrap_or(5);
    let mut letters: Vec<usize> = identity.chars().map(order).collect();
    letters.sort_unstable();
    // Fewer colours first; colourless after the five mono decks' order.
    let count = if letters.is_empty() { 6 } else { letters.len() };
    (count, letters)
}

/// The shelf: the indices into `decks` that answer `query`, in `sort`'s
/// order, leaving out the deck named `hidden` (one waiting for its Undo).
#[must_use]
pub fn order(decks: &[DeckSummary], query: &str, sort: Sort, hidden: Option<&str>) -> Vec<usize> {
    order_in(decks, query, sort, hidden, Lang::En)
}

/// As [`order`], also recognize strategy and format labels in the player's language.
#[must_use]
pub fn order_in(
    decks: &[DeckSummary],
    query: &str,
    sort: Sort,
    hidden: Option<&str>,
    lang: Lang,
) -> Vec<usize> {
    let query = fold(query.trim());
    let mut shown: Vec<usize> = decks
        .iter()
        .enumerate()
        .filter(|(_, d)| hidden != Some(d.id.as_str()) && matches(d, &query, lang))
        .map(|(i, _)| i)
        .collect();
    let name = |i: usize| fold(&decks[i].name);
    match sort {
        // The gateway lists newest first; a list from an older one keeps
        // its order, which is the same promise.
        Sort::LastSaved => shown.sort_by(|a, b| decks[*b].updated_at.cmp(&decks[*a].updated_at)),
        Sort::Name => shown.sort_by_cached_key(|i| name(*i)),
        Sort::Format => shown.sort_by_cached_key(|i| (fold(&decks[*i].format), name(*i))),
        Sort::Colours => shown.sort_by_cached_key(|i| (colour_key(&decks[*i].identity), name(*i))),
    }
    shown
}

/// A deck format in the player's language: the store's spelling is a word
/// for machines.
#[must_use]
pub fn format_label(lang: Lang, format: &str) -> String {
    match format {
        "commander" => Phrase::FormatCommander.text(lang).to_string(),
        "freeform" | "" => Phrase::FormatFreeform.text(lang).to_string(),
        super::play::MIXED => Phrase::FormatMixed.text(lang).to_string(),
        super::play::DUEL => Phrase::PlayDuel.text(lang).to_string(),
        other => {
            if let Some(phrase) = crate::deckcheck::format_phrase(other) {
                return phrase.text(lang).to_string();
            }
            let mut chars = other.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        }
    }
}

/// When a deck was saved, from `now` (unix seconds): "saved 2 days ago".
/// Empty when the gateway did not say (`then` is zero).
#[must_use]
pub fn saved_ago(lang: Lang, now: u64, then: u64) -> String {
    if then == 0 {
        return String::new();
    }
    let secs = now.saturating_sub(then);
    let n = |v: u64| v.to_string();
    match secs {
        0..60 => Phrase::SavedJustNow.text(lang).to_string(),
        60..3600 => Phrase::SavedMinutesAgo.fill(lang, &[&n(secs / 60)]),
        3600..86_400 => Phrase::SavedHoursAgo.fill(lang, &[&n(secs / 3600)]),
        86_400..172_800 => Phrase::SavedYesterday.text(lang).to_string(),
        _ => Phrase::SavedDaysAgo.fill(lang, &[&n(secs / 86_400)]),
    }
}

/// A listed deck's size. Its `copies` hold the commanders; an older gateway
/// sends `lines`, not copies, and they are still a count.
pub(super) fn led(copies: u32, lines: usize, commanders: usize) -> Led {
    let total = if copies > 0 {
        copies
    } else {
        u32::try_from(lines).unwrap_or(u32::MAX)
    };
    Led::of_total(total, commanders)
}

impl DeckSummary {
    /// Its size: the cards beside its commanders, and them.
    #[must_use]
    pub fn led(&self) -> Led {
        led(self.copies, self.cards, self.commanders.len())
    }

    /// The cards in its sideboard, by the same rule.
    #[must_use]
    pub fn side(&self) -> u32 {
        if self.side_copies > 0 {
            self.side_copies
        } else {
            u32::try_from(self.sideboard).unwrap_or(u32::MAX)
        }
    }
}

/// The tile's meta line: "60 · SB 15 · saved 2 days ago", and for a deck with
/// a commander "99 + 1 commander · saved 2 days ago".
#[must_use]
pub fn meta_line(lang: Lang, deck: &DeckSummary, now: u64) -> String {
    let mut line = deck.led().with_side(lang, deck.side());
    let saved = saved_ago(lang, now, deck.updated_at);
    if !saved.is_empty() {
        line.push_str(" · ");
        line.push_str(&saved);
    }
    line
}

/// The badge of a deck holding cards blocked on its gateway: the card when
/// it is one, the count when more; `None` for a deck the gateway plays.
#[must_use]
pub fn blocked_badge(lang: Lang, blocked: &[super::BlockedCard]) -> Option<String> {
    match blocked {
        [] => None,
        [one] => Some(Phrase::DecksBlockedOne.fill(lang, &[&one.name])),
        more => Some(Phrase::DecksBlockedMany.fill(lang, &[&more.len().to_string()])),
    }
}

/// The tile's badges, in order: its format, whether it is the next game's
/// deck, how many of its cards will not play, and last which are blocked on
/// the gateway ([`blocked_badge`]).
#[must_use]
pub fn badges(lang: Lang, deck: &DeckSummary, next: bool) -> Vec<String> {
    let mut said = vec![format_label(lang, &deck.format)];
    if next {
        said.push(Phrase::DecksNextGame.text(lang).to_string());
    }
    if deck.unplayable > 0 {
        said.push(unplayable_badge(lang, deck.unplayable));
    }
    // A deck its gateway calls illegal now, which it may have become after it
    // was saved: told here, and refused nowhere.
    if deck.legality.illegal() {
        said.push(Phrase::DeckTileIllegal.text(lang).to_string());
    }
    said.extend(blocked_badge(lang, &deck.blocked));
    said
}

/// Why no game takes this deck as it stands, in a sentence: a card blocked on
/// the gateway, or cards no game takes yet. The gateway refuses both, so they
/// are said where the deck is chosen and not only after the press.
#[must_use]
pub fn not_ready(lang: Lang, deck: &DeckSummary) -> Option<String> {
    if let Some(card) = deck.blocked.first() {
        return Some(card.sentence(lang));
    }
    (deck.unplayable > 0).then(|| unplayable_badge(lang, deck.unplayable))
}

/// "3 cards cannot be played yet".
#[must_use]
pub fn unplayable_badge(lang: Lang, copies: u32) -> String {
    Phrase::DecksUnplayable.fill_count(lang, usize::try_from(copies).unwrap_or(usize::MAX), &[])
}

/// How many waiting decks a device remembers, the newest decks first.
const WAITING_KEPT: usize = 500;

/// Whether `kept`, the decks that waited for a card with their last save, says
/// something else than `decks` does.
#[must_use]
pub fn waiting_differs(kept: &BTreeMap<String, u64>, decks: &[DeckSummary]) -> bool {
    // The oldest of too many would be taken in and dropped again for ever.
    let full = kept.len() >= WAITING_KEPT;
    let too_old = |id: &String| full && kept.keys().next().is_some_and(|first| id < first);
    decks.iter().any(|deck| {
        let waits = (deck.unplayable > 0).then_some(&deck.updated_at);
        kept.get(&deck.id) != waits && !(waits.is_some() && too_old(&deck.id))
    })
}

/// Brings `kept` up to `decks` and names those that play now although they were
/// not saved again: their cards came with an update. Decks that are not listed,
/// another account's, stay as they were.
pub fn came_to_play(kept: &mut BTreeMap<String, u64>, decks: &[DeckSummary]) -> Vec<String> {
    let mut names = Vec::new();
    for deck in decks {
        if deck.unplayable > 0 {
            kept.insert(deck.id.clone(), deck.updated_at);
        } else if kept.remove(&deck.id) == Some(deck.updated_at) {
            names.push(deck.name.clone());
        }
    }
    // Ids are made in the order of time.
    while kept.len() > WAITING_KEPT {
        kept.pop_first();
    }
    names
}

/// Favourites (S-11): kept in the account's preferences by deck id, and a
/// deck that no longer exists is dropped from them.
#[must_use]
pub fn kept_favourites(favourites: &[String], decks: &[DeckSummary]) -> Vec<String> {
    favourites
        .iter()
        .filter(|id| decks.iter().any(|d| &d.id == *id))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::preset::Finish;

    const ID: &str = "f333ea01-124f-4125-87ab-609be40e774c";

    fn leader(artist: &str) -> Leader {
        Leader {
            name: "Weltenbaum".into(),
            scryfall_id: ID.into(),
            lang: "en".into(),
            finish: Finish::default(),
            has_back_image: false,
            artist: artist.into(),
        }
    }

    fn deck(name: &str, saved: u64, identity: &str, format: &str) -> DeckSummary {
        DeckSummary {
            id: format!("id-{name}"),
            name: name.into(),
            updated_at: saved,
            identity: identity.into(),
            format: format.into(),
            ..DeckSummary::default()
        }
    }

    /// No artist known, no art.
    #[test]
    fn a_picture_without_an_artist_has_no_art() {
        assert_eq!(art_at("https://cards.scryfall.io", &leader("")), None);
        assert_eq!(art_at("https://cards.scryfall.io", &leader("  ")), None);
        let art = art_at("https://cards.scryfall.io", &leader("Ryan Pancoast")).expect("credited");
        assert_eq!(art.artist, "Ryan Pancoast");
        assert_eq!(
            art.url,
            format!("https://cards.scryfall.io/art_crop/front/f/3/{ID}.jpg")
        );
        // A printing id that is not one asks for nothing.
        let mut bad = leader("Somebody");
        bad.scryfall_id = "nope".into();
        assert_eq!(art_at("https://cards.scryfall.io", &bad), None);
    }

    /// A commander pictures its deck; without one, the signature does.
    #[test]
    fn the_first_commander_pictures_the_deck_else_the_signature() {
        let mut d = deck("a", 0, "", "freeform");
        assert!(d.picture().is_none());
        d.signature = Some(leader("Sig"));
        assert_eq!(d.picture().map(|p| p.artist.as_str()), Some("Sig"));
        d.leaders.push(leader("Lead"));
        assert_eq!(d.picture().map(|p| p.artist.as_str()), Some("Lead"));
    }

    #[test]
    fn the_shelf_finds_the_visible_strategy_signature_and_artist() {
        let mut d = deck("A", 0, "R", "euhighlander");
        let mut signature = leader("Éva Example");
        signature.name = "Shivan Dragon".into();
        d.signature = Some(signature);
        d.style = Some(portrait::Style::Control);
        let cards = [d];
        for word in [
            "shivan",
            "eva",
            "CONTROL",
            Phrase::DeckStyleControl.text(Lang::Fr),
            Phrase::PlayFormatEuropeanHighlander.text(Lang::Fr),
        ] {
            assert_eq!(order_in(&cards, word, Sort::Name, None, Lang::Fr), [0]);
        }
    }

    /// The four sorts, a search, and a deck waiting for its Undo.
    #[test]
    fn the_shelf_sorts_searches_and_hides_a_deck_being_deleted() {
        let decks = vec![
            deck("Weltenbaum", 300, "WUBRG", "commander"),
            deck("Schwarzrand", 100, "BR", "commander"),
            deck("Great Druid", 200, "G", "freeform"),
            deck("Ätherfluss", 50, "", "freeform"),
        ];
        assert_eq!(order(&decks, "", Sort::LastSaved, None), vec![0, 2, 1, 3]);
        assert_eq!(order(&decks, "", Sort::Name, None), vec![3, 2, 1, 0]);
        assert_eq!(order(&decks, "", Sort::Format, None), vec![1, 0, 3, 2]);
        // Mono green, then two colours, then five, then colourless.
        assert_eq!(order(&decks, "", Sort::Colours, None), vec![2, 1, 0, 3]);
        assert_eq!(order(&decks, "ather", Sort::Name, None), vec![3]);
        assert_eq!(order(&decks, "COMMANDER", Sort::Name, None), vec![1, 0]);
        assert_eq!(
            order(&decks, "", Sort::LastSaved, Some("id-Great Druid")),
            vec![0, 1, 3]
        );
    }

    #[test]
    fn a_save_reads_as_how_long_ago() {
        let day = 86_400;
        assert_eq!(saved_ago(Lang::En, 1_000, 0), "");
        assert_eq!(saved_ago(Lang::En, 1_000, 990), "saved just now");
        assert_eq!(
            saved_ago(Lang::En, 10_000, 10_000 - 5 * 60),
            "saved 5 min ago"
        );
        assert_eq!(
            saved_ago(Lang::En, 10 * day, 10 * day - day - 5),
            "saved yesterday"
        );
        assert_eq!(
            saved_ago(Lang::De, 10 * day, 7 * day),
            "vor 3 Tagen gespeichert"
        );
    }

    /// The badge line names what will not play only when something will not.
    #[test]
    fn only_a_deck_with_unplayable_cards_says_so() {
        let mut d = deck("x", 0, "", "commander");
        assert_eq!(badges(Lang::En, &d, false), vec!["Commander".to_string()]);
        d.unplayable = 2;
        assert_eq!(
            badges(Lang::En, &d, true),
            vec![
                "Commander".to_string(),
                "next game".to_string(),
                "2 cards cannot be played yet".to_string()
            ]
        );
        d.unplayable = 1;
        assert_eq!(
            badges(Lang::En, &d, false)[1],
            "1 card cannot be played yet"
        );
    }

    fn blocked(index: u32, name: &str) -> super::super::BlockedCard {
        super::super::BlockedCard {
            index,
            name: name.into(),
            ..super::super::BlockedCard::default()
        }
    }

    /// A deck the gateway plays carries no blocked badge, and the badge line
    /// is what it was before the badge existed.
    #[test]
    fn a_deck_without_blocked_cards_has_no_blocked_badge() {
        assert_eq!(blocked_badge(Lang::En, &[]), None);
        assert_eq!(blocked_badge(Lang::De, &[]), None);
        let mut d = deck("x", 0, "", "commander");
        d.unplayable = 1;
        assert_eq!(
            badges(Lang::En, &d, true),
            vec![
                "Commander".to_string(),
                "next game".to_string(),
                "1 card cannot be played yet".to_string()
            ]
        );
    }

    /// One blocked card is named, in both languages.
    #[test]
    fn one_blocked_card_is_named_in_the_badge() {
        let one = [blocked(7, "Mana Drain")];
        assert_eq!(
            blocked_badge(Lang::En, &one).as_deref(),
            Some("Mana Drain blocked here")
        );
        assert_eq!(
            blocked_badge(Lang::De, &one).as_deref(),
            Some("Mana Drain hier gesperrt")
        );
    }

    /// Several are counted, in both languages.
    #[test]
    fn several_blocked_cards_are_counted_in_the_badge() {
        let two = [blocked(7, "Mana Drain"), blocked(8, "Black Lotus")];
        assert_eq!(
            blocked_badge(Lang::En, &two).as_deref(),
            Some("2 cards blocked here")
        );
        assert_eq!(
            blocked_badge(Lang::De, &two).as_deref(),
            Some("2 Karten hier gesperrt")
        );
    }

    #[test]
    fn a_deck_whose_cards_arrived_is_named_once_and_an_edited_one_is_not() {
        let deck = |id: &str, unplayable, updated_at| DeckSummary {
            id: id.into(),
            name: format!("Deck {id}"),
            unplayable,
            updated_at,
            ..DeckSummary::default()
        };
        let mut kept = BTreeMap::new();
        let before = [deck("a", 2, 10), deck("b", 1, 10), deck("c", 0, 10)];
        assert!(waiting_differs(&kept, &before));
        assert!(came_to_play(&mut kept, &before).is_empty());
        assert!(!waiting_differs(&kept, &before));
        // Somebody else signs in, whose decks say nothing of these.
        assert!(!waiting_differs(&kept, &[deck("x", 0, 5)]));
        // An update brought the cards of one; the other's were replaced.
        let after = [deck("a", 0, 10), deck("b", 0, 11), deck("c", 0, 10)];
        assert!(waiting_differs(&kept, &after));
        assert_eq!(came_to_play(&mut kept, &after), ["Deck a"]);
        assert!(came_to_play(&mut kept, &after).is_empty(), "said once");
        let many: Vec<_> = (0..600).map(|n| deck(&format!("{n:04}"), 1, 1)).collect();
        came_to_play(&mut kept, &many);
        assert_eq!(kept.len(), WAITING_KEPT);
        assert!(!waiting_differs(&kept, &many), "and is not written again");
        assert!(kept.contains_key("0599") && !kept.contains_key("0000"));
    }

    /// The blocked badge closes the line, after the unplayable one.
    #[test]
    fn the_blocked_badge_is_the_last_badge() {
        let mut d = deck("x", 0, "", "commander");
        d.blocked = vec![blocked(7, "Mana Drain")];
        assert_eq!(
            badges(Lang::En, &d, false),
            vec![
                "Commander".to_string(),
                "Mana Drain blocked here".to_string()
            ]
        );
        d.unplayable = 2;
        d.blocked.push(blocked(8, "Black Lotus"));
        let said = badges(Lang::En, &d, true);
        assert_eq!(
            said,
            vec![
                "Commander".to_string(),
                "next game".to_string(),
                "2 cards cannot be played yet".to_string(),
                "2 cards blocked here".to_string()
            ]
        );
        assert_eq!(
            badges(Lang::De, &d, false).last().map(String::as_str),
            Some("2 Karten hier gesperrt")
        );
    }

    #[test]
    fn a_favourite_of_a_deck_that_is_gone_is_dropped() {
        let decks = vec![deck("a", 0, "", "")];
        assert_eq!(
            kept_favourites(&["id-a".into(), "id-gone".into()], &decks),
            vec!["id-a".to_string()]
        );
    }
}
