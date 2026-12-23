//! What the engine says a card costs now, as the demand the static function
//! reads: one reader for the labeler and the runtime.
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeKind, LegalActions, Spend};
use baylee_view::{HandObject, PlayerView};

use super::payable::DemandSpec;

/// The price of casting `hand` as it is, `{X}` at one, and whether it has an `{X}`.
#[must_use]
pub fn price_of(
    view: &PlayerView,
    legal: &LegalActions,
    hand: &HandObject,
) -> Option<(ManaCost, bool)> {
    price_at(view, legal, hand, None)
}

/// The price of casting `hand` as it is, `{X}` at `x` (one by default).
#[must_use]
pub fn price_at(
    view: &PlayerView,
    legal: &LegalActions,
    hand: &HandObject,
    x: Option<u32>,
) -> Option<(ManaCost, bool)> {
    let def = baylee_cards::by_index(hand.card.index)?;
    let face = def.faces.get(usize::from(hand.card.face))?;
    let printed = face.mana_cost;
    let variable = printed.has_variable();
    let printed = printed.with_x(x.unwrap_or_else(|| u32::from(variable)));
    Some((
        crate::spell_price(
            view,
            hand.id,
            Some(hand.card),
            legal,
            CastModeKind::Normal,
            printed,
        ),
        variable,
    ))
}

/// What the engine says about the card `id` of the hand, as a demand.
#[must_use]
pub fn card_spec(view: &PlayerView, legal: &LegalActions, id: ObjectId) -> DemandSpec {
    card_spec_priced(view, legal, id).0
}

/// [`card_spec`] and the price of the card as it is (`{X}` at one), `None` for
/// a card the hand does not hold or the catalogue does not know: one price
/// reading where the caller wants both.
#[must_use]
pub fn card_spec_priced(
    view: &PlayerView,
    legal: &LegalActions,
    id: ObjectId,
) -> (DemandSpec, Option<ManaCost>) {
    let hand = view.hand.iter().find(|hand| hand.id == id);
    let priced = hand.and_then(|hand| price_at(view, legal, hand, None));
    let cost = priced.as_ref().map_or(ManaCost::ZERO, |&(cost, _)| cost);
    // Without an `{X}` the price at zero is the price.
    let cost_x0 = match (&priced, hand) {
        (Some((_, true)), Some(hand)) => {
            price_at(view, legal, hand, Some(0)).map_or(ManaCost::ZERO, |(cost, _)| cost)
        }
        _ => cost,
    };
    let ways: Vec<_> = legal
        .cast_ways
        .iter()
        .filter(|(of, way)| *of == id && way.kind != CastModeKind::Normal)
        .collect();
    let alternatives = hand.map_or_else(Vec::new, |hand| {
        ways.iter()
            .map(|(_, way)| {
                crate::spell_price(
                    view,
                    hand.id,
                    Some(hand.card),
                    legal,
                    way.kind,
                    way.cost.with_x(0),
                )
            })
            .collect()
    });
    let spec = DemandSpec {
        cost,
        cost_x0,
        own: None,
        spend: Some(Spend::cast(id, CastModeKind::Normal)),
        alternatives,
        // A spree card needs a mode: its printed price alone is no cast.
        only_alternatives: ways
            .iter()
            .any(|(_, way)| matches!(way.kind, CastModeKind::Modes(_))),
    };
    (spec, priced.map(|(cost, _)| cost))
}

/// The spell a payment is asked for: what the net reads of it beyond the cost
/// the caller plans for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpellRead {
    /// Its mana value.
    pub mana_value: u32,
    /// Its types.
    pub types: baylee_core::types::TypeSet,
    /// The price the engine charges for the ordinary cast, `{X}` at one.
    pub price: ManaCost,
    /// Whether the price has an `{X}`.
    pub variable: bool,
    /// Where it is cast from ([`baylee_mana_net::shape3::from`]).
    pub source: u8,
}

/// Where the card `card`, which is not in the hand and not standing in the
/// command zone, is cast from: the graveyard, exile, or elsewhere (the top of
/// a library). A commander in a pile is read here like any other card.
fn zone_source(view: &PlayerView, card: ObjectId) -> u8 {
    use baylee_mana_net::shape3::from;
    let held = |zones: &Vec<Vec<baylee_view::PublicObject>>| {
        zones.iter().flatten().any(|object| object.id == card)
    };
    if held(&view.graveyards) {
        from::GRAVEYARD
    } else if held(&view.exile) {
        from::EXILE
    } else {
        from::OTHER
    }
}

