//! Drawing routines for the Advent puzzle top pill, hints drawer, and festive
//! victory/defeat celebration overlay.

use super::{HudAction, OverlayRoot, PillRoot};
use crate::{
    advent_duel::{ActivePuzzle, PuzzleOutcome, ReturnTarget, SubmissionState, pick_text},
    hud::{G_FINISH, Z_LEDGE, glyph, icon_tf, tf, tf_bold},
    lobby::advent::{Book, ORDER},
    reward,
    shellkit::{
        controls::{self, Kit, Live, Weight},
        focus::Stop,
        px_fixed, surfaces,
        tokens::dusk as tokens,
    },
};
use baylee_client_core::{Lang, Phrase};
use bevy::prelude::*;

const PINE_GLASS: Color = Color::srgba(0.032, 0.112, 0.080, 0.92);
const PINE_SHEET: Color = Color::srgba(0.034, 0.108, 0.078, 0.96);
const PINE_HINT_BG: Color = Color::srgba(0.042, 0.128, 0.092, 0.94);
const GOLD_RIM: Color = Color::srgba(0.88, 0.72, 0.36, 0.72);
const CRIMSON_ACCENT: Color = Color::srgb(0.86, 0.34, 0.36);
const FESTIVE_SCRIM: Color = Color::srgba(0.015, 0.040, 0.032, 0.68);
const LIGHTBULB: char = '\u{f0eb}';
const RESET_ICON: char = '\u{f2ea}';
const GIFT_ICON: char = '\u{f06b}';
const STAR: char = '\u{f005}';

