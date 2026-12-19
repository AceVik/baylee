//! Search the seat's already projected log, never the underlying game state.
use super::{
    Duel, LOG_CLOSE_PT, LOG_LINE_PT, LOG_PAD, Lang, LogLine, LogPanel, Phrase, PlayerId, UiButton,
    UiFonts, btn_radius, glyph, icon_tf, palette, tf,
};
use baylee_client_core::gamelog::Topic;
use baylee_client_core::{cardsearch::Gesture, textbuf::TextBuffer};
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

/// The selected kind of visible log event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogFilter {
    /// All events.
    #[default]
    All,
    /// Events whose subject is the reading seat.
    Mine,
    /// Events showing a card or token link.
    Cards,
}
impl LogFilter {
    fn next(self) -> Self {
        match self {
            Self::All => Self::Mine,
            Self::Mine => Self::Cards,
            Self::Cards => Self::All,
        }
    }
    fn label(self) -> Phrase {
        match self {
            Self::All => Phrase::PanelLogFilterAll,
            Self::Mine => Phrase::PanelLogFilterMine,
            Self::Cards => Phrase::PanelLogFilterCards,
        }
    }
}

/// The log's own search field and filter; never shared with the zone browser.
#[derive(Resource, Default, Debug)]
pub struct LogSearch {
    field: TextBuffer,
    filter: LogFilter,
    pub(crate) topic: Option<Topic>,
    focused: bool,
    finish_key: bool,
    epoch: u64,
    game: Option<(
        String,
        Option<PlayerId>,
        Option<baylee_client_core::replay::Perspective>,
    )>,
}
impl LogSearch {
    /// A citation addresses the complete book even under an unrelated filter.
    pub(super) fn reveal_citation(&mut self) {
        self.field.clear();
        self.filter = LogFilter::All;
        self.topic = None;
        self.focused = false;
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// Whether this field owns the keyboard.
    pub const fn focused(&self) -> bool {
        self.focused
    }

    /// Also claim the press that ended a search so it cannot leave the table.
    pub const fn holds_finish_keys(&self) -> bool {
        self.focused || self.finish_key
    }
    pub(super) fn query(&self) -> &str {
        self.field.text()
    }
    pub(super) fn filter(&self) -> LogFilter {
        self.filter
    }
    pub(super) fn caret(&self) -> (usize, Option<std::ops::Range<usize>>) {
        (self.field.cursor(), self.field.selection())
    }
    pub(crate) fn active(&self) -> bool {
        !self.query().trim().is_empty() || self.filter != LogFilter::All || self.topic.is_some()
    }
    fn focus(&mut self) {
        if !self.focused {
            self.focused = true;
            self.epoch = self.epoch.wrapping_add(1);
        }
    }
    fn dismiss(&mut self) {
        if self.query().is_empty() {
            self.focused = false;
        } else {
            self.field.clear();
            self.epoch = self.epoch.wrapping_add(1);
        }
    }
    /// Matches only the sentence sent to and rendered for this seat.
    pub(super) fn matches(&self, line: &LogLine, seat: Option<PlayerId>, needle: &str) -> bool {
        let kind = match self.filter {
            LogFilter::All => true,
            LogFilter::Mine => seat.is_some() && line.subject == seat,
            LogFilter::Cards => line
                .names
                .iter()
                .any(|name| name.card.is_some() || name.token.is_some()),
        };
        kind && (needle.is_empty() || line.text.to_lowercase().contains(needle))
    }

    pub(crate) fn results(
        &self,
        duel: &Duel,
        lines: Vec<LogLine>,
        texts: Option<&crate::cardtext::CardTexts>,
        settings: &crate::settings::ClientSettings,
    ) -> Vec<super::virtual_list::Entry> {
        let needle = self.query().trim().to_lowercase();
        lines
            .into_iter()
            .filter(|line| {
                self.topic.is_none_or(|topic| {
                    duel.log.entries().get(line.index).and_then(Topic::of) == Some(topic)
                })
            })
            .map(|mut line| {
                if self.topic == Some(Topic::Trigger)
                    && let Some(texts) = texts
                    && let Some(detail) = trigger_detail(&line, texts, settings)
                {
                    line.text.push('\n');
                    line.text.push_str(&detail);
                }
                line
            })
            .filter(|line| self.matches(line, duel.reader(), &needle))
            .map(|line| super::virtual_list::Entry::Line {
                order: line.index,
                line,
            })
            .collect()
    }

    fn limit(&mut self) {
        if let Some((end, _)) = self.field.text().char_indices().nth(64) {
            let text = self.field.text()[..end].to_owned();
            let cursor = self.field.cursor().min(end);
            self.field.set(&text, cursor, None);
            self.epoch = self.epoch.wrapping_add(1);
        }
    }
}

/// Use the same translation and Oracle fallback as the stack. The only
/// source is the line as originally shown, never the present table view.
fn trigger_detail(
    line: &LogLine,
    texts: &crate::cardtext::CardTexts,
    settings: &crate::settings::ClientSettings,
) -> Option<String> {
    use crate::hud::stack::sentence::{ability_line, ability_sentence};
    let ability = line.ability?;
    if !line
        .names
        .iter()
        .any(|name| name.card.is_some() || name.token.is_some())
    {
        return None;
    }
    let faces = crate::hud::FaceCtx {
        texts,
        settings,
        mode: &crate::face::FaceMode::default(),
        view: None,
        widths: crate::face::Widths::of(None),
    };
    ability_line(&ability_sentence(
        ability.text,
        ability.rules,
        ability.ability,
        None,
        &faces,
    )?)
}

pub(crate) fn shortcut(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::KeyF)
        && [
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ]
        .into_iter()
        .any(|key| keys.pressed(key))
}

