//! Which lands to tap, and in what colours.
//!
//! The engine offers a spell as `castable` only when the mana is *already
//! floating* (`LegalActions::castable`, checked against the pool in
//! `casting::can_cast`). That is the correct rules answer and a miserable
//! thing to play against: a hand full of spells and five untapped lands looks,
//! to a client, like a hand with nothing to do. Every physical player solves
//! this without thinking — they look at the cost, look at their lands, and tap
//! the ones that work.
//!
//! This module is that look. Given a cost, what is floating, and the sources
//! the engine *itself* listed as tappable right now, it returns the taps that
//! make the spell castable — or `None`, which is a real answer too: it is what
//! greys the card out.
//!
//! Three rules keep it honest, and they are the reason this is worth reading
//! before changing:
//!
//! 1. **Every step is an action the engine offered.** A [`Source`] is built
//!    from `LegalActions`, never from the client's own idea of what a land
//!    does, and the executor re-checks each step against the *current*
//!    `LegalActions` before sending it. A drifted plan aborts; it never
//!    guesses.
//! 2. **It never spends what a player would want to decide.** Phyrexian mana
//!    is read as its colour and never as two life; restricted mana (Cavern of
//!    Souls) is not counted here, because its purpose is a rules question.
//!    `baylee_ai::spend` adds the restricted taps and the restricted mana
//!    floating the engine names for one payment (protocol 43) as
//!    [`Earmarked`] mana ([`plan_earmarked`]), which pays that cost and never
//!    a paid mana ability's on the way, and the engine checks the payment.
//! 3. **It under-counts rather than over-counts.** A source that makes two
//!    mana *of one chosen colour* is worth one mana here, because two units
//!    that must share a colour are not two independent units and pretending
//!    otherwise would build a plan the engine rejects halfway through. The
//!    cost of being wrong in this direction is one extra land tapped.
//!    [`plan`] also tries such a source as *all* its mana in each one colour
//!    it offers, which is a reading the engine cannot reject: the colour is
//!    the plan's answer to the question the tap asks.

use std::collections::BTreeSet;

use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::ObjectId;
use baylee_core::mana::{ManaColor, ManaCost, ManaSymbol};
use baylee_view::ManaPoolView;

mod convert;
mod fodder;
mod remainder;
pub use convert::{Converter, after_step, made_by};
pub use fodder::Fodder;
pub use remainder::remainder;

/// How the client asks one source for its mana.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tap {
    /// `PlayerAction::ActivateManaAbility` — the engine's CR 305.6 shortcut
    /// for a land with exactly one basic land type.
    Intrinsic,
    /// `PlayerAction::ActivateAbility` — a printed mana ability, by index.
    Ability(u32),
}

/// A permanent the engine says can be tapped for mana right now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Source {
    /// The permanent.
    pub id: ObjectId,
    /// Which action taps it.
    pub tap: Tap,
    /// What it may produce. One entry means there is nothing to choose.
    pub colors: Vec<ManaColor>,
    /// How much one activation makes.
    pub amount: u8,
    /// Whether `colors` is a **list of what one tap makes** rather than a
    /// list of what it may be asked for.
    ///
    /// `{T}: Add {W}{U}` and `{T}: Add {W} or {U}` carry the same two
    /// colours and are opposite offers, and nothing else on this struct can
    /// tell them apart. A Karoo makes both, so it pays two pips of different
    /// colours and the engine asks nothing; a dual land makes one, so it pays
    /// one pip and the engine asks which.
    ///
    /// Read it in the direction of failure. Left false on a bundle the plan
    /// merely under-counts, and the client is shy about a land that could
    /// have paid. Set true on a choice it over-counts, and the plan taps a
    /// board that then cannot pay — which is the half a player cannot undo,
    /// because the mana is already floating and the permanents are already
    /// tapped.
    pub bundle: bool,
    /// Whether tapping this costs anything **beyond** the tap: a land or a
    /// Treasure sacrificed, a life paid, a damage dealt beside the mana.
    ///
    /// The planner reaches for a priced source only where no clean one fits
    /// the pip, ahead of how many colours either makes — see [`assign`]. It
    /// is a field and not the caller's sort order because the order it
    /// decides is the matcher's, over every permanent at once; a caller can
    /// rank one permanent's modes, and did, but not which of two permanents
    /// pays a pip. Who sets it: `manasources::priced` for the client, and
    /// `policy::sources` for the house AI.
    pub priced: bool,
    /// Opportunity cost of tapping this permanent. Higher stays untapped
    /// when a cheaper source can pay; this never changes affordability.
    pub preserve: u32,
    /// Whether the permanent is a snow source: the mana it makes is snow
    /// mana, which alone pays `{S}` (CR 107.4h). Left false it only
    /// under-counts, as a source that cannot pay `{S}` at all.
    pub snow: bool,
    /// The permanent's other, priced way to make one mana, when it has one
    /// that reaches colours this one does not: Adarkar Wastes' "`{T}`: Add
    /// `{W}` or `{U}`. This land deals 1 damage to you." beside its free
    /// `{C}`. [`plan`] reaches for it only when no plan exists without it,
    /// and then only for a pip the free mode cannot pay.
    pub dear: Option<Dear>,
    /// The permanent's paid mana ability, when it has one a plan can chain:
    /// Shimmering Grotto's `{1}, {T}: Add one mana of any color` beside its
    /// free `{C}`, a Signet's with nothing beside it ([`Self::converting`]).
    /// [`plan`] reaches for it only when no plan exists without it
    /// (`manaplan/convert.rs`).
    pub converter: Option<Converter>,
    /// Fixed mana a triggered mana ability adds whenever this permanent is
    /// tapped for mana (CR 605.1b: Wild Growth's `{G}` on a Savannah or an
    /// Adarkar Wastes), produced alongside whatever `colors` or `dear` chooses.
    pub bonus: Vec<ManaColor>,
    /// The other permanent this tap's cost taps, when it taps one: Urza,
    /// Lord High Artificer's "Tap an untapped artifact you control". A plan
    /// leaves that permanent untapped for it (`manaplan/fodder.rs`). `None`
    /// reads the tap as costing no other permanent, as every source did
    /// before 08.12.2026.
    pub fodder: Option<Fodder>,
}

/// A permanent's priced way to make mana of one chosen colour, kept beside its
/// free one.
///
/// One tap per permanent still holds: a plan taps it once, in whichever of
/// the two modes the pip it pays needs.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Dear {
    /// Which action taps it this way.
    pub tap: Tap,
    /// What this mode may be asked for: one of them per tap.
    pub colors: Vec<ManaColor>,
    /// How much one activation makes in that chosen colour.
    pub amount: u8,
}

impl Source {
    /// A source with no choice to make.
    #[must_use]
    pub fn fixed(id: ObjectId, tap: Tap, color: ManaColor) -> Self {
        Self {
            id,
            tap,
            colors: vec![color],
            amount: 1,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }
    }

    /// A permanent whose only mana ability is paid: it makes no mana of its
    /// own, so it is a source only through `converter`.
    #[must_use]
    pub const fn converting(id: ObjectId, converter: Converter) -> Self {
        Self {
            id,
            tap: converter.tap,
            colors: Vec::new(),
            amount: 0,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: Some(converter),
            bonus: Vec::new(),
            fodder: None,
        }
    }

    /// The dear mode, when this permanent has one a plan may widen into:
    /// a single unit beside a single unit (so widening trades one mana for
    /// one mana and never loses an amount), or a multi-mana dear mode when
    /// `plain_plan` falls back to `plan_once`.
    fn widened(&self) -> Option<&Dear> {
        self.dear
            .as_ref()
            .filter(|dear| !self.bundle && (self.units() == 1 || dear.amount > 1))
    }

    /// How many independent mana this is worth to a plan.
    ///
    /// Only a source with a single colour can be counted more than once:
    /// "add two mana of any one colour" is two mana that must match, and a
    /// matcher that treated them as independent would happily plan `{W}{U}`
    /// out of one of them.
    const fn units(&self) -> usize {
        if self.bundle {
            // Every colour listed arrives, so each one is its own unit — and
            // `amount` is not a multiplier here, it is 1 per entry.
            self.colors.len()
        } else if self.colors.len() == 1 {
            self.amount as usize
        } else {
            1
        }
    }
}

/// One source per permanent, out of a list sorted by permanent and then
/// best mode first (free, more mana, more colours), with the best of
/// its other modes kept as its [`Dear`] mode when that mode makes one mana
/// of a colour the kept one cannot: a painland's coloured tap beside its
/// free `{C}`. The client's `manasources::sources` and the house AI's
/// `policy::usable` both keep their sources through this.
pub fn keep_one_per_permanent(sources: &mut Vec<Source>) {
    let mut kept: Vec<Source> = Vec::with_capacity(sources.len());
    for source in sources.drain(..) {
        match kept.last_mut() {
            Some(first) if first.id == source.id => {
                let reaches_more = source.colors.iter().any(|c| !first.colors.contains(c));
                if first.dear.is_none() && !source.bundle && source.amount == 1 && reaches_more {
                    first.dear = Some(Dear {
                        tap: source.tap,
                        colors: source.colors,
                        amount: source.amount,
                    });
                }
            }
            _ => kept.push(source),
        }
    }
    *sources = kept;
}

/// Puts each paid mana ability on its permanent's source, or gives the
/// permanent a source of its own when it has no free mana. Of two on one
/// permanent the one that makes more mana stays: it taps once either way.
pub fn add_converters(
    sources: &mut Vec<Source>,
    converters: impl IntoIterator<Item = (ObjectId, Converter)>,
) {
    for (id, converter) in converters {
        match sources.iter_mut().find(|source| source.id == id) {
            Some(source) => {
                if source
                    .converter
                    .as_ref()
                    .is_none_or(|kept| kept.mana() < converter.mana())
                {
                    source.converter = Some(converter);
                }
            }
            None => sources.push(Source::converting(id, converter)),
        }
    }
}

/// What one mana of a priced source adds to its [`Source::preserve`]
/// ([`keep_the_larger_price`]). Below the colour tier's spread, so it only
/// orders priced sources the colours left tied.
pub const PRICED_MANA_PRESERVE: u32 = 100;

/// Among the priced sources, the one that makes more is kept: a price paid
/// is paid for all of a source's mana, so Black Lotus sacrificed for one
/// `{U}` throws two mana away where a Treasure pays the same pip for its
/// own one (QA 06.12.2026, #20: the suggestion spent the Lotus beside two
/// Treasures, and the matcher then piled the lands' pips onto its spare
/// mana). The same order takes City of Brass's one damage before Ancient
/// Tomb's two. Clean sources are untouched, and it never changes what a
/// plan can pay: a cost that needs the Lotus still gets it.
///
/// The client's ranking, applied after [`prioritize`]; the house ranks
/// without it.
pub fn keep_the_larger_price(sources: &mut [Source]) {
    for source in sources.iter_mut().filter(|s| s.priced) {
        source.preserve = source
            .preserve
            .saturating_add(PRICED_MANA_PRESERVE.saturating_mul(u32::from(source.amount)));
    }
}

/// Rank taps by the board and colours still needed by `wanted`: the cards in
/// hand, and the abilities waiting for mana where the caller passes them.
/// Creatures retain their combat and tap-ability value; a permanent with an
/// ability that costs no mana (`beyond_mana`, asked of the rules it has:
/// Karakas) is kept next; scarce hand colours are held back ahead of
/// interchangeable mana. Floating mana and avoiding life/sacrifice costs
/// still take precedence in the matcher.
///
/// The three are tiers, never traded against each other: a creature
/// outweighs any utility permanent, which outweighs any colour. A Karakas
/// beside a Plains tied on colour and fell to the object order, so it was
/// tapped first about as often as not (report 30.10.2026). The client and
/// the house AI both rank through here, each handing in the registry's
/// answer.
///
/// An ability that costs mana of its own is no such claim: Mind Stone kept up
/// for its `{1}`, `{T}` draw with nothing left to pay the `{1}` cost two
/// Islands their place, and the `{U}` in hand went uncast (report 5.11.2026).
/// It only breaks a tie, ahead of a land nothing in hand is waiting for.
///
/// What such an ability *costs* is another matter, and `wanted` carries it
/// beside the hand: the costs whose colours a source is valued by. The house
/// hands in its hand alone; the client and the seat add the abilities on the
/// board that wait only for mana (`baylee_ai::board_claims`), so the only
/// Mountain Thornscape Apprentice's `{R}` needs is kept as a scarce colour of
/// the hand is (Carbon b6, attempt 57, q262).
pub fn prioritize(
    sources: &mut [Source],
    view: &baylee_view::PlayerView,
    wanted: &[ManaCost],
    beyond_mana: &dyn Fn(baylee_view::RulesFace) -> baylee_cards_dsl::UseBeyondMana,
) {
    rank(sources, view, wanted, beyond_mana, |source, color| {
        source.colors.contains(&color)
    });
}

/// [`prioritize`] as the client ranks: a permanent's colours are every
/// colour one of its free taps makes, its [`Dear`] mode's beside its own
/// where `free` says that tap costs nothing beyond the tap, both in what it
/// is worth and in how many sources make a colour.
///
/// One tap per permanent keeps a second mode as `dear` even where it costs
/// nothing: Bleachbone Verge's "`{T}`: Add `{W}`. Activate only if you control
/// a Plains or a Swamp" beside its `{B}`. Ranked by `colors` alone it was a
/// mono-black land, worth no more than a Plains when the hand wanted as much
/// white as black, and a tie between them fell to the object order: the
/// Verge paid the generic `{1}` of Ajani's Pridemate beside two Plains, and
/// the Eaten Alive in hand was left without black (report 01a26509). Kept, it
/// pays either. A painland's coloured tap is priced and is not counted: its
/// colour costs a life, and a basic is kept for it as before. The house
/// ranks each tap as a source of its own (`policy::offers_claimed`, no
/// `dear` at ranking), so it keeps [`prioritize`].
pub fn prioritize_every_tap(
    sources: &mut [Source],
    view: &baylee_view::PlayerView,
    wanted: &[ManaCost],
    beyond_mana: &dyn Fn(baylee_view::RulesFace) -> baylee_cards_dsl::UseBeyondMana,
    free: &dyn Fn(ObjectId, Tap) -> bool,
) {
    rank(sources, view, wanted, beyond_mana, |source, color| {
        source.colors.contains(&color)
            || source
                .dear
                .as_ref()
                .is_some_and(|dear| free(source.id, dear.tap) && dear.colors.contains(&color))
    });
}

/// [`prioritize`] with `makes` saying which colours a source counts as
/// making.
fn rank(
    sources: &mut [Source],
    view: &baylee_view::PlayerView,
    wanted: &[ManaCost],
    beyond_mana: &dyn Fn(baylee_view::RulesFace) -> baylee_cards_dsl::UseBeyondMana,
    makes: impl Fn(&Source, ManaColor) -> bool,
) {
    let (supply, demand) = supply_and_demand_by(sources, wanted, &makes);
    for source in sources {
        let colour_value: u32 = ManaColor::ALL
            .into_iter()
            .enumerate()
            .filter(|&(_, color)| makes(source, color))
            .map(|(index, _)| 100_u32.saturating_mul(demand[index]) / supply[index].max(1))
            .fold(0, u32::saturating_add);
        let object = view.object(source.id);
        let creature_value = object
            .filter(|o| o.types.contains(baylee_core::types::TypeSet::CREATURE))
            .map_or(0, |o| {
                20_000 + u32::from(o.power.unwrap_or(0).unsigned_abs()) * 10
            });
        let utility_value = match object.and_then(|o| o.rules).map(beyond_mana) {
            Some(baylee_cards_dsl::UseBeyondMana::Free) => 10_000,
            Some(baylee_cards_dsl::UseBeyondMana::Paid) => 1,
            Some(baylee_cards_dsl::UseBeyondMana::Nothing) | None => 0,
        };
        source.preserve = creature_value.max(utility_value) + colour_value.min(9_000);
    }
}

/// How many sources make each colour, and how many symbols of `wanted` ask
/// for it, by `ManaColor::index`: the scarcity [`prioritize`] ranks by.
fn supply_and_demand(sources: &[Source], wanted: &[ManaCost]) -> ([u32; 6], [u32; 6]) {
    supply_and_demand_by(sources, wanted, &|source, color| {
        source.colors.contains(&color)
    })
}

/// [`supply_and_demand`], with `makes` saying which colours a source makes.
fn supply_and_demand_by(
    sources: &[Source],
    wanted: &[ManaCost],
    makes: &dyn Fn(&Source, ManaColor) -> bool,
) -> ([u32; 6], [u32; 6]) {
    let mut supply = [0_u32; 6];
    let mut demand = [0_u32; 6];
    for (index, color) in ManaColor::ALL.into_iter().enumerate() {
        supply[index] =
            u32::try_from(sources.iter().filter(|s| makes(s, color)).count()).unwrap_or(u32::MAX);
        demand[index] = u32::try_from(
            wanted
                .iter()
                .flat_map(ManaCost::symbols)
                .filter(|symbol| mask_of_set(symbol.colors()).holds(color))
                .count(),
        )
        .unwrap_or(u32::MAX);
    }
    (supply, demand)
}

/// The colour of `colors` the rest of the hand wants most, by the same
/// scarcity [`prioritize`] keeps sources for: what `wanted` asks of a colour
/// over how many `sources` make it. Mana that pays only generic, or floats,
/// is best made in the colour least easily made again. `None` when `colors`
/// is empty; the first of them where nothing in `wanted` asks for any.
#[must_use]
pub fn colour_the_hand_wants(
    colors: &[ManaColor],
    wanted: &[ManaCost],
    sources: &[Source],
) -> Option<ManaColor> {
    let (supply, demand) = supply_and_demand(sources, wanted);
    let worth = |color: ManaColor| {
        let index = color.index();
        100_u32.saturating_mul(demand[index]) / supply[index].max(1)
    };
    // `max_by_key` keeps the last of equals, so the colours are walked
    // backwards for the first of a tie to win, in the order offered.
    colors
        .iter()
        .rev()
        .copied()
        .max_by_key(|&color| worth(color))
}

