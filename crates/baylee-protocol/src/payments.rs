//! A payment a player confirmed at the table, kept to make the client's
//! auto-tap better (`POST /training/payments`, `docs/protocol.md`
//! §"Payment samples").
//!
//! The client proposes the taps of a payment, the player corrects them on
//! the table (strikes a lit source, chooses a dark one) and says Pay. One
//! [`PaymentSample`] then goes to the gateway the client is signed in to:
//! what was owed, what could pay it, what the client first suggested, what
//! was paid and what the player struck. It names no account, game, seat,
//! player or time; cards are named by their rules identity (`CardIndex`,
//! `docs/card-identity.md`). Nothing here reaches the engine, so the player
//! protocol and [`crate::PROTOCOL_VERSION`] do not move; a gateway that does
//! not know the route answers `404` and the client drops the sample.
//!
//! Both ends check a sample alike ([`PaymentSample::check`]): the client
//! before it sends one, the gateway before it stores one. The gateway runs
//! no rules and cannot tell a true sample from an invented one; what it can
//! hold to is the shape and the bounds.

use serde::{Deserialize, Serialize};

/// The route a sample is posted to.
pub const PATH: &str = "/training/payments";

/// The shape of [`PaymentSample`] this build writes and reads.
pub const FORMAT: u16 = 1;

/// The most bytes of JSON one sample may take on the wire. A payment from
/// twenty sources with a full hand is under two kilobytes.
pub const MAX_BYTES: usize = 8 * 1024;

/// The most sources one sample lists: more ways to make mana than any board
/// offers at once.
pub const MAX_SOURCES: usize = 64;

/// The most taps one of its lists of taps holds.
pub const MAX_STEPS: usize = 64;

/// The most cards of the hand it lists.
pub const MAX_HAND: usize = 32;

/// The most bytes of the cost's notation.
pub const MAX_COST: usize = 96;

/// What a payment was for.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaidFor {
    /// Casting a spell: tapped before the cast, or in the window the cast
    /// opened.
    Spell,
    /// Activating an ability, or a suspend or foretell paid for.
    Ability,
    /// A payment an effect asked for (a ward, a counter unless paid).
    Window,
}

/// A card, as the rules know it: its `CardIndex` and the face it shows.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SampleCard {
    /// The rules identity (`CardIndex`).
    pub index: u32,
    /// The face it shows (a modal or transforming card's back is `1`).
    pub face: u8,
}

/// One way to make mana that could have paid: a permanent and the action
/// that taps it. A permanent with two mana abilities is two sources.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SampleSource {
    /// The permanent's card; `None` for a token, which has none.
    pub card: Option<SampleCard>,
    /// The printed ability that taps it, by index; `None` for a basic land
    /// type's own tap (CR 305.6).
    pub ability: Option<u32>,
    /// The colours it may make, one bit each in `W U B R G C` order
    /// (`1` white … `32` colourless).
    pub colors: u8,
    /// How much mana one tap makes.
    pub amount: u8,
    /// Whether the tap costs more than the tap (life, a counter, a trigger).
    pub priced: bool,
}

/// One tap of a list of taps.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SampleTap {
    /// Which of [`PaymentSample::sources`], by index.
    pub source: u16,
    /// The colour it is tapped for, `0` white … `5` colourless, where the
    /// source asks; `None` where it makes one colour.
    pub color: Option<u8>,
}

/// One confirmed payment.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaymentSample {
    /// The shape of this sample ([`FORMAT`]).
    pub format: u16,
    /// Which revision of the client's planner made the suggestion.
    pub planner: u16,
    /// What the payment was for.
    pub paying: PaidFor,
    /// The card paid for, where there is one: the spell, or the permanent
    /// whose ability it is.
    pub card: Option<SampleCard>,
    /// What was owed, in mana notation (`{2}{G}{B}`).
    pub cost: String,
    /// The mana floating before anything was tapped, `W U B R G C`.
    pub pool: [u8; 6],
    /// The payer's life.
    pub life: i32,
    /// Whether it was the payer's own turn.
    pub own_turn: bool,
    /// Every way to make mana that could have paid.
    pub sources: Vec<SampleSource>,
    /// The payer's other cards in hand: what the mana left over is for.
    pub hand: Vec<SampleCard>,
    /// The taps the client suggested when the payment opened.
    pub first: Vec<SampleTap>,
    /// The taps paid, after the player's corrections.
    pub paid: Vec<SampleTap>,
    /// The sources the player struck from the suggestion, by index.
    pub struck: Vec<u16>,
}

/// Why a sample is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// Another [`FORMAT`].
    Format,
    /// A list over its bound.
    TooMany,
    /// A tap or a struck source names no source.
    NoSuchSource,
    /// A colour outside `W U B R G C`.
    Color,
    /// The cost is empty, too long, or not mana notation.
    Cost,
    /// Nothing was tapped, before or after: there is nothing to learn.
    Empty,
}

