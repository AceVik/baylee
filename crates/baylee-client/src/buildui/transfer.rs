//! The import and export dialogs, and the one system that touches the
//! clipboard and the file system for them.
//!
//! Every decision is `baylee_client_core::deckbuilder::transfer`'s; this is
//! the node tree over the builder, as the printing picker is, and the
//! effects a model cannot have: reading and writing the clipboard (through
//! `bevy_clipboard`, which is the system clipboard natively and the browser's
//! in a page), reading a deck file dropped on the window or chosen in the
//! system's dialog (`filepick`), and saving a file
//! (the player's downloads folder natively, a browser download in a page).
//!
//! The export dialog is drawn here; the import dialog, with its review of
//! the read deck, in [`import`].

mod import;
pub(super) use import::{import_dialog, list_frame};

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::filepick::{Answer, Kind};
use crate::lobby::List;
use crate::lobby::assistant::{Action, Assist, deck, draw};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{InputClass, Platform, ShellMetrics, TextSize, Viewport, px_fixed, tokens};
use baylee_client_core::assistant::{Task, Tier, TierOffer};
use baylee_client_core::deckbuilder::transfer::{
    Exporting, FormatId, Line, Said, Tone, Transfer, file_text, format_label,
};
use std::fmt::Write as _;

/// The most of a pasted or exported text the dialog shows, in lines. The
/// whole text is what is read or written; this is only the preview.
const PREVIEW_LINES: usize = 40;

/// An effect a button or a key asked for, carried out by [`act`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// Read the clipboard into the import box.
    Paste,
    /// Let the player choose a deck file.
    Choose,
    /// Put the export on the clipboard.
    Copy,
    /// Save the export as a file.
    Save,
}

fn kit_of(fonts: &UiFonts, metrics: crate::lobby::Metrics, lang: Lang) -> Kit<'_> {
    let width = match metrics.frame {
        crate::lobby::Frame::Phone => 390.0,
        crate::lobby::Frame::Compact => 640.0,
        crate::lobby::Frame::Narrow => 900.0,
        crate::lobby::Frame::Wide => 1400.0,
        crate::lobby::Frame::Vast => 1920.0,
    };
    let input = if metrics.finger || metrics.tap >= 44.0 {
        InputClass::Touch
    } else {
        InputClass::Pointer
    };
    Kit {
        fonts,
        m: ShellMetrics::of(
            Viewport {
                width,
                height: 800.0,
                platform: Platform::current(),
                input,
            },
            TextSize::default(),
        ),
        language: lang,
    }
}

fn format_chips(commands: &mut Commands, kit: Kit, selected: FormatId) -> Entity {
    let chips = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(6.0),
                row_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for format in FormatId::ALL {
        let chip = controls::chip(
            commands,
            kit,
            format_label(format, kit.lang()),
            format == selected,
            None,
            false,
            Press::Build(BuildPress::ExportFormat(format)),
        );
        commands.entity(chips).add_child(chip);
    }
    chips
}