/// One activation the plan calls for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    /// The permanent to tap.
    pub source: ObjectId,
    /// Which action taps it.
    pub tap: Tap,
    /// The colour to answer with, when the ability asks. `None` when the
    /// source has only one colour and the engine will not ask.
    pub color: Option<ManaColor>,
    /// The colour to answer its second question with, when it asks two: a
    /// Mystic Gate's two mana, each chosen on its own. `None` for every other
    /// step.
    pub second: Option<ManaColor>,
}

/// What one tap of a permanent offers a **mana bubble**.
///
/// Deliberately not a [`Source`]: an ability whose amount is a count of the
/// board ("add X mana of any one color, where X is the number of Allies you
/// control") is no source a plan can spend, and it still asks the player a
/// colour.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Offer {
    /// Which action taps it.
    pub tap: Tap,
    /// The colours it offers a choice between.
    pub colors: Vec<ManaColor>,
    /// How much of the colour one press pours, where that is a number.
    ///
    /// Two readers. [`pours`] gives the pips to a tap whose pour a player can
    /// foresee: Harabaz Druid under a Great Divide Guide offers all five
    /// colours twice, once as one mana and once as X, and X (`None` here) is
    /// a count of the battlefield nothing this side of the engine reads. And
    /// [`stands_for`] folds a tap into pips of its own amount only: one mana
    /// of any colour and three of it are two different buttons.
    pub amount: Option<u8>,
    /// Whether it costs the tap and nothing more, for mana like any other.
    ///
    /// False for a price (Mana Confluence's life, Gemstone Mine's counter, a
    /// land sacrificed) and for mana that does something when it is spent
    /// (Path of Ancestry's scry). A pip is a disc and says neither, so such
    /// a tap leaves the pips to a plain one of the same colour ([`pours`])
    /// and is never folded into them ([`stands_for`]).
    pub plain: bool,
}

/// One pip of a mana bubble: a colour, and the tap that pours it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pour {
    /// The colour the pip is drawn in.
    pub color: ManaColor,
    /// The tap that makes it, and the answer to the engine's question —
    /// [`Step::color`] is `None` where that tap makes this colour and no
    /// other, because then the engine does not ask and an answer to a
    /// question nobody posed aborts the run.
    pub step: Step,
    /// [`Offer::amount`] of the tap that makes it.
    pub amount: Option<u8>,
    /// [`Offer::plain`] of the tap that makes it.
    pub plain: bool,
}

/// Whether the pips already say everything `offer` does, so that listing it
/// beside them would be the same button twice: each of its colours has a
/// pip of the same amount. A second Great Divide Guide's "one mana of any
/// color" beside the first's pips is that; so is a Forest's own `{G}`.
///
/// An offer that is no number is only stood for by pips of its own tap,
/// since two unknown amounts are not known to be equal. So is one that is
/// not [`Offer::plain`]: Mana Confluence under a Chromatic Lantern makes the
/// same five colours twice, once for a life and once for nothing, and which
/// of the two is tapped is the player's to say.
#[must_use]
pub fn stands_for(pips: &[Pour], offer: &Offer) -> bool {
    offer.colors.iter().all(|&color| {
        pips.iter().any(|pip| {
            pip.color == color
                && (pip.step.tap == offer.tap
                    || (offer.plain
                        && pip.plain
                        && offer.amount.is_some()
                        && pip.amount == offer.amount))
        })
    })
}

/// The pips a permanent's taps come to: one per colour, in `ManaColor` order.
///
/// **A permanent taps once**, which is why this is a colour-wise union and
/// not a list of abilities. A Forest under a Chromatic Lantern makes `{G}`
/// twice over — from its own CR 305.6 shortcut and from the grant — and that
/// is one pip, not two.
///
/// Which of the taps wins a colour is the only judgement here, and it is made
/// in four parts, each of which is the same question asked one step further
/// down.
///
/// **A pip that costs what it shows**, first: the tap. A tap with a price
/// ([`Offer::plain`]) makes no pip once a plain one makes any of its colours,
/// however much more it would pour; Havenwood Battleground's `{G}` is not
/// the one that sacrifices the land for two. It keeps its written row, where
/// the price stands. All of it and not colour by colour, so that no tap is
/// half a pip and half a row.
///
/// **A pip a player can foresee**, next. A pip is a promise of that colour
/// and says nothing about how much, so the tap behind it had better be one
/// whose pour is a number — Harabaz Druid under a Great Divide Guide offers
/// all five colours twice over, once as "one mana" and once as "X mana, where
/// X is the number of Allies you control", and a header built out of the
/// second is a header nobody can read. If a fixed tap exists, variable taps
/// remain written abilities, even when they can make additional colors.
/// This prevents an Effigy copying Harabaz from silently hiding "X blue"
/// behind a blue pip that actually makes only one. Without any fixed tap,
/// Harabaz on its own still offers its five-color bubble.
///
/// Then the tap that will **not stop to ask**: a source of one colour is one
/// action, where a source of five is an action and then an answer. Where that
/// ties, the one that makes more; then the intrinsic shortcut wins, for the
/// reason [`plan`] already prefers it — one fewer round trip.
///
/// What this does *not* decide is what becomes of the taps that win nothing.
/// One that makes the same as the winner ([`stands_for`]) is the same button
/// and goes; any other keeps its written row (`abilities::pour_out`).
#[must_use]
pub fn pours(id: ObjectId, offers: &[Offer]) -> Vec<Pour> {
    /// How much a tap makes a player guess and then wait, lower being better.
    fn patience(offer: &Offer) -> (bool, usize, std::cmp::Reverse<Option<u8>>, bool) {
        (
            offer.amount.is_none(),
            offer.colors.len(),
            std::cmp::Reverse(offer.amount),
            matches!(offer.tap, Tap::Ability(_)),
        )
    }
    let plainly = |color: &ManaColor| {
        offers
            .iter()
            .any(|offer| offer.plain && offer.colors.contains(color))
    };
    let offers: Vec<&Offer> = offers
        .iter()
        .filter(|offer| offer.plain || !offer.colors.iter().any(plainly))
        .collect();
    let has_fixed = offers.iter().any(|offer| offer.amount.is_some());
    ManaColor::ALL
        .into_iter()
        .filter_map(|color| {
            let best = offers
                .iter()
                .filter(|offer| !has_fixed || offer.amount.is_some())
                .filter(|offer| offer.colors.contains(&color))
                .min_by_key(|offer| patience(offer))?;
            Some(Pour {
                color,
                step: Step {
                    source: id,
                    tap: best.tap,
                    color: (best.colors.len() > 1).then_some(color),
                    second: None,
                },
                amount: best.amount,
                plain: best.plain,
            })
        })
        .collect()
}

/// The taps that make a spell castable.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Plan {
    /// In the order they should be sent.
    pub steps: Vec<Step>,
    /// What the taps are for.
    ///
    /// Carried rather than re-derived, because the cost [`plan`] was asked
    /// about is not always the one printed on the card: a commander's is the
    /// printed cost plus its tax, and a prompt that went back to the face to
    /// name a price would quote a player two mana under what they are about
    /// to pay. [`plan`] is the only thing that sets it.
    pub cost: ManaCost,
}

impl Plan {
    /// Whether the mana is already floating and nothing needs tapping.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// How many permanents this taps.
    #[must_use]
    pub fn taps(&self) -> usize {
        self.steps.len()
    }
}

/// Finds the taps that pay `cost`, or `None` when nothing here can.
///
/// `pool` is what is already floating and is spent first — it costs nothing
/// and it is about to empty at the end of the step anyway.
///
/// A permanent that pours **several mana of one colour it chooses** —
/// Harabaz Druid's "X mana of any one color" — is tried both ways: as the
/// one mana of any colour rule 3 counts it as, and as all of its mana in
/// each colour it offers. Of the plans that pay, the one with the fewest
/// priced taps, then the fewest taps, then the least worth keeping
/// untapped is taken; a tie keeps the one-mana reading, which is what
/// every board without such a permanent plans.
///
/// A paid mana ability is reached for last, only when nothing pays without
/// one ([`Source::converter`]); its plan's steps are in the order they must
/// be sent, and one that spends a floating mana planned for the spell is not
/// answered.
///
/// Floating mana pays the pips of its own colour where lands can pay the
/// rest, and of the permanents that could pay, the ones least worth keeping
/// are tapped ([`spare`]): `{3}{U}{G}` over a floating `{U}{G}` taps three
/// Forests and keeps the Island the hand's blue needs.
///
/// A step whose cost taps another permanent (Urza's) is given one the plan
/// leaves untapped, and is sent last ([`Source::fodder`]).
#[must_use]
pub fn plan(cost: &ManaCost, pool: &ManaPoolView, sources: &[Source]) -> Option<Plan> {
    fodder::fed(sources, |sources| {
        plain_plan(cost, pool, sources, Settle::Spare)
            .or_else(|| convert::plan(cost, pool, sources))
    })
}

/// [`plan`] as the frozen house reads it (`docs/house-ai.md` §"The frozen
/// reference"; every pinned generation): the matching and its
/// consolidation, with no tapped permanent traded for one worth less
/// ([`spare`], Carbon b4, 12.11.2026). Whether a cost plans at all is the
/// same answer as [`plan`]'s; only which permanents it taps may differ, and
/// the house taps what it tapped when it was frozen.
#[must_use]
pub fn plan_frozen(cost: &ManaCost, pool: &ManaPoolView, sources: &[Source]) -> Option<Plan> {
    plain_plan(cost, pool, sources, Settle::Frozen).or_else(|| convert::plan(cost, pool, sources))
}

/// Mana that may pay the cost being planned and nothing else on the way:
/// restricted mana (CR 106.6) the engine names for this one payment
/// (`LegalActions::restricted_taps`, `restricted_floating`, read by
/// `baylee_ai::spend`).
///
/// It pays the cost's own symbols as any mana does, and never a paid mana
/// ability's cost on the way to them: Great Hall of the Biblioplex's mana may
/// be spent "only to cast an instant or sorcery spell", so it pays Esper
/// Charm and not Study Hall's `{1}`. Some restricted mana could pay that
/// `{1}` (a Powerstone's), and is under-counted here, which is this module's
/// third rule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Earmarked<'a> {
    /// Restricted mana floating that may pay this cost, by colour
    /// (`ManaColor::index`).
    pub floating: [u32; 6],
    /// The taps among the sources whose mana is restricted, by permanent and
    /// action.
    pub taps: &'a [(ObjectId, Tap)],
}

/// [`plan`] with what the engine said restricted mana may pay for: `pool`'s
/// unrestricted mana, `earmarked`'s for this cost alone, and `pool`'s other
/// restricted mana left alone. Unlike [`plan`], restricted mana floating
/// does not keep a paid mana ability out of the plan: what may spend it is
/// known here (Carbon b9: Study Hall's black was never planned while Great
/// Hall's mana floated for instants and sorceries).
#[must_use]
pub fn plan_earmarked(
    cost: &ManaCost,
    pool: &ManaPoolView,
    earmarked: Earmarked<'_>,
    sources: &[Source],
) -> Option<Plan> {
    let mut plain = *pool;
    plain.restricted = [0; 6];
    let counted = with_floating(&plain, &earmarked.floating);
    fodder::fed(sources, |sources| {
        plain_plan(cost, &counted, sources, Settle::Spare)
            .or_else(|| convert::earmarked(cost, &plain, earmarked, sources))
    })
}

/// `pool` with `floating` added to its unrestricted counts.
#[must_use]
pub fn with_floating(pool: &ManaPoolView, floating: &[u32; 6]) -> ManaPoolView {
    let mut out = *pool;
    for color in ManaColor::ALL {
        let at = slot(&mut out, color);
        *at = at.saturating_add(floating[color.index()]);
    }
    out
}

#[derive(Clone, Copy)]
enum PourChoice {
    AsIs,
    Free(ManaColor),
    Dear(ManaColor),
}

fn pour_choices(source: &Source) -> Vec<PourChoice> {
    if source.bundle {
        return Vec::new();
    }
    let mut choices = Vec::new();
    if source.colors.len() > 1 && source.amount > 1 {
        choices.extend(source.colors.iter().copied().map(PourChoice::Free));
    }
    if let Some(dear) = &source.dear
        && dear.amount > 1
    {
        choices.extend(dear.colors.iter().copied().map(PourChoice::Dear));
    }
    if !choices.is_empty() {
        choices.insert(0, PourChoice::AsIs);
    }
    choices
}

fn apply_pour_choice(orig: &Source, target: &mut Source, choice: PourChoice) {
    match choice {
        PourChoice::AsIs => {}
        PourChoice::Free(color) => {
            target.colors = vec![color];
            target.dear = None;
        }
        PourChoice::Dear(color) => {
            if let Some(dear) = &orig.dear {
                target.tap = dear.tap;
                target.colors = vec![color];
                target.amount = dear.amount;
                target.priced = true;
                target.dear = None;
            }
        }
    }
}

/// [`plan`] with no paid mana ability among its answers.
fn plain_plan(
    cost: &ManaCost,
    pool: &ManaPoolView,
    sources: &[Source],
    settle: Settle,
) -> Option<Plan> {
    let pours: Vec<(usize, Vec<PourChoice>)> = sources
        .iter()
        .enumerate()
        .filter_map(|(index, s)| {
            let choices = pour_choices(s);
            (!choices.is_empty()).then_some((index, choices))
        })
        .collect();
    if pours.is_empty() || pours.len() > MAX_POURS {
        return plan_once(cost, pool, sources, settle);
    }
    let mut readings: Vec<Vec<PourChoice>> = vec![Vec::new()];
    for (_, choices) in &pours {
        readings = readings
            .into_iter()
            .flat_map(|reading| {
                choices.iter().copied().map(move |choice| {
                    let mut next = reading.clone();
                    next.push(choice);
                    next
                })
            })
            .collect();
    }
    let price = |found: &Plan| {
        let of = |id: ObjectId| sources.iter().find(|s| s.id == id);
        let priced_taps = found
            .steps
            .iter()
            .filter(|step| {
                of(step.source)
                    .is_some_and(|s| s.priced || s.dear.as_ref().is_some_and(|d| d.tap == step.tap))
            })
            .count();
        let preserve: u64 = found
            .steps
            .iter()
            .filter_map(|step| of(step.source))
            .map(|s| u64::from(s.preserve))
            .sum();
        (priced_taps, found.taps(), preserve)
    };
    let mut best: Option<Plan> = None;
    for reading in readings {
        let mut narrowed = sources.to_vec();
        for ((index, _), &choice) in pours.iter().zip(&reading) {
            apply_pour_choice(&sources[*index], &mut narrowed[*index], choice);
        }
        let Some(mut found) = plan_once(cost, pool, &narrowed, settle) else {
            continue;
        };
        for step in &mut found.steps {
            if let Some(((index, _), &choice)) = pours
                .iter()
                .zip(&reading)
                .find(|((index, _), _)| sources[*index].id == step.source)
            {
                match choice {
                    PourChoice::AsIs => {}
                    PourChoice::Free(color) => {
                        step.color = (sources[*index].colors.len() > 1).then_some(color);
                    }
                    PourChoice::Dear(color) => {
                        if let Some(dear) = &sources[*index].dear {
                            step.color = (dear.colors.len() > 1).then_some(color);
                        }
                    }
                }
            }
        }
        if best.as_ref().is_none_or(|kept| price(&found) < price(kept)) {
            best = Some(found);
        }
    }
    best
}

/// [`plan`], settling as few Phyrexian symbols with 2 life each (CR 107.4f)
/// as needed when the mana sources alone cannot pay their colours.
///
/// Rule 2 still holds whenever the board can pay the coloured pip: [`plan`]
/// is tried first with no life spent at all, and Phyrexian symbols are
/// settled with life in increasing count (`1..=symbols`) only after that
/// returns `None` and only while `2 * count <= life`. The returned [`Plan`]'s
/// `cost` stays the caller's `cost` (with its Phyrexian symbols intact),
/// so prompts and cast-mode rows still quote the printed price.
#[must_use]
pub fn plan_with_life(
    cost: &ManaCost,
    pool: &ManaPoolView,
    sources: &[Source],
    life: i32,
) -> Option<Plan> {
    with_life(cost, life, |cost| plan(cost, pool, sources))
}

/// [`plan_with_life`] with [`plan_earmarked`]'s reading of restricted mana.
#[must_use]
pub fn plan_with_life_earmarked(
    cost: &ManaCost,
    pool: &ManaPoolView,
    earmarked: Earmarked<'_>,
    sources: &[Source],
    life: i32,
) -> Option<Plan> {
    with_life(cost, life, |cost| {
        plan_earmarked(cost, pool, earmarked, sources)
    })
}

