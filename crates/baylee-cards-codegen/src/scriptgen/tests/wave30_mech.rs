use super::*;

fn wave30_cats() -> SubtypeCatalogs {
    let mut c = cats();
    c.creature.extend([
        "Eldrazi".into(),
        "Gorgon".into(),
        "Skeleton".into(),
        "Vampire".into(),
    ]);
    c.enchantment.extend(["Case".into(), "Room".into()]);
    c.normalize();
    c
}

fn read_w30(text: &str) -> CardBody {
    let parsed = parse(text);
    let c = wave30_cats();
    transcode(&parsed, &c, None).unwrap_or_else(|| {
        panic!(
            "should be read in full, refused: {:?}",
            refusal_reason(&parsed, &c, None)
        )
    })
}

fn refused_w30(text: &str) -> bool {
    let parsed = parse(text);
    let c = wave30_cats();
    transcode(&parsed, &c, None).is_none()
}

#[test]
fn mkm_cases_to_solve_and_solved_abilities() {
    let static_and_trig_case = read_w30(
        "Name:Mystery of the Gorgon\nManaCost:B R\nTypes:Enchantment Case\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | Hellbent$ True | IsPresent$ Card.Self+!IsSolved | TriggerZones$ Battlefield | Execute$ TrigSolve\n\
         SVar:TrigSolve:DB$ AlterAttribute | Defined$ Self | Attributes$ Solved\n\
         S:Mode$ Continuous | AffectedDefined$ Self | Affected$ Card.IsSolved | AddType$ Creature & Gorgon | SetPower$ 4 | SetToughness$ 4 | AddKeyword$ Deathtouch\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | IsPresent$ Card.Self+IsSolved | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        static_and_trig_case.abilities[0].contains("Condition::Not(&Condition::IsSolved)")
            && static_and_trig_case.abilities[0].contains("Effect::SolveSource"),
        "{:?}",
        static_and_trig_case.abilities
    );
    assert!(
        static_and_trig_case
            .abilities
            .iter()
            .any(|a| a.contains("Filter::Solved") || a.contains("Condition::IsSolved")),
        "{:?}",
        static_and_trig_case.abilities
    );
    assert!(
        static_and_trig_case
            .abilities
            .iter()
            .any(|a| a.contains("Condition::TriggerOnly(&Condition::IsSolved)")),
        "{:?}",
        static_and_trig_case.abilities
    );

    let act_case = read_w30(
        "Name:Mystery of the Vault\nManaCost:1 U\nTypes:Enchantment Case\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | IsPresent$ Artifact.YouCtrl | PresentCompare$ GE3 | IsPresent2$ Card.Self+!IsSolved | TriggerZones$ Battlefield | Execute$ TrigSolve\n\
         SVar:TrigSolve:DB$ AlterAttribute | Defined$ Self | Attributes$ Solved\n\
         A:AB$ Draw | Cost$ T Sac<1/CARDNAME> | Activation$ Solved | NumCards$ 2",
    );
    assert!(
        act_case.abilities[0].contains("Condition::Not(&Condition::IsSolved)")
            && act_case.abilities[1].contains("Condition::IsSolved"),
        "{:?}",
        act_case.abilities
    );

    assert!(refused_w30(
        "Name:BadTargetedSolve\nManaCost:1 W\nTypes:Sorcery\n\
         A:SP$ AlterAttribute | ValidTgts$ Enchantment | Attributes$ Solved"
    ));
}

