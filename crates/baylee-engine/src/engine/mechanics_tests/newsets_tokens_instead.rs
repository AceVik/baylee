//! "If you would create one or more tokens, you may create that many Clue
//! tokens instead" (`ReplacementRule::MayCreateTokensInstead`, CR 614.1a,
//! 614.5, 616.1, 707.2).
use super::*;
use crate::engine::{OfferedToken, TokenOfferOrder};
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, CopyCleanup, CopyMod, Filter, PlayerRel, ReplacementRule,
    SPIRIT_X_X_WHITE, TargetReq, TargetSpec, TokenDef, TokensInstead,
};
use baylee_cards_dsl::{activated, cost, spell};
use baylee_core::generated::subtypes::artifact;

mod order_and_place;

/// "… you may create that many Marker tokens instead."
const MARKS: u32 = 8170;
/// "The first time each turn … copies of a creature other than this one."
const MIRROR: u32 = 8171;
/// "The first time each turn … copies of equipped creature."
const CROWN: u32 = 8172;
const DOUBLER: u32 = 8173;
/// Draws a card, then creates two Spirits, then gains 1 life.
const RISE: u32 = 8174;
/// Creates a copy of target creature, except it is an artifact with haste.
const FORGE: u32 = 8175;
const GIANT: u32 = 8176;
/// "Endure 3."
const ENDURER: u32 = 8177;

const GAINS: AbilityDef = activated!(cost!(""), &[Effect::gain_life(1)]);
static DRAWS: AbilityDef = activated!(cost!(""), &[Effect::draw(1)]);

static MARKER: TokenDef = TokenDef {
    name: "Marker",
    types: TypeSet::ARTIFACT,
    colors: baylee_core::color::ColorSet::EMPTY,
    subtypes: &[],
    power: None,
    toughness: None,
    abilities: &[GAINS],
    ..SPIRIT_X_X_WHITE
};

static SPIRIT: TokenDef = TokenDef {
    power: Some(1),
    toughness: Some(1),
    ..SPIRIT_X_X_WHITE
};

/// "The first time you would create one or more tokens each turn."
const FIRST_TIME: Option<Condition> = Some(Condition::AmountCompare {
    left: &Amount::TokensCreatedThisTurn {
        filter: &Filter::Any,
        creator: PlayerRel::You,
    },
    op: AmountCmp::Equal,
    right: &Amount::Fixed(0),
});

const fn may_create(instead: TokensInstead, condition: Option<Condition>) -> AbilityDef {
    AbilityDef::Replacement(ReplacementRule::MayCreateTokensInstead {
        controller_filter: &Filter::ControlledByYou,
        instead,
        condition,
    })
}

