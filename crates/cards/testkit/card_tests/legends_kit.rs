//! Small helpers for the Arabian Nights / Antiquities / Legends tests: a
//! board in one call, mana in the pool, an attack, a block, a target.
//!
//! Nothing here knows a card. Every test that uses it states the oracle
//! sentence it plays and asserts what the sentence says.

#[allow(clippy::wildcard_imports)] // the card tests' own vocabulary
use super::*;
use baylee_engine::choice::BlockOption;
use baylee_engine::turn::Step;

pub use super::legends_ids as ids;

pub const P0: PlayerId = PlayerId::new(0);
pub const P1: PlayerId = PlayerId::new(1);

/// Check which permanents the static ability reaches before animation.
/// A power bonus alone is invisible on a noncreature, so check the
/// recipient filter on the battlefield as well (CR 208.3, 308.2).
pub fn kindred_static(source: CardIndex) {
    kindred_statics(source, 1);
}

/// A kindred permanent can match an attack or combat-damage filter even
/// though it cannot attack without first becoming a creature (CR 308.2).
/// Test the filter against the permanent in play before animation.
#[track_caller]
pub fn kindred_recipient(
    source: CardIndex,
    select: impl Fn(&baylee_cards_dsl::AbilityDef) -> Option<&baylee_cards_dsl::Filter>,
) {
    use baylee_core::generated::index;
    let e = game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[source, index::FIRDOCH_CORE, index::SOL_RING],
        &[],
        &[],
        &[],
        |e| aim(e, &[], &[P1]),
    );
    let id = obj(&e, P0, source);
    let state = e.state();
    let abilities = state.object(id).unwrap().printed_abilities(&RegistryLookup);
    let filter = abilities
        .iter()
        .find_map(select)
        .expect("the printed selection");
    let accepts = |card| {
        baylee_engine::eval::matches(
            filter,
            state,
            state.object(obj(&e, P0, card)).unwrap(),
            P0,
            id,
        )
    };
    assert!(accepts(index::FIRDOCH_CORE));
    assert!(!accepts(index::SOL_RING));
}

/// A kindred Wall blocks, then stops being a creature. It is still the
/// same Wall that blocked the Bears this turn.
pub fn wall_after_block(glyph: CardIndex) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    use baylee_core::generated::index;
    let mut e = game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::FIRDOCH_CORE],
        &[index::ENSOUL_ARTIFACT, index::DISENCHANT, glyph],
        &[],
    );
    let bear = obj(&e, P0, index::GRIZZLY_BEARS);
    let wall = obj(&e, P1, index::FIRDOCH_CORE);
    float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_at(&mut e, P0, index::ENSOUL_ARTIFACT, &[wall], &[]);
    let aura = obj(&e, P0, index::ENSOUL_ARTIFACT);
    attack(&mut e, &[bear]);
    block(&mut e, &[(wall, bear)]);
    float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_at(&mut e, P0, index::DISENCHANT, &[aura], &[]);
    assert!(!types(&e, wall).intersects(TypeSet::CREATURE));
    (e, bear, wall)
}

/// Check every clause of a lord granting several bonuses.
pub fn kindred_statics(source: CardIndex, expected: usize) {
    use baylee_cards_dsl::AbilityDef;
    use baylee_core::{generated::index, preset::RULES_REVISION};
    let e = game_at_with(
        RULES_REVISION,
        SEED,
        &[source, index::FIRDOCH_CORE, index::SOL_RING],
        &[],
        &[],
        &[],
        |e| yes_no(e, false),
    );
    let id = obj(&e, P0, source);
    let core = obj(&e, P0, index::FIRDOCH_CORE);
    let ring = obj(&e, P0, index::SOL_RING);
    let state = e.state();
    assert!(!types(&e, core).intersects(TypeSet::CREATURE));
    let abilities = state.object(id).unwrap().printed_abilities(&RegistryLookup);
    assert!(
        abilities
            .iter()
            .filter(|a| {
                let AbilityDef::Static(rule) = a else {
                    return false;
                };
                let includes = |target| {
                    baylee_engine::eval::matches(
                        &rule.filter,
                        state,
                        state.object(target).unwrap(),
                        P0,
                        id,
                    )
                };
                includes(core) && !includes(ring)
            })
            .count()
            >= expected,
        "the kindred artifact alone has the named subtype"
    );
}

/// A duel at player 0's first main phase: boards and hands as given, a Forest
/// library behind each seat.
#[track_caller]
pub fn game(
    seed: u64,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
    p1_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    game_with(seed, p0_board, p1_board, p0_hand, p1_hand, |e| {
        panic!(
            "nothing was expected before the main phase, got {:?}",
            e.pending()
        )
    })
}

