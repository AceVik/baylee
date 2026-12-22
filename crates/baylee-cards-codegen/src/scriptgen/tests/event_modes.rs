//! Triggers about what a player or a permanent does, single counters, cards
//! milled, attachments and crews ([`super::super::lane_events`]).

use super::read;

fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

/// One creature with one trigger, and what it does.
fn does(event: &str, step: &str) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Do\n\
         SVar:Do:{step}"
    )
}

fn when(event: &str) -> String {
    does(event, "DB$ GainLife | Defined$ You | LifeAmount$ 5")
}

/// The same on an Equipment.
fn gear(event: &str, step: &str) -> String {
    format!(
        "Name:Ledger Hook\nManaCost:2\nTypes:Artifact Equipment\n\
         T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Do\n\
         K:Equip:2\nSVar:Do:{step}"
    )
}

#[test]
fn what_a_player_does_is_a_keyword_action_of_theirs() {
    for (mode, action) in [
        ("Proliferate", "Proliferate"),
        ("DungeonCompleted", "CompleteDungeon"),
        ("BecomeMonarch", "BecomeMonarch"),
        ("LosesGame", "LoseGame"),
        ("Shuffled", "Shuffle"),
    ] {
        says(
            &when(&format!("{mode} | ValidPlayer$ Opponent")),
            &[&format!(
                "Trigger::Performs {{ action: KeywordAction::{action}, \
                 who: PlayerRel::EachOpponent, filter: &Filter::Any }}"
            )],
        );
    }
    says(
        &does(
            "Shuffled | ShuffleFromEffect$ True | ValidPlayer$ Player",
            "DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ 2",
        ),
        &["KeywordAction::Shuffle", "PlayerRel::EventPlayer"],
    );
    refused(&when(
        "Shuffled | ValidPlayer$ You | ShuffleBySelfControlled$ True",
    ));
    refused(&when("LosesGame | ValidPlayer$ Player.EnchantedController"));
}

#[test]
fn what_a_permanent_does_is_asked_of_the_permanent() {
    for (event, action) in [
        ("Explores", "Explore"),
        ("Explores | ValidExplored$ Land", "ExploreLand"),
        ("Explores | ValidExplored$ Card.nonLand", "ExploreNonland"),
        ("BecomeRenowned", "BecomeRenowned"),
        ("Evolved", "Evolve"),
        ("Transformed", "Transform"),
    ] {
        says(
            &when(&format!("{event} | ValidCard$ Creature.YouCtrl")),
            &[&format!(
                "Trigger::Performs {{ action: KeywordAction::{action}, \
                 who: PlayerRel::EachPlayer, filter: &"
            )],
        );
    }
    says(
        &when("BecomesSaddled | ValidSaddled$ Creature.YouCtrl | FirstTimeSaddled$ True"),
        &["KeywordAction::BecomeSaddled"],
    );
    refused(&when("BecomesSaddled | ValidSaddled$ Creature.YouCtrl"));
    refused(&when(
        "Explores | ValidCard$ Creature.YouCtrl | ValidExplored$ Creature",
    ));
    says(
        &when("RingTemptsYou | ValidCard$ Creature.YouCtrl"),
        &[
            "Trigger::Performs { action: KeywordAction::ChooseRingBearer, who: PlayerRel::You, \
           filter: &",
        ],
    );
}

#[test]
fn the_permanent_itself_is_what_its_own_trigger_is_about() {
    says(
        &does(
            "Explores | ValidCard$ Card.Self",
            "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
        ),
        &["KeywordAction::Explore", "filter: &Filter::This"],
    );
}

#[test]
fn a_spell_is_copied_or_countered_by_you_or_was_yours() {
    says(
        &when("SpellCopy | ValidCard$ Instant,Sorcery | ValidActivatingPlayer$ You"),
        &[
            "Trigger::Performs { action: KeywordAction::CopySpell, who: PlayerRel::You, \
             filter: &Filter::INSTANT_OR_SORCERY }",
        ],
    );
    says(
        &when("Countered | ValidCause$ SpellAbility.YouCtrl | ValidSA$ Spell"),
        &["KeywordAction::CounterSpell, who: PlayerRel::You"],
    );
    says(
        &when("Countered | ValidCard$ Card.wasCastByYou | ValidSA$ Spell"),
        &["KeywordAction::HaveSpellCountered, who: PlayerRel::You"],
    );
    refused(&when("Countered | ValidCard$ Card | ValidSA$ Spell"));
}

