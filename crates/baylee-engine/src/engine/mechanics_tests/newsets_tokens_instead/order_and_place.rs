//! The offer among other replacements of the same tokens (CR 616.1e), for
//! tokens no instruction creates, and for tokens that would enter attached.
use super::*;
use crate::turn::Step;
use baylee_cards_dsl::{
    AttachHost, DamagedByScope, Duration, GraveyardExileRider, Modifier, NextDrawReplacement,
    ZoneRef, ZoneSel,
};
use baylee_core::generated::subtypes::enchantment;
use baylee_core::ids::Defender;

/// "Those tokens plus that many Rat tokens are created instead."
pub(super) const PIPER: u32 = 8180;
/// "If a creature an opponent controls would die, exile it and create a Husk."
pub(super) const HUNTER: u32 = 8181;
/// "The next time you would draw a card this turn, create a Husk instead."
pub(super) const WORDS: u32 = 8182;
/// Destroys target creature, then gains 1 life.
pub(super) const KILL: u32 = 8183;
/// Creates a Curse attached to target opponent, then gains 1 life for each
/// permanent attached to one.
pub(super) const CURSE: u32 = 8184;
/// Destroys all creatures.
pub(super) const SWEEP: u32 = 8185;
/// "Destroy target creature. Create a Spirit."
pub(super) const AVENGE: u32 = 8186;

