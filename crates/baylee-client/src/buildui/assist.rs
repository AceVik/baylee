//! The assistant over the search (`docs/client/assistant.md` §"The
//! assistant"): the wand beside the box, its popover with the prompt, and
//! the line an answer leaves under the toolbar. What it shows is the
//! lobby's (`crate::lobby::assistant`). The wand is always there; where
//! Central offers no filter it is drawn off, and its tooltip says why
//! (`crate::lobby::assistant::Assist::off`).

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::lobby::FieldLook;
use crate::lobby::assistant::Action;
use crate::lobby::assistant::draw;
use baylee_client_core::assistant::{COUNT_FROM, MAX_PROMPT_CHARS, Task, TierOffer};
use baylee_client_core::deckbuilder::BuildField;
use baylee_client_core::textbuf::TextBuffer;

/// The popover's width at scale 1.
const WIDTH: f32 = 360.0;

const fn press(action: Action) -> Press {
    Press::Assist(action)
}

/// Whether the popover's prompt has the caret.
fn prompt_has_caret(env: &Env) -> bool {
    env.ui().nav == Nav::Field && env.deck().focus() == BuildField::Assist
}

/// What the toolbar shows of the assistant: the wand lit or off, and the
/// line an answer left.
#[derive(Clone, PartialEq)]
pub(super) struct BarKey {
    lit: bool,
    off: Option<Phrase>,
    note: Option<String>,
    examples: Vec<usize>,
}

fn examples(env: &Env) -> Vec<usize> {
    let Some(landed) = &env.state.assist.search.landed else {
        return Vec::new();
    };
    if env.state.commander_pick.is_some()
        || env.ui().fav_deck
        || env.ui().fav_global
        || env.deck().text() != landed.filter
    {
        return Vec::new();
    }
    env.deck()
        .current_examples(landed.revision, &landed.examples)
}

pub(super) fn bar_key(env: &Env) -> BarKey {
    let assist = &env.state.assist;
    BarKey {
        lit: assist.search.open || assist.core.running(Task::Search),
        off: assist.off(Task::Search),
        examples: examples(env),
        note: assist
            .search
            .landed
            .as_ref()
            .map(|landed| landed.note.clone()),
    }
}

/// Everything the popover shows: it is drawn again when one of them moves.
#[derive(Clone, PartialEq)]
pub(super) struct PopKey {
    prompt: TextBuffer,
    caret: bool,
    tiers: Vec<TierOffer>,
    tier: Option<baylee_client_core::assistant::Tier>,
    via: Option<String>,
    privacy: Option<String>,
    progress: Option<(u16, u16)>,
    said: Option<Phrase>,
    hold: Option<Phrase>,
    refines: bool,
}

pub(super) fn pop_key(env: &Env) -> Option<PopKey> {
    let assist = &env.state.assist;
    if !assist.search.open {
        return None;
    }
    let lang = env.lang();
    let deck = env.deck();
    Some(PopKey {
        prompt: deck.buffer(BuildField::Assist).clone(),
        caret: prompt_has_caret(env),
        tiers: assist.tiers().to_vec(),
        tier: assist.core.tier(),
        via: assist.via(lang),
        privacy: assist.privacy(lang),
        progress: assist.progress(Task::Search),
        said: assist.core.said(Task::Search),
        hold: assist.core.hold(Task::Search),
        refines: !deck.buffer(BuildField::Search).text().trim().is_empty(),
    })
}

/// The wand between the search and the gear; drawn off, its tooltip saying
/// why, where Central offers no filter.
pub(super) fn wand(commands: &mut Commands, env: &Env) -> Entity {
    let assist = &env.state.assist;
    let lang = env.lang();
    if let Some(off) = assist.off(Task::Search) {
        // "Assistant — Baylee Central doesn't offer the assistant right now."
        let reason = format!("{} — {}", Phrase::AssistName.text(lang), off.text(lang));
        return icon_button_off(
            commands,
            env.kit,
            crate::hud::glyph::ASSIST,
            &reason,
            (press(Action::Toggle), stop("assist")),
        );
    }
    let lit = assist.search.open || assist.core.running(Task::Search);
    let wand = icon_button(
        commands,
        env.kit,
        crate::hud::glyph::ASSIST,
        lit,
        (press(Action::Toggle), stop("assist")),
    );
    super::pool::elevate_icon_button(commands, wand);
    controls::attach_tooltip(commands, wand, env.kit, Phrase::AssistName.text(lang));
    wand
}

