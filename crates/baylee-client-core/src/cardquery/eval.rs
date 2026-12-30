//! Asking a query about one card.
//!
//! Split from the language for the reason the language exists: parsing and
//! writing are about *strings a player types*, and this is about a card. The
//! filter dialog needs the first half and never the second, and a surface
//! that grows a new fact needs the second and never the first.

use super::{Colors, Flag, Key, ListShelf, Op, PoolFacts, Query, Term, Value, folded};
use baylee_cards::formats;
use baylee_cardtext::{CardFacts, Legality, Printed};
use baylee_core::ids::CardIndex;

/// What a query says about one card.
///
/// Three-valued, and the third is the point. See the module header of
/// [`super`]: a surface that cannot answer a term must not match on it and
/// must not match on its negation either, or a search would report a fact it
/// never had the data for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    /// The card matches.
    Yes,
    /// The card does not match.
    No,
    /// This surface cannot answer.
    Unknown,
}

impl Match {
    /// Whether a row is shown, which only [`Match::Yes`] earns.
    #[must_use]
    pub const fn shown(self) -> bool {
        matches!(self, Self::Yes)
    }

    /// The opposite, with [`Match::Unknown`] surviving.
    const fn not(self) -> Self {
        match self {
            Self::Yes => Self::No,
            Self::No => Self::Yes,
            Self::Unknown => Self::Unknown,
        }
    }

    /// A plain yes-or-no.
    const fn of(yes: bool) -> Self {
        if yes { Self::Yes } else { Self::No }
    }
}

/// Which keys and flags a surface can answer.
///
/// Held beside the facts rather than derived from them, because "this card
/// has no rules text" and "this list has no rules text for any card" are
/// different answers and only the second may narrow a search to nothing. It
/// is also what a filter dialog offers from: a control for a key the surface
/// cannot answer is a control that hides every row.
///
/// Rarity, set and format are the one thing that comes and goes on a list
/// rather than being settled by what kind of list it is: all of them ask the
/// gateway's table, so a surface answers them exactly while it holds one
/// ([`Self::with_pool_facts`]). Offline, signed in nowhere, or at a gateway
/// with no catalog it does not, and every such term is [`Match::Unknown`].
/// `list:` comes and goes the same way, with the lists a client holds
/// ([`Self::with_lists`]).
#[derive(Clone, Copy, Debug)]
pub struct Surface<'a> {
    /// The keys with a control and an answer here.
    pub keys: &'static [Key],
    /// The flags `is:` may be asked about here.
    pub flags: &'static [Flag],
    /// The gateway's table, while this list has one that says anything.
    pool_facts: Option<&'a PoolFacts>,
    /// The ban lists a search may name, while a gateway has told them.
    lists: Option<&'a ListShelf>,
}

impl Surface<'static> {
    /// Everything a compiled card row can be asked.
    pub const POOL: Self = Self {
        pool_facts: None,
        lists: None,
        keys: &[
            Key::Loose,
            Key::Name,
            Key::ExactName,
            Key::Oracle,
            Key::Type,
            Key::Color,
            Key::Identity,
            Key::Mana,
            Key::ManaValue,
            Key::Power,
            Key::Toughness,
            Key::Loyalty,
            Key::Is,
        ],
        flags: &[
            Flag::Playable,
            Flag::Generated,
            Flag::Partial,
            Flag::Stub,
            Flag::Commander,
            Flag::Basic,
            Flag::Dfc,
        ],
    };

    /// What a row of the zone browser knows about itself.
    ///
    /// A projected object and not a printing, and the line between them is
    /// exactly `baylee_view::PublicObject`'s fields: **characteristics** are
    /// all there — the name, the type line, the colours, the mana value, the
    /// power, the toughness and the loyalty — and every one of them is the
    /// projected value, so an animated Dryad Arbor is a creature here and a
    /// pumped bear is a 3/3. What is missing is the card's *prose* and the
    /// pool's bookkeeping: no rules text, so `o:` cannot be asked; no printed
    /// mana cost, only its value, so `m:` cannot; no colour identity, which is
    /// a deck-building question a view never answers; and no coverage.
    ///
    /// The flags follow the same rule. `is:token` reads `token`,
    /// `is:basic` the supertypes and `is:commander` the `commander` bit — all
    /// three projected. `is:new`, `is:castable` and `is:taken` are about the
    /// pile and the question rather than the card, and only a list that lies
    /// on a table can answer them. `is:playable` is the deckbuilder's word for what this
    /// build implements, and a card already on the table is past caring.
    ///
    /// Rarity, set and format are no characteristics at all: they are facts
    /// about the card the view already names ([`Facts::card`]), read off the
    /// gateway's table, and not about the object it has become. A row the view
    /// names no card for answers none of them.
    pub const ZONE: Self = Self {
        pool_facts: None,
        lists: None,
        keys: &[
            Key::Loose,
            Key::Name,
            Key::ExactName,
            Key::Type,
            Key::Color,
            Key::ManaValue,
            Key::Power,
            Key::Toughness,
            Key::Loyalty,
            Key::Is,
        ],
        flags: &[
            Flag::Token,
            Flag::Basic,
            Flag::Commander,
            Flag::New,
            Flag::Castable,
            Flag::Taken,
        ],
    };
}

