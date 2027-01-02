//! "You may pay {X}": what is done with an X that is said on resolution.

use super::{read, refused};

fn attacker(price: &str, body: &str) -> String {
    format!(
        "Name:Toll Keeper\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Pay\n\
         SVar:Pay:AB$ {body} | Cost$ {price}\n\
         SVar:Then:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn+cmcEQN\n\
         SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ N\n\
         SVar:N:Count$xPaid"
    )
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let body = read(script);
    let said = format!("{}{}", body.statics, body.abilities.join("\n"));
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

/// The coloured part is paid whatever X is, and the target was chosen before
/// either (CR 603.3d).
#[test]
fn the_rest_of_the_price_is_paid_first() {
    says(
        &attacker("X R", "DealDamage | ValidTgts$ Any | NumDmg$ N"),
        &[
            "Effect::PlayerMayPayManaThen { player: PlayerRel::You, cost: mana!(\"{R}\"), effects: &[Effect::ChooseNumberEx {",
            "amount: Amount::ResolutionChosenNumber",
        ],
    );
    assert!(refused(&attacker("X X", "Draw | NumCards$ N")));
    // "Where X is the number of …": nobody chooses that.
    assert!(refused(&format!(
        "{}\nSVar:X:Count$Valid Creature.YouCtrl",
        attacker("X", "Draw | NumCards$ N")
    )));
}

/// Nought is an X as good as any where something is compared with it, so it
/// is not how the player says no.
#[test]
fn a_reflexive_trigger_keeps_x() {
    says(
        &attacker("X", "ImmediateTrigger | Execute$ Then"),
        &[
            "Effect::MayDo { effects: &[Effect::ChooseNumberEx {",
            "when: ReflexiveWhen::Always",
            "remember: TriggerRemember::Counting(&Amount::ResolutionChosenNumber)",
            "Filter::CmcEqualsAmount(&Amount::EventAmount)",
        ],
    );
    let grows = attacker("X", "ImmediateTrigger | Execute$ Grow");
    says(
        &grows,
        &[
            "&[Effect::ChooseNumberEx {",
            "when: ReflexiveWhen::Number(Amount::ResolutionChosenNumber)",
            "amount: Amount::EventAmount",
        ],
    );
    assert!(!read(&grows).abilities[0].contains("Effect::MayDo"));
}

/// "You may pay {E}{E}{E}. When you do, …": all of it or nothing, so one
/// counter buys nothing.
#[test]
fn a_printed_number_of_energy_is_paid_in_full() {
    let all = read(&format!(
        "{}
SVar:Once:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
        attacker("PayEnergy<3>", "ImmediateTrigger | Execute$ Once")
    ));
    let said = &all.abilities[0];
    assert!(
        said.contains("min: Amount::Fixed(3), max: Amount::Fixed(3)"),
        "{said}"
    );
    assert!(said.contains("when: ReflexiveWhen::Always"), "{said}");
    assert!(!said.contains("ResolutionChosenNumber"), "{said}");
}

/// A search compares with X as it resolves; a target cannot.
#[test]
fn a_target_is_never_chosen_by_an_x_paid_later() {
    says(
        &attacker(
            "X",
            "ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Artifact.cmcLEN | ChangeNum$ 1",
        ),
        &[
            "Effect::MayDo { effects: &[Effect::ChooseNumberEx {",
            "Filter::CmcAtMostAmount(&Amount::ResolutionChosenNumber)",
        ],
    );
    assert!(refused(&attacker(
        "X",
        "Destroy | ValidTgts$ Creature.cmcEQN"
    )));
}

/// "When you cycle this card" goes by the X of its cycling (CR 107.3e).
#[test]
fn a_cycled_card_knows_the_x_it_was_cycled_for() {
    let cycler = |cost: &str, body: &str| {
        format!(
            "Name:Strike Runner\nManaCost:2 G\nTypes:Creature Insect\nPT:2/2\n\
             K:Cycling:{cost}\n\
             T:Mode$ Cycled | ValidCard$ Card.Self | Execute$ Strikes\n\
             SVar:Strikes:DB$ Destroy | {body}\n\
             SVar:X:Count$xPaid"
        )
    };
    let many = "ValidTgts$ Artifact | TargetMin$ 0 | TargetMax$ X";
    says(
        &cycler("X 2 R", many),
        &[
            "activated!(cost!(\"{X}{2}{R}\", DiscardSelf), &[Effect::draw(1)]",
            "&Amount::EventAmount",
        ],
    );
    says(
        &cycler(
            "X G",
            "ValidTgts$ Artifact.cmcEQX,Enchantment.cmcEQX | TargetMin$ 0 | TargetMax$ 1",
        ),
        &["Filter::CmcEqualsAmount(&Amount::EventAmount)"],
    );
    assert!(refused(&cycler("2 R", many)));
}
