//! "For each Aura attached to you, attach it to an opponent of your choice":
//! only an opponent the Aura can enchant is there to choose (CR 303.4c,
//! 701.3a).

use super::*;
use baylee_cards_dsl::{Filter, PlayerFilter, PlayerRel, TargetReq, TargetSpec, activated, spell};
use baylee_core::generated::subtypes::enchantment::AURA;

const GIVER: u32 = 99_980;
const GRUDGE: u32 = 99_981;

static ON_ME: Filter = Filter::AttachedToPlayer(PlayerRel::You);
static GIVES: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::ForEachMatching {
        filter: &ON_ME,
        effects: &[Effect::ChoosePlayerEx {
            chooser: PlayerRel::You,
            filter: PlayerFilter::EnchantableByEventObject(PlayerRel::EachOpponent),
            random: false,
            remember: false,
            if_none: &[],
            then: &[Effect::AttachObject {
                object: TargetSpec::EventObject,
                to: TargetSpec::Player(PlayerRel::Chosen),
                optional: false,
            }],
        }],
    }]
)];
/// "Enchant opponent".
static GRUDGES: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::AnyOpponent,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
)];

/// An opponent's Aura on me, and what became of it: whom I was asked about,
/// and who has it now.
fn given_away(others: usize) -> (Vec<PlayerId>, Option<PlayerId>) {
    let seat = PlayerId::new;
    let none = KeywordSet::EMPTY;
    let grudge = FaceDef {
        subtypes: &[AURA],
        ..face("Grudge", "{0}", TypeSet::ENCHANTMENT)
    };
    let cards = vec![
        card(GIVER, face("Giver", "{1}", TypeSet::ARTIFACT), none, GIVES),
        card(GRUDGE, grudge, none, GRUDGES),
    ];
    let (mine, theirs) = (Seat::with(&[GIVER]), Seat::default().holding(&[GRUDGE]));
    let mut engine = match others {
        1 => bench_now(980, cards, [mine, theirs]),
        2 => bench_now(980, cards, [mine, theirs, Seat::default()]),
        _ => bench_now(980, cards, [mine, theirs, Seat::default(), Seat::default()]),
    };
    to_main(&mut engine, seat(1));
    let aura = the(&engine, ZoneLocation::Hand(seat(1)), GRUDGE);
    engine
        .apply(seat(1), PlayerAction::CastSpell { card: aura })
        .expect("an Aura for nothing");
    if !matches!(engine.pending(), Pending::Priority { .. }) {
        engine
            .apply(seat(1), PlayerAction::ChoosePlayer(me()))
            .expect("I am an opponent");
    }
    settle(&mut engine, seat(1));
    let host = |e: &Bench| e.state().object(aura).expect("it stays").attached_player();
    assert_eq!(host(&engine), Some(me()));

    to_main(&mut engine, me());
    let giver = the(&engine, ZoneLocation::Battlefield, GIVER);
    activate(&mut engine, me(), giver, 0);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. }) || e.state().zones.stack_is_empty()
    });
    let mut asked = Vec::new();
    if let Pending::ChoosePlayer { options, .. } = engine.pending().clone() {
        engine
            .apply(me(), PlayerAction::ChoosePlayer(options[1]))
            .expect("one of those offered");
        asked = options;
    }
    settle(&mut engine, me());
    (asked, host(&engine))
}

#[test]
fn only_an_opponent_it_can_enchant_is_offered() {
    let seat = PlayerId::new;
    assert_eq!(
        given_away(1),
        (vec![], Some(me())),
        "its controller is not their own opponent, so it stays"
    );
    assert_eq!(given_away(2), (vec![], Some(seat(2))), "one is no choice");
    assert_eq!(given_away(3), (vec![seat(2), seat(3)], Some(seat(3))));
}