impl<'a> Surface<'a> {
    /// This list, with the gateway's table beside it when there is one. A
    /// table that says nothing, as a gateway with no catalog sends, is no
    /// table: a list of "no card here is rare" is what that would be.
    #[must_use]
    pub fn with_pool_facts<'b>(self, facts: Option<&'b PoolFacts>) -> Surface<'b>
    where
        'a: 'b,
    {
        Surface {
            keys: self.keys,
            flags: self.flags,
            pool_facts: facts.filter(|facts| !facts.is_empty()),
            lists: self.lists,
        }
    }

    /// This list, with the ban lists a client holds beside it when it holds
    /// them. A shelf with nothing on it is still a shelf: the gateway said
    /// there are none, and a name is then a name nobody here knows.
    #[must_use]
    pub const fn with_lists<'b>(self, lists: Option<&'b ListShelf>) -> Surface<'b>
    where
        'a: 'b,
    {
        Surface {
            keys: self.keys,
            flags: self.flags,
            pool_facts: self.pool_facts,
            lists,
        }
    }

    /// The table this list asks, if it has one.
    #[must_use]
    pub const fn pool_facts(self) -> Option<&'a PoolFacts> {
        self.pool_facts
    }

    /// The ban lists this list may name, while it holds them.
    #[must_use]
    pub const fn lists(self) -> Option<&'a ListShelf> {
        self.lists
    }

    /// Whether this surface answers that key.
    #[must_use]
    pub fn answers(self, key: &Key) -> bool {
        if key.from_pool_facts() {
            return self.pool_facts.is_some();
        }
        if key.from_lists() {
            return self.lists.is_some();
        }
        self.keys.contains(key)
    }

    /// Whether this surface answers that flag.
    #[must_use]
    pub fn knows(self, flag: Flag) -> bool {
        self.flags.contains(&flag)
    }

    /// Whether this surface answers that term: its key, and for a format or
    /// a list, a word it has heard of. An empty word is a fresh row and is
    /// fine.
    #[must_use]
    pub fn answers_term(self, term: &Term) -> bool {
        if !self.answers(&term.key) {
            return false;
        }
        if term.key.from_lists() {
            return match &term.value {
                Value::Word(name) if !name.is_empty() => {
                    self.lists.is_some_and(|lists| lists.named(name).is_some())
                }
                _ => true,
            };
        }
        if !term.key.of_a_format() {
            return true;
        }
        match &term.value {
            Value::Word(format) if !format.is_empty() => self
                .pool_facts
                .is_some_and(|facts| facts.knows_format(formats::catalog_key(format_key(format)))),
            _ => true,
        }
    }

    /// What the table says about the row's card, where there is a table and
    /// the row names a card it knows.
    fn card(self, facts: &Facts<'_>) -> Option<CardFacts<'a>> {
        self.pool_facts?.of(facts.card?)
    }
}

/// The format a written word means: its own key, or the name a player knows
/// it by where the two differ.
fn format_key(word: &str) -> &str {
    if word.eq_ignore_ascii_case("edh") {
        "commander"
    } else if ["european highlander", "euhl", "baylee highlander"]
        .iter()
        .any(|name| word.eq_ignore_ascii_case(name))
    {
        formats::HIGHLANDER
    } else {
        formats::canonical_format(word)
    }
}

/// The document a client keeps one gateway's table in, one per gateway.
///
/// A digest of the address rather than the address, which is a URL a player
/// may have typed and no filename.
#[must_use]
pub fn pool_facts_document(gateway: &str) -> String {
    format!("pool-facts-{}.json", gateway_tag(gateway))
}

