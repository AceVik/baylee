//! Drawing routines for the Advent puzzle top pill, hints drawer, and festive
//! victory/defeat celebration overlay.

use super::{HudAction, OverlayRoot, PillRoot};
use crate::{
    advent_duel::{ActivePuzzle, PuzzleOutcome, ReturnTarget, SubmissionState, pick_text},
    hud::{G_FINISH, Z_LEDGE, glyph, icon_tf, tf, tf_bold},
    lobby::advent::Book,
    shellkit::{
        controls::{self, Kit, Live, Weight},
        px_fixed, surfaces, tokens,
    },
};
use baylee_account::advent::Kind;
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
    let sheet_w = (win_w - 48.0).clamp(320.0, 560.0);
    let max_h = (win_h - 48.0).max(280.0);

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
                row_gap: px_fixed(14.0),
                padding: UiRect::axes(px_fixed(28.0), px_fixed(24.0)),
                border: UiRect::all(px_fixed(1.5)),
                border_radius: BorderRadius::all(px_fixed(14.0)),
                ..default()
            },
            BackgroundColor(PINE_SHEET),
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
            Text::new(format!(
                "{} · {}",
                Phrase::AdventDoorTitle.fill(lang, &[&puzzle.door.to_string()]),
                pick_text(puzzle.meta.title, lang)
            )),
            tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(tokens::MUTED),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(sheet)
        .add_children(&[badge_icon, headline, subtitle]);

    let mut collection_target: Option<ReturnTarget> = None;
    if won {
        collection_target = spawn_victory_status(commands, sheet, kit, puzzle, book, lang);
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
    book: Option<&Book>,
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
        SubmissionState::Unlocked { reward, .. } => {
            status_line(
                commands,
                card,
                kit,
                Phrase::AdventRewardUnlocked.text(lang),
                tokens::GOLD,
            );
            if let Some(reward) = reward.as_deref() {
                let name = if lang == Lang::De {
                    reward.title.de.as_str()
                } else {
                    reward.title.en.as_str()
                };
                let kind_label = match reward.kind {
                    Kind::Sleeve => Phrase::DeckAppearanceSleeve.text(lang),
                    Kind::Playmat => Phrase::DeckAppearanceMat.text(lang),
                };
                if let Some(image) = book.and_then(|b| b.image(reward.id)) {
                    let ratio = f32::from(reward.asset.width.max(1))
                        / f32::from(reward.asset.height.max(1));
                    let preview_h = 84.0;
                    let preview = commands
                        .spawn((
                            Node {
                                width: px_fixed((preview_h * ratio).clamp(56.0, 220.0)),
                                height: px_fixed(preview_h),
                                ..default()
                            },
                            crate::event_cosmetics::CosmeticPreview::new(
                                image.clone(),
                                reward.kind,
                                reward.asset.tier,
                            ),
                            Pickable::IGNORE,
                        ))
                        .id();
                    commands.entity(card).add_child(preview);
                }
                let title = commands
                    .spawn((
                        Text::new(format!("{name} · {kind_label}")),
                        tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.text)),
                        TextColor(tokens::INK),
                        TextLayout::justify(Justify::Center),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(card).add_child(title);
                Some(ReturnTarget::Item(reward.id))
            } else {
                Some(ReturnTarget::Gallery)
            }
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
