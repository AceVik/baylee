use super::*;

mod affected_defined;
mod alternative_costs;
mod animation_rules;
mod archon_kismet;
mod as_printed;
mod attachments;
mod blocks_and_conditions;
mod captured_loop;
mod cast_and_attack;
mod choices_players;
mod costs_and_refusals;
mod costs_hexproof_counters;
mod counters;
mod creature_type;
mod cycling;
mod damage_to_players_and_toxic;
mod delve;
mod diagnose;
mod dig;
mod divided_damage;
mod dredge;
mod earlier_step;
mod effects;
mod event_modes;
mod exile_event_card;
mod exile_trig_and_dig_hand;
mod filter_bindings;
mod filter_words;
mod first_matching_spell;
mod flip_omen_set_state_meld;
mod goal_mem_slice_a;
mod granted_emerge;
mod granted_trigger_body;
mod greatest_power;
mod greatest_toughness;
mod hand_and_draw;
mod hand_written_sentences;
mod has_dealt_damage;
mod imprison;
mod kicker;
mod lane_carried_count;
mod lane_effects;
mod lane_effects2;
mod lane_exiled_tops;
mod lane_faults;
mod lane_filter;
mod lane_filters;
mod lane_mixed2;
mod lane_newsets;
mod lane_reflexive;
mod lane_related;
mod lane_shield;
mod lane_static;
mod lane_static_rules;
mod lane_targets;
mod lane_triggers;
mod lane_triggers2;
mod lane_values;
mod lane_whole;
mod lane_zones;
mod lane_zones2;
mod lane_zones2_finds;
mod lane_zones2_kept;
mod lane_zones_b;
mod linked_steps;
mod mana_from_spent;
mod name_spelling;
mod names;
mod noncombat_damage;
mod numeric_conditions;
mod offered_search;
mod paid_x;
mod planes;
mod player_count;
mod prevention_rules;
mod printed;
mod printed_creature;
mod probe;
mod promo_defects_w1w2;
mod put_into_graveyard;
mod reader_unlocks;
mod reading;
mod remembered_controller;
mod respellings;
mod saga_ward_convoke;
mod several_players;
mod stack_targets;
mod static_supertypes;
mod target_count;
mod target_damage;
mod teamwork;
mod tiered;
mod tokens_and_zones;
mod total_counters;
mod trigger_limits;
mod unended_gains;
mod vocabulary;
mod wave16a;
mod wave16b;
mod wave16c;
mod wave17a;
mod wave17b;
mod wave17c;
mod wave18a;
mod wave18b;
mod wave18c;
mod wave24a;
mod wave24b;
mod wave24c;
mod wave24d;
mod wave24e;
mod wave25a;
mod wave25b;
mod wave25c;
mod wave26a;
mod wave26b;
mod wave26c;
mod wave26d;
mod wave26e;
mod wave26f;
mod wave26g;
mod wave26h;
mod wave27a;
mod wave27b;
mod wave27c;
mod wave27d;
mod wave27e;
mod wave28_dice_text;
mod wave28a;
mod wave28b;
mod wave28c;
mod wave28d;
mod wave29_becomes_target;
mod wave29_damage_counters;
mod wave29_effects;
mod wave29_modal_mana;
mod wave29_top;
mod wave29_zones;
mod wave29a;
mod wave29b;
mod wave29c;
mod wave29d;
mod wave2_zones;
mod wave30_mech;
mod wave30_top;
mod wave30_triggers_statics;
mod wave30a;
mod wave30b;
mod wave30c;
mod wave30d;
mod when_you_do;
mod whose_card;
mod zone_grants;
mod zones_and_remembered;

fn cats() -> SubtypeCatalogs {
    let mut c = SubtypeCatalogs {
        creature: vec!["Goblin".into(), "Wizard".into()],
        // The Clue is here because a token's own type line is read
        // against this catalog, and investigating reaches one.
        artifact: vec!["Clue".into()],
        land: vec!["Forest".into(), "Island".into(), "Mountain".into()],
        ..SubtypeCatalogs::default()
    };
    c.normalize();
    c
}

#[track_caller]
fn read(text: &str) -> CardBody {
    let parsed = parse(text);
    transcode(&parsed, &cats(), None).unwrap_or_else(|| {
        panic!(
            "should be read in full, refused: {:?}",
            refusal_reason(&parsed, &cats(), None)
        )
    })
}

