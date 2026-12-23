use super::lane_entries::{refused, says};

const PLAY: &str = "Valid$ Card.nonLand+IsImprinted | ValidZone$ Exile | ValidSA$ Spell | \
     Controller$ You | WithoutManaCost$ True | Optional$ True | Amount$ All";

fn plan(dig: &str, play: &str, to: &str) -> String {
    format!(
        "T:Mode$ CounterAdded | ValidCard$ Card.Self | TriggerZones$ Battlefield | \
         CounterType$ PLAN | CounterAmount$ EQ3 | Execute$ Done\n\
         SVar:Done:DB$ Sacrifice | Defined$ Self | RememberSacrificed$ True | SubAbility$ Dig\n\
         SVar:Dig:DB$ Dig | Defined$ You | DigNum$ 2 | ChangeNum$ All | \
         DestinationZone$ Exile | Imprint$ True | SubAbility$ Play | {dig}\n\
         SVar:Play:DB$ Play | {play} | SubAbility$ Rest\n\
         SVar:Rest:DB$ ChangeZone | Defined$ Imprinted | Origin$ Exile | Destination$ {to} | \
         SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True"
    )
}

const IF_IT_WAS: &str = "ConditionDefined$ Remembered | ConditionPresent$ Card";

#[test]
fn what_is_exiled_for_a_sacrifice_is_cast_or_comes_to_the_hand() {
    says(
        &plan(IF_IT_WAS, PLAY, "Hand"),
        &[
            "Effect::SacrificeSelfThen { then: &[Effect::CaptureAffected { \
             first: &[Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(2) }]",
            "Effect::Play { source: PlaySource::Zone { zone: ZoneRef::Exile, \
             owner: PlayerRel::You }",
            "count: PlayCount::All, cost: PlayCostMode::WithoutPayingManaCost, cast_only: true",
            "not_chosen_movement: ChooseMove::Hand",
            "Filter::InZone(ZoneRef::Exile)",
        ],
    );
    refused(&plan("ConditionPresent$ Card", PLAY, "Hand"));
    refused(&plan(IF_IT_WAS, PLAY, "Battlefield"));
}

#[test]
fn one_instruction_puts_a_counter_on_that_creature_and_one_on_this() {
    let line = |second: &str| {
        format!(
            "T:Mode$ Connives | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | \
             Execute$ Put\n\
             SVar:Put:DB$ PutCounterAll | ValidCards$ Card.TriggeredCard | CounterType$ P1P1 | \
             CounterNum$ 1 | ValidCards2$ {second} | CounterType2$ PLAN"
        )
    };
    says(
        &line("Card.Self"),
        &[
            "Effect::AddCounterFilter { filter: &Filter::Reference, kind: CounterKind::P1P1",
            "counters::PLAN",
        ],
    );
    refused(&line("Creature.YouCtrl"));
}
