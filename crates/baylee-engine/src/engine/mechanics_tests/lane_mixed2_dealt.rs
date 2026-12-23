//! "… is dealt to [somebody] instead" (CR 614.9), said by an ability that
//! resolved: whom the damage is for, whose it is, and how often.

use super::*;
use baylee_cards_dsl::{
    Amount, DealtBy, DealtInstead, DealtInsteadTo, DealtTo, Filter, TargetReq, TargetSpec, spell,
};
use baylee_core::ids::Defender;

const WARDEN: u32 = 9950;
const OX: u32 = 9951;
const WOLF: u32 = 9952;
const PINGER: u32 = 9953;
const BOLT: u32 = 9954;
const RAIDER: u32 = 9955;

static CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

const fn all(from: DealtTo, to: DealtInsteadTo) -> DealtInstead {
    DealtInstead {
        from,
        by: DealtBy::Anything,
        combat_only: false,
        next: false,
        to,
    }
}

/// The next damage to it or its controller goes to any target.
const NEXT_ELSEWHERE: u32 = 0;
/// All damage to it goes to target creature.
const ALL_TO_A_CREATURE: u32 = 1;
/// All damage to target creature goes to its controller.
const ALL_TO_ME: u32 = 2;
/// All damage to its controller and their creatures goes to target creature.
const ALL_OF_MINE: u32 = 3;
/// All combat damage target creature would deal to you goes to its controller.
const COMBAT_BACK: u32 = 4;
/// The next combat damage target creature would deal to it, that creature
/// deals to itself.
const NEXT_TO_ITSELF: u32 = 5;
/// The next combat damage it would deal to an opponent goes to target creature.
const NEXT_FROM_IT: u32 = 6;
/// The next combat damage it would deal goes to its controller.
const NEXT_ON_ME: u32 = 7;
/// The next damage of an instant or sorcery to you goes to its controller.
const NEXT_SPELL_BACK: u32 = 8;

static WARDEN_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::DealtInstead(&DealtInstead {
            next: true,
            ..all(
                DealtTo::YouAnd(TargetSpec::ThisObject),
                DealtInsteadTo::Target(TargetSpec::AnyTarget),
            )
        })],
        Some(TargetReq::one(TargetSpec::AnyTarget)),
    ),
    free(
        &[Effect::DealtInstead(&all(
            DealtTo::Permanent(TargetSpec::ThisObject),
            DealtInsteadTo::Target(CREATURE),
        ))],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::DealtInstead(&all(
            DealtTo::Permanent(CREATURE),
            DealtInsteadTo::You,
        ))],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::DealtInstead(&all(
            DealtTo::YouAndYours(&Filter::YOUR_CREATURE),
            DealtInsteadTo::Target(CREATURE),
        ))],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::DealtInstead(&DealtInstead {
            by: DealtBy::Object(CREATURE),
            combat_only: true,
            ..all(DealtTo::You, DealtInsteadTo::ItsController)
        })],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::DealtInstead(&DealtInstead {
            by: DealtBy::Object(CREATURE),
            combat_only: true,
            next: true,
            ..all(
                DealtTo::Permanent(TargetSpec::ThisObject),
                DealtInsteadTo::Target(CREATURE),
            )
        })],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::DealtInstead(&DealtInstead {
            by: DealtBy::Object(TargetSpec::ThisObject),
            combat_only: true,
            next: true,
            ..all(DealtTo::AnOpponent, DealtInsteadTo::Target(CREATURE))
        })],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::DealtInstead(&DealtInstead {
            by: DealtBy::Object(TargetSpec::ThisObject),
            combat_only: true,
            next: true,
            ..all(DealtTo::Anything, DealtInsteadTo::You)
        })],
        None,
    ),
    free(
        &[Effect::DealtInstead(&DealtInstead {
            by: DealtBy::Matching(&Filter::INSTANT_OR_SORCERY),
            next: true,
            ..all(DealtTo::You, DealtInsteadTo::ItsController)
        })],
        None,
    ),
];

static PING: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(2),
        target: TargetSpec::AnyTarget,
    }],
    Some(TargetReq::one(TargetSpec::AnyTarget)),
)];

static BOLT_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::AnyTarget,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyTarget))
)];

struct Board {
    engine: Bench,
    warden: ObjectId,
    ox: ObjectId,
    wolf: ObjectId,
    raider: ObjectId,
}

