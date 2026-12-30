//! One row of the panel: the card, its name, its picture, and how the
//! question stands towards it.

use super::{BrowseZone, Color, ObjectId, PlayerView, PublicObject, Secret, TypeSet};
use crate::cardquery::{Colors, Facts, Flag, Query, Surface};
use crate::images::{ArtSize, ImageKey};
use baylee_core::color::ColorSet;

/// One card in the browser.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BrowseRow {
    /// The object this row stands for.
    pub id: ObjectId,
    /// The name a player reads on this row.
    ///
    /// The projected one — a clone shows the name it copied — put through
    /// whatever [`Names`] the caller brought, so it is in the language the
    /// printing this seat chose is printed in. It is the string the row
    /// draws **and** the string the filter and [`SortKey::Name`] work on,
    /// which is the whole of why the seam exists: a panel that showed
    /// "Wald" and then found nothing when "Wald" was typed into the box
    /// under it was showing one name and searching another.
    pub name: String,
    /// Its picture, when it has one. A token in a graveyard has none.
    pub art: Option<ImageKey>,
    /// Where it is.
    pub zone: BrowseZone,
    /// How the pending question stands towards this row.
    pub standing: RowStanding,
    /// Its one-based place in the ordered pile it is in, for a `Pending::Arrange`.
    ///
    /// `None` for every other choice: a number beside a card in a plain
    /// "choose two" would be claiming the order matters when it does not.
    pub place: Option<usize>,
    /// The row of the arrangement it stands in, for a `Pending::Arrange`.
    ///
    /// What the sheet groups its rows by while an arrangement is being
    /// built: two piles each numbered from one would otherwise read as one
    /// list with every number in it twice.
    pub pile: Option<crate::arrange::Row>,
    /// Its projected mana value — what [`SortKey::ManaValue`] sorts on, and
    /// what the row shows beside the name.
    pub mana_value: u32,
    /// Its projected types, for [`SortKey::Type`] and the row's type line.
    pub types: TypeSet,
    /// Its projected colours, for the edge it is drawn with ([`Self::edge`]).
    pub colors: ColorSet,
    /// Whether it is a token rather than a card.
    ///
    /// A graveyard holds both, and they are not the same thing: a token
    /// ceases to exist the next time state-based actions are checked (CR
    /// 111.7), so a row that looked like a card there would be inviting a
    /// player to plan around something that is about to be gone.
    pub token: bool,
    /// What a player looks through a pile for.
    pub marks: RowMarks,
    /// The time counters on it, where it is a suspended card in exile
    /// ([`crate::suspended::time_of`]): the row's badge says them in place of
    /// the zone, since the dialog is where every waiting card is listed.
    pub time: Option<u16>,
    /// The mana symbols it brings to a price counted in them, while one is
    /// being paid ([`Interaction::symbols_of`]); the badge says them too.
    pub symbols: Option<(Color, u32)>,
    /// How often this card was found before by the card that searches now
    /// ([`Browser::remember`]). These rows stand first, whatever the sort.
    pub often: Option<u16>,
    /// What only an administrator who follows the game unseen reads on it.
    pub secret: Option<Secret>,
}

/// What a player looks through a pile for, card by card.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RowMarks {
    /// Whether it is a basic land.
    pub basic: bool,
    /// Whether this seat can cast it, or play it, from where it lies now.
    pub castable: bool,
    /// Whether it came since the player last looked at the pile
    /// ([`super::seen`]).
    pub fresh: bool,
}

/// What colour a card's edge is drawn in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Edge {
    /// Of one colour.
    One(Color),
    /// Of several.
    Many,
    /// A land, whatever mana it makes.
    Land,
    /// An artifact without a colour.
    Artifact,
    /// Anything else without one, and a card nobody may name.
    Plain,
}

impl BrowseRow {
    /// The edge this card is drawn with, from what the view shows of it.
    #[must_use]
    pub fn edge(&self) -> Edge {
        let mut colors = self.colors.iter();
        match (colors.next(), colors.next()) {
            _ if self.types.contains(TypeSet::LAND) => Edge::Land,
            (Some(one), None) => Edge::One(one),
            (Some(_), Some(_)) => Edge::Many,
            _ if self.types.contains(TypeSet::ARTIFACT) => Edge::Artifact,
            _ => Edge::Plain,
        }
    }
}