/// The same, for boards whose permanents ask something in player 0's first
/// upkeep ("unless you pay", "unless you sacrifice"): every question that is
/// not a plain priority is handed to `answer` until the main phase is reached.
#[track_caller]
pub fn game_with(
    seed: u64,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
    p1_hand: &[CardIndex],
    answer: impl FnMut(&mut Engine<RegistryLookup>),
) -> Engine<RegistryLookup> {
    game_at_with(0, seed, p0_board, p1_board, p0_hand, p1_hand, answer)
}

/// [`game`] at the current rules revision
/// ([`baylee_core::preset::RULES_REVISION`]), as a new table plays it; [`game`]
/// plays revision 0, as training and every record from before it do.
#[track_caller]
pub fn game_now(
    seed: u64,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
    p1_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    game_at_with(
        baylee_core::preset::RULES_REVISION,
        seed,
        p0_board,
        p1_board,
        p0_hand,
        p1_hand,
        |e| {
            panic!(
                "nothing was expected before the main phase, got {:?}",
                e.pending()
            )
        },
    )
}

/// [`game`] at rules revision `revision`: a card a revision changed is
/// played at both sides of it (`docs/cards.md` §"A fix that changes how a
/// card plays").
#[track_caller]
pub fn game_at(
    revision: u16,
    seed: u64,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
    p1_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    game_at_with(revision, seed, p0_board, p1_board, p0_hand, p1_hand, |e| {
        panic!(
            "nothing was expected before the main phase, got {:?}",
            e.pending()
        )
    })
}

