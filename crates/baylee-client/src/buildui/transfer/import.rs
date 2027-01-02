//! The import dialog (`docs/play/deck-format.md` §"Import into the
//! builder").
//!
//! One sheet with three faces, by where the import stands
//! (`transfer::Stage`):
//!
//! - **nothing read yet**: where to paste, and what a paste may be; or the
//!   text that was no deck, and why;
//! - **the review**: the read deck as the builder's own rows — print, name,
//!   cost, count — which the player may still change before anything is
//!   taken: counts, lists, the commander, a name the pool does not know, a
//!   card added through the search. Hovering a row opens the builder's
//!   preview; nothing here draws a card a second way;
//! - **the report**: what was taken, line by line.
//!
//! Every decision is `baylee_client_core::deckbuilder::transfer`'s. This is
//! its node tree, redrawn when `retained::TransferKey` moves. Before the
//! report the sheet stands as tall as the window lets it
//! (`surfaces::sheet_box_filled`) and the list's frame takes what the rest
//! leaves, so there is one list to scroll, and no count, filter or search
//! moves anything under the pointer.

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::super::*;
use super::{assist_block, cut_to_lines};
use crate::lobby::assistant::Assist;
use crate::lobby::{FieldLook, FieldTail, List};
use crate::shellkit::states;
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use baylee_client_core::deckbuilder::BuildField;
use baylee_client_core::deckbuilder::transfer::{
    Asking, Importing, Line, Review, Shown, Stage, Tone,
};

/// The tallest the dialog stands before its report, in the kit's units: all
/// of a laptop's window, and on a large one a list of a dozen rows.
const SHEET_MOST: f32 = 940.0;
/// The least the list's frame stands: under it the sheet's body scrolls.
const LIST_LEAST: f32 = 200.0;

/// The most of the pasted text the review shows, in lines: a deck's worth
/// several times over. The whole text is what was read.
const RAW_LINES: usize = 300;

/// The dialog's own marks.
mod sign {
    /// A file coming in.
    pub(super) const IMPORT: char = '\u{f56f}';
    /// The clipboard.
    pub(super) const PASTE: char = '\u{f0ea}';
    /// Folder open: choose a file.
    pub(super) const FOLDER: char = '\u{f07c}';
    /// Back to what was read.
    pub(super) const UNDO: char = '\u{f2ea}';
    /// The text as it was pasted.
    pub(super) const TEXT: char = '\u{f15c}';
    /// Done as asked.
    pub(super) const GOOD: char = '\u{f058}';
    /// Plain information.
    pub(super) const INFO: char = '\u{f05a}';
}

