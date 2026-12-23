//! The word check on definitions written for it, and on the faults a review
//! by hand found first.

use super::{Asked, Definition, Finding, Vocabulary, check, needs_label_rows};

/// The part of the card language the tests name.
const LANGUAGE: &str = r#"
    impl Filter {
        pub const CREATURE: Self = Self::HasType(TypeSet::CREATURE);
        pub const NONLAND: Self = Self::LacksType(TypeSet::LAND);
        pub const YOUR_CREATURE: Self = Self::And(&[Self::CREATURE, Self::ControlledByYou]);
    }
    pub enum Effect {
        /// Look at the top cards. The rest go to the bottom, "in a random
        /// order" when `random`.
        LookAtTopFind { count: u8, random: bool },
        /// Reveal until one fits; the rest go to the bottom at random.
        RevealUntil { filter: &'static Filter },
    }
    pub static BIRD_1_1_BLUE_FLYING: TokenDef = TokenDef {
        colors: ColorSet::from_slice(&[Color::Blue]),
        types: TypeSet::CREATURE,
        subtypes: &[creature::BIRD],
        power: Some(1),
        toughness: Some(1),
        keywords: KeywordSet::FLYING,
        ..TokenDef::DEFAULT
    };
"#;

fn vocabulary() -> Vocabulary {
    let creatures = ["BIRD", "ZOMBIE", "MUTANT", "ALIEN", "ANGEL", "GOBLIN"];
    Vocabulary::of(LANGUAGE, &creatures.map(|name| (name, "creature")))
}

/// What is left open of a card whose abilities the reader gives like this.
fn open(printed: &str, statics: &str, abilities: &[&str]) -> Vec<Finding> {
    let known = vocabulary();
    let body = format!("CardBody {{ statics: {statics:?}, abilities: {abilities:?}, back: None }}");
    let card = Definition::of_reader(&body, &known).expect("the test's definition parses");
    check(
        "Test Card, the Tested",
        printed,
        &card,
        &known,
        &mut Asked::default(),
    )
}

fn missing(printed: &str, statics: &str, abilities: &[&str]) -> Vec<String> {
    let open = open(printed, statics, abilities);
    open.into_iter().map(|finding| finding.missing).collect()
}

const NONE: [&str; 0] = [];

#[test]
fn whose_permanents_are_meant_is_asked_of_each_ability() {
    let printed = "Whenever Test Card attacks, other attacking creatures you control get +2/+0 until end of turn.\n\
                   Whenever you gain life, put a +1/+1 counter on target creature you control.";
    let pump = |filter: &str| {
        format!(
            "triggered!(Trigger::Attacks(&Filter::This), &[Effect::PumpFilter {{ filter: \
             &Filter::And(&[Filter::CREATURE, Filter::Attacking, {filter}]), controlled_by: None, \
             power: Amount::Fixed(2), duration: Duration::UntilEndOfTurn }}])"
        )
    };
    let counter = "triggered!(Trigger::LifeGained, &[Effect::AddCounter], \
                   targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))))";
    // The second ability says "you control", and does not answer for the first.
    assert_eq!(
        missing(printed, "", &[&pump("Filter::Another"), counter]),
        ["ctrl:you"]
    );
    assert_eq!(
        missing(printed, "", &[&pump("Filter::ControlledByYou"), counter]),
        ["another"]
    );
    let whole = pump("Filter::Another, Filter::ControlledByYou");
    assert_eq!(missing(printed, "", &[&whole, counter]), NONE);
}

#[test]
fn a_target_you_control_is_not_any_target() {
    let printed = "Target creature you control gets +2/+2 until end of turn.";
    let spell = |target: &str| {
        format!(
            "spell!(&[Effect::PumpTarget {{ power: Amount::Fixed(2), duration: \
             Duration::UntilEndOfTurn }}], targets = Some(TargetReq::one(TargetSpec::Object(&{target}))))"
        )
    };
    assert_eq!(
        missing(printed, "", &[&spell("Filter::CREATURE")]),
        ["ctrl:you"]
    );
    assert_eq!(
        missing(printed, "", &[&spell("Filter::YOUR_CREATURE")]),
        NONE
    );
}

#[test]
fn a_subtype_alone_is_no_creature() {
    let printed = "I \u{2014} Test Card deals 1 damage to any target.\n\
                   II \u{2014} Put two +1/+1 counters on each creature you control that's a Zombie or Mutant.";
    let first = "chapter!(1, &[Effect::DealDamage { target: TargetSpec::AnyTarget }])";
    let second =
        "chapter!(2, &[Effect::AddCounterFilter { filter: &COUNTERS1, amount: Amount::Fixed(2) }])";
    let filter = |also: &str| {
        let one = |name: &str| {
            format!(
                "Filter::And(&[Filter::HasSubtype(subtypes::creature::{name}), {also} Filter::ControlledByYou])"
            )
        };
        format!(
            "static COUNTERS1: Filter = Filter::Or(&[{}, {}]);",
            one("ZOMBIE"),
            one("MUTANT")
        )
    };
    assert_eq!(
        missing(printed, &filter(""), &[first, second]),
        ["type:creature"]
    );
    assert_eq!(
        missing(printed, &filter("Filter::CREATURE,"), &[first, second]),
        NONE
    );
}

#[test]
fn other_and_nonland_stand_before_or_behind_target() {
    let printed = "Destroy up to three other target nonland permanents.";
    let spell = |filter: &str| {
        format!(
            "spell!(&[Effect::destroy(TargetSpec::Object(&{filter}))], \
             targets = Some(TargetReq::up_to(TargetSpec::Object(&{filter}), 3)))"
        )
    };
    assert_eq!(
        missing(printed, "", &[&spell("Filter::NONLAND")]),
        ["another"]
    );
    let both = "Filter::And(&[Filter::NONLAND, Filter::Another])";
    assert_eq!(missing(printed, "", &[&spell(both)]), NONE);
}

#[test]
fn a_token_has_its_printed_colour_size_and_keywords() {
    let make = |token: &str| {
        format!("spell!(&[Effect::CreateToken {{ token: &generated_tokens::{token} }}])")
    };
    let bird = make("BIRD_1_1_BLUE_FLYING");
    let create = |what: &str| format!("Create a {what}.");
    assert_eq!(
        missing(
            &create("1/1 blue Bird creature token with flying"),
            "",
            &[&bird]
        ),
        NONE
    );
    assert_eq!(
        missing(
            &create("2/1 blue Bird creature token with flying"),
            "",
            &[&bird]
        ),
        ["2/1"]
    );
    assert_eq!(
        missing(&create("1/1 Bird creature token with flying"), "", &[&bird]),
        ["color:blue is not printed"]
    );
    // One the checkout does not have yet is known by its constant's name.
    let angel = make("ALIEN_ANGEL_ARTIFACT_2_2_FIRST_STRIKE_A23D698EE");
    let printed = create("2/2 black Alien Angel artifact creature token with first strike");
    assert_eq!(missing(&printed, "", &[&angel]), ["color:black"]);
}

#[test]
fn a_random_order_is_no_chosen_one() {
    let printed = "Look at the top five cards of your library. Put the rest on the bottom of your library in a random order.";
    let look =
        |random: bool| format!("spell!(&[Effect::LookAtTopFind {{ count: 5, random: {random} }}])");
    assert_eq!(missing(printed, "", &[&look(false)]), ["at random"]);
    assert_eq!(missing(printed, "", &[&look(true)]), NONE);
    // This one is always random, and its description says so.
    let until = "spell!(&[Effect::RevealUntil { filter: &Filter::CREATURE }])";
    let printed = "Reveal cards from the top of your library until you reveal a creature card. Put the rest on the bottom of your library in a random order.";
    assert_eq!(missing(printed, "", &[until]), NONE);
}

#[test]
fn numbers_and_durations_are_in_the_definition() {
    let printed = "Test Card deals 4 damage to any target.";
    let deal = |n: u8| {
        format!(
            "spell!(&[Effect::DealDamage {{ amount: Amount::Fixed({n}), target: TargetSpec::AnyTarget }}], \
             targets = Some(TargetReq::one(TargetSpec::AnyTarget)))"
        )
    };
    assert_eq!(missing(printed, "", &[&deal(2)]), ["4"]);
    assert_eq!(missing(printed, "", &[&deal(4)]), NONE);
    let printed = "Creatures you control gain flying until end of turn.";
    let gain = |how: &str| {
        format!(
            "spell!(&[Effect::continuous(&Filter::YOUR_CREATURE, Modifier::AddKeyword(KeywordSet::FLYING), Duration::{how})])"
        )
    };
    assert_eq!(
        missing(printed, "", &[&gain("Indefinitely")]),
        ["until end of turn"]
    );
    assert_eq!(missing(printed, "", &[&gain("UntilEndOfTurn")]), NONE);
}

#[test]
fn what_a_card_makes_of_something_is_not_which_ones_it_means() {
    let printed = "Enchanted creature gets +1/+1 and is a Goblin in addition to its other types.";
    let grow = "static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(1, 1))";
    assert_eq!(missing(printed, "", &[grow]), NONE);
}

#[test]
fn a_card_file_reads_like_the_readers_own_rendering() {
    let known = vocabulary();
    let file = |filter: &str| {
        format!(
            "//! Test Card\nstatic TARGET1: Filter = {filter};\n\
             card!(index = index::TEST, faces = &[face!(name = \"Test Card\", types = TypeSet::INSTANT)],\n\
             abilities = &[spell!(&[Effect::destroy(TargetSpec::Object(&TARGET1))],\n\
             targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))))]);"
        )
    };
    let missing = |filter: &str| -> Vec<String> {
        let card = Definition::of_card_file(&file(filter), &known).expect("it parses");
        let open = check(
            "Test Card",
            "Destroy target Goblin you control.",
            &card,
            &known,
            &mut Asked::default(),
        );
        open.into_iter().map(|finding| finding.missing).collect()
    };
    let goblin = "Filter::HasSubtype(creature::GOBLIN)";
    assert_eq!(missing(goblin), ["ctrl:you"]);
    assert_eq!(missing(&format!("f!(your {goblin})")), NONE);
}

#[test]
fn a_choice_wants_label_rows() {
    let known = vocabulary();
    let of = |ability: &str| {
        let body = format!("CardBody {{ statics: \"\", abilities: [{ability:?}], back: None }}");
        needs_label_rows(&Definition::of_reader(&body, &known).expect("it parses"))
    };
    assert!(of("spell!(&[Effect::ChooseOne { choices: &[] }])"));
    assert!(!of("spell!(&[Effect::draw(1)])"));
}

#[test]
fn an_offer_is_an_offer_on_both_sides() {
    let may = "Whenever you gain life, you may draw a card.";
    let draw = "triggered!(Trigger::LifeGained, &[Effect::draw(1)])";
    let offer = "triggered!(Trigger::LifeGained, &[Effect::MayDo { effects: &[Effect::draw(1)] }])";
    assert_eq!(missing(may, "", &[draw]), ["may"]);
    assert_eq!(missing(may, "", &[offer]), NONE);
    let choose = "triggered!(Trigger::LifeGained, &[Effect::ChooseCard { chooser: PlayerRel::You, min: 0, max: Amount::Fixed(1), then: &[] }])";
    assert_eq!(missing(may, "", &[choose]), NONE);
    let must = "Whenever you gain life, draw a card.";
    assert_eq!(missing(must, "", &[draw]), NONE);
    assert_eq!(
        missing(must, "", &[offer]),
        ["a choice the text does not give"]
    );
    // A cost that is offered is a field of the card and no effect.
    let cost = "You may discard a card rather than pay this spell's mana cost.";
    let known = vocabulary();
    let of = |field: &str| {
        let body = format!(
            "CardBody {{ statics: \"\", {field} abilities: [\"spell!(&[Effect::draw(1)])\"], back: None }}"
        );
        let card = Definition::of_reader(&body, &known).expect("it parses");
        check("Test Card", cost, &card, &known, &mut Asked::default()).len()
    };
    assert_eq!(of("alternative_costs: [],"), 1);
    assert_eq!(
        of("alternative_costs: [\"AltCost::new(cost!(Discard))\"],"),
        0
    );
}

#[test]
fn up_to_one_target_is_no_target_that_must_be_there() {
    let spell = |how: &str| {
        format!(
            "triggered!(Trigger::ETB, &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))], \
             targets = Some(TargetReq::{how}(TargetSpec::Object(&Filter::CREATURE))))"
        )
    };
    let up_to = "When Test Card enters, destroy up to one target creature.";
    assert_eq!(missing(up_to, "", &[&spell("one")]), ["up to"]);
    assert_eq!(missing(up_to, "", &[&spell("up_to_one")]), NONE);
    let one = "When Test Card enters, destroy target creature.";
    assert_eq!(missing(one, "", &[&spell("one")]), NONE);
    assert_eq!(
        missing(one, "", &[&spell("up_to_one")]),
        ["fewer targets than the text asks for"]
    );
}

#[test]
fn what_enters_tapped_is_tapped() {
    let printed =
        "When Test Card enters, create a tapped 1/1 blue Bird creature token with flying.";
    let make = |tapped: bool| {
        format!(
            "triggered!(Trigger::ETB, &[Effect::CreateTokenEx {{ token: \
             &generated_tokens::BIRD_1_1_BLUE_FLYING, tapped: {tapped} }}])"
        )
    };
    assert_eq!(missing(printed, "", &[&make(false)]), ["tapped"]);
    assert_eq!(missing(printed, "", &[&make(true)]), NONE);
}

#[test]
fn a_card_that_may_be_cast_may_not_be_played() {
    let printed =
        "When Test Card enters, exile the top card of your library. You may cast that card.";
    let exile = |how: &str| {
        format!(
            "triggered!(Trigger::ETB, &[Effect::ExileWithPermission {{ permission: \
             ExilePermission::{how}(PlayWindow::WhileExiled) }}])"
        )
    };
    assert_eq!(
        missing(printed, "", &[&exile("play")]),
        ["cast, and here play"]
    );
    assert_eq!(missing(printed, "", &[&exile("cast")]), NONE);
}

#[test]
fn a_search_that_may_be_left_out_is_asked_for() {
    let printed = "When Test Card enters, you may search your library for a land card, reveal it, put it into your hand, then shuffle.";
    let search =
        "Effect::SearchLibrary { filter: &Filter::HasType(TypeSet::LAND), optional: true }";
    let must = format!("triggered!(Trigger::ETB, &[{search}])");
    let may = format!("triggered!(Trigger::ETB, &[Effect::MayDo {{ effects: &[{search}] }}])");
    assert_eq!(
        missing(printed, "", &[&must]),
        ["may search, and here must"]
    );
    assert_eq!(missing(printed, "", &[&may]), NONE);
}

#[test]
fn an_end_is_there_only_when_it_is_printed() {
    let printed = "Whenever you gain life, create a token that's a copy of target creature you control. That token gains haste.";
    let copy = |ends: bool| {
        format!(
            "triggered!(Trigger::LifeGained, &[Effect::CreateTokenCopy {{ haste_until_eot: {ends} }}], \
             targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))))"
        )
    };
    assert_eq!(
        missing(printed, "", &[&copy(true)]),
        ["an end of turn the text does not say"]
    );
    assert_eq!(missing(printed, "", &[&copy(false)]), NONE);
}

#[test]
fn each_other_is_other_than_the_one_that_grows() {
    let printed =
        "Each Goblin creature you control gets +1/+1 for each other Goblin creature you control.";
    let goblins = "Filter::CREATURE, Filter::HasSubtype(creature::GOBLIN), Filter::ControlledByYou";
    let grow = |affected: &str| {
        format!(
            "static_ability!({affected}, Modifier::ModifyPTByCount(PtCount::YouControl(\
             &Filter::And(&[{goblins}, Filter::Another]))))"
        )
    };
    let all = grow(&format!("Filter::And(&[{goblins}])"));
    assert_eq!(
        missing(printed, "", &[&all]),
        ["other than the source, and not than the one that counts"]
    );
    let own = "Test Card gets +1/+1 for each other Goblin creature you control.";
    assert_eq!(missing(own, "", &[&grow("Filter::This")]), NONE);
}

#[test]
fn a_list_of_colours_is_one_of_them() {
    let printed = "Whenever you cast a blue, black, or red spell, you gain 1 life.";
    let colour = |name: &str| format!("Filter::HasColor(ColorSet::from_slice(&[Color::{name}]))");
    let cast = |filters: &[&str]| {
        let filters: Vec<String> = filters.iter().map(|name| colour(name)).collect();
        format!(
            "triggered!(Trigger::SpellCast(&Filter::And(&[Filter::ControlledByYou, \
             Filter::Or(&[{}])])), &[Effect::gain_life(1)])",
            filters.join(", ")
        )
    };
    assert_eq!(
        missing(printed, "", &[&cast(&["Blue", "Black", "Red"])]),
        NONE
    );
}

#[test]
fn except_by_names_the_ones_that_can() {
    let printed = "Test Card can't be blocked except by creatures with flying.";
    let block = |by: &str| {
        format!(
            "static_ability!(Filter::This, Modifier::CantBeBlockedBy(&Filter::And(&[Filter::CREATURE, {by}])))"
        )
    };
    let flying = "Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING))";
    assert_eq!(missing(printed, "", &[&block(flying)]), NONE);
}

#[test]
fn choosing_up_to_one_has_a_mode_that_does_nothing() {
    let printed = "When Test Card enters, choose up to one \u{2014}\n\u{2022} Draw a card.\n\u{2022} You gain 3 life.";
    let modes = |last: &str| {
        format!(
            "modal_triggered!(Trigger::ETB, &[mode!(&[Effect::draw(1)]), mode!(&[Effect::gain_life(3)]){last}])"
        )
    };
    assert_eq!(missing(printed, "", &[&modes("")]), ["up to"]);
    assert_eq!(missing(printed, "", &[&modes(", mode!(&[])")]), NONE);
}

#[test]
fn a_card_put_down_from_hand_or_graveyard_is_offered() {
    let printed = "When Test Card enters, create Boo, a legendary X/X blue Bird creature token, where X is the number of lands you control.\n\
                   Whenever you attack, draw a card, then you may put a land card from your hand or graveyard onto the battlefield.";
    let choose = |zone: &str| {
        "Effect::ChooseCard { chooser: PlayerRel::You, zone: ChooseZone::ZONE(PlayerRel::You), filter: &Filter::LAND, min: 0, max: Amount::Fixed(1), movement: ChooseMove::Battlefield { tapped: false }, then: &[] }".replace("ZONE", zone)
    };
    let first = "triggered!(Trigger::ETB, &[Effect::CreateToken { token: &generated_tokens::BOO_LEGENDARY_X_X_BLUE_AC1FE3DC7 }])";
    let second = format!(
        "triggered!(Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE), &[Effect::draw(1), Effect::CaptureAffected {{ first: &[{}], then: &[{}] }}])",
        choose("Hand"),
        choose("Graveyard")
    );
    assert_eq!(missing(printed, "", &[first, &second]), NONE);
}

#[test]
fn a_position_named_filter_holds_a_filter() {
    let printed = "When Test Card enters, move any number of +1/+1 counters from other permanents you control onto it.";
    let moves = |filter: &str| {
        "triggered!(Trigger::ETB, &[Effect::MoveCounters { from: MoveCounterSource::Filter(&Filter::And(&[Filter::ControlledByYou, FILTER])), to: MoveCounterDest::Source, kind: Some(CounterKind::P1P1), count: MoveCounterCount::AnyNumber { min_one: false } }])".replace("FILTER", filter)
    };
    assert_eq!(missing(printed, "", &[&moves("Filter::Another")]), NONE);
    assert_eq!(missing(printed, "", &[&moves("Filter::ANY")]), ["another"]);
}

#[test]
fn other_is_counted_from_the_creature_that_grows() {
    let printed = "Each Skeleton you control gets +X/+0, where X is the number of other Skeletons you control.";
    let grows = |filter: &str| {
        "static_ability!(Filter::And(&[Filter::HasSubtype(subtypes::creature::SKELETON), Filter::ControlledByYou]), Modifier::ModifyPTByAmount { power: Amount::CountOf { filter: &Filter::And(&[Filter::HasSubtype(subtypes::creature::SKELETON), Filter::ControlledByYou, FILTER]), zone: ZoneSel::Battlefield }, toughness: Amount::Fixed(0) })".replace("FILTER", filter)
    };
    let extra = "other than the source, and not than the one that counts";
    assert_eq!(missing(printed, "", &[&grows("Filter::Another")]), [extra]);
    let aura = "Enchanted creature gets +1/+1 for each other creature you control.";
    let counts = "static_ability!(Filter::AttachedToBySource, Modifier::ModifyPTByCount(PtCount::YouControl(&Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Not(&Filter::AttachedToBySource)]))))";
    assert_eq!(missing(aura, "", &[counts]), NONE);
}

#[test]
fn a_pair_and_an_enchanted_player_ask_for_no_filter() {
    let pair =
        "As long as Test Card is paired with another creature, each of those creatures gets +2/+2.";
    let grows = "static_ability!(Filter::PairedWithSource, Modifier::ModifyPT(2, 2))";
    assert_eq!(missing(pair, "", &[grows]), NONE);
    let curse = "Whenever a creature enchanted player controls enters, you gain 1 life.";
    let enters = "triggered!(Trigger::EntersBattlefield(&Filter::And(&[Filter::CREATURE, Filter::ControlledByEnchantedPlayer])), &[Effect::gain_life(1)])";
    assert_eq!(missing(curse, "", &[enters]), NONE);
}

#[test]
fn a_token_with_a_name_of_its_own_is_read_behind_it() {
    let dragon = "When Test Card enters, create a 4/4 Dragon creature token named Reliquary Dragon that's all colors.";
    let made = |size: i64, name: &str| {
        format!(
            "triggered!(Trigger::ETB, &[Effect::CreateToken {{ token: &TokenDef {{ name: \"{name}\", colors: ColorSet::from_slice(&[Color::White, Color::Blue, Color::Black, Color::Red, Color::Green]), types: TypeSet::CREATURE, subtypes: &[creature::DRAGON], power: Some({size}), toughness: Some({size}), ..TokenDef::DEFAULT }} }}])"
        )
    };
    assert_eq!(missing(dragon, "", &[&made(4, "Reliquary Dragon")]), NONE);
    assert_eq!(
        missing(dragon, "", &[&made(5, "Reliquary Dragon")]),
        ["4/4"]
    );
}

#[test]
fn a_return_nobody_may_decline_is_not_optional() {
    let printed = "When Test Card enters, mill two cards. Then return a creature or Vehicle card from your graveyard to your hand.";
    let returns = |optional: bool| {
        format!(
            "triggered!(Trigger::ETB, &[Effect::mill(2), Effect::ChooseFromYourGraveyard {{ filter: &Filter::Or(&[Filter::CREATURE, Filter::HasSubtype(subtypes::artifact::VEHICLE)]), destination: SearchDest::Hand, tapped: false, optional: {optional} }}])"
        )
    };
    let extra = "a choice the text does not give";
    assert_eq!(missing(printed, "", &[&returns(true)]), [extra]);
    assert_eq!(missing(printed, "", &[&returns(false)]), NONE);
}
