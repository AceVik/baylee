//! Refresh the individual bands of a mounted chat window.

#[allow(clippy::wildcard_imports)]
use super::*;

/// Fills a window's parts, each only when what it shows changed.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // the window's parts and what they show
pub(super) fn fill(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    backup: Option<crate::social::vault_access::SyncStatus>,
    trouble: Option<crate::social::standing::Trouble>,
    ui: &ChatUi,
    duel: Option<&Duel>,
    texts: Option<&crate::cardtext::CardTexts>,
    frame: Frame,
    width: f32,
    drawn: &mut Drawn,
    lists: &mut Query<(&mut LogFollow, &mut ScrollPosition), With<LogList>>,
    nodes: &Query<&ComputedNode>,
    spacers: &mut Query<&mut Node, With<logpanel::virtual_list::LogSpacer>>,
    folds: Option<&logpanel::LogFolds>,
) {
    let inks = frame.inks();
    let game_open = duel.is_some();
    // The head.
    if let Some(head) = drawn.head {
        let tabs = head::tabs(machine, &ui.view, game_open, lang);
        let guest = machine.me().guest;
        let mut style = head::Style::new(
            width,
            frame,
            guest,
            &tabs,
            &ui.view,
            &machine.prefs().filter(ui.tab()),
            {
                let reading = ui
                    .older
                    .as_ref()
                    .is_some_and(|older| *older != Older::Talks);
                (reading || machine.has_older_tables(), reading)
            },
        );
        style.listing = ui.older == Some(Older::Talks);
        style.compact = ui.compact;
        style.folded = ui.minimised;
        style.searching = ui.history_find.is_some();
        style.presence = (!guest).then_some(if !machine.online() {
            ChatPhrase::ChatOffline
        } else if machine.quiet() {
            ChatPhrase::StatusDnd
        } else {
            use baylee_protocol::social::Status;
            match machine.status() {
                Status::Online => ChatPhrase::StatusOnline,
                Status::Away => ChatPhrase::StatusAway,
                Status::Invisible => ChatPhrase::StatusOffline,
                Status::Dnd => ChatPhrase::StatusDnd,
            }
        });
        let key = key_of(&(&tabs, &ui.view, lang as u8, &style));
        if key != drawn.head_key {
            drawn.head_key = key;
            commands.entity(head).despawn_children();
            let kids = head_parts(commands, fonts, lang, &tabs, &ui.view, &style);
            commands.entity(head).add_children(&kids);
        }
    }
    // The bar under the tabs: a group's, and what stands in a tab's place.
    if let Some(sub) = drawn.sub {
        let group = match &ui.view {
            ChatView::With(Conv::Group { id }) => Some((
                view_name(machine, &ui.view, lang),
                head::group_count(machine, id),
            )),
            _ => None,
        };
        let older = ui.older.as_ref();
        let key = key_of(&(
            &group,
            older.map(|view| (view, &ui.older_armed, machine.revision())),
            lang as u8,
        ));
        if key != drawn.sub_key {
            drawn.sub_key = key;
            commands.entity(sub).despawn_children();
            if group.is_some() || older.is_some() {
                commands.entity(sub).insert(Node {
                    display: Display::Flex,
                    height: zpx(SUB_H),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::horizontal(zpx(logpanel::LOG_PAD)),
                    border: UiRect::bottom(zpx(1.0)),
                    ..default()
                });
                let kids = match (older, &group) {
                    (Some(view), _) => older::bar(commands, fonts, lang, machine, ui, view, &inks),
                    (None, Some((name, count))) => {
                        group_bar(commands, fonts, lang, name, *count, &inks)
                    }
                    (None, None) => Vec::new(),
                };
                commands.entity(sub).add_children(&kids);
            } else {
                commands.entity(sub).insert(Node {
                    display: Display::None,
                    ..default()
                });
            }
        }
    }
    // The encryption's line.
    if let Some(note) = drawn.note {
        let conv = machine.view_conv(&ui.view);
        let to = conv.as_ref().and_then(|c| machine.encrypted_to(c));
        let verified = conv
            .as_ref()
            .and_then(|c| c.partner(&machine.me().tag))
            .is_some_and(|t| machine.safety_verified(t));
        let show_note = ui.tab() != ChatTab::Log
            && ui.older.is_none()
            && (backup.is_some()
                || trouble.is_some()
                || conv.as_ref().is_some_and(|c| !matches!(c, Conv::Global)));
        let key = key_of(&(&conv, to, verified, backup, trouble, show_note, lang as u8));
        if key != drawn.note_key {
            drawn.note_key = key;
            commands.entity(note).despawn_children();
            if show_note {
                // "End-to-end encrypted · Bob#0002 · 2 devices": a whisper
                // names its partner, a group or table counts its people.
                let partner = conv
                    .as_ref()
                    .and_then(|c| c.partner(&machine.me().tag))
                    .map(|t| machine.person(t).handle);
                let mut words = match to {
                    Some((people, devices)) if people > 0 => {
                        let who = partner.unwrap_or_else(|| {
                            if people == 1 {
                                ChatPhrase::NoteOnePerson.text(lang).to_string()
                            } else {
                                ChatPhrase::NotePeople.fill(lang, &[&people.to_string()])
                            }
                        });
                        let devices = if devices == 1 {
                            ChatPhrase::NoteOneDevice.text(lang).to_string()
                        } else {
                            ChatPhrase::NoteDevices.fill(lang, &[&devices.to_string()])
                        };
                        format!(
                            "{} · {who} · {devices}",
                            ChatPhrase::EncryptionTitle.text(lang)
                        )
                    }
                    _ => ChatPhrase::EncryptionTitle.text(lang).to_string(),
                };
                if let Some(backup) = backup {
                    if conv
                        .as_ref()
                        .is_none_or(|conv| matches!(conv, Conv::Global))
                    {
                        words = backup.phrase().text(lang).to_string();
                    } else {
                        words.push_str(" · ");
                        words.push_str(backup.phrase().text(lang));
                    }
                }
                // What keeps the chat from working stands in place of all of
                // it: nothing else about it matters until then.
                let (mark, ink, said) = match trouble {
                    Some(trouble) => {
                        words = trouble.phrase().text(lang).to_string();
                        (glyph::INFO, palette::CANDLE, palette::CANDLE)
                    }
                    None if verified => (glyph::LOCK, inks.accent, inks.soft),
                    None => (glyph::LOCK, inks.soft, inks.soft),
                };
                let lock = commands
                    .spawn((
                        Text::new(mark.to_string()),
                        icon_tf(fonts, z(8.5)),
                        TextColor(ink),
                        Pickable::IGNORE,
                    ))
                    .id();
                let text = commands
                    .spawn((
                        Text::new(words),
                        tf(fonts, z(10.5)),
                        TextColor(said),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(note).add_children(&[lock, text]);
                commands.entity(note).insert(Node {
                    display: Display::Flex,
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: zpx(6.0),
                    padding: UiRect::axes(zpx(logpanel::LOG_PAD), zpx(3.0)),
                    ..default()
                });
            } else {
                commands.entity(note).insert(Node {
                    display: Display::None,
                    ..default()
                });
            }
        }
    }
    // The list.
    if let Some(list) = drawn.list {
        fill_list(
            commands, fonts, lang, machine, ui, duel, texts, frame, drawn, list, lists, nodes,
            spacers, folds,
        );
    }
    // The composer.
    if let Some(composer) = drawn.composer {
        // An older table and the game's log are read, not written to.
        let hidden = ui.older.is_some() || ui.tab() == ChatTab::Log;
        if drawn.unwritable != hidden {
            drawn.unwritable = hidden;
            commands
                .entity(composer)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.display = if hidden { Display::None } else { Display::Flex };
                });
        }
        drawn
            .editor
            .sync(commands, composer, fonts, lang, machine, ui, frame);
    }
}