/// The export dialog, over the whole builder or a deck's history: the deck
/// and the format being shown.
#[allow(clippy::too_many_arguments)] // where it is drawn, and what it shows
pub(crate) fn export_dialog(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: crate::lobby::Metrics,
    lang: Lang,
    deck: &DeckBuilder,
    exporting: &Exporting,
    scrolled: &Scrolled,
) -> Entity {
    let kit = kit_of(fonts, metrics, lang);
    let mut body = vec![format_chips(commands, kit, exporting.format)];
    let mut footer = Vec::new();
    let written = deck.export(exporting.format);
    let has_text = !written.text.trim().is_empty();
    if has_text {
        body.push(text_box(commands, kit, &written.text));
        said(commands, kit, &mut body, &deck.export_lines(&written, lang));
        body.push(surfaces::prose(
            commands,
            kit,
            Phrase::ExportKeys.text(lang),
            true,
        ));
    } else {
        body.push(surfaces::prose(
            commands,
            kit,
            Phrase::DeckIsEmpty.text(lang),
            true,
        ));
    }

    footer.push(controls::button(
        commands,
        kit,
        Phrase::TransferClose.text(lang),
        Weight::Secondary,
        Live::Yes,
        Some("Esc"),
        Press::Build(BuildPress::TransferClose),
    ));
    if has_text && can_save_files() {
        footer.push(controls::button_with_icon(
            commands,
            kit,
            '\u{f019}',
            Phrase::SaveToFile.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Build(BuildPress::ExportSave),
        ));
    }
    if has_text {
        footer.push(controls::button_with_icon(
            commands,
            kit,
            '\u{f0c5}',
            Phrase::CopyToClipboard.text(lang),
            Weight::Primary,
            Live::Yes,
            None,
            Press::Build(BuildPress::ExportCopy),
        ));
    }

    let surface = surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Medium,
        SheetHeader::new(Phrase::ExportTitle.text(lang))
            .icon('\u{f56e}')
            .close(Press::Build(BuildPress::TransferClose)),
        &body,
        &footer,
        (
            crate::lobby::Scrollable(List::Transfer),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::Transfer))),
        ),
    );
    commands
        .entity(surface)
        .insert(Press::Build(BuildPress::TransferNothing));
    let shade = surfaces::sheet(commands, surface);
    commands
        .entity(shade)
        .insert(Press::Build(BuildPress::TransferClose));
    shade
}

/// At most `most` lines of a text, and after them the count of the rest.
fn cut_to_lines(text: &str, most: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut shown = lines
        .iter()
        .take(most)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if lines.len() > most {
        let _ = write!(shown, "\n… +{}", lines.len() - most);
    }
    shown
}