/// What a client files one gateway's things under: a digest of the address, so
/// a name on disk says nothing of where a player has been, and no two gateways
/// share a shelf.
#[must_use]
pub fn gateway_tag(gateway: &str) -> String {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(gateway.trim_end_matches('/').as_bytes());
    crate::social::sealing::hex(&digest[..8])
}

/// Whether this query asks what only the gateway's table answers, on a list
/// without one: the cue for saying so rather than showing an empty list.
#[must_use]
pub fn missing_pool_facts(query: &Query, surface: Surface<'_>) -> bool {
    surface.pool_facts.is_none() && query.mentions(Key::from_pool_facts)
}

/// Whether this query names a ban list on a list that holds none: offline, or
/// a gateway that has not said. The same cue for `list:`.
#[must_use]
pub fn missing_lists(query: &Query, surface: Surface<'_>) -> bool {
    surface.lists.is_none() && query.mentions(Key::from_lists)
}

/// One card, as much of it as the surface has.
///
/// Every field is what this *card* is; what the **surface** could have said
/// is [`Surface`] beside it. A `None` here therefore means "this card has
/// none" — a land has no power — and not "nobody here knows", which is the
/// distinction that makes `-pow>=4` include the lands rather than exclude
/// them along with everything else.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts<'a> {
    /// The name as the row draws it, in the player's language.
    pub name: &'a str,
    /// The same card's English name, which a deck list is written in.
    ///
    /// Its own field rather than the first of [`Facts::alt_names`], because
    /// a caller holds the two apart and joining them would mean building a
    /// list per card per keystroke.
    pub english_name: &'a str,
    /// The other names the card goes by in those two languages, and none in a
    /// third: a search answers in the client's language and English
    /// (`crate::cardsearch`).
    pub alt_names: &'a [String],
    /// Flavor names its printings carry instead of its own, which are in no
    /// language: a way to find the card, never what it is shown as. Empty
    /// wherever no catalog said.
    pub flavor_names: &'a [String],
    /// Flavor names it shares with another card. A search offers every card
    /// that prints a name, so these find it too; only a deck row, which has
    /// to resolve to one card, refuses them.
    pub shared_flavor_names: &'a [String],
    /// The printed type line, in the player's language.
    pub type_line: &'a str,
    /// The English card types, so `t:creature` answers on a German client.
    pub kinds: &'a [String],
    /// Rules text in the player's language.
    pub oracle: &'a str,
    /// The card's own colours.
    pub colors: Colors,
    /// Its colour identity (CR 903.4).
    pub identity: Colors,
    /// The printed mana cost, in `{1}{W}` notation.
    pub mana_cost: &'a str,
    /// Its mana value.
    pub mana_value: u32,
    /// Printed power, for a card that prints one.
    pub power: Option<i32>,
    /// Printed toughness, for a card that prints one.
    pub toughness: Option<i32>,
    /// Printed starting loyalty, for a card that prints one.
    pub loyalty: Option<i32>,
    /// The flags that are true of this card. A flag the surface knows and
    /// this card does not carry is simply absent.
    pub flags: &'a [Flag],
    /// The registry index of the card behind this row, where the row may name
    /// one: what the gateway's table is asked by.
    ///
    /// `None` for a token, and for a face-down card the view gives this seat
    /// no identity for. The two read alike here on purpose: a row with no
    /// card answers no rarity, set or format, so these keys say nothing about
    /// what a hidden card is, and nothing about which rows are hidden.
    pub card: Option<u32>,
}

/// Whether one card answers a query.
///
/// A query that asks about a printing is asked of one printing at a time, and
/// the card answers if some printing does ([`Key::of_a_printing`]). A list of
/// cards has no printing to ask, whichever one a row happens to show: a pool
/// row is the card, and a zone's object names a printing the table does not
/// carry. So on every surface `s:m21` reads "this card was printed in M21".
///
/// The first pass asks with no printing in hand, so every printing term is
/// [`Match::Unknown`]; three-valued logic is monotonic, so an answer that
/// comes out of that stands for every printing, and only the rows it leaves
/// undecided are walked. On a keystroke that is most of a pool's cards spared.
#[must_use]
pub fn matches(query: &Query, facts: &Facts<'_>, surface: Surface<'_>) -> Match {
    let undecided = asked(query, facts, surface, None);
    if undecided != Match::Unknown || !query.mentions(Key::of_a_printing) {
        return undecided;
    }
    let Some(card) = surface.card(facts) else {
        return undecided;
    };
    let mut unsure = false;
    let mut none = true;
    for printing in card.printings() {
        none = false;
        match asked(query, facts, surface, Some(printing)) {
            Match::Yes => return Match::Yes,
            Match::Unknown => unsure = true,
            Match::No => {}
        }
    }
    if unsure || none {
        Match::Unknown
    } else {
        Match::No
    }
}