static MARKING: &[AbilityDef] = &[may_create(TokensInstead::Token(&MARKER), None)];
static MIRRORING: &[AbilityDef] = &[may_create(
    TokensInstead::CopiesOfChosen(&Filter::And(&[
        Filter::CREATURE,
        Filter::Not(&Filter::This),
    ])),
    FIRST_TIME,
)];
static CROWNING: &[AbilityDef] = &[may_create(TokensInstead::CopiesOfAttached, FIRST_TIME)];
static DOUBLING: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::DoubleTokenCreation {
        controller_filter: &Filter::ControlledByYou,
    },
)];
static RISES: &[AbilityDef] = &[spell!(&[
    Effect::draw(1),
    Effect::CreateTokenN {
        token: &SPIRIT,
        amount: Amount::Fixed(2),
    },
    Effect::gain_life(1),
])];
static FORGES: &[AbilityDef] = &[spell!(
    &[Effect::CreateTokenCopy {
        target: TargetSpec::Object(&Filter::CREATURE),
        controller: PlayerRel::You,
        amount: Amount::Fixed(1),
        mods: &[
            CopyMod::AddType(TypeSet::ARTIFACT),
            CopyMod::AddKeyword(KeywordSet::HASTE),
            CopyMod::GrantAbility(&DRAWS),
        ],
        tapped: false,
        attacking: false,
        haste_until_eot: false,
        cleanup: CopyCleanup::None,
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static ENDURES: &[AbilityDef] = &[activated!(
    cost!(""),
    &[Effect::Endure(Amount::Fixed(3)), Effect::gain_life(1)]
)];

fn board(seed: u64, mine: &[u32], theirs: &[u32], hand: &[u32]) -> Bench {
    let mut e = bench_now(
        seed,
        pool(),
        [Seat::with(mine).holding(hand), Seat::with(theirs)],
    );
    to_main(&mut e, me());
    e
}

fn pool() -> Vec<&'static CardDef> {
    let permanent = |index, name, abilities| {
        card(
            index,
            face(name, "{2}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    // Anything but an Equipment would fall off its host (CR 704.5p).
    let crown = FaceDef {
        subtypes: &[artifact::EQUIPMENT],
        ..face("Crown", "{2}", TypeSet::ARTIFACT)
    };
    let sorcery = |index, abilities| {
        card(
            index,
            face("Test Instant", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let creature = |index, name, power, toughness, abilities| {
        card(
            index,
            creature_face(name, "{1}", power, toughness),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        permanent(MARKS, "Marks", MARKING),
        creature(MIRROR, "Mirror", 4, 4, MIRRORING),
        card(CROWN, crown, KeywordSet::EMPTY, CROWNING),
        permanent(DOUBLER, "Doubler", DOUBLING),
        sorcery(RISE, RISES),
        sorcery(FORGE, FORGES),
        creature(GIANT, "Giant", 3, 5, &[]),
        creature(ENDURER, "Endurer", 1, 1, ENDURES),
        permanent(order_and_place::PIPER, "Piper", order_and_place::PIPES),
        permanent(order_and_place::HUNTER, "Hunter", order_and_place::HUNTS),
        permanent(order_and_place::WORDS, "Words", order_and_place::SPEAKS),
        sorcery(order_and_place::KILL, order_and_place::KILLS),
        sorcery(order_and_place::CURSE, order_and_place::CURSES),
        sorcery(order_and_place::SWEEP, order_and_place::SWEEPS),
        sorcery(order_and_place::AVENGE, order_and_place::AVENGES),
    ]
}

/// Casts a free instant and walks to the first question it asks, or through it.
fn cast(e: &mut Bench, index: u32, target: Option<ObjectId>) {
    let card = objects(e, ZoneLocation::Hand(me()), index)[0];
    e.apply(me(), PlayerAction::CastSpell { card })
        .expect("a free instant");
    if let Some(target) = target {
        e.apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a legal target");
    }
    walk(e);
}

fn asked(e: &Bench) -> bool {
    matches!(
        e.pending(),
        Pending::YesNo { .. } | Pending::ChooseTargets { .. }
    )
}

fn walk(e: &mut Bench) {
    walk_until(e, |e| asked(e) || e.state().zones.stack_is_empty());
}

fn say(e: &mut Bench, answer: bool) {
    e.apply(me(), PlayerAction::YesNo(answer))
        .expect("a yes or no");
    walk(e);
}

fn choose(e: &mut Bench, objects: Vec<ObjectId>) {
    e.apply(me(), PlayerAction::ChooseObjects { objects })
        .expect("one of the options");
    walk(e);
}

fn asks_about(e: &Bench, index: u32) {
    assert!(
        matches!(e.pending(), Pending::YesNo { player, source: Some(s), .. }
            if *player == me() && s.card.get() == index),
        "{:?}",
        e.pending()
    );
}

/// What the question says a no and a yes come to, and where the offer stands.
type Told = (Vec<(String, u32)>, Vec<(String, u32)>, TokenOfferOrder);

fn told(e: &Bench) -> Told {
    let context = e.decision_context();
    let offer = context.tokens_instead.expect("an offer of other tokens");
    let list = |tokens: &[(OfferedToken, u32)]| {
        tokens
            .iter()
            .map(|(kind, count)| {
                let name = match kind {
                    OfferedToken::Def(token) => token.name.to_owned(),
                    OfferedToken::Card(card, face) => format!("{}/{face}", card.get()),
                    OfferedToken::Chosen => "chosen".to_owned(),
                    OfferedToken::Unnamed => "unnamed".to_owned(),
                };
                (name, *count)
            })
            .collect()
    };
    (list(&offer.declined), list(&offer.accepted), offer.order)
}

fn named(tokens: &[(&str, u32)]) -> Vec<(String, u32)> {
    let named = tokens.iter().map(|(name, count)| ((*name).into(), *count));
    named.collect()
}

/// The names of the tokens on the battlefield, in the order they came.
fn tokens(e: &Bench) -> Vec<String> {
    e.state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|id| e.state().object(*id))
        .filter(|o| o.card.is_none())
        .map(|o| e.state().names.get(o.characteristics().name).to_owned())
        .collect()
}

fn hand(e: &Bench) -> usize {
    e.state().zones.list(ZoneLocation::Hand(me())).len()
}

#[test]
fn a_yes_creates_as_many_of_the_other_token() {
    let mut e = board(8170, &[MARKS], &[], &[RISE, RISE]);
    cast(&mut e, RISE, None);
    asks_about(&e, MARKS);
    assert_eq!(tokens(&e), Vec::<String>::new(), "asked before they exist");
    assert_eq!((hand(&e), life(&e, me())), (2, 20), "drawn, nothing after");
    say(&mut e, true);
    assert_eq!(tokens(&e), ["Marker"; 2]);
    assert_eq!((hand(&e), life(&e, me())), (2, 21), "drawn once");

    cast(&mut e, RISE, None);
    asks_about(&e, MARKS);
    say(&mut e, false);
    assert_eq!(tokens(&e), ["Marker", "Marker", "Spirit", "Spirit"]);
    assert_eq!(life(&e, me()), 22);
}

/// Doubling and the offer are two replacements of one event, and the offer is
/// made once whichever comes first (CR 614.5, 616.1).
#[test]
fn doubled_tokens_are_replaced_one_for_one_and_the_offer_comes_once() {
    let mut e = board(8171, &[MARKS, DOUBLER], &[], &[RISE]);
    cast(&mut e, RISE, None);
    asks_about(&e, MARKS);
    say(&mut e, true);
    assert_eq!(tokens(&e), ["Marker"; 4]);
    assert!(e.state().zones.stack_is_empty(), "nothing else is asked");
}

/// Each of two such permanents makes its own offer.
#[test]
fn two_offers_are_answered_one_after_the_other() {
    let mut e = board(8172, &[MARKS, MIRROR], &[GIANT], &[RISE]);
    let giant = the(&e, ZoneLocation::Battlefield, GIANT);
    cast(&mut e, RISE, None);
    let mut asked_for = Vec::new();
    while asked(&e) {
        match e.pending().clone() {
            Pending::YesNo { .. } => {
                asked_for.push(MARKS);
                say(&mut e, false);
            }
            Pending::ChooseTargets { .. } => {
                asked_for.push(MIRROR);
                choose(&mut e, vec![giant]);
            }
            other => panic!("{other:?}"),
        }
    }
    asked_for.sort_unstable();
    assert_eq!(asked_for, [MARKS, MIRROR]);
    assert_eq!(tokens(&e), ["Giant"; 2]);
}

#[test]
fn only_the_first_time_each_turn_and_never_itself() {
    let mut e = board(8173, &[MIRROR], &[GIANT], &[RISE, RISE, RISE]);
    let giant = the(&e, ZoneLocation::Battlefield, GIANT);
    cast(&mut e, RISE, None);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("{:?}", e.pending())
    };
    assert_eq!((options, min, max), (vec![giant], 0, 1));
    let mirror = the(&e, ZoneLocation::Battlefield, MIRROR);
    let context = e.decision_context();
    assert_eq!(
        (context.source, context.ability_index),
        (Some(mirror), Some(0))
    );
    assert!(context.copying.is_some());
    choose(&mut e, vec![]);
    assert_eq!(tokens(&e), ["Spirit"; 2], "none chosen");
    cast(&mut e, RISE, None);
    assert_eq!(tokens(&e), ["Spirit"; 4], "the second time asks nothing");

    // A new turn is a new first time.
    walk_until(&mut e, |e| e.state().turn.active == them());
    walk_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    cast(&mut e, RISE, None);
    choose(&mut e, vec![giant]);
    assert_eq!(tokens(&e)[4..], ["Giant", "Giant"]);
    let copy = *e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .last()
        .expect("a token");
    let copy = e.state().object(copy).expect("a token");
    assert_eq!(
        (
            copy.characteristics().power,
            copy.characteristics().toughness
        ),
        (Some(3), Some(5))
    );
    assert_eq!(copy.controller, me());
}

/// Copies of a card are tokens created this turn (CR 111.1), so they use the
/// first time up. Below revision 10 they were not counted.
#[test]
fn copies_of_a_card_use_the_first_time_up() {
    for (revision, asks_again) in [(9, true), (baylee_core::preset::RULES_REVISION, false)] {
        let mut e = super::bench_at(
            revision,
            8178,
            pool(),
            [
                Seat::with(&[MIRROR]).holding(&[RISE, RISE]),
                Seat::with(&[GIANT]),
            ],
        );
        to_main(&mut e, me());
        let giant = the(&e, ZoneLocation::Battlefield, GIANT);
        cast(&mut e, RISE, None);
        choose(&mut e, vec![giant]);
        assert_eq!(tokens(&e), ["Giant", "Giant"]);
        cast(&mut e, RISE, None);
        assert_eq!(asked(&e), asks_again, "revision {revision}");
    }
}

#[test]
fn copies_of_the_host_need_a_host() {
    let mut e = board(8174, &[CROWN, GIANT], &[], &[RISE, RISE]);
    cast(&mut e, RISE, None);
    assert_eq!(tokens(&e), ["Spirit"; 2], "attached to nothing");

    let mut e = board(8175, &[CROWN, GIANT], &[], &[RISE, RISE]);
    let crown = the(&e, ZoneLocation::Battlefield, CROWN);
    let giant = the(&e, ZoneLocation::Battlefield, GIANT);
    e.state.object_mut(crown).expect("it").attached_to = Some(giant);
    cast(&mut e, RISE, None);
    asks_about(&e, CROWN);
    say(&mut e, true);
    assert_eq!(tokens(&e), ["Giant"; 2]);
}

/// What is created instead is no copy, and has none of its exceptions.
#[test]
fn a_replaced_copy_has_none_of_the_exceptions() {
    let mut e = board(8176, &[MARKS, GIANT], &[], &[FORGE, FORGE]);
    let giant = the(&e, ZoneLocation::Battlefield, GIANT);
    for (answer, name, haste, ability) in [
        (true, "Marker", false, GAINS),
        (false, "Giant", true, DRAWS),
    ] {
        cast(&mut e, FORGE, Some(giant));
        asks_about(&e, MARKS);
        say(&mut e, answer);
        assert_eq!(tokens(&e).last().map(String::as_str), Some(name));
        let made = *e
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .last()
            .expect("a token");
        let abilities = e.state().printed_ability_list(made).expect("its rules");
        let rules: Vec<AbilityDef> = abilities.abilities.iter().copied().collect();
        assert_eq!(rules, [ability]);
        let made = e.state().object(made).expect("a token");
        assert!(made.characteristics().types.contains(TypeSet::ARTIFACT));
        assert_eq!(
            made.characteristics().keywords.contains(KeywordSet::HASTE),
            haste
        );
    }
}

/// An instruction with a question of its own is asked it once.
#[test]
fn an_answer_already_given_is_kept() {
    let mut e = board(8177, &[MARKS, ENDURER], &[], &[]);
    let source = the(&e, ZoneLocation::Battlefield, ENDURER);
    e.apply(
        me(),
        PlayerAction::ActivateAbility {
            source,
            ability_index: 0,
        },
    )
    .expect("free");
    walk(&mut e);
    asks_about(&e, ENDURER);
    say(&mut e, false);
    asks_about(&e, MARKS);
    assert_eq!(tokens(&e), Vec::<String>::new());
    say(&mut e, true);
    assert_eq!(tokens(&e), ["Marker"]);
    assert_eq!(life(&e, me()), 21, "the rest happens once");
}
