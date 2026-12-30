//! The dialog's foot: what changes the answer at the left, and the answers at
//! the right.

#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::browser::frame::Frame;
use baylee_client_core::browser::spot::{Foot, Spot};
use baylee_engine::choice::{ChoicePrompt, Pending, PlayerAction};

/// Takes the last change of the answer back.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayUndo;

/// Takes every card that is offered.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayAll;

/// Asked whether nothing is meant: back to the choice.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayNoneBack;

/// Under this width a button of the foot says what it does on hover only, and
/// the answers are no wider than they must be.
const WORDED: f32 = 620.0;

/// A narrower list has no room to name the keys between the answers.
const LEGEND_FROM: f32 = 560.0;

/// The answers: what changes the choice at the left, taking nothing and
/// sending it at the right, where they never move.
///
/// `None` for a question no card count answers. `middle` stands between them
/// in place of the keys' names.
pub(super) fn spawn_footer(
    commands: &mut Commands,
    d: &Drawing<'_>,
    interaction: Option<&Interaction>,
    middle: Option<Entity>,
) -> Option<Entity> {
    let it = interaction?;
    it.bounds()?;
    let foot = commands
        .spawn((
            Node {
                width: percent(100),
                min_height: px(Frame::FOOT.max(FINGER.get().side + 6.0)),
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: UiRect::axes(px(air(TRAY_SIDE)), px(4)),
                border: UiRect::top(px(1)),
                border_radius: BorderRadius::bottom(px(TRAY_HEAD_R)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(palette::DIALOG_LIT),
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let left = spawn_changes(commands, d, it);
    commands.entity(foot).add_children(&left);
    // Which keys take, show and send, in the room between. Not on an order,
    // where the same key takes a card up.
    let legend = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if d.keys.none_asked {
        let words = Phrase::GuardNoneSure.text(d.lang);
        let said = dialog_label(commands, d.fonts, words, 13.0, palette::DIALOG_INK);
        commands.entity(said).insert(Pickable::IGNORE);
        commands.entity(legend).add_child(said);
    } else if let Some(middle) = middle {
        commands.entity(legend).add_child(middle);
    } else if let Some(hint) = d
        .keys
        .hint
        .as_deref()
        .filter(|_| !it.is_ordering() && d.frame().list >= LEGEND_FROM)
    {
        let said = dialog_text(commands, d.fonts, hint, 11.0, palette::DIALOG_SOFT);
        commands.entity(said).insert((FooterKeys, Pickable::IGNORE));
        commands.entity(legend).add_child(said);
    }
    commands.entity(foot).add_child(legend);
    let answers = spawn_answers(commands, d, it, tall(TRAY_FOOT_H));
    commands.entity(foot).add_children(&answers);
    Some(foot)
}

/// Undo, and everything at once where that is an answer.
fn spawn_changes(commands: &mut Commands, d: &Drawing<'_>, it: &Interaction) -> Vec<Entity> {
    let mut out = Vec::new();
    if d.compact() {
        return out;
    }
    let undo = small_button(
        commands,
        d,
        glyph::UNDO,
        Phrase::ShellUndo.text(d.lang),
        it.can_undo(),
        false,
    );
    if it.can_undo() {
        commands.entity(undo).insert(TrayUndo);
    }
    out.push(undo);
    if it.takes_everything() {
        let count = it.selectable().len().to_string();
        let all = small_button(
            commands,
            d,
            glyph::CHECK,
            &Phrase::BrowseTakeAll.fill(d.lang, &[&count]),
            true,
            d.frame().list >= WORDED,
        );
        commands.entity(all).insert(TrayAll);
        out.push(all);
    }
    out
}

/// A button of the foot's left side: a mark, its words beside it or on hover.
fn small_button(
    commands: &mut Commands,
    d: &Drawing<'_>,
    mark: char,
    words: &str,
    lit: bool,
    worded: bool,
) -> Entity {
    let ink = if lit {
        palette::DIALOG_INK
    } else {
        palette::DIALOG_LINE
    };
    let side = tall(TRAY_FOOT_H - 4.0);
    let button = commands
        .spawn((
            Node {
                min_width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(7),
                padding: UiRect::horizontal(px(if worded { 10.0 } else { 0.0 })),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(palette::DIALOG_LINE),
            crate::hud::Hint(words.to_owned()),
            Pickable::default(),
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(d.fonts, 11.5),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(button).add_child(icon);
    if worded {
        let words = dialog_label(commands, d.fonts, words, 12.0, ink);
        commands.entity(button).add_child(words);
    }
    if lit {
        commands
            .entity(button)
            .insert((UiButton, Feel::rising_to(Color::NONE, palette::DIALOG)));
    }
    button
}

/// Which of the two answers can be given now. Asked whether nothing is meant
/// (`none_asked`), both stand: the way back, and that it is.
pub fn answers_now(it: &Interaction, none_asked: bool) -> Foot {
    let (min, max) = it.bounds().unwrap_or_default();
    let decline = min == 0 && max > 0 && !acknowledges(it) && it.nothing_adds_up();
    Foot {
        decline,
        send: (decline && none_asked) || (it.can_confirm() && !it.nothing_picked_yet()),
    }
}

/// An Illusionary Mask with no creature it could cast: one button.
fn acknowledges(it: &Interaction) -> bool {
    matches!(
        it.pending(),
        Pending::ChooseCards {
            options,
            prompt: ChoicePrompt::CastFaceDown { .. },
            ..
        } if options.is_empty()
    )
}

/// Taking nothing, several targets at once, and sending, `high` each.
pub(super) fn spawn_answers(
    commands: &mut Commands,
    d: &Drawing<'_>,
    it: &Interaction,
    high: f32,
) -> Vec<Entity> {
    let mut out = Vec::new();
    let now = answers_now(it, false);
    if now.decline && d.keys.none_asked {
        return asked_back(commands, d, it, high);
    }
    if now.decline {
        let words = none_words(d, it);
        let stood = d.browser.spot() == Some(Spot::Decline);
        let none = spawn_quiet(commands, d, words, stood, (high, NONE_W));
        commands.entity(none).insert(TrayNone);
        out.push(none);
    }
    if let Some(PlayerAction::ChooseTargetBatch { count, .. }) =
        baylee_client_core::targeting::batch_answer(it, d.view)
    {
        let batch = spawn_control(
            commands,
            d.fonts,
            PromptButton {
                decision_id: None,
                action: PromptAction::TargetBatch,
            },
            &Phrase::TargetingBatch.fill(d.lang, &[&count.to_string()]),
            11.0,
        );
        commands
            .entity(batch)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.height = px(high);
                node.min_width = px(NONE_W);
                node.justify_content = JustifyContent::Center;
            });
        out.push(batch);
    }
    out.push(spawn_send(commands, d, it, now.send, high));
    out
}

/// "None of them" was pressed: the way back where it stood, so that a second
/// press in the same place gives nothing away, and that it is meant where the
/// answer is sent.
fn asked_back(
    commands: &mut Commands,
    d: &Drawing<'_>,
    it: &Interaction,
    high: f32,
) -> Vec<Entity> {
    let spot = d.browser.spot();
    let back = Phrase::Back.text(d.lang);
    let back = spawn_quiet(commands, d, back, spot != Some(Spot::Send), (high, NONE_W));
    commands.entity(back).insert(TrayNoneBack);
    let sure = spawn_quiet(
        commands,
        d,
        none_words(d, it),
        spot == Some(Spot::Send),
        (high, SEND_W),
    );
    commands.entity(sure).insert(TrayNone);
    vec![back, sure]
}

/// What taking nothing is called for this question.
fn none_words(d: &Drawing<'_>, it: &Interaction) -> &'static str {
    it.nothing_answer()
        .unwrap_or(Phrase::BrowseNone)
        .text(d.lang)
}

/// How wide the two answers are at least.
const NONE_W: f32 = 120.0;
const SEND_W: f32 = 190.0;

fn answer_node(d: &Drawing<'_>, high: f32, wide: f32) -> Node {
    let phone = FINGER.get().phone;
    let wide = if d.frame().list < WORDED {
        wide * 0.75
    } else {
        wide
    };
    Node {
        height: px(high),
        min_width: if phone { percent(100) } else { px(wide) },
        padding: UiRect::horizontal(px(if phone { 6.0 } else { 12.0 })),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(px(1)),
        border_radius: btn_radius(),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Lit only when the answer is complete. Held back it is no button and never
/// lights under the pointer to promise a click it will refuse: the tray over
/// it says what is missing, and it says so on hover. Nor is it lit over cards
/// none of which has to be taken while none is, because that answer has a
/// button beside it.
fn spawn_send(
    commands: &mut Commands,
    d: &Drawing<'_>,
    it: &Interaction,
    ready: bool,
    high: f32,
) -> Entity {
    let face_down = matches!(
        it.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::CastFaceDown { .. },
            ..
        }
    );
    let words = if acknowledges(it) {
        Phrase::DeclineCast
    } else if face_down {
        Phrase::ConfirmFaceDown
    } else {
        Phrase::BrowseConfirm
    };
    let stood = d.browser.spot() == Some(Spot::Send);
    let fill = if ready {
        palette::CANDLE
    } else {
        palette::DIALOG
    };
    let rim = match (ready, stood) {
        (true, true) => palette::DIALOG_INK,
        (true, false) => palette::CANDLE,
        (false, _) => palette::DIALOG_LINE,
    };
    let button = commands
        .spawn((
            answer_node(d, high, SEND_W),
            BackgroundColor(fill),
            BorderColor::all(rim),
        ))
        .id();
    let ink = if ready {
        palette::DIALOG
    } else {
        palette::DIALOG_SOFT
    };
    let words = dialog_label(commands, d.fonts, words.text(d.lang), 13.0, ink);
    commands.entity(button).add_child(words);
    if ready {
        commands.entity(button).insert((
            UiButton,
            PromptButton {
                // The question's own identity, as the shelf's Confirm carries
                // it: a Confirm whose identity is not the current one is
                // dropped (`PromptButton::matches_decision_id`).
                decision_id: it.decision_id(),
                action: PromptAction::Confirm,
            },
            TraySend,
            Feel::new(palette::CANDLE),
        ));
        return button;
    }
    let why = it.answer_fault().map_or_else(
        || {
            let turn = baylee_client_core::Turn::for_player(d.view, d.view.seat);
            it.prompt_in(d.view).headline(d.lang, turn, None, false)
        },
        |fault| baylee_client_core::i18n::server_message(d.lang, fault.reason()),
    );
    commands
        .entity(button)
        .insert((crate::hud::Hint(why), Pickable::default()));
    button
}

/// A quiet answer beside the one that sends the choice; the keyboard has
/// `stood` on it.
fn spawn_quiet(
    commands: &mut Commands,
    d: &Drawing<'_>,
    words: &str,
    stood: bool,
    (high, wide): (f32, f32),
) -> Entity {
    let ink = if stood {
        palette::DIALOG_INK
    } else {
        palette::DIALOG_SOFT
    };
    let words = dialog_label(commands, d.fonts, words, 13.0, ink);
    commands
        .spawn((
            UiButton,
            answer_node(d, high, wide),
            BackgroundColor(Color::NONE),
            BorderColor::all(if stood {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            // It fills in under the pointer: a rest of nothing has to state
            // its hot end.
            Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
        ))
        .add_child(words)
        .id()
}

/// How many cards lie in a zone nobody may look through, under the mark the
/// seat's own bar counts it by. A number and no control: it takes no press.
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

/// The box that adds a pile to what is listed: the list's own box one size
/// down, candle under a tick and a hollow outline under none, the tick out of
/// the icon face because no text face has U+2713.
pub(super) fn spawn_tab_box(commands: &mut Commands, fonts: &UiFonts, ticked: bool) -> Entity {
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
/// Three marks in one strip: one question with three answers, of which the
/// lit one is the answer now.
pub(super) fn spawn_view(
    commands: &mut Commands,
    fonts: &UiFonts,
    mode: ViewMode,
    current: bool,
) -> Entity {
    let (mark, position) = match mode {
        ViewMode::Detailed => (glyph::VIEW_ROWS, Segment::Left),
        ViewMode::Large => (glyph::VIEW_BIG, Segment::Middle),
        ViewMode::Grid => (glyph::VIEW_GRID, Segment::Right),
    };
    let button = view_segment(
        commands,
        fonts,
        mark,
        position,
        current,
        super::tall(super::TRAY_CTRL_H),
    );
    commands
        .entity(button)
        .insert(super::super::TrayView { mode });
    button
}

pub(in crate::hud) enum Segment {
    Only,
    Left,
    Middle,
    Right,
}

/// One icon in the joined row of views. The caller supplies its action.
pub(in crate::hud) fn view_segment(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    position: Segment,
    current: bool,
    side: f32,
) -> Entity {
    let (fill, ink) = if current {
        (palette::DIALOG_LIT, palette::CANDLE)
    } else {
        (Color::NONE, palette::DIALOG_SOFT)
    };
    let icon = commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, 10.0),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let (border, radius) = match position {
        Segment::Only => (UiRect::all(px(1)), btn_radius()),
        Segment::Left => (
            UiRect::all(px(1)),
            BorderRadius::left(px(crate::hud::BTN_R)),
        ),
        Segment::Middle => (UiRect::new(px(0), px(1), px(1), px(1)), BorderRadius::ZERO),
        Segment::Right => (
            UiRect::new(px(0), px(1), px(1), px(1)),
            BorderRadius::right(px(crate::hud::BTN_R)),
        ),
    };
    let button = commands
        .spawn((
            UiButton,
            Node {
                width: px(side),
                height: percent(100),
                flex_shrink: 0.,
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

/// One control over the list: the sort key, or the arrow beside it.
pub(super) fn spawn_control<C: Component>(
    commands: &mut Commands,
    fonts: &UiFonts,
    marker: C,
    label: &str,
    pad: f32,
) -> Entity {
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
    // One that is a mark alone gets it from its caller.
    if !label.is_empty() {
        let text = dialog_label(commands, fonts, label, 11.0, palette::DIALOG_INK);
        commands.entity(button).add_child(text);
    }
    button
}

/// Marker on the footer's line that names the keys (`tray::keys_hint`).
#[derive(Component)]
pub struct FooterKeys;