/// Spawns the compact top-center festive HUD pill (plus optional hints dropdown).
#[allow(clippy::too_many_lines)]
pub(super) fn spawn_top_pill(commands: &mut Commands, kit: Kit, puzzle: &ActivePuzzle, win_w: f32) {
    let lang = kit.lang();
    // Leave clear room for the top-right bug-report button and stay single-row
    // along the upper table rim so opponent back-row lands are never overlapped.
    let max_pill_w = (win_w - 92.0).clamp(320.0, 1280.0);
    let pill_pt = surfaces::whole_pixels((kit.m.small * 0.88).clamp(11.0, 12.5));

    let root = commands
        .spawn((
            PillRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(2.0),
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px_fixed(5.0),
                ..default()
            },
            ZIndex(Z_LEDGE),
            Pickable::IGNORE,
        ))
        .id();

    let pill = commands
        .spawn((
            Node {
                max_width: px_fixed(max_pill_w),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::NoWrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px_fixed(8.0),
                padding: UiRect::axes(px_fixed(10.0), px_fixed(3.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                ..default()
            },
            BackgroundColor(PINE_GLASS),
            BorderColor::all(GOLD_RIM),
            // Absorb clicks directly on the pill so the table underneath does
            // not react when clicking the title or padding.
            Pickable::default(),
        ))
        .id();
    commands.entity(root).add_child(pill);

    // Title + Goal segment: ★ Türchen N · <Titel> · <Ziel>
    let info_row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::NoWrap,
                align_items: AlignItems::Center,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                column_gap: px_fixed(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pill).add_child(info_row);

    let star = commands
        .spawn((
            Text::new(STAR.to_string()),
            icon_tf(kit.fonts, pill_pt),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let door_label = Phrase::AdventDoorTitle.fill(lang, &[&puzzle.door.to_string()]);
    let title = pick_text(puzzle.meta.title, lang);
    let goal = pick_text(puzzle.meta.goal, lang);
    let headline = commands
        .spawn((
            Text::new(format!("{door_label} · {title}")),
            tf_bold(kit.fonts, pill_pt),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let goal_text = commands
        .spawn((
            Text::new(format!("· {goal}")),
            tf(kit.fonts, pill_pt),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(info_row)
        .add_children(&[star, headline, goal_text]);

    // Compact action buttons: ↺ Neu starten · 💡 Hinweis 1 / 2 · ← Kalender
    let actions = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::NoWrap,
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: px_fixed(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pill).add_child(actions);

    let restart_btn = pill_button(
        commands,
        kit,
        RESET_ICON,
        Phrase::AdventRestartTable.text(lang),
        tokens::INK,
        HudAction::Restart,
    );
    let hint_text = if puzzle.hints_revealed == 0 {
        Phrase::AdventHintShort.text(lang).to_owned()
    } else {
        Phrase::AdventHintToggle.fill(lang, &[&puzzle.hints_revealed.to_string(), "2"])
    };
    let hint_color = if puzzle.hints_revealed > 0 {
        tokens::GOLD
    } else {
        tokens::INK
    };
    let hint_btn = pill_button(
        commands,
        kit,
        LIGHTBULB,
        &hint_text,
        hint_color,
        HudAction::ToggleHint,
    );
    let back_btn = pill_button(
        commands,
        kit,
        glyph::ARROW_LEFT,
        Phrase::AdventBackCalendar.text(lang),
        tokens::INK,
        HudAction::Leave(ReturnTarget::Calendar),
    );
    commands
        .entity(actions)
        .add_children(&[restart_btn, hint_btn, back_btn]);

    // Collapsible hints drawer directly underneath the pill.
    if puzzle.hints_revealed > 0 {
        let count = usize::from(puzzle.hints_revealed.min(2));
        let drawer = commands
            .spawn((
                Node {
                    max_width: px_fixed(max_pill_w.min(620.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px_fixed(5.0),
                    padding: UiRect::axes(px_fixed(14.0), px_fixed(8.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(8.0)),
                    ..default()
                },
                BackgroundColor(PINE_HINT_BG),
                BorderColor::all(GOLD_RIM),
                Pickable::default(),
            ))
            .id();
        commands.entity(root).add_child(drawer);

        for (idx, hint_entry) in puzzle.meta.hints.iter().enumerate().take(count) {
            let line = commands
                .spawn((
                    Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::FlexStart,
                        column_gap: px_fixed(7.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let bulb = commands
                .spawn((
                    Text::new(LIGHTBULB.to_string()),
                    icon_tf(kit.fonts, surfaces::whole_pixels(kit.m.small)),
                    TextColor(tokens::GOLD),
                    Pickable::IGNORE,
                ))
                .id();
            let label = Phrase::AdventHint.fill(lang, &[&(idx + 1).to_string()]);
            let hint_body = pick_text(*hint_entry, lang);
            let text = commands
                .spawn((
                    Text::new(format!("{label}: {hint_body}")),
                    tf(kit.fonts, surfaces::whole_pixels(kit.m.small)),
                    TextColor(tokens::INK),
                    Node {
                        flex_shrink: 1.0,
                        max_width: percent(100),
                        ..default()
                    },
                    bevy::ui::LayoutConfig {
                        use_rounding: false,
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(line).add_children(&[bulb, text]);
            commands.entity(drawer).add_child(line);
        }

        let footer = commands
            .spawn((
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let hide_btn = pill_button(
            commands,
            kit,
            glyph::CLOSE,
            Phrase::AdventHideHints.text(lang),
            tokens::MUTED,
            HudAction::HideHints,
        );
        commands.entity(footer).add_child(hide_btn);
        commands.entity(drawer).add_child(footer);
    }
}

fn pill_button(
    commands: &mut Commands,
    kit: Kit,
    icon: char,
    label: &str,
    fg: Color,
    action: HudAction,
) -> Entity {
    let base = Color::srgba(0.11, 0.24, 0.18, 0.72);
    let hover = Color::srgba(0.17, 0.34, 0.25, 0.92);
    let btn = commands
        .spawn((
            action,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px_fixed(5.0),
                padding: UiRect::axes(px_fixed(7.0), px_fixed(2.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(5.0)),
                ..default()
            },
            BackgroundColor(base),
            BorderColor::all(tokens::GOLD.with_alpha(0.36)),
            crate::ambience::Feel::tinting_to(base, hover),
            Pickable::default(),
        ))
        .id();
    let btn_pt = surfaces::whole_pixels((kit.m.small * 0.88).clamp(11.0, 12.5));
    let glyph_e = commands
        .spawn((
            Text::new(icon.to_string()),
            icon_tf(kit.fonts, surfaces::whole_pixels(btn_pt * 0.92)),
            TextColor(fg),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let text_e = commands
        .spawn((
            Text::new(label),
            tf_bold(kit.fonts, btn_pt),
            TextColor(fg),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(btn).add_children(&[glyph_e, text_e]);
    btn
}

fn show_award(
    commands: &mut Commands,
    kit: Kit,
    puzzle: &ActivePuzzle,
    item: &baylee_account::advent::Reward,
    book: Option<&Book>,
) {
    let lang = kit.lang();
    let title = Phrase::AdventVictoryTitle.fill(lang, &[&puzzle.door.to_string()]);
    let mut header = surfaces::SheetHeader::new(&title).icon_colored(GIFT_ICON, tokens::GOLD);
    if kit.m.frame != crate::shellkit::Frame::Phone {
        header = header.subtitle(pick_text(puzzle.meta.title, lang));
    }
    let dialog = reward::dialog(commands, kit, header, G_FINISH, ());
    commands
        .entity(dialog.root)
        .insert((OverlayRoot, surfaces::ModalKey(0xAD7E_1024)));
    let item = baylee_account::advent::collection::Item::from(item.clone());
    reward::show(commands, dialog.body, kit, &item, book);
    for (icon, phrase, weight, press, key) in [
        (
            glyph::LIBRARY,
            Phrase::AdventApplyDeck,
            Weight::Gold,
            HudAction::Leave(ReturnTarget::Equip(item.id)),
            "deck",
        ),
        (
            GIFT_ICON,
            Phrase::AdventOpenCollection,
            Weight::Secondary,
            HudAction::Leave(ReturnTarget::Item(item.id)),
            "gallery",
        ),
        (
            RESET_ICON,
            Phrase::AdventPlayAgain,
            Weight::Secondary,
            HudAction::Restart,
            "play",
        ),
        (
            glyph::CALENDAR,
            Phrase::AdventBackCalendar,
            Weight::Ghost,
            HudAction::Leave(ReturnTarget::Calendar),
            "calendar",
        ),
    ] {
        reward::action(
            commands,
            dialog.foot,
            kit,
            icon,
            phrase,
            weight,
            (press, Stop::new(ORDER.name, key)),
        );
    }
}

/// Spawns the festive Victory / Defeat celebration overlay over the finished table.
#[allow(clippy::too_many_lines)]
pub(super) fn spawn_finish_overlay(
    commands: &mut Commands,
    kit: Kit,
    puzzle: &ActivePuzzle,
    book: Option<&Book>,
    win_w: f32,
    win_h: f32,
) {
    let lang = kit.lang();
    let won = puzzle.outcome == Some(PuzzleOutcome::Victory);
    if won
        && let SubmissionState::Unlocked {
            reward: Some(item), ..
        } = &puzzle.submission
    {
        show_award(commands, kit, puzzle, item, book);
        return;
    }
    let compact = win_h < 560.;
    let sheet_w = (win_w - 48.).clamp(280., 560.);
    let max_h = (win_h - 36.).max(260.);

    let root = commands
        .spawn((
            OverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                top: px_fixed(0.0),
                bottom: px_fixed(0.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(G_FINISH),
            BackgroundColor(FESTIVE_SCRIM),
            Pickable {
                should_block_lower: true,
                is_hoverable: true,
            },
        ))
        .id();

    let sheet = commands
        .spawn((
            Node {
                width: px_fixed(sheet_w),
                max_height: px_fixed(max_h),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px_fixed(if compact { 6. } else { 12. }),
                padding: UiRect::axes(
                    px_fixed(if compact { 12. } else { 24. }),
                    px_fixed(if compact { 10. } else { 22. }),
                ),
                border: UiRect::all(px_fixed(1.5)),
                border_radius: BorderRadius::all(px_fixed(14.0)),
                ..default()
            },
            BackgroundColor(PINE_SHEET),
            crate::hud::palette::elevation_sheet(),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(Color::srgb(0.066, 0.19, 0.16), percent(0)),
                ColorStop::new(Color::srgb(0.021, 0.060, 0.083), percent(100)),
            ])),
            BorderColor::all(if won {
                GOLD_RIM
            } else {
                CRIMSON_ACCENT.with_alpha(0.65)
            }),
            Pickable::default(),
        ))
        .id();
    commands.entity(root).add_child(sheet);

    // Header badge + headline
    let badge_icon = commands
        .spawn((
            Text::new(if won { STAR } else { LIGHTBULB }.to_string()),
            icon_tf(kit.fonts, surfaces::whole_pixels(kit.m.h1 * 1.15)),
            TextColor(if won { tokens::GOLD } else { CRIMSON_ACCENT }),
            Pickable::IGNORE,
        ))
        .id();
    let title_str = if won {
        Phrase::AdventVictoryTitle.fill(lang, &[&puzzle.door.to_string()])
    } else {
        Phrase::AdventDefeatTitle.text(lang).to_owned()
    };
    let headline = commands
        .spawn((
            Text::new(title_str),
            tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.h1)),
            TextColor(if won { tokens::GOLD } else { tokens::INK }),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    let subtitle = commands
        .spawn((
            Text::new(pick_text(puzzle.meta.title, lang)),
            tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(tokens::MUTED),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    let line = commands
        .spawn((
            Node {
                column_gap: px_fixed(12.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(sheet),
        ))
        .id();
    commands.entity(line).add_children(&[badge_icon, headline]);
    commands
        .entity(if compact { line } else { sheet })
        .add_child(subtitle);
    let mut collection_target: Option<ReturnTarget> = None;
    if won {
        collection_target = spawn_victory_status(commands, sheet, kit, puzzle, lang);
    } else {
        let body = commands
            .spawn((
                Text::new(Phrase::AdventDefeatBody.text(lang)),
                tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
                TextColor(tokens::INK),
                TextLayout::justify(Justify::Center),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                bevy::ui::LayoutConfig {
                    use_rounding: false,
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sheet).add_child(body);
    }

    // Action row
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px_fixed(10.0),
                row_gap: px_fixed(8.0),
                margin: UiRect::top(px_fixed(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(sheet).add_child(row);

    if let Some(target) = collection_target {
        let open_collection = controls::button_with_icon(
            commands,
            kit,
            GIFT_ICON,
            Phrase::AdventOpenCollection.text(lang),
            Weight::Gold,
            Live::Yes,
            None,
            HudAction::Leave(target),
        );
        commands.entity(row).add_child(open_collection);
    }

    // The kept winning trace can go to the gateway again; it then stands
    // first, where the player's eye already is after reading the status.
    let resend = won && puzzle.submission.can_resend();
    if resend {
        let resend_btn = controls::button_with_icon(
            commands,
            kit,
            glyph::SEND,
            Phrase::AdventResend.text(lang),
            Weight::Gold,
            Live::Yes,
            None,
            HudAction::Resubmit,
        );
        commands.entity(row).add_child(resend_btn);
    }

    let replay_btn = controls::button_with_icon(
        commands,
        kit,
        RESET_ICON,
        Phrase::AdventPlayAgain.text(lang),
        if won && !resend {
            Weight::Secondary
        } else if won {
            Weight::Ghost
        } else {
            Weight::Gold
        },
        Live::Yes,
        None,
        HudAction::Restart,
    );
    let calendar_btn = controls::button_with_icon(
        commands,
        kit,
        glyph::ARROW_LEFT,
        Phrase::AdventBackCalendar.text(lang),
        Weight::Ghost,
        Live::Yes,
        None,
        HudAction::Leave(ReturnTarget::Calendar),
    );
    commands
        .entity(row)
        .add_children(&[replay_btn, calendar_btn]);
}

#[allow(clippy::too_many_lines)]
fn spawn_victory_status(
    commands: &mut Commands,
    sheet: Entity,
    kit: Kit,
    puzzle: &ActivePuzzle,
    lang: Lang,
) -> Option<ReturnTarget> {
    let card = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px_fixed(8.0),
                padding: UiRect::axes(px_fixed(16.0), px_fixed(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.16, 0.11, 0.80)),
            BorderColor::all(tokens::GOLD.with_alpha(0.38)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(sheet).add_child(card);

    match &puzzle.submission {
        SubmissionState::Idle | SubmissionState::Pending => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventSubmittingReward.text(lang),
                tokens::GOLD,
            );
            None
        }
        SubmissionState::Unlocked { .. } => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardUnlocked.text(lang),
                tokens::GOLD,
            );
            Some(ReturnTarget::Gallery)
        }
        SubmissionState::AlreadyClaimed => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardAlreadyClaimed.text(lang),
                tokens::INK,
            );
            Some(ReturnTarget::Gallery)
        }
        SubmissionState::OfficialOnly => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardOfficialOnly.text(lang),
                tokens::INK,
            );
            None
        }
        SubmissionState::Unavailable => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardUnavailable.text(lang),
                tokens::INK,
            );
            None
        }
        SubmissionState::Closed => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardClosed.text(lang),
                tokens::INK,
            );
            None
        }
        SubmissionState::Rejected => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardVerifyFailed.text(lang),
                CRIMSON_ACCENT,
            );
            None
        }
    }
}

fn status_line(commands: &mut Commands, parent: Entity, kit: Kit, text: &str, color: Color) {
    let e = commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(color),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: percent(100),
                ..default()
            },
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(e);
}
