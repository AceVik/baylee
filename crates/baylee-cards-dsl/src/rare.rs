//! What few faces print, kept off the many that do not.
//!
//! A cost is over a hundred bytes, and one face in twenty-nine prints any of
//! these at all. Written into [`FaceDef`] itself, thirty-three of them made
//! every face 3.8 KB, nearly all of it "none": 111 MB over 29,050 faces, in
//! every program that holds the pool. So a face holds one pointer, all plain
//! faces point at the same empty value ([`RareFace::NONE`]), and only a face
//! that prints one of these brings a [`RareFace`] of its own.
//!
//! **Adding one is one line, in the `rare_face!` table below.** It makes the
//! field, its empty value and the arm by which [`face!`](crate::face) tells
//! it from a field of [`FaceDef`]; a reader writes `face.flashback` either
//! way, through [`Deref`]. A flag or a small number (a byte or four) belongs
//! in [`FaceDef`]: it costs less there than the value it would hide in.
//!
//! **Append it at the end of the table, and once it has shipped, append its
//! name to `FACE_LATER`** in `crates/baylee-train/face_fields.rs`. The training
//! catalog writes a new field in the order it is declared here, so a line put
//! above one a catalog already has changes the tree of every card printing
//! both. Only a name in that list keeps its place.

use crate::cost::{Cost, CostPart, CostReduction};
use crate::effect::TargetReq;
use crate::{BeholdOrPay, Emerge, Escape, FaceDef, Prototype};
use baylee_core::mana::ManaCost;
use std::ops::Deref;

/// What a rare field says where the card prints nothing.
///
/// A trait and not a second column in the table, so a new field cannot state
/// an empty value that means something.
trait Unprinted {
    const NOTHING: Self;
}

impl<T> Unprinted for Option<T> {
    const NOTHING: Self = None;
}

impl<T: 'static> Unprinted for &'static [T] {
    const NOTHING: Self = &[];
}

/// Makes [`RareFace`] and the arms of [`face!`](crate::face) from one table.
///
/// The arms are a macro of their own because a field's name is all `face!`
/// has to go by, and a macro can only compare a name with one it was written
/// with. `$d` is a dollar sign: the made macro needs its own.
macro_rules! rare_face {
    ($($table:tt)*) => { rare_face_with_dollar! { ($) $($table)* } };
}

