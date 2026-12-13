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
    ui: &ChatUi,
    duel: Option<&Duel>,
    texts: Option<&crate::cardtext::CardTexts>,
    frame: Frame,
    drawn: &mut Drawn,
    lists: &mut Query<(&mut LogFollow, &mut ScrollPosition), With<LogList>>,
    nodes: &Query<&ComputedNode>,
    spacers: &mut Query<&mut Node, With<logpanel::virtual_list::LogSpacer>>,
    folds: Option<&logpanel::LogFolds>,
) {
    let inks = frame.inks();
    let game_open = duel.is_some();
    let tabs = drawn_tabs(machine, game_open);
    // The head.
    if let Some(head) = drawn.head {
        let counts: Vec<(ChatTab, u32, bool)> = tabs
            .iter()
            .map(|t| {
                if t.is_chat() {
                    let (n, urgent) = machine.unread_where(&tab_filter(machine, ui, *t));
                    (*t, n, urgent)
                } else {
                    (*t, 0, false)
                }
            })
            .collect();
        let guest = machine.me().guest;
        let key = key_of(&(
            counts.clone(),
            ui.tab,
            lang as u8,
            ui.filters.is_some(),
            guest,
        ));
        if key != drawn.head_key {
            drawn.head_key = key;
            commands.entity(head).despawn_children();
            let kids = head_parts(commands, fonts, lang, &counts, ui.tab, frame, guest);
            commands.entity(head).add_children(&kids);
        }
    }
    // The Group tab's bar.
    if let Some(sub) = drawn.sub {
        let groups: Vec<(String, String, u32)> = machine
            .contacts()
            .groups
            .iter()
            .map(|g| {
                let conv = Conv::Group { id: g.id.clone() };
                let unread = machine.conversation(&conv).map_or(0, |c| c.unread);
                (g.id.clone(), g.name.clone(), unread)
            })
            .collect();
        let shown = shown_group(machine, ui);
        let key = key_of(&(
            ui.tab == ChatTab::Group,
            groups.clone(),
            shown.clone(),
            ui.group_menu,
            lang as u8,
        ));
        if key != drawn.sub_key {
            drawn.sub_key = key;
            commands.entity(sub).despawn_children();
            if ui.tab == ChatTab::Group {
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
                let kids = group_bar(
                    commands,
                    fonts,
                    lang,
                    machine,
                    &groups,
                    shown.as_deref(),
                    ui.group_menu,
                    &inks,
                );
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
        let conv = tab_conv(machine, ui, ui.tab);
        let to = conv.as_ref().and_then(|c| machine.encrypted_to(c));
        let verified = conv
            .as_ref()
            .and_then(|c| c.partner(&machine.me().tag))
            .is_some_and(|t| machine.safety(t).is_some_and(|s| s.verified));
        let show_note = ui.tab != ChatTab::Log
            && (backup.is_some() || conv.as_ref().is_some_and(|c| !matches!(c, Conv::Global)));
        let key = key_of(&(
            conv.as_ref().map(ToString::to_string),
            to,
            verified,
            backup,
            show_note,
            lang as u8,
        ));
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
                let ink = if verified { inks.accent } else { inks.soft };
                let lock = commands
                    .spawn((
                        Text::new(glyph::LOCK.to_string()),
                        icon_tf(fonts, z(8.5)),
                        TextColor(ink),
                        Pickable::IGNORE,
                    ))
                    .id();
                let text = commands
                    .spawn((
                        Text::new(words),
                        tf(fonts, z(10.5)),
                        TextColor(inks.soft),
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
        let c = machine.composer();
        let suggest: Vec<String> = c.suggestions().map_or_default(|s| {
            s.items
                .iter()
                .filter_map(|i| c.suggestion_label(i).map(str::to_string))
                .collect()
        });
        let highlight = c.suggestions().map_or(0, |s| s.highlight);
        let caret = c.buffer().cursor();
        let selection = c.buffer().selection();
        let key = key_of(&(
            c.text().to_string(),
            caret,
            selection,
            format!("{:?}", c.target()),
            ui.typing && ui.field == Field::Composer,
            suggest.clone(),
            highlight,
            lang as u8,
            ui.hint.map(|(p, _)| p as u8),
            ui.tab,
        ));
        if key != drawn.composer_key {
            drawn.composer_key = key;
            commands.entity(composer).despawn_children();
            let kids = composer_parts(
                commands, fonts, lang, machine, ui, &suggest, highlight, frame,
            );
            commands.entity(composer).add_children(&kids);
        }
    }
}
