//! The rows of answers: payment, damage, sources, retargeting.

#[allow(clippy::wildcard_imports)] // the tests' shared fixtures
use super::*;

#[test]
fn temporary_payment_presenter_fits_at_960_and_1280_with_every_control() {
    use baylee_core::ids::{DamageSourceRef, GrantedActionId};
    use baylee_engine::choice::{GrantedActionKind, GrantedActionOffer, LegalActions, Pending};
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    view.owed = Some(baylee_core::mana::ManaPayment::Fixed(
        baylee_core::mana::ManaCost::parse("{1}{R}"),
    ));
    let mut duel = Duel::default();
    duel.receive_view(view);
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::new(LegalActions {
            can_pass: true,
            granted_actions: vec![GrantedActionOffer {
                id: GrantedActionId::new(4),
                source: DamageSourceRef {
                    object: ObjectId::new(3, 0),
                    version: 2,
                },
                ability: None,
                timing: baylee_cards_dsl::SpecialActionTiming::ManaAbility,
                cost: baylee_cards_dsl::SpecialActionCost::Life(1),
                effect: GrantedActionKind::AddMana {
                    color: baylee_core::mana::ManaColor::Colorless,
                    amount: 1,
                },
            }],
            ..LegalActions::default()
        }),
    });
    let texts = crate::cardtext::CardTexts::default();
    let prefs = crate::prefs::Prefs::default();
    for lang in [Lang::De, Lang::En] {
        let sentence = shelf_headline(&duel, lang, &texts).unwrap();
        assert_eq!(sentence, Phrase::GrantedPaymentHint.text(lang));
        // A window is answered on the pay row alone: the engine's own
        // answers row stands empty under it.
        assert!(answers_for(&duel, lang, false, false, false).is_empty());
        let row = PayRow::of(&duel, lang).expect("a window is a payment");
        assert_eq!(row.primary, Says::Answer(PromptAction::Confirm));
        assert!(row.granted, "the granted actions stand beside Pay");
        // A payment window is paid or declined; skipping the turn is no
        // answer to it (no standing order passes one).
        assert_eq!(
            row.out.0,
            Says::Command(super::super::MenuAction::DeclinePayment)
        );
        let answers = [(row.primary, String::new())];
        let caps = keys_for(&prefs, &answers, false, false);
        let caps_w = caps.iter().flatten().map(|c| cap_width(c) + CAP_GAP).sum();
        let mid = mid_width(Some(&sentence), Clock::None, &[], &[]) + row.width(false, lang);
        for width in [960, 1280] {
            // At 960, which only a browser's window still is, without the
            // chat's door.
            let (left, right) = both_ends(width, Controls::default(), width > 960);
            let layout = baylee_client_core::ledge::arrange(
                width as f32,
                baylee_client_core::ledge::Columns { left, mid, right },
                caps_w,
            );
            assert_ne!(
                layout.density,
                baylee_client_core::ledge::Density::Split,
                "{lang:?} at {width}"
            );
        }
    }
}