macro_rules! rare_face_with_dollar {
    (
        ($d:tt)
        $(#[$attr:meta])*
        pub struct RareFace {
            $($(#[$doc:meta])* pub $field:ident: $ty:ty,)*
        }
    ) => {
        $(#[$attr])*
        pub struct RareFace {
            $($(#[$doc])* pub $field: $ty,)*
        }

        impl RareFace {
            /// Nothing printed: the tail of a literal, as
            /// [`FaceDef::DEFAULT`] is one. A face with nothing rare points
            /// at [`Self::NONE`] instead, which is this value once.
            pub const DEFAULT: Self = Self {
                $($field: <$ty as Unprinted>::NOTHING,)*
            };
        }

        /// No name stands in both structs. It would compile: `face!` writes
        /// the field here, and `face.name` reads the empty one of `FaceDef`,
        /// so the card would play as if it did not print it.
        #[cfg(test)]
        #[test]
        fn no_field_of_a_face_hides_a_rare_one() {
            let face = &FaceDef::DEFAULT;
            $(assert!(
                std::ptr::eq(&raw const face.$field, &raw const face.rare.$field),
                "`{}` stands in FaceDef and in rare_face!: take one away",
                stringify!($field),
            );)*
        }

        /// Puts one field of [`face!`](crate::face) where it belongs.
        #[doc(hidden)]
        #[macro_export]
        macro_rules! __face_field {
            $(($field $d value:expr, [$d($d common:tt)*] [$d($d rare:tt)*] $d($d rest:tt)*) => {
                $crate::__face!([$d($d common)*] [$d($d rare)* $field: $d value,] $d($d rest)*)
            };)*
            ($d field:ident $d value:expr, [$d($d common:tt)*] [$d($d rare:tt)*] $d($d rest:tt)*) => {
                $crate::__face!([$d($d common)* $d field: $d value,] [$d($d rare)*] $d($d rest)*)
            };
        }
    };
}

rare_face! {
/// The part of a [`FaceDef`] that few faces print: see the module's text.
///
/// A card file never names this type, `face!` does. A test that builds a face
/// from values it computes writes `rare: RareFace { …, ..RareFace::DEFAULT }.leak()`.
#[derive(Debug)]
pub struct RareFace {
    /// Secondary copiable cost and size when cast prototyped (CR 719).
    pub prototype: Option<Prototype>,
    /// Disguise cost to turn this permanent face up (CR 702.168).
    pub disguise: Option<ManaCost>,
    /// Replicate (CR 702.56a): "as an additional cost to cast this spell,
    /// you may pay [cost] any number of times" and "when you cast this
    /// spell, if a replicate cost was paid for it, copy it for each time
    /// its replicate cost was paid; if the spell has any targets, you may
    /// choose new targets for any of the copies".
    ///
    /// A face field and not an ability, as miracle and disguise are: the
    /// cast wizard asks how many times as it announces the additional costs
    /// (CR 601.2b), the payment adds the cost that many times (CR 601.2f),
    /// and the engine writes a counted `Effect::CopyThisSpell` instruction
    /// on the cast trigger. Every printed replicate cost is mana.
    pub replicate: Option<ManaCost>,
    /// Multikicker (CR 702.33c): "you may pay an additional [cost] any
    /// number of times as you cast this spell". A multikicker cost is a
    /// kicker cost, so a spell paid once or more has been kicked (702.33d):
    /// `Effect::IfKicked` and `Filter::Kicked` read it as they read kicker,
    /// and `Amount::TimesKicked` is how many times.
    ///
    /// A face field for the reason [`Self::replicate`] gives. Every printed
    /// multikicker cost is mana, one of them a hybrid symbol.
    pub multikicker: Option<ManaCost>,
    /// Buyback (CR 702.27a): "you may pay an additional [cost] as you cast
    /// this spell" and "if the buyback cost was paid, put this spell into
    /// its owner's hand instead of into that player's graveyard as it
    /// resolves".
    ///
    /// A face field and not an ability: both halves function on the stack
    /// and neither can be aimed at anything, so the wizard asks it with the
    /// other additional costs (CR 601.2b) and `Engine::finalize_spell` reads
    /// the answer. Printed buyback costs are mana or a list of parts
    /// ("Sacrifice a land", "Pay 3 life, Discard a card at random").
    pub buyback: Option<Cost>,
    /// Replaces the first target requirement when kicker is paid. Such
    /// spells offer ordinary and kicked casts with their complete prices.
    pub kicked_targets: Option<TargetReq>,
    /// Foretell cost: pay {2} to exile this from hand face down during its
    /// owner's turn, then cast it after that turn for this alternative cost.
    /// The permission is part of the exiled incarnation, not a suspend counter.
    pub foretell: Option<ManaCost>,
    /// Miracle cost: when revealed as the first card drawn this turn, the
    /// card may be cast for this cost (CR 702.94).
    pub miracle: Option<ManaCost>,
    /// Flashback (CR 702.34a): this card may be cast from its owner's
    /// graveyard for this cost rather than its mana cost, and is exiled
    /// instead of going anywhere else afterwards. A non-mana-only flashback
    /// cost uses [`ManaCost::ZERO`] here and [`Self::flashback_parts`] below.
    pub flashback: Option<ManaCost>,
    /// Non-mana parts of this face's flashback cost, paid while casting.
    /// Empty for an ordinary mana-only flashback cost.
    pub flashback_parts: &'static [CostPart],
    /// Beam me up: graveyard alternative mana cost plus returning a creature.
    /// The spell is exiled whenever it leaves the stack after paying this cost.
    pub beam_me_up: Option<ManaCost>,
    /// A conditional cost reduction printed on the card.
    pub cost_reduction: Option<CostReduction>,
    /// Dash (CR 702.109a): the card may be cast for this cost rather than
    /// its mana cost; if it was, the permanent it becomes has haste and
    /// returns to its owner's hand at the beginning of the next end step.
    /// Mana only, as every printed dash cost is.
    pub dash: Option<ManaCost>,
    /// Blitz (CR 702.152a): the card may be cast for this cost rather than
    /// its mana cost; if it was, the permanent it becomes has haste,
    /// "When this permanent dies, draw a card", and is sacrificed at the
    /// beginning of the next end step.
    pub blitz: Option<Cost>,
    /// Escape (CR 702.138a): the card may be cast from its owner's
    /// graveyard for this cost rather than its mana cost. A spell cast so,
    /// and the permanent it becomes, "escaped" (CR 702.138b), which
    /// `Condition::Escaped` asks.
    pub escape: Option<Escape>,
    /// Printed freerunning cost; presence is a spell characteristic even when this cost is not paid.
    pub freerunning: Option<ManaCost>,
    /// "As an additional cost to cast this spell, behold a [filter] or pay [cost]" (CR 701.60a).
    pub behold_or_pay: Option<BeholdOrPay>,
    /// Morph cost to turn this permanent face up (CR 702.37).
    pub morph: Option<ManaCost>,
    /// Megamorph cost to turn this permanent face up and put a +1/+1 counter on it (CR 702.37b).
    pub megamorph: Option<ManaCost>,
    /// Non-mana parts of this face's morph/megamorph/disguise cost, paid when turning face up.
    pub morph_parts: &'static [CostPart],
    /// Bestow cost to cast this card as an Aura enchantment with enchant creature (CR 702.103).
    pub bestow: Option<Cost>,
    /// Mutate cost to cast this creature spell merging with a non-Human creature you own (CR 702.140).
    pub mutate: Option<ManaCost>,
    /// Entwine cost to choose all modes of this modal spell (CR 702.42).
    pub entwine: Option<Cost>,
    /// Madness (CR 702.35): discard this card into exile instead, then its
    /// owner may cast it for this cost as that triggered ability resolves.
    pub madness: Option<Cost>,
    /// Emerge (CR 702.119a–b): alternative cost sacrificing a matching
    /// permanent and reducing generic mana by its mana value.
    pub emerge: Option<Emerge>,
    /// Squad (CR 702.157a–b): optional repeatable additional cost; when this
    /// creature enters, create a token copy of it for each time paid.
    pub squad: Option<Cost>,
    /// Offspring (CR 702.175a–b): optional additional cost; when this permanent
    /// enters, create a 1/1 token copy of it if paid.
    pub offspring: Option<Cost>,
    /// Plot (CR 702.170a–f): sorcery-speed special action from hand paying this
    /// cost to exile the card face up as plotted; on any later turn its owner
    /// may cast it from exile as a sorcery without paying its mana cost.
    pub plot: Option<ManaCost>,
    /// Impending N—[cost] (CR 702.176a): alternative cost `(N, cost)`; when
    /// paid, enters with `N` time counters, is not a creature while it has a
    /// time counter on it, and removes a time counter at the beginning of each
    /// of your end steps.
    pub impending: Option<(u8, ManaCost)>,
    /// Warp (CR 702.185a–b): alternative cost to cast this card from your hand;
    /// if its warp cost was paid, exile the permanent this spell becomes at the
    /// beginning of the next end step, and its owner may cast it from exile on
    /// a later turn.
    pub warp: Option<Cost>,
    /// Mayhem [cost] (`CR 702.187a`): alternative cost to cast this card from
    /// its owner's graveyard if that player discarded this exact graveyard
    /// incarnation this turn. Timing rules still apply, and the spell is not
    /// exiled when it leaves the stack.
    pub mayhem: Option<ManaCost>,
    /// Non-kicker optional additional spell cost (`"As an additional cost to
    /// cast this spell, you may [cost]"`, CR 118.8b). Distinct from
    /// [`FaceDef::additional_costs`](crate::FaceDef::additional_costs) so
    /// paying it sets [`crate::Condition::OptionalCostPaid`] without kicking
    /// the spell or triggering kicker synergies.
    pub optional_cost: Option<Cost>,
    /// Meld partner card name (CR 701.42, CR 712.1): marks both halves of a meld
    /// pair as double-faced meld cards (`MeldPair:`).
    pub meld_partner: Option<&'static str>,
}
}

/// What [`RareFace::NONE`] points at. A `static`, because every crate that
/// borrows a constant holds a copy of it.
static NOTHING_RARE: RareFace = RareFace::DEFAULT;

impl RareFace {
    /// Nothing rare: what every plain face points at.
    pub const NONE: &'static Self = &NOTHING_RARE;

    /// This value for a face made while the program runs, which only a test
    /// does. The memory is never given back.
    #[must_use]
    pub fn leak(self) -> &'static Self {
        Box::leak(Box::new(self))
    }
}

/// `face.flashback` for a field of [`RareFace`], one pointer away.
///
/// Not in a `const fn`, where `Deref` cannot be called: `self.rare.disguise`
/// says the same there.
impl Deref for FaceDef {
    type Target = RareFace;

    fn deref(&self) -> &RareFace {
        self.rare
    }
}