/// Draws the import dialog into `at`: the sheet over its scrim and, while
/// the import asks first, the question over both.
pub(in crate::buildui) fn import_dialog(
    commands: &mut Commands,
    at: Entity,
    env: &Env,
    importing: &Importing,
    assist: Option<&Assist>,
) {
    let env = &env.card_controls();
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    if let Some(reading) = deck.import_review().and_then(Review::reading) {
        crate::buildui::reader::show(commands, at, env, reading);
        return;
    }
    let lines = deck.import_lines(lang);
    let review = deck.import_review();
    let mut body = Vec::new();
    let mut footer = Vec::new();
    let mut header = SheetHeader::new(Phrase::ImportTitle.text(lang)).icon(sign::IMPORT);
    let summary;
    match (importing.stage(), review) {
        (Stage::Done(_), _) => {
            header = SheetHeader::new(Phrase::ImportDone.text(lang))
                .icon_colored(sign::GOOD, tokens::GAIN);
            said(commands, kit, &mut body, &lines);
            body.extend(waiting_cards(commands, env));
            done_foot(commands, env, &mut footer);
        }
        (Stage::Ready { .. }, Some(review)) => {
            summary = print_summary(review, lang);
            if let Some(line) = &summary {
                header = header.meta(line);
            }
            // What was read, under the title; what else there is to say
            // about it (lines that were no rows) under the list.
            if let Some(first) = lines.first() {
                header = header.subtitle_colored(&first.text, tone_ink(first.tone, true));
            }
            review_face(
                commands,
                env,
                (importing, review, assist),
                lines.get(1..).unwrap_or_default(),
                &mut body,
                &mut footer,
            );
        }
        _ => paste_face(
            commands,
            env,
            (importing, assist),
            &lines,
            &mut body,
            &mut footer,
        ),
    }
    let header = header.close(Press::Build(BuildPress::TransferClose));
    let kept = (
        crate::lobby::Scrollable(List::Transfer),
        ScrollPosition(Vec2::new(0.0, env.scrolled.get(List::Transfer))),
    );
    let surface = if matches!(importing.stage(), Stage::Done(_) | Stage::Unfetched(_)) {
        // A report or a single file link needs only its natural height.
        surfaces::sheet_box_headed_listed(
            commands,
            kit,
            SheetWidth::Large,
            header,
            &body,
            &footer,
            kept,
        )
    } else {
        surfaces::sheet_box_filled(
            commands,
            kit,
            SheetWidth::Large,
            header,
            &body,
            &footer,
            kept,
            if importing.ready() { SHEET_MOST } else { 530. },
        )
    };
    commands.entity(surface).insert((
        crate::lobby::preview::ImportSheet,
        Press::Build(BuildPress::TransferNothing),
        BackgroundColor(tokens::OPAQUE),
    ));
    let shade = surfaces::sheet(commands, surface);
    // A list somebody has worked on is not thrown away by a tap beside it:
    // Esc and the cross still close, and those are meant.
    let beside = if review.is_some_and(Review::edited) {
        BuildPress::TransferNothing
    } else {
        BuildPress::TransferClose
    };
    commands.entity(shade).insert(Press::Build(beside));
    commands.entity(at).add_child(shade);
    if let Some(asking) = review.and_then(Review::asking) {
        let over = question(commands, kit, lang, asking);
        commands.entity(at).add_child(over);
    }
}

/// The ink of a line by what it is. Under a title a plain line is muted.
fn tone_ink(tone: Tone, quiet: bool) -> Color {
    match tone {
        Tone::Warn => tokens::GOLD,
        Tone::Good if !quiet => tokens::INK,
        Tone::Good | Tone::Info => tokens::MUTED,
    }
}

/// A row of controls that wraps where the sheet is narrow.
fn bar(commands: &mut Commands, kit: Kit, children: &[Entity]) -> Entity {
    let id = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(id).add_children(children);
    id
}