static RAT: TokenDef = TokenDef {
    name: "Rat",
    ..SPIRIT
};
static HUSK: TokenDef = TokenDef {
    name: "Husk",
    ..SPIRIT
};
static HEX: TokenDef = TokenDef {
    name: "Hex",
    types: TypeSet::ENCHANTMENT,
    subtypes: &[enchantment::AURA, enchantment::CURSE],
    power: None,
    toughness: None,
    // "Enchant player."
    abilities: &[spell!(
        &[Effect::AttachSelf {
            target: TargetSpec::AnyPlayer
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )],
    ..SPIRIT
};

pub(super) static PIPES: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::AdditionalTokenCreation {
        controller_filter: &Filter::ControlledByYou,
        token_filter: &Filter::Any,
        bonus_token: &RAT,
        match_count: true,
        condition: None,
    },
)];
pub(super) static HUNTS: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ExileInsteadOfGraveyardWithRider {
        filter: &Filter::CREATURE,
        origin: Some(ZoneRef::Battlefield),
        owner: None,
        controller_lki: Some(PlayerRel::Opponent),
        damaged_by: DamagedByScope::Any,
        link_to_source: false,
        rider: GraveyardExileRider::CreateToken {
            token: &HUSK,
            count: 1,
        },
    },
)];
pub(super) static SPEAKS: &[AbilityDef] = &[activated!(
    cost!(""),
    &[Effect::AddGlobalTempModifier {
        filter: &Filter::Any,
        modifier: Modifier::NextDrawReplace(NextDrawReplacement::CreateToken(&HUSK)),
        duration: Duration::UntilEndOfTurn,
    }]
)];
pub(super) static KILLS: &[AbilityDef] = &[spell!(
    &[
        Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
        Effect::gain_life(1),
    ],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
pub(super) static CURSES: &[AbilityDef] = &[spell!(
    &[
        Effect::CreateTokenAttached {
            token: &HEX,
            amount: Amount::Fixed(1),
            host: AttachHost::Spec(TargetSpec::Player(PlayerRel::Chosen)),
        },
        Effect::GainLife {
            amount: Amount::CountOf {
                filter: &Filter::AttachedToPlayer(PlayerRel::EachOpponent),
                zone: ZoneSel::Battlefield,
            },
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
)];

pub(super) static SWEEPS: &[AbilityDef] = &[spell!(&[Effect::destroy_all(&Filter::CREATURE)])];
pub(super) static AVENGES: &[AbilityDef] = &[spell!(
    &[
        Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
        Effect::CreateTokenN {
            token: &SPIRIT,
            amount: Amount::Fixed(1),
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];

fn count(e: &Bench, name: &str) -> usize {
    tokens(e).iter().filter(|token| *token == name).count()
}

/// Before the other replacement or after it is their creator's to say,
/// whichever of the two permanents came first.
#[test]
fn the_offer_stands_before_the_other_replacements_and_after_them() {
    for (seed, mine) in [(8180, [MARKS, PIPER]), (8181, [PIPER, MARKS])] {
        for (answers, markers, rats, spirits) in [
            (&[true][..], 2, 2, 0),
            (&[false, true][..], 4, 0, 0),
            (&[false, false][..], 0, 2, 2),
        ] {
            let mut e = board(seed, &mine, &[], &[RISE]);
            cast(&mut e, RISE, None);
            let outcomes = [
                (&[("Marker", 2), ("Rat", 2)][..], TokenOfferOrder::Before),
                (&[("Marker", 4)][..], TokenOfferOrder::After),
            ];
            for (&answer, (accepted, order)) in answers.iter().zip(outcomes) {
                asks_about(&e, MARKS);
                let declined = named(&[("Spirit", 2), ("Rat", 2)]);
                assert_eq!(told(&e), (declined, named(accepted), order));
                assert_eq!(tokens(&e), Vec::<String>::new());
                say(&mut e, answer);
            }
            assert!(!asked(&e), "{mine:?} {answers:?}: {:?}", e.pending());
            let made = (count(&e, "Marker"), count(&e, "Rat"), count(&e, "Spirit"));
            assert_eq!(made, (markers, rats, spirits), "{mine:?} {answers:?}");
            assert_eq!(life(&e, me()), 21);
        }
    }
}

/// Where the order makes no difference a no is the last word.
#[test]
fn doubling_before_or_after_is_one_question() {
    let mut e = board(8182, &[DOUBLER, MARKS], &[], &[RISE]);
    cast(&mut e, RISE, None);
    asks_about(&e, MARKS);
    let (declined, accepted) = (named(&[("Spirit", 4)]), named(&[("Marker", 4)]));
    assert_eq!(told(&e), (declined, accepted, TokenOfferOrder::Only));
    say(&mut e, false);
    assert!(!asked(&e), "{:?}", e.pending());
    assert_eq!(tokens(&e), ["Spirit"; 4]);
}

/// The death of a creature is over when the offer comes: it is exiled, and
/// the next instruction waits.
#[test]
fn a_token_for_a_destroyed_creature_is_offered_before_the_next_instruction() {
    for (answer, name) in [(true, "Marker"), (false, "Husk")] {
        let mut e = board(8183, &[MARKS, HUNTER], &[GIANT], &[KILL]);
        let giant = the(&e, ZoneLocation::Battlefield, GIANT);
        cast(&mut e, KILL, Some(giant));
        asks_about(&e, MARKS);
        assert_eq!(objects(&e, ZoneLocation::Exile(them()), GIANT).len(), 1);
        assert_eq!(tokens(&e), Vec::<String>::new());
        assert_eq!(life(&e, me()), 20);
        say(&mut e, answer);
        assert_eq!(tokens(&e), [name]);
        assert_eq!(life(&e, me()), 21, "once");
        assert!(!asked(&e), "{:?}", e.pending());
    }
}

/// A creature that dies in combat, where nothing resolves.
#[test]
fn a_token_for_a_creature_that_died_in_combat_is_offered() {
    for (answer, name) in [(true, "Marker"), (false, "Husk")] {
        let mut e = board(8184, &[MARKS, HUNTER, MIRROR, GIANT], &[ENDURER], &[]);
        let giant = the(&e, ZoneLocation::Battlefield, GIANT);
        let endurer = the(&e, ZoneLocation::Battlefield, ENDURER);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        e.apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(them()))],
            },
        )
        .expect("an attack");
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        e.apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(endurer, giant)],
            },
        )
        .expect("a block");
        walk_until(&mut e, asked);
        // Both permanents offer; the copies are declined whenever they come.
        let context = e.decision_context();
        assert_eq!(context.ability_index, Some(0));
        assert!(context.printed.is_some(), "whose offer it is");
        assert_eq!(told(&e).0, named(&[("Husk", 1)]), "what would be created");
        assert_eq!(objects(&e, ZoneLocation::Exile(them()), ENDURER).len(), 1);
        while asked(&e) {
            assert_eq!(tokens(&e), Vec::<String>::new());
            if matches!(e.pending(), Pending::YesNo { .. }) {
                asks_about(&e, MARKS);
                assert_eq!(told(&e).1, named(&[("Marker", 1)]));
                say(&mut e, answer);
            } else {
                assert_eq!(told(&e).1, named(&[("chosen", 1)]));
                choose(&mut e, vec![]);
            }
        }
        assert_eq!(tokens(&e), [name]);
    }
}

/// A draw step draws no card and creates a token.
#[test]
fn a_token_for_the_draw_of_a_turn_is_offered() {
    for (answer, name) in [(true, "Marker"), (false, "Husk")] {
        let mut e = board(8185, &[MARKS, WORDS], &[], &[]);
        walk_until(&mut e, |e| holds_priority_in(e, them(), Step::Main));
        walk_until(&mut e, |e| holds_priority_in(e, me(), Step::Upkeep));
        let words = the(&e, ZoneLocation::Battlefield, WORDS);
        let held = hand(&e);
        activate(&mut e, me(), words, 0);
        walk(&mut e);
        walk_until(&mut e, asked);
        asks_about(&e, MARKS);
        assert_eq!(e.state().turn.step, Step::Draw);
        say(&mut e, answer);
        assert_eq!(tokens(&e), [name]);
        assert_eq!(hand(&e), held);
        assert!(!asked(&e), "{:?}", e.pending());
    }
}

