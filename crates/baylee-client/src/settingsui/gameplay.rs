//! Settings › Gameplay (the account's): automation's four rules, where to
//! stop (the rails and their presets), the ability answers the client keeps
//! giving — today's Automation, re-homed (`DESIGN-v5` §12) — and what it
//! remembers about sorting triggers.
//!
//! Both rails stand at once here: every seat bar carries only the row its
//! turn belongs to, and a player arranging stops wants the whole
//! arrangement in front of them.

use baylee_client_core::automation::{RAIL_PHASES, RAIL_ROWS, RailPreset, RailSide, RailStop};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::prefs::AutoRule;
use baylee_client_core::settings_map::Row;
use baylee_client_core::tableview::ManaPayment;
use bevy::prelude::*;

use crate::lobby::{Press, SettingsPress};
use crate::shellkit::controls::{self, Weight};

use baylee_client_core::triggerorder::rule::Reach;

use super::View;
use super::rows::{Out, item};
use super::sections::{index, labels};

/// The section.
pub(crate) fn gameplay(out: &mut Out, view: &View) {
    let lang = out.lang;
    let prefs = view.prefs;
    let mut lines = Vec::new();
    for (i, rule) in AutoRule::ALL.into_iter().enumerate() {
        let toggle = controls::toggle(
            out.commands,
            out.kit,
            rule.get(&prefs.auto),
            (
                Press::Settings(SettingsPress::ToggleAuto(rule)),
                item("automation", i),
            ),
        );
        let line = out.line(
            rule.label().text(lang),
            Some(rule.detail().text(lang)),
            &[toggle],
        );
        lines.push(line);
    }
    out.block(Row::Automation, &lines);

    // The presets above the rails they write: pick a starting point, then
    // correct it by hand. A preset is lit only while the rail still is it.
    let mut lines = Vec::new();
    for (i, preset) in RailPreset::ALL.into_iter().enumerate() {
        let on = prefs.orders.is(preset);
        let use_it = out.button_item(
            "rail-preset",
            i,
            Phrase::UsePreset.text(lang),
            if on {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            Press::Settings(SettingsPress::SetRail(preset)),
        );
        lines.push(out.line(
            preset.label().text(lang),
            Some(preset.detail().text(lang)),
            &[use_it],
        ));
    }
    for side in RailSide::BOTH {
        let (caption, id) = match side {
            RailSide::Mine => (Phrase::YourTurns, "rail-mine"),
            RailSide::Theirs => (Phrase::TheirTurns, "rail-theirs"),
        };
        lines.push(out.words(caption.text(lang), true));
        let mut chips = Vec::new();
        for (i, step) in RAIL_ROWS.into_iter().enumerate() {
            // Lit is a stop, as a marked tile is on the table: the page and
            // the mat say the same thing the same way round (the owner,
            // 12.11.2026, on the marks going under). It was the skipped
            // step that was lit here until then. A hard stop is lit and
            // rimmed red, as its tile is washed red (report 01a23872).
            let press = (
                Press::Settings(SettingsPress::ToggleRail(side, step)),
                item(id, i),
            );
            let name = step.name().text(lang);
            chips.push(match prefs.orders.stop(side, step) {
                RailStop::Hard => controls::hard_chip(out.commands, out.kit, name, press),
                stop => controls::chip(
                    out.commands,
                    out.kit,
                    name,
                    stop == RailStop::Stop,
                    None,
                    false,
                    press,
                ),
            });
        }
        lines.push(by_phase(out, &chips));
    }
    out.block(Row::Stops, &lines);

    super::remembered::answers(out, prefs);
    sorted_triggers(out, view);
    mana_payment(out, view);
}

/// Who proposes the lands a spell taps (this device's).
fn mana_payment(out: &mut Out, view: &View) {
    let lang = out.lang;
    let now = view.settings.map_or_default(|s| s.mana_payment);
    let names = labels(
        lang,
        &[Phrase::ManaPaymentNet, Phrase::ManaPaymentHeuristic],
    );
    let control = out.seg(
        "mana-payment",
        &names,
        index(&ManaPayment::ALL, &now),
        |i| Press::Settings(SettingsPress::ManaPayment(ManaPayment::ALL[i])),
    );
    out.row(Row::ManaPayment, control);
}

/// What the client remembers about sorting triggers.
fn sorted_triggers(out: &mut Out, view: &View) {
    let lang = out.lang;
    let memory = &view.prefs.trigger_order;
    let accept = out.toggle(
        "trigger-order-accept",
        memory.accept_known,
        Press::Settings(SettingsPress::ToggleTriggerAccept),
    );
    let mut lines = vec![out.line(
        Phrase::TriggerOrderAccept.text(lang),
        Some(Phrase::TriggerOrderAcceptDetail.text(lang)),
        &[accept],
    )];
    let note = out.toggle(
        "trigger-order-note",
        !memory.unsaid,
        Press::Settings(SettingsPress::ToggleTriggerNote),
    );
    lines.push(out.line(
        Phrase::TriggerSettingNote.text(lang),
        Some(Phrase::TriggerSettingNoteTip.text(lang)),
        &[note],
    ));
    let skip = out.toggle(
        "trigger-order-skip",
        memory.skip_same,
        Press::Settings(SettingsPress::ToggleTriggerSkip),
    );
    lines.push(out.line(
        Phrase::TriggerSkipSame.text(lang),
        Some(Phrase::TriggerSkipSameTip.text(lang)),
        &[skip],
    ));
    let names = labels(
        lang,
        &[
            Phrase::TriggerReachOnce,
            Phrase::TriggerReachSuggest,
            Phrase::TriggerReachGame,
            Phrase::TriggerReachAlways,
        ],
    );
    let reach = out.seg(
        "trigger-order-reach",
        &names,
        index(&Reach::ALL, &memory.reach),
        |i| Press::Settings(SettingsPress::TriggerReach(Reach::ALL[i])),
    );
    lines.push(out.line(Phrase::TriggerSettingReach.text(lang), None, &[reach]));
    // A game's own rules are no part of the account, and end with it. Over
    // its table they are counted with the others.
    let rules = memory.rules.len() + view.state.settings_view.game_rules.count();
    if memory.is_empty() && rules == 0 {
        lines.push(out.words(Phrase::TriggerOrderNothingKept.text(lang), true));
    } else {
        let forget = out.button(
            "trigger-order-forget",
            Phrase::Reset.text(lang),
            Weight::Secondary,
            Press::Settings(SettingsPress::ForgetTriggerOrders),
        );
        let kept = Phrase::TriggerOrderKept.fill(lang, &[&memory.len().to_string()]);
        let rules =
            (rules > 0).then(|| Phrase::TriggerSettingRules.fill(lang, &[&rules.to_string()]));
        lines.push(out.line(&kept, rules.as_deref(), &[forget]));
    }
    out.block(Row::TriggerOrder, &lines);
}

/// The stops' chips (one per [`RAIL_ROWS`] entry, in its order) stood in
/// the turn's five phases (CR 500.1), the run wrapping between phases: a
/// row never leaves "Cleanup" alone under the rest (4K pass, 09.10.2026).
/// A phase wider than the whole run (a phone's combat) still wraps inside
/// itself.
fn by_phase(out: &mut Out, chips: &[Entity]) -> Entity {
    let mut at = 0;
    let mut groups = Vec::new();
    for phase in RAIL_PHASES {
        let count = phase.rows().len();
        let group = out
            .commands
            .spawn((
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: out.kit.m.px(8.0),
                    row_gap: out.kit.m.px(6.0),
                    align_items: AlignItems::Center,
                    max_width: Val::Percent(100.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&chips[at..at + count])
            .id();
        at += count;
        groups.push(group);
    }
    debug_assert_eq!(at, chips.len(), "the phases hold every row");
    out.wrap(&groups)
}
