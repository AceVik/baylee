//! Ancestry tuning. Every advance awards one encounter point and one
//! world point. The fixed eight-step cycles make previews reproducible.

use super::{Attribute, Attributes, MAX_LEVEL};
use crate::People;
use Attribute::{
    Charisma, Constitution, Dexterity, Intelligence, Luck, Perception, Vitality, Willpower,
};

struct Growth {
    base: Attributes,
    encounter: [Attribute; 8],
    world: [Attribute; 8],
}

// Each specialist invests 3/2/2/1 points over eight level-ups. Spread the
// primary gains out and avoid identical gains at adjacent cycle boundaries.
const fn cycle([first, second, third, fourth]: [Attribute; 4]) -> [Attribute; 8] {
    [first, second, third, first, fourth, second, first, third]
}

const fn even([a, b, c, d]: [Attribute; 4]) -> [Attribute; 8] {
    [a, b, c, d, a, b, c, d]
}

const fn growth(people: People) -> Growth {
    match people {
        // The NPC editor can request a preview for a humanoid NPC body.
        // Player creation separately enforces People::PLAYABLE.
        People::Human | People::Stoneborn => Growth {
            base: [4; 8],
            encounter: even([Vitality, Constitution, Intelligence, Willpower]),
            world: even([Perception, Luck, Charisma, Dexterity]),
        },
        People::Elf => Growth {
            base: [4, 6, 4, 2, 6, 3, 2, 5],
            encounter: cycle([Constitution, Intelligence, Vitality, Willpower]),
            world: cycle([Perception, Dexterity, Luck, Charisma]),
        },
        People::Dwarf => Growth {
            base: [6, 5, 2, 3, 3, 6, 5, 2],
            encounter: cycle([Vitality, Constitution, Willpower, Intelligence]),
            world: cycle([Luck, Charisma, Perception, Dexterity]),
        },
        People::Catfolk => Growth {
            base: [6, 3, 3, 4, 6, 3, 2, 5],
            encounter: cycle([Vitality, Willpower, Constitution, Intelligence]),
            world: cycle([Perception, Dexterity, Luck, Charisma]),
        },
        People::Foxfolk => Growth {
            base: [4, 3, 5, 4, 3, 5, 3, 5],
            encounter: cycle([Intelligence, Willpower, Vitality, Constitution]),
            world: cycle([Dexterity, Luck, Charisma, Perception]),
        },
        People::Riverfolk => Growth {
            base: [2, 4, 6, 4, 5, 3, 5, 3],
            encounter: cycle([Intelligence, Constitution, Vitality, Willpower]),
            world: cycle([Charisma, Perception, Dexterity, Luck]),
        },
        People::Vampire => Growth {
            base: [2, 5, 4, 5, 3, 4, 6, 3],
            encounter: cycle([Willpower, Constitution, Vitality, Intelligence]),
            world: cycle([Charisma, Luck, Perception, Dexterity]),
        },
    }
}

/// Baseline attributes plus manually allocated points. Computes the same
/// result for a sequence of single advances and a single large XP award.
#[must_use]
pub fn attributes(people: People, level: u8, allocated: Attributes) -> Attributes {
    let profile = growth(people);
    let mut values = profile.base;
    let advances = level.clamp(1, MAX_LEVEL) - 1;
    let cycles = advances / 8;
    let remaining = usize::from(advances % 8);
    for (step, (combat, world)) in profile.encounter.into_iter().zip(profile.world).enumerate() {
        let points = cycles + u8::from(step < remaining);
        values[combat.index()] += points;
        values[world.index()] += points;
    }
    for (value, extra) in values.iter_mut().zip(allocated) {
        *value = value.saturating_add(extra);
    }
    values
}

/// All new heroes receive the same purse. The ancestry bonus is deferred
/// until a confirmed first quest completion.
#[must_use]
pub const fn starting_gold(_people: People) -> u32 {
    12
}

/// Extra gold for the first quest, calculated from innate charisma only.
#[must_use]
pub fn first_quest_gold(people: People) -> u32 {
    u32::from(growth(people).base[Charisma.index()] / 2)
}