/// Claims keyboard input while searching. Ctrl/Cmd+F starts search when the log is open.
pub fn keyboard(
    state: &mut LogSearch,
    duel: &mut Duel,
    keys: &ButtonInput<KeyCode>,
    fired: crate::keys::Fired,
    events: &mut MessageReader<KeyboardInput>,
    mounted: bool,
) -> bool {
    if !mounted || (duel.ending().is_none() && (!duel.log_open || duel.game_menu)) {
        state.focused = false;
        return false;
    }
    if shortcut(keys) {
        duel.browser.stop_typing();
        state.focus();
        events.clear();
        return true;
    }
    if !state.focused {
        return false;
    }
    if fired.has(baylee_client_core::prefs::Action::Cancel) {
        state.dismiss();
        events.clear();
        return true;
    }
    if crate::softkeys::SoftKeyboard::owns_typing() {
        events.clear();
        return true;
    }
    let chords = crate::filterui::Chords::read(keys);
    for event in events.read() {
        if !event.state.is_pressed() {
            continue;
        }
        if matches!(event.logical_key, bevy::input::keyboard::Key::Tab) {
            state.filter = state.filter.next();
            continue;
        }
        if let Some(gesture) = crate::filterui::gesture(event, chords) {
            if gesture == Gesture::Done {
                state.focused = false;
            } else {
                gesture.on_field(&mut state.field);
                state.limit();
            }
        }
    }
    true
}

/// The result keeps the search gestures but no live gameplay shortcuts.
#[allow(clippy::too_many_arguments)] // Bevy system
pub fn finished_keys(
    mut state: ResMut<LogSearch>,
    mut duel: ResMut<Duel>,
    keys: Res<ButtonInput<KeyCode>>,
    logical: Option<Res<ButtonInput<bevy::input::keyboard::Key>>>,
    prefs: Res<crate::prefs::Prefs>,
    mut typed: MessageReader<KeyboardInput>,
    outside: Option<Res<crate::outside::OuterKeys>>,
    logs: Query<(), With<crate::hud::finish::FinishLog>>,
) {
    let active = !logs.is_empty() && (state.focused() || shortcut(&keys));
    state.bypass_change_detection().finish_key = active;
    if logs.is_empty() {
        if state.focused() {
            state.focused = false;
        }
        typed.clear();
        return;
    }
    if outside.is_some_and(|o| o.hold_the_table()) {
        typed.clear();
        return;
    }
    if shortcut(&keys) || (state.focused() && !typed.is_empty()) {
        let fired = crate::keys::Fired::of_layout(&keys, logical.as_deref(), prefs.keymap());
        keyboard(&mut state, &mut duel, &keys, fired, &mut typed, true);
    }
}