#[test]
fn milled_cards_are_counted_by_card_by_player_or_at_a_time() {
    for (mode, once) in [
        ("Milled", "Card"),
        ("MilledOnce", "Player"),
        ("MilledAll", "Time"),
    ] {
        says(
            &when(&format!(
                "{mode} | ValidCard$ Card.nonLand | ValidPlayer$ You"
            )),
            &[
                "Trigger::CardsMilled { who: PlayerRel::You, filter: &",
                &format!("once: MilledOnce::{once} }}"),
            ],
        );
    }
}

#[test]
fn a_counter_without_a_number_is_each_counter() {
    says(
        &when("CounterAdded | ValidCard$ Card.Self | CounterType$ P1P1"),
        &["Trigger::CounterPut { by: PlayerRel::EachPlayer, \
           kind: Some(CounterKind::P1P1), filter: &Filter::This }"],
    );
    says(
        &does(
            "CounterAddedAll | Valid$ Creature | ValidSource$ You | CounterType$ P1P1",
            "DB$ GainLife | Defined$ You | LifeAmount$ X\nSVar:X:TriggerCount$Amount",
        ),
        &[
            "Trigger::CountersPutTogether { by: PlayerRel::You, \
             kind: Some(CounterKind::P1P1)",
            "Amount::EventAmount",
        ],
    );
}

#[test]
fn a_token_you_create_is_a_token_that_enters_under_your_control() {
    says(
        &when("TokenCreated | ValidPlayer$ You | ValidToken$ Artifact.token"),
        &["Trigger::EntersBattlefield(&"],
    );
    says(
        &when("TokenCreatedOnce | ValidToken$ Permanent.YouCtrl"),
        &[
            "Trigger::ChangesZoneAll { origin: None, destination: Some(ZoneRef::Battlefield)",
            "exclude_self: false",
        ],
    );
    refused(&when(
        "TokenCreatedOnce | ValidToken$ Permanent.YouCtrl | OnlyFirst$ True",
    ));
    refused(&when("TokenCreated | ValidPlayer$ Opponent"));
}

#[test]
fn an_attachment_acts_on_what_it_comes_to_or_off_from() {
    says(
        &gear(
            "Unattached | ValidAttachment$ Card.Self | ValidObject$ Permanent",
            "DB$ SacrificeAll | Controller$ You | Defined$ TriggeredObjectLKICopy",
        ),
        &[
            "Trigger::AttachmentChanges { attachment: &Filter::This, to: &Filter::Any, \
             apart: true }",
            "Effect::SacrificeEvent",
            "Filter::ControlledBy(PlayerRel::You)",
        ],
    );
    says(
        &gear(
            "Attached | ValidSource$ Card.Self | ValidTarget$ Creature",
            "DB$ Destroy | Defined$ TriggeredTargetLKICopy",
        ),
        &[
            "apart: false }",
            "Effect::Destroy { target: TargetSpec::EventObject",
        ],
    );
    // Nothing but its owner's own sacrifice is known here.
    refused(&gear(
        "Unattached | ValidAttachment$ Card.Self | ValidObject$ Permanent",
        "DB$ SacrificeAll | Controller$ Opponent | Defined$ TriggeredObjectLKICopy",
    ));
}

#[test]
fn a_creature_that_crews_helps_the_vehicle() {
    says(
        &does(
            "Crewed | ValidCrew$ Card.Self",
            "DB$ Pump | Defined$ TriggeredCardLKICopy | KW$ Flying",
        ),
        &[
            "Trigger::Crews { crew: &Filter::This, vehicles: true, mounts: false, \
             in_your_main_phase: false }",
            "Effect::PumpEventObject",
            "KeywordSet::FLYING",
        ],
    );
    says(
        &when(
            "Saddled | ValidCrew$ Creature.YouCtrl | PlayerTurn$ True | \
             Phase$ Main1,Main2",
        ),
        &[
            "vehicles: false, mounts: true",
            "in_your_main_phase: true }",
        ],
    );
    refused(&when(
        "Crewed | ValidVehicle$ Vehicle.withFlying | ValidCrew$ Card.Self",
    ));
}