/// How the pending question stands towards one row.
///
/// Three independent facts and not a ladder — a row can be offered and not
/// chosen, chosen and not stood on, stood on and not offered, because the
/// list shows cards the offer does not reach and the focus walks the offer
/// rather than the list.
///
/// They travel together because they are drawn together and because the last
/// of them is what made four bools on a row: grouping them says out loud
/// what the three have in common, which is that each is about *this
/// question* and none is about the card.
///
/// The split inside the group is worth knowing. `selectable` and `selected`
/// are claims about the **answer** — what the engine will take, and what
/// this seat has put in it. `focused` is a claim about the **keyboard**:
/// where the next press would land, decided by the client alone and true
/// even when no answer has been touched.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RowStanding {
    /// Whether the pending choice would accept this row.
    pub selectable: bool,
    /// Whether it is part of the answer being assembled.
    pub selected: bool,
    /// Whether the keyboard's focus is standing on it.
    pub focused: bool,
}

/// The name a card is printed with, in the language this seat reads.
///
/// The same seam as [`board::Registry`](crate::board::Registry) and for the
/// same reason: the answer is in the *catalog*, which is a printing's text
/// in a player's own language, and this crate reaches neither the catalog
/// nor the card registry — so the lookup arrives as an argument.
///
/// A view's `name` is the **projection**: what the rules say the object is
/// called, in the engine's one language, which is English. Everywhere else
/// on the screen the client has already replaced it — the table, the hand,
/// the hover preview and this panel's own rows all draw the printing's name
/// — and the browser was the one place that drew the translated name while
/// deciding with the untranslated one.
///
/// One lookup and not two, unlike `Registry`: a row shows a name and sorts
/// by it, and both are that one string. What it must **not** do is replace
/// `object.name` outright, which is why [`Browser::rows`] keeps matching the
/// filter against both — a player who learned a card in English is still
/// allowed to type it.
#[derive(Clone, Copy)]
pub struct Names<'a> {
    /// What this seat's chosen printing calls the object, if anything does.
    ///
    /// `None` is the honest answer and not a failure: a token, an ability on
    /// the stack whose source has no text, or a client running against a
    /// gateway with no catalog behind it. The projected name stands.
    pub shown: &'a dyn Fn(&PublicObject) -> Option<String>,
    /// Localized hand-card names, returning `None` without a catalog.
    pub hand: &'a dyn Fn(&baylee_view::HandObject) -> Option<String>,
    /// Localized names of the hidden cards an administrator is shown.
    pub hidden: &'a dyn Fn(&baylee_view::HiddenCard) -> Option<String>,
    /// The gateway's table, lent by the lobby: what `r:`, `s:` and `f:` read
    /// off the card a row names. `None` offline, and those keys then answer
    /// nothing rather than something wrong.
    pub facts: Option<&'a crate::cardquery::PoolFacts>,
    /// The ban lists the lobby holds, for `list:`, which reads the card a row
    /// names as those keys do. `None` offline.
    pub lists: Option<&'a crate::cardquery::ListShelf>,
    /// Optional compiled card/token/emblem registry so rows for emblems,
    /// copies, and stack abilities sourced from them resolve artwork cleanly.
    pub registry: Option<crate::board::Registry<'a>>,
    /// Whether this seat can cast a card from where it lies now, its mana
    /// sources counted in.
    pub castable: &'a dyn Fn(ObjectId) -> bool,
    /// Whether a card came to its pile since the player last looked there.
    pub fresh: &'a dyn Fn(BrowseZone, ObjectId) -> bool,
}

/// The answer a caller with no card text in reach has: none at all.
fn nothing_shown(_: &PublicObject) -> Option<String> {
    None
}

impl Names<'_> {
    /// The names the view already carries, untranslated.
    ///
    /// Not a test stub — a real answer, for a caller that genuinely has no
    /// printing text to offer: the integration tests today, an embedder
    /// with no gateway behind it later. (A seat *waiting* on its catalog is
    /// not one of them: the renderer always builds the closure, and the
    /// falling back happens inside it.) The panel then behaves exactly as
    /// it did before any of this existed,
    /// which is the property that makes every test in this file that is not
    /// about language keep being about what it is about.
    #[must_use]
    pub fn projected() -> Names<'static> {
        static SHOWN: fn(&PublicObject) -> Option<String> = nothing_shown;
        Names {
            shown: &SHOWN,
            hand: &|_| None,
            hidden: &|_| None,
            facts: None,
            lists: None,
            registry: None,
            castable: &|_| false,
            fresh: &|_, _| false,
        }
    }

    /// What this panel's list can be asked, the gateway's table included.
    #[must_use]
    pub fn surface(&self) -> Surface<'_> {
        Surface::ZONE
            .with_pool_facts(self.facts)
            .with_lists(self.lists)
    }
}

