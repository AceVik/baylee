//! The quick filters over the list ([`baylee_client_core::browser::chips`]).

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::browser::chips::{Chip, Chips, Offer};
use baylee_client_core::i18n::sentence_case;
use baylee_client_core::manapip;

/// What a press on one of the dialog's quieter buttons does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAct {
    /// Begin gathering, or end the comparison.
    Compare,
    /// Gather a further card.
    MoreCards,
    /// Leave this card out.
    Remove(ObjectId),
    /// Show the two piles separately, or together again.
    Sides,
    /// Puts a quick filter into the search box, or takes it out.
    Chip(Chip),
    /// Shows every quick filter, or the first of them again.
    MoreChips,
    /// Opens the statistics, or shuts them.
    Figures,
    /// Looks one own turn further, or one less far.
    Turn(bool),
}

impl TrayAct {
    /// Does it.
    pub fn on(self, browser: &mut Browser) {
        match self {
            Self::Compare => browser.toggle_compare(),
            Self::MoreCards => browser.compare_further(),
            Self::Remove(card) => browser.remove_compared(card),
            Self::Sides => browser.toggle_sides(),
            Self::Chip(chip) => browser.press_chip(chip),
            Self::MoreChips => browser.show_every_chip(),
            Self::Figures => browser.toggle_figures(),
            Self::Turn(later) => browser.look_ahead(later),
        }
    }
}

/// From this width of the list the chips stand beside the search box. Under
/// it they have a line of their own.
const BESIDE: f32 = 1100.0;

/// The same on a phone, where a line is dearer.
const BESIDE_ON_A_PHONE: f32 = 620.0;

/// Whether a list of this width shows only the first few of them: they stand
/// in one line under the controls.
pub(super) fn few_at_once(list: f32) -> bool {
    FINGER.get().phone || list < 600.0
}

/// Whether the chips stand in the row of the search box. All of them never
/// do: they take the lines they need.
pub(super) fn stand_beside(d: &Drawing<'_>) -> bool {
    let from = if FINGER.get().phone {
        BESIDE_ON_A_PHONE
    } else {
        BESIDE
    };
    !d.browser.shows_every_chip() && d.frame().list >= from
}

/// How wide the search box stays beside the chips while something is or can be
/// typed in it, and what stands after them: the order, the shapes and the
/// statistics.
fn taken_beside(d: &Drawing<'_>) -> f32 {
    let phone = FINGER.get().phone;
    let the_box = if folds_to_a_lens(d) {
        crate::shellkit::phone::CONTROL
    } else if phone {
        crate::shellkit::phone::units(150.0)
    } else {
        340.0
    };
    let order = crate::hud::text_width(d.browser.sort().label().text(d.lang), 11.0, true);
    let rest = if phone {
        crate::shellkit::phone::units(270.0)
    } else {
        290.0
    };
    the_box
        + order
        + rest
        + (tall(TRAY_CTRL_H) + air(8.0))
            * if d.browser.two_piles().is_some() {
                2.0
            } else {
                1.0
            }
}

/// Whether the search box is its lens alone: on a phone, beside the chips,
/// until it is pressed.
pub(super) fn folds_to_a_lens(d: &Drawing<'_>) -> bool {
    FINGER.get().phone
        && stand_beside(d)
        && !d.browser.types_in_the_box()
        && d.browser.filter().is_empty()
}

/// How tall a chip is.
fn chip_high() -> f32 {
    if FINGER.get().phone { 30.0 } else { 26.0 }
}