/// The framed text of a nonempty export. At most
/// [`PREVIEW_LINES`] of it; the count of the rest after that. Keeps its text
/// inside the border with an on-demand scrollbar when the preview is taller
/// than the box.
fn text_box(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    let frame = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                min_height: kit.m.px(72.0),
                max_height: kit.m.px(260.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.55)),
            BorderColor::all(tokens::BORDER),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    let scroller = commands
        .spawn((
            surfaces::SheetScroller,
            crate::shellkit::Role::Scroll,
            Pickable::default(),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(12.0)),
                min_height: kit.m.px(70.0),
                max_height: kit.m.px(258.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    let shown = cut_to_lines(text, PREVIEW_LINES);
    let body = commands
        .spawn((
            Text::new(shown),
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
    commands.entity(scroller).add_child(body);
    let band = crate::lobby::scrollbars::band_when_needed(commands, scroller, false);
    commands.entity(frame).add_child(band);
    frame
}

/// The dialog's lines, coloured by what they are.
fn said(commands: &mut Commands, kit: Kit, body: &mut Vec<Entity>, lines: &[Line]) {
    for line in lines {
        let ink = match line.tone {
            Tone::Info => tokens::MUTED,
            Tone::Good => tokens::INK,
            Tone::Warn => tokens::GOLD,
        };
        let text = commands
            .spawn((
                Text::new(line.text.clone()),
                tf(kit.fonts, kit.m.small),
                TextColor(ink),
                Node {
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        body.push(text);
    }
}

/// Whether this build can save a file for the player: natively where there
/// is a downloads folder, and in a browser always.
pub(crate) fn can_save_files() -> bool {
    use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
    cfg!(target_arch = "wasm32") || user_dir(Kind::Downloads, Os::current(), &real_env).is_some()
}

/// A paste the clipboard has not answered yet.
#[derive(Default)]
pub(crate) struct Pending(Option<bevy::clipboard::ClipboardRead>);

/// Carries out what the dialogs asked for: the clipboard and the file
/// system, which the model cannot touch.
///
/// Reads the state before it writes it, because a `ResMut` taken on a quiet
/// frame marks the lobby changed and rebuilds the screen.
pub(crate) fn act(
    mut state: ResMut<LobbyState>,
    mut scrolled: ResMut<Scrolled>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut drops: MessageReader<bevy::window::FileDragAndDrop>,
    mut pending: Local<Pending>,
) {
    if let Some(answer) = pending
        .0
        .as_mut()
        .and_then(bevy::clipboard::ClipboardRead::poll_result)
    {
        pending.0 = None;
        if let Ok(text) = answer {
            paste(&mut state, &mut scrolled, &text);
        }
    }
    // A file dropped on the open import dialog is read as a paste is.
    for drop in drops.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = drop
            && matches!(state.lobby.builder().transfer(), Some(Transfer::Import(_)))
        {
            let answer = crate::filepick::read(path_buf, Kind::Deck.most());
            chosen(&mut state, &mut scrolled, answer);
        }
    }
    let importing = matches!(state.lobby.builder().transfer(), Some(Transfer::Import(_)));
    if !importing && state.files.awaits(Kind::Deck) {
        state.bypass_change_detection().files.leave(Kind::Deck);
    }
    if state.files.answered(Kind::Deck)
        && let Some(answer) = state.files.take(Kind::Deck)
    {
        chosen(&mut state, &mut scrolled, answer);
    }
    if state.transfer_asks.is_empty() {
        return;
    }
    let asks = std::mem::take(&mut state.transfer_asks);
    for ask in asks {
        match ask {
            Ask::Choose => {
                let title = Phrase::ImportChooseFile.text(state.lobby.lang());
                state.files.ask(Kind::Deck, title);
            }
            Ask::Paste => {
                let Some(clipboard) = clipboard.as_deref_mut() else {
                    continue;
                };
                let mut read = clipboard.fetch_text();
                match read.poll_result() {
                    Some(Ok(text)) => paste(&mut state, &mut scrolled, &text),
                    Some(Err(_)) => {}
                    None => pending.0 = Some(read),
                }
            }
            Ask::Copy => {
                let Some(Transfer::Export(exporting)) = state.lobby.builder().transfer() else {
                    continue;
                };
                let text = state.lobby.builder().export(exporting.format).text;
                let copied = clipboard
                    .as_deref_mut()
                    .is_some_and(|clipboard| clipboard.set_text(text).is_ok());
                state.lobby.builder_mut().export_said(if copied {
                    Said::Copied
                } else {
                    Said::CopyFailed
                });
            }
            Ask::Save => {
                let Some(Transfer::Export(exporting)) = state.lobby.builder().transfer() else {
                    continue;
                };
                let format = exporting.format;
                let deck = state.lobby.builder();
                let (name, text) = (deck.export_file_name(format), deck.export(format).text);
                let said = save(&name, format.media_type(), &text);
                state.lobby.builder_mut().export_said(said);
            }
        }
    }
}

/// Reads a text into the import dialog, its lists at their tops: what was
/// scrolled to belonged to the deck this one replaces.
fn paste(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled, text: &str) {
    state.lobby.builder_mut().import_paste(text);
    for list in [List::Transfer, List::ImportRows, List::ImportFound] {
        scrolled.set(list, 0.0);
    }
}

/// Reads a chosen file as a dropped one is.
fn chosen(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled, answer: Answer) {
    let builder = state.lobby.builder_mut();
    match answer {
        Answer::Chosen(bytes) => builder.import_file(file_text(&bytes).as_deref()),
        Answer::TooLarge => builder.import_too_large(),
        Answer::Unreadable | Answer::Video(_) => builder.import_file(None),
        Answer::Nothing => return,
        Answer::NoDialog => {
            state.lobby.tell_refusal(Phrase::ImportNoDialog, &[]);
            return;
        }
    }
    for list in [List::Transfer, List::ImportRows, List::ImportFound] {
        scrolled.set(list, 0.0);
    }
}

/// Saves an export where this platform keeps a player's files.
#[cfg(not(target_arch = "wasm32"))]
fn save(name: &str, _media_type: &str, text: &str) -> Said {
    use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
    let Some(dir) = user_dir(Kind::Downloads, Os::current(), &real_env) else {
        return Said::SaveFailed("no downloads folder".into());
    };
    match baylee_client_core::deckbuilder::transfer::save_to(&dir, name, text) {
        Ok(path) => Said::Saved(path.display().to_string()),
        Err(error) => Said::SaveFailed(error.to_string()),
    }
}

/// Hands the export to the browser as a download: an anchor with a
/// `download` name and a `data:` URL, clicked once and dropped.
#[cfg(target_arch = "wasm32")]
fn save(name: &str, media_type: &str, text: &str) -> Said {
    use wasm_bindgen::JsCast;
    let url = baylee_client_core::deckbuilder::transfer::data_url(media_type, text);
    let anchor = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.create_element("a").ok())
        .and_then(|element| element.dyn_into::<web_sys::HtmlAnchorElement>().ok());
    match anchor {
        Some(anchor) => {
            anchor.set_href(&url);
            anchor.set_download(name);
            anchor.click();
            Said::Downloaded(name.to_string())
        }
        None => Said::SaveFailed("no document".into()),
    }
}

/// What the import dialog shows of the assistant: drawn again when one of
/// them moves.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct AssistKey {
    #[cfg(not(target_arch = "wasm32"))]
    file: crate::lobby::assistant::public_file::Status,
    running: bool,
    progress: Option<(u16, u16)>,
    said: Option<Phrase>,
    hold: Option<Phrase>,
    tiers: Vec<TierOffer>,
    tier: Option<Tier>,
    via: Option<String>,
    privacy: Option<String>,
}

/// A public file, a paste eligible for AI review, or an active job or notice.
/// Where Central reads no decks its button is drawn off, its tooltip saying
/// why.
pub(super) fn assist_shown(state: &crate::lobby::LobbyState) -> bool {
    let assist = &state.assist;
    deck::wanted(state) || assist.core.running(Task::Deck) || assist.core.said(Task::Deck).is_some()
}

pub(super) fn assist_key(state: &crate::lobby::LobbyState) -> Option<AssistKey> {
    if !assist_shown(state) {
        return None;
    }
    let assist = &state.assist;
    let lang = state.lobby.lang();
    Some(AssistKey {
        #[cfg(not(target_arch = "wasm32"))]
        file: assist.deck.file.status(),
        running: assist.core.running(Task::Deck),
        progress: assist.progress(Task::Deck),
        said: assist.core.said(Task::Deck),
        hold: assist
            .off(Task::Deck)
            .or_else(|| assist.core.hold(Task::Deck)),
        tiers: assist.tiers().to_vec(),
        tier: assist.core.tier(),
        via: assist.via(lang),
        privacy: assist.privacy(lang),
    })
}

/// The assistant under the report: what it can do with the paste and the
/// button that asks it, or Cancel while it reads; the tiers, the progress
/// or the sentence it left; and, once, where the text goes.
fn assist_block(commands: &mut Commands, kit: Kit, lang: Lang, assist: &Assist) -> Entity {
    let m = kit.m;
    let running = assist.core.running(Task::Deck);
    let column = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(6.0),
                padding: UiRect::vertical(m.px(6.0)),
                border: UiRect::top(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(tokens::PRIMARY_EDGE.with_alpha(0.25)),
            Pickable::IGNORE,
        ))
        .id();
    let mark = glyph(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        m.small,
        tokens::ACCENT,
    );
    let offer = draw::wrapped(commands, kit, Phrase::AssistDeckOffer.text(lang));
    let ask = if running {
        controls::button(
            commands,
            kit,
            Phrase::AssistCancel.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Assist(Action::Cancel(Task::Deck)),
        )
    } else {
        // Off where Central reads no decks, its tooltip saying why; held
        // while the day is spent or another job runs.
        let live = assist
            .off(Task::Deck)
            .or_else(|| assist.core.hold(Task::Deck))
            .map_or(Live::Yes, |hold| Live::No(hold.text(lang)));
        controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::ASSIST,
            Phrase::AssistReadDeck.text(lang),
            Weight::Secondary,
            live,
            None,
            Press::Assist(Action::Send(Task::Deck)),
        )
    };
    let head = line(commands, kit, &[mark, offer, ask]);
    commands.entity(column).add_child(head);
    if assist.off(Task::Deck).is_some() {
        // No tiers, no provider and nothing sent: the button says why.
        return column;
    }
    let meta = draw::meta_row(commands, kit, assist, lang, Task::Deck, None);
    commands.entity(column).add_child(meta);
    if !running && let Some(privacy) = assist.privacy(lang) {
        let said = draw::wrapped(commands, kit, &privacy);
        commands.entity(column).add_child(said);
    }
    column
}
