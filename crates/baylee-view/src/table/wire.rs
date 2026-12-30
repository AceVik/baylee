//! The first field of the positional snapshot selects the payload in
//! the last field. Star and Traitor retain their original four fields.
use super::{GameType, TableFacts};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, SeqAccess, Visitor},
};
use std::fmt;

impl Serialize for TableFacts {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            return Self::serialize(self, serializer);
        }
        let Self {
            game_type,
            roles,
            winners,
            ..
        } = *self;
        match game_type {
            GameType::Archenemy => {
                (game_type, roles, winners, self.archenemy).serialize(serializer)
            }
            GameType::Emperor => (game_type, roles, winners, self.emperor).serialize(serializer),
            GameType::HiddenTeams => {
                (game_type, roles, winners, self.division).serialize(serializer)
            }
            _ => (game_type, roles, winners, self.final_traitor).serialize(serializer),
        }
    }
}

struct TableVisitor;

impl<'de> Visitor<'de> for TableVisitor {
    type Value = TableFacts;

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("specialized table facts")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let game_type = seq
            .next_element()?
            .ok_or_else(|| A::Error::invalid_length(0, &self))?;
        let roles = seq
            .next_element()?
            .ok_or_else(|| A::Error::invalid_length(1, &self))?;
        let winners = seq
            .next_element()?
            .ok_or_else(|| A::Error::invalid_length(2, &self))?;
        let mut facts = TableFacts {
            game_type,
            roles,
            winners,
            final_traitor: None,
            division: None,
            emperor: None,
            archenemy: None,
        };
        let missing = || A::Error::invalid_length(3, &TableVisitor);
        match game_type {
            GameType::Archenemy => facts.archenemy = seq.next_element()?.ok_or_else(missing)?,
            GameType::Emperor => facts.emperor = seq.next_element()?.ok_or_else(missing)?,
            GameType::HiddenTeams => facts.division = seq.next_element()?.ok_or_else(missing)?,
            _ => facts.final_traitor = seq.next_element()?.ok_or_else(missing)?,
        }
        Ok(facts)
    }
}

impl<'de> Deserialize<'de> for TableFacts {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        if input.is_human_readable() {
            return Self::deserialize(input);
        }
        input.deserialize_tuple(4, TableVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::{
        ids::{PlayerId, SeatSet},
        preset::TraitorTable,
        wire,
    };

    #[test]
    fn old_tables_still_have_their_original_four_fields() {
        for game_type in [GameType::Star, GameType::Traitor] {
            let roles = (game_type == GameType::Traitor).then_some(TraitorTable {
                baron: PlayerId::new(0),
                truce: 2,
                revealed: None,
                shared: false,
            });
            let facts = TableFacts {
                game_type,
                roles,
                winners: SeatSet::new(),
                final_traitor: None,
                division: None,
                emperor: None,
                archenemy: None,
            };
            let old = wire::encode(&(game_type, roles, facts.winners, facts.final_traitor));
            assert_eq!(wire::encode(&facts), old);
            assert_eq!(wire::decode::<TableFacts>(&old).unwrap(), facts);
        }
    }
}