/// The line an answer leaves under the toolbar: what the model said of it,
/// and Undo. Until the box is edited, Undo is pressed or the builder is
/// left.
pub(super) fn note(commands: &mut Commands, env: &Env) -> Option<Entity> {
    let landed = env.state.assist.search.landed.as_ref()?;
    let kit = env.kit;
    let m = kit.m;
    let mark = glyph(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        m.small,
        tokens::ACCENT,
    );
    let said = words(commands, kit, &landed.note, m.small, tokens::MUTED);
    commands.entity(said).insert((
        Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            flex_basis: px_fixed(0.0),
            min_width: px_fixed(0.0),
            ..default()
        },
        TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
    ));
    let undo = link(
        commands,
        kit,
        Phrase::AssistUndo.text(env.lang()),
        (press(Action::Undo(Task::Search)), stop("assist-undo")),
    );
    commands
        .entity(undo)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_shrink = 0.0);
    let message = line(commands, kit, &[mark, said, undo]);
    let slots = examples(env);
    if slots.is_empty() {
        return Some(message);
    }
    let mut picks = vec![words(
        commands,
        kit,
        Phrase::HostExamples.text(env.lang()),
        m.small,
        tokens::MUTED,
    )];
    for (position, slot) in (0_u8..).zip(slots) {
        let Some(card) = env.deck().card(slot) else {
            continue;
        };
        let face = cell(commands, kit, &card.name, m.small, tokens::ACCENT, true);
        commands.entity(face).insert((
            BackgroundColor(tokens::CONTROL.with_alpha(0.65)),
            crate::ambience::Feel::rising_to(tokens::CONTROL.with_alpha(0.65), tokens::HOVER),
        ));
        commands
            .entity(face)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = Val::Percent(100.0);
                node.min_height = m.px(28.0);
                node.padding = UiRect::axes(m.px(6.0), m.px(3.0));
                node.border_radius = BorderRadius::all(m.px(5.0));
                node.align_items = AlignItems::Center;
            });
        let hit = controls::hit(
            commands,
            kit,
            face,
            (
                Press::Build(BuildPress::Inspect(slot)),
                Stop::item(BUILDER, "assist-examples", position),
                crate::lobby::hover_of_card(card),
            ),
        );
        commands.entity(hit).entry::<Node>().and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px_fixed(0.0);
        });
        picks.push(hit);
    }
    let examples = line(commands, kit, &picks);
    Some(
        commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[message, examples])
            .id(),
    )
}

/// The popover under the toolbar, its right edge on the wand's.
pub(super) fn popover(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let assist = &env.state.assist;
    let pop = commands
        .spawn((
            Role::Opaque,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(m.pad + m.control + m.scaled(6.0)),
                right: px_fixed(m.pad),
                width: m.px(WIDTH),
                max_width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                padding: UiRect::all(px_fixed(m.pad)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            BorderColor::all(tokens::PRIMARY_EDGE.with_alpha(0.45)),
            crate::shellkit::surfaces::popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
            press(Action::Nothing),
        ))
        .id();
    let head = head(commands, env);
    commands.entity(pop).add_child(head);
    let prompt = prompt(commands, env);
    commands.entity(pop).add_children(&prompt);
    // the meta row: tiers and provider, the progress, or a sentence
    let meta = draw::meta_row(
        commands,
        kit,
        assist,
        lang,
        Task::Search,
        Some((BUILDER, "assist-tiers")),
    );
    commands.entity(pop).add_child(meta);
    if !assist.core.running(Task::Search)
        && let Some(privacy) = assist.privacy(lang)
    {
        let said = draw::wrapped(commands, kit, &privacy);
        commands.entity(pop).add_child(said);
    }
    let foot = foot(commands, env);
    commands.entity(pop).add_child(foot);
    pop
}

/// The popover's head: the mark, the name, the close mark.
fn head(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let mark = glyph(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        m.text,
        tokens::ACCENT,
    );
    let name = words(
        commands,
        kit,
        Phrase::AssistName.text(env.lang()),
        m.text,
        tokens::INK,
    );
    let gap = spring(commands);
    let close = icon_button(
        commands,
        kit,
        crate::hud::glyph::CLOSE,
        false,
        (press(Action::Close), stop("assist-close")),
    );
    line(commands, kit, &[mark, name, gap, close])
}

/// The prompt, how much it holds near its end, and that it refines the
/// box's filter while the box holds one.
fn prompt(commands: &mut Commands, env: &Env) -> Vec<Entity> {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let buffer = deck.buffer(BuildField::Assist);
    let field = crate::lobby::text_field(
        commands,
        kit.fonts,
        env.lobby_metrics(),
        "",
        &FieldLook {
            buffer,
            focused: prompt_has_caret(env) && !env.state.assist.core.running(Task::Search),
            mask: None,
            press: press(Action::FocusPrompt),
            lead: None,
            hint: Some(Phrase::AssistSearchHint.text(lang)),
            tail: None,
        },
    );
    commands.entity(field).insert((
        Node {
            width: Val::Percent(100.0),
            min_width: px_fixed(0.0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        stop("assist-prompt"),
    ));
    let mut out = vec![field];
    let count = buffer.text().chars().count();
    if count >= COUNT_FROM {
        let counter = words(
            commands,
            kit,
            &Phrase::AssistCount.fill(lang, &[&count.to_string(), &MAX_PROMPT_CHARS.to_string()]),
            m.small,
            tokens::MUTED,
        );
        commands.entity(counter).insert(Node {
            align_self: AlignSelf::FlexEnd,
            ..default()
        });
        out.push(counter);
    }
    if !deck.buffer(BuildField::Search).text().trim().is_empty() {
        out.push(words(
            commands,
            kit,
            Phrase::AssistRefines.text(lang),
            m.small,
            tokens::MUTED,
        ));
    }
    out
}

/// The popover's foot: Create filter, or Cancel while the job runs.
fn foot(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let lang = env.lang();
    let assist = &env.state.assist;
    let gap = spring(commands);
    let primary = if assist.core.running(Task::Search) {
        controls::button(
            commands,
            kit,
            Phrase::AssistCancel.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (press(Action::Cancel(Task::Search)), stop("assist-go")),
        )
    } else {
        let held = assist.core.hold(Task::Search).map(|hold| hold.text(lang));
        let empty = env
            .deck()
            .buffer(BuildField::Assist)
            .text()
            .trim()
            .is_empty();
        let live = match held {
            Some(reason) => Live::No(reason),
            None if empty => Live::No(Phrase::AssistSearchHint.text(lang)),
            None => Live::Yes,
        };
        controls::button(
            commands,
            kit,
            Phrase::AssistCreateFilter.text(lang),
            Weight::Primary,
            live,
            None,
            (press(Action::Send(Task::Search)), stop("assist-go")),
        )
    };
    line(commands, kit, &[gap, primary])
}