/// [`matches`], about one printing or about none in particular.
fn asked(
    query: &Query,
    facts: &Facts<'_>,
    surface: Surface<'_>,
    printing: Option<Printed<'_>>,
) -> Match {
    match query {
        Query::Anything => Match::Yes,
        Query::Term(term) => term_matches(term, facts, surface, printing),
        Query::Not(inner) => asked(inner, facts, surface, printing).not(),
        Query::All(parts) => {
            let mut unsure = false;
            for part in parts {
                match asked(part, facts, surface, printing) {
                    Match::No => return Match::No,
                    Match::Unknown => unsure = true,
                    Match::Yes => {}
                }
            }
            if unsure { Match::Unknown } else { Match::Yes }
        }
        Query::Any(parts) => {
            let mut unsure = false;
            for part in parts {
                match asked(part, facts, surface, printing) {
                    Match::Yes => return Match::Yes,
                    Match::Unknown => unsure = true,
                    Match::No => {}
                }
            }
            if unsure { Match::Unknown } else { Match::No }
        }
    }
}

fn term_matches(
    term: &Term,
    facts: &Facts<'_>,
    surface: Surface<'_>,
    printing: Option<Printed<'_>>,
) -> Match {
    if !surface.answers(&term.key) {
        return Match::Unknown;
    }
    match &term.key {
        Key::Loose => Match::of(loose_matches(&term.value, facts)),
        Key::Name => Match::of(name_matches(&term.value, facts)),
        Key::ExactName => Match::of(exact_name(&term.value, facts)),
        Key::Oracle => Match::of(oracle_matches(&term.value, facts)),
        Key::Type => Match::of(type_matches(&term.value, facts)),
        Key::Color => colours(term, facts.colors, Op::Ge),
        Key::Identity => colours(term, facts.identity, Op::Le),
        Key::Mana => cost(term, facts.mana_cost),
        Key::ManaValue => number(
            term,
            Some(i32::try_from(facts.mana_value).unwrap_or(i32::MAX)),
        ),
        Key::Power => number(term, facts.power),
        Key::Toughness => number(term, facts.toughness),
        Key::Loyalty => number(term, facts.loyalty),
        Key::Is => flag(term, facts, surface),
        Key::Rarity => rarity(term, printing),
        Key::Set => set(term, printing),
        Key::Format | Key::Banned | Key::Restricted => format(term, facts.card, surface),
        Key::List => on_a_list(term, facts, surface),
        Key::Unknown(_) => Match::Unknown,
    }
}

/// Whether a list names the row's card. A name nobody here knows answers
/// nothing rather than "no card is on it", as a format nobody has heard of
/// does, and so does a row that names no card.
fn on_a_list(term: &Term, facts: &Facts<'_>, surface: Surface<'_>) -> Match {
    if unwritten(&term.value) {
        return Match::Yes;
    }
    let Value::Word(want) = &term.value else {
        return Match::Unknown;
    };
    let list = surface.lists.and_then(|lists| lists.named(want));
    match (list, facts.card) {
        (Some(list), Some(card)) => said_of(term.op, list.holds(card)),
        _ => Match::Unknown,
    }
}

/// A word nobody has written yet, on a key that reads a word: a fresh row of
/// the builder, which narrows nothing whatever the card.
fn unwritten(value: &Value) -> bool {
    matches!(value, Value::Word(word) if word.is_empty())
}

/// A printing's rarity, in Scryfall's order. A word that is no rarity is
/// [`Match::Unknown`], as a colour nickname is.
fn rarity(term: &Term, printing: Option<Printed<'_>>) -> Match {
    if unwritten(&term.value) {
        return Match::Yes;
    }
    let Value::Rarity(want) = term.value else {
        return Match::Unknown;
    };
    match printing.and_then(|printing| printing.rarity) {
        Some(held) => Match::of(compare(term.op, held as i64, want as i64)),
        None => Match::Unknown,
    }
}

/// A printing's set, by its code. Sets have no order to compare by.
fn set(term: &Term, printing: Option<Printed<'_>>) -> Match {
    if unwritten(&term.value) {
        return Match::Yes;
    }
    let (Value::Word(want), Some(printing)) = (&term.value, printing) else {
        return Match::Unknown;
    };
    said_of(term.op, printing.set.eq_ignore_ascii_case(want))
}