/// Whether one object in a zone answers what is typed in the search box.
///
/// The facts are a **projection** and not a printing, which is the whole of
/// what [`Surface::ZONE`] is about: an animated Dryad Arbor is a creature
/// here and a bear under two anthems is a 3/3, because that is what the view
/// says they are. What the view does not carry has no field to fake — the
/// rules text, the printed mana cost and the colour identity are empty and
/// unreadable rather than wrong, and `ZONE` refuses the keys that would ask
/// about them.
///
/// `kinds` is empty for a reason worth writing down: in the deckbuilder it
/// carries the English type words beside a *printed* type line, so a German
/// player typing `t:kreatur` finds a creature. Here the only type line there
/// is comes off the projection and is already English, and translating it
/// would mean a dictionary this crate does not reach (`data/type-names.tsv`
/// lives in the catalog). Using the catalog's printed line instead would be
/// worse than untranslated: it is the *card's* type line, and the object on
/// the table may no longer be that. So `t:` answers in English in a zone and
/// in both languages in the pool, and the gap is the projection's, not a
/// shortcut.
///
/// `card` is the backing card and only that, which `PublicObject::card` gates
/// on what this seat may know: a face-down permanent has none, nor has a
/// token, so neither answers `r:`, `s:` or `f:` and the two look alike.
pub(super) fn shows(
    query: &Query,
    object: &PublicObject,
    shown: &str,
    (marks, taken): (RowMarks, bool),
    surface: Surface<'_>,
) -> bool {
    let line = crate::card_face::projected_type_line(
        &crate::card_face::Characteristics::projected(object),
    );
    let mut letters = String::with_capacity(5);
    for colour in Color::ALL {
        if object.colors.contains(colour) {
            letters.push(colour.symbol());
        }
    }
    let mut flags = Vec::with_capacity(6);
    if object.token.is_some() {
        flags.push(Flag::Token);
    }
    for (says, flag) in [
        (marks.basic, Flag::Basic),
        (marks.castable, Flag::Castable),
        (marks.fresh, Flag::New),
        (taken, Flag::Taken),
    ] {
        if says {
            flags.push(flag);
        }
    }
    if object.commander {
        flags.push(Flag::Commander);
    }
    // Every field spelled out, with no `..Default::default()` tail: adding a
    // characteristic to `Facts` must fail here rather than quietly leave this
    // surface answering about a field it never filled in.
    let facts = Facts {
        name: shown,
        english_name: &object.name,
        alt_names: &[],
        flavor_names: &[],
        shared_flavor_names: &[],
        type_line: &line,
        kinds: &[],
        oracle: "",
        colors: Colors::of_letters(&letters),
        identity: Colors::default(),
        mana_cost: "",
        mana_value: object.mana_value,
        power: object.power.map(i32::from),
        toughness: object.toughness.map(i32::from),
        loyalty: object.loyalty.map(i32::from),
        flags: &flags,
        card: object.card.map(|card| card.index.get()),
    };
    crate::cardquery::matches(query, &facts, surface).shown()
}

/// Resolves the thumbnail artwork key for one row in the zone browser.
///
/// Stack abilities carry `card: None` and borrow their picture from their
/// captured token, their live source object (with the ability's face override),
/// or their `rules` card fallback if the source has already left the table
/// (report 01a23111). Emblems, copies, and ordinary permanents/cards route
/// through `board::art_in` when the compiled registry is supplied.
pub(super) fn row_art(
    object: &PublicObject,
    view: &PlayerView,
    registry: Option<crate::board::Registry<'_>>,
) -> Option<ImageKey> {
    let direct = |obj: &PublicObject| {
        registry.map_or_else(
            || {
                obj.card
                    .map(|c| ImageKey::of(c, ArtSize::Small))
                    .or_else(|| obj.token.map(|t| ImageKey::token(t, ArtSize::Small)))
            },
            |reg| crate::board::art_in(obj, ArtSize::Small, reg, view),
        )
    };
    if let Some(baylee_view::StackItem::Ability {
        source,
        text,
        rules,
        token,
        ..
    }) = object.stack_item
    {
        return token
            .map(|t| ImageKey::token(t.token, ArtSize::Small))
            .or_else(|| {
                view.object(source).and_then(|s| {
                    let key = direct(s)?;
                    let own = s.card.zip(rules).is_some_and(|(c, r)| c.index == r.card);
                    Some(
                        text.filter(|_| own)
                            .zip(rules)
                            .map_or(key, |(t, r)| ImageKey {
                                face: crate::images::Face::of_card(r.card, t.face),
                                ..key
                            }),
                    )
                })
            })
            .or_else(|| {
                rules.map(|r| {
                    ImageKey::card(r.card, text.map_or(r.face, |t| t.face), ArtSize::Small)
                })
            });
    }
    direct(object)
}