/// The frame the review's list stands in, and the paste before it: what
/// the sheet has left once everything else in it has its room, whatever the
/// frame holds. Answers the frame, for the sheet's body, and the box inside
/// it that takes what it holds.
///
/// That box stands out of the flow: a sheet that is as tall as its content
/// asks every child how tall it would like to be, and a list in the flow
/// answers with all of its rows.
pub(in crate::buildui) fn list_frame(commands: &mut Commands, kit: Kit) -> (Entity, Entity) {
    let frame = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(LIST_LEAST),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
            BorderColor::all(tokens::BORDER),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    let inside = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                top: px_fixed(0.0),
                bottom: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(6.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(frame).add_child(inside);
    (frame, inside)
}

/// Something said in the middle of the list's frame.
fn centred(commands: &mut Commands, frame: Entity, said: Entity) {
    let holder = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(holder).add_child(said);
    commands.entity(frame).add_child(holder);
}

/// A virtual list in the frame, where it was left, beside a bar that shows
/// only while the list runs past the frame.
fn listed(commands: &mut Commands, env: &Env, frame: Entity, which: List, content: Entity) {
    let metrics = env.lobby_metrics();
    let list = crate::lobby::scroller(commands, metrics, which, env.scrolled.get(which));
    crate::lobby::scrollbars::attach_stable(commands, frame, list, metrics);
    commands.entity(list).add_child(content);
}

/// The keys the dialog answers, in one muted line.
fn keys_line(commands: &mut Commands, kit: Kit, said: &str) -> Entity {
    surfaces::prose(commands, kit, said, true)
}

/// The Paste button.
fn paste_button(commands: &mut Commands, kit: Kit, lang: Lang, weight: Weight) -> Entity {
    controls::button_with_icon(
        commands,
        kit,
        sign::PASTE,
        Phrase::PasteFromClipboard.text(lang),
        weight,
        Live::Yes,
        None,
        Press::Build(BuildPress::ImportPaste),
    )
}

/// The Close button, with Esc on it.
fn close_button(commands: &mut Commands, kit: Kit, lang: Lang, weight: Weight) -> Entity {
    controls::button(
        commands,
        kit,
        Phrase::TransferClose.text(lang),
        weight,
        Live::Yes,
        Some("Esc"),
        Press::Build(BuildPress::TransferClose),
    )
}

fn print_summary(review: &Review, lang: Lang) -> Option<String> {
    use baylee_core::preset::Finish;
    let (mut prints, mut foils, mut etched) = (0u64, 0u64, 0u64);
    for row in review.rows() {
        let c = &row.card;
        let n = u64::from(c.count);
        if c.set.is_some() || c.scryfall_id.is_some() {
            prints += n;
        }
        match c.finish {
            Some(Finish::Foil) => foils += n,
            Some(Finish::Etched) => etched += n,
            _ => {}
        }
    }
    (prints + foils + etched > 0).then(|| {
        Phrase::ImportPrintSummary.fill(
            lang,
            &[&prints.to_string(), &foils.to_string(), &etched.to_string()],
        )
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn file_action(commands: &mut Commands, kit: Kit, assist: &Assist, body: &mut Vec<Entity>) {
    use crate::lobby::assistant::{Action, public_file::Status};
    use baylee_client_core::assistant::Task;
    let lang = kit.lang();
    let state = assist.deck.file.status();
    let loading = state == Status::Loading;
    if state != Status::Idle {
        let text = if loading {
            Phrase::ImportFetching
        } else {
            Phrase::ImportFetchFailed
        };
        body.push(controls::label(
            commands,
            kit,
            text.text(lang),
            kit.m.small,
            if loading { tokens::MUTED } else { tokens::GOLD },
        ));
    }
    let (title, action) = if loading {
        (Phrase::AssistCancel, Action::Cancel(Task::Deck))
    } else {
        (Phrase::ImportFetch, Action::LoadFile)
    };
    body.push(controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::LINK,
        title.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        Press::Assist(action),
    ));
}

// ------------------------------------------------------- nothing read yet

/// Before a deck was read: where to paste, or the text that was no deck.
fn paste_face(
    commands: &mut Commands,
    env: &Env,
    (importing, assist): (&Importing, Option<&Assist>),
    lines: &[Line],
    body: &mut Vec<Entity>,
    footer: &mut Vec<Entity>,
) {
    let kit = env.kit;
    let lang = env.lang();
    if importing.pasted().trim().is_empty() {
        let (frame, inside) = list_frame(commands, kit);
        let paste = paste_button(commands, kit, lang, Weight::Primary);
        let said = states::empty(
            commands,
            kit,
            sign::PASTE,
            Phrase::ImportHowTo.text(lang),
            Some(paste),
        );
        if crate::filepick::AVAILABLE {
            let choose = controls::button_with_icon(
                commands,
                kit,
                sign::FOLDER,
                Phrase::ImportChooseFile.text(lang),
                Weight::Secondary,
                Live::Yes,
                None,
                Press::Build(BuildPress::ImportChoose),
            );
            commands.entity(said).add_child(choose);
        }
        // A page reaches its own gateway and the card pictures, no file of
        // anybody else's.
        if cfg!(not(target_arch = "wasm32")) {
            let reads = controls::label(
                commands,
                kit,
                Phrase::ImportFileHint.text(lang),
                kit.m.small,
                tokens::MUTED,
            );
            commands.entity(said).add_child(reads);
        }
        if crate::filepick::takes_drops() {
            let drop = controls::label(
                commands,
                kit,
                Phrase::ImportDropHint.text(lang),
                kit.m.small,
                tokens::MUTED,
            );
            commands.entity(said).add_child(drop);
        }
        centred(commands, inside, said);
        body.push(frame);
        if !matches!(importing.stage(), Stage::Empty) {
            // A dropped file that was no text.
            self::said(commands, kit, body, lines);
        }
        footer.push(close_button(commands, kit, lang, Weight::Secondary));
    } else {
        // Text that is no deck: shown as it came, with what is wrong with
        // it, and the assistant where it may read it instead.
        if importing.file_request().is_some() {
            body.push(file_tile(commands, kit, importing.pasted().trim()));
        } else {
            let (frame, inside) = list_frame(commands, kit);
            raw_text(commands, kit, inside, importing.pasted());
            body.push(frame);
        }
        said(commands, kit, body, lines);
        if let Some(assist) = assist {
            if importing.file_request().is_some() {
                #[cfg(not(target_arch = "wasm32"))]
                file_action(commands, kit, assist, body);
            } else {
                body.push(assist_block(commands, kit, lang, assist));
            }
        }
        footer.push(close_button(commands, kit, lang, Weight::Secondary));
        footer.push(controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::TRASH,
            Phrase::ImportClear.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Build(BuildPress::ImportClear),
        ));
        footer.push(paste_button(commands, kit, lang, Weight::Primary));
    }
    if importing.pasted().is_empty() {
        body.push(keys_line(commands, kit, Phrase::ImportKeys.text(lang)));
    }
}

fn file_tile(commands: &mut Commands, kit: Kit, url: &str) -> Entity {
    let frame = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(16.)),
                row_gap: kit.m.px(6.),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::ACCENT.with_alpha(0.08)),
            BorderColor::all(tokens::ACCENT.with_alpha(0.38)),
            Pickable::IGNORE,
        ))
        .id();
    let name = url.rsplit('/').next().unwrap_or(url);
    for (text, ink, size) in [
        (name, tokens::INK, kit.m.text),
        (url, tokens::MUTED, kit.m.small),
    ] {
        commands.spawn((
            Text::new(text),
            tf(kit.fonts, size),
            TextColor(ink),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            Node {
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(frame),
        ));
    }
    frame
}