/// My Warden 2/8, Ox 1/8 and pinger; their Wolf 3/9, Raider 2/9 and Bolts.
fn board(seed: u64) -> Board {
    let body = |index, name, power, toughness, abilities| {
        card(
            index,
            creature_face(name, "{0}", power, toughness),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        body(WARDEN, "Warden", 2, 8, WARDEN_ABILITIES),
        body(OX, "Ox", 1, 8, &[]),
        body(WOLF, "Wolf", 3, 9, &[]),
        body(RAIDER, "Raider", 2, 9, &[]),
        card(
            PINGER,
            face("Pinger", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            PING,
        ),
        card(
            BOLT,
            face("Bolt", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            BOLT_ABILITIES,
        ),
    ];
    let mut engine = bench_now(
        seed,
        cards,
        [
            Seat::with(&[WARDEN, OX, PINGER]),
            Seat::with(&[WOLF, RAIDER]).holding(&[BOLT, BOLT]),
        ],
    );
    to_main(&mut engine, me());
    let on = |index| the(&engine, ZoneLocation::Battlefield, index);
    Board {
        warden: on(WARDEN),
        ox: on(OX),
        wolf: on(WOLF),
        raider: on(RAIDER),
        engine,
    }
}

impl Board {
    fn aim(&mut self, objects: &[ObjectId], players: &[PlayerId]) {
        self.engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: players.to_vec(),
                },
            )
            .expect("a legal target");
        settle(&mut self.engine, me());
    }

    fn ward(&mut self, ability: u32, target: Option<ObjectId>) {
        activate(&mut self.engine, me(), self.warden, ability);
        match target {
            Some(target) => self.aim(&[target], &[]),
            None => settle(&mut self.engine, me()),
        }
    }

    fn ping(&mut self, objects: &[ObjectId], players: &[PlayerId]) {
        let pinger = the(&self.engine, ZoneLocation::Battlefield, PINGER);
        activate(&mut self.engine, me(), pinger, 0);
        self.aim(objects, players);
    }

    /// They Bolt this player in their main phase.
    fn bolt(&mut self, player: PlayerId) {
        to_main(&mut self.engine, them());
        let card = objects(&self.engine, ZoneLocation::Hand(them()), BOLT)[0];
        self.engine
            .apply(them(), PlayerAction::CastSpell { card })
            .expect("a free spell");
        self.engine
            .apply(
                them(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![player],
                },
            )
            .expect("a legal target");
        settle(&mut self.engine, them());
    }

    fn hurt(&self, id: ObjectId) -> u16 {
        self.engine
            .state()
            .object(id)
            .map_or(u16::MAX, |object| object.damage)
    }

    fn lives(&self) -> (i32, i32) {
        (life(&self.engine, me()), life(&self.engine, them()))
    }

    /// `seat` attacks the other with these; the blocks are (blocker, attacker).
    fn fight(&mut self, seat: PlayerId, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
        walk_until(
            &mut self.engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == seat),
        );
        let other = if seat == me() { them() } else { me() };
        self.engine
            .apply(
                seat,
                PlayerAction::DeclareAttackers {
                    attackers: attackers
                        .iter()
                        .map(|id| (*id, Defender::Player(other)))
                        .collect(),
                },
            )
            .expect("the attack is legal");
        if !blocks.is_empty() {
            walk_until(&mut self.engine, |e| {
                matches!(e.pending(), Pending::ChooseBlockers { .. })
            });
            self.engine
                .apply(
                    other,
                    PlayerAction::DeclareBlockers {
                        blockers: blocks.to_vec(),
                    },
                )
                .expect("the blocks are legal");
        }
    }

    fn after_combat(&mut self) {
        walk_until(&mut self.engine, |e| {
            e.state().turn.phase == Phase::SecondMain
        });
    }

    /// Walks to their turn and stops where I hold priority in their upkeep.
    fn their_turn(&mut self) {
        walk_until(&mut self.engine, |e| {
            e.state().turn.active == them()
                && e.state().zones.stack_is_empty()
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
        });
    }
}

/// "The next time damage would be dealt to this creature and/or you this turn,
/// that damage is dealt to any target instead."
#[test]
fn the_next_damage_to_it_or_you_goes_elsewhere_once() {
    let mut b = board(9950);
    let (warden, wolf) = (b.warden, b.wolf);
    b.ward(NEXT_ELSEWHERE, Some(wolf));
    // Damage to somebody else does not use it up.
    b.ping(&[], &[them()]);
    assert_eq!((b.lives(), b.hurt(wolf)), ((20, 18), 0));
    b.ping(&[warden], &[]);
    assert_eq!((b.hurt(warden), b.hurt(wolf)), (0, 2));
    b.ping(&[], &[me()]);
    assert_eq!((b.lives(), b.hurt(wolf)), ((18, 18), 2), "only the next");
}

/// All of the damage dealt at that time, to both of them (CR 120.2a: combat
/// damage is dealt at once).
#[test]
fn the_next_time_is_all_the_damage_dealt_then() {
    let mut b = board(9951);
    let (warden, ox, wolf, raider) = (b.warden, b.ox, b.wolf, b.raider);
    b.their_turn();
    activate(&mut b.engine, me(), warden, NEXT_ELSEWHERE);
    b.aim(&[ox], &[]);
    b.fight(them(), &[wolf, raider], &[(warden, raider)]);
    b.after_combat();
    assert_eq!(b.lives(), (20, 20));
    assert_eq!((b.hurt(warden), b.hurt(ox)), (0, 5));
    // The blocker's own damage was for neither of them.
    assert_eq!(b.hurt(raider), 2);
}