impl Unfit {
    /// The sentence a refusal says.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Format => "unknown sample format",
            Self::TooMany => "sample lists too much",
            Self::NoSuchSource => "a tap names no source",
            Self::Color => "a colour outside WUBRGC",
            Self::Cost => "the cost is not mana notation",
            Self::Empty => "nothing was tapped",
        }
    }
}

impl PaymentSample {
    /// Whether the sample keeps to its shape and bounds.
    ///
    /// # Errors
    ///
    /// The first [`Unfit`] found.
    pub fn check(&self) -> Result<(), Unfit> {
        if self.format != FORMAT {
            return Err(Unfit::Format);
        }
        if self.sources.len() > MAX_SOURCES
            || self.hand.len() > MAX_HAND
            || self.first.len() > MAX_STEPS
            || self.paid.len() > MAX_STEPS
            || self.struck.len() > MAX_SOURCES
        {
            return Err(Unfit::TooMany);
        }
        if self.cost.is_empty()
            || self.cost.len() > MAX_COST
            || !self
                .cost
                .bytes()
                .all(|b| b"{}/0123456789WUBRGCXYZSP".contains(&b))
        {
            return Err(Unfit::Cost);
        }
        if self.sources.iter().any(|s| s.colors >= 1 << 6) {
            return Err(Unfit::Color);
        }
        let known = |index: u16| usize::from(index) < self.sources.len();
        for tap in self.first.iter().chain(&self.paid) {
            if !known(tap.source) {
                return Err(Unfit::NoSuchSource);
            }
            if tap.color.is_some_and(|c| c > 5) {
                return Err(Unfit::Color);
            }
        }
        if !self.struck.iter().copied().all(known) {
            return Err(Unfit::NoSuchSource);
        }
        if self.first.is_empty() && self.paid.is_empty() {
            return Err(Unfit::Empty);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forest() -> SampleSource {
        SampleSource {
            card: Some(SampleCard { index: 7, face: 0 }),
            ability: None,
            colors: 1 << 4,
            amount: 1,
            priced: false,
        }
    }

    fn sample() -> PaymentSample {
        PaymentSample {
            format: FORMAT,
            planner: 1,
            paying: PaidFor::Spell,
            card: Some(SampleCard { index: 9, face: 0 }),
            cost: "{1}{G}".into(),
            pool: [0; 6],
            life: 20,
            own_turn: true,
            sources: vec![forest(), forest(), forest()],
            hand: vec![SampleCard { index: 11, face: 1 }],
            first: vec![
                SampleTap {
                    source: 0,
                    color: None,
                },
                SampleTap {
                    source: 1,
                    color: None,
                },
            ],
            paid: vec![
                SampleTap {
                    source: 1,
                    color: None,
                },
                SampleTap {
                    source: 2,
                    color: Some(4),
                },
            ],
            struck: vec![0],
        }
    }

    /// A sample reads back as it was written, and a field it does not know
    /// is refused, so a client cannot hand the gateway free text to keep.
    #[test]
    fn a_sample_round_trips_and_refuses_what_it_does_not_know() {
        let json = serde_json::to_string(&sample()).expect("written");
        let back: PaymentSample = serde_json::from_str(&json).expect("read");
        assert_eq!(back, sample());
        assert!(json.len() < MAX_BYTES);
        let mut extra: serde_json::Value = serde_json::from_str(&json).expect("value");
        extra["note"] = "my name is Alice".into();
        assert!(serde_json::from_value::<PaymentSample>(extra).is_err());
    }

    /// Every bound the gateway holds a sample to, each shown to refuse.
    #[test]
    fn a_sample_is_held_to_its_shape() {
        assert_eq!(sample().check(), Ok(()));
        let broken = |change: fn(&mut PaymentSample)| {
            let mut s = sample();
            change(&mut s);
            s.check()
        };
        assert_eq!(broken(|s| s.format = 2), Err(Unfit::Format));
        assert_eq!(
            broken(|s| s.sources = vec![forest(); MAX_SOURCES + 1]),
            Err(Unfit::TooMany)
        );
        assert_eq!(
            broken(|s| s.hand = vec![s.hand[0]; MAX_HAND + 1]),
            Err(Unfit::TooMany)
        );
        assert_eq!(broken(|s| s.cost = "Alice".into()), Err(Unfit::Cost));
        assert_eq!(broken(|s| s.cost = String::new()), Err(Unfit::Cost));
        assert_eq!(
            broken(|s| s.cost = "{1}".repeat(MAX_COST)),
            Err(Unfit::Cost)
        );
        assert_eq!(broken(|s| s.paid[0].source = 3), Err(Unfit::NoSuchSource));
        assert_eq!(broken(|s| s.struck = vec![9]), Err(Unfit::NoSuchSource));
        assert_eq!(broken(|s| s.paid[1].color = Some(6)), Err(Unfit::Color));
        assert_eq!(broken(|s| s.sources[0].colors = 64), Err(Unfit::Color));
        assert_eq!(
            broken(|s| {
                s.first.clear();
                s.paid.clear();
            }),
            Err(Unfit::Empty)
        );
    }
}