/// A Two-Headed Giant game at rules revision `revision`, in player 0's main
/// phase: they have `own` on the battlefield, and player 1 of their team `mate`.
#[track_caller]
pub fn team_game_at(
    revision: u16,
    seed: u64,
    own: &[CardIndex],
    mate: &[CardIndex],
) -> Engine<RegistryLookup> {
    let mut e = Duel::table(seed, forest(), 4)
        .team(0, 1)
        .team(1, 1)
        .team(2, 2)
        .team(3, 2)
        .battlefield(0, own)
        .battlefield(1, mate)
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            two_headed_giant: true,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// Attacks player 2 of such a game with all of `attackers`.
#[track_caller]
pub fn team_attack(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = attackers_offered(e);
    assert!(attackers.iter().all(|id| able.contains(id)), "{able:?}");
    let at = Defender::Player(PlayerId::new(2));
    let attackers = attackers.iter().map(|id| (*id, at)).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// [`game_with`] at rules revision `revision`.
#[track_caller]
pub fn game_at_with(
    revision: u16,
    seed: u64,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
    p1_hand: &[CardIndex],
    mut answer: impl FnMut(&mut Engine<RegistryLookup>),
) -> Engine<RegistryLookup> {
    let mut e = Duel::new(seed, forest())
        .battlefield(0, p0_board)
        .battlefield(1, p1_board)
        .hand(0, p0_hand)
        .hand(1, p1_hand)
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    for _ in 0..60 {
        if matches!(e.state().turn.phase, Phase::FirstMain)
            && e.state().turn.active == P0
            && matches!(e.pending(), Pending::Priority { .. })
        {
            return e;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            _ => answer(&mut e),
        }
    }
    panic!("never reached the first main phase: {:?}", e.pending());
}

/// Answers the pending yes/no question.
#[track_caller]
pub fn yes_no(e: &mut Engine<RegistryLookup>, yes: bool) {
    let Pending::YesNo { player, .. } = e.pending().clone() else {
        panic!("a yes/no question was expected, got {:?}", e.pending());
    };
    e.apply(player, PlayerAction::YesNo(yes)).unwrap();
}

/// Adds mana straight to a seat's pool (the harness' own capability) and
/// refreshes the offer, so the next question sees it.
#[track_caller]
pub fn float(e: &mut Engine<RegistryLookup>, seat: PlayerId, mana: &[(ManaColor, u32)]) {
    let state = e.dev_state_mut(seat).expect("the harness may set up");
    for (color, n) in mana {
        state.players[usize::from(seat.get())]
            .mana_pool
            .add(*color, *n);
    }
    e.refresh_offer();
}

/// The seat's pool holds this many mana of any colour.
pub fn pool_total(e: &Engine<RegistryLookup>, seat: PlayerId) -> u64 {
    e.state().players[usize::from(seat.get())].mana_pool.total()
}

pub fn pool_of(e: &Engine<RegistryLookup>, seat: PlayerId, color: ManaColor) -> u32 {
    e.state().players[usize::from(seat.get())]
        .mana_pool
        .available(color)
}

#[track_caller]
pub fn obj(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    on_battlefield(e, seat, card).expect("the card is on the battlefield")
}

pub fn tapped(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .expect("object exists")
        .status
        .contains(Status::TAPPED)
}

pub fn life(e: &Engine<RegistryLookup>, seat: PlayerId) -> i32 {
    e.state().players[usize::from(seat.get())].life
}

pub fn damage_on(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state().object(id).expect("object exists").damage
}

/// Answers the pending target choice.
#[track_caller]
pub fn aim(e: &mut Engine<RegistryLookup>, objects: &[ObjectId], players: &[PlayerId]) {
    let Pending::ChooseTargets { player, .. } = e.pending().clone() else {
        panic!("a target choice was expected, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseTargets {
            objects: objects.to_vec(),
            players: players.to_vec(),
        },
    )
    .expect("the target came out of the offer");
}

/// Answers what an announcement asks for its targets: one "target player" is
/// a question for a player, everything else one for targets.
#[track_caller]
fn aim_if_asked(e: &mut Engine<RegistryLookup>, objects: &[ObjectId], players: &[PlayerId]) {
    match (e.pending(), players) {
        (Pending::ChooseTargets { .. }, _) => aim(e, objects, players),
        (Pending::ChoosePlayer { .. }, [player]) => aim_player(e, *player),
        _ => {}
    }
}

/// Lets the stack empty (every pass is a pass; combat is declared empty).
#[track_caller]
pub fn settle(e: &mut Engine<RegistryLookup>) {
    pass_until(e, stack_is_empty);
}

/// Casts `card` off floating mana, aims it, and lets it resolve.
#[track_caller]
pub fn cast_at(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    cast_with_floating(e, seat, card);
    aim_if_asked(e, objects, players);
    settle(e);
}

/// Activates `index` of `card` for `seat`, aims it if asked, resolves it.
#[track_caller]
pub fn use_ability(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    index: u32,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    activate(e, seat, card, index);
    aim_if_asked(e, objects, players);
    settle(e);
}

/// Whether the ability is on the offer to `seat` right now.
pub fn offered(e: &Engine<RegistryLookup>, card: CardIndex, seat: PlayerId, index: u32) -> bool {
    let Pending::Priority { legal, player } = e.pending() else {
        return false;
    };
    *player == seat
        && legal.abilities.iter().any(|(id, ai)| {
            *ai == index
                && e.state()
                    .object(*id)
                    .is_some_and(|o| o.card.is_some_and(|c| c.index == card))
        })
}

/// Walks to the declare-attackers question and returns who may attack.
#[track_caller]
pub fn attackers_offered(e: &mut Engine<RegistryLookup>) -> Vec<ObjectId> {
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = e.pending().clone() else {
        unreachable!()
    };
    attackers
}

/// Declares attackers at the pending question; returns the blocks offered to
/// the defender.
#[track_caller]
pub fn declare(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) -> Vec<BlockOption> {
    let Pending::ChooseAttackers { player, .. } = e.pending().clone() else {
        panic!("no attacker question: {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::DeclareAttackers {
            attackers: attackers
                .iter()
                .map(|a| (*a, Defender::Player(if player == P0 { P1 } else { P0 })))
                .collect(),
        },
    )
    .expect("the attackers came out of the offer");
    for _ in 0..40 {
        match e.pending().clone() {
            Pending::ChooseBlockers { blockers, .. } => return blockers,
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected on the way to the blockers: {other:?}"),
        }
    }
    panic!("never reached the declare-blockers question")
}

/// Attack alone and stop at the choice of a target for the attack trigger.
#[track_caller]
pub fn attack_to_target(e: &mut Engine<RegistryLookup>, attacker: ObjectId) {
    assert!(attackers_offered(e).contains(&attacker));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, Defender::Player(P1))],
        },
    )
    .unwrap();
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
}

/// Equip a lifelinker, block it, and measure life gained before combat
/// damage. The equipment has no lifelink of its own.
#[track_caller]
pub fn life_from_becoming_blocked(
    revision: u16,
    seed: u64,
    equipment: CardIndex,
    ability: u32,
) -> i32 {
    use baylee_core::generated::index;
    let mut e = game_at(
        revision,
        seed,
        &[equipment, index::VAMPIRE_NIGHTHAWK],
        &[index::SERRA_ANGEL],
        &[],
        &[],
    );
    let attacker = obj(&e, P0, index::VAMPIRE_NIGHTHAWK);
    let blocker = obj(&e, P1, index::SERRA_ANGEL);
    float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P0, equipment, ability);
    aim(&mut e, &[attacker], &[]);
    settle(&mut e);
    attack(&mut e, &[attacker]);
    block(&mut e, &[(blocker, attacker)]);
    go_on(&mut e);
    assert_eq!(life(&e, P1), 19);
    life(&e, P0) - 20
}

