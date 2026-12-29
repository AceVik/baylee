//! The dialog's controls: its footer, the zone tabs, the view switch, and
//! the control each of them is.

#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;

/// The footer, or nothing at all when there is no question to answer.
///
/// Two buttons, and both of them send what [`PromptAction::Confirm`] sends,
/// which is the whole shape of §6's footer: **Confirm is lit only when the
/// answer is complete, and Cancel is drawn only when the minimum is zero.**
/// Over cards none of which has to be taken Confirm waits for one of them,
/// and Cancel is the answer that takes none. Where the cards must add up to
/// something, none of them is no answer, and there is no Cancel.
/// There is no cancel on the wire — a question that will take an empty answer
/// is answered by sending one, and a question that will not has no way out to
/// offer, so a dialog that drew the button anyway would be promising what the
/// engine cannot deliver.
#[allow(clippy::too_many_lines)] // ordinary, batch and empty-answer confirmations
pub(super) fn spawn_footer(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    interaction: Option<&baylee_client_core::Interaction>,
    view: &PlayerView,
    keys: &SaidKeys,
) -> Option<Entity> {
    let it = interaction?;
    let (min, max) = it.bounds()?;
    let foot = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::axes(
                    px(super::air(super::TRAY_SIDE)),
                    px(super::air(super::TRAY_FOOT_PAD)),
                ),
                border: UiRect::top(px(1)),
                // The head's radius at the other end, and for the same reason
                // — this band reaches the panel's bottom two corners exactly
                // as the head reaches the top two. It is drawn only while a
                // question is standing, which is why the square corner was
                // seen at the top first.
                border_radius: BorderRadius::bottom(px(TRAY_HEAD_R)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(palette::DIALOG_LIT),
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    // Which key ticks and which sends (`tray::keys_hint`, #4), first in the
    // footer, where the answer it is about is. Not on an ordering, where
    // `Space` takes a card up rather than ticking it (`docs/keyboard-map.md`).
    if let Some(hint) = keys.hint.as_deref().filter(|_| !it.is_ordering()) {
        let said = dialog_label(commands, fonts, hint, 12.0, palette::DIALOG_INK);
        commands.entity(said).insert((FooterKeys, Pickable::IGNORE));
        commands.entity(foot).add_child(said);
    }

    // Lit only when the answer is complete. An unlit Confirm carries no
    // `Button` and no `Feel`, so it never lights under the pointer to promise
    // a click it will refuse, while exposing why it is held as a hover tooltip.
    // Nor is it lit over cards none of which has to be taken while none is:
    // that answer has the button beside this one.
    let none = it.nothing_answer();
    let ready = it.can_confirm() && !it.nothing_picked_yet();
    // An Illusionary Mask with no creature it could cast: one button.
    let acknowledges = matches!(
        it.pending(),
        baylee_engine::choice::Pending::ChooseCards {
            options,
            prompt: baylee_engine::choice::ChoicePrompt::CastFaceDown { .. },
            ..
        } if options.is_empty()
    );
    let confirm = commands
        .spawn((
            Node {
                height: px(super::tall(TRAY_FOOT_H)),
                flex_grow: 1.0,
                flex_basis: px(0),
                padding: UiRect::horizontal(px(18)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(if ready {
                palette::CANDLE
            } else {
                palette::DIALOG
            }),
            BorderColor::all(if ready {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
        ))
        .id();
    // A button held back for a sum says what is missing from it.
    let missing = it
        .sum_tally()
        .filter(|_| !ready)
        .and_then(|sum| sum.missing(lang));
    let words = dialog_label(
        commands,
        fonts,
        if let Some(missing) = &missing {
            missing.as_str()
        } else if matches!(
            it.pending(),
            baylee_engine::choice::Pending::ChooseCards {
                prompt: baylee_engine::choice::ChoicePrompt::CastFaceDown { .. },
                ..
            }
        ) {
            if acknowledges {
                Phrase::DeclineCast.text(lang)
            } else {
                Phrase::ConfirmFaceDown.text(lang)
            }
        } else {
            Phrase::BrowseConfirm.text(lang)
        },
        13.0,
        if ready {
            palette::DIALOG
        } else {
            palette::DIALOG_SOFT
        },
    );
    commands.entity(confirm).add_child(words);
    if ready {
        commands.entity(confirm).insert((
            UiButton,
            PromptButton {
                // The question's own identity, as the shelf's Confirm carries
                // it (`ledge::sync`): `PromptButton::matches_decision_id`
                // drops a Confirm whose identity is not the current one, and
                // a versioned question — a copy's "choose new targets"
                // (`DecisionId::Retarget`) — never matched `None`, so the lit
                // button under a retarget's graveyard rows did nothing (#03).
                decision_id: it.decision_id(),
                action: PromptAction::Confirm,
            },
            Feel::new(palette::CANDLE),
        ));
    } else {
        let why = it.answer_fault().map_or_else(
            || {
                let turn = baylee_client_core::Turn::for_player(view, view.seat);
                it.prompt_in(view).headline(lang, turn, None, false)
            },
            |fault| baylee_client_core::i18n::server_message(lang, fault.reason()),
        );
        commands
            .entity(confirm)
            .insert((crate::hud::Hint(why), Pickable::default()));
    }
    commands.entity(foot).add_child(confirm);
    if let Some(baylee_engine::choice::PlayerAction::ChooseTargetBatch { count, .. }) =
        baylee_client_core::targeting::batch_answer(it, view)
    {
        let batch = spawn_control(
            commands,
            fonts,
            PromptButton {
                decision_id: None,
                action: PromptAction::TargetBatch,
            },
            &Phrase::TargetingBatch.fill(lang, &[&count.to_string()]),
            11.0,
        );
        commands
            .entity(batch)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.height = px(super::tall(TRAY_FOOT_H));
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
                node.justify_content = JustifyContent::Center;
            });
        commands.entity(foot).add_child(batch);
    }

    // Inspection has no alternative answer.
    if min == 0 && max > 0 && !acknowledges && it.nothing_adds_up() {
        // The key that does the same, where there is one.
        let name = none.unwrap_or(Phrase::BrowseNone).text(lang);
        let said = match keys.none.as_deref().filter(|_| none.is_some()) {
            _ if keys.none_asked => Phrase::GuardNoneSure.text(lang).to_string(),
            Some(key) => format!("{name} · {key}"),
            None => name.to_string(),
        };
        let ink = if keys.none_asked {
            palette::DIALOG_INK
        } else {
            palette::DIALOG_SOFT
        };
        let out = dialog_label(commands, fonts, &said, 13.0, ink);
        let cancel = commands
            .spawn((
                TrayNone,
                UiButton,
                Node {
                    height: px(super::tall(TRAY_FOOT_H)),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    padding: UiRect::horizontal(px(14)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(if keys.none_asked {
                    palette::CANDLE
                } else {
                    palette::DIALOG_LINE
                }),
                // A ghost button that fills in under the pointer rather than
                // one that lightens: see the resize corner for why a rest of
                // `Color::NONE` has to state its hot end.
                Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
            ))
            .id();
        commands.entity(cancel).add_child(out);
        commands.entity(foot).add_child(cancel);
    }
    Some(foot)
}

/// One zone tab: a box, and the pile's name beside it.
///
/// `live` is false while a question has pinned a tab — every other one is
/// still drawn, at the weight of something that is not a control, and none of
/// them is a button. Drawn and not hidden, because a tab that vanished would
/// be saying the graveyard is empty, and what is true is that it is no part
/// of *this* question.
///
/// **The state is in the box and not under the chip.** It was a candle fill
/// across the whole tab, which is a thing one chip at a time can say; the
/// owner asked on 14.09.2026 for a checkbox at the start of each name so that
/// ticking several merges them, and three candle chips in a row would read as
/// three panels rather than as one list. So the chip keeps the panel's own
/// dark and the box carries the accent — the same box, the same candle and
/// the same tick the rows in the list below already use, one size down.
pub(super) fn spawn_tab(
    commands: &mut Commands,
    fonts: &UiFonts,
    zone: Option<BrowseZone>,
    label: String,
    ticked: bool,
    live: bool,
) -> Entity {
    // A chip outside the question gets no surface at all and the quieter ink
    // on top: the dialog already means "a different kind of sentence" by that
    // grey, which is exactly what a tab outside the question is. It also gets
    // **no box**, for the reason a row the question will not take draws none:
    // a box that cannot be ticked is an invitation that will be refused.
    let dead = !live && !ticked;
    let (fill, ink) = if dead {
        (Color::NONE, palette::DIALOG_SOFT)
    } else {
        (palette::DIALOG, palette::DIALOG_INK)
    };
    let text = dialog_label(commands, fonts, &label, 11.0, ink);
    let tab = commands
        .spawn((
            TrayTab { zone },
            Node {
                height: px(super::tall(TRAY_TAB_H)),
                padding: UiRect::horizontal(px(8)),
                align_items: AlignItems::Center,
                column_gap: px(6),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(fill),
        ))
        .id();
    if !dead {
        let mark = spawn_tab_box(commands, fonts, ticked);
        commands.entity(tab).add_child(mark);
    }
    if live {
        commands.entity(tab).insert((UiButton, Feel::new(fill)));
    } else {
        // No `Button` and no `Feel` either: a control that lights under the
        // pointer and then refuses the click is worse than one that never
        // invited it.
        commands.entity(tab).insert(Pickable::IGNORE);
    }
    commands.entity(tab).add_child(text);
    tab
}

/// A number in a seat's group that is not a tab: how many cards lie in a
/// zone nobody may look through, under the mark the seat's own bar counts
/// it by.
///
/// The quieter ink and no surface, which is how this dialog writes a
/// sentence that is not a control, and `Pickable::IGNORE` so it takes no
/// press meant for the title bar it stands on.
pub(super) fn spawn_tab_fact(
    commands: &mut Commands,
    fonts: &UiFonts,
    icon: char,
    count: u32,
) -> Entity {
    let fact = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(3),
                padding: UiRect::left(px(4)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(icon.to_string()),
            icon_tf(fonts, 9.5),
            TextColor(palette::DIALOG_SOFT),
            Pickable::IGNORE,
        ))
        .id();
    let figure = dialog_label(
        commands,
        fonts,
        &count.to_string(),
        11.0,
        palette::DIALOG_SOFT,
    );
    commands.entity(fact).add_children(&[mark, figure]);
    fact
}

/// The box at the start of a zone's name.
///
/// The list's own box ([`spawn_row`]) one size down and with the same four
/// decisions made the same way: candle under a tick, a hollow outline under
/// none, the tick out of the **icon** face because neither Inter nor Alegreya
/// Sans has U+2713, and `Pickable::IGNORE` so the box never takes the press
/// meant for the chip it sits in — the trap `a-label-swallows-the-hover`
/// names.
///
/// A box on a pinned tab is drawn and is not a control — the chip around it
/// carries that — and its tick stays candle, because the question really has
/// ticked that zone and a grey tick would be saying something else.
fn spawn_tab_box(commands: &mut Commands, fonts: &UiFonts, ticked: bool) -> Entity {
    let (fill, edge) = if ticked {
        (palette::CANDLE, palette::CANDLE)
    } else {
        (Color::NONE, palette::DIALOG_SOFT)
    };
    let mark = commands
        .spawn((
            Node {
                width: px(TRAY_TAB_BOX),
                height: px(TRAY_TAB_BOX),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            Pickable::IGNORE,
        ))
        .id();
    if ticked {
        let ink = commands
            .spawn((
                Text::new(glyph::CHECK.to_string()),
                icon_tf(fonts, 7.5),
                TextColor(palette::DIALOG),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(mark).add_child(ink);
    }
    mark
}

/// One of the three view segments.
///
/// Icons and not words, and that is arithmetic rather than taste: three
/// labels beside the sort key would leave the search field about 140 px wide
/// on a sheet at its 356-pixel floor, which is a search box that can show a
/// card name and nothing a player is typing. There are no words behind them
/// either, which is the honest half: an icon with nothing behind it cannot be
/// named by a tooltip, a keyboard map or a reader, and [`ViewMode::name`]
/// says why the translated labels are written when something first asks
/// rather than now.
///
/// The three are one strip with one border round it rather than three
/// buttons in a row: they are a single question with three answers, and a
/// chosen segment says so by being the lit one. The unchosen two rest at
/// nothing, so the strip reads as one control with a mark in it.
pub(super) fn spawn_view(
    commands: &mut Commands,
    fonts: &UiFonts,
    mode: ViewMode,
    current: bool,
) -> Entity {
    let (fill, ink) = if current {
        (palette::DIALOG_LIT, palette::CANDLE)
    } else {
        (Color::NONE, palette::DIALOG_SOFT)
    };
    let mark = match mode {
        ViewMode::Detailed => glyph::VIEW_ROWS,
        ViewMode::Large => glyph::VIEW_BIG,
        ViewMode::Grid => glyph::VIEW_GRID,
    };
    let icon = commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, 10.0),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let (border, radius) = match mode {
        ViewMode::Detailed => (
            UiRect::all(px(1)),
            BorderRadius::left(px(crate::hud::BTN_R)),
        ),
        ViewMode::Large => (UiRect::new(px(0), px(1), px(1), px(1)), BorderRadius::ZERO),
        ViewMode::Grid => (
            UiRect::new(px(0), px(1), px(1), px(1)),
            BorderRadius::right(px(crate::hud::BTN_R)),
        ),
    };
    let button = commands
        .spawn((
            super::super::TrayView { mode },
            UiButton,
            Node {
                width: px(super::tall(super::TRAY_CTRL_H)),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border,
                border_radius: radius,
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(palette::DIALOG_LINE),
            // Both ends stated, because `Feel::new` shades towards white and
            // **keeps the alpha**: an unchosen segment rests at nothing and
            // would be lifted to a brighter nothing, which is a control that
            // never answers the pointer. The resize corner has the same note
            // for the same reason.
            if current {
                Feel::new(palette::DIALOG_LIT)
            } else {
                Feel::rising_to(Color::NONE, palette::DIALOG_LIT)
            },
        ))
        .id();
    commands.entity(button).add_child(icon);
    button
}

/// One control in the head's bottom row: the sort key, or the arrow beside it.
pub(super) fn spawn_control<C: Component>(
    commands: &mut Commands,
    fonts: &UiFonts,
    marker: C,
    label: &str,
    pad: f32,
) -> Entity {
    let text = dialog_label(commands, fonts, label, 11.0, palette::DIALOG_INK);
    let button = commands
        .spawn((
            marker,
            UiButton,
            Node {
                height: percent(100),
                padding: UiRect::horizontal(px(pad)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            Feel::new(palette::DIALOG),
        ))
        .id();
    commands.entity(button).add_child(text);
    button
}

/// Marker on the footer's line that names the keys (`tray::keys_hint`).
#[derive(Component)]
pub struct FooterKeys;
