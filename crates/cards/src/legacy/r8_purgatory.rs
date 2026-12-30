//! Purgatory before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::OwnedByYou,
]);

card!(
    index = index::PURGATORY,
    oracle_id = "2fb8e100-58a1-4dc6-bc38-ad7f115e3e46",
    scryfall_id = "9ed5e58b-46f3-437c-89ac-24235a65bd1f",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Purgatory",
        mana_cost = mana!("{2}{W}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[Effect::exile_linked(TargetSpec::EventObject)]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayManaAndLifeEachThenElse {
                player: PlayerRel::You,
                mana: mana!("{4}"),
                life: 2,
                times: Amount::Fixed(1),
                paid: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::LinkedExile,
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }],
                    for_unchosen: &[]
                }],
                unpaid: &[]
            }]
        ),
    ],
);