/// A line with its mark before it, the words wrapping beside the mark. A
/// line the model indented stands under the line before it, with no mark of
/// its own.
///
/// The words are a block as wide as the line less the mark's column (the
/// line's own padding), and the mark stands in that padding: a row that
/// shared its width out between the two was measured a line short where the
/// sheet is as tall as its lines, and the report scrolled by a few pixels.
fn marked_line(commands: &mut Commands, kit: Kit, line: &Line) -> Entity {
    let m = kit.m;
    let under = line.text.starts_with("  ");
    let (mark, ink) = match line.tone {
        Tone::Good => (sign::GOOD, tokens::GAIN),
        Tone::Warn => (mark::WARN, tokens::GOLD),
        Tone::Info => (sign::INFO, tokens::MUTED),
    };
    // One column for every mark, so the words of every line begin together.
    let column = (m.small * 1.4).round();
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::left(px_fixed(column + m.scaled(8.0))),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !under {
        let lead = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    top: px_fixed(0.0),
                    width: px_fixed(column),
                    // The first line's height, so the mark stands beside it.
                    height: px_fixed((m.small * crate::hud::UI_SCALE * 1.2).round()),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let icon = glyph(commands, kit, mark, m.small * 0.95, ink);
        commands.entity(lead).add_child(icon);
        commands.entity(row).add_child(lead);
    }
    let words = commands
        .spawn((
            Text::new(line.text.trim_start()),
            tf(kit.fonts, m.small),
            TextColor(tone_ink(line.tone, false)),
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(words);
    row
}

/// The dialog's lines, each with its mark.
fn said(commands: &mut Commands, kit: Kit, body: &mut Vec<Entity>, lines: &[Line]) {
    for line in lines {
        body.push(marked_line(commands, kit, line));
    }
}

// --------------------------------------------------------------- the review

/// The read deck, under the player's hands.
#[allow(clippy::too_many_lines)] // one face, read top to bottom
fn review_face(
    commands: &mut Commands,
    env: &Env,
    (importing, review, assist): (&Importing, &Review, Option<&Assist>),
    notes: &[Line],
    body: &mut Vec<Entity>,
    footer: &mut Vec<Entity>,
) {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let totals = review.totals(deck);
    let typing = env.ui().nav == Nav::Field;
    let in_search = typing && deck.focus() == BuildField::ImportSearch;

    // ---- the deck's name, and what the whole list answers to
    let name = if review.merge() {
        merge_target(
            commands,
            kit,
            &Phrase::ImportAddingTo.fill(lang, &[deck.name()]),
        )
    } else {
        crate::lobby::text_field(
            commands,
            kit.fonts,
            env.lobby_metrics(),
            "",
            &FieldLook {
                buffer: review.name(),
                focused: typing && deck.focus() == BuildField::ImportName,
                mask: None,
                press: Press::Build(BuildPress::FocusBuild(BuildField::ImportName)),
                lead: Some(mark::PEN),
                hint: Some(Phrase::ImportedDeckName.text(lang)),
                tail: None,
            },
        )
    };
    commands.entity(name).insert(Node {
        flex_grow: 1.0,
        flex_basis: m.px(220.0),
        min_width: px_fixed(0.0),
        flex_direction: FlexDirection::Column,
        ..default()
    });
    let paste = controls::button_with_icon(
        commands,
        kit,
        sign::PASTE,
        Phrase::PasteFromClipboard.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (
            Press::Build(BuildPress::ImportPaste),
            crate::lobby::HoverHint(Phrase::ImportPasteOver.text(lang).to_string()),
        ),
    );
    let clear = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::TRASH,
        Phrase::ImportClear.text(lang),
        Weight::Ghost,
        Live::Yes,
        None,
        (
            Press::Build(BuildPress::ImportClear),
            crate::lobby::HoverHint(Phrase::ImportClearTip.text(lang).to_string()),
        ),
    );
    let reset = if review.edited() {
        controls::button_with_icon(
            commands,
            kit,
            sign::UNDO,
            Phrase::ImportReset.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            (
                Press::Build(BuildPress::ImportReset),
                crate::lobby::HoverHint(Phrase::ImportResetTip.text(lang).to_string()),
            ),
        )
    } else if matches!(
        importing.stage(),
        Stage::Ready {
            by: baylee_client_core::deckbuilder::transfer::Reader::Assistant,
            ..
        }
    ) {
        controls::button_with_icon(
            commands,
            kit,
            sign::UNDO,
            Phrase::ImportUndoAssistant.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Assist(crate::lobby::assistant::Action::Undo(
                baylee_client_core::assistant::Task::Deck,
            )),
        )
    } else {
        controls::button_with_icon(
            commands,
            kit,
            sign::UNDO,
            Phrase::ImportReset.text(lang),
            Weight::Ghost,
            Live::No(Phrase::ImportResetNothing.text(lang)),
            None,
            (),
        )
    };
    body.push(bar(commands, kit, &[name, paste, clear, reset]));

    // ---- which rows, the search, and the text as it was pasted
    let count = |n: usize| n.to_string();
    let all = controls::chip(
        commands,
        kit,
        &Phrase::ImportShowAll.fill(lang, &[&count(totals.rows)]),
        review.shown() == Shown::All,
        None,
        false,
        Press::Build(BuildPress::ImportShow(Shown::All)),
    );
    let unknown = controls::chip(
        commands,
        kit,
        &Phrase::ImportShowUnknown.fill(lang, &[&count(totals.unknown)]),
        review.shown() == Shown::Unknown,
        None,
        false,
        Press::Build(BuildPress::ImportShow(Shown::Unknown)),
    );
    let stubs = controls::chip(
        commands,
        kit,
        &Phrase::ImportShowStubs.fill(lang, &[&count(totals.waiting)]),
        review.shown() == Shown::Waiting,
        None,
        false,
        (
            Press::Build(BuildPress::ImportShow(Shown::Waiting)),
            crate::lobby::HoverHint(Phrase::ImportShowStubsTip.text(lang).to_string()),
        ),
    );
    let search = crate::lobby::text_field(
        commands,
        kit.fonts,
        env.lobby_metrics(),
        "",
        &FieldLook {
            buffer: review.search(),
            focused: in_search,
            mask: None,
            press: Press::Build(BuildPress::FocusBuild(BuildField::ImportSearch)),
            lead: Some(crate::hud::glyph::MAGNIFIER),
            hint: Some(
                if review.replacing().is_some() {
                    Phrase::ImportReplaceHint
                } else {
                    Phrase::ImportSearchHint
                }
                .text(lang),
            ),
            tail: review.searching().then_some(FieldTail {
                glyph: mark::CLOSE,
                press: Press::Build(BuildPress::ImportSearchClose),
                lit: false,
            }),
        },
    );
    commands.entity(search).insert(Node {
        flex_grow: 1.0,
        flex_basis: m.px(220.0),
        min_width: px_fixed(0.0),
        flex_direction: FlexDirection::Column,
        ..default()
    });
    let raw = icon_button(
        commands,
        kit,
        sign::TEXT,
        review.raw(),
        (
            Press::Build(BuildPress::ImportRaw),
            crate::lobby::HoverHint(Phrase::ImportRawTextTip.text(lang).to_string()),
        ),
    );
    body.push(bar(commands, kit, &[all, unknown, stubs, search, raw]));

    // ---- the list: the rows, what the search found, or the pasted text
    let (frame, inside) = list_frame(commands, kit);
    if review.raw() {
        raw_text(commands, kit, inside, importing.pasted());
    } else if review.searching() {
        found(commands, env, inside, review);
    } else {
        let sections = review.sections(deck);
        if sections.is_empty() {
            let (mark, said) = match review.shown() {
                Shown::All => (
                    crate::hud::glyph::LIBRARY,
                    Phrase::ImportListEmpty.text(lang).to_string(),
                ),
                Shown::Unknown => (
                    mark::CHECK,
                    Phrase::ImportNoneUnknown.text(lang).to_string(),
                ),
                Shown::Waiting => (mark::CHECK, Phrase::ImportNoneStubs.text(lang).to_string()),
            };
            let said = states::empty(commands, kit, mark, &said, None);
            centred(commands, inside, said);
        } else {
            let content = virtual_rows::import_rows(commands, env, &sections);
            listed(commands, env, inside, List::ImportRows, content);
        }
    }
    body.push(frame);

    // ---- what else the reading said, and the assistant where it may help
    said(commands, kit, body, notes);
    if let Some(assist) = assist {
        body.push(assist_block(commands, kit, lang, assist));
    }

    // ---- a new deck, or into the one in the builder
    if deck.import_has_deck() {
        let tips = [
            Phrase::ImportReplaces.text(lang),
            Phrase::ImportIntoDeckTip.text(lang),
        ];
        let mode = controls::segmented(
            commands,
            kit,
            &[
                Phrase::ImportAsNew.text(lang),
                Phrase::ImportIntoDeck.text(lang),
            ],
            usize::from(review.merge()),
            |i| {
                (
                    Press::Build(BuildPress::ImportMerge(i == 1)),
                    crate::lobby::HoverHint(tips[i].to_string()),
                )
            },
        );
        body.push(bar(commands, kit, &[mode]));
    }
    body.push(keys_line(
        commands,
        kit,
        if in_search {
            Phrase::ImportSearchKeys
        } else {
            Phrase::ImportKeys
        }
        .text(lang),
    ));

    footer.push(close_button(commands, kit, lang, Weight::Secondary));
    let take = Phrase::ImportTakeCount.fill(lang, &[&totals.taking.to_string()]);
    footer.push(if totals.taking > 0 {
        controls::button_with_icon(
            commands,
            kit,
            mark::CHECK,
            &take,
            Weight::Primary,
            Live::Yes,
            None,
            Press::Build(BuildPress::ImportTake),
        )
    } else {
        controls::button_with_icon(
            commands,
            kit,
            mark::CHECK,
            &take,
            Weight::Primary,
            Live::No(Phrase::ImportNothingToTake.text(lang)),
            None,
            (),
        )
    });
}

/// Where the deck's name stands while the rows go into the deck in the
/// builder: a box of the name field's size that takes no caret, saying which
/// deck that is. The same room, so choosing the other way moves nothing.
fn merge_target(commands: &mut Commands, kit: Kit, said: &str) -> Entity {
    let m = kit.m;
    let column = commands.spawn((Node::default(), Pickable::IGNORE)).id();
    let boxed = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: px_fixed(m.control),
                align_items: AlignItems::Center,
                column_gap: m.px(8.0),
                padding: UiRect::axes(px_fixed(m.pad * 0.72), px_fixed(2.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.35)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    let icon = glyph(
        commands,
        kit,
        crate::hud::glyph::LIBRARY,
        m.small,
        tokens::MUTED,
    );
    let words = cell(commands, kit, said, m.text, tokens::MUTED, false);
    commands.entity(boxed).add_children(&[icon, words]);
    commands.entity(column).add_child(boxed);
    column
}

/// The pasted text in the list's frame, as it came.
fn raw_text(commands: &mut Commands, kit: Kit, frame: Entity, pasted: &str) {
    let scroller = commands
        .spawn((
            surfaces::SheetScroller,
            Role::Scroll,
            Pickable::default(),
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_height: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(8.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    let text = commands
        .spawn((
            Text::new(cut_to_lines(pasted, RAW_LINES)),
            tf(kit.fonts, kit.m.small),
            TextColor(tokens::INK),
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(scroller).add_child(text);
    let band = crate::lobby::scrollbars::band_when_needed(commands, scroller, false);
    commands
        .entity(band)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px_fixed(0.0);
            node.min_height = px_fixed(0.0);
        });
    commands.entity(frame).add_child(band);
}

/// What the search found, in the list's place: what it is looking for, the
/// way back to the list, and the cards.
fn found(commands: &mut Commands, env: &Env, frame: Entity, review: &Review) {
    let kit = env.kit;
    let lang = env.lang();
    let replaced = review
        .replacing()
        .and_then(|at| review.rows().get(at))
        .map(|row| row.card.name.as_str());
    let what = match replaced {
        Some(name) => Phrase::ImportReplacing.fill(lang, &[name]),
        None => Phrase::ImportAdding.text(lang).to_string(),
    };
    let mark = glyph(
        commands,
        kit,
        crate::hud::glyph::MAGNIFIER,
        kit.m.small,
        if replaced.is_some() {
            tokens::GOLD
        } else {
            tokens::READY
        },
    );
    let said = cell(commands, kit, &what, kit.m.small, tokens::INK, false);
    commands.entity(said).insert(Node {
        flex_grow: 1.0,
        flex_basis: px_fixed(0.0),
        min_width: px_fixed(0.0),
        overflow: Overflow::clip_x(),
        ..default()
    });
    let back = link(
        commands,
        kit,
        Phrase::ImportBackToList.text(lang),
        Press::Build(BuildPress::ImportSearchClose),
    );
    let head = line(commands, kit, &[mark, said, back]);
    commands
        .entity(head)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_shrink = 0.0;
            node.padding = UiRect::horizontal(px_fixed(6.0));
        });
    commands.entity(frame).add_child(head);
    if review.results().is_empty() {
        // Nothing typed and no near spelling, or words no card answers to.
        let none = if review.search().text().trim().is_empty() {
            Phrase::ImportNoNear
        } else {
            Phrase::ImportNoResults
        };
        let said = states::empty(
            commands,
            kit,
            crate::hud::glyph::MAGNIFIER,
            none.text(lang),
            None,
        );
        centred(commands, frame, said);
    } else {
        let content = virtual_rows::import_found(commands, env, review.results());
        listed(commands, env, frame, List::ImportFound, content);
    }
}

/// The question before an import that loses something: what is lost, the
/// way back to the list, and the import.
fn question(commands: &mut Commands, kit: Kit, lang: Lang, asking: Asking) -> Entity {
    let mut body = Vec::new();
    if asking.unknown > 0 {
        body.push(surfaces::prose(
            commands,
            kit,
            &Phrase::ImportAskUnknown.fill(lang, &[&asking.unknown.to_string()]),
            false,
        ));
    }
    if asking.unsaved {
        body.push(surfaces::prose(
            commands,
            kit,
            Phrase::ImportAskUnsaved.text(lang),
            false,
        ));
    }
    let back = controls::button(
        commands,
        kit,
        Phrase::ImportBackToList.text(lang),
        Weight::Secondary,
        Live::Yes,
        Some("Esc"),
        Press::Build(BuildPress::ImportAskDismiss),
    );
    let go = controls::button_with_icon(
        commands,
        kit,
        mark::CHECK,
        Phrase::ImportTake.text(lang),
        Weight::Primary,
        Live::Yes,
        Some("Enter"),
        Press::Build(BuildPress::ImportGo),
    );
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Small,
        SheetHeader::new(Phrase::ImportAskTitle.text(lang)).icon_colored(mark::WARN, tokens::GOLD),
        &body,
        &[back, go],
        (),
    );
    commands
        .entity(surface)
        .insert(Press::Build(BuildPress::TransferNothing));
    let shade = surfaces::sheet(commands, surface);
    commands.entity(shade).insert((
        // Over the dialog it asks about (a sheet's own layer, plus one).
        GlobalZIndex(tokens::z::SHEET + 1),
        Press::Build(BuildPress::ImportAskDismiss),
    ));
    shade
}

// --------------------------------------------------------------- the report

/// The most pictures the report shows; the deck shows the rest.
const PICTURED: usize = 18;

/// The deck's cards no game takes, with their pictures: how many, that they
/// are kept, and a press on each to replace it. `None` where every card plays.
fn waiting_cards(commands: &mut Commands, env: &Env) -> Option<Entity> {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let copies = deck.counts().waiting;
    if copies == 0 {
        return None;
    }
    let sign = glyph(
        commands,
        kit,
        crate::hud::glyph::HOURGLASS,
        m.text,
        tokens::DANGER,
    );
    let many = words(
        commands,
        kit,
        &Phrase::DecksUnplayable.fill_count(lang, copies as usize, &[]),
        m.text,
        tokens::DANGER,
    );
    let head = line(commands, kit, &[sign, many]);
    let hint = surfaces::prose(commands, kit, Phrase::ImportWaitingHint.text(lang), true);
    let comes = deck.waiting_slots().into_iter().any(|slot| {
        let why = deck.card(slot).and_then(PoolCard::waiting);
        why.is_some_and(|why| why.soon().is_some())
    });
    let soon = comes.then(|| {
        let said = surfaces::prose(commands, kit, Phrase::CardsSoon.text(lang), true);
        commands.entity(said).insert(waiting::Soon);
        said
    });
    // Rows of one length: eight cards are four and four, not seven and one.
    let (wide, most) = if m.touch() { (76.0, 8) } else { (104.0, 7) };
    let pictures: Vec<Entity> = deck
        .waiting_slots()
        .into_iter()
        .take(PICTURED)
        .filter_map(|slot| {
            let card = deck.card(slot)?;
            let hover = print_hover(deck, card, None, lang);
            let picture = crate::lobby::thumbnails::spawn_sized(
                commands,
                &hover,
                m.px(wide),
                m.px(wide * 7.0 / 5.0),
                px_fixed(6.0),
            );
            commands.entity(picture).insert((
                hover,
                Press::Build(BuildPress::Replace(slot)),
                Pickable::default(),
            ));
            let copies = deck.copies_everywhere(slot);
            if copies > 1 {
                let badge = copies_badge(commands, kit, copies);
                commands.entity(picture).add_child(badge);
            }
            Some(picture)
        })
        .collect();
    let rows = pictures.len().div_ceil(most).max(1);
    let across = pictures.len().div_ceil(rows);
    let grid = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                max_width: m.px((wide + 10.0) * across as f32),
                align_self: AlignSelf::Center,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: m.px(10.0),
                row_gap: m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&pictures)
        .id();
    Some(
        commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: m.px(8.0),
                    padding: UiRect::all(m.px(12.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(waiting::GROUND),
                BorderColor::all(tokens::MISSING),
                Pickable::IGNORE,
            ))
            .add_children(&[head, hint])
            .add_children(soon.as_slice())
            .add_child(grid)
            .id(),
    )
}

/// How many copies the deck holds, at the picture's foot.
fn copies_badge(commands: &mut Commands, kit: Kit, copies: u32) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px_fixed(0.0),
                bottom: px_fixed(0.0),
                padding: UiRect::axes(px_fixed(6.0), px_fixed(1.0)),
                border_radius: BorderRadius::top_left(px_fixed(6.0))
                    .with_bottom_right(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(tokens::MISSING),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(format!("\u{d7}{copies}")),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::MISSING_INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

/// A finished import's buttons: another one, the missing cards' replacement
/// where there are any, or Close, which Enter presses.
fn done_foot(commands: &mut Commands, env: &Env, footer: &mut Vec<Entity>) {
    let (kit, lang) = (env.kit, env.lang());
    footer.push(controls::button_with_icon(
        commands,
        kit,
        sign::PASTE,
        Phrase::ImportAnother.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Build(BuildPress::ImportAnother),
    ));
    if let Some(&first) = env.deck().waiting_slots().first() {
        footer.push(controls::button(
            commands,
            kit,
            Phrase::DeckRepair.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Build(BuildPress::Replace(first)),
        ));
    }
    footer.push(close_button(commands, kit, lang, Weight::Primary));
}
