//! The counted-card question keeps its existing field order and JSON keys.
//! Postcard stored its bounds as two single bytes. Valid old pairs still read
//! and write the same bytes. An impossible pair, minimum 1 and maximum 0,
//! announces two following `u32` bounds on a wider question.

use super::{CardTotal, ChoicePrompt};
use baylee_core::ids::{ObjectId, PlayerId};
use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

const EXTENDED: (u8, u8) = (1, 0);
const INVERTED_BOUNDS: &str = "a card choice minimum exceeds its maximum";

#[derive(Serialize)]
struct NamedRef<'a> {
    player: PlayerId,
    options: &'a [ObjectId],
    min: u32,
    max: u32,
    prompt: &'a ChoicePrompt,
    total: &'a Option<CardTotal>,
}

#[derive(Deserialize)]
struct Named {
    player: PlayerId,
    options: Vec<ObjectId>,
    min: u32,
    max: u32,
    prompt: ChoicePrompt,
    #[serde(default)]
    total: Option<CardTotal>,
}

type Fields = (
    PlayerId,
    Vec<ObjectId>,
    u32,
    u32,
    ChoicePrompt,
    Option<CardTotal>,
);

pub(super) fn serialize<S: Serializer>(
    player: &PlayerId,
    options: &[ObjectId],
    min: &u32,
    max: &u32,
    prompt: &ChoicePrompt,
    total: &Option<CardTotal>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if serializer.is_human_readable() {
        if min > max {
            return Err(serde::ser::Error::custom(INVERTED_BOUNDS));
        }
        return NamedRef {
            player: *player,
            options,
            min: *min,
            max: *max,
            prompt,
            total,
        }
        .serialize(serializer);
    }
    (player, options, Bounds(*min, *max), prompt, total).serialize(serializer)
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Fields, D::Error> {
    if deserializer.is_human_readable() {
        let Named {
            player,
            options,
            min,
            max,
            prompt,
            total,
        } = Named::deserialize(deserializer)?;
        if min > max {
            return Err(Error::custom(INVERTED_BOUNDS));
        }
        return Ok((player, options, min, max, prompt, total));
    }
    let (player, options, Bounds(min, max), prompt, total) =
        Deserialize::deserialize(deserializer)?;
    Ok((player, options, min, max, prompt, total))
}

struct Bounds(u32, u32);

impl Serialize for Bounds {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0 > self.1 {
            return Err(serde::ser::Error::custom(INVERTED_BOUNDS));
        }
        if let (Ok(min), Ok(max)) = (u8::try_from(self.0), u8::try_from(self.1)) {
            return (min, max).serialize(serializer);
        }
        (EXTENDED.0, EXTENDED.1, self.0, self.1).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Bounds {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BoundVisitor;

        impl<'de> Visitor<'de> for BoundVisitor {
            type Value = Bounds;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("the bounds of a card choice")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut values: A) -> Result<Bounds, A::Error> {
                let min: u8 = values
                    .next_element()?
                    .ok_or_else(|| Error::invalid_length(0, &self))?;
                let max: u8 = values
                    .next_element()?
                    .ok_or_else(|| Error::invalid_length(1, &self))?;
                if (min, max) != EXTENDED {
                    if min > max {
                        return Err(Error::custom(INVERTED_BOUNDS));
                    }
                    return Ok(Bounds(u32::from(min), u32::from(max)));
                }
                let min = values
                    .next_element()?
                    .ok_or_else(|| Error::invalid_length(2, &self))?;
                let max = values
                    .next_element()?
                    .ok_or_else(|| Error::invalid_length(3, &self))?;
                if max <= u32::from(u8::MAX) || min > max {
                    return Err(Error::custom("invalid extended card choice bounds"));
                }
                Ok(Bounds(min, max))
            }
        }

        deserializer.deserialize_tuple(4, BoundVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Pending;
    use baylee_core::wire;

    #[test]
    fn every_legal_byte_pair_keeps_its_old_bounds_encoding() {
        for max in 0..=u8::MAX {
            for min in 0..=max {
                let frozen = wire::encode(&(min, max));
                let modern = Bounds(u32::from(min), u32::from(max));
                assert_eq!(wire::encode(&modern), frozen);
                let parsed: Bounds = wire::decode(&frozen).unwrap();
                assert_eq!((parsed.0, parsed.1), (modern.0, modern.1));
            }
        }
    }

    #[test]
    fn inverted_narrow_bounds_and_noncanonical_extensions_are_refused() {
        assert!(wire::decode::<Bounds>(&[2, 1]).is_err());
        assert!(wire::decode::<Bounds>(&wire::encode(&(1u8, 0u8, 0u32, 255u32))).is_err());
        assert!(wire::decode::<Bounds>(&wire::encode(&(1u8, 0u8, 512u32, 256u32))).is_err());
        assert!(wire::encode(&Bounds(1, 0)).is_empty());
        let extended = wire::encode(&Bounds(256, 512));
        for length in 0..extended.len() {
            assert!(wire::decode::<Bounds>(&extended[..length]).is_err());
        }
    }

    #[test]
    fn named_card_choices_check_order_and_still_accept_legacy_missing_total() {
        let valid = Pending::ChooseCards {
            player: PlayerId::new(1),
            options: vec![ObjectId::new(0, 0)],
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Discard,
            total: None,
        };
        let mut legacy = serde_json::to_value(&valid).unwrap();
        legacy["ChooseCards"]
            .as_object_mut()
            .unwrap()
            .remove("total");
        assert!(matches!(
            serde_json::from_value::<Pending>(legacy.clone()).unwrap(),
            Pending::ChooseCards {
                min: 0,
                max: 1,
                total: None,
                ..
            }
        ));
        legacy["ChooseCards"]["min"] = 2.into();
        assert!(serde_json::from_value::<Pending>(legacy).is_err());

        let mut invalid = valid;
        if let Pending::ChooseCards { min, .. } = &mut invalid {
            *min = 2;
        }
        assert!(serde_json::to_value(&invalid).is_err());
    }

    #[test]
    fn legacy_choose_cards_bytes_keep_full_byte_bounds() {
        struct FrozenChoice(Vec<ObjectId>);
        impl Serialize for FrozenChoice {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_newtype_variant(
                    "Pending",
                    11,
                    "ChooseCards",
                    &(
                        PlayerId::new(1),
                        &self.0,
                        128u8,
                        255u8,
                        ChoicePrompt::Discard,
                        None::<CardTotal>,
                    ),
                )
            }
        }
        let options: Vec<_> = (0..255).map(|id| ObjectId::new(id, 0)).collect();
        let bytes = wire::encode(&FrozenChoice(options.clone()));
        let pending: Pending = wire::decode(&bytes).unwrap();
        assert!(matches!(pending, Pending::ChooseCards {
            player, options: ref decoded, min: 128, max: 255, prompt: ChoicePrompt::Discard, total: None,
        } if player == PlayerId::new(1) && decoded == &options));
        assert_eq!(wire::encode(&pending), bytes);
    }

    #[test]
    fn wide_choose_cards_roundtrips_with_its_prompt_and_total() {
        let options = (0..512).map(|id| ObjectId::new(id, 0)).collect::<Vec<_>>();
        let pending = Pending::ChooseCards {
            player: PlayerId::new(1),
            options,
            min: 256,
            max: 512,
            prompt: ChoicePrompt::CostCrew { power: 256 },
            total: Some(CardTotal {
                of: crate::choice::Measure::Power,
                weights: vec![1; 512],
                at_least: Some(256),
                at_most: None,
            }),
        };
        let bytes = wire::encode(&pending);
        let decoded: Pending = wire::decode(&bytes).unwrap();
        assert_eq!(wire::encode(&decoded), bytes);
        assert!(matches!(decoded,
            Pending::ChooseCards { min: 256, max: 512, total: Some(total), .. }
                if total.weights.len() == 512));
        let mut json = serde_json::to_value(&pending).unwrap();
        assert_eq!(json["ChooseCards"]["min"], 256);
        assert_eq!(json["ChooseCards"]["max"], 512);
        json["ChooseCards"].as_object_mut().unwrap().remove("total");
        assert!(matches!(
            serde_json::from_value::<Pending>(json).unwrap(),
            Pending::ChooseCards {
                min: 256,
                max: 512,
                total: None,
                ..
            }
        ));
        assert!(wire::decode::<Pending>(&bytes[..bytes.len() - 1]).is_err());
    }
}