/// Mirrors the platform input for touch and web, only while this field owns it.
pub fn softkeys(
    mut state: ResMut<LogSearch>,
    mut keys: ResMut<crate::softkeys::SoftKeyboard>,
    duel: Res<Duel>,
    outside: Option<Res<crate::outside::OuterKeys>>,
    panels: Query<&Visibility, With<LogPanel>>,
    mut epoch: Local<u64>,
    mut had_focus: Local<bool>,
) {
    let game = duel.statics.as_ref().map(|s| {
        (
            s.game_id.as_str(),
            duel.reader(),
            duel.replay.as_ref().map(|r| r.perspective),
        )
    });
    if state
        .game
        .as_ref()
        .map(|(id, seat, perspective)| (id.as_str(), *seat, *perspective))
        != game
    {
        state.field.clear();
        state.filter = LogFilter::All;
        state.topic = None;
        state.focused = false;
        state.game = game.map(|(id, seat, perspective)| (id.to_owned(), seat, perspective));
    }
    if outside.is_some_and(|o| o.hold_the_table()) {
        if state.focused {
            state.focused = false;
        }
        *had_focus = false;
        return;
    }
    let mounted = panels
        .iter()
        .any(|visibility| *visibility != Visibility::Hidden);
    if state.focused
        && duel.ending().is_none()
        && (!mounted || !duel.log_open || duel.game_menu || duel.browser.is_typing())
    {
        state.focused = false;
    }
    if !crate::softkeys::SoftKeyboard::owns_typing() {
        return;
    }
    if state.focused && *epoch != state.epoch {
        *epoch = state.epoch;
        keys.open(
            baylee_client_core::lobby::FieldKind::Name,
            state.field.text(),
        );
    }
    if !state.focused {
        if *had_focus && !duel.browser.is_typing() {
            keys.close();
        }
        *had_focus = false;
        return;
    }
    *had_focus = true;
    for key in keys.drain() {
        match key {
            crate::softkeys::SoftKey::Text {
                value,
                cursor,
                anchor,
            } => {
                state.field.set(&value, cursor, anchor);
                state.limit();
            }
            crate::softkeys::SoftKey::Caret { cursor, anchor } => state.field.place(cursor, anchor),
            crate::softkeys::SoftKey::Submit => {
                state.focused = false;
                keys.close();
            }
            crate::softkeys::SoftKey::Dismiss => {
                state.dismiss();
                if !state.focused {
                    keys.close();
                }
            }
        }
    }
}

