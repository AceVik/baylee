use super::*;
use crate::engine::{Agent, Agents};
use tokio::sync::mpsc;

fn agent(engine: &Identity, occupied: bool) -> Agent {
    Agent {
        name: "synthetic".into(),
        local: true,
        capacity: 1,
        engines: vec![engine.clone()],
        tx: mpsc::unbounded_channel().0,
        games: if occupied {
            vec!["game".into()]
        } else {
            Vec::new()
        },
        usage: None,
    }
}

/// A ranked duel is played on one engine only: this gateway's own build, and
/// where the gateway brings its agent along, only if the signed release has
/// that very engine.
#[test]
fn a_ranked_engine_is_this_build_s_and_under_a_supervisor_the_signed_release_s_too() {
    let own = own_ranked();
    let mut other = own.clone();
    other.cards = format!("registry@{}", "0".repeat(40));
    let mut agents = Agents::default();
    assert_eq!(
        agents.ranked_identity(),
        Ok(own.clone()),
        "the operator's agent"
    );
    for (release, chosen) in [
        (Vec::new(), Err(NoRanked::NoRelease)),
        (
            vec![native(Variant::Standard), own.clone()],
            Ok(own.clone()),
        ),
        // Changed source, or a commit past the release's.
        (vec![other], Err(NoRanked::OtherSource)),
        (vec![native(Variant::Standard)], Err(NoRanked::OtherSource)),
    ] {
        agents.brought = Some(release);
        assert_eq!(agents.ranked_identity(), chosen);
    }
}

#[test]
fn ranked_inventory_distinguishes_full_from_missing_and_counts_only_the_exact_build() {
    let current = native(Variant::StandardLoops);
    let mut incompatible = current.clone();
    incompatible.rules = "different-rules".into();
    let mut agents = Agents::default();
    agents
        .connected
        .insert("other".into(), agent(&incompatible, false));
    assert_eq!(agents.installed_spare(&current), None);
    agents
        .connected
        .insert("occupied".into(), agent(&current, true));
    assert_eq!(agents.installed_spare(&current), Some(0));
    agents
        .connected
        .insert("free".into(), agent(&current, false));
    assert_eq!(agents.installed_spare(&current), Some(1));
    if current.ranked_compatibility().is_some() {
        assert_eq!(agents.ranked_replica_capacity(), Some((current, 1)));
    } else {
        assert!(agents.ranked_replica_capacity().is_none());
    }
}

#[test]
fn tower_inventory_and_assignment_never_substitute_another_build_or_full_agent() {
    let identity = native(Variant::Tower);
    assert_eq!(identity.ai, "tower-house-23");
    assert_eq!(identity.rules, "tower-6");
    assert_eq!(native(Variant::Standard).ai, "standard-house-39");
    let mut old = identity.clone();
    old.build = "retained-tower-build".into();
    old.rules = "tower-2".into();
    old.ai = "tower-house-19".into();
    let mut agents = Agents::default();
    agents
        .connected
        .insert("standard".into(), agent(&native(Variant::Standard), false));
    assert!(agents.tower_inventory().unwrap().installed.is_empty());
    assert!(agents.pick_exact(&identity).is_none());
    agents.connected.insert("old".into(), agent(&old, false));
    assert!(agents.pick_exact(&identity).is_none());
    agents
        .connected
        .insert("current".into(), agent(&identity, true));
    let inventory = agents.tower_inventory().unwrap();
    assert_eq!(
        inventory.installed.len(),
        2,
        "busy agents retain compatibility"
    );
    assert!(inventory.installed.contains(&identity));
    assert_eq!(inventory.available, vec![old.clone()]);
    assert!(agents.pick_exact(&identity).is_none());
    agents.connected.get_mut("current").unwrap().games.clear();
    agents
        .connected
        .insert("copy".into(), agent(&identity, false));
    assert_eq!(
        agents.tower_inventory().unwrap().available.len(),
        2,
        "deduplicate exact inventories"
    );
    assert_eq!(
        agents.pick_exact(&identity).unwrap(),
        ("copy".into(), identity.clone())
    );
    assert_eq!(
        agents.pick_variant(Variant::Tower, None).unwrap(),
        ("copy".into(), identity.clone())
    );
    assert_eq!(agents.pick_exact(&old).unwrap(), ("old".into(), old));
    let mut changed = identity;
    changed.cards = "a".repeat(40);
    assert!(agents.pick_exact(&changed).is_none());
}

/// An older build an agent keeps is taken with its list and found only when
/// asked for exactly, as a resumed game asks: a new game, Tower's inventory
/// and its runs never see it.
#[test]
fn an_older_build_is_found_only_by_the_game_that_names_it() {
    for variant in [Variant::Standard, Variant::Tower] {
        let current = native(variant);
        let mut older = current.clone();
        older.protocol -= 1;
        older.build = "older-build".into();
        let mut agents = Agents::default();
        agents
            .connected
            .insert("keeps".into(), agent(&older, false));
        assert!(agents.pick_variant(variant, None).is_none(), "{variant:?}");
        assert_eq!(
            agents.pick_exact(&older),
            Some(("keeps".into(), older.clone())),
            "{variant:?}"
        );
        if variant == Variant::Tower {
            assert!(
                agents.tower_inventory().unwrap().installed.is_empty(),
                "an older Tower build is advertised to no authority"
            );
        }
        agents
            .connected
            .insert("now".into(), agent(&current, false));
        assert_eq!(
            agents.pick_variant(variant, None),
            Some(("now".into(), current.clone())),
            "{variant:?}"
        );
    }
}