/// Walks to the declare-attackers question, attacks, returns the blocks.
#[track_caller]
pub fn attack(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) -> Vec<BlockOption> {
    let able = attackers_offered(e);
    for a in attackers {
        assert!(able.contains(a), "{a:?} is not offered as an attacker");
    }
    declare(e, attackers)
}

/// The attacker replaces both moves to the graveyard while the pair is
/// destroyed. Its ability expires after this event (CR 614.4).
pub fn blocks_samurai(blocker: CardIndex) {
    use baylee_core::{generated::index, preset::RULES_REVISION};
    let samurai = index::SAMURAI_OF_THE_PALE_CURTAIN;
    for (revision, zone) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Exile)] {
        let mut e = game_at(revision, SEED, &[samurai], &[blocker], &[], &[]);
        let attacker = obj(&e, P0, samurai);
        let defender = obj(&e, P1, blocker);
        attack(&mut e, &[attacker]);
        block(&mut e, &[(defender, attacker)]);
        through_combat(&mut e);
        assert_eq!(zone_of(&e, attacker), Zone::Exile);
        assert_eq!(zone_of(&e, defender), zone);
    }
}

/// Declares the given blocks (blocker, attacker) and nothing else.
#[track_caller]
pub fn block(e: &mut Engine<RegistryLookup>, pairs: &[(ObjectId, ObjectId)]) {
    let Pending::ChooseBlockers { player, .. } = e.pending().clone() else {
        panic!("no block question: {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::DeclareBlockers {
            blockers: pairs.to_vec(),
        },
    )
    .expect("the blocks came out of the offer");
}

/// Whether `blocker` may block `attacker` per the offer.
pub fn may_block(offer: &[BlockOption], blocker: ObjectId, attacker: ObjectId) -> bool {
    offer
        .iter()
        .any(|b| b.blocker == blocker && b.attackers.contains(&attacker))
}

/// Passes until the game is in `step` with `seat` holding priority.
#[track_caller]
pub fn to_step(e: &mut Engine<RegistryLookup>, seat: PlayerId, step: Step) {
    pass_until(e, |e| {
        e.state().turn.step == step
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == seat)
    });
}

/// Passes until the second main phase.
#[track_caller]
pub fn through_combat(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.phase == Phase::SecondMain);
}

/// Puts a card of `seat`'s hand on top of their library, where the harness'
/// own deck is all Forests.
#[track_caller]
pub fn put_on_top(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let id = in_hand(e, seat, card).expect("the card is in hand");
    let state = e.dev_state_mut(seat).expect("the harness may set up");
    state
        .move_object(
            id,
            baylee_engine::zone::ZoneLocation::Library(seat),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .expect("a hand card may be moved");
    e.refresh_offer();
    id
}

pub fn zone_of(e: &Engine<RegistryLookup>, id: ObjectId) -> Zone {
    e.state().object(id).expect("object exists").zone
}

/// Answers whatever is asked until priority returns: a target, a sacrifice
/// or any card choice is the first of `pick` that the question offers; a
/// yes/no is `yes`; a number is `x`.
#[track_caller]
pub fn drive(e: &mut Engine<RegistryLookup>, pick: &[ObjectId], yes: bool, x: u32) {
    for _ in 0..12 {
        match e.pending().clone() {
            Pending::Priority { .. } => return,
            Pending::ChooseTargets {
                player, options, ..
            } => {
                let t = pick.iter().find(|p| options.contains(p)).copied();
                e.apply(
                    player,
                    PlayerAction::ChooseTargets {
                        objects: t.into_iter().collect(),
                        players: vec![],
                    },
                )
                .unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                let t = pick.iter().find(|p| options.contains(p)).copied();
                e.apply(
                    player,
                    PlayerAction::ChooseObjects {
                        objects: t.into_iter().collect(),
                    },
                )
                .unwrap();
            }
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(yes)).unwrap();
            }
            Pending::ChooseNumber { player, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(x)).unwrap();
            }
            other => panic!("drive does not know {other:?}"),
        }
    }
    panic!("still asking: {:?}", e.pending());
}