#[test]
fn damage_row_selection_rebuilds_confirm_without_a_new_board_snapshot() {
    use baylee_engine::choice::{DamageChoiceId, DamageEffectKind, DamageEffectOption, Pending};
    let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let me = view.seat;
    let offer = |step| Pending::ChooseDamageEffect {
        player: me,
        choice: DamageChoiceId { batch: 7, step },
        damage: vec![],
        options: vec![DamageEffectOption {
            id: 91,
            source: None,
            ability: None,
            controller: me,
            kind: DamageEffectKind::Protection,
            parts: vec![],
        }],
    };
    let mut app = App::new();
    app.insert_resource(Duel {
        view: Some(view),
        interaction: Some(baylee_client_core::Interaction::new(offer(1), me)),
        ..Duel::default()
    });
    app.insert_resource(UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    });
    app.init_resource::<LedgeRevision>()
        .init_resource::<LedgeLayout>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::cardtext::CardTexts>()
        .add_systems(Update, sync_ledge);
    app.world_mut().spawn((LedgeShelf, Node::default()));
    app.update();
    assert!(damage_confirm_ids(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<Duel>()
        .interaction
        .as_mut()
        .unwrap()
        .choose_index(0);
    app.update();
    assert_eq!(
        damage_confirm_ids(&mut app),
        vec![Some(baylee_client_core::interaction::DecisionId::Damage(
            DamageChoiceId { batch: 7, step: 1 }
        ))]
    );
    app.world_mut().resource_mut::<Duel>().interaction =
        Some(baylee_client_core::Interaction::new(offer(2), me));
    app.update();
    assert!(damage_confirm_ids(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<Duel>()
        .interaction
        .as_mut()
        .unwrap()
        .choose_index(0);
    app.update();
    assert_eq!(
        damage_confirm_ids(&mut app),
        vec![Some(baylee_client_core::interaction::DecisionId::Damage(
            DamageChoiceId { batch: 7, step: 2 }
        ))]
    );
}

#[test]
fn source_row_selection_rebuilds_confirm_without_a_new_board_snapshot() {
    use baylee_core::ids::{DamageSourceRef, ObjectId, SourceChoiceId};
    use baylee_engine::choice::Pending;
    let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let me = view.seat;
    let offer = |step| Pending::ChooseDamageSource {
        player: me,
        choice: SourceChoiceId::new(step),
        options: vec![DamageSourceRef {
            object: ObjectId::new(9, 0),
            version: 1,
        }],
    };
    let mut app = App::new();
    app.insert_resource(Duel {
        view: Some(view),
        interaction: Some(baylee_client_core::Interaction::new(offer(1), me)),
        ..Duel::default()
    });
    app.insert_resource(UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    });
    app.init_resource::<LedgeRevision>()
        .init_resource::<LedgeLayout>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::cardtext::CardTexts>()
        .add_systems(Update, sync_ledge);
    app.world_mut().spawn((LedgeShelf, Node::default()));
    app.update();
    assert!(damage_confirm_ids(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<Duel>()
        .interaction
        .as_mut()
        .unwrap()
        .choose_index(0);
    app.update();
    assert_eq!(
        damage_confirm_ids(&mut app),
        vec![Some(baylee_client_core::interaction::DecisionId::Source(
            SourceChoiceId::new(1)
        ))]
    );
    app.world_mut().resource_mut::<Duel>().interaction =
        Some(baylee_client_core::Interaction::new(offer(2), me));
    app.update();
    assert!(damage_confirm_ids(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<Duel>()
        .interaction
        .as_mut()
        .unwrap()
        .choose_index(0);
    app.update();
    assert_eq!(
        damage_confirm_ids(&mut app),
        vec![Some(baylee_client_core::interaction::DecisionId::Source(
            SourceChoiceId::new(2)
        ))]
    );
}

#[test]
fn retarget_confirmation_rebuilds_when_only_the_original_version_changes() {
    use baylee_core::ids::{DamageSourceRef, ObjectId, TargetRef};
    use baylee_engine::choice::{Pending, TargetPrompt};
    let view = baylee_client_core::test_support::ViewBuilder::new(2)
        .with_battlefield(
            0,
            [baylee_client_core::test_support::token(9, 0, "Bear", 2, 2)],
        )
        .build();
    let me = view.seat;
    let offer = |version| Pending::ChooseTargets {
        player: me,
        options: vec![ObjectId::new(9, 0)],
        player_options: vec![],
        min: 0,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: TargetRef::Object(DamageSourceRef {
                object: ObjectId::new(9, 0),
                version,
            }),
            index: 0,
            of: 1,
        },
    };
    let mut app = App::new();
    app.insert_resource(Duel {
        view: Some(view),
        interaction: Some(baylee_client_core::Interaction::new(offer(1), me)),
        ..Duel::default()
    });
    app.insert_resource(UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    });
    app.init_resource::<LedgeRevision>()
        .init_resource::<LedgeLayout>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::cardtext::CardTexts>()
        .add_systems(Update, sync_ledge);
    app.world_mut().spawn((LedgeShelf, Node::default()));
    app.update();
    let duel = app.world().resource::<Duel>();
    let text = shelf_headline(duel, Lang::De, &crate::cardtext::CardTexts::default()).unwrap();
    assert_eq!(
        text,
        Phrase::RetargetKeepOrChange.fill(Lang::De, &["1", "1"])
    );
    let answers = answers_for(duel, Lang::De, false, false, false);
    let caps = keys_for(
        app.world().resource::<crate::prefs::Prefs>(),
        &answers,
        false,
        false,
    );
    let width = mid_width(Some(&text), Clock::None, &answers, &caps);
    let (left, right) = both_ends(960, Controls::default(), true);
    assert!(
        width + left + right < 960.0,
        "Retarget question and confirmation must fit beside both toolbars: {width}"
    );
    let old = damage_confirm_ids(&mut app);
    assert_eq!(old.len(), 1);
    app.world_mut()
        .resource_mut::<Duel>()
        .receive_choice(offer(3));
    app.update();
    let new = damage_confirm_ids(&mut app);
    assert_eq!(new.len(), 1);
    assert_ne!(old, new);
    assert_eq!(
        new[0],
        app.world()
            .resource::<Duel>()
            .interaction
            .as_ref()
            .unwrap()
            .decision_id()
    );
}

fn damage_confirm_ids(app: &mut App) -> Vec<Option<baylee_client_core::interaction::DecisionId>> {
    let mut query = app.world_mut().query::<&PromptButton>();
    query
        .iter(app.world())
        .filter(|button| button.action == PromptAction::Confirm)
        .map(|button| button.decision_id)
        .collect()
}

#[test]
fn retarget_confirmation_names_keeping_or_changing_the_target() {
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{Pending, TargetPrompt};
    let me = PlayerId::new(0);
    let target = ObjectId::new(1, 0);
    let mut duel = Duel {
        interaction: Some(baylee_client_core::Interaction::new(
            Pending::ChooseTargets {
                player: me,
                options: vec![target],
                player_options: vec![PlayerId::new(1)],
                min: 0,
                max: 1,
                reason: TargetPrompt::Retarget {
                    current: baylee_engine::choice::TargetRef::Player(me),
                    index: 0,
                    of: 1,
                },
            },
            me,
        )),
        ..Duel::default()
    };
    for lang in [Lang::En, Lang::De] {
        assert_eq!(
            confirmation_row(&duel, lang)[0].1,
            Phrase::KeepCurrentTarget.text(lang)
        );
    }
    duel.interaction.as_mut().unwrap().toggle(target);
    assert_eq!(confirmation_row(&duel, Lang::En)[0].1, "Change target");
    duel.interaction.as_mut().unwrap().toggle(target);
    duel.interaction
        .as_mut()
        .unwrap()
        .toggle_player(PlayerId::new(1));
    assert_eq!(confirmation_row(&duel, Lang::De)[0].1, "Ziel ändern");
}

#[test]
fn payment_questions_draw_symbols_in_the_mana_font_and_keep_asides_quiet() {
    let mut app = App::new();
    let mut assets = Assets::<Font>::default();
    let mana = assets.add(Font::from_bytes(
        include_bytes!("../../../../../baylee-client/assets/fonts/mana.ttf").to_vec(),
    ));
    let fonts = UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: mana.clone(),
        signs: Handle::default(),
    };
    sentence(
        &mut app.world_mut().commands(),
        &fonts,
        "Pay {X}{B} ({T}: add {B})?",
        SENTENCE_PT,
        palette::DIALOG_INK,
    );
    app.world_mut().flush();
    let mut text = app.world_mut().query::<(&Text, &TextFont, &TextColor)>();
    let mut marks = Vec::new();
    let mut aside = false;
    for (words, font, color) in text.iter(app.world()) {
        assert!(
            !words.0.contains('{'),
            "printed symbols cannot remain prose"
        );
        if font.font == bevy::text::FontSource::Handle(mana.clone()) {
            marks.push(words.0.clone());
        }
        if words.0.contains("add") {
            aside = true;
            assert_eq!(color.0, palette::LEDGE_SOFT);
        }
    }
    assert_eq!(
        marks.len(),
        4,
        "X, black, tap and black are all font glyphs"
    );
    assert!(aside, "the parenthesized payment hint remains visible");
}

/// A copy's new-target question, `index` of `of`, asked of seat 0 on a view.
fn retarget_duel(min: u32, index: u32, of: u32) -> Duel {
    use baylee_core::ids::{DamageSourceRef, TargetRef};
    use baylee_engine::choice::{Pending, TargetPrompt};
    let view = baylee_client_core::test_support::ViewBuilder::new(2)
        .with_battlefield(
            0,
            [baylee_client_core::test_support::token(9, 0, "Bear", 2, 2)],
        )
        .build();
    let me = view.seat;
    let pending = Pending::ChooseTargets {
        player: me,
        options: vec![ObjectId::new(9, 0)],
        player_options: vec![],
        min,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: TargetRef::Object(DamageSourceRef {
                object: ObjectId::new(9, 0),
                version: 1,
            }),
            index,
            of,
        },
    };
    Duel {
        view: Some(view),
        interaction: Some(baylee_client_core::Interaction::new(pending, me)),
        ..Duel::default()
    }
}

/// The shelf names which of how many targets is asked, and says whether it
/// may be kept: "keep it, or choose a new one" where the engine's `min` is 0,
/// "choose a new one" where it is above 0 (report 10). Red on the old fixed
/// "Choose a new target" for both.
#[test]
fn a_copys_target_question_says_which_of_how_many_and_whether_it_may_be_kept() {
    let texts = crate::cardtext::CardTexts::default();
    for lang in [Lang::En, Lang::De] {
        let may_keep = shelf_headline(&retarget_duel(0, 2, 10), lang, &texts).unwrap();
        assert_eq!(
            may_keep,
            Phrase::RetargetKeepOrChange.fill(lang, &["3", "10"]),
            "{lang:?}: a keepable target says 3 of 10 and offers keeping"
        );
        let must = shelf_headline(&retarget_duel(1, 2, 10), lang, &texts).unwrap();
        assert_eq!(
            must,
            Phrase::RetargetMustChange.fill(lang, &["3", "10"]),
            "{lang:?}: a target that may not be kept says only to choose a new one"
        );
        assert_ne!(
            may_keep, must,
            "{lang:?}: the two questions read differently"
        );
    }
    assert_eq!(
        shelf_headline(&retarget_duel(0, 2, 10), Lang::En, &texts).unwrap(),
        "Target 3 of 10: keep it, or choose a new one"
    );
}

/// "Keep all remaining (n)" stands beside the confirmation exactly where
/// `KeepTargets::offered` says: a keepable question with more after it. It
/// counts this one and the rest. Red on the old row, which never had it.
#[test]
fn keep_all_remaining_stands_beside_the_confirmation_only_where_more_follow() {
    let keep = Says::Answer(PromptAction::KeepTargets);
    let has = |duel: &Duel| {
        confirmation_row(duel, Lang::En)
            .into_iter()
            .find(|(says, _)| *says == keep)
    };
    let duel = retarget_duel(0, 0, 3);
    assert_eq!(
        has(&duel),
        Some((keep, "Keep all remaining (3)".to_string())),
        "the first of three offers keeping all three"
    );
    assert_eq!(
        has(&retarget_duel(0, 1, 3)).map(|(_, text)| text),
        Some("Keep all remaining (2)".to_string()),
        "the middle one counts itself and the last"
    );
    assert!(
        has(&retarget_duel(0, 2, 3)).is_none(),
        "the last target has nothing after it to keep"
    );
    assert!(
        has(&retarget_duel(1, 0, 3)).is_none(),
        "a question that must be changed offers no keeping"
    );
    let all = answers_for(&duel, Lang::En, false, false, false);
    assert!(
        all.iter()
            .any(|(says, _)| *says == Says::Answer(PromptAction::Confirm)),
        "the confirmation stays beside it"
    );
    assert!(
        all.iter().any(|(says, _)| *says == keep),
        "answers_for carries the button the confirmation row builds"
    );
}

/// #25: "Keep for all copies" stands beside the confirmation on a storm
/// copy's question (Brain Freeze #10, its trigger #11, the copy #12 on top),
/// in both languages, beside "Keep current target"; not on a copy no
/// trigger of the copied spell is making, and not where the copy must
/// change.
#[test]
fn keep_for_all_copies_stands_beside_the_confirmation_on_a_storms_copy() {
    use baylee_client_core::test_support::token;
    use baylee_view::StackItem;
    let storm = |min| {
        let mut duel = retarget_duel(min, 0, 1);
        let freeze = |slot| {
            let mut spell = token(slot, 0, "Brain Freeze", 0, 0);
            spell.rules = Some(baylee_view::RulesFace {
                card: baylee_core::ids::CardIndex::new(77),
                face: 0,
            });
            spell.stack_item = Some(StackItem::Spell);
            spell
        };
        let mut trigger = token(11, 0, "Brain Freeze", 0, 0);
        trigger.stack_item = Some(StackItem::Ability {
            source: ObjectId::new(10, 0),
            ability: None,
            text: None,
            rules: None,
            token: None,
        });
        let view = duel.view.as_mut().expect("a view");
        view.stack = vec![freeze(10), trigger, freeze(12)];
        view.targeting = Some(baylee_view::TargetingContext {
            source: freeze(10),
            text: None,
            whole_spell: true,
            second: false,
            batch_count: 0,
            side: None,
        });
        duel
    };
    let copies = Says::Answer(PromptAction::KeepCopies);
    let has = |duel: &Duel, lang| {
        confirmation_row(duel, lang)
            .into_iter()
            .find(|(says, _)| *says == copies)
            .map(|(_, text)| text)
    };
    assert_eq!(
        has(&storm(0), Lang::En).as_deref(),
        Some("Keep for all copies")
    );
    assert_eq!(
        has(&storm(0), Lang::De).as_deref(),
        Some("Für alle Kopien behalten")
    );
    assert!(
        confirmation_row(&storm(0), Lang::En)
            .iter()
            .any(|(says, text)| *says == Says::Answer(PromptAction::Confirm)
                && text == "Keep current target"),
        "the one-copy answer stays beside it"
    );
    assert!(
        has(&storm(1), Lang::En).is_none(),
        "a copy that must change offers no keeping"
    );
    assert!(
        has(&retarget_duel(0, 0, 1), Lang::En).is_none(),
        "no trigger of the copied spell under it: no batch"
    );
}

#[test]
fn auto_damage_button_is_only_offered_for_combat_shares() {
    use baylee_engine::choice::{NumberPrompt, Pending};
    let me = baylee_core::ids::PlayerId::new(0);
    for (reason, offered) in [
        (NumberPrompt::X, false),
        (
            NumberPrompt::CombatDamage {
                source: baylee_core::ids::ObjectId::new(1, 0),
                recipient: baylee_core::ids::ObjectId::new(2, 0),
                index: 1,
                of: 4,
                left: 5,
                lethal: None,
            },
            true,
        ),
    ] {
        let duel = Duel {
            interaction: Some(baylee_client_core::Interaction::new(
                Pending::ChooseNumber {
                    player: me,
                    min: 0,
                    max: 5,
                    reason,
                },
                me,
            )),
            ..Duel::default()
        };
        let answers = answers_for(&duel, Lang::De, false, false, false);
        assert_eq!(
            answers
                .iter()
                .any(|(a, _)| *a == Says::Answer(PromptAction::AutoDamage)),
            offered
        );
        assert!(
            answers
                .iter()
                .any(|(a, _)| *a == Says::Answer(PromptAction::Confirm))
        );
    }
}

/// A cast the view names (CR 734) adds "Cancel cast" as the last answer,
/// capped with `Esc`, to its target question and its payment window alike;
/// the same questions with no cast named offer no such answer.
#[test]
fn a_named_cast_offers_its_cancel_and_nothing_else_does() {
    use baylee_engine::choice::{LegalActions, Pending, TargetPrompt};
    let questions = [
        Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![ObjectId::new(30, 0)],
            player_options: Vec::new(),
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::new(LegalActions {
                can_pass: true,
                ..LegalActions::default()
            }),
        },
    ];
    let prefs = crate::prefs::Prefs::default();
    for pending in questions {
        for named in [true, false] {
            let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
            view.owed = Some(baylee_core::mana::ManaPayment::Fixed(
                baylee_core::mana::ManaCost::parse("{1}{R}"),
            ));
            view.casting = named.then_some(ObjectId::new(90, 0));
            let mut duel = Duel::default();
            duel.receive_view(view);
            duel.receive_choice(pending.clone());
            let answers = answers_for(&duel, Lang::En, false, false, false);
            let at = answers
                .iter()
                .position(|(says, _)| *says == Says::Command(super::super::MenuAction::CancelCast));
            if named {
                assert_eq!(at, Some(answers.len() - 1), "last: {answers:?}");
                assert_eq!(answers[answers.len() - 1].1, "Cancel cast");
                let caps = keys_for(&prefs, &answers, false, false);
                assert!(caps[answers.len() - 1].is_some(), "with Esc's cap");
            } else {
                assert_eq!(at, None, "{answers:?}");
            }
        }
    }
}

/// A question asked of a player this seat controls (CR 724.5) names that
/// player and then asks it, "For Seat 1: Your move", and it is their move
/// on their own turn; this seat's own question in that turn is its own.
#[test]
fn a_controlled_players_question_is_named_for_them() {
    use baylee_engine::choice::{LegalActions, Pending};
    let view = baylee_client_core::test_support::ViewBuilder::new(2)
        .controlling(1, vec![])
        .build();
    let mut duel = Duel::default();
    duel.receive_view(view.clone());
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(1),
        legal: Box::new(LegalActions {
            can_pass: true,
            ..LegalActions::default()
        }),
    });
    let texts = crate::cardtext::CardTexts::default();
    let who = baylee_client_core::i18n::seat_name(Lang::En, None, PlayerId::new(1));
    let question = Phrase::YourMove.text(Lang::En);
    assert_eq!(
        shelf_headline(&duel, Lang::En, &texts).unwrap(),
        Phrase::ForPlayer.fill(Lang::En, &[&who, question]),
    );
    let who_de = baylee_client_core::i18n::seat_name(Lang::De, None, PlayerId::new(1));
    assert!(
        shelf_headline(&duel, Lang::De, &texts)
            .unwrap()
            .starts_with(&format!("Für {who_de}:"))
    );

    let mut mine = view;
    mine.decision_player = Some(mine.seat);
    duel.receive_view(mine);
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::new(LegalActions {
            can_pass: true,
            ..LegalActions::default()
        }),
    });
    assert_eq!(
        shelf_headline(&duel, Lang::En, &texts).unwrap(),
        Phrase::YouMayRespond.text(Lang::En),
        "my own priority on their turn is a response, named for nobody"
    );
}

