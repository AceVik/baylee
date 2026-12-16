//! Read-only balance reference from the same formulas the realm uses.
use axum::response::Response;
use baylee_world_protocol::{
    People,
    rpg::{self, Attribute, Attributes, Talent, TalentEffects, Tree},
};
use serde::Serialize;

use super::{Failure, transport};

#[derive(Serialize)]
struct Profile {
    people: People,
    attributes: Attributes,
    life: u8,
    life_with_max_gear: u8,
    regen_tenths: u8,
}

#[derive(Serialize)]
struct GrowthStep {
    level: u8,
    xp: u32,
    free_points: u8,
    talent_points: u8,
    focus: u8,
    profiles: [Profile; People::PLAYABLE.len()],
}

#[derive(Serialize)]
struct Node {
    talent: Talent,
    max_rank: u8,
    level: u8,
    prerequisite: Option<Talent>,
    focus_cost: u8,
    effects: TalentEffects,
}

#[derive(Serialize)]
struct Branch {
    tree: Tree,
    nodes: Vec<Node>,
}

#[derive(Serialize)]
struct EncounterDefaults {
    tier: u8,
    level: u8,
    xp: u32,
    risk: u8,
}

#[derive(Serialize)]
struct Balance {
    attributes: [Attribute; Attribute::ALL.len()],
    levels: Vec<GrowthStep>,
    trees: [Branch; Tree::ALL.len()],
    tradition_level: u8,
    traditions: [(People, TalentEffects); People::PLAYABLE.len()],
    tiers: [EncounterDefaults; 3],
    quest_xp: u32,
}

fn reference() -> Balance {
    Balance {
        attributes: Attribute::ALL,
        levels: (1..=rpg::MAX_LEVEL)
            .map(|level| GrowthStep {
                level,
                xp: rpg::xp_for(level),
                free_points: rpg::free_budget(level),
                talent_points: rpg::talent_budget(level),
                focus: rpg::focus_capacity(level),
                profiles: People::PLAYABLE.map(|people| {
                    let attributes = rpg::attributes(people, level, [0; Attribute::ALL.len()]);
                    let vitality = attributes[Attribute::Vitality.index()];
                    let constitution = attributes[Attribute::Constitution.index()];
                    Profile {
                        people,
                        attributes,
                        life: rpg::max_life(vitality, level, 0, 0),
                        life_with_max_gear: rpg::max_life(vitality, level, rpg::gear_cap(level), 0),
                        regen_tenths: rpg::regen_tenths(constitution),
                    }
                }),
            })
            .collect(),
        trees: Tree::ALL.map(|tree| Branch {
            tree,
            nodes: tree
                .talents()
                .iter()
                .map(|&talent| Node {
                    talent,
                    max_rank: talent.max_rank(),
                    level: talent.level(),
                    prerequisite: talent.prerequisite(),
                    focus_cost: talent.focus_cost(),
                    effects: talent.effects(),
                })
                .collect(),
        }),
        tradition_level: rpg::TRADITION_LEVEL,
        traditions: People::PLAYABLE.map(|people| (people, people.tradition_effects())),
        tiers: [0, 1, 2].map(|tier| EncounterDefaults {
            tier,
            level: rpg::enemy_level(tier),
            xp: rpg::victory_xp(tier),
            risk: rpg::risk(tier),
        }),
        quest_xp: rpg::quest_xp(),
    }
}

pub(super) async fn read() -> Result<Response, Failure> {
    transport::packet(&reference())
}

#[test]
fn all_levels_and_playable_ancestries_travel_together_in_one_packet() {
    let balance = reference();
    assert_eq!(balance.levels.len(), usize::from(rpg::MAX_LEVEL));
    for (number, level) in (1..=rpg::MAX_LEVEL).zip(&balance.levels) {
        assert_eq!(level.level, number);
        assert_eq!(
            level.profiles.each_ref().map(|row| row.people),
            People::PLAYABLE
        );
    }
    assert_eq!(balance.levels.last().unwrap().xp, rpg::MAX_XP);
    assert!(balance.trees.iter().all(|tree| !tree.nodes.is_empty()));
    assert!(baylee_world_protocol::wire::encode(&balance).is_ok());
}
