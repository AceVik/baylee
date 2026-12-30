//! What a card definition is made of, asked in one place.
//!
//! The engine keeps some records only in a game with a card that reads them:
//! what a creature's base power is, who exiled a card, which spells were cast.
//! Whether a card reads one is a question about its whole definition, and a
//! filter can stand in several hundred places of it. A search written by hand
//! misses the place nobody thought of, says "no", and the card then plays as
//! though its condition were never true, without an error.
//!
//! [`Parts`] is therefore derived. A new variant or a new field is searched from
//! the day it exists, and a field of a type that does not implement the trait
//! does not compile.
//!
//! ```
//! use baylee_cards_dsl::{AmountCmp, Filter, Trigger, parts::{Part, Parts}};
//!
//! static STRONGER: Filter = Filter::PowerAgainstBase(AmountCmp::GreaterThan);
//! let trigger = Trigger::Attacks(&STRONGER);
//! assert!(trigger.any_part(&mut |part| {
//!     matches!(part, Part::Filter(Filter::PowerAgainstBase(_)))
//! }));
//! ```
//!
//! A definition may name itself (a filter that asks for the greatest power
//! among what it matches). What is being searched already is not searched again
//! inside itself: it holds nothing that is not found where it was first met.

pub use baylee_cards_dsl_derive::Parts;

use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::{CardIndex, ObjectId, PlayerId, SubtypeId};
use baylee_core::mana::ManaCost;
use baylee_core::types::{SupertypeSet, TypeSet};

/// One of the things a definition is made of that somebody asks for.
#[derive(Clone, Copy, Debug)]
pub enum Part<'a> {
    /// An ability, printed or granted.
    Ability(&'a crate::AbilityDef),
    /// A number read while playing.
    Amount(&'a crate::Amount),
    /// Where cards may be cast from.
    CastZones(&'a crate::AltCastZones),
    /// What an "if" asks.
    Condition(&'a crate::Condition),
    /// One instruction.
    Effect(&'a crate::Effect),
    /// What an object or a player has to be.
    Filter(&'a crate::Filter),
    /// What a cast is counted for.
    Metric(&'a crate::SpellCastMetric),
    /// What a static ability does.
    Modifier(&'a crate::Modifier),
    /// What may be targeted.
    Target(&'a crate::TargetSpec),
    /// What an ability triggers on.
    Trigger(&'a crate::Trigger),
}

/// A type a card definition is written in.
#[diagnostic::on_unimplemented(
    message = "`{Self}` stands in a card definition and does not say what it is made of",
    note = "add `crate::Parts` to its derive list"
)]
pub trait Parts {
    /// Whether `asks` holds for this value or for anything in it, at any depth.
    /// It stops at the first that does.
    fn any_part(&self, asks: &mut dyn FnMut(Part<'_>) -> bool) -> bool {
        self.any_part_within(asks, &Open::first(self))
    }

    /// [`Self::any_part`] for a value inside the ones that are `open`; this is
    /// what the derive writes.
    fn any_part_within(&self, asks: &mut dyn FnMut(Part<'_>) -> bool, open: &Open<'_>) -> bool;
}

/// The references a search is inside of, innermost first. A definition is made
/// of values and references to values, so one that contains itself does so
/// through a reference.
#[derive(Clone, Copy, Debug)]
pub struct Open<'a> {
    /// Where the value stands and how large it is: a value and its own first
    /// field share an address.
    value: (*const (), usize),
    outer: Option<&'a Open<'a>>,
}

impl<'a> Open<'a> {
    fn first<T: ?Sized>(value: &T) -> Self {
        Self {
            value: (core::ptr::from_ref(value).cast(), size_of_val(value)),
            outer: None,
        }
    }

    /// `value` inside these, or nothing if it is one of them.
    fn with<T: ?Sized>(&'a self, value: &T) -> Option<Self> {
        let inner = Self::first(value);
        let mut open = Some(self);
        while let Some(this) = open {
            if this.value == inner.value {
                return None;
            }
            open = this.outer;
        }
        Some(Self {
            outer: Some(self),
            ..inner
        })
    }
}

impl<T: Parts + ?Sized> Parts for &T {
    fn any_part_within(&self, asks: &mut dyn FnMut(Part<'_>) -> bool, open: &Open<'_>) -> bool {
        open.with::<T>(*self)
            .is_some_and(|open| (**self).any_part_within(asks, &open))
    }
}

impl<T: Parts> Parts for [T] {
    fn any_part_within(&self, asks: &mut dyn FnMut(Part<'_>) -> bool, open: &Open<'_>) -> bool {
        self.iter().any(|part| part.any_part_within(asks, open))
    }
}

impl<T: Parts> Parts for Option<T> {
    fn any_part_within(&self, asks: &mut dyn FnMut(Part<'_>) -> bool, open: &Open<'_>) -> bool {
        self.as_ref()
            .is_some_and(|part| part.any_part_within(asks, open))
    }
}

impl<A: Parts, B: Parts> Parts for (A, B) {
    fn any_part_within(&self, asks: &mut dyn FnMut(Part<'_>) -> bool, open: &Open<'_>) -> bool {
        self.0.any_part_within(asks, open) || self.1.any_part_within(asks, open)
    }
}

/// Values with nothing in them that anybody asks for.
macro_rules! nothing_inside {
    ($($leaf:ty),* $(,)?) => {
        $(impl Parts for $leaf {
            fn any_part_within(
                &self,
                _: &mut dyn FnMut(Part<'_>) -> bool,
                _: &Open<'_>,
            ) -> bool {
                false
            }
        })*
    };
}

nothing_inside!(
    baylee_core::ids::SeatSet,
    bool,
    i8,
    i16,
    i32,
    u8,
    u16,
    u32,
    u64,
    u128,
    core::num::NonZeroU32,
    baylee_core::mana::ManaColor,
    str,
    CardIndex,
    Color,
    ColorSet,
    ManaCost,
    ObjectId,
    PlayerId,
    SubtypeId,
    SupertypeSet,
    TypeSet,
);

#[cfg(test)]
mod tests;