/// The chips in one line, or in several where all of them are asked for.
pub(super) fn spawn_chips(commands: &mut Commands, d: &Drawing<'_>, chips: &Chips) -> Entity {
    let beside = stand_beside(d);
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                flex_wrap: if beside {
                    FlexWrap::NoWrap
                } else {
                    FlexWrap::Wrap
                },
                column_gap: px(6),
                row_gap: px(5),
                padding: if beside {
                    UiRect::ZERO
                } else {
                    UiRect::axes(px(air(TRAY_SIDE)), px(5))
                },
                min_width: px(0),
                flex_shrink: if beside { 1.0 } else { 0.0 },
                overflow: if beside {
                    Overflow::clip_x()
                } else {
                    Overflow::DEFAULT
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let (drawn, more) = in_one_line(d, chips);
    for offer in &drawn {
        let chip = spawn_chip(commands, d, *offer);
        commands.entity(row).add_child(chip);
    }
    let open = d.browser.shows_every_chip();
    if more > 0 || open {
        let words = if open {
            glyph::CHEVRON_LEFT.to_string()
        } else {
            format!("+{more}")
        };
        let more = spawn_plate(commands, TrayAct::MoreChips, false);
        commands
            .entity(more)
            .insert(crate::hud::Hint(Phrase::ChipsMore.text(d.lang).to_string()));
        let words = if open {
            commands
                .spawn((
                    Text::new(words),
                    icon_tf(d.fonts, 9.0),
                    TextColor(palette::LEDGE_SOFT),
                    Pickable::IGNORE,
                ))
                .id()
        } else {
            dialog_label(commands, d.fonts, &words, chip_size(), palette::LEDGE_SOFT)
        };
        commands.entity(more).add_child(words);
        commands.entity(row).add_child(more);
    }
    row
}

/// The chips of the first line, and how many more there are: what does not
/// fit beside the button for the rest waits behind it. A chip that is on
/// stands as long as it filters.
fn in_one_line(d: &Drawing<'_>, chips: &Chips) -> (Vec<Offer>, usize) {
    let mut drawn = chips.drawn.clone();
    let beside = stand_beside(d);
    if d.browser.shows_every_chip() {
        return (drawn, chips.more);
    }
    let mut room = 2.0f32.mul_add(-air(TRAY_SIDE), d.frame().list);
    if beside {
        room -= taken_beside(d);
    }
    let wide = |drawn: &[Offer]| {
        let chips: f32 = drawn
            .iter()
            .map(|offer| width_of(*offer, d.lang) + 6.0)
            .sum();
        // The button for the rest, which is there as soon as one is left out.
        chips + 48.0
    };
    let all = drawn.len();
    while wide(&drawn) > room
        && let Some(last) = drawn.iter().rposition(|offer| !offer.on)
    {
        drawn.remove(last);
    }
    let more = chips.more + all - drawn.len();
    (drawn, more)
}

/// About how wide a chip is drawn.
fn width_of(offer: Offer, lang: Lang) -> f32 {
    let words = words_of(offer.chip, lang).0.unwrap_or_default();
    let mark = match offer.chip {
        Chip::Colour(_) | Chip::Cost(_) => 20.0,
        Chip::Castable | Chip::Fresh => 11.0,
        _ => 0.0,
    };
    let count = offer.cards.to_string();
    // Its padding, its rim, and the gap before the count.
    27.0 + mark
        + crate::hud::text_width(&words, chip_size(), true)
        + crate::hud::text_width(&count, chip_size(), true)
}

/// The size a chip is written in.
fn chip_size() -> f32 {
    super::letters(12.0)
}

/// The ground of a chip: lit and rimmed while the filter says it.
fn spawn_plate(commands: &mut Commands, act: TrayAct, on: bool) -> Entity {
    let plate = chip(commands, on);
    commands.entity(plate).insert(act);
    plate
}

pub(in crate::hud) fn chip(commands: &mut Commands, on: bool) -> Entity {
    let ground = if on {
        palette::CANDLE_WASH
    } else {
        palette::DIALOG_LIT
    };
    commands
        .spawn((
            UiButton,
            Node {
                height: px(chip_high()),
                min_width: px(chip_high()),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(5),
                padding: UiRect::horizontal(px(10)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if on {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            Feel::tinting_to(ground, palette::CANDLE_WASH_LIT),
        ))
        .id()
}

/// What a chip says, and what it says on hover where that is not enough.
fn words_of(chip: Chip, lang: Lang) -> (Option<String>, Option<String>) {
    let said = |phrase: Phrase| Some(sentence_case(phrase.text(lang)).into_owned());
    match chip {
        Chip::Basic(true) => (said(Phrase::FlagBasic), None),
        Chip::Basic(false) => (said(Phrase::ChipNonbasic), None),
        Chip::Castable => (said(Phrase::FlagCastable), None),
        Chip::Fresh => (said(Phrase::FlagNew), None),
        Chip::Taken => (said(Phrase::FlagTaken), None),
        Chip::Kind(kind) => (said(kind.label()), None),
        Chip::Cost(most) => (
            Some(format!("\u{2264} {most}")),
            Some(Phrase::ChipAtMost.fill(lang, &[&most.to_string()])),
        ),
        // A pip says it.
        Chip::Colour(_) => (None, None),
    }
}

fn spawn_chip(commands: &mut Commands, d: &Drawing<'_>, offer: Offer) -> Entity {
    let plate = spawn_plate(commands, TrayAct::Chip(offer.chip), offer.on);
    let ink = if offer.on {
        palette::CANDLE
    } else {
        palette::DIALOG_INK
    };
    match offer.chip {
        Chip::Colour(colour) => {
            let pip = colour.map_or_else(
                || manapip::pip(baylee_core::mana::ManaSymbol::Colorless),
                manapip::of_color,
            );
            let pip = crate::manaui::spawn_pip(commands, d.fonts, pip, chip_size() + 3.0);
            commands.entity(plate).add_child(pip);
        }
        Chip::Cost(_) => {
            let mark = commands
                .spawn((
                    Text::new(glyph::COINS.to_string()),
                    icon_tf(d.fonts, 10.5),
                    TextColor(palette::DIALOG_SOFT),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(plate).add_child(mark);
        }
        Chip::Castable | Chip::Fresh => {
            let dot = commands
                .spawn((
                    Node {
                        width: px(6),
                        height: px(6),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(palette::CANDLE),
                    looks::glow(4.0),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(plate).add_child(dot);
        }
        _ => {}
    }
    let (words, hint) = words_of(offer.chip, d.lang);
    if let Some(words) = words {
        let words = dialog_label(commands, d.fonts, &words, chip_size(), ink);
        commands.entity(plate).add_child(words);
    }
    if let Some(hint) = hint {
        commands.entity(plate).insert(crate::hud::Hint(hint));
    }
    let cards = dialog_label(
        commands,
        d.fonts,
        &offer.cards.to_string(),
        chip_size() - 0.5,
        palette::DIALOG_SOFT,
    );
    commands.entity(plate).add_child(cards);
    plate
}
