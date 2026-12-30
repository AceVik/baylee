//! The 720-high native canvas is squeezed to a phone's landscape window.
//! Keep the finger target in window points even when the canvas shrinks.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;
use crate::shellkit::InputClass;

#[cfg(test)]
mod tests;

impl DrawerRevision {
    pub(super) fn fit(
        &mut self,
        window: &Window,
        ui: Option<&UiScale>,
        safe: crate::hud::scale::SafeEdges,
        input: InputClass,
        duel: &Duel,
    ) {
        use baylee_client_core::tableview::TableFrame;
        let space = crate::hud::scale::desktop_space(window, ui);
        let card_list = duel
            .interaction
            .as_ref()
            .is_some_and(|i| i.is_combat() || matches!(i.pending(), Pending::ChooseTargets { .. }));
        let touch = input == InputClass::Touch;
        let inspectable = !self.previews.is_empty();
        let fitted = touch && (card_list || inspectable || self.compact.is_some());
        self.phone = TableFrame::of(space.x, space.y) == TableFrame::Phone
            || (card_list && window.height() < 500.)
            || fitted;
        let scale = ui.map_or(1., |s| s.0);
        self.controls = if fitted {
            Controls::touch(scale)
        } else if self.phone {
            Controls::PHONE
        } else {
            Controls::default()
        };
        if !self.rows.is_empty() && (card_list || (touch && inspectable)) {
            let usable = crate::hud::scale::SafeEdges::content_size(
                crate::hud::scale::space(window, ui),
                safe.margin(window, scale),
            );
            self.room = Some((usable.y - hand::HAND_ZONE_H - 12.).max(64.));
        }
        if self.controls.roomy()
            && let Some(Pending::ChooseAttackers { defenders, .. }) = duel
                .interaction
                .as_ref()
                .map(baylee_client_core::Interaction::pending)
            && matches!(
                defenders.as_slice(),
                [baylee_core::ids::Defender::Player(_)]
            )
        {
            self.single_defender();
            // With a single defender the combat line is just the count.
            // Keep it beside the title so assigning the first attacker
            // doesn't shift the cards under the confirmation tray.
            if duel.interaction.as_ref().is_some_and(|i| i.declared() > 0)
                && self.lines.len() > 1
                && let Some(head) = &mut self.head
            {
                head.title.push_str(" · ");
                head.title.push_str(&self.lines.remove(0).text);
            }
        }
    }

    /// With just one seat to aim at, its name and the two group actions
    /// share a row. Keep the creature heading (including its page count)
    /// with the first card. Multiple defenders keep their separate groups.
    fn single_defender(&mut self) {
        let [seat, first_action, rest @ ..] = self.rows.as_mut_slice() else {
            return;
        };
        if let Some(first_card) = rest.iter_mut().find(|row| row.picture.is_some()) {
            seat.heading = None;
            first_card.heading = first_action.heading.take();
        }
    }

    /// Keep the gesture legend inside the existing title area. Its two marks
    /// describe the full tile, not separate buttons over a card's print. A
    /// controller has none of these gestures, and its ring shows its button.
    pub(super) fn gestures(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
    ) -> Option<Entity> {
        if !self.controls.gestures || self.by_pad {
            return None;
        }
        let choose = !self.faces.is_empty() || !self.previews.is_empty();
        let source = self.head.as_ref().is_some_and(|head| head.source.is_some());
        if !choose && !source && self.selected_targets.is_empty() {
            return None;
        }
        let row = commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    column_gap: px(17),
                    row_gap: px(2),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mut tip = |icon: char, phrase: Phrase| {
            let cell = commands
                .spawn((
                    Node {
                        max_width: percent(100),
                        align_items: AlignItems::Center,
                        column_gap: px(6),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let mark = commands
                .spawn((
                    Text::new(icon.to_string()),
                    icon_tf(fonts, self.controls.size(11.)),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            let text = commands
                .spawn((
                    Text::new(phrase.text(lang)),
                    tf_bold(fonts, self.controls.size(HINT_PT)),
                    TextColor(palette::DOCK_INK),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(cell).add_children(&[mark, text]);
            commands.entity(row).add_child(cell);
        };
        if choose {
            tip(glyph::CHECK, Phrase::ChoiceTap);
        }
        tip(glyph::MAGNIFIER, Phrase::ChoiceHold);
        Some(row)
    }
}
