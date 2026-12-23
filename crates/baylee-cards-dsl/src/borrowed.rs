//! Abilities whose quality or number stands on another object: protection
//! from "each of its colors", the keywords "the same is true for" takes from
//! cards in graveyards or in exile, and what an effect works out once, as it
//! begins.
//!
//! Appended only: a definition hash and a recorded game hold the position.

use crate::Filter;

/// The objects abilities are taken over from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Donors {
    /// Permanents on the battlefield this filter names, by the abilities they
    /// have now.
    Permanents(&'static Filter),
    /// Cards in any graveyard this filter names, by the abilities they print.
    InGraveyards(&'static Filter),
    /// Cards in exile this filter names, whoever owns them.
    InExile(&'static Filter),
    /// Cards exiled with the source of the ability (CR 607.2a), those exiled to
    /// pay its delve included.
    ExiledWithSource(&'static Filter),
}

impl Donors {
    /// Which objects of the zone.
    #[must_use]
    pub const fn filter(&self) -> &'static Filter {
        match self {
            Self::Permanents(filter)
            | Self::InGraveyards(filter)
            | Self::InExile(filter)
            | Self::ExiledWithSource(filter) => filter,
        }
    }
}

/// Protection from what another object, or the protected permanent itself,
/// is (CR 702.16a), read whenever protection is asked for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ProtectionBy {
    /// "Protection from each of its colors": the filter is asked of the other
    /// object with the *protected* permanent as its source, so
    /// [`Filter::SharesColorWithSource`] compares the two.
    ItsOwn(&'static Filter),
    /// "Protection from each mana value among [these permanents]".
    ManaValuesAmong(&'static Filter),
    /// "Protection from each color that's not in your commander's color
    /// identity". Without a commander the quality is undefined and the ability
    /// does nothing (CR 903.4f).
    OutsideCommanderIdentity,
    /// Each protection ability the donors have.
    Of(Donors),
    /// Each protection from a color the donors have, and no other.
    FromColorsOf(Donors),
    /// "Protection from [quality]. This effect doesn't remove [these]": an
    /// attachment that is on the permanent already stays there though it has the
    /// quality (CR 702.16n, 702.16p). It is still prevented from dealing damage
    /// and no other of its kind can become attached. Both filters are read with
    /// the source of the effect.
    Keeping {
        /// The quality.
        from: &'static Filter,
        /// The attachments the effect doesn't remove.
        keeps: &'static Filter,
    },
}

impl ProtectionBy {
    /// Every filter it reads.
    #[must_use]
    pub const fn filters(&self) -> [Option<&'static Filter>; 2] {
        match self {
            Self::ItsOwn(filter) | Self::ManaValuesAmong(filter) => [Some(filter), None],
            Self::OutsideCommanderIdentity => [None, None],
            Self::Of(who) | Self::FromColorsOf(who) => [Some(who.filter()), None],
            Self::Keeping { from, keeps } => [Some(from), Some(keeps)],
        }
    }
}

/// The object whose quality an effect reads as it begins.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Whose {
    /// The first target.
    Target,
    /// The object the ability triggered on, as it is or last was.
    EventObject,
}

/// A modifier an effect works out once, when it begins to apply (CR 608.2h):
/// nothing that happens to the object it read changes it afterwards.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AtTheStart {
    /// Protection from each of that object's colors.
    ProtectionFromColorsOf(Whose),
    /// Each protection ability the donors have now.
    ProtectionOf(Donors),
    /// Each landwalk ability the donors have now.
    LandwalkOf(Donors),
    /// Protection from the color chosen for the source of the ability, as it is
    /// or last was: "sacrifice this Aura: target creature gains protection from
    /// the chosen color".
    ProtectionFromChosenColor,
}

/// Abilities of one kind an effect takes away (CR 613.1f). What is gained later
/// stays (CR 613.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LostKind {
    /// "Loses protection from black": also the black part of protection from
    /// several colors (CR 702.16g, 702.16h).
    ProtectionFrom(baylee_core::color::Color),
    /// "Loses protection": every protection ability.
    Protection,
    /// "Loses hexproof", as far as it is hexproof from a quality (CR 702.11d).
    /// The plain keyword goes with [`crate::Modifier::RemoveKeyword`].
    HexproofFrom,
    /// "Loses ward" (CR 702.21).
    Ward,
}