/// [`plan_with_life`] over any planner of mana alone.
fn with_life(cost: &ManaCost, life: i32, plan: impl Fn(&ManaCost) -> Option<Plan>) -> Option<Plan> {
    if let Some(found) = plan(cost) {
        return Some(found);
    }
    let symbols = cost.phyrexian_count();
    if symbols == 0 || symbols > 8 || life < 2 {
        return None;
    }
    for paid_with_life in 1..=symbols {
        let life_needed = 2 * i32::try_from(paid_with_life).unwrap_or(i32::MAX);
        if life < life_needed {
            break;
        }
        let mut best: Option<Plan> = None;
        for mask in 1u32..(1u32 << symbols) {
            if mask.count_ones() != paid_with_life {
                continue;
            }
            let settled = cost.with_phyrexian_settled(mask);
            let Some(mut found) = plan(&settled) else {
                continue;
            };
            found.cost = *cost;
            if best.as_ref().is_none_or(|kept| found.taps() < kept.taps()) {
                best = Some(found);
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// How many times the floating pool and `sources` pay `each` on top of
/// `base` (CR 702.33c), or `None` when not even `base` plans here, for the
/// reason [`greatest_x`] gives. A cost is tried fifty times at most, the
/// engine's own ceiling for a repeated additional cost.
#[must_use]
pub fn greatest_repeat(
    base: &ManaCost,
    each: &ManaCost,
    pool: &ManaPoolView,
    sources: &[Source],
) -> Option<u32> {
    plan(base, pool, sources)?;
    Some(
        (1..=50)
            .take_while(|n| plan(&base.combine_n(each, *n), pool, sources).is_some())
            .last()
            .unwrap_or(0),
    )
}

/// The largest X the floating pool and `sources` pay `cost` with, or `None`
/// when `cost` has no X or not even X = 0 plans here.
///
/// A convenience for the X question, never a rule: CR 601.2b lets a player
/// announce any X and the cast is reversed when its total cannot be paid
/// (CR 601.2h), so this only keeps a player from announcing an X the board
/// in front of them cannot pay. `None` for "nothing plans" rather than
/// `Some(0)`, because then the sources are the ones this client cannot read
/// and capping would forbid an X the engine would take.
#[must_use]
pub fn greatest_x(cost: &ManaCost, pool: &ManaPoolView, sources: &[Source]) -> Option<u32> {
    greatest_x_assisted(cost, pool, sources, &Assist::default())
}

/// What pays a spell's mana cost beside mana, read off the board: the
/// creatures convoke taps (CR 702.51a), the artifacts improvise taps
/// (CR 702.126a) and the cards delve exiles (CR 702.66a). The engine counts
/// them for the spell; a planner that counts only mana caps the spell's X
/// short of what the board pays. Chord of Calling beside five Forests, Leaf
/// Gilder and two more green creatures pays X = 5, and the seat was asked
/// X "from 0 to 3", what the Forests and the Gilder's mana pay alone (Carbon
/// b4, attempt 8, q158).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assist {
    /// A creature convoke may tap, as a source of one mana of one of its
    /// colours, which pays `{1}` as well (CR 702.51a).
    pub convoke: Vec<Source>,
    /// The generic mana paid otherwise, one each: a colourless creature
    /// convoked, an artifact improvised, a card delved.
    pub generic: u32,
    /// Colours to which `{X}` in the spell's cost is restricted (Consume
    /// Spirit's "Spend only black mana on X", Soul Burn's black or red).
    pub x_colors: Option<ColorSet>,
}

impl Assist {
    /// What `face`'s convoke, improvise and delve take from `caster`'s board
    /// as `view` shows it: untapped creatures and artifacts that are not
    /// among `sources` (a permanent taps once, for mana or to help), and the
    /// cards in `caster`'s graveyard. Improvise an effect grants for the next
    /// spell is not in the view and is not counted, which under-counts.
    #[must_use]
    pub fn read(
        view: &baylee_view::PlayerView,
        caster: baylee_core::ids::PlayerId,
        face: &baylee_cards_dsl::FaceDef,
        sources: &[Source],
    ) -> Self {
        use baylee_core::types::TypeSet;
        use baylee_view::ObjectStatus;
        let mut out = Self {
            convoke: Vec::new(),
            generic: 0,
            x_colors: face
                .x_mana_colors
                .or_else(|| face.x_mana_color.map(ColorSet::of)),
        };
        if face.convoke || face.improvise {
            for object in view.battlefield_of(caster) {
                if object.status.contains(ObjectStatus::TAPPED)
                    || object.status.contains(ObjectStatus::PHASED_OUT)
                    || sources.iter().any(|source| source.id == object.id)
                {
                    continue;
                }
                if face.convoke && object.types.contains(TypeSet::CREATURE) {
                    if object.colors.is_empty() {
                        out.generic = out.generic.saturating_add(1);
                    } else {
                        out.convoke.push(Source {
                            colors: colors_of(object.colors),
                            ..Source::fixed(object.id, Tap::Intrinsic, ManaColor::Colorless)
                        });
                    }
                } else if face.improvise && object.types.contains(TypeSet::ARTIFACT) {
                    out.generic = out.generic.saturating_add(1);
                }
            }
        }
        if face.delve {
            let buried = view
                .graveyards
                .get(usize::from(caster.get()))
                .map_or(0, Vec::len);
            out.generic = out
                .generic
                .saturating_add(u32::try_from(buried).unwrap_or(u32::MAX));
        }
        out
    }
}

/// [`greatest_x`] with what `assist` pays beside the mana: each convoking
/// creature as one more source, and the rest of the help off the generic
/// part, X's included.
#[must_use]
pub fn greatest_x_assisted(
    cost: &ManaCost,
    pool: &ManaPoolView,
    sources: &[Source],
    assist: &Assist,
) -> Option<u32> {
    greatest_x_by(cost, pool, sources, assist, |total, all| {
        plan(total, pool, all).is_some()
    })
}

/// [`greatest_x_assisted`] with restricted mana that may pay this cast
/// (CR 106.6), as [`plan_earmarked`] reads it: `earmarked`'s floating mana
/// and the restricted taps among `sources` pay the cost's own symbols, X's
/// included, and never a paid mana ability's `{1}`; `pool`'s other
/// restricted mana pays nothing. Vodalian Arcanist's `{C}` for Invoke the
/// Firemind (`{X}{U}{U}{R}`) over a floating `{U}{U}{R}` and two Islands
/// is X = 3, where the Islands alone pay 2 (Carbon b7, attempt 22, q214).
#[must_use]
pub fn greatest_x_earmarked(
    cost: &ManaCost,
    pool: &ManaPoolView,
    earmarked: Earmarked<'_>,
    sources: &[Source],
    assist: &Assist,
) -> Option<u32> {
    let counted = with_floating(pool, &earmarked.floating);
    greatest_x_by(cost, &counted, sources, assist, |total, all| {
        plan_earmarked(total, pool, earmarked, all).is_some()
    })
}

/// The greatest X `pays` pays `cost` at, with what `assist` pays beside the
/// mana, below the ceiling of `counted` (the mana that may pay) and
/// `sources`.
fn greatest_x_by(
    cost: &ManaCost,
    counted: &ManaPoolView,
    sources: &[Source],
    assist: &Assist,
    pays: impl Fn(&ManaCost, &[Source]) -> bool,
) -> Option<u32> {
    if !cost.has_variable() {
        return None;
    }
    let mut all = sources.to_vec();
    all.extend(assist.convoke.iter().cloned());
    let x_symbol = assist.x_colors.and_then(x_color_symbol);
    let pays_at = |x: u32| {
        let total = cost.with_x(x);
        let help = assist.generic.min(total.generic_total());
        let mut after = total.with_less_generic(help);
        if let Some(symbol) = x_symbol {
            let restricted = x.saturating_sub(help).min(after.generic_total());
            after = after
                .with_less_generic(restricted)
                .with_symbol(symbol, restricted);
        }
        pays(&after, &all)
    };
    let ceiling = mana_ceiling(counted, &all).saturating_add(assist.generic);
    // Affordability only shrinks as X grows, so the first X that plans from
    // the top is the greatest. The ceiling is a few dozen at most.
    (0..=ceiling).rev().find(|&x| pays_at(x))
}

fn x_color_symbol(colors: ColorSet) -> Option<ManaSymbol> {
    let bits = colors.bits();
    match bits.count_ones() {
        1 => Some(ManaSymbol::of_color(
            Color::ALL[bits.trailing_zeros() as usize],
        )),
        2 => {
            let first = Color::ALL[bits.trailing_zeros() as usize];
            let rest = bits & (bits - 1);
            let second = Color::ALL[rest.trailing_zeros() as usize];
            Some(ManaSymbol::Hybrid(baylee_core::color::ColorPair::new(
                first, second,
            )))
        }
        _ => None,
    }
}

/// Every mana `pool` and `sources` hold, poured as one colour where a source
/// may: no X past this can be paid, however the pips fall.
fn mana_ceiling(pool: &ManaPoolView, sources: &[Source]) -> u32 {
    let floating = [
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ]
    .into_iter()
    .fold(0_u32, u32::saturating_add);
    let poured = sources
        .iter()
        .map(|s| {
            let free = if s.bundle {
                s.colors.len()
            } else {
                usize::from(s.amount)
            };
            free.max(s.dear.as_ref().map_or(0, |d| usize::from(d.amount)))
                .max(s.converter.as_ref().map_or(0, Converter::mana))
                .saturating_add(s.bonus.len())
        })
        .fold(0_usize, usize::saturating_add);
    floating.saturating_add(u32::try_from(poured).unwrap_or(u32::MAX))
}

/// How many permanents pouring several mana of one chosen colour [`plan`]
/// reads both ways. Each multiplies the plans tried by up to seven; past
/// this many every one is read as one mana, which under-counts and is safe.
const MAX_POURS: usize = 3;

/// How many `{2/C}` symbols of one cost are read every way they can be: past
/// this many, only the all-coloured and the all-generic readings are tried,
/// which under-counts and is safe. No card prints more than three.
const MAX_TWOBRIDS: u32 = 6;

/// One reading of a cost's `{2/C}` symbols (CR 107.4e): bit `i` reads the
/// `i`-th of them, in printed order, as two generic mana, and a clear bit as
/// one mana of its colour.
///
/// Each symbol is paid on its own, so a reading is per symbol and never one
/// answer for the whole cost: Temur Tawnyback's `{2/G}{2/U}{2/R}` beside an
/// Island and four Plains is `{U}` from the Island and two `{2}`s from the
/// Plains, which neither "all coloured" nor "all generic" pays, and the card
/// was never offered (LLM-seat report, 11.11.2026).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Twobrid(u32);

impl Twobrid {
    /// Every `{2/C}` as one mana of its colour.
    const COLOURED: Self = Self(0);

    /// Whether the `i`-th `{2/C}` is read as two generic mana.
    const fn generic(self, i: u32) -> bool {
        i < u32::BITS && self.0 & (1 << i) != 0
    }

    /// How many of them are read as two generic mana.
    const fn generics(self) -> u32 {
        self.0.count_ones()
    }
}

/// The readings of `cost`'s `{2/C}` symbols to try, the coloured halves
/// first: fewer generic readings is fewer mana (one, not two), so the first
/// reading that pays taps the least. A cost without one has one reading.
fn twobrid_readings(cost: &ManaCost) -> Vec<Twobrid> {
    let count = u32::try_from(
        cost.symbols()
            .filter(|s| matches!(s, ManaSymbol::TwoOrColor(_)))
            .count(),
    )
    .unwrap_or(u32::MAX);
    if count == 0 {
        return vec![Twobrid::COLOURED];
    }
    if count > MAX_TWOBRIDS {
        return vec![
            Twobrid::COLOURED,
            Twobrid(u32::MAX >> (u32::BITS - count.min(u32::BITS))),
        ];
    }
    let mut readings: Vec<Twobrid> = (0..1u32 << count).map(Twobrid).collect();
    readings.sort_by_key(|reading| (reading.generics(), reading.0));
    readings
}

/// [`plan`] for one reading of every source.
fn plan_once(
    cost: &ManaCost,
    pool: &ManaPoolView,
    sources: &[Source],
    settle: Settle,
) -> Option<Plan> {
    // `{2/C}` reads two ways and only the player knows which they meant, so
    // each symbol is tried both ways, the coloured halves first (one mana,
    // not two). Everything else has a single reading.
    let readings = twobrid_readings(cost);
    for &reading in &readings {
        let needs = needs(cost, reading)?
            .into_iter()
            .map(|need| permitted(need, pool))
            .collect::<Vec<_>>();
        if let Some(found) = assign(&needs, pool, sources, false, settle) {
            return Some(Plan {
                cost: *cost,
                ..found
            });
        }
    }
    // Only when nothing pays without it: a permanent's priced mode (a
    // painland's coloured tap). Every board that planned before plans the
    // same taps, so the damage is taken only where the colour needs it.
    if !sources.iter().any(|s| s.widened().is_some()) {
        return None;
    }
    for &reading in &readings {
        let needs = needs(cost, reading)?
            .into_iter()
            .map(|need| permitted(need, pool))
            .collect::<Vec<_>>();
        if let Some(found) = assign(&needs, pool, sources, true, settle) {
            return Some(Plan {
                cost: *cost,
                ..found
            });
        }
    }
    None
}

/// The mana colours that may pay `need` out of `pool`: its own, and every
/// colour an effect lets this seat spend as one of them (CR 609.4b).
fn permitted(need: ColorMask, pool: &ManaPoolView) -> ColorMask {
    if need == ColorMask::SNOW {
        return need;
    }
    ManaColor::ALL
        .into_iter()
        .fold(ColorMask::NONE, |mask, actual| {
            if need
                .colors()
                .any(|required| pool.spending.permits(actual, required))
            {
                mask.with(actual)
            } else {
                mask
            }
        })
}

/// A source of one mana in the matching: either floating, or a tap.
struct Unit {
    colors: ColorMask,
    /// The source this unit comes from; `None` for floating mana.
    from: Option<usize>,
    /// Fixed triggered-mana bonus (`Source::bonus`), which does not pick the
    /// source's own colour choice.
    bonus: bool,
}

/// The six mana colours as a bitmask, so a candidacy test is one `&`.
#[derive(Clone, Copy, PartialEq, Eq)]
struct ColorMask(u8);

impl ColorMask {
    const NONE: Self = Self(0);
    /// Every colour, which is what a generic symbol accepts.
    const ANY: Self = Self(0b11_1111);
    /// Not a colour: a unit made by a snow source carries it beside its
    /// colour, and an `{S}` demand asks for it alone.
    const SNOW: Self = Self(0b100_0000);

    fn of(color: ManaColor) -> Self {
        Self(1 << color.index())
    }

    fn with(self, color: ManaColor) -> Self {
        Self(self.0 | Self::of(color).0)
    }

    const fn holds(self, color: ManaColor) -> bool {
        self.0 & (1 << color.index() as u8) != 0
    }

    const fn overlaps(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    const fn count(self) -> u32 {
        self.0.count_ones()
    }

    fn colors(self) -> impl Iterator<Item = ManaColor> {
        ManaColor::ALL.into_iter().filter(move |c| self.holds(*c))
    }
}

fn mask_of(colors: &[ManaColor]) -> ColorMask {
    colors.iter().fold(ColorMask::NONE, |m, c| m.with(*c))
}

fn mask_of_set(set: ColorSet) -> ColorMask {
    set.iter()
        .fold(ColorMask::NONE, |m, c| m.with(ManaColor::from_color(c)))
}

/// Turns a cost into one entry per mana it demands.
///
/// `None` for a cost this side of the wire must not guess at: `{X}` is a
/// number the player chooses, `{S}` is a property of the *source* rather than
/// of the mana, and the silver-bordered symbols are not mana at all. Each
/// `{2/C}` is read as `reading` says.
fn needs(cost: &ManaCost, reading: Twobrid) -> Option<Vec<ColorMask>> {
    let mut out = Vec::new();
    let mut twobrids = 0;
    for symbol in cost.symbols() {
        let generic = matches!(symbol, ManaSymbol::TwoOrColor(_)) && {
            twobrids += 1;
            reading.generic(twobrids - 1)
        };
        if !push_needs(symbol, generic, &mut out) {
            return None;
        }
    }
    Some(out)
}

/// Pushes one entry per mana `symbol` demands, and `false` (pushing nothing)
/// for a symbol this side of the wire must not guess at — [`needs`]'s
/// reasons, one symbol at a time, so [`remainder`] can tell which symbol
/// each entry was printed as. `generic_twobrid` reads a `{2/C}` as two
/// generic mana, and anything else as it is.
fn push_needs(symbol: ManaSymbol, generic_twobrid: bool, out: &mut Vec<ColorMask>) -> bool {
    match symbol {
        ManaSymbol::Generic(n) => {
            for _ in 0..n {
                out.push(ColorMask::ANY);
            }
        }
        ManaSymbol::Colorless => out.push(ColorMask::of(ManaColor::Colorless)),
        ManaSymbol::White => out.push(ColorMask::of(ManaColor::White)),
        ManaSymbol::Blue => out.push(ColorMask::of(ManaColor::Blue)),
        ManaSymbol::Black => out.push(ColorMask::of(ManaColor::Black)),
        ManaSymbol::Red => out.push(ColorMask::of(ManaColor::Red)),
        ManaSymbol::Green => out.push(ColorMask::of(ManaColor::Green)),
        // A hybrid is one mana of either colour. Phyrexian is read as its
        // colour only: paying two life is a decision, not a shortcut.
        ManaSymbol::Hybrid(pair) | ManaSymbol::HybridPhyrexian(pair) => {
            out.push(mask_of_set(ColorSet::of_pair(pair)));
        }
        ManaSymbol::Phyrexian(color) => {
            out.push(ColorMask::of(ManaColor::from_color(color)));
        }
        ManaSymbol::TwoOrColor(color) => {
            if generic_twobrid {
                out.push(ColorMask::ANY);
                out.push(ColorMask::ANY);
            } else {
                out.push(ColorMask::of(ManaColor::from_color(color)));
            }
        }
        // Mana from a snow source (CR 107.4h): only a unit that carries the
        // snow bit fits it, whatever its colour.
        ManaSymbol::Snow => out.push(ColorMask::SNOW),
        ManaSymbol::Variable(_) | ManaSymbol::HalfGeneric | ManaSymbol::Infinite => return false,
    }
    true
}

/// Every mana available: what is floating, then what could be tapped.
///
/// Floating mana comes first so the preference order below reaches for it
/// before it taps anything.
fn units(pool: &ManaPoolView, sources: &[Source], limit: usize, widen: bool) -> Vec<Unit> {
    let mut units = Vec::new();
    for (color, count, snow) in [
        (
            ManaColor::White,
            pool.white,
            pool.snow[ManaColor::White.index()],
        ),
        (
            ManaColor::Blue,
            pool.blue,
            pool.snow[ManaColor::Blue.index()],
        ),
        (
            ManaColor::Black,
            pool.black,
            pool.snow[ManaColor::Black.index()],
        ),
        (ManaColor::Red, pool.red, pool.snow[ManaColor::Red.index()]),
        (
            ManaColor::Green,
            pool.green,
            pool.snow[ManaColor::Green.index()],
        ),
        (
            ManaColor::Colorless,
            pool.colorless,
            pool.snow[ManaColor::Colorless.index()],
        ),
    ] {
        let snow_clamped = snow.min(count);
        let plain_units = usize::try_from(count - snow_clamped)
            .unwrap_or(usize::MAX)
            .min(limit);
        let snow_units = usize::try_from(snow_clamped)
            .unwrap_or(usize::MAX)
            .min(limit);
        let base = ColorMask::of(color);
        for _ in 0..plain_units {
            units.push(Unit {
                colors: base,
                from: None,
                bonus: false,
            });
        }
        let snowy = ColorMask(base.0 | ColorMask::SNOW.0);
        for _ in 0..snow_units {
            units.push(Unit {
                colors: snowy,
                from: None,
                bonus: false,
            });
        }
    }
    for (index, source) in sources.iter().enumerate() {
        let widened = widen.then(|| source.widened()).flatten();
        let mut colors = mask_of(&source.colors);
        if let Some(dear) = widened {
            colors = ColorMask(colors.0 | mask_of(&dear.colors).0);
        }
        if colors == ColorMask::NONE {
            continue;
        }
        let snow = if source.snow {
            ColorMask::SNOW
        } else {
            ColorMask::NONE
        };
        let colors = ColorMask(colors.0 | snow.0);
        if source.bundle {
            // One unit per colour, each holding only *its own* colour. The
            // shared mask above is what makes a choice a choice; a bundle has
            // no choice in it, and a unit that claimed the whole mask could
            // be matched against a pip its colour cannot pay.
            for color in &source.colors {
                units.push(Unit {
                    colors: ColorMask(ColorMask::of(*color).0 | snow.0),
                    from: Some(index),
                    bonus: false,
                });
            }
        } else {
            let count = if widened.is_some() { 1 } else { source.units() };
            for _ in 0..count {
                units.push(Unit {
                    colors,
                    from: Some(index),
                    bonus: false,
                });
            }
        }
        for color in &source.bonus {
            units.push(Unit {
                colors: ColorMask::of(*color),
                from: Some(index),
                bonus: true,
            });
        }
    }
    units
}

/// Matches every demand to a mana, and reports the taps that implies.
///
/// This is Kuhn's algorithm on a tiny bipartite graph — a dozen demands
/// against a dozen sources — which is exact rather than greedy: if any set of
/// taps pays the cost, it finds one. Greedy is what produces the classic
/// misplay of tapping the dual for the generic pip and then having no black.
///
/// Two orderings turn "a matching" into "the matching a player would make":
/// demands are taken most-constrained first, and each demand tries floating
/// mana before any tap, then a **clean** tap before a priced one, then the
/// *least* flexible source that fits — so the land that only makes green pays
/// the green pip and the one that makes anything is still untapped
/// afterwards, and Ancient Tomb's two damage are taken only where no free
/// land fits.
///
/// Price comes before breadth, and the case that decides it is Ancient Tomb
/// beside a Command Tower paying `{1}`: by breadth alone the Tomb goes first
/// (one colour against five) and the player takes two damage with a free
/// land untapped. Payability does not move — Kuhn finds a matching whenever
/// one exists, whatever the order — only which taps it picks.
///
/// An order is per pip, though, and a plan is per permanent, so the matching
/// is followed by [`consolidate`]: price first would otherwise tap the Tower
/// *and* the Tomb for `{2}`, where the Tomb alone pays it and costs the same
/// two damage. And an augmenting path moves a pip to the next unit in that
/// order whatever it is worth, so with [`Settle::Spare`] each consolidation
/// is followed by [`spare`], which trades a tapped permanent for an untapped
/// one worth less wherever the rest still pays.
fn assign(
    needs: &[ColorMask],
    pool: &ManaPoolView,
    sources: &[Source],
    widen: bool,
    settle: Settle,
) -> Option<Plan> {
    let units = units(pool, sources, needs.len(), widen);
    // A widened permanent is priced for every pip: the matcher cannot price
    // a unit per pip, and a clean land should pay ahead of it either way.
    let priced =
        |source: usize| sources[source].priced || (widen && sources[source].widened().is_some());
    if needs.len() > units.len() {
        return None;
    }

    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|&u| {
        let unit = &units[u];
        (
            // Floating first: it is free and it empties at end of step.
            usize::from(unit.from.is_some()),
            unit.from.is_some_and(priced),
            unit.from.map_or(0, |source| sources[source].preserve),
            unit.colors.count(),
            unit.from.unwrap_or(0),
        )
    });

    let mut demands: Vec<usize> = (0..needs.len()).collect();
    demands.sort_by_key(|&n| needs[n].count());

    // `taken[unit]` is the demand holding it.
    let fits = |demand: usize, unit: usize| needs[demand].overlaps(units[unit].colors);
    let mut taken: Vec<Option<usize>> = vec![None; units.len()];
    for &demand in &demands {
        let mut seen = vec![false; units.len()];
        if !augment(demand, &fits, &order, &mut taken, &mut seen) {
            return None;
        }
    }

    let rank = |source: usize| {
        (
            priced(source),
            sources[source].preserve,
            mask_of(&sources[source].colors).count(),
        )
    };
    loop {
        consolidate(needs, &units, &mut taken, sources, &priced);
        if settle == Settle::Frozen || !spare(needs, &units, &mut taken, &order, &rank) {
            break;
        }
    }
    Some(steps(needs, &units, &taken, sources, widen))
}

/// How a matching settles which of the permanents that could pay a pip is
/// tapped, once every pip has a unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Settle {
    /// [`consolidate`] and then [`spare`], until neither changes the plan.
    Spare,
    /// [`consolidate`] alone: the matching as the frozen house reads it
    /// ([`plan_frozen`]).
    Frozen,
}

/// What a permanent is worth keeping untapped, in the matcher's terms:
/// clean before priced, then [`Source::preserve`], then the colours it makes.
type Rank = (bool, u32, u32);

/// Trades one tapped permanent for an untapped one ranked below it, where
/// the rest of the plan still pays: `true` when it made a trade.
///
/// The matching reaches for floating mana first, pip by pip, and an
/// augmenting path frees a unit by moving the pip that holds it on to the
/// next unit in the order, whatever that unit is worth. With `{U}{G}`
/// floating and `{3}{U}{G}` owed, the floating blue and green went to the
/// generic pips, the `{U}` moved onto the only Island and the `{G}` onto a
/// Forest, and two Forests stayed untapped where three paid the `{3}` and
/// the Island was the one blue source a `{U}{G}` card in hand needed (Carbon
/// b4, attempt 4, q247). The order ranks units, and the plan is the
/// permanents it taps.
///
/// So the dearest tapped permanent is offered the cheapest untapped one
/// ranked below it ([`Rank`]): its pips are taken off it and matched again
/// over the floating mana, the permanents the plan taps anyway and the one
/// offered, and nothing else. A trade that pays every pip, and spends no
/// less of the floating mana, is kept. Each one puts a lower-ranked
/// permanent in a higher-ranked one's place, or none in it, so the rounds
/// end; every pip is matched to a unit whose colours fit it, so the plan
/// stays a plan, and the taps never grow.
fn spare(
    needs: &[ColorMask],
    units: &[Unit],
    taken: &mut [Option<usize>],
    order: &[usize],
    rank: &dyn Fn(usize) -> Rank,
) -> bool {
    let tapped: BTreeSet<usize> = units
        .iter()
        .zip(taken.iter())
        .filter_map(|(unit, holder)| holder.and(unit.from))
        .collect();
    let mut dear: Vec<usize> = tapped.iter().copied().collect();
    dear.sort_by_key(|&source| std::cmp::Reverse((rank(source), source)));
    let mut cheap: Vec<usize> = units
        .iter()
        .filter_map(|unit| unit.from)
        .filter(|source| !tapped.contains(source))
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();
    cheap.sort_by_key(|&source| (rank(source), source));
    let floating = |taken: &[Option<usize>]| {
        units
            .iter()
            .zip(taken)
            .filter(|(unit, holder)| unit.from.is_none() && holder.is_some())
            .count()
    };
    let spent = floating(taken);
    for &given in &dear {
        for &offered in cheap.iter().take_while(|&&c| rank(c) < rank(given)) {
            let Some(trial) = trade(given, offered, needs, units, taken, order, &tapped) else {
                continue;
            };
            if floating(&trial) >= spent {
                taken.copy_from_slice(&trial);
                return true;
            }
        }
    }
    false
}

/// The matching with `given`'s pips matched again over the floating mana,
/// the permanents in `tapped` but `given`, and `offered`; `None` when one of
/// them finds no place there.
fn trade(
    given: usize,
    offered: usize,
    needs: &[ColorMask],
    units: &[Unit],
    taken: &[Option<usize>],
    order: &[usize],
    tapped: &BTreeSet<usize>,
) -> Option<Vec<Option<usize>>> {
    let open = |unit: usize| {
        units[unit]
            .from
            .is_none_or(|source| source == offered || (source != given && tapped.contains(&source)))
    };
    let fits =
        |demand: usize, unit: usize| open(unit) && needs[demand].overlaps(units[unit].colors);
    let mut trial = taken.to_vec();
    let mut freed: Vec<usize> = units
        .iter()
        .zip(trial.iter_mut())
        .filter(|(unit, _)| unit.from == Some(given))
        .filter_map(|(_, holder)| holder.take())
        .collect();
    freed.sort_by_key(|&demand| needs[demand].count());
    for demand in freed {
        let mut seen = vec![false; units.len()];
        if !augment(demand, &fits, order, &mut trial, &mut seen) {
            return None;
        }
    }
    Some(trial)
}

/// Gives back every tap whose mana the rest of the plan already makes.
///
/// A permanent that makes two mana is tapped whole, so once it is in the plan
/// its second mana is free — and the matching cannot know that, because its
/// order is fixed before anything is tapped. Two places that shows: price
/// first taps a Command Tower and then an Ancient Tomb for `{2}`, where the
/// Tomb alone pays it for the same two damage; and a Forest listed before a
/// Sol Ring pays half of `{2}` beside it.
///
/// So each round drops one tapped source whose pips all fit on spare mana
/// the plan already has — floating, or the unused half of a permanent it
/// taps anyway — and stops when none does. A priced source is tried first,
/// then the roomiest clean one, which is the one most worth keeping untapped.
/// Every round removes a source, so it ends; and every move is onto a unit
/// whose colours cover the pip, so the plan stays a plan.
fn consolidate(
    needs: &[ColorMask],
    units: &[Unit],
    taken: &mut [Option<usize>],
    sources: &[Source],
    priced: &dyn Fn(usize) -> bool,
) {
    loop {
        let tapped: BTreeSet<usize> = units
            .iter()
            .zip(taken.iter())
            .filter_map(|(unit, holder)| holder.and(unit.from))
            .collect();
        let mut candidates: Vec<usize> = tapped.iter().copied().collect();
        candidates.sort_by_key(|&source| {
            (
                !priced(source),
                std::cmp::Reverse(sources[source].preserve),
                std::cmp::Reverse(mask_of(&sources[source].colors).count()),
                source,
            )
        });
        let Some(moves) = candidates
            .into_iter()
            .find_map(|candidate| rehome(candidate, needs, units, taken, &tapped))
        else {
            return;
        };
        for (from, to, demand) in moves {
            taken[from] = None;
            taken[to] = Some(demand);
        }
    }
}

/// Where each pip `candidate` pays could go instead, or `None` if one of
/// them has nowhere: `(unit it leaves, unit it takes, the pip)`.
///
/// Greedy, most-constrained pip first, over what is spare. A pip it fails to
/// place only means the plan keeps that tap, which is where it started.
fn rehome(
    candidate: usize,
    needs: &[ColorMask],
    units: &[Unit],
    taken: &[Option<usize>],
    tapped: &BTreeSet<usize>,
) -> Option<Vec<(usize, usize, usize)>> {
    let mut held: Vec<(usize, usize)> = units
        .iter()
        .zip(taken)
        .enumerate()
        .filter_map(|(unit, (u, holder))| (u.from == Some(candidate)).then_some((unit, (*holder)?)))
        .collect();
    held.sort_by_key(|&(_, demand)| needs[demand].count());
    let mut spare: Vec<usize> = units
        .iter()
        .enumerate()
        .filter(|(unit, u)| {
            taken[*unit].is_none()
                && u.from
                    .is_none_or(|source| source != candidate && tapped.contains(&source))
        })
        .map(|(unit, _)| unit)
        .collect();
    let mut moves = Vec::with_capacity(held.len());
    for (from, demand) in held {
        let at = spare
            .iter()
            .position(|&unit| needs[demand].overlaps(units[unit].colors))?;
        moves.push((from, spare.remove(at), demand));
    }
    Some(moves)
}

/// One augmenting step of Kuhn's algorithm; `fits` says which unit a demand
/// may take.
fn augment<F: Fn(usize, usize) -> bool>(
    demand: usize,
    fits: &F,
    order: &[usize],
    taken: &mut [Option<usize>],
    seen: &mut [bool],
) -> bool {
    for &unit in order {
        if seen[unit] || !fits(demand, unit) {
            continue;
        }
        seen[unit] = true;
        let free = taken[unit].is_none();
        if free || augment(taken[unit].expect("occupied"), fits, order, taken, seen) {
            taken[unit] = Some(demand);
            return true;
        }
    }
    false
}

/// The amount of `color` in `pool`, to change.
pub(crate) const fn slot(pool: &mut ManaPoolView, color: ManaColor) -> &mut u32 {
    match color {
        ManaColor::White => &mut pool.white,
        ManaColor::Blue => &mut pool.blue,
        ManaColor::Black => &mut pool.black,
        ManaColor::Red => &mut pool.red,
        ManaColor::Green => &mut pool.green,
        ManaColor::Colorless => &mut pool.colorless,
    }
}

/// Turns a matching into the taps it calls for.
fn steps(
    needs: &[ColorMask],
    units: &[Unit],
    taken: &[Option<usize>],
    sources: &[Source],
    widen: bool,
) -> Plan {
    // What only a widened permanent's priced mode makes. A pip is paid the
    // free way wherever the free way can pay it.
    let dear_only = |index: usize| {
        let source = &sources[index];
        match source.widened().filter(|_| widen) {
            Some(dear) => ColorMask(mask_of(&dear.colors).0 & !mask_of(&source.colors).0),
            None => ColorMask::NONE,
        }
    };
    // A source may back several units; it is tapped once, and the colour it
    // is asked for is the one its first assigned unit was matched on.
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut chosen: Vec<Option<ManaColor>> = vec![None; sources.len()];
    for (unit, holder) in units.iter().zip(taken) {
        let (Some(source), Some(demand)) = (unit.from, *holder) else {
            continue;
        };
        used.insert(source);
        if !unit.bonus && chosen[source].is_none() {
            // The demand narrows the choice; anything in the overlap pays it,
            // and the lowest is as good as any and keeps the plan stable.
            let dear = dear_only(source);
            chosen[source] = unit
                .colors
                .colors()
                .filter(|c| needs[demand].holds(*c))
                .min_by_key(|c| dear.holds(*c))
                .or_else(|| unit.colors.colors().next());
        }
    }

    Plan {
        // `plan` overwrites this with the cost the taps were found for;
        // the matching itself has no idea what it was asked to pay.
        cost: ManaCost::ZERO,
        steps: used
            .into_iter()
            .map(|index| {
                let source = &sources[index];
                if let (Some(dear), Some(color)) = (source.widened(), chosen[index])
                    && dear_only(index).holds(color)
                {
                    return Step {
                        source: source.id,
                        tap: dear.tap,
                        color: (dear.colors.len() > 1).then_some(color),
                        second: None,
                    };
                }
                Step {
                    source: source.id,
                    tap: source.tap,
                    // Only a source with a real choice is ever asked. A
                    // bundle has several colours and no choice among them,
                    // so answering one would be answering a question the
                    // engine never asks.
                    color: (!source.bundle && source.colors.len() > 1)
                        .then(|| chosen[index].unwrap_or_else(|| source.colors[0])),
                    second: None,
                }
            })
            .collect(),
    }
}

/// The colour a land with exactly one basic land type taps for (CR 305.6).
///
/// The same rule the engine applies in `casting::intrinsic_mana`, read off the
/// *projected* subtypes — which is the only correct source, because an
/// animated or type-changed land taps for what it is now, not for what it was
/// printed as. `None` for a land with two basic types, which taps for a colour
/// chosen among them ([`basic_land_colors`]); a planner reads that list.
#[must_use]
pub fn basic_land_color(subtypes: &baylee_core::types::SubtypeSet) -> Option<ManaColor> {
    let mut colors = basic_land_colors(subtypes);
    let only = colors.next()?;
    colors.next().is_none().then_some(only)
}

/// Every colour a land's basic land types give it (CR 305.6), one per type,
/// in the order the engine offers them (`casting::intrinsic_mana_colors`).
///
/// A land can gain a type it was not printed with: a Swamp under Yavimaya,
/// Cradle of Growth is a Swamp Forest, and so is a land Evil Presence made a
/// Swamp once Yavimaya came down. Its CR 305.6 shortcut is one mana of
/// either colour, chosen as it is tapped.
pub fn basic_land_colors(
    subtypes: &baylee_core::types::SubtypeSet,
) -> impl Iterator<Item = ManaColor> + '_ {
    use baylee_core::generated::subtypes::land;
    [
        (land::PLAINS, ManaColor::White),
        (land::ISLAND, ManaColor::Blue),
        (land::SWAMP, ManaColor::Black),
        (land::MOUNTAIN, ManaColor::Red),
        (land::FOREST, ManaColor::Green),
    ]
    .into_iter()
    .filter(|(subtype, _)| subtypes.contains(*subtype))
    .map(|(_, color)| color)
}

/// The source the CR 305.6 shortcut is (`LegalActions::mana_abilities`,
/// pressed as `ActivateManaAbility`): one mana of the land's one colour, or of
/// a colour chosen among its basic types' when it has several. `None` for a
/// permanent with no basic land type.
///
/// Both planners read the shortcut through here. They used to read it through
/// [`basic_land_color`], which answers `None` for two types, and so dropped the
/// land altogether: Blooming Marsh made a Swamp by Evil Presence and a Forest
/// by Yavimaya was no source at all, and a `{G}` spell beside it was never
/// offered (NEW-09, 3.11.2026).
#[must_use]
pub fn intrinsic_source(
    id: baylee_core::ids::ObjectId,
    subtypes: &baylee_core::types::SubtypeSet,
) -> Option<Source> {
    let colors: Vec<ManaColor> = basic_land_colors(subtypes).collect();
    (!colors.is_empty()).then_some(Source {
        id,
        tap: Tap::Intrinsic,
        colors,
        amount: 1,
        // One mana of a colour chosen as it is tapped: a choice, not a bundle.
        bundle: false,
        priced: false,
        preserve: 0,
        snow: false,
        dear: None,
        converter: None,
        bonus: Vec::new(),
        fodder: None,
    })
}

/// Every colour in a [`ColorSet`], as mana colours.
#[must_use]
pub fn colors_of(set: ColorSet) -> Vec<ManaColor> {
    set.iter().map(ManaColor::from_color).collect()
}

/// The mana colour a [`Color`] is.
#[must_use]
pub const fn mana_color(color: Color) -> ManaColor {
    ManaColor::from_color(color)
}

#[cfg(test)]
mod large_pool_tests {
    use super::*;
    #[test]
    fn pooled_units_are_bounded_by_the_cost_not_the_pool_size() {
        let pool = ManaPoolView {
            white: u32::MAX,
            blue: u32::MAX,
            black: u32::MAX,
            red: u32::MAX,
            green: u32::MAX,
            colorless: u32::MAX,
            ..ManaPoolView::default()
        };
        assert_eq!(units(&pool, &[], 2, false).len(), 12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land(id: u32, color: ManaColor) -> Source {
        Source::fixed(ObjectId::new(id, 0), Tap::Intrinsic, color)
    }

    fn any_land(id: u32) -> Source {
        Source {
            id: ObjectId::new(id, 0),
            tap: Tap::Ability(0),
            colors: ManaColor::ALL.to_vec(),
            amount: 1,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            converter: None,
            dear: None,
            bonus: Vec::new(),
            fodder: None,
        }
    }

    fn cost(src: &str) -> ManaCost {
        ManaCost::try_parse(src).expect("a valid cost")
    }

    fn empty() -> ManaPoolView {
        ManaPoolView::default()
    }

    #[test]
    fn spending_permissions_plan_actual_mana_without_inventing_source_colors() {
        let mut pool = empty();
        pool.spending.allow(ManaColor::White, ManaColor::Red);
        let sources = [land(1, ManaColor::White)];
        for text in ["{R}", "{R/G}", "{2/R}", "{R/P}", "{R/G/P}"] {
            let found =
                plan(&cost(text), &pool, &sources).expect("white pays this red requirement");
            assert_eq!(tapped(&found), [1]);
            assert_eq!(
                found.steps[0].color, None,
                "a Plains produces white without a question"
            );
            assert_eq!(
                found.cost,
                cost(text),
                "the cost retains its printed colors"
            );
        }
        for text in ["{U}", "{B}", "{G}", "{C}", "{W}{R}"] {
            assert!(plan(&cost(text), &pool, &sources).is_none(), "{text}");
        }
        let choices = [Source {
            colors: vec![ManaColor::White, ManaColor::Blue],
            ..land(2, ManaColor::White)
        }];
        let found = plan(&cost("{R}"), &pool, &choices).unwrap();
        assert_eq!(
            found.steps[0].color,
            Some(ManaColor::White),
            "produce the actual color"
        );
        pool.white = 1;
        assert!(plan(&cost("{R}"), &pool, &sources).unwrap().is_empty());
        let found = plan(&cost("{W}{R}"), &pool, &[land(3, ManaColor::Red)]).unwrap();
        assert_eq!(
            tapped(&found),
            [3],
            "reserve floating white for the white pip"
        );
        pool.white = 0;
        pool.red = 1;
        assert!(
            plan(&cost("{W}"), &pool, &[]).is_none(),
            "permission is one-way"
        );
    }

    fn tapped(plan: &Plan) -> Vec<u32> {
        let mut ids: Vec<u32> = plan.steps.iter().map(|s| s.source.slot()).collect();
        ids.sort_unstable();
        ids
    }

    #[test]
    fn a_generic_payment_preserves_creatures_and_colours_needed_in_hand() {
        use crate::test_support::{ViewBuilder, token};
        let mut forest = token(2, 0, "Forest", 0, 0);
        forest.types = baylee_core::types::TypeSet::LAND;
        let mut island = forest.clone();
        island.id = ObjectId::new(3, 0);
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![token(1, 0, "Mana creature", 4, 4), forest, island])
            .build();
        for reverse in [false, true] {
            let mut sources = vec![
                land(1, ManaColor::Green),
                land(3, ManaColor::Blue),
                land(2, ManaColor::Green),
            ];
            if reverse {
                sources.reverse();
            }
            prioritize(&mut sources, &view, &[cost("{U}{U}")], &|_| {
                baylee_cards_dsl::UseBeyondMana::Nothing
            });
            assert_eq!(
                tapped(&plan(&cost("{1}"), &empty(), &sources).unwrap()),
                vec![2]
            );
            assert_eq!(
                tapped(&plan(&cost("{G}{G}"), &empty(), &sources).unwrap()),
                vec![1, 2],
                "a creature is still available when the cost needs it"
            );
            let pool = ManaPoolView {
                green: 1,
                ..empty()
            };
            assert!(
                plan(&cost("{1}"), &pool, &sources)
                    .unwrap()
                    .steps
                    .is_empty()
            );
        }
    }

    /// Carbon b4, attempt 4, q247: Nimbus Swimmer at X = 3 owed `{3}{U}{G}`
    /// over a floating `{U}{G}`, beside Forests #87, #85, #81, #82 and Island
    /// #100, with Double Major (`{G}{U}`) in hand. The pool pays its own
    /// colours and three Forests the `{3}` (CR 601.2g, 601.2h, 107.3a); the
    /// one plan the seat was offered tapped two Forests and the Island,
    /// because the matching gave the floating mana to the generic pips and
    /// moved `{U}` onto the Island. The frozen house's reading still does,
    /// and taps what it tapped when it was frozen.
    #[test]
    fn floating_mana_pays_its_own_colours_and_the_scarce_land_stays_untapped() {
        use crate::test_support::{ViewBuilder, token};
        let land_object = |id: u32, name: &str| {
            let mut object = token(id, 0, name, 0, 0);
            object.types = baylee_core::types::TypeSet::LAND;
            object
        };
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![
                    land_object(87, "Forest"),
                    land_object(85, "Forest"),
                    land_object(81, "Forest"),
                    land_object(82, "Forest"),
                    land_object(100, "Island"),
                ],
            )
            .build();
        let mut sources = vec![
            land(87, ManaColor::Green),
            land(85, ManaColor::Green),
            land(81, ManaColor::Green),
            land(82, ManaColor::Green),
            land(100, ManaColor::Blue),
        ];
        prioritize(&mut sources, &view, &[cost("{G}{U}")], &|_| {
            baylee_cards_dsl::UseBeyondMana::Nothing
        });
        let pool = ManaPoolView {
            blue: 1,
            green: 1,
            ..empty()
        };
        let owed = cost("{3}{U}{G}");
        let found = plan(&owed, &pool, &sources).expect("three Forests and the pool pay it");
        assert_eq!(found.taps(), 3);
        assert!(
            !tapped(&found).contains(&100),
            "the Island stays untapped: {:?}",
            tapped(&found)
        );
        let frozen = plan_frozen(&owed, &pool, &sources).expect("the same cost plans");
        assert_eq!(frozen.taps(), 3);
        assert!(
            tapped(&frozen).contains(&100),
            "the frozen reading is the record's plan, two Forests and the Island: {:?}",
            tapped(&frozen)
        );
        // Whatever order the lands come in.
        sources.reverse();
        let found = plan(&owed, &pool, &sources).expect("payable");
        assert_eq!(found.taps(), 3);
        assert!(!tapped(&found).contains(&100), "{:?}", tapped(&found));
    }

    /// The trade never makes a plan dearer: a floating `{U}` with nothing in
    /// hand asking for blue and an Island beside two Forests paying `{2}{U}`
    /// spends the pool on the `{U}` and two Forests on the `{2}`; with a
    /// priced land the only other source, the clean one is kept tapped
    /// rather than traded for it; and nothing is traded away from a cost
    /// only the scarce land pays.
    #[test]
    fn the_trade_keeps_the_pool_spent_and_never_reaches_for_a_priced_land() {
        let pool = ManaPoolView { blue: 1, ..empty() };
        let mut island = land(3, ManaColor::Blue);
        island.preserve = 50;
        let sources = [land(1, ManaColor::Green), land(2, ManaColor::Green), island];
        let found = plan(&cost("{2}{U}"), &pool, &sources).expect("payable");
        assert_eq!(tapped(&found), [1, 2]);
        assert_eq!(
            tapped(&plan(&cost("{2}{U}{U}"), &pool, &sources).expect("payable")),
            [1, 2, 3],
            "the second blue needs the Island"
        );
        let tomb = Source {
            priced: true,
            ..land(4, ManaColor::Colorless)
        };
        let sources = [land(1, ManaColor::Green), tomb];
        assert_eq!(
            tapped(&plan(&cost("{1}{U}"), &pool, &sources).expect("payable")),
            [1],
            "the Forest pays the {{1}}, not the priced land"
        );
    }

    /// What convoke, improvise and delve read off the board, and the X it
    /// lets a cost reach: a delve face (Treasure Cruise's) paying `{X}{U}{U}`
    /// over two Islands and three cards in the graveyard reaches X = 3
    /// (CR 702.66a), where the Islands alone pay X = 0.
    /// A green creature convokes as a source of green, a colourless one and
    /// an artifact as `{1}` (CR 702.51a, 702.126a); a tapped one helps with
    /// nothing, and a creature that is a mana source already is counted once.
    #[test]
    fn convoke_improvise_and_delve_raise_the_x_a_board_pays() {
        use crate::test_support::{ViewBuilder, token};
        use baylee_core::types::TypeSet;
        let body = |id: u32, types: TypeSet, colors: ColorSet| {
            let mut object = token(id, 0, "Helper", 1, 1);
            object.types = types;
            object.colors = colors;
            object
        };
        let mut tapped_elf = body(13, TypeSet::CREATURE, ColorSet::of(Color::Green));
        tapped_elf.status = baylee_view::ObjectStatus::TAPPED;
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![
                    body(10, TypeSet::CREATURE, ColorSet::of(Color::Green)),
                    body(
                        11,
                        TypeSet::CREATURE.union(TypeSet::ARTIFACT),
                        ColorSet::EMPTY,
                    ),
                    body(12, TypeSet::ARTIFACT, ColorSet::EMPTY),
                    tapped_elf,
                    body(14, TypeSet::CREATURE, ColorSet::of(Color::Green)),
                ],
            )
            .with_graveyard(
                0,
                vec![
                    token(20, 0, "a", 0, 0),
                    token(21, 0, "b", 0, 0),
                    token(22, 0, "c", 0, 0),
                ],
            )
            .build();
        let card = |name: &str| {
            let index = baylee_cards::decks::by_name(name).expect("in the pool");
            &baylee_cards::by_index(index).expect("a card").faces[0]
        };
        let me = baylee_core::ids::PlayerId::new(0);
        // #14 taps for mana already: a source, and no convoke beside it.
        let elf_mana = land(14, ManaColor::Green);
        let islands = [land(1, ManaColor::Blue), land(2, ManaColor::Blue)];
        let mut sources = islands.to_vec();
        sources.push(elf_mana);

        let knot = Assist::read(&view, me, card("Treasure Cruise"), &islands);
        assert_eq!(
            knot,
            Assist {
                convoke: Vec::new(),
                generic: 3,
                x_colors: None,
            }
        );
        let pool = empty();
        assert_eq!(greatest_x(&cost("{X}{U}{U}"), &pool, &islands), Some(0));
        assert_eq!(
            greatest_x_assisted(&cost("{X}{U}{U}"), &pool, &islands, &knot),
            Some(3)
        );

        let chord = Assist::read(&view, me, card("Chord of Calling"), &sources);
        let convoked: Vec<u32> = chord.convoke.iter().map(|s| s.id.slot()).collect();
        assert_eq!(
            convoked,
            [10],
            "the untapped green creature not already a source"
        );
        assert_eq!(chord.convoke[0].colors, [ManaColor::Green]);
        assert_eq!(chord.generic, 1, "the colourless artifact creature");

        let whir = Assist::read(&view, me, card("Whir of Invention"), &sources);
        assert_eq!(
            whir,
            Assist {
                convoke: Vec::new(),
                generic: 2,
                x_colors: None,
            },
            "both artifacts"
        );
    }

    #[test]
    fn a_cost_already_floating_needs_no_taps() {
        let pool = ManaPoolView {
            green: 1,
            colorless: 1,
            ..empty()
        };
        let found = plan(&cost("{1}{G}"), &pool, &[]).expect("already payable");
        assert!(found.is_empty());
    }

    #[test]
    fn it_taps_exactly_as_many_lands_as_the_cost_asks_for() {
        let sources = [
            land(1, ManaColor::Green),
            land(2, ManaColor::Green),
            land(3, ManaColor::Green),
            land(4, ManaColor::Green),
        ];
        let found = plan(&cost("{2}{G}"), &empty(), &sources).expect("three lands is enough");
        assert_eq!(found.taps(), 3);
    }

    /// A plan remembers the price it was found for.
    ///
    /// The prompt bar quotes it — "Pay {2}{G} and cast", drawn as mana pips
    /// — and it must be the cost `plan` was *asked* about rather than the one
    /// printed on the card: a commander's is the printed cost plus two mana
    /// per previous cast, and a bar that went back to the face would quote a
    /// player a price they are not being charged. The bar used to say "Tap
    /// 3", which named the client's own lands instead of the spell's cost.
    #[test]
    fn a_plan_carries_the_cost_it_was_found_for() {
        let sources = [
            land(1, ManaColor::Green),
            land(2, ManaColor::Green),
            land(3, ManaColor::Green),
        ];
        let asked = cost("{2}{G}");
        let found = plan(&asked, &empty(), &sources).expect("three lands is enough");
        assert_eq!(found.cost, asked);
        assert_eq!(found.cost.to_string(), "{2}{G}");

        // And a plan that taps nothing carries it too, because the price is
        // what the row says and floating mana is still spent.
        let pool = ManaPoolView {
            green: 3,
            ..empty()
        };
        let free = plan(&asked, &pool, &[]).expect("already payable");
        assert!(free.is_empty());
        assert_eq!(free.cost, asked);
    }

    #[test]
    fn not_enough_lands_is_a_real_answer() {
        let sources = [land(1, ManaColor::Green)];
        assert!(plan(&cost("{1}{G}"), &empty(), &sources).is_none());
    }

    #[test]
    fn the_wrong_colours_are_as_good_as_no_lands() {
        let sources = [
            land(1, ManaColor::Red),
            land(2, ManaColor::Red),
            land(3, ManaColor::Red),
        ];
        assert!(plan(&cost("{2}{G}"), &empty(), &sources).is_none());
        // …and the generic part alone is payable by anything.
        assert!(plan(&cost("{2}"), &empty(), &sources).is_some());
    }

    /// The misplay this module exists to avoid: a greedy matcher pays the
    /// generic pip with the only land that makes black and then cannot pay
    /// `{B}`. Kuhn's algorithm backtracks, so it does not happen.
    #[test]
    fn the_generic_pip_does_not_eat_the_only_black_source() {
        let sources = [
            land(1, ManaColor::Black), // the only black
            land(2, ManaColor::Red),
        ];
        let found =
            plan(&cost("{1}{B}"), &empty(), &sources).expect("both lands, correctly paired");
        assert_eq!(tapped(&found), vec![1, 2]);
    }

    /// A land used for more than mana (Karakas) is tapped after a land that
    /// only makes mana, whichever order the two arrive in: the two tied on
    /// colour and fell to the object order (report 30.10.2026). Still
    /// spent when the cost needs it.
    #[test]
    fn a_utility_land_is_tapped_last() {
        use crate::test_support::{ViewBuilder, token};
        let karakas_rules = baylee_view::RulesFace {
            card: baylee_core::ids::CardIndex::new(7),
            face: 0,
        };
        let mut karakas = token(1, 0, "Karakas", 0, 0);
        karakas.types = baylee_core::types::TypeSet::LAND;
        karakas.rules = Some(karakas_rules);
        let mut plains = token(2, 0, "Plains", 0, 0);
        plains.types = baylee_core::types::TypeSet::LAND;
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![karakas, plains])
            .build();
        for reverse in [false, true] {
            let mut sources = vec![land(1, ManaColor::White), land(2, ManaColor::White)];
            if reverse {
                sources.reverse();
            }
            prioritize(&mut sources, &view, &[], &|face| {
                if face == karakas_rules {
                    baylee_cards_dsl::UseBeyondMana::Free
                } else {
                    baylee_cards_dsl::UseBeyondMana::Nothing
                }
            });
            assert_eq!(
                tapped(&plan(&cost("{W}"), &empty(), &sources).unwrap()),
                vec![2],
                "the Plains pays, the Karakas stays up"
            );
            assert_eq!(
                tapped(&plan(&cost("{W}{W}"), &empty(), &sources).unwrap()),
                vec![1, 2],
                "and the Karakas is spent when the cost needs it"
            );
        }
    }

    /// Two Islands, a Darksteel Citadel and a Mind Stone, `{3}` to pay and
    /// Preordain in hand: Mind Stone's draw costs `{1}` of its own, so it
    /// gives way to a colour the hand wants and one Island stays up. With
    /// nothing in hand waiting for blue it breaks the tie and stays up itself
    /// (report 5.11.2026).
    #[test]
    fn a_rock_with_a_paid_ability_gives_way_to_a_colour_the_hand_wants() {
        use crate::test_support::{ViewBuilder, token};
        let stone_rules = baylee_view::RulesFace {
            card: baylee_core::ids::CardIndex::new(7),
            face: 0,
        };
        let mut stone = token(4, 0, "Mind Stone", 0, 0);
        stone.types = baylee_core::types::TypeSet::ARTIFACT;
        stone.rules = Some(stone_rules);
        let lands = [(1, "Island"), (2, "Island"), (3, "Darksteel Citadel")].map(|(id, name)| {
            let mut land = token(id, 0, name, 0, 0);
            land.types = baylee_core::types::TypeSet::LAND;
            land
        });
        let view = ViewBuilder::new(2)
            .with_battlefield(0, lands.into_iter().chain([stone]).collect::<Vec<_>>())
            .build();
        let ranked = |hand: &[ManaCost]| {
            let mut sources = vec![
                land(1, ManaColor::Blue),
                land(2, ManaColor::Blue),
                land(3, ManaColor::Colorless),
                land(4, ManaColor::Colorless),
            ];
            prioritize(&mut sources, &view, hand, &|face| {
                if face == stone_rules {
                    baylee_cards_dsl::UseBeyondMana::Paid
                } else {
                    baylee_cards_dsl::UseBeyondMana::Nothing
                }
            });
            sources
        };
        assert_eq!(
            tapped(&plan(&cost("{3}"), &empty(), &ranked(&[cost("{U}")])).unwrap()),
            vec![1, 3, 4],
            "an Island stays up for the spell"
        );
        assert_eq!(
            tapped(&plan(&cost("{3}"), &empty(), &ranked(&[])).unwrap()),
            vec![1, 2, 3],
            "the rock stays up when no colour is wanted"
        );
    }

    /// Report 01a26509: a land whose second colour is its other tap
    /// (Bleachbone Verge: `{B}`, and `{W}` beside a Plains) is ranked by both
    /// colours in the client's reading, so beside two Plains it is kept for
    /// a `{1}{W}` however much white the hand wants, and whichever comes
    /// first. By its `{B}` alone it tied with a Plains, and the tie went to
    /// the object order. The house's reading ([`prioritize`]) is unchanged.
    #[test]
    fn a_land_whose_other_tap_makes_a_second_colour_is_kept_for_it() {
        use crate::test_support::{ViewBuilder, token};
        let lands = [(1, "Bleachbone Verge"), (2, "Plains"), (3, "Plains")].map(|(id, name)| {
            let mut land = token(id, 0, name, 0, 0);
            land.types = baylee_core::types::TypeSet::LAND;
            land
        });
        let view = ViewBuilder::new(2)
            .with_battlefield(0, lands.into_iter().collect::<Vec<_>>())
            .build();
        let verge = || {
            let mut verge = land(1, ManaColor::Black);
            verge.tap = Tap::Ability(0);
            verge.dear = Some(Dear {
                tap: Tap::Ability(1),
                colors: vec![ManaColor::White],
                amount: 1,
            });
            verge
        };
        let nothing = |_| baylee_cards_dsl::UseBeyondMana::Nothing;
        for hand in [
            [cost("{B}"), cost("{W}"), cost("{0}")],
            [cost("{B}"), cost("{W}"), cost("{W}")],
        ] {
            for reverse in [false, true] {
                let mut sources = vec![
                    verge(),
                    land(2, ManaColor::White),
                    land(3, ManaColor::White),
                ];
                if reverse {
                    sources.reverse();
                }
                let mut house = sources.clone();
                prioritize_every_tap(&mut sources, &view, &hand, &nothing, &|_, _| true);
                assert_eq!(
                    tapped(&plan(&cost("{1}{W}"), &empty(), &sources).unwrap()),
                    vec![2, 3],
                    "{hand:?}, reversed {reverse}"
                );
                prioritize(&mut house, &view, &hand, &nothing);
                let of = |id| house.iter().find(|s| s.id.slot() == id).unwrap().preserve;
                assert_eq!(of(1), 100, "the house values the Verge by its {{B}}");
            }
        }
    }

    /// The other side of the same reading: a painland's coloured tap costs a
    /// life, so it is not counted as the land's colour. Yavimaya Coast beside
    /// a Forest and an Island pays the `{1}` of Elvish Visionary's `{1}{G}`
    /// with its free `{C}`, and the Island stays for the Opt in hand, as
    /// before; counted as free, the Coast would be kept for its green and
    /// blue at a life each.
    #[test]
    fn a_painlands_coloured_tap_is_not_counted_as_its_colour() {
        use crate::test_support::{ViewBuilder, token};
        let lands = [(1, "Forest"), (2, "Island"), (3, "Yavimaya Coast")].map(|(id, name)| {
            let mut land = token(id, 0, name, 0, 0);
            land.types = baylee_core::types::TypeSet::LAND;
            land
        });
        let view = ViewBuilder::new(2)
            .with_battlefield(0, lands.into_iter().collect::<Vec<_>>())
            .build();
        let coast = || {
            let mut coast = land(3, ManaColor::Colorless);
            coast.tap = Tap::Ability(0);
            coast.dear = Some(Dear {
                tap: Tap::Ability(1),
                colors: vec![ManaColor::Green, ManaColor::Blue],
                amount: 1,
            });
            coast
        };
        let painful = |id: ObjectId, tap| !(id.slot() == 3 && tap == Tap::Ability(1));
        let nothing = |_| baylee_cards_dsl::UseBeyondMana::Nothing;
        let hand = [cost("{U}"), cost("{G}")];
        for reverse in [false, true] {
            let ranked = |free: &dyn Fn(ObjectId, Tap) -> bool| {
                let mut sources =
                    vec![land(1, ManaColor::Green), land(2, ManaColor::Blue), coast()];
                if reverse {
                    sources.reverse();
                }
                prioritize_every_tap(&mut sources, &view, &hand, &nothing, free);
                sources
            };
            assert_eq!(
                tapped(&plan(&cost("{1}{G}"), &empty(), &ranked(&painful)).unwrap()),
                vec![1, 3],
                "reversed {reverse}: the Island stays"
            );
            assert_eq!(
                tapped(&plan(&cost("{1}{G}"), &empty(), &ranked(&|_, _| true)).unwrap()),
                vec![1, 2],
                "reversed {reverse}: a free second colour would keep the Coast"
            );
        }
    }

    /// The preference, rather than the correctness: with a choice, the pip is
    /// paid by the land that can do nothing else, and the flexible one is left
    /// alone.
    #[test]
    fn a_flexible_land_is_saved_for_when_it_is_needed() {
        let sources = [any_land(1), land(2, ManaColor::Green)];
        let found = plan(&cost("{G}"), &empty(), &sources).expect("the forest pays it");
        assert_eq!(tapped(&found), vec![2]);
    }

    #[test]
    fn a_land_with_a_choice_is_told_which_colour_to_make() {
        let sources = [any_land(1)];
        let found = plan(&cost("{U}"), &empty(), &sources).expect("it can make blue");
        assert_eq!(found.steps[0].color, Some(ManaColor::Blue));
        // A land with one colour is never asked — the engine does not ask.
        let found = plan(&cost("{G}"), &empty(), &[land(2, ManaColor::Green)]).expect("a forest");
        assert_eq!(found.steps[0].color, None);
    }

    #[test]
    fn floating_mana_is_spent_before_anything_is_tapped() {
        let pool = ManaPoolView {
            green: 1,
            ..empty()
        };
        let sources = [land(1, ManaColor::Green), land(2, ManaColor::Green)];
        let found = plan(&cost("{1}{G}"), &pool, &sources).expect("one land plus the float");
        assert_eq!(found.taps(), 1);
    }

    #[test]
    fn a_hybrid_takes_either_half() {
        let sources = [land(1, ManaColor::Red)];
        assert!(plan(&cost("{G/R}"), &empty(), &sources).is_some());
        let sources = [land(1, ManaColor::Green)];
        assert!(plan(&cost("{G/R}"), &empty(), &sources).is_some());
        let sources = [land(1, ManaColor::Blue)];
        assert!(plan(&cost("{G/R}"), &empty(), &sources).is_none());
    }

    /// `{2/W}` is one white *or* two of anything, and only the player knows
    /// which they meant — so both readings are tried.
    #[test]
    fn a_twobrid_is_paid_the_cheaper_way_it_can_be() {
        let white = [land(1, ManaColor::White)];
        let found = plan(&cost("{2/W}"), &empty(), &white).expect("one white");
        assert_eq!(found.taps(), 1);

        let islands = [land(1, ManaColor::Blue), land(2, ManaColor::Blue)];
        let found = plan(&cost("{2/W}"), &empty(), &islands).expect("two of anything");
        assert_eq!(found.taps(), 2);

        assert!(plan(&cost("{2/W}"), &empty(), &islands[..1]).is_none());
    }

    /// Each `{2/C}` is paid on its own (CR 107.4e), so a cost of several is
    /// paid by a mix: Temur Tawnyback's `{2/G}{2/U}{2/R}` beside an Island
    /// and four Plains is the Island's blue and two Plains for each of the
    /// other two. Read all coloured or all generic, it was paid by neither
    /// and never offered (LLM-seat report, 11.11.2026).
    #[test]
    fn several_twobrids_are_each_read_their_own_way() {
        let board = [
            land(1, ManaColor::Blue),
            land(2, ManaColor::White),
            land(3, ManaColor::White),
            land(4, ManaColor::White),
            land(5, ManaColor::White),
        ];
        let found = plan(&cost("{2/G}{2/U}{2/R}"), &empty(), &board)
            .expect("the Island's blue and two Plains each for green and red");
        assert_eq!(found.taps(), 5);
        assert!(tapped(&found).contains(&1), "the Island pays {{2/U}}");
        assert!(
            plan(&cost("{2/G}{2/U}{2/R}"), &empty(), &board[..4]).is_none(),
            "an Island and three Plains pay one blue and three, not four"
        );

        // The coloured halves first: a Forest, an Island and a Mountain pay
        // it with three taps, never with six.
        let rainbow = [
            land(1, ManaColor::Green),
            land(2, ManaColor::Blue),
            land(3, ManaColor::Red),
            land(4, ManaColor::White),
            land(5, ManaColor::White),
            land(6, ManaColor::White),
        ];
        let found = plan(&cost("{2/G}{2/U}{2/R}"), &empty(), &rainbow).expect("three colours");
        assert_eq!(tapped(&found), vec![1, 2, 3]);
    }

    /// The other two-way symbols are one mana each and need no reading: a
    /// hybrid is either colour symbol by symbol (`{W/U}{W/U}` from a Plains
    /// and an Island), and Phyrexian mana is its colour, symbol by symbol.
    #[test]
    fn hybrids_are_matched_symbol_by_symbol() {
        let board = [land(1, ManaColor::White), land(2, ManaColor::Blue)];
        assert!(plan(&cost("{W/U}{W/U}"), &empty(), &board).is_some());
        assert!(plan(&cost("{W/U}{U/B}"), &empty(), &board).is_some());
        let board = [land(1, ManaColor::Green), land(2, ManaColor::Red)];
        assert!(plan(&cost("{G/P}{R/P}"), &empty(), &board).is_some());
        assert!(plan(&cost("{G/W/P}{R/W/P}"), &empty(), &board).is_some());
    }

    /// Phyrexian mana is read as its colour and never as two life. Life is a
    /// decision; a shortcut that spends it is a shortcut that loses games.
    #[test]
    fn phyrexian_mana_never_spends_life_behind_the_players_back() {
        let sources = [land(1, ManaColor::Blue)];
        assert!(plan(&cost("{U/P}"), &empty(), &sources).is_some());
        let sources = [land(1, ManaColor::Green)];
        assert!(plan(&cost("{U/P}"), &empty(), &sources).is_none());
    }

    /// `{X}` is a number the player picks: not this module's to guess.
    #[test]
    fn costs_this_side_of_the_wire_must_not_guess_at_are_refused() {
        let sources = [land(1, ManaColor::Green), land(2, ManaColor::Green)];
        assert!(plan(&cost("{X}{G}"), &empty(), &sources).is_none());
    }

    /// `{S}` is paid by mana from a snow source, whatever its colour
    /// (CR 107.4h): a snow land pays it, a plain one beside it never does,
    /// and the snow land is kept for it when the generic pips can go to the
    /// plain ones.
    #[test]
    fn snow_is_paid_by_a_snow_source_only() {
        let plain = [land(1, ManaColor::Green), land(2, ManaColor::Green)];
        assert!(plan(&cost("{S}"), &empty(), &plain).is_none());
        let mut snowy = land(3, ManaColor::Colorless);
        snowy.snow = true;
        let sources = [plain[0].clone(), plain[1].clone(), snowy];
        let found = plan(&cost("{1}{S}"), &empty(), &sources).expect("the snow land pays {S}");
        assert_eq!(found.taps(), 2);
        assert!(found.steps.iter().any(|s| s.source == ObjectId::new(3, 0)));
        let found = plan(&cost("{2}{S}"), &empty(), &sources).expect("all three");
        assert_eq!(found.taps(), 3);
        assert!(plan(&cost("{S}{S}"), &empty(), &sources).is_none());
    }

    #[test]
    fn floating_snow_mana_pays_snow_pips_and_preserves_snow_when_plain_floats() {
        let mut pool = empty();
        pool.green = 3;
        pool.snow[ManaColor::Green.index()] = 1;
        assert_eq!(pool.snow_total(), 1);
        let one_snow = plan(&cost("{S}"), &pool, &[]).expect("floating snow pays {S}");
        assert!(one_snow.is_empty());
        assert!(plan(&cost("{S}{S}"), &pool, &[]).is_none());
        let mixed = plan(&cost("{2}{S}"), &pool, &[]).expect("2 plain + 1 snow pays {2}{S}");
        assert!(mixed.is_empty());
    }

    /// A source that makes two of *one chosen* colour pays two pips only of
    /// that one colour. Counting it as two independent mana would build a
    /// plan asking it for `{W}` and `{U}`, which the engine would refuse
    /// halfway through — with the land already tapped. Two of one colour it
    /// does pay, and `{2}` is exactly that (#15, Harabaz Druid).
    #[test]
    fn two_mana_of_one_colour_counts_once_and_a_fixed_pair_counts_twice() {
        let coupled = [Source {
            id: ObjectId::new(1, 0),
            tap: Tap::Ability(0),
            colors: vec![ManaColor::White, ManaColor::Blue],
            amount: 2,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }];
        assert!(plan(&cost("{W}{U}"), &empty(), &coupled).is_none());
        let found = plan(&cost("{2}"), &empty(), &coupled).expect("two of one colour");
        assert_eq!(found.taps(), 1);
        assert_eq!(found.steps[0].color, Some(ManaColor::White));

        let sol_ring = [Source {
            id: ObjectId::new(1, 0),
            tap: Tap::Ability(0),
            colors: vec![ManaColor::Colorless],
            amount: 2,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }];
        let found = plan(&cost("{2}"), &empty(), &sol_ring).expect("two colourless");
        assert_eq!(found.taps(), 1);
    }

    /// A Karoo adds both its colours and is asked nothing; a dual land
    /// carrying the same two is asked which.
    ///
    /// The pair is the whole test, because a single assertion here passes for
    /// the wrong reason. `{W}{U}` is payable only if two units arrive, one of
    /// each colour — and `{W}{W}` must stay unpayable, because a bundle is not
    /// a choice and no amount of needing white makes the blue one white. Drop
    /// `bundle` and the two go wrong in *opposite* directions: the first
    /// becomes unpayable (one unit for a two-pip cost), and the same colours
    /// read as a choice with `amount: 2` would make the second payable, which
    /// taps the land and then cannot pay.
    #[test]
    fn a_bundle_pays_one_pip_of_each_colour_and_never_two_of_one() {
        let chancery = [Source {
            id: ObjectId::new(1, 0),
            tap: Tap::Ability(0),
            colors: vec![ManaColor::White, ManaColor::Blue],
            amount: 2,
            bundle: true,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }];
        let found = plan(&cost("{W}{U}"), &empty(), &chancery).expect("a Karoo pays {W}{U}");
        assert_eq!(found.taps(), 1, "one permanent is one tap");
        assert_eq!(
            found.steps[0].color, None,
            "a bundle offers no choice, so the engine asks for none"
        );
        assert!(
            plan(&cost("{W}{W}"), &empty(), &chancery).is_none(),
            "it makes one of each, not two of either"
        );
    }

    /// Every colour but colourless, which is what "any color" makes.
    fn five() -> Vec<ManaColor> {
        Color::ALL.iter().copied().map(mana_color).collect()
    }

    /// A Command Tower in a five-colour deck: any colour, for the tap.
    fn tower(id: u32) -> Source {
        Source {
            id: ObjectId::new(id, 0),
            tap: Tap::Ability(0),
            colors: five(),
            amount: 1,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }
    }

    /// A Treasure: any colour, and the token goes with it.
    fn treasure(id: u32) -> Source {
        Source {
            priced: true,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            ..tower(id)
        }
    }

    /// Ancient Tomb: `{C}{C}`, and two damage to its controller.
    fn tomb(id: u32) -> Source {
        Source {
            colors: vec![ManaColor::Colorless],
            amount: 2,
            priced: true,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            ..tower(id)
        }
    }

    fn sol_ring(id: u32) -> Source {
        Source {
            colors: vec![ManaColor::Colorless],
            amount: 2,
            ..tower(id)
        }
    }

    /// #165 promised that a tap with a price is reached only where nothing
    /// else can pay, and kept it only between the modes of one permanent.
    /// Across permanents the order was breadth alone, so Ancient Tomb — one
    /// colour against the Tower's five — paid `{1}` and dealt two damage with
    /// a free land standing untapped beside it.
    #[test]
    fn a_priced_tap_waits_behind_every_clean_one_that_fits() {
        let found = plan(&cost("{1}"), &empty(), &[tomb(1), tower(2)]).expect("either pays {1}");
        assert_eq!(tapped(&found), [2], "two damage, with the Tower untapped");

        let sources = [tomb(1), tower(2), land(3, ManaColor::Green)];
        let found = plan(&cost("{2}"), &empty(), &sources).expect("Tower and Forest pay {2}");
        assert_eq!(
            tapped(&found),
            [2, 3],
            "the Tomb paid what two free lands could"
        );
    }

    /// The case that asked for it (#210). A Treasure makes any colour, so it
    /// ties a Command Tower on breadth, and a tie fell to whichever was listed
    /// first — here, on purpose, the Treasure.
    ///
    /// The second half is the counter-proof that price orders and never
    /// refuses: where the Tower alone cannot pay, the Treasure is spent.
    #[test]
    fn a_treasure_is_kept_while_a_free_land_makes_the_colour() {
        let sources = [treasure(1), tower(2)];
        let found = plan(&cost("{G}"), &empty(), &sources).expect("either makes green");
        assert_eq!(
            tapped(&found),
            [2],
            "sacrificed a Treasure for a free land's mana"
        );

        let found = plan(&cost("{G}{G}"), &empty(), &sources).expect("both make green");
        assert_eq!(tapped(&found), [1, 2]);
    }

    /// A permanent that makes two mana is tapped whole, so once it is in a
    /// plan its second mana costs nothing. Price first on its own would tap
    /// the Tower for one pip and then the Tomb for the other, taking the same
    /// two damage and spending the Tower as well; a Forest listed before a
    /// Sol Ring did the same without any price in it at all.
    ///
    /// The last case is the counter-proof: a tap the plan needs stays in it.
    #[test]
    fn a_plan_taps_no_permanent_whose_mana_another_tap_already_makes() {
        let found = plan(&cost("{2}"), &empty(), &[tomb(1), tower(2)]).expect("the Tomb pays {2}");
        assert_eq!(
            tapped(&found),
            [1],
            "tapped the Tower for mana the Tomb made anyway"
        );

        let sources = [land(1, ManaColor::Green), sol_ring(2)];
        let found = plan(&cost("{2}"), &empty(), &sources).expect("Sol Ring pays {2}");
        assert_eq!(tapped(&found), [2], "tapped the Forest beside a Sol Ring");

        let found = plan(&cost("{2}{G}"), &empty(), &sources).expect("both pay {2}{G}");
        assert_eq!(tapped(&found), [1, 2], "dropped a tap the plan needed");
    }

    /// The steps come back in the order the sources were given, whatever the
    /// matcher preferred and whatever `consolidate` gave back.
    ///
    /// A contract rather than an accident of `steps` walking a set of
    /// indices: the house AI puts a restricted source last and relies on it
    /// being the last tap (#223), because mana that may only be spent on some
    /// spells, once floating, is counted by no plan. The ids run against the
    /// slice here so a sorted answer cannot pass for an ordered one.
    #[test]
    fn the_steps_come_back_in_the_order_the_sources_were_given() {
        let order =
            |found: &Plan| -> Vec<u32> { found.steps.iter().map(|s| s.source.slot()).collect() };

        // The Tower pays white, the Forest green and the Sol Ring both
        // generics; the Treasure, listed last, is never reached.
        let sources = [
            tower(9),
            sol_ring(5),
            land(3, ManaColor::Green),
            treasure(1),
        ];
        let found = plan(&cost("{2}{W}{G}"), &empty(), &sources).expect("payable");
        assert_eq!(order(&found), [9, 5, 3]);

        // The Forest is matched for a generic and then given back to the
        // Sol Ring's second mana; what is left keeps the slice's order.
        let sources = [tower(9), land(7, ManaColor::Green), sol_ring(5)];
        let found = plan(&cost("{2}{W}"), &empty(), &sources).expect("payable");
        assert_eq!(order(&found), [9, 5]);
    }

    #[test]
    fn a_zero_cost_spell_taps_nothing() {
        let sources = [land(1, ManaColor::Green)];
        let found = plan(&ManaCost::ZERO, &empty(), &sources).expect("free");
        assert!(found.is_empty());
    }

    /// Colourless `{C}` is a colour like any other here, and generic is not
    /// payable by wishing: a five-colour land pays `{C}` only if it makes it.
    #[test]
    fn colourless_is_not_the_same_as_generic() {
        let five = [Source {
            id: ObjectId::new(1, 0),
            tap: Tap::Ability(0),
            colors: Color::ALL.iter().copied().map(mana_color).collect(),
            amount: 1,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }];
        assert!(plan(&cost("{1}"), &empty(), &five).is_some());
        assert!(plan(&cost("{C}"), &empty(), &five).is_none());
    }

    #[test]
    fn a_land_taps_for_the_one_basic_type_it_projects() {
        use baylee_core::generated::subtypes::land;
        use baylee_core::types::SubtypeSet;

        let forest = SubtypeSet::from_slice(&[land::FOREST]);
        assert_eq!(basic_land_color(&forest), Some(ManaColor::Green));

        // Two types are a choice, not one colour: `basic_land_color` declines,
        // and the shortcut's source offers both (NEW-09).
        let shrine = SubtypeSet::from_slice(&[land::PLAINS, land::SWAMP]);
        assert_eq!(basic_land_color(&shrine), None);
        assert_eq!(basic_land_color(&SubtypeSet::EMPTY), None);
        let id = baylee_core::ids::ObjectId::new(1, 0);
        let swamp_forest = SubtypeSet::from_slice(&[land::FOREST, land::SWAMP]);
        let source = intrinsic_source(id, &swamp_forest).expect("two basic types");
        assert_eq!(source.colors, vec![ManaColor::Black, ManaColor::Green]);
        assert!(!source.bundle, "one mana of either, not both");
        assert_eq!(
            intrinsic_source(id, &forest),
            Some(Source::fixed(id, Tap::Intrinsic, ManaColor::Green))
        );
        assert_eq!(intrinsic_source(id, &SubtypeSet::EMPTY), None);
    }

    /// A Forest under a Chromatic Lantern: five pips, and the green one is
    /// the land's **own** tap.
    ///
    /// The whole judgement in [`pours`], as arithmetic. Both taps make green;
    /// the grant would stop and ask which colour and the CR 305.6 shortcut
    /// would not, so green is poured by the shortcut and the other four by
    /// the grant. Backwards, it costs a round trip and a colour prompt for
    /// the one colour the land prints on itself.
    #[test]
    fn a_granted_any_colour_fills_in_round_the_lands_own_mana() {
        let id = ObjectId::new(4, 0);
        let offers = vec![
            Offer {
                tap: Tap::Ability(u32::MAX),
                colors: vec![
                    ManaColor::White,
                    ManaColor::Blue,
                    ManaColor::Black,
                    ManaColor::Red,
                    ManaColor::Green,
                ],
                amount: Some(1),
                plain: true,
            },
            Offer {
                tap: Tap::Intrinsic,
                colors: vec![ManaColor::Green],
                amount: Some(1),
                plain: true,
            },
        ];
        let poured = pours(id, &offers);
        assert_eq!(
            poured.iter().map(|p| p.color).collect::<Vec<_>>(),
            vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green
            ],
            "one pip per colour, in WUBRG order"
        );
        let green = poured.last().expect("five pips");
        assert_eq!(green.step.tap, Tap::Intrinsic, "green is the land's own");
        assert_eq!(
            green.step.color, None,
            "and a one-colour tap is never asked which colour"
        );
        let white = poured.first().expect("five pips");
        assert_eq!(white.step.tap, Tap::Ability(u32::MAX), "white is the grant");
        assert_eq!(
            white.step.color,
            Some(ManaColor::White),
            "which does ask, and the answer is already in hand"
        );
        assert!(poured.iter().all(|p| p.step.source == id));
    }

    /// Nothing to choose is not a bubble, and [`pours`] says so by answering
    /// with one pip: a Plains stays on the one-tap path it has always been on.
    #[test]
    fn a_source_of_one_colour_comes_to_one_pip() {
        let id = ObjectId::new(5, 0);
        let offers = vec![Offer {
            tap: Tap::Intrinsic,
            colors: vec![ManaColor::White],
            amount: Some(1),
            plain: true,
        }];
        let poured = pours(id, &offers);
        assert_eq!(poured.len(), 1);
        assert_eq!(poured[0].color, ManaColor::White);
        assert_eq!(poured[0].step.color, None);
        assert!(pours(id, &[]).is_empty());
    }

    /// Every colour, and no number behind any of them.
    ///
    /// Harabaz Druid on its own: nothing else covers a single one of the five
    /// colours, so the unpredictable tap takes every pip and the creature is
    /// a bubble. The owner asked for that in as many words — *"Artefakte und
    /// Kreaturen, die nur Mana Ability haben"* — and it is the half of the
    /// rule that a plain "refuse what cannot be counted" would have lost.
    #[test]
    fn a_tap_no_one_can_count_still_pours_where_nothing_else_does() {
        let id = ObjectId::new(6, 0);
        let offers = vec![Offer {
            tap: Tap::Ability(0),
            colors: ManaColor::ALL
                .into_iter()
                .filter(|c| *c != ManaColor::Colorless)
                .collect(),
            amount: None,
            plain: true,
        }];
        let poured = pours(id, &offers);
        assert_eq!(poured.len(), 5, "one pip per colour it offers");
        assert!(poured.iter().all(|p| p.step.tap == Tap::Ability(0)));
    }

    /// The same tap beside one that pours a number, and it loses every
    /// colour.
    ///
    /// Harabaz Druid under a Great Divide Guide, which is what the owner
    /// reported: two taps, the same five colours, and one pip per colour to
    /// share between them. The pips go to the grant — one mana of whichever
    /// colour is pressed, which is what a pip claims — and the Druid's own
    /// ability wins nothing here precisely so that the sheet can give it its
    /// sentence back instead of folding it away.
    #[test]
    fn a_countable_tap_takes_the_pips_from_one_that_is_not() {
        let id = ObjectId::new(7, 0);
        let every: Vec<ManaColor> = ManaColor::ALL
            .into_iter()
            .filter(|c| *c != ManaColor::Colorless)
            .collect();
        let offers = vec![
            Offer {
                tap: Tap::Ability(0),
                colors: every.clone(),
                amount: None,
                plain: true,
            },
            Offer {
                tap: Tap::Ability(u32::MAX),
                colors: every,
                amount: Some(1),
                plain: true,
            },
        ];
        let poured = pours(id, &offers);
        assert_eq!(poured.len(), 5);
        assert!(
            poured.iter().all(|p| p.step.tap == Tap::Ability(u32::MAX)),
            "every pip is the tap whose pour is a number: {poured:?}"
        );
        assert!(
            poured.iter().all(|p| p.step.color.is_some()),
            "a five-colour tap is asked which colour, and the answer is in hand"
        );
    }

    /// Two grants of one mana of any colour are one set of pips, and a tap that
    /// makes another amount is not hidden behind them.
    #[test]
    fn pips_stand_for_every_tap_that_makes_the_same() {
        let id = ObjectId::new(8, 0);
        let every: Vec<ManaColor> = ManaColor::ALL
            .into_iter()
            .filter(|c| *c != ManaColor::Colorless)
            .collect();
        let any = |tap, amount| Offer {
            tap,
            colors: every.clone(),
            amount,
            plain: true,
        };
        let own = Offer {
            tap: Tap::Intrinsic,
            colors: vec![ManaColor::Green],
            amount: Some(1),
            plain: true,
        };
        let (first, second) = (
            any(Tap::Ability(u32::MAX), Some(1)),
            any(Tap::Ability(u32::MAX - 1), Some(1)),
        );
        let pips = pours(id, &[own.clone(), first.clone(), second.clone()]);
        assert_eq!(pips.len(), 5);
        for offer in [&own, &first, &second] {
            assert!(stands_for(&pips, offer), "{offer:?}");
        }
        assert!(
            !stands_for(&pips, &any(Tap::Ability(1), Some(3))),
            "three mana are another button than one"
        );
        assert!(
            !stands_for(&pips, &any(Tap::Ability(2), None)),
            "X is not known to be one"
        );
        let more = pours(id, &[first, any(Tap::Ability(1), Some(3))]);
        assert!(
            more.iter().all(|pip| pip.amount == Some(3)),
            "of two equal questions the pips ask the one that makes more"
        );
    }

    /// A tap with a price and a plain one that make the same: the pips are
    /// the plain one's in whichever order the engine lists the two, and the
    /// priced one is not said to be on screen already.
    #[test]
    fn a_price_is_never_behind_a_pip_that_is_free_elsewhere() {
        let id = ObjectId::new(8, 0);
        let every: Vec<ManaColor> = ManaColor::ALL
            .into_iter()
            .filter(|c| *c != ManaColor::Colorless)
            .collect();
        let offer = |tap, colors: &[ManaColor], amount, plain| Offer {
            tap,
            colors: colors.to_vec(),
            amount: Some(amount),
            plain,
        };
        let free = offer(Tap::Ability(u32::MAX), &every, 1, true);
        let green = &[ManaColor::Green];
        for priced in [
            offer(Tap::Ability(0), &every, 1, false),
            // Fewer colours or more mana wins a pip only among equals.
            offer(Tap::Ability(0), green, 1, false),
            offer(Tap::Ability(0), green, 2, false),
            offer(Tap::Ability(0), &every, 3, false),
        ] {
            for order in [[&priced, &free], [&free, &priced]] {
                let pips = pours(id, &order.map(Clone::clone));
                assert_eq!(pips.len(), 5, "{order:?}");
                assert!(pips.iter().all(|p| p.step.tap == free.tap), "{pips:?}");
                assert!(!stands_for(&pips, &priced), "{order:?}");
                assert!(stands_for(&pips, &free), "{order:?}");
            }
        }

        // Alone it is the bubble it always was, and beside a tap of another
        // colour it keeps its pips.
        let alone = offer(Tap::Ability(0), &every, 1, false);
        assert!(stands_for(&pours(id, std::slice::from_ref(&alone)), &alone));
        let colorless = offer(Tap::Ability(1), &[ManaColor::Colorless], 1, true);
        let pips = pours(id, &[colorless.clone(), alone.clone()]);
        assert_eq!(pips.len(), 6);
        assert!(stands_for(&pips, &alone) && stands_for(&pips, &colorless));

        // Two prices are not known to be one.
        let other = offer(Tap::Ability(1), &every, 1, false);
        let pips = pours(id, &[alone, other.clone()]);
        assert!(!stands_for(&pips, &other));
    }

    /// A Harabaz Druid: "`{T}`: Add X mana of any one color, where X is the
    /// number of Allies you control", read off a board of three Allies.
    fn harabaz(id: u32) -> Source {
        Source {
            id: ObjectId::new(id, 0),
            tap: Tap::Ability(0),
            colors: vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green,
            ],
            amount: 3,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        }
    }

    /// Report 15: three mana of one chosen colour pay three pips of that
    /// colour, with one tap that answers the colour question. Before the
    /// fix `plan` counted the source as one mana, so `{G}{G}{G}` had no plan.
    #[test]
    fn harabaz_druid_alone_pays_three_pips_of_one_colour_with_one_tap() {
        let sources = [harabaz(1)];
        let found = plan(&cost("{G}{G}{G}"), &empty(), &sources).expect("three green");
        assert_eq!(found.taps(), 1);
        assert_eq!(found.steps[0].source, ObjectId::new(1, 0));
        assert_eq!(found.steps[0].color, Some(ManaColor::Green));
        let found = plan(&cost("{3}"), &empty(), &sources).expect("three generic");
        assert_eq!(found.taps(), 1);
    }

    /// Report 15: the three mana are of *one* colour, so the Druid alone does
    /// not pay two different pips (an over-count would plan `{G}` and `{U}`
    /// out of one tap, which the engine refuses halfway through).
    #[test]
    fn harabaz_druid_alone_does_not_pay_two_different_colours() {
        let sources = [harabaz(1)];
        assert!(plan(&cost("{G}{U}"), &empty(), &sources).is_none());
        assert!(plan(&cost("{W}{G}{G}"), &empty(), &sources).is_none());
    }

    /// Report 15: beside a Plains, the Druid pours its two green into `{G}{G}`
    /// and the Plains pays `{W}`; the Druid's step answers Green.
    #[test]
    fn harabaz_druid_beside_a_plains_pays_white_green_green_with_two_taps() {
        let sources = [harabaz(1), land(2, ManaColor::White)];
        let found = plan(&cost("{W}{G}{G}"), &empty(), &sources).expect("W and GG");
        assert_eq!(found.taps(), 2);
        assert_eq!(tapped(&found), [1, 2]);
        let druid = found
            .steps
            .iter()
            .find(|s| s.source == ObjectId::new(1, 0))
            .expect("the Druid is tapped");
        assert_eq!(druid.color, Some(ManaColor::Green));
    }

    /// Report 15: `{1}{G}{G}` is three mana, which the Druid alone makes; a
    /// Forest beside it does not make the plan tap both.
    #[test]
    fn harabaz_druid_beside_a_forest_pays_one_green_green_with_one_tap() {
        let sources = [harabaz(1), land(2, ManaColor::Green)];
        let found = plan(&cost("{1}{G}{G}"), &empty(), &sources).expect("three mana");
        assert_eq!(found.taps(), 1, "{found:?}");
        assert_eq!(tapped(&found), [1]);
        assert_eq!(found.steps[0].color, Some(ManaColor::Green));
    }

    /// Report 26 (did not reproduce; pinned so it stays that way): floating
    /// mana is spent before any tap for a cost shaped like an activation.
    /// With `{C}` floating, `{1}{B}{G}` taps the Forest and the Swamp only,
    /// never the five-colour creature (a Sylvan Caryatid) or the colourless
    /// land.
    #[test]
    fn floating_mana_pays_the_generic_pip_before_a_creature_or_a_colourless_land_taps() {
        let mut pool = empty();
        pool.colorless = 1;
        let caryatid = Source {
            colors: vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green,
            ],
            // A creature's tier (`prioritize`).
            preserve: 20_000,
            ..any_land(1)
        };
        let sources = [
            caryatid,
            land(3, ManaColor::Green),
            land(4, ManaColor::Black),
            land(5, ManaColor::Colorless),
        ];
        let found = plan(&cost("{1}{B}{G}"), &pool, &sources).expect("payable");
        assert_eq!(tapped(&found), [3, 4]);
    }

    /// Report 20: `{X}{G}{G}` with five Forests leaves three for X.
    #[test]
    fn greatest_x_is_what_the_forests_pay_beyond_the_coloured_pips() {
        let forests: Vec<Source> = (1..=5).map(|id| land(id, ManaColor::Green)).collect();
        assert_eq!(greatest_x(&cost("{X}{G}{G}"), &empty(), &forests), Some(3));
    }

    /// Report 20: floating mana counts toward X as the taps do.
    #[test]
    fn greatest_x_counts_the_floating_pool() {
        let mut pool = empty();
        pool.green = 1;
        let forests = [land(1, ManaColor::Green), land(2, ManaColor::Green)];
        assert_eq!(greatest_x(&cost("{X}{G}{G}"), &pool, &forests), Some(1));
    }

    /// Restricted mana that may pay the cast counts toward its X, earmarked
    /// for it (CR 106.6, 107.3a): Invoke the Firemind (`{X}{U}{U}{R}`) over a
    /// floating `{U}{U}{R}`, two Islands and Vodalian Arcanist's `{C}`
    /// reaches X = 3, the Islands alone X = 2 (Carbon b7, attempt 22, q214).
    /// The same `{C}` floating counts where it is earmarked, and restricted
    /// mana floating that nobody named for the cast pays nothing.
    #[test]
    fn greatest_x_counts_restricted_mana_earmarked_for_the_cast() {
        let mut pool = empty();
        pool.blue = 2;
        pool.red = 1;
        let firemind = cost("{X}{U}{U}{R}");
        let islands = [land(1, ManaColor::Blue), land(2, ManaColor::Blue)];
        let arcanist = Source::fixed(ObjectId::new(3, 0), Tap::Ability(0), ManaColor::Colorless);
        let taps = [(arcanist.id, arcanist.tap)];
        let mut sources = islands.to_vec();
        sources.push(arcanist);
        let alone = Assist::default();
        assert_eq!(
            greatest_x_assisted(&firemind, &pool, &islands, &alone),
            Some(2)
        );
        let tapped = Earmarked {
            floating: [0; 6],
            taps: &taps,
        };
        assert_eq!(
            greatest_x_earmarked(&firemind, &pool, tapped, &sources, &alone),
            Some(3)
        );
        let mut floated = pool;
        floated.restricted[ManaColor::Colorless.index()] = 1;
        assert_eq!(
            greatest_x_earmarked(&firemind, &floated, Earmarked::default(), &islands, &alone),
            Some(2),
            "restricted mana nobody named for the cast pays nothing"
        );
        let mut colourless = [0; 6];
        colourless[ManaColor::Colorless.index()] = 1;
        let named = Earmarked {
            floating: colourless,
            taps: &[],
        };
        assert_eq!(
            greatest_x_earmarked(&firemind, &floated, named, &islands, &alone),
            Some(3)
        );
    }

    /// A multikicker on top of a spell: five Forests pay {G}{G} and {1}{G}
    /// once, and a pip the sources cannot make stops the count at nought.
    #[test]
    fn greatest_repeat_is_what_the_sources_pay_beyond_the_spell() {
        let forests: Vec<Source> = (1..=5).map(|id| land(id, ManaColor::Green)).collect();
        assert_eq!(
            greatest_repeat(&cost("{G}{G}"), &cost("{1}{G}"), &empty(), &forests),
            Some(1)
        );
        assert_eq!(
            greatest_repeat(&cost("{G}{G}"), &cost("{U}"), &empty(), &forests),
            Some(0)
        );
        assert_eq!(
            greatest_repeat(&cost("{U}"), &cost("{G}"), &empty(), &forests),
            None,
            "not even the spell plans: the engine's range stands"
        );
    }

    /// Report 20: a cost with no X has no greatest X.
    #[test]
    fn greatest_x_is_none_for_a_cost_without_x() {
        let forests = [land(1, ManaColor::Green), land(2, ManaColor::Green)];
        assert_eq!(greatest_x(&cost("{G}{G}"), &empty(), &forests), None);
    }

    /// Report 20: where not even X = 0 plans the sources are unreadable
    /// here, so there is no cap (`None`), never `Some(0)`.
    #[test]
    fn greatest_x_is_none_when_not_even_zero_is_payable() {
        let forests = [land(1, ManaColor::Green)];
        assert_eq!(greatest_x(&cost("{X}{G}{G}"), &empty(), &forests), None);
    }

    /// Reports 15 and 20 together: the Druid's three green plus two Forests
    /// is five mana, so `{X}{G}{G}` has X = 3.
    #[test]
    fn greatest_x_counts_a_harabaz_druids_mana() {
        let sources = [
            harabaz(1),
            land(2, ManaColor::Green),
            land(3, ManaColor::Green),
        ];
        assert_eq!(greatest_x(&cost("{X}{G}{G}"), &empty(), &sources), Some(3));
    }

    /// Report 20: each X in the cost is paid for, so `{X}{X}{G}` with five
    /// Forests has X = 2.
    #[test]
    fn greatest_x_pays_every_x_in_the_cost() {
        let forests: Vec<Source> = (1..=5).map(|id| land(id, ManaColor::Green)).collect();
        assert_eq!(greatest_x(&cost("{X}{X}{G}"), &empty(), &forests), Some(2));
    }

    /// Phyrexian Metamorph (`{3}{U/P}`): three Forests and 20 life plan the
    /// three Forests for `{3}` when no blue source exists, keeping the full
    /// printed cost on the plan; with 1 life it remains `None`.
    #[test]
    fn plan_with_life_settles_phyrexian_when_off_colour_lands_pay_generic() {
        let forests: Vec<Source> = (1..=3).map(|id| land(id, ManaColor::Green)).collect();
        let metamorph = cost("{3}{U/P}");
        assert!(plan(&metamorph, &empty(), &forests).is_none());
        let found = plan_with_life(&metamorph, &empty(), &forests, 20).expect("3 generic + 2 life");
        assert_eq!(tapped(&found), [1, 2, 3]);
        assert_eq!(found.cost, metamorph);
        assert!(plan_with_life(&metamorph, &empty(), &forests, 1).is_none());
    }

    /// Rule 2 still holds when a blue source is present: `plan_with_life`
    /// prefers paying `{U/P}` with mana over spending life.
    #[test]
    fn plan_with_life_prefers_mana_when_colour_is_available() {
        let sources = [
            land(1, ManaColor::Green),
            land(2, ManaColor::Green),
            land(3, ManaColor::Green),
            land(4, ManaColor::Blue),
        ];
        let metamorph = cost("{3}{U/P}");
        let found = plan_with_life(&metamorph, &empty(), &sources, 20).expect("payable with mana");
        assert_eq!(found.taps(), 4);
        assert!(tapped(&found).contains(&4));
    }

    /// Wild Growth / Fertile Ground (`bonus` rider on a land's tap): one tap
    /// of a White/Blue dual enchanted with Wild Growth (`+{G}`) pays `{W}{G}`
    /// (answering White on the land) and `{2}`, and never `{W}{U}`.
    #[test]
    fn wild_growth_bonus_on_a_dual_land_pays_two_mana_with_one_tap() {
        let enchanted = [Source {
            id: ObjectId::new(1, 0),
            tap: Tap::Ability(0),
            colors: vec![ManaColor::White, ManaColor::Blue],
            amount: 1,
            bundle: false,
            priced: false,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: vec![ManaColor::Green],
            fodder: None,
        }];
        let found = plan(&cost("{W}{G}"), &empty(), &enchanted).expect("W from land + G bonus");
        assert_eq!(found.taps(), 1);
        assert_eq!(found.steps[0].color, Some(ManaColor::White));
        assert!(plan(&cost("{2}"), &empty(), &enchanted).is_some());
        assert!(plan(&cost("{W}{U}"), &empty(), &enchanted).is_none());
    }

    /// Consume Spirit ("Spend only black mana on X"): `{1}{B}` takes one
    /// Forest and one Swamp, and only the remaining Swamp may pay `{X}`.
    #[test]
    fn consume_spirit_caps_greatest_x_by_its_restricted_colour() {
        use crate::test_support::ViewBuilder;
        let view = ViewBuilder::new(2).build();
        let index = baylee_cards::decks::by_name("Consume Spirit").expect("in the pool");
        let face = &baylee_cards::by_index(index).expect("a card").faces[0];
        let sources = [
            land(1, ManaColor::Black),
            land(2, ManaColor::Black),
            land(3, ManaColor::Green),
            land(4, ManaColor::Green),
            land(5, ManaColor::Green),
        ];
        let spirit = Assist::read(&view, baylee_core::ids::PlayerId::new(0), face, &sources);
        assert_eq!(spirit.x_colors, Some(ColorSet::of(Color::Black)));
        assert_eq!(
            greatest_x_assisted(&cost("{X}{1}{B}"), &empty(), &sources, &spirit),
            Some(1),
            "only the second Swamp may pay X; the extra Forests cannot"
        );
    }

    #[test]
    fn kinnan_boosted_talisman_widens_into_dear_colors_without_mixing_them() {
        let mut talisman =
            Source::fixed(ObjectId::new(10, 0), Tap::Ability(0), ManaColor::Colorless);
        talisman.amount = 2;
        talisman.dear = Some(Dear {
            tap: Tap::Ability(1),
            colors: vec![ManaColor::Green, ManaColor::Blue],
            amount: 2,
        });
        let pool = ManaPoolView::default();

        // Free {C}{C} mode still pays {2} without taking 1 damage.
        let two = plan(&cost("{2}"), &pool, std::slice::from_ref(&talisman)).expect("pays {2}");
        assert_eq!(
            two.steps,
            vec![Step {
                source: ObjectId::new(10, 0),
                tap: Tap::Ability(0),
                color: None,
                second: None,
            }]
        );

        // Crop Rotation ({G}) widens to Talisman's {G}/{U} mode for Green.
        let crop = plan(&cost("{G}"), &pool, std::slice::from_ref(&talisman)).expect("pays {G}");
        assert_eq!(
            crop.steps,
            vec![Step {
                source: ObjectId::new(10, 0),
                tap: Tap::Ability(1),
                color: Some(ManaColor::Green),
                second: None,
            }]
        );

        // Dramatic Reversal ({1}{U}) uses Talisman's boosted Dear mode ({U}{U}).
        let reversal =
            plan(&cost("{1}{U}"), &pool, std::slice::from_ref(&talisman)).expect("pays {1}{U}");
        assert_eq!(
            reversal.steps,
            vec![Step {
                source: ObjectId::new(10, 0),
                tap: Tap::Ability(1),
                color: Some(ManaColor::Blue),
                second: None,
            }]
        );

        // One Talisman alone cannot pay {G}{U} or {C}{G} in a single tap.
        assert!(plan(&cost("{G}{U}"), &pool, std::slice::from_ref(&talisman)).is_none());
        assert!(plan(&cost("{C}{G}"), &pool, std::slice::from_ref(&talisman)).is_none());

        // Alongside Tropical Island ({G}/{U}), Thrasios ({G}{U}) plans cleanly.
        let mut trop = Source::fixed(ObjectId::new(11, 0), Tap::Intrinsic, ManaColor::Green);
        trop.colors = vec![ManaColor::Green, ManaColor::Blue];
        let thrasios = plan(&cost("{G}{U}"), &pool, &[trop, talisman]).expect("pays {G}{U}");
        assert_eq!(thrasios.taps(), 2);
    }

    #[test]
    fn multi_mana_source_keeps_full_amount_beside_single_mana_dear_mode() {
        // E.g. Gaea's Cradle (3 {G}) with a 1-mana granted dear mode ({T}: any colour),
        // alongside a 1-mana painland ({T}: {C} / {T}: {U}, 1 dmg).
        let mut cradle = Source::fixed(ObjectId::new(20, 0), Tap::Ability(0), ManaColor::Green);
        cradle.amount = 3;
        cradle.dear = Some(Dear {
            tap: Tap::Ability(0x8000_0000),
            colors: vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green,
            ],
            amount: 1,
        });
        let mut pain = Source::fixed(ObjectId::new(21, 0), Tap::Ability(0), ManaColor::Colorless);
        pain.dear = Some(Dear {
            tap: Tap::Ability(1),
            colors: vec![ManaColor::Blue],
            amount: 1,
        });
        let pool = ManaPoolView::default();

        // Paying {2}{G}{U} must tap Cradle for its full {G}{G}{G} and widen the
        // 1-mana painland for {U}, never dropping Cradle down to 1 mana.
        let found = plan(&cost("{2}{G}{U}"), &pool, &[cradle.clone(), pain])
            .expect("Cradle (3 {G}) + painland ({U}) pays {2}{G}{U}");
        assert_eq!(
            found.steps,
            vec![
                Step {
                    source: ObjectId::new(20, 0),
                    tap: Tap::Ability(0),
                    color: None,
                    second: None,
                },
                Step {
                    source: ObjectId::new(21, 0),
                    tap: Tap::Ability(1),
                    color: None,
                    second: None,
                },
            ]
        );
        // Cradle alone does not trade its 3-mana tap down into its 1-mana dear mode.
        assert!(plan(&cost("{U}"), &pool, &[cradle]).is_none());
    }

    /// QA 06.12.2026, #20: Phyrexian Metamorph's `{3}{U}` over Black Lotus,
    /// two Treasures, Birds of Paradise, Savannah and Swamp. The suggestion
    /// sacrificed the Lotus for three blue and tapped the Swamp; the lands,
    /// the Birds and one Treasure pay the same cost and keep the Lotus.
    #[test]
    fn a_one_mana_price_is_paid_before_black_lotus_is_sacrificed() {
        let sacrificed = |id: u32, amount: u8| Source {
            priced: true,
            amount,
            ..any_land(id)
        };
        let mut sources = vec![
            sacrificed(1, 3), // Black Lotus: three mana of any one colour
            sacrificed(2, 1), // Treasure
            sacrificed(3, 1), // Treasure
            Source {
                preserve: 20_000, // a creature, as `prioritize` ranks one
                ..any_land(4)     // Birds of Paradise
            },
            Source {
                colors: vec![ManaColor::White, ManaColor::Green],
                ..land(5, ManaColor::White) // Savannah
            },
            land(6, ManaColor::Black), // Swamp
        ];
        keep_the_larger_price(&mut sources);
        let found = plan(&cost("{3}{U}"), &empty(), &sources).expect("the board pays it");
        assert!(
            !tapped(&found).contains(&1),
            "the Lotus stays: {:?}",
            tapped(&found)
        );
        assert_eq!(
            found
                .steps
                .iter()
                .filter(|s| [2, 3].contains(&s.source.slot()))
                .count(),
            1,
            "one Treasure pays where a Treasure is needed: {:?}",
            tapped(&found)
        );
        assert!(
            plan(&cost("{5}{U}{U}"), &empty(), &sources).is_some_and(|p| tapped(&p).contains(&1)),
            "and a cost only the Lotus reaches still gets it"
        );
    }

    /// Mana that pays only generic, or floats, is made in the colour the rest
    /// of the hand wants most for the sources that make it: one Mountain and
    /// two red cards in hand want red over the white four Plains already
    /// make; with nothing wanted, the first colour offered.
    #[test]
    fn generic_mana_is_made_in_the_colour_the_hand_wants_most() {
        let sources = [
            land(1, ManaColor::White),
            land(2, ManaColor::White),
            land(3, ManaColor::White),
            land(4, ManaColor::White),
            land(5, ManaColor::Red),
        ];
        let offered = [ManaColor::White, ManaColor::Red, ManaColor::Green];
        let hand = [cost("{1}{R}"), cost("{R}{W}")];
        assert_eq!(
            colour_the_hand_wants(&offered, &hand, &sources),
            Some(ManaColor::Red),
            "two red pips over one Mountain outweigh one white over four Plains"
        );
        assert_eq!(
            colour_the_hand_wants(&offered, &[], &sources),
            Some(ManaColor::White),
            "nothing wanted: the first offered"
        );
        assert_eq!(colour_the_hand_wants(&[], &hand, &sources), None);
    }
}
