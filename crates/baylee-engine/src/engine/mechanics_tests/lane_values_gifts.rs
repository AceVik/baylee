//! Tapped tokens another player creates (`Effect::AsPlayer` around
//! `CreateTokenModified`, `CreateTokenSized` with a player), and what the
//! same instruction then says about them: "the tokens are goaded for the
//! rest of the game" (CR 701.15).

use super::*;
use baylee_cards_dsl::{
    Amount, CopyCleanup, Duration, Filter, Modifier, PlayerRel, TargetSpec, TokenDef, ZoneSel,
    activated,
};

const GIVER: u32 = 99_956;
const SWEEPER: u32 = 99_957;

static TRINKET: TokenDef = TokenDef {
    name: "Trinket",
    types: TypeSet::ARTIFACT,
    ..TokenDef::DEFAULT
};
static BIRD: TokenDef = TokenDef {
    name: "Bird",
    types: TypeSet::CREATURE,
    power: Some(2),
    toughness: Some(2),
    ..TokenDef::DEFAULT
};
static GIVERS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::AsPlayer {
            who: PlayerRel::Chosen,
            effects: &[Effect::CreateTokenModified {
                token: &TRINKET,
                amount: Amount::Fixed(2),
                tapped: true,
                haste: false,
            }],
        }],
        target = Some(TargetSpec::AnyOpponent)
    ),
    activated!(
        Cost::FREE,
        &[
            birds(),
            goaded(Duration::Indefinitely),
            Effect::gain_life(1)
        ]
    ),
    activated!(
        Cost::FREE,
        &[birds(), goaded(Duration::WhileSourceOnBattlefield)]
    ),
];
static SWEEPERS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::DestroyAll {
        filter: &Filter::And(&[Filter::ARTIFACT, Filter::Another]),
        no_regen: false,
    }]
)];

const fn birds() -> Effect {
    Effect::CreateTokenSized {
        token: &BIRD,
        amount: Amount::Fixed(1),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
        who: PlayerRel::EachPlayer,
        tapped: true,
        attacking: false,
        haste_until_eot: false,
        cleanup: CopyCleanup::None,
    }
}

const fn goaded(duration: Duration) -> Effect {
    match duration {
        Duration::Indefinitely => Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::AddTempModifier {
                target: TargetSpec::EventObject,
                modifier: Modifier::Goaded,
                duration: Duration::Indefinitely,
            }],
        },
        _ => Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::AddTempModifier {
                target: TargetSpec::EventObject,
                modifier: Modifier::Goaded,
                duration: Duration::WhileSourceOnBattlefield,
            }],
        },
    }
}

fn board(seed: u64) -> (Bench, ObjectId) {
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    let cards = vec![
        card(GIVER, artifact("Giver"), KeywordSet::EMPTY, GIVERS),
        card(SWEEPER, artifact("Sweeper"), KeywordSet::EMPTY, SWEEPERS),
    ];
    let mut engine = bench_now(
        seed,
        cards,
        [Seat::with(&[GIVER, SWEEPER]), Seat::default()],
    );
    to_main(&mut engine, me());
    let giver = the(&engine, ZoneLocation::Battlefield, GIVER);
    (engine, giver)
}

/// Every token: whose it is, whether it is tapped, whether it is goaded.
fn tokens(engine: &Bench) -> Vec<(PlayerId, bool, bool)> {
    let state = engine.state();
    state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| state.object(id))
        .filter(|object| object.card.is_none())
        .map(|object| {
            assert_eq!(object.owner, object.controller, "who creates it owns it");
            (
                object.controller,
                object.status.contains(crate::object::Status::TAPPED),
                crate::eval::matches(&Filter::Goaded, state, object, me(), object.id),
            )
        })
        .collect()
}

#[test]
fn the_opponent_creates_them_tapped() {
    let (mut engine, giver) = board(950);
    activate(&mut engine, me(), giver, 0);
    if let Pending::ChoosePlayer { .. } = engine.pending() {
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("the opponent");
    }
    settle(&mut engine, me());
    assert_eq!(
        tokens(&engine),
        [(them(), true, false), (them(), true, false)]
    );
}

/// What the instruction made for every player is what it goads, and for good.
#[test]
fn everybodys_new_tokens_are_goaded_for_good() {
    let (mut engine, giver) = board(951);
    activate(&mut engine, me(), giver, 1);
    settle(&mut engine, me());
    let all = tokens(&engine);
    assert_eq!(all, [(me(), true, true), (them(), true, true)]);
    assert_eq!(life(&engine, me()), 21, "only once, whoever got a token");
    // Goading ends at the goading player's next turn (CR 701.15a); this one
    // does not, nor with the permanent that did it.
    let sweeper = the(&engine, ZoneLocation::Battlefield, SWEEPER);
    activate(&mut engine, me(), sweeper, 0);
    settle(&mut engine, me());
    assert!(tokens(&engine).iter().all(|&(_, _, goaded)| goaded));
}

#[test]
fn goaded_for_as_long_as_the_permanent_remains() {
    let (mut engine, giver) = board(952);
    activate(&mut engine, me(), giver, 2);
    settle(&mut engine, me());
    assert!(tokens(&engine).iter().all(|&(_, _, goaded)| goaded));
    let sweeper = the(&engine, ZoneLocation::Battlefield, SWEEPER);
    activate(&mut engine, me(), sweeper, 0);
    settle(&mut engine, me());
    let after = tokens(&engine);
    assert_eq!(after.len(), 2);
    assert!(after.iter().all(|&(_, _, goaded)| !goaded));
}