fn field_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    search: &LogSearch,
) -> Entity {
    let text = if search.field.text().is_empty() {
        if search.focused {
            format!("│ {}", Phrase::PanelLogSearchHint.text(lang))
        } else {
            Phrase::PanelLogSearchHint.text(lang).to_owned()
        }
    } else {
        let s = search.field.segments();
        if search.focused {
            if s.caret_after_selection {
                format!("{}{}│{}", s.head, s.selected, s.tail)
            } else {
                format!("{}│{}{}", s.head, s.selected, s.tail)
            }
        } else {
            search.field.text().to_owned()
        }
    };
    commands
        .spawn((
            UiButton,
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                min_height: px(44),
                padding: UiRect::horizontal(px(8)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(palette::LOG_GLASS_TOP),
            BorderColor::all(palette::LOG_GLASS_RULE),
            crate::hud::Hint(Phrase::PanelLogSearchShortcut.text(lang).to_owned()),
            children![(
                Text::new(text),
                tf(fonts, LOG_LINE_PT),
                TextColor(palette::LOG_SOFT),
                Pickable::IGNORE
            )],
        ))
        .observe(
            |mut click: On<PointerClick>, mut state: ResMut<LogSearch>, mut duel: ResMut<Duel>| {
                click.propagate(false);
                duel.browser.stop_typing();
                state.focus();
            },
        )
        .id()
}

/// A compact field and a cycling filter, both usable by touch.
pub(crate) fn controls(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    search: &LogSearch,
) -> Entity {
    let field = field_button(commands, fonts, lang, search);
    let filter = commands
        .spawn((
            UiButton,
            Node {
                min_height: px(44),
                padding: UiRect::horizontal(px(8)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::LOG_GLASS_TOP),
            BorderColor::all(palette::LOG_GLASS_RULE),
            crate::hud::Hint(Phrase::PanelLogFilterHint.text(lang).to_owned()),
            children![(
                Text::new(search.filter.label().text(lang)),
                tf(fonts, LOG_LINE_PT),
                TextColor(palette::LOG_SOFT),
                Pickable::IGNORE
            )],
        ))
        .observe(
            |mut click: On<PointerClick>, mut state: ResMut<LogSearch>| {
                click.propagate(false);
                state.filter = state.filter.next();
            },
        )
        .id();
    let clear = commands
        .spawn((
            UiButton,
            Node {
                width: px(44),
                min_height: px(44),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            crate::hud::Hint(Phrase::ImportClear.text(lang).to_owned()),
            children![(
                Text::new(glyph::CLOSE.to_string()),
                icon_tf(fonts, LOG_CLOSE_PT),
                TextColor(palette::LOG_SOFT),
                Pickable::IGNORE
            )],
        ))
        .observe(
            |mut click: On<PointerClick>, mut state: ResMut<LogSearch>| {
                click.propagate(false);
                state.field.clear();
                state.epoch = state.epoch.wrapping_add(1);
            },
        )
        .id();
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(4),
                padding: UiRect::horizontal(px(LOG_PAD)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[field, clear, filter])
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigger_detail_requires_a_projected_source_and_uses_the_stack_language() {
        use baylee_core::ids::AbilityRef;
        let texts = crate::cardtext::CardTexts::default();
        let settings = crate::settings::ClientSettings::default();
        let card = super::super::tests::bolt_identity();
        let mut line = super::super::tests::line("A card", &[(0, 6)], 1);
        line.ability = Some(baylee_view::LogAbility {
            ability: Some(AbilityRef::new(card.index, AbilityRef::MIRACLE)),
            rules: None,
            text: None,
        });
        assert!(trigger_detail(&line, &texts, &settings).is_none());
        line.names[0].card = Some(card);
        assert_eq!(
            trigger_detail(&line, &texts, &settings).as_deref(),
            Some(Phrase::MiracleStackAbility.text(Lang::of(&settings.lang)))
        );
    }

    #[test]
    fn searches_only_the_rendered_line_and_combines_filters() {
        let you = PlayerId::new(0);
        let other = PlayerId::new(1);
        let mut line = super::super::tests::line("You drew a card", &[], 1);
        line.subject = Some(you);
        let mut search = LogSearch::default();
        Gesture::Insert("DREW".into()).on_field(&mut search.field);
        assert!(search.matches(&line, Some(you), "drew"));
        assert!(search.matches(&line, Some(other), "drew"));
        search.filter = LogFilter::Mine;
        assert!(search.matches(&line, Some(you), "drew"));
        assert!(!search.matches(&line, Some(other), "drew"));
        search.filter = LogFilter::Cards;
        assert!(
            !search.matches(&line, Some(you), "drew"),
            "a hidden card must not become a searchable link"
        );
        search.filter = LogFilter::All;
        search.field = TextBuffer::new("secret card name");
        assert!(
            !search.matches(&line, Some(you), "secret card name"),
            "only the rendered text is searched"
        );
    }

    #[test]
    fn cancel_clears_then_releases_focus() {
        let mut search = LogSearch::default();
        search.focus();
        Gesture::Insert("forest".into()).on_field(&mut search.field);
        search.dismiss();
        assert!(search.focused());
        assert_eq!(search.query(), "");
        search.dismiss();
        assert!(!search.focused());
    }

    #[test]
    fn pasted_unicode_is_bounded_at_a_character_boundary() {
        let mut search = LogSearch {
            field: TextBuffer::new(&"ä".repeat(80)),
            ..default()
        };
        search.limit();
        assert_eq!(search.query().chars().count(), 64);
        assert_eq!(search.field.cursor(), search.query().len());
    }
}
