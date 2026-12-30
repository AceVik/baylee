use super::{
    Hint, MenuAction, MenuButton, Page, Phrase, UiButton, glyph, icon_tf, line, palette,
    planeworld, tf_bold,
};
use crate::{
    face::Widths,
    hud::{self, CORNER_BUTTON, EDGE},
    shellkit::phone,
};
use baylee_client_core::{manapip, tableview::TableFrame};
use baylee_client_kit::elide::ElideText;
use baylee_core::mana::ManaSymbol;
use bevy::{prelude::*, text::LineBreak};

const TOUCH: f32 = phone::units(44.);
const GAP: f32 = 6.;
const TYPE: f32 = 13.;

/// The camera and the stack keep the same line clear, even between
/// offers. The die changing price must never move a card.
pub(crate) fn clearance(window: Vec2) -> f32 {
    if TableFrame::of(window.x, window.y) == TableFrame::Phone {
        phone::TOP + TOUCH + phone::GAP
    } else {
        hud::TOP_CLEAR
    }
}

fn name(
    commands: &mut Commands,
    parent: Entity,
    text: &str,
    font: TextFont,
    ink: Color,
    width: f32,
) {
    let clip = commands
        .spawn((
            Node {
                max_width: px(width),
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(text),
            ElideText::new(text),
            TextLayout::linebreak(LineBreak::NoWrap),
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(clip).add_child(label);
    commands.entity(parent).add_child(clip);
}

impl Page<'_> {
    fn die_width(&self, widths: &Widths) -> f32 {
        let lang = self.read.lang;
        let em = TYPE * hud::UI_SCALE;
        let cost = match self.read.price {
            Some((_, 0)) => widths.width(Phrase::PlaneRollFree.text(lang)) * em,
            Some(_) => 22.,
            None => 0.,
        };
        54. + widths.width(Phrase::PlaneRoll.text(lang)) * em + cost
    }

    pub(super) fn plate(&self, commands: &mut Commands, widths: &Widths) -> Entity {
        let read = self.read;
        let (left, right, top, height) = if read.phone {
            // Reserve the largest text step of the player column, including
            // the space its control badge can take.
            let side = phone::EDGE + phone::PLATE_W * 1.15 + phone::CONTROL + phone::GAP;
            let inset = side + read.inset.x;
            (inset, inset, phone::TOP + read.inset.y, TOUCH)
        } else {
            (
                EDGE + read.pill,
                hud::BESIDE_CORNER + CORNER_BUTTON + GAP,
                EDGE,
                CORNER_BUTTON,
            )
        };
        let room = (read.window.x - left - right).max(0.);
        let row = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(top),
                    left: px(left),
                    width: px(room),
                    height: px(height),
                    justify_content: if read.phone {
                        JustifyContent::Center
                    } else {
                        JustifyContent::FlexStart
                    },
                    align_items: AlignItems::Center,
                    column_gap: px(GAP),
                    ..default()
                },
                ZIndex(hud::Z_STACK),
                Pickable::IGNORE,
            ))
            .id();
        let card = commands
            .spawn((
                UiButton,
                MenuButton {
                    action: MenuAction::TogglePlane,
                },
                Hint(format!("{} · {}", self.title, self.controller)),
                Node {
                    height: percent(100),
                    min_width: px(if read.phone { TOUCH } else { 42. }),
                    padding: UiRect::horizontal(px(9)),
                    column_gap: px(GAP),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: hud::btn_radius(),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(palette::DIALOG),
                BorderColor::all(palette::DIALOG_LINE),
            ))
            .id();
        commands.entity(row).add_child(card);
        let em = TYPE * hud::UI_SCALE;
        let words = (room - self.die_width(widths) - 48.).max(20.);
        let (player, _) = crate::rank_art::table::name_parts(self.player);
        let rest = (words - widths.width(self.title) * em - GAP).min(160.);
        name(
            commands,
            card,
            self.title,
            tf_bold(self.fonts, TYPE),
            palette::DOCK_INK,
            words,
        );
        let mark = commands
            .spawn((
                Node {
                    width: px(10),
                    height: px(10),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::all(percent(50)),
                    ..default()
                },
                BackgroundColor(self.rim),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(card).add_child(mark);
        if rest >= em * 1.5 {
            name(
                commands,
                card,
                &player,
                tf_bold(self.fonts, 12.),
                palette::DIALOG_SOFT,
                rest,
            );
        }
        self.die(commands, row, false);
        row
    }

    pub(super) fn die(&self, commands: &mut Commands, parent: Entity, sheet: bool) {
        let lang = self.read.lang;
        let offer = self.read.price;
        let live = offer.is_some();
        let ink = if live {
            palette::PARCHMENT_INK
        } else {
            palette::DIALOG_SOFT
        };
        let button = commands
            .spawn((
                UiButton,
                Node {
                    height: if sheet {
                        px(if self.read.phone { TOUCH } else { 42. })
                    } else {
                        percent(100)
                    },
                    align_self: AlignSelf::FlexEnd,
                    flex_shrink: 0.,
                    padding: UiRect::horizontal(px(if sheet { 16. } else { 9. })),
                    border_radius: hud::btn_radius(),
                    border: UiRect::all(px(1)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(GAP),
                    ..default()
                },
                BorderColor::all(if live {
                    palette::CANDLE
                } else {
                    palette::DIALOG_LINE
                }),
                BackgroundColor(if live {
                    palette::CANDLE
                } else {
                    palette::DIALOG
                }),
            ))
            .id();
        line(
            commands,
            button,
            &glyph::DICE.to_string(),
            icon_tf(self.fonts, 14.),
            ink,
        );
        line(
            commands,
            button,
            Phrase::PlaneRoll.text(lang),
            tf_bold(self.fonts, TYPE),
            ink,
        );
        if let Some((id, price)) = offer {
            commands.entity(button).insert((
                MenuButton {
                    action: MenuAction::RollPlanarDie(id, price),
                },
                Hint(planeworld::roll_label(lang, price)),
                BoxShadow::new(
                    palette::CANDLE.with_alpha(0.45),
                    px(0),
                    px(0),
                    px(1),
                    px(10),
                ),
            ));
            if price == 0 {
                line(
                    commands,
                    button,
                    Phrase::PlaneRollFree.text(lang),
                    tf_bold(self.fonts, 12.),
                    ink,
                );
            } else {
                let pip = crate::manaui::spawn_pip(
                    commands,
                    self.fonts,
                    manapip::pip(ManaSymbol::Generic(price)),
                    21.,
                );
                commands.entity(button).add_child(pip);
            }
        } else {
            commands.entity(button).insert((
                bevy::ui::InteractionDisabled,
                Hint(Phrase::PlaneRollWhy.text(lang).to_owned()),
            ));
        }
        commands.entity(parent).add_child(button);
    }
}