/// Casts `card` from hand off floating mana, answering the mode (`mode`, if
/// the spell is modal), X (`x`) and targets the announcement asks for, and
/// stops with the spell on the stack and priority back with the caster.
#[track_caller]
pub fn announce(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    mode: usize,
    x: u32,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    cast_with_floating(e, seat, card);
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let o = options
                    .iter()
                    .find(|o| matches!(o.kind, baylee_engine::choice::CastModeKind::Mode(m) if m == mode))
                    .unwrap_or_else(|| panic!("no mode {mode} in {options:?}"));
                e.apply(
                    player,
                    PlayerAction::ChooseMode(usize::try_from(o.index).unwrap()),
                )
                .unwrap();
            }
            Pending::ChooseNumber { player, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(x)).unwrap();
            }
            Pending::ChooseTargets { .. } => aim(e, objects, players),
            Pending::ChoosePlayer { player, .. } => {
                e.apply(player, PlayerAction::ChoosePlayer(players[0]))
                    .unwrap();
            }
            _ => return,
        }
    }
    panic!("announcement never finished: {:?}", e.pending());
}

/// `announce`, then let it resolve.
#[track_caller]
pub fn cast_modal(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    mode: usize,
    x: u32,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    announce(e, seat, card, mode, x, objects, players);
    settle(e);
}

/// Whether `card` in `seat`'s hand is on the castable list right now.
pub fn castable(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> bool {
    let Some(id) = in_hand(e, seat, card) else {
        return false;
    };
    matches!(e.pending(), Pending::Priority { player, legal } if *player == seat && legal.castable.contains(&id))
}

/// The current priority holder passes once.
#[track_caller]
pub fn pass_once(e: &mut Engine<RegistryLookup>) {
    let Pending::Priority { player, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    e.apply(player, PlayerAction::PassPriority).unwrap();
}

/// Answers a spell's "target player" with `seat`.
#[track_caller]
pub fn aim_player(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let Pending::ChoosePlayer { player, .. } = e.pending().clone() else {
        panic!("a player question was expected, got {:?}", e.pending());
    };
    e.apply(player, PlayerAction::ChoosePlayer(seat)).unwrap();
}

/// Attacks with `attacker`, which must be blocked if able (CR 509.1c), beside
/// `free`, which need not be: player 1, whose one creature able to block is
/// `blocker`, may neither decline nor block `free`, and blocks `attacker`.
#[track_caller]
pub fn must_be_blocked(
    e: &mut Engine<RegistryLookup>,
    attacker: ObjectId,
    free: ObjectId,
    blocker: ObjectId,
) {
    attack(e, &[attacker, free]);
    for refused in [vec![], vec![(blocker, free)]] {
        assert!(
            e.apply(
                P1,
                PlayerAction::DeclareBlockers {
                    blockers: refused.clone()
                }
            )
            .is_err(),
            "{refused:?} leaves the wanted attacker unblocked"
        );
    }
    block(e, &[(blocker, attacker)]);
}

/// Whether `card`, on player 0's battlefield at rules revision `revision` with
/// ten mana of every colour floating, offers no ability at all: how a card
/// that gained its activation in a later revision is played below it.
#[track_caller]
pub fn offers_no_ability_at(revision: u16, card: CardIndex) -> bool {
    let mut e = game_at(revision, SEED, &[card], &[gray_ogre()], &[], &[]);
    let body = obj(&e, P0, card);
    float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 10)));
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    legal.abilities.iter().all(|(source, _)| *source != body)
}

/// Passes until a yes/no question is asked and returns the player it asks.
#[track_caller]
pub fn until_asked(e: &mut Engine<RegistryLookup>) -> PlayerId {
    pass_until(e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending() else {
        unreachable!()
    };
    *player
}

/// The number of cards in `seat`'s hand.
pub fn cards_in_hand(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// Lets the stack empty, answering what is asked on the way: yes, the
/// highest number, the first way or player offered (a target player only where
/// one is owed), those of `pick` that a card or target question offers, and
/// every card that is put in order into the first pile (surveil and explore
/// keep it on the library).
#[track_caller]
pub fn resolve_with(e: &mut Engine<RegistryLookup>, pick: &[ObjectId]) {
    let picked = |options: &[ObjectId], max: usize| -> Vec<ObjectId> {
        pick.iter()
            .copied()
            .filter(|p| options.contains(p))
            .take(max)
            .collect()
    };
    for _ in 0..60 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(e) => return,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::YesNo { player, .. } => (player, PlayerAction::YesNo(true)),
            Pending::ChooseNumber { player, max, .. } => (player, PlayerAction::ChooseNumber(max)),
            Pending::ChooseCastMode {
                player, options, ..
            } => (
                player,
                PlayerAction::ChooseMode(usize::try_from(options[0].index).unwrap()),
            ),
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                min,
                max,
                ..
            } => {
                let objects = picked(&options, usize::try_from(max).unwrap());
                let short = usize::try_from(min).unwrap().saturating_sub(objects.len());
                let players = player_options.into_iter().take(short).collect();
                (player, PlayerAction::ChooseTargets { objects, players })
            }
            Pending::ChooseCards {
                player,
                options,
                max,
                ..
            } => (
                player,
                PlayerAction::ChooseObjects {
                    objects: picked(&options, usize::from(max)),
                },
            ),
            Pending::ChoosePlayer { player, options } => {
                (player, PlayerAction::ChoosePlayer(options[0]))
            }
            Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } => {
                let mut into = vec![Vec::new(); piles.len()];
                into[0] = cards;
                (player, PlayerAction::Arrange { piles: into })
            }
            Pending::ChooseCounterKind { player, choices } => {
                (player, PlayerAction::ChooseCounterKind(choices[0]))
            }
            Pending::ChooseColor { player, options } => {
                (player, PlayerAction::ChooseColor(options[0]))
            }
            other => panic!("resolve_with does not know {other:?}"),
        };
        e.apply(player, action).expect("the answer was offered");
    }
    panic!("still asking: {:?}", e.pending());
}