#[test]
fn duskmourn_eerie_and_room_fully_unlocked_triggers() {
    let eerie = read_w30(
        "Name:Hallway Watcher\nManaCost:1 U\nTypes:Creature Wizard\nPT:1/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Enchantment.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         T:Mode$ FullyUnlock | ValidCard$ Card.Room | ValidPlayer$ You | Secondary$ True | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        eerie
            .abilities
            .iter()
            .any(|a| a.contains("Trigger::RoomFullyUnlocked { who: PlayerRel::You }")),
        "{:?}",
        eerie.abilities
    );

    let gy_eerie = read_w30(
        "Name:Cellar Phantom\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ FullyUnlock | ValidCard$ Card.Room | ValidPlayer$ You | TriggerZones$ Graveyard | Execute$ TrigReturn\n\
         SVar:TrigReturn:DB$ ChangeZone | Defined$ Self | Origin$ Graveyard | Destination$ Hand",
    );
    assert!(
        gy_eerie.abilities[0].contains("Trigger::RoomFullyUnlocked { who: PlayerRel::You }")
            && gy_eerie.abilities[0].contains("zone = TriggerZone::Graveyard"),
        "{:?}",
        gy_eerie.abilities
    );

    // How often it has resolved counts for both events, so it is one ability.
    let shared = read_w30(
        "Name:Attic Watcher\nManaCost:1 W B\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Enchantment.YouCtrl | TriggerZones$ Battlefield | Execute$ D\n\
         T:Mode$ FullyUnlock | ValidCard$ Card.Room | ValidPlayer$ You | Secondary$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1 | ConditionCheckSVar$ R | ConditionSVarCompare$ EQ2\n\
         SVar:R:Count$ResolvedThisTurn",
    );
    assert_eq!(shared.abilities.len(), 1, "{:?}", shared.abilities);
    assert!(
        shared.abilities[0].contains("Trigger::AnyOf(&[Trigger::EntersBattlefield(")
            && shared.abilities[0]
                .contains(", Trigger::RoomFullyUnlocked { who: PlayerRel::You }]), &[Effect::IfResolvedTimesThisTurn { times: 2,"),
        "{:?}",
        shared.abilities
    );

    for bad in [
        "Name:BadUnlockCard\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ FullyUnlock | ValidCard$ Creature | ValidPlayer$ You | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadUnlockWho\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ FullyUnlock | ValidCard$ Card.Room | ValidPlayer$ ActivePlayer | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused_w30(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn surveil_triggers_first_time_amount_and_graveyard_self() {
    let spybug = read_w30(
        "Name:Spybug Proxy\nManaCost:U B\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Surveil | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigGrow\n\
         SVar:TrigGrow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X\n\
         SVar:X:TriggerCount$SurveilNum",
    );
    assert!(
        spybug.abilities[0]
            .contains("Trigger::Surveilled { who: PlayerRel::You, first_this_turn: false }")
            && spybug.abilities[0].contains("Amount::EventAmount"),
        "{:?}",
        spybug.abilities
    );

    let first_only = read_w30(
        "Name:First Surveil Proxy\nManaCost:1 U\nTypes:Creature\nPT:1/2\n\
         T:Mode$ Surveil | ValidPlayer$ You | FirstTime$ True | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        first_only.abilities[0]
            .contains("Trigger::Surveilled { who: PlayerRel::You, first_this_turn: true }"),
        "{:?}",
        first_only.abilities
    );

    let gy_surveil = read_w30(
        "Name:Operative Proxy\nManaCost:1 B B\nTypes:Creature Vampire\nPT:3/1\n\
         T:Mode$ Surveil | ValidPlayer$ You | TriggerZones$ Graveyard | IsPresent$ Card.StrictlySelf | PresentZone$ Graveyard | PresentPlayer$ You | Execute$ TrigReturn\n\
         SVar:TrigReturn:AB$ ChangeZone | Cost$ PayLife<3> | Defined$ Self | Origin$ Graveyard | Destination$ Hand",
    );
    assert!(
        gy_surveil.abilities[0]
            .contains("Trigger::Surveilled { who: PlayerRel::You, first_this_turn: false }")
            && gy_surveil.abilities[0].contains("zone = TriggerZone::Graveyard")
            && gy_surveil.abilities[0]
                .contains("Condition::SourceMatches(&Filter::InZone(ZoneRef::Graveyard))"),
        "{:?}",
        gy_surveil.abilities
    );

    for bad in [
        "Name:BadSurveilFirst\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Surveil | ValidPlayer$ You | FirstTime$ Twice | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadSurveilWho\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Surveil | ValidPlayer$ ActivePlayer | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadSharedOncePerTurn\nManaCost:3 W W\nTypes:Creature\nPT:4/4\n\
         T:Mode$ Scry | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ D | ActivationLimit$ 2\n\
         T:Mode$ Surveil | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ D | ActivationLimit$ 1 | Secondary$ True\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1",
    ] {
        assert!(refused_w30(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn ingest_keyword_and_static_grant() {
    let drone =
        read_w30("Name:Drone Proxy\nManaCost:1 B\nTypes:Creature Eldrazi\nPT:2/2\nK:Ingest");
    assert!(drone.keywords.iter().any(|k| k == "KeywordSet::INGEST"));
    assert!(
        drone.abilities[0].contains("Trigger::DealsCombatDamageToPlayer(&Filter::This)")
            && drone.abilities[0].contains(
                "Effect::ExileTop { who: PlayerRel::DamagedPlayer, count: Amount::Fixed(1) }"
            ),
        "{:?}",
        drone.abilities
    );

    let guide = read_w30(
        "Name:Ingest Lord Proxy\nManaCost:2 U\nTypes:Creature Eldrazi\nPT:3/2\nK:Ingest\n\
         S:Mode$ Continuous | Affected$ Creature.Eldrazi+YouCtrl | AddKeyword$ Ingest",
    );
    assert!(
        guide
            .abilities
            .iter()
            .any(|a| a.contains("Modifier::AddKeyword(KeywordSet::INGEST)"))
            && guide
                .abilities
                .iter()
                .any(|a| a.contains("Modifier::GrantTriggered {")),
        "{:?}",
        guide.abilities
    );

    assert!(refused_w30(
        "Name:BadSpellIngest\nManaCost:B\nTypes:Instant\nK:Ingest\nA:SP$ Draw | NumCards$ 1"
    ));
}
