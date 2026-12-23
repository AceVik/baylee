//! The Ring as the house reads it from `AIProfile::RING_BEARER`, and what the
//! generations before it keep doing (CR 701.54c).
use super::*;

/// Every level's reading before the Ring had one.
fn prior(profile: AIProfile) -> AIProfile {
    profile.at_generation(AIProfile::MANA_NET_P7)
}

/// Their attacker, a 2/3, in front of our untapped 2/4: a block nobody dies
/// in, and worth making for the damage it stops.
fn a_block_that_costs_nothing(temptations: u8) -> (PlayerView, Pending) {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut attacker = permanent(obj(1), them, 2);
    attacker.toughness = Some(3);
    let mut blocker = permanent(obj(10), me, 2);
    blocker.toughness = Some(4);
    blocker.mana_value = 4;
    let mut v = view(0, &[20, 20], vec![blocker, attacker]);
    v.active = them;
    v.step = baylee_view::Step::DeclareBlockers;
    v.combat.attackers = vec![baylee_view::AttackerView {
        creature: obj(1),
        defending: Defender::Player(me),
        blocked: false,
    }];
    if temptations > 0 {
        v.seats[1].ring_temptations = temptations;
        v.seats[1].ring_bearer = Some(obj(1));
    }
    let pending = Pending::ChooseBlockers {
        demands: Vec::new(),
        player: me,
        attacker: them,
        blockers: vec![baylee_engine::choice::BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1)],
        }],
        capacity: Vec::new(),
        obeying: Vec::new(),
        bounds: Vec::new(),
    };
    (v, pending)
}

fn blocks(profile: AIProfile, (v, pending): &(PlayerView, Pending)) -> bool {
    match HeuristicAgent::new(profile).act(v, pending) {
        PlayerAction::DeclareBlockers { blockers } => !blockers.is_empty(),
        other => panic!("not a block answer: {other:?}"),
    }
}

/// From the third temptation a blocker is sacrificed whatever the damage did,
/// so the free block is a creature given away for two damage.
#[test]
fn a_ring_bearer_that_eats_its_blockers_is_not_blocked_for_two_damage() {
    let expert = AIProfile::EXPERT;
    assert!(blocks(expert, &a_block_that_costs_nothing(0)));
    assert!(blocks(expert, &a_block_that_costs_nothing(2)));
    assert!(!blocks(expert, &a_block_that_costs_nothing(3)));
    assert!(!blocks(expert, &a_block_that_costs_nothing(7)));
    assert!(
        blocks(prior(expert), &a_block_that_costs_nothing(3)),
        "an older generation plays as it did"
    );
}

/// Our 2/2 against their untapped 3/3, which would eat it, and may not block
/// it while it bears the Ring: its power is greater.
#[test]
fn a_ring_bearer_attacks_past_the_bigger_creature_that_cannot_block_it() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut v = view(
        0,
        &[20, 20],
        vec![permanent(obj(1), me, 2), permanent(obj(20), them, 3)],
    );
    let attack = |profile: AIProfile, v: &PlayerView| {
        HeuristicAgent::new(profile).attack(v, &[obj(1)], &[Defender::Player(them)])
    };
    let expert = AIProfile::EXPERT;
    assert!(attack(expert, &v).is_empty(), "a 2/2 stays home");
    v.seats[0].ring_temptations = 1;
    v.seats[0].ring_bearer = Some(obj(1));
    assert_eq!(attack(expert, &v), [(obj(1), Defender::Player(them))]);
    assert!(attack(prior(expert), &v).is_empty());
}

/// The filter and the amount cards ask the Ring with.
#[test]
fn a_filter_and_an_amount_read_the_ring_from_its_generation() {
    use baylee_cards_dsl::{Amount, Filter, PlayerRel, ZoneRef};
    use worth::{Aim, Origin};
    let me = PlayerId::new(0);
    let (bearer, other) = (permanent(obj(1), me, 2), permanent(obj(2), me, 2));
    let mut v = view(0, &[20, 20], vec![bearer.clone(), other.clone()]);
    v.seats[0].ring_temptations = 5;
    v.seats[0].ring_bearer = Some(obj(1));
    let current = HeuristicAgent::new(AIProfile::EXPERT);
    let before = HeuristicAgent::new(prior(AIProfile::EXPERT));
    let bears = |agent: &HeuristicAgent, object: &PublicObject| {
        agent.filter_matches(&Filter::RingBearer, &v, object, ZoneRef::Battlefield, None)
    };
    assert_eq!(bears(&current, &bearer), Some(true));
    assert_eq!(bears(&current, &other), Some(false));
    assert_eq!(bears(&before, &bearer), None);
    let count = |agent: &HeuristicAgent| {
        let origin = Origin {
            id: obj(1),
            object: Some(&bearer),
        };
        let amount = Amount::RingTemptedCount(PlayerRel::You);
        agent.count(&v, origin, amount, Aim::Nothing, 0)
    };
    assert_eq!(count(&current), Some(5), "past the fourth");
    assert_eq!(count(&before), None);
}
