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
    _width: f32,
    drawn: &mut Drawn,
    lists: &mut Query<(&mut LogFollow, &mut ScrollPosition), With<LogList>>,
    nodes: &Query<&ComputedNode>,
    spacers: &mut Query<&mut Node, With<logpanel::virtual_list::LogSpacer>>,
    folds: Option<&logpanel::LogFolds>,
) {
    let inks = frame.inks();
    let game_open = duel.is_some();
    if let (Some(root), Some(rail), Some(head)) = (drawn.root, drawn.rail, drawn.head) {
        let key = key_of(&(
            machine.revision(),
            &ui.view,
            game_open,
            drawn.rest.hold,
            ui.chip_menu,
            ui.walking,
            &ui.older,
            ui.minimised,
            machine.online(),
        ));
        if drawn.head_key != key || drawn.chrome.as_ref().is_none_or(rail::Chrome::waiting) {
            drawn.head_key = key;
            let chrome = drawn.chrome.get_or_insert_with(|| {
                rail::mount(
                    commands,
                    fonts,
                    lang,
                    frame,
                    root,
                    rail,
                    head,
                    machine.me().guest,
                )
            });
            let mut tabs = head::tabs(machine, &ui.view, game_open, lang);
            if drawn.rest.hold {
                tabs.sort_by_key(|t| {
                    chrome
                        .order
                        .iter()
                        .position(|v| v == &t.view)
                        .unwrap_or(usize::MAX)
                });
            }
            chrome.paint(commands, fonts, lang, &inks, machine, ui, &tabs);
        }
    }
    if let Some(sub) = drawn.sub {
        let key = key_of(&(&ui.older, machine.has_older_tables()));
        let armed = match &ui.older {
            Some(Older::List) => ui.older_armed == Some(None),
            Some(Older::Table(game)) => {
                ui.older_armed.as_ref().and_then(Option::as_ref) == Some(game)
            }
            _ => false,
        };
        let open = ui.older.is_some() && !ui.minimised;
        if drawn.sub_open != open {
            display(commands, sub, open);
            drawn.sub_open = open;
        }
        if key != drawn.sub_key {
            drawn.sub_key = key;
            for old in drawn.sub_rows.drain(..) {
                commands.entity(old).try_despawn();
            }
            if let Some(view) = &ui.older {
                drawn.sub_rows = older::bar(commands, fonts, lang, machine, ui, view, &inks);
                commands.entity(sub).add_children(&drawn.sub_rows);
            }
        } else if drawn.sub_armed != armed
            && let Some(&button) = drawn.sub_rows.get(2)
        {
            older::confirm(
                commands,
                button,
                fonts,
                lang,
                &inks,
                matches!(ui.older, Some(Older::Table(_))),
                armed,
            );
        }
        drawn.sub_armed = armed;
    }
    if let Some(note) = drawn.note {
        // While one searches over a phone's keyboard, the strip is for what was found.
        let words = trouble
            .map(super::super::standing::Trouble::phrase)
            .or_else(|| {
                // That all is well, or will be in a moment, stands behind the lock.
                let failed = super::super::vault_access::SyncStatus::Failed;
                let backup = backup.filter(|s| *s == failed && !drawn.editor.searches);
                backup.map(super::super::vault_access::SyncStatus::phrase)
            })
            .filter(|_| ui.tab() != ChatTab::Log && ui.older.is_none())
            .map_or("", |p| p.text(lang));
        let (id, said) = drawn.note_text.get_or_insert_with(|| {
            let text = commands
                .spawn((
                    Text::default(),
                    tf(fonts, z(10.5)),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(note).add_child(text);
            (text, String::new())
        });
        if words != said {
            words.clone_into(said);
            commands.entity(*id).insert(Text::new(words));
            display(commands, note, !words.is_empty());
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
        let hidden = ui.minimised || ui.older.is_some() || ui.tab() == ChatTab::Log;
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