/// What a format says about the card. A card nobody stored a verdict for, and
/// a format nobody here has heard of, answer nothing rather than `not_legal`.
fn format(term: &Term, card: Option<u32>, surface: Surface<'_>) -> Match {
    if unwritten(&term.value) {
        return Match::Yes;
    }
    let (Value::Word(want), Some(card)) = (&term.value, card) else {
        return Match::Unknown;
    };
    let Some(status) =
        formats::card_legality(CardIndex::new(card), format_key(want), surface.pool_facts)
    else {
        return Match::Unknown;
    };
    said_of(
        term.op,
        match term.key {
            Key::Banned => status == Legality::Banned,
            Key::Restricted => status == Legality::Restricted,
            _ => status.playable(),
        },
    )
}

/// A yes-or-no answer under the two operators it can be asked with.
const fn said_of(op: Op, held: bool) -> Match {
    match op {
        Op::Colon | Op::Eq => Match::of(held),
        Op::Ne => Match::of(!held),
        Op::Lt | Op::Le | Op::Gt | Op::Ge => Match::Unknown,
    }
}

/// Everywhere a player would look for a word they half remember.
///
/// The name, the type line and the rules text, which is what this box has
/// always done — see [`Key::Loose`]. A surface with no rules text simply has
/// none to search; that is not an unanswered question, because the other two
/// halves were answered.
fn loose_matches(value: &Value, facts: &Facts<'_>) -> bool {
    let Value::Word(text) = value else {
        return false;
    };
    let needle = folded(text);
    if needle.is_empty() {
        return true;
    }
    name_matches(value, facts)
        || folded(facts.type_line).contains(&needle)
        || facts
            .kinds
            .iter()
            .any(|kind| folded(kind).contains(&needle))
        || folded(facts.oracle).contains(&needle)
}

/// Every name this card answers to, folded.
fn name_matches(value: &Value, facts: &Facts<'_>) -> bool {
    let Value::Word(text) = value else {
        return false;
    };
    let needle = folded(text);
    if needle.is_empty() {
        return true;
    }
    every_name(facts).any(|name| holds_folded(name, &needle))
}

/// Whether `name`, folded, holds `needle`, which is folded already.
///
/// A search runs this for every name of every card in the pool on each key,
/// so a plain ASCII name, nearly all of them, is compared where it lies: its
/// fold is only its lower case, and a needle with anything else in it cannot
/// match it either way.
pub(super) fn holds_folded(name: &str, needle: &str) -> bool {
    if name.is_ascii() && !needle.is_empty() {
        name.as_bytes()
            .windows(needle.len())
            .any(|part| part.eq_ignore_ascii_case(needle.as_bytes()))
    } else {
        folded(name).contains(needle)
    }
}

/// Every name this card answers to, in one walk.
fn every_name<'a>(facts: &'a Facts<'a>) -> impl Iterator<Item = &'a str> {
    [facts.name, facts.english_name]
        .into_iter()
        .chain(facts.alt_names.iter().map(String::as_str))
        .chain(facts.flavor_names.iter().map(String::as_str))
        .chain(facts.shared_flavor_names.iter().map(String::as_str))
        .filter(|name| !name.is_empty())
}

fn exact_name(value: &Value, facts: &Facts<'_>) -> bool {
    let Value::Word(text) = value else {
        return false;
    };
    let wanted = folded(text);
    // No card is named nothing, so without this an empty value would be the
    // one word key that answers `No` — and a fresh `!` row in the filter
    // dialog would empty the list before anything had been typed into it.
    wanted.is_empty() || every_name(facts).any(|name| folded(name) == wanted)
}

/// The rules text, with `~` standing for the card's own name.
///
/// An empty needle asks nothing and is answered by every card, which is what
/// the other word keys already did — see the test named for it in
/// `cardquery::tests`. This one read the opposite way round until the filter
/// dialog began opening rows on an empty value: a fresh `o:` row hid the
/// whole list until the first letter was typed into it.
fn oracle_matches(value: &Value, facts: &Facts<'_>) -> bool {
    let Value::Word(text) = value else {
        return false;
    };
    let needle = folded(&text.replace('~', facts.name));
    needle.is_empty() || folded(facts.oracle).contains(&needle)
}