/// On until `pred` holds, saying yes to every yes/no question and taking the
/// first cards wherever cards are asked for. Returns how many cards were
/// discarded at a cleanup step on the way.
#[track_caller]
pub fn walk_paying(
    e: &mut Engine<RegistryLookup>,
    pred: impl Fn(&Engine<RegistryLookup>) -> bool,
) -> usize {
    let asks = |e: &Engine<RegistryLookup>| {
        matches!(
            e.pending(),
            Pending::YesNo { .. } | Pending::ChooseCards { .. } | Pending::DiscardChoice { .. }
        )
    };
    let mut discarded = 0;
    for _ in 0..60 {
        pass_until(e, |e| pred(e) || asks(e));
        if pred(e) {
            return discarded;
        }
        let (player, action) = match e.pending().clone() {
            Pending::YesNo { player, .. } => (player, PlayerAction::YesNo(true)),
            Pending::ChooseCards {
                player,
                options,
                min,
                ..
            } => {
                let objects = options.into_iter().take(usize::from(min.max(1))).collect();
                (player, PlayerAction::ChooseObjects { objects })
            }
            Pending::DiscardChoice { player, count } => {
                if e.state().turn.step == Step::Cleanup {
                    discarded += usize::from(count);
                }
                let hand = e.state().zones.list(ZoneLocation::Hand(player));
                let objects = hand.iter().copied().take(usize::from(count)).collect();
                (player, PlayerAction::ChooseObjects { objects })
            }
            _ => unreachable!(),
        };
        e.apply(player, action).expect("the answer was offered");
    }
    panic!("still asking: {:?}", e.pending());
}

/// Whether `seat` holds priority in their own first main phase with nothing
/// on the stack.
pub fn in_own_main(e: &Engine<RegistryLookup>, seat: PlayerId) -> bool {
    e.state().turn.active == seat
        && e.state().turn.phase == Phase::FirstMain
        && stack_is_empty(e)
        && matches!(e.pending(), Pending::Priority { player, .. } if *player == seat)
}

/// On to `seat`'s next own first main phase, past the other seat's turn.
#[track_caller]
pub fn next_main(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    pass_until(e, |e| e.state().turn.active != seat);
    pass_until(e, |e| {
        e.state().turn.active == seat
            && e.state().turn.phase == Phase::FirstMain
            && stack_is_empty(e)
    });
}

/// Sets how many counters of `kind` the object has, as a board is built.
#[track_caller]
pub fn set_counters(
    e: &mut Engine<RegistryLookup>,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) {
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state
        .object_mut(id)
        .expect("object exists")
        .counters
        .set(kind, n);
    e.refresh_offer();
}

