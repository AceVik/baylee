//! The bar under a phone's table: the way back at the left thumb, the
//! question between them, and the answer that sends at the right thumb.
//!
//! On a phone the bar is the question's from end to end. What else stands on
//! a desktop's shelf stands elsewhere there: the players' chips down the
//! left edge ([`players`]), the doors, the menu and the standing orders down
//! the right one ([`tray`]). The turn's step stands at its left end
//! ([`steps`]).

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;

/// The three places of the bar.
#[derive(Clone, Copy)]
pub(super) struct Rail {
    /// Cancel, Undo, None, No: never beside what sends.
    pub(super) back: Entity,
    /// What is asked, on two lines at most.
    pub(super) question: Entity,
    /// The answers, the one that sends at the window's end.
    pub(super) send: Entity,
}

impl Rail {
    pub(super) fn spawn(commands: &mut Commands, panel: Entity, step: f32) -> Self {
        let place = |commands: &mut Commands, node: Node| {
            let id = commands
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                        ..node
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(panel).add_child(id);
            id
        };
        Self {
            back: place(
                commands,
                Node {
                    margin: UiRect::left(px(step)),
                    flex_shrink: 0.,
                    ..default()
                },
            ),
            question: place(
                commands,
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ),
            send: place(
                commands,
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
            ),
        }
    }
}

impl Rail {
    /// Lays the question's place out for `text` and returns what of it stands
    /// on the bar: its first sentence. The whole is read by a tap on it, and
    /// an info mark says that there is more.
    pub(super) fn asks<'a>(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        controls: Controls,
        text: &'a str,
    ) -> &'a str {
        let short = first_sentence(text);
        if short.len() < text.len() {
            let ink = icons::icon_ink(
                commands,
                fonts,
                CIRCLE_INFO,
                controls.size(SENTENCE_PT),
                Look::Quiet,
            );
            commands
                .entity(self.question)
                .insert((
                    crate::hud::Hint(text.to_owned()),
                    crate::ui_button::TapReads,
                    Pickable::default(),
                ))
                .entry::<Node>()
                .and_modify(move |mut node| node.min_height = px(controls.hit));
            commands.entity(self.question).add_child(ink);
        }
        short
    }
}

/// Font Awesome Free's `circle-info`, in the shipped cmap.
const CIRCLE_INFO: char = '\u{f05a}';

/// What the answer under the right thumb is pressed on beyond its own face.
#[derive(Component)]
pub(super) struct Reach;

/// Gives the last answer, the one that sends, the whole corner to be hit in:
/// from the bar's upper edge to the hand and out to the window's side, which
/// is 56 points high. What it looks like stays as it is.
pub(super) fn reach_the_corner(commands: &mut Commands, send: Entity) {
    commands.queue(move |world: &mut World| {
        let answers = world.get::<Children>(send);
        let Some(last) = answers.and_then(|answers| answers.last().copied()) else {
            return;
        };
        world.spawn((
            Reach,
            Node {
                position_type: PositionType::Absolute,
                left: px(-4),
                right: px(-EDGE),
                top: px(-8),
                bottom: px(-8),
                ..default()
            },
            Pickable::default(),
            ChildOf(last),
        ));
    });
}

/// The first sentence of a question, up to its question mark or full stop.
fn first_sentence(text: &str) -> &str {
    let end = text.char_indices().find_map(|(at, mark)| {
        let next = at + mark.len_utf8();
        let ends = match mark {
            '？' | '。' => true,
            '?' | '.' => text[next..].starts_with(' '),
            _ => false,
        };
        ends.then_some(next)
    });
    end.map_or(text, |end| &text[..end])
}

/// The way back in a draft: its last change is taken back, never an answer
/// that was sent.
pub(super) fn undo(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    decision_id: Option<baylee_client_core::interaction::DecisionId>,
) -> Entity {
    let button = icons::icon_button(commands, fonts, controls, glyph::HISTORY, Look::Quiet);
    let name = Phrase::ShellUndo.text(lang);
    commands.entity(button).insert((
        ChoiceButton {
            decision_id,
            index: baylee_client_core::interaction::UNDO,
        },
        icons::tip(lang, name, None, name),
    ));
    button
}

/// Whether an answer takes something back or declines: it stands at the left
/// thumb, away from the answer that sends.
pub(super) fn goes_back(says: Says) -> bool {
    matches!(
        says,
        Says::Answer(
            PromptAction::No
                | PromptAction::NoBatch
                | PromptAction::Mulligan
                | PromptAction::DeclareNothing
                | PromptAction::StopRemembered
        ) | Says::Command(super::MenuAction::CancelCast | super::MenuAction::LeaveGame)
    )
}

#[cfg(test)]
mod tests {
    use super::first_sentence;

    #[test]
    fn the_bar_asks_the_first_sentence_and_the_rest_is_read_by_a_tap() {
        let long = "Keep this hand? Mulligans: 0 · keep: no card to the bottom";
        assert_eq!(first_sentence(long), "Keep this hand?");
        assert_eq!(
            first_sentence("この手札をキープしますか？（0回）"),
            "この手札をキープしますか？"
        );
        assert_eq!(first_sentence("Pay 1.5 times?"), "Pay 1.5 times?");
        assert_eq!(first_sentence("Your turn"), "Your turn");
    }
}