/// Whoever is asked may leave instead, and so may somebody else.
#[test]
fn a_leaver_owes_no_answer() {
    for leaver in [me(), PlayerId::new(2)] {
        let seats = [
            Seat::with(&[MARKS, WORDS]),
            Seat::default(),
            Seat::default(),
        ];
        let mut e = bench_now(8186, pool(), seats);
        to_main(&mut e, them());
        walk_until(&mut e, |e| holds_priority_in(e, me(), Step::Upkeep));
        let words = the(&e, ZoneLocation::Battlefield, WORDS);
        activate(&mut e, me(), words, 0);
        walk(&mut e);
        walk_until(&mut e, asked);
        e.apply(leaver, PlayerAction::Concede).expect("may leave");
        if leaver == me() {
            assert!(!asked(&e), "{:?}", e.pending());
            assert_ne!(e.pending().asked(), Some(me()));
            assert_eq!(tokens(&e), Vec::<String>::new());
        } else {
            asks_about(&e, MARKS);
            say(&mut e, true);
            assert_eq!(tokens(&e), ["Marker"]);
        }
    }
}

/// Two creatures that die at once leave two tokens, each with its own offer.
#[test]
fn each_of_two_owed_tokens_is_offered() {
    for answers in [[true, false], [false, true]] {
        let mut e = board(8188, &[MARKS, HUNTER], &[GIANT, ENDURER], &[SWEEP]);
        cast(&mut e, SWEEP, None);
        for answer in answers {
            asks_about(&e, MARKS);
            say(&mut e, answer);
        }
        assert!(!asked(&e), "{:?}", e.pending());
        let expected = answers.map(|taken| if taken { "Marker" } else { "Husk" });
        assert_eq!(tokens(&e), expected);
        assert!(e.state().token_offer.is_none() && !e.state().owes_tokens());
    }
}

/// An owed token meets the other replacements as any other does.
#[test]
fn an_owed_token_is_offered_before_and_after_the_other_replacements() {
    for (answers, made) in [
        (&[true][..], &["Marker", "Rat"][..]),
        (&[false, true][..], &["Marker", "Marker"][..]),
        (&[false, false][..], &["Husk", "Rat"][..]),
    ] {
        let mut e = board(8189, &[MARKS, HUNTER, PIPER], &[GIANT], &[KILL]);
        let giant = the(&e, ZoneLocation::Battlefield, GIANT);
        cast(&mut e, KILL, Some(giant));
        for &answer in answers {
            asks_about(&e, MARKS);
            say(&mut e, answer);
        }
        assert!(!asked(&e), "{answers:?}: {:?}", e.pending());
        assert_eq!(tokens(&e), made, "{answers:?}");
        assert_eq!(life(&e, me()), 21, "once");
    }
}

/// Who leaves instead of answering has not answered for the next player: the
/// token that was owed to them is gone, and the spell goes on to its own.
#[test]
fn a_leavers_silence_is_no_answer_to_another_offer() {
    let third = PlayerId::new(2);
    for (answer, name) in [(true, "Marker"), (false, "Spirit")] {
        let seats = [
            Seat::with(&[MARKS]).holding(&[AVENGE]),
            Seat::with(&[MARKS, HUNTER]),
            Seat::with(&[GIANT]),
        ];
        let mut e = bench_now(8190, pool(), seats);
        to_main(&mut e, me());
        let giant = the(&e, ZoneLocation::Battlefield, GIANT);
        cast(&mut e, AVENGE, Some(giant));
        assert_eq!(objects(&e, ZoneLocation::Exile(third), GIANT).len(), 1);
        assert!(
            matches!(e.pending(), Pending::YesNo { player, .. } if *player == them()),
            "{:?}",
            e.pending()
        );
        e.apply(them(), PlayerAction::Concede).expect("may leave");
        asks_about(&e, MARKS);
        let (declined, accepted) = (named(&[("Spirit", 1)]), named(&[("Marker", 1)]));
        assert_eq!(told(&e), (declined, accepted, TokenOfferOrder::Only));
        assert_eq!(tokens(&e), Vec::<String>::new());
        say(&mut e, answer);
        assert_eq!(tokens(&e), [name]);
        assert!(e.state().token_offer.is_none() && !e.state().owes_tokens());
    }
}

/// What is no Aura is created attached to nobody, also for as long as the
/// spell goes on.
#[test]
fn another_token_does_not_enter_attached() {
    for (answer, name, attached) in [(true, "Marker", 0), (false, "Hex", 1)] {
        let mut e = board(8187, &[MARKS], &[], &[CURSE]);
        let card = objects(&e, ZoneLocation::Hand(me()), CURSE)[0];
        e.apply(me(), PlayerAction::CastSpell { card })
            .expect("a free instant");
        e.apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("an opponent");
        walk(&mut e);
        asks_about(&e, MARKS);
        say(&mut e, answer);
        assert_eq!(tokens(&e), [name]);
        assert_eq!(life(&e, me()), 20 + attached);
    }
}