/// Puts a card of `seat`'s hand into their graveyard, as a board is built.
#[track_caller]
pub fn into_graveyard(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let id = in_hand(e, seat, card).expect("the card is in hand");
    let state = e.dev_state_mut(seat).expect("the harness may set up");
    state
        .move_object(
            id,
            baylee_engine::zone::ZoneLocation::Graveyard(seat),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .expect("a hand card may be moved");
    e.refresh_offer();
    id
}

/// Whether the permanent is prepared.
pub fn is_prepared(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .expect("object exists")
        .riders
        .contains(&baylee_engine::object::Rider::Prepared)
}

/// Casts the copy a prepared permanent offers; its questions come next.
#[track_caller]
pub fn cast_prepared(e: &mut Engine<RegistryLookup>, seat: PlayerId, source: ObjectId) {
    e.apply(
        seat,
        PlayerAction::ActivateAbility {
            source,
            ability_index: baylee_engine::choice::PREPARED_CAST,
        },
    )
    .expect("the prepared spell is offered");
}

/// "Each player chooses … they control, then …": player 0 is asked first, then
/// player 1. Each is offered as many as `offered` says and keeps the first `kept`.
/// Whether everything player 0 gave up was still on the battlefield when player 1
/// was asked, as it has to be (CR 101.4).
#[track_caller]
pub fn each_keeps(e: &mut Engine<RegistryLookup>, offered: [usize; 2], kept: usize) -> bool {
    let (asked, mine) = card_choice(e);
    assert_eq!((asked, mine.len()), (P0, offered[0]));
    choose(e, &mine[..kept]);
    let (asked, theirs) = card_choice(e);
    assert_eq!((asked, theirs.len()), (P1, offered[1]));
    let waits = mine[kept..].iter().all(|&id| {
        e.state()
            .object(id)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    });
    choose(e, &theirs[..kept]);
    settle(e);
    waits
}

/// Passes to the next question about cards: who is asked and what is offered.
#[track_caller]
pub fn card_choice(e: &mut Engine<RegistryLookup>) -> (PlayerId, Vec<ObjectId>) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    (player, options)
}

/// Name a nonland card with one copy in hand and one in the graveyard.
#[track_caller]
pub fn name_a_card_in_two_zones(
    revision: u16,
    seed: u64,
    spell: CardIndex,
) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let named = baylee_core::generated::index::GRIZZLY_BEARS;
    let mut e = game_at(revision, seed, &[], &[], &[spell], &[named, named]);
    let grave = into_graveyard(&mut e, P1, named);
    let hand = in_hand(&e, P1, named).unwrap();
    float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_until_asked(&mut e, P0, spell);
    aim_player(&mut e, P1);
    go_on(&mut e);
    e.apply(
        P0,
        PlayerAction::ChooseCardName {
            card: named,
            face: 0,
        },
    )
    .unwrap();
    assert!(matches!(e.pending(), Pending::ChooseCards { player, max:0, .. } if *player==P0));
    choose(&mut e, &[]);
    go_on(&mut e);
    (e, grave, hand)
}

/// Answers the pending question about cards with these.
#[track_caller]
pub fn choose(e: &mut Engine<RegistryLookup>, objects: &[ObjectId]) {
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        panic!("a choice of cards was expected, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: objects.to_vec(),
        },
    )
    .expect("the cards came out of the offer");
}

/// Passes to the question for an order, gives this one and returns who was
/// asked.
#[track_caller]
pub fn arrange(e: &mut Engine<RegistryLookup>, order: &[ObjectId]) -> PlayerId {
    pass_until(e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { player, .. } = e.pending().clone() else {
        unreachable!()
    };
    e.apply(
        player,
        PlayerAction::Arrange {
            piles: vec![order.to_vec()],
        },
    )
    .expect("an order of the cards asked about");
    player
}

/// The top `n` cards of a library, the top one first.
pub fn top_of(e: &Engine<RegistryLookup>, seat: PlayerId, n: usize) -> Vec<ObjectId> {
    let library = e.state().zones.list(ZoneLocation::Library(seat));
    library.iter().rev().take(n).copied().collect()
}

/// Passes to the question how `cards` are separated into a face-down and a
/// face-up pile, puts `down` face down and stops at the choice of a pile.
/// Returns who separated and who chooses; the chooser is shown the face-up
/// pile and as many unknown cards as lie face down.
#[track_caller]
pub fn separate(
    e: &mut Engine<RegistryLookup>,
    cards: &[ObjectId],
    down: &[ObjectId],
) -> (PlayerId, PlayerId) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(options, cards, "the cards looked at");
    choose(e, down);
    let Pending::ChoosePile {
        player: chooser,
        piles,
        ..
    } = e.pending().clone()
    else {
        panic!("the choice of a pile, got {:?}", e.pending())
    };
    let up: Vec<ObjectId> = cards
        .iter()
        .filter(|c| !down.contains(c))
        .copied()
        .collect();
    assert_eq!((piles[0].len(), &piles[1]), (down.len(), &up));
    assert!(piles[0].iter().all(|id| e.state().object(*id).is_none()));
    (player, chooser)
}

/// Takes the face-down pile or the face-up one, and lets the stack resolve.
#[track_caller]
pub fn take_pile(e: &mut Engine<RegistryLookup>, face_down: bool) {
    let Pending::ChoosePile { player, .. } = e.pending().clone() else {
        panic!("the choice of a pile, got {:?}", e.pending())
    };
    e.apply(player, PlayerAction::ChooseMode(usize::from(!face_down)))
        .expect("one of the piles");
    settle(e);
}