/// Whether `card` is in a pile a cast may come from: the graveyards, exile or
/// the top of `caster`'s library (`mana_run::from_a_pile`).
fn in_a_pile(view: &PlayerView, caster: PlayerId, card: ObjectId) -> bool {
    view.graveyards
        .iter()
        .chain(&view.exile)
        .flatten()
        .any(|object| object.id == card)
        || view
            .library_tops
            .iter()
            .any(|top| top.id == card && top.owner == caster)
        || view.looking_at.iter().any(|shown| shown.id == card)
}

/// The spell `spell` as the client prices it (`mana_run::spell_cost`): a hand
/// card by its price; a commander standing in the command zone by its printed
/// price and `{2}` more for each earlier cast; any other card (a commander in
/// the graveyard, exile or on a library included, which keeps its id across
/// zones) the table offers a cast of, by the cheapest way it lists, with the
/// pile as its source.
///
/// This is not what the P7 census wrote for a commander cast from a pile:
/// its `spell_of` (claude/mana-p7, 51a97846d0) tests the commander list
/// before the zone, so such a row carries source COMMAND and the taxed
/// printed price. Rows of the other spells agree. `None` where nothing is
/// known of the card or there is no price to read.
#[must_use]
pub fn spell_read(view: &PlayerView, legal: &LegalActions, spell: ObjectId) -> Option<SpellRead> {
    use baylee_mana_net::shape3::from;
    if let Some(hand) = view.hand.iter().find(|hand| hand.id == spell) {
        let (price, variable) = price_of(view, legal, hand)?;
        return Some(SpellRead {
            mana_value: hand.mana_value,
            types: hand.types,
            price,
            variable,
            source: from::HAND,
        });
    }
    let actor = view.decision_player.unwrap_or(view.seat);
    // A commander keeps its object id across zones, so it is read as a
    // command-zone cast (tax and COMMAND) only where it stands in the command
    // zone: one in the graveyard, in exile or on top of a library is cast from
    // there, by the ways the table lists, as `mana_run::spell_cost` prices it.
    let commander = if in_a_pile(view, actor, spell) {
        None
    } else {
        view.seat(actor)
            .and_then(|seat| seat.commanders.iter().find(|c| c.object == spell))
    };
    if let Some(commander) = commander {
        let identity = commander.card?;
        let def = baylee_cards::by_index(identity.index)?;
        let face = def
            .faces
            .get(usize::from(identity.face))
            .or(def.faces.first())?;
        return Some(SpellRead {
            mana_value: face.mana_cost.cmc(),
            types: face.types,
            // The tax is `{2}` for each earlier cast from the command zone.
            price: crate::spell_price(
                view,
                spell,
                Some(identity),
                legal,
                CastModeKind::Normal,
                face.mana_cost.with_more_generic(2 * commander.casts),
            ),
            variable: face.mana_cost.has_variable(),
            source: from::COMMAND,
        });
    }
    let object = view.object(spell)?;
    let price = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == spell)
        .map(|(_, way)| way.cost)
        .min_by_key(ManaCost::cmc)?;
    Some(SpellRead {
        mana_value: object.mana_value,
        types: object.types,
        variable: price.has_variable(),
        price,
        source: zone_source(view, spell),
    })
}

/// The demand a v3 net reads for the spell being paid for, **as the census
/// wrote it into the training rows** (`mana_census4`'s `situation::analyse`
/// builds it with [`card_spec`], the A2 census at 1be1cbe450 included).
///
/// [`card_spec`] looks the card up in the hand. A commander, a flashback or an
/// exile cast is not there, so for those it answers a *free* spell (cost and
/// cost at `X = 0` both zero, no alternatives): the P7 net learned its
/// command-zone, graveyard and exile rows with exactly that demand, and its
/// measured gains were made with it. The net is therefore served the same
/// bytes; the payment itself is still priced from [`spell_read`] (commander
/// tax included), only this input is the census's.
///
/// Known gap, to be fixed with the A3 re-census (the census and this function
/// together, so train and serve stay equal): the demand of an outside-hand
/// spell carries no price.
#[must_use]
pub fn census_spell_spec(view: &PlayerView, legal: &LegalActions, spell: ObjectId) -> DemandSpec {
    card_spec(view, legal, spell)
}

/// The demand of the spell paying for which is searched: its real `price`.
/// Only the candidate search reads it for a spell outside the hand (see
/// [`census_spell_spec`]); what a payment is read as is the census's.
#[must_use]
pub fn priced_spell_spec(price: &ManaCost, spell: ObjectId) -> DemandSpec {
    DemandSpec {
        cost: *price,
        cost_x0: *price,
        own: None,
        spend: Some(Spend::cast(spell, CastModeKind::Normal)),
        alternatives: Vec::new(),
        only_alternatives: false,
    }
}
