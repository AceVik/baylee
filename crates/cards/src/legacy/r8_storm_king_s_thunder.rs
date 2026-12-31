//! Storm King's Thunder before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::ControlledByYou]),
    Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::ControlledByYou]),
]);

card!(
    index = index::STORM_KING_S_THUNDER,
    oracle_id = "f5c5f462-10fa-422a-90da-07f46257f22f",
    scryfall_id = "78a655b3-969f-40d7-9d69-61abf338df86",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Storm King's Thunder",
        mana_cost = mana!("{X}{R}{R}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::RegisterDelayedTrigger {
        when: DelayedTriggerWhen::OnTrigger {
            trigger: &Trigger::SpellCast(&TRIGGER1),
            watch: TriggerRemember::None,
            duration: DelayedDuration::OneShotThisTurn
        },
        condition: None,
        targets: None,
        remember: TriggerRemember::None,
        effects: &[Effect::CopySpellOrAbility {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::X,
            mods: &[],
            may_choose_new_targets: true
        }]
    }]),],
);