/// A reveal land's question says what showing a card is for, and shows
/// nothing on the confirm key until a card is picked: that key is the one
/// that passes, and it brought a Necroblossom Snarl in tapped without its
/// player ever reading the question.
#[test]
fn a_reveal_land_asks_in_words_and_declines_with_a_button_of_its_own() {
    use baylee_engine::choice::{ChoicePrompt, Pending};
    let mut duel = Duel::default();
    duel.receive_view(baylee_client_core::test_support::ViewBuilder::new(2).build());
    let card = ObjectId::new(40, 0);
    duel.receive_choice(Pending::ChooseCards {
        player: PlayerId::new(0),
        options: vec![card],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::RevealOrEnterTapped,
        total: None,
    });
    let texts = crate::cardtext::CardTexts::default();
    for lang in Lang::ALL {
        assert_eq!(
            shelf_headline(&duel, lang, &texts).unwrap(),
            Phrase::RevealToEnterUntapped.text(lang)
        );
    }
    let nothing = (
        Says::Answer(PromptAction::No),
        Phrase::RevealNothing.text(Lang::En).to_string(),
    );
    assert_eq!(
        answers_for(&duel, Lang::En, false, false, false),
        vec![nothing.clone()]
    );
    duel.interaction.as_mut().unwrap().toggle(card);
    let row = answers_for(&duel, Lang::En, false, false, false);
    assert_eq!(row[0].0, Says::Answer(PromptAction::Confirm));
    assert_eq!(row[1..], [nothing]);

    // Every other "you may" about cards is answered on the same row.
    duel.receive_choice(Pending::ChooseCards {
        player: PlayerId::new(0),
        options: vec![card],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Discard,
        total: None,
    });
    let none = (
        Says::Answer(PromptAction::No),
        Phrase::BrowseNone.text(Lang::En).to_string(),
    );
    assert_eq!(
        answers_for(&duel, Lang::En, false, false, false),
        vec![none.clone()]
    );
    duel.interaction.as_mut().unwrap().toggle(card);
    let row = answers_for(&duel, Lang::En, false, false, false);
    assert_eq!(row[0].0, Says::Answer(PromptAction::Confirm));
    assert_eq!(row[1..], [none]);
}

