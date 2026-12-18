//! Read-only balance reference from the same formulas the realm uses.
use axum::response::Response;
use baylee_world_protocol::{
    People,
    rpg::{self, Attribute, Attributes, Rune, Talent, TalentEffects, Tree},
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
    profiles: [Profile; People::PLAYABLE.len()],
}

#[derive(Serialize)]
struct Node {
    talent: Talent,
    max_rank: u8,
    prerequisite: Option<Talent>,
    second_parent: Option<Talent>,
    discounts: Option<Talent>,
    focus_cost: u8,
    effects: TalentEffects,
}

#[derive(Serialize)]
struct SocketBonus {
    rune: Rune,
    affinity: Option<Tree>,
    effects: TalentEffects,
}

#[derive(Serialize)]
struct Branch {
    tree: Tree,
    nodes: Vec<Node>,
    socket: Talent,
    runes: [SocketBonus; Rune::ALL.len()],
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
    mastery_limit: u8,
    focus_limit: u8,
    rune_limit: u8,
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
                    prerequisite: talent.prerequisite(),
                    second_parent: talent.second_parent(),
                    discounts: talent.discounts(),
                    focus_cost: talent.focus_cost(),
                    effects: talent.effects(),
                })
                .collect(),
            socket: tree.socket(),
            // Report the effective bonus in this socket, including any
            // resonance, so the editor never needs a second set of rules.
            runes: Rune::ALL.map(|rune| SocketBonus {
                rune,
                affinity: rune.affinity(),
                effects: rune.effects(tree),
            }),
        }),
        mastery_limit: rpg::MASTERY_LIMIT,
        focus_limit: rpg::FOCUS_LIMIT,
        rune_limit: rpg::RUNE_LIMIT,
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
        assert_eq!(level.talent_points, rpg::talent_budget(number));
        assert_eq!(
            level.profiles.each_ref().map(|row| row.people),
            People::PLAYABLE
        );
    }
    assert_eq!(balance.levels.last().unwrap().xp, rpg::MAX_XP);
    assert!(baylee_world_protocol::wire::encode(&balance).is_ok());
}

#[test]
fn talent_reference_identifies_cross_school_links_and_socket_bonuses() {
    let balance = reference();
    assert_eq!(balance.mastery_limit, rpg::MASTERY_LIMIT);
    assert_eq!(balance.focus_limit, rpg::FOCUS_LIMIT);
    assert_eq!(balance.rune_limit, rpg::RUNE_LIMIT);
    for branch in &balance.trees {
        assert!(branch.nodes.iter().any(|node| node.talent == branch.socket));
        assert!(branch.socket.is_socket());
        for node in &branch.nodes {
            assert_eq!(node.prerequisite, node.talent.prerequisite());
            assert_eq!(node.second_parent, node.talent.second_parent());
        }
        assert!(branch.nodes.iter().any(|node| {
            node.second_parent.is_some_and(|p| p.tree() != branch.tree)
                && node.prerequisite.is_some()
        }));
        assert!(branch.nodes.iter().any(|node| {
            node.discounts.is_some_and(|target| target.focus_cost() > 1)
                && node.second_parent.is_some()
        }));
        for (rune, entry) in Rune::ALL.into_iter().zip(&branch.runes) {
            assert_eq!(entry.rune, rune);
            assert_eq!(entry.affinity, rune.affinity());
            assert_eq!(entry.effects, rune.effects(branch.tree));
        }
    }
}

#[test]
fn offline_talent_and_rune_labels_match_the_german_game_client() {
    let js = include_str!("../../../web/world-editor/compiled/balance.js");
    let words = include_str!("../../../crates/baylee-client-core/locales/de/interface/growth.ftl");
    let check = |key: String, prefix: &str| {
        let phrase = format!("{prefix}{key} = ");
        let name = words
            .lines()
            .find_map(|line| line.strip_prefix(&phrase))
            .unwrap_or_else(|| panic!("missing phrase for {key}"));
        assert!(js.contains(&format!("{key}: \"{name}\"")), "{key}");
    };
    for talent in Talent::ALL {
        // Every school labels its socket alike. Echo comes from Expedition.
        if !talent.is_socket() && talent != Talent::Echo {
            check(format!("{talent:?}"), "Growth");
        }
    }
    for rune in Rune::ALL {
        check(format!("{rune:?}"), "GrowthRune");
    }
}