/// The printed type line, and the English types beside it.
///
/// Both, because only one of them is in the player's language and only one
/// of them is the spelling a deck list or a piece of advice is written in.
/// A partial word matches, which is Scryfall's own rule — `t:legend` finds
/// the legendary creatures.
fn type_matches(value: &Value, facts: &Facts<'_>) -> bool {
    let Value::Word(text) = value else {
        return false;
    };
    let needle = folded(text);
    if needle.is_empty() {
        return true;
    }
    folded(facts.type_line).contains(&needle)
        || facts
            .kinds
            .iter()
            .any(|kind| folded(kind).contains(&needle))
}

/// A colour comparison, with the key's own reading of a bare colon.
fn colours(term: &Term, card: Colors, colon: Op) -> Match {
    let op = if term.op == Op::Colon { colon } else { term.op };
    match &term.value {
        Value::Colors(want) => Match::of(match op {
            Op::Ge | Op::Colon => card.holds(*want),
            Op::Le => want.holds(card),
            Op::Eq => card == *want,
            Op::Ne => card != *want,
            Op::Gt => card.holds(*want) && card != *want,
            Op::Lt => want.holds(card) && card != *want,
        }),
        // "More than one colour" is a count with a word for it, so an
        // operator other than the two that can be read as a question about
        // that word is refused rather than guessed at.
        Value::Multicolor => match op {
            Op::Ne => Match::of(card.count() < 2),
            Op::Colon | Op::Eq | Op::Ge => Match::of(card.count() >= 2),
            _ => Match::Unknown,
        },
        Value::ColorCount(want) => {
            Match::of(compare(op, i64::from(card.count()), i64::from(*want)))
        }
        _ => Match::Unknown,
    }
}

/// A number the card may or may not print.
///
/// A card with no printed number of that kind answers **no** rather than
/// unknown: a land is not a creature with an unrecorded power, it has no
/// power, and `-pow>=4` should reach it. The `Unknown` arm is reserved for
/// the surface, one level up.
fn number(term: &Term, card: Option<i32>) -> Match {
    let Some(card) = card else {
        return Match::No;
    };
    match &term.value {
        Value::Number(want) => {
            let op = if term.op == Op::Colon {
                Op::Eq
            } else {
                term.op
            };
            Match::of(compare(op, i64::from(card), i64::from(*want)))
        }
        Value::Parity(even) => Match::of((card % 2 == 0) == *even),
        _ => Match::Unknown,
    }
}

/// A mana cost, compared as a multiset of symbols.
///
/// "A mana cost is greater than another if it includes all the same symbols
/// and more, and it is less if it includes only a subset" — Scryfall's own
/// wording, and the reason a bare colon here means *contains*.
fn cost(term: &Term, printed: &str) -> Match {
    let Value::Cost(want) = &term.value else {
        return Match::Unknown;
    };
    let card = super::cost_symbols(printed);
    let op = if term.op == Op::Colon {
        Op::Ge
    } else {
        term.op
    };
    let card_holds_want = holds_all(&card, want);
    let want_holds_card = holds_all(want, &card);
    Match::of(match op {
        Op::Ge | Op::Colon => card_holds_want,
        Op::Le => want_holds_card,
        Op::Eq => card_holds_want && want_holds_card,
        Op::Ne => !(card_holds_want && want_holds_card),
        Op::Gt => card_holds_want && !want_holds_card,
        Op::Lt => want_holds_card && !card_holds_want,
    })
}

/// Whether `bag` contains every symbol of `wanted`, counting repeats.
fn holds_all(bag: &[String], wanted: &[String]) -> bool {
    let mut left: Vec<&String> = bag.iter().collect();
    for symbol in wanted {
        let Some(at) = left.iter().position(|held| *held == symbol) else {
            return false;
        };
        left.remove(at);
    }
    true
}

/// A yes-or-no property.
fn flag(term: &Term, facts: &Facts<'_>, surface: Surface<'_>) -> Match {
    let Value::Flag(flag) = &term.value else {
        return Match::Unknown;
    };
    if !surface.knows(*flag) {
        return Match::Unknown;
    }
    let held = facts.flags.contains(flag);
    Match::of(match term.op {
        Op::Ne => !held,
        _ => held,
    })
}

/// One numeric comparison, with the operator spelled out once.
const fn compare(op: Op, card: i64, want: i64) -> bool {
    match op {
        Op::Colon | Op::Eq => card == want,
        Op::Ne => card != want,
        Op::Lt => card < want,
        Op::Le => card <= want,
        Op::Gt => card > want,
        Op::Ge => card >= want,
    }
}