fn refused(text: &str) -> bool {
    transcode(&parse(text), &cats(), None).is_none()
}

/// The three token scripts the `Token` tests below read against, in the
/// reference's own shape. Held rather than read off disk: the corpus is
/// not vendored, so a test that needed a checkout is a test CI skips.
fn tokens() -> TokenLookup {
    TokenLookup::held(&[
        (
            "r_1_1_goblin",
            "Name:Goblin\nTypes:Creature Goblin\nColors:red\nPT:1/1",
        ),
        (
            "u_1_1_wizard_flying",
            "Name:Wizard\nTypes:Creature Wizard\nColors:blue\nPT:1/1\nK:Flying",
        ),
        // A token that carries an ability, which is what 190 of the
        // reference's 852 token scripts do: the definition names it, and
        // the constant does not — two Goblins that differ only there are
        // one name.
        (
            "r_1_1_goblin_sac",
            "Name:Goblin\nTypes:Creature Goblin\nColors:red\nPT:1/1\n\
             A:AB$ Mana | Cost$ T Sac<1/CARDNAME/this token> | Produced$ Any",
        ),
        // And one whose ability makes a token, which is the shape
        // [`crate::tokengen`] refuses: it hands the transcoder no
        // lookup, so a token cannot read another token into existence.
        (
            "r_1_1_goblin_maker",
            "Name:Goblin\nTypes:Creature Goblin\nColors:red\nPT:1/1\n\
             A:AB$ Token | Cost$ T | TokenScript$ r_1_1_goblin | TokenOwner$ You",
        ),
        // The Clue, in the reference's own shape, because CR 701.16a
        // makes it the whole definition of investigating and the rule
        // reaches it through this same lookup.
        (
            CLUE_TOKEN_SCRIPT,
            "Name:Clue Token\nTypes:Artifact Clue\n\
             A:AB$ Draw | Cost$ 2 Sac<1/CARDNAME/this token> | NumCards$ 1",
        ),
    ])
}

fn read_with_tokens(text: &str) -> CardBody {
    transcode(&parse(text), &cats(), Some(&tokens())).expect("should be read in full")
}

fn refused_with_tokens(text: &str) -> bool {
    transcode(&parse(text), &cats(), Some(&tokens())).is_none()
}

fn filter(valid: &str) -> String {
    let script = CardScript::default();
    let cats = cats();
    let tx = Tx::new(&script, &cats, None);
    tx.filter_expr(valid).expect("the valid-string is read")
}

#[test]
fn song_reader_requires_whole_immediate_continuation_and_layer_cohort() {
    let active = "S:Mode$ Continuous | Affected$ Artifact.nonCreature | SetPower$ AffectedX | SetToughness$ AffectedX | AddType$ Artifact & Creature | RemoveCardTypes$ True | RemoveAllAbilities$ True";
    let script = format!(
        "Name:X\nTypes:Enchantment\n{active}\nT:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ Continue | Static$ True\nSVar:Continue:DB$ Effect | StaticAbilities$ Animate\nSVar:Animate:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ Artifact.nonCreature | SetPower$ AffectedX | SetToughness$ AffectedX | AddType$ Creature | RemoveAllAbilities$ True\nSVar:AffectedX:Count$CardManaCost"
    );
    let body = read(&script);
    assert_eq!(body.abilities.len(), 1);
    assert!(
        body.abilities[0]
            .contains("AnimateNoncreatureArtifactWithoutAbilitiesUntilEndOfTurnAfterDeparture")
    );
    assert!(!body.abilities[0].contains("triggered!"));
    assert!(
        refused(&format!(
            "Name:X\nTypes:Enchantment\n{active}\nSVar:AffectedX:Count$CardManaCost"
        )),
        "missing continuation may not claim half card"
    );
    for (from, to) in [
        ("Static$ True", "Static$ False"),
        ("Destination$ Any", "Destination$ Graveyard"),
        ("Count$CardManaCost", "Count$CardPower"),
        ("RemoveAllAbilities$ True", "RemoveAllAbilities$ False"),
        ("AffectedZone$ Battlefield", "AffectedZone$ Graveyard"),
    ] {
        assert!(refused(&script.replace(from, to)), "{to}");
    }
    assert!(refused(&script.replace(
        "DB$ Effect | StaticAbilities$ Animate",
        "DB$ Effect | StaticAbilities$ Animate | Duration$ Permanent"
    )));
}