/// With a controller in hand an answer wears the button that gives it, on the
/// side the player confirms on, and none where the ring has to go to it.
#[test]
fn an_answer_wears_the_controllers_button() {
    use baylee_client_core::padfamily::PadFamily;
    use baylee_client_core::padmap::{PadButton, Side};
    use baylee_client_core::prefs::Action;
    let family = PadFamily::Letters;
    let sign = |of| Some(baylee_client_kit::glyph::pad::button(of, family).to_string());
    let asked = [
        Some(Action::Confirm),
        Some(Action::Cancel),
        Some(Action::HoldForTurn),
        None,
    ];
    let mut choice = crate::pad::PadChoice::default();
    assert_eq!(
        signs_for((family, choice), asked),
        [sign(PadButton::North), sign(PadButton::East), None, None]
    );
    choice.side = Some(Side::Right);
    assert_eq!(
        signs_for((family, choice), asked)[1],
        sign(PadButton::South),
        "back changes places with accept"
    );
}

/// The sign has no box under it, so on the bright button it is drawn in the
/// ink of the words and not in the button's own colour.
#[test]
fn a_controllers_button_is_seen_on_the_bright_answer() {
    let mut world = World::new();
    let sign = baylee_client_kit::glyph::pad::button(
        baylee_client_core::padmap::PadButton::North,
        baylee_client_core::padfamily::PadFamily::Letters,
    )
    .to_string();
    answer(
        &mut world.commands(),
        &UiFonts::default(),
        "Pass",
        Weight::Candle,
        Some(&sign),
    );
    world.flush();
    let inks: Vec<(String, Color)> = world
        .query::<(&Text, &TextColor)>()
        .iter(&world)
        .map(|(text, ink)| (text.0.clone(), ink.0))
        .collect();
    let (fill, _, words) = Weight::Candle.colours();
    assert!(inks.contains(&(sign, words)), "{inks:?}");
    assert_ne!(fill, words);
}

#[test]
fn a_finger_sized_answer_names_a_controllers_button_and_no_key() {
    let sign = baylee_client_kit::glyph::pad::button(
        baylee_client_core::padmap::PadButton::North,
        baylee_client_core::padfamily::PadFamily::Letters,
    )
    .to_string();
    for (cap, drawn) in [("Space", false), (sign.as_str(), true)] {
        let mut world = World::new();
        let fonts = UiFonts::default();
        Controls::touch(1.0).answer(
            &mut world.commands(),
            &fonts,
            "Pass",
            Weight::Candle,
            Some(cap),
        );
        world.flush();
        let mut texts = world.query::<&Text>();
        assert_eq!(texts.iter(&world).any(|text| text.0 == cap), drawn, "{cap}");
    }
}