/// Casts `card` off floating mana and stops at the first question its
/// resolution asks, or with it resolved.
#[track_caller]
pub fn cast_until_asked(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) {
    cast_with_floating(e, seat, card);
    go_on(e);
}

/// Passes to the next question or until the stack is empty.
#[track_caller]
pub fn go_on(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
    });
}

/// Answers "you may" for `seat` and goes on to the next question.
#[track_caller]
pub fn may(e: &mut Engine<RegistryLookup>, seat: PlayerId, answer: bool) {
    let Pending::YesNo { player, .. } = e.pending() else {
        panic!("a yes or no was expected, got {:?}", e.pending());
    };
    assert_eq!(*player, seat);
    e.apply(seat, PlayerAction::YesNo(answer)).unwrap();
    go_on(e);
}

/// The names of the tokens `seat` controls, in the order they came.
pub fn token_names(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<String> {
    e.state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|id| e.state().object(*id))
        .filter(|o| o.card.is_none() && o.controller == seat)
        .map(|o| e.state().names.get(o.characteristics().name).to_string())
        .collect()
}

/// Give the second graveyard target a visible replacement choice in Freeform.
/// Its owner already chose to leave it there at the last state-based check.
pub fn graveyard_commander(e: &mut Engine<RegistryLookup>, card: CardIndex) -> ObjectId {
    let object = into_graveyard(e, P0, card);
    let answered = e.state().object(object).unwrap().timestamp;
    e.dev_state_mut(P0).unwrap().commanders[0].push(baylee_engine::state::Commander {
        object,
        casts: 0,
        answered,
    });
    e.refresh_offer();
    object
}

/// CR 903.9b asks about the second target before either card returns.
#[track_caller]
pub fn return_pair(
    e: &mut Engine<RegistryLookup>,
    first: ObjectId,
    second: ObjectId,
    before: Zone,
) {
    use baylee_engine::choice::YesNoPrompt;
    aim(e, &[first], &[]);
    aim(e, &[second], &[]);
    pass_until(e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert!(matches!(
        e.pending(),
        Pending::YesNo {
            player: P0,
            prompt: YesNoPrompt::CommanderReplace { card, to_library: false },
            ..
        } if *card == second
    ));
    assert_eq!(zone_of(e, first), before);
    assert_eq!(zone_of(e, second), Zone::Graveyard);
    yes_no(e, false);
    settle(e);
    assert_eq!(zone_of(e, first), Zone::Hand);
    assert_eq!(zone_of(e, second), Zone::Hand);
}

/// Peregrin Took adds one Food to the whole creation event (CR 614.1a).
pub fn foods(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    token_names(e, seat)
        .iter()
        .filter(|name| *name == "Food")
        .count()
}

/// Below revision 9 these triggers could be declined on announcement.
/// No decision remains once the controller has chosen zero targets.
#[track_caller]
pub fn decline_optional_target(e: &mut Engine<RegistryLookup>) {
    assert!(
        matches!(e.pending(), Pending::ChooseTargets { min: 0, max: 1, .. }),
        "{:?}",
        e.pending()
    );
    aim(e, &[], &[]);
    go_on(e);
    assert!(stack_is_empty(e));
    assert!(matches!(e.pending(), Pending::Priority { .. }));
}

/// Casts `card` from wherever it is offered and answers the announcement: the
/// numbers in the order they are asked, these targets, the first way to cast
/// it and the first cards a cost may take. The spell is then on the stack.
#[track_caller]
pub fn cast_card(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: ObjectId,
    numbers: &[u32],
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    e.apply(seat, PlayerAction::CastSpell { card })
        .expect("the card is offered");
    finish_announcing(e, numbers, objects, players);
}

/// The answers of [`cast_card`], for a cast an effect has begun.
#[track_caller]
pub fn finish_announcing(
    e: &mut Engine<RegistryLookup>,
    numbers: &[u32],
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    let mut numbers = numbers.iter().copied();
    for _ in 0..12 {
        match e.pending().clone() {
            Pending::ChooseNumber { player, .. } => {
                let n = numbers.next().expect("a number was not expected");
                e.apply(player, PlayerAction::ChooseNumber(n)).unwrap();
            }
            Pending::ChooseTargets { .. } => aim(e, objects, players),
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let first = usize::try_from(options[0].index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(first)).unwrap();
            }
            Pending::ChooseCards { options, min, .. } => {
                choose(e, &options[..usize::from(min)]);
            }
            _ => return,
        }
    }
    panic!("still announcing: {:?}", e.pending());
}