/// "All damage that would be dealt to it this turn is dealt to target creature
/// instead", until the turn ends and not after it.
#[test]
fn all_damage_to_it_goes_to_the_target_until_the_turn_ends() {
    let mut b = board(9952);
    let (warden, wolf) = (b.warden, b.wolf);
    b.ward(ALL_TO_A_CREATURE, Some(wolf));
    b.ping(&[warden], &[]);
    b.ping(&[warden], &[]);
    b.ping(&[], &[me()]);
    assert_eq!((b.hurt(warden), b.hurt(wolf)), (0, 4));
    assert_eq!(b.lives(), (18, 20));
    b.their_turn();
    b.ping(&[warden], &[]);
    assert_eq!((b.hurt(warden), b.hurt(wolf)), (2, 0), "this turn only");
}

/// "All damage that would be dealt to target creature this turn is dealt to
/// you instead."
#[test]
fn all_damage_to_a_creature_goes_to_you() {
    let mut b = board(9953);
    let (warden, ox) = (b.warden, b.ox);
    b.ward(ALL_TO_ME, Some(ox));
    b.ping(&[ox], &[]);
    b.ping(&[warden], &[]);
    assert_eq!((b.hurt(ox), b.hurt(warden)), (0, 2));
    assert_eq!(b.lives(), (18, 20));
}

/// "All damage that would be dealt to you and creatures you control is dealt
/// to the chosen creature instead": to itself it is dealt as before.
#[test]
fn one_creature_takes_what_you_and_the_others_would() {
    let mut b = board(9954);
    let (warden, ox, wolf) = (b.warden, b.ox, b.wolf);
    b.ward(ALL_OF_MINE, Some(ox));
    b.ping(&[], &[me()]);
    b.ping(&[warden], &[]);
    b.ping(&[ox], &[]);
    b.ping(&[wolf], &[]);
    assert_eq!((b.hurt(warden), b.hurt(ox), b.hurt(wolf)), (0, 6, 2));
    assert_eq!(b.lives(), (20, 20));
}

/// "All combat damage that would be dealt to you this turn by target creature
/// is dealt to its controller instead."
#[test]
fn combat_damage_of_one_creature_is_dealt_to_its_controller() {
    let mut b = board(9955);
    let (warden, wolf, raider) = (b.warden, b.wolf, b.raider);
    b.their_turn();
    activate(&mut b.engine, me(), warden, COMBAT_BACK);
    b.aim(&[wolf], &[]);
    b.fight(them(), &[wolf, raider], &[]);
    b.after_combat();
    assert_eq!(b.lives(), (18, 17), "the Raider's damage is dealt to me");
}

/// "The next time target attacking creature would deal combat damage to this
/// creature this turn, that creature deals that damage to itself instead."
#[test]
fn an_attacker_hurts_itself() {
    let mut b = board(9956);
    let (warden, wolf) = (b.warden, b.wolf);
    b.their_turn();
    activate(&mut b.engine, me(), warden, NEXT_TO_ITSELF);
    b.aim(&[wolf], &[]);
    b.fight(them(), &[wolf], &[(warden, wolf)]);
    b.after_combat();
    // Three of its own and two of the Warden's.
    assert_eq!((b.hurt(warden), b.hurt(wolf)), (0, 5));
}

/// "The next time this creature would deal combat damage to an opponent this
/// turn, it deals that damage to target creature instead": blocked, it deals
/// its damage to the blocker, and the effect waits in vain.
#[test]
fn damage_to_an_opponent_goes_to_a_creature() {
    for (blocked, lives, wolf_hurt, raider_hurt) in
        [(false, (20, 20), 2, 0), (true, (20, 20), 0, 2)]
    {
        let mut b = board(9957);
        let (warden, wolf, raider) = (b.warden, b.wolf, b.raider);
        b.ward(NEXT_FROM_IT, Some(wolf));
        b.ping(&[], &[me()]);
        let blocks: &[_] = if blocked { &[(raider, warden)] } else { &[] };
        b.fight(me(), &[warden], blocks);
        b.after_combat();
        assert_eq!(b.lives(), (lives.0 - 2, lives.1), "blocked: {blocked}");
        assert_eq!((b.hurt(wolf), b.hurt(raider)), (wolf_hurt, raider_hurt));
    }
}

/// "The next time it would deal combat damage this turn, it deals that damage
/// to you instead."
#[test]
fn its_own_damage_comes_back() {
    let mut b = board(9958);
    let (warden, raider) = (b.warden, b.raider);
    b.ward(NEXT_ON_ME, None);
    b.fight(me(), &[warden], &[(raider, warden)]);
    b.after_combat();
    assert_eq!(b.lives(), (18, 20));
    assert_eq!((b.hurt(raider), b.hurt(warden)), (0, 2));
}

/// "The next time an instant or sorcery spell would deal damage to you this
/// turn, that spell deals that damage to its controller instead."
#[test]
fn a_spell_and_no_ability_is_turned_on_its_controller() {
    let mut b = board(9959);
    b.their_turn();
    b.ward(NEXT_SPELL_BACK, None);
    b.ping(&[], &[me()]);
    assert_eq!(b.lives(), (18, 20), "an artifact is no spell");
    b.bolt(me());
    assert_eq!(b.lives(), (18, 17));
    b.bolt(me());
    assert_eq!(b.lives(), (15, 17), "only the next");
}
