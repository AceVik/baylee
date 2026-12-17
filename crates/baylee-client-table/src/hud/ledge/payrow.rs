//! The one row a payment is answered on: an armed spell's or ability's taps
//! before anything is sent, and a CR 605.3a window's alike.
//!
//! It replaced three things that said parts of the same sentence in three
//! places — the armed row's "Pay {cost} and cast", the window's "Pay now (tap
//! N)" / "Pay (tap N, 1 more than needed)" / "Untap all" / "Don't pay", and
//! the right strip's "Owed {cost} left {rest}" — with one compact row of
//! symbols (Fable's design, 09.12.2026): the way out, a glass capsule holding
//! the cost as mana pips (filled where the draft pays a symbol, a faint ring
//! where it does not), the tap symbol and how many permanents the draft taps,
//! how many it taps beyond the cost, and the reset; then the one primary,
//! ✓ Pay. Its words are tooltips (`Hint`), so the row stays the same width
//! whatever language it is read in.
//!
//! Built with the shelf, on its revision: the draft's suggestion and its
//! chosen and struck sources are in [`super::LedgeRevision`], so a click on a
//! land rebuilds this row and nothing per frame.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;

/// The pips' size on the row.
const PIP: f32 = 16.0;

/// The pips' size where the row is narrow (a phone, a small window).
const PIP_NARROW: f32 = 14.0;

/// The pips of one cost, and whether the draft pays each.
///
/// A generic symbol counts down: `{3}` with one paid shows a ring round
/// `{2}`, and is drawn filled with its printed number once paid. Every other
/// symbol is paid or not by the remainder's own matching
/// (`Staging::remaining_in`), symbol for symbol, so the row and the confirm
/// cannot disagree about what is covered.
#[must_use]
fn cost_pips(
    cost: &baylee_core::mana::ManaCost,
    open: &[baylee_core::mana::ManaSymbol],
) -> Vec<(baylee_client_core::manapip::Pip, bool)> {
    use baylee_core::mana::ManaSymbol;
    let mut left: Vec<ManaSymbol> = open.to_vec();
    let generic_open: u32 = left
        .iter()
        .map(|s| match s {
            ManaSymbol::Generic(n) => *n,
            _ => 0,
        })
        .sum();
    left.retain(|s| !matches!(s, ManaSymbol::Generic(_)));
    let symbols: Vec<ManaSymbol> = cost.symbols().collect();
    // Paid from the left: of two `{G}` with one still owed, the second is
    // the ring, so the row fills the way a cost is read.
    let mut paid = vec![true; symbols.len()];
    for (at, symbol) in symbols.iter().enumerate().rev() {
        if let Some(open) = left.iter().position(|s| s == symbol) {
            left.remove(open);
            paid[at] = false;
        }
    }
    symbols
        .into_iter()
        .zip(paid)
        .map(|(symbol, paid)| match symbol {
            ManaSymbol::Generic(n) if generic_open > 0 => (
                baylee_client_core::manapip::pip(ManaSymbol::Generic(generic_open.min(n))),
                false,
            ),
            symbol => (baylee_client_core::manapip::pip(symbol), paid),
        })
        .collect()
}

/// What the row says, read off the duel once per rebuild.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::hud) struct PayRow {
    /// The cost's pips, and whether each is paid.
    pub(in crate::hud) pips: Vec<(baylee_client_core::manapip::Pip, bool)>,
    /// How many permanents the draft taps.
    pub(in crate::hud) taps: usize,
    /// How many of the taps the player chose the cost does not need.
    pub(in crate::hud) spare: usize,
    /// Whether the player touched the draft: the reset is live.
    pub(in crate::hud) edited: bool,
    /// Whether the draft pays the whole cost: the primary is live.
    pub(in crate::hud) payable: bool,
    /// What the primary sends: `Confirm` in a window, `SendArmed` for an
    /// armed deed.
    pub(in crate::hud) primary: Says,
    /// The way out, and its words where an icon alone would hide a loss.
    pub(in crate::hud) out: (Says, Option<String>),
    /// The tooltip of the way out.
    pub(in crate::hud) out_hint: String,
    /// Whether granted mana actions are on offer beside the taps.
    pub(in crate::hud) granted: bool,
}

impl PayRow {
    /// The row for the payment being drafted, if any.
    pub(in crate::hud) fn of(duel: &Duel, lang: Lang) -> Option<Self> {
        let owner = duel.draft_owner()?;
        let cost = duel.draft_cost()?;
        let open = duel.draft_remaining()?;
        let pips = cost_pips(&cost, &open);
        let armed = matches!(owner, crate::PayFor::Armed(..));
        let out = if duel.cancellable_cast().is_some() {
            (Says::Command(super::MenuAction::CancelCast), None)
        } else if armed {
            (Says::Command(super::MenuAction::CancelArmed), None)
        } else {
            // Declining a tax, a pact or ward is no taking back: the icon
            // keeps its words, and a pact's are the loss it is.
            (
                Says::Command(super::MenuAction::DeclinePayment),
                Some(
                    duel.declining_costs()
                        .unwrap_or(Phrase::DeclinePayment)
                        .text(lang)
                        .to_string(),
                ),
            )
        };
        let out_hint = if armed {
            Phrase::PayCancelHint
        } else {
            duel.declining_costs().unwrap_or(Phrase::DeclinePayment)
        }
        .text(lang)
        .to_string();
        Some(Self {
            pips,
            taps: duel.drafted_steps().len(),
            spare: duel.staged_spare(),
            edited: duel.pay_staged.is_edited(),
            payable: open.is_empty(),
            primary: if armed {
                Says::Command(super::MenuAction::SendArmed)
            } else {
                Says::Answer(PromptAction::Confirm)
            },
            out,
            out_hint,
            granted: !armed && !super::granted_offers(duel).is_empty(),
        })
    }

    /// How wide the row stands, for the shelf's arrangement
    /// (`baylee_client_core::ledge::arrange`), before it is laid out: its
    /// key caps left out, which the arrangement reckons on its own, as it
    /// does for every answer.
    pub(in crate::hud) fn width(&self, narrow: bool, lang: Lang) -> f32 {
        let pip = if narrow { PIP_NARROW } else { PIP };
        #[allow(clippy::cast_precision_loss)] // a cost has a handful of symbols
        let pips = self.pips.len() as f32 * (pip + 4.0);
        let out = BUTTON_H
            + self
                .out
                .1
                .as_deref()
                .filter(|_| !narrow)
                .map_or(0.0, |words| super::text_width(words, LABEL_PT, true) + 8.0);
        let primary = primary_width(lang, None, narrow);
        out + pips + CAPSULE_FIXED + primary + 3.0 * baylee_client_core::ledge::BUTTON_GAP
    }
}

/// The primary's width: its ✓, its word and the key cap it shows while the
/// draft pays, never less than [`PRIMARY_W`]. Reckoned with the cap whether
/// or not it shows, so the row never moves when the payment becomes payable,
/// a count changes or the language does. Narrow, the ✓ alone.
fn primary_width(lang: Lang, cap: Option<&str>, narrow: bool) -> f32 {
    if narrow {
        return BUTTON_H;
    }
    let word = super::text_width(Phrase::PayGo.text(lang), LABEL_PT, true);
    let cap = cap.map_or(0.0, |cap| super::buttons::cap_width(cap) + super::CAP_GAP);
    PRIMARY_W.max(ICON_W + super::CAP_GAP + word + 2.0 * super::BUTTON_PAD_X) + cap
}

/// How wide one icon of the row ([`icon`]) stands.
const ICON_W: f32 = 13.0;

/// What the payment is for, by name, for the shelf's sentence beside the
/// row: the armed card or permanent, or the spell whose window is open.
/// `None` for a tax, a pact or ward, which the shelf's own question names.
pub(in crate::hud) fn paid_for(duel: &Duel) -> Option<String> {
    let view = duel.view.as_ref()?;
    let id = match duel.draft_owner()? {
        crate::PayFor::Armed(id, _) => id,
        crate::PayFor::Window(_) => view.casting?,
    };
    view.object(id).map(|o| o.name.to_string()).or_else(|| {
        baylee_client_core::decision::hand(view)
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
    })
}

/// Below this width the row folds to icons: the primary loses its word and
/// the pips shrink (a phone at 844 × 390, a narrow window).
pub(in crate::hud) const NARROW_PAY: i32 = 960;

/// The primary's least width ([`primary_width`] widens it for a long word).
const PRIMARY_W: f32 = 112.0;

/// What the capsule holds besides its pips: the tap count, the spare slot,
/// the reset and its own padding.
const CAPSULE_FIXED: f32 = 104.0;

/// Spawns the row into `row`: the way out, the capsule, the granted
/// actions where offered, and the primary.
#[allow(clippy::too_many_arguments)] // the row, its words and its two caps
pub(in crate::hud) fn spawn_pay_row(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    row: Entity,
    pay: &PayRow,
    caps: [Option<&str>; 2],
    narrow: bool,
    controls: Controls,
    decision_id: Option<baylee_client_core::interaction::DecisionId>,
) {
    let tag = |commands: &mut Commands, button: Entity, says: Says| match says {
        Says::Answer(action) => {
            commands.entity(button).insert(PromptButton {
                decision_id,
                action,
            });
        }
        Says::Command(action) => {
            commands.entity(button).insert(super::MenuButton { action });
        }
        // A payment is this seat's own question: no switch stands in it.
        Says::Switch(rule) => {
            commands
                .entity(button)
                .insert(super::switches::ShelfSwitch(rule));
        }
    };

    // The way out: an icon, and its words only where the icon would hide
    // a loss.
    let out = controls.answer(
        commands,
        fonts,
        pay.out.1.as_deref().filter(|_| !narrow).unwrap_or(""),
        Weight::Ghost,
        caps[1].filter(|_| !narrow),
    );
    let close = icon(
        commands,
        fonts,
        glyph::CLOSE,
        palette::DIALOG_SOFT,
        controls,
    );
    commands.entity(out).insert_children(0, &[close]);
    commands
        .entity(out)
        .insert(crate::hud::Hint(pay.out_hint.clone()));
    tag(commands, out, pay.out.0);
    commands.entity(row).add_child(out);

    let capsule = spawn_capsule(commands, fonts, lang, pay, narrow, controls);
    commands.entity(row).add_child(capsule);

    if pay.granted {
        let more = controls.answer(commands, fonts, "", Weight::Secondary, None);
        let mark = icon(commands, fonts, glyph::MORE, palette::DIALOG_INK, controls);
        commands.entity(more).add_child(mark);
        commands.entity(more).insert((
            crate::hud::Hint(Phrase::GrantedActions.text(lang).to_string()),
            super::MenuButton {
                action: super::MenuAction::ToggleGrantedActions,
            },
        ));
        commands.entity(row).add_child(more);
    }

    // The primary: ✓ and one word, always the same; dead while the draft
    // pays short and nothing plans the rest.
    let weight = if pay.payable {
        Weight::Candle
    } else {
        Weight::Dead
    };
    let width = controls
        .size(primary_width(lang, caps[0], narrow))
        .max(controls.hit);
    let primary = controls.answer(
        commands,
        fonts,
        if narrow { "" } else { Phrase::PayGo.text(lang) },
        weight,
        caps[0].filter(|_| !narrow && pay.payable),
    );
    let (_, _, ink) = weight.colours();
    let check = icon(commands, fonts, glyph::CHECK, ink, controls);
    commands.entity(primary).insert_children(0, &[check]);
    commands
        .entity(primary)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = px(width);
            node.justify_content = JustifyContent::Center;
        });
    if pay.payable {
        tag(commands, primary, pay.primary);
    }
    commands.entity(row).add_child(primary);
}

/// One icon of the interface's own font, sized for the row.
fn icon(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    ink: Color,
    controls: Controls,
) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            super::icon_tf(fonts, controls.size(13.0)),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// The capsule of glass in the middle of the pay row: what the payment
/// costs, and what the draft does about it — the cost as pips, the tap
/// count, the spare mana and the reset.
fn spawn_capsule(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    pay: &PayRow,
    narrow: bool,
    controls: Controls,
) -> Entity {
    let capsule = commands
        .spawn((
            Node {
                height: px(BUTTON_H.max(controls.hit)),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(4.0),
                padding: UiRect::axes(px(8.0), px(2.0)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(BUTTON_H / 2.0)),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Reading),
            crate::hud::Hint(Phrase::PayCostHint.text(lang).to_string()),
        ))
        .id();
    let size = controls.size(if narrow { PIP_NARROW } else { PIP });
    for (pip, paid) in &pay.pips {
        let mark = if *paid {
            crate::manaui::spawn_pip(commands, fonts, *pip, size)
        } else {
            crate::manaui::spawn_pip_open(commands, fonts, *pip, size)
        };
        commands.entity(capsule).add_child(mark);
    }
    let rule = commands
        .spawn((
            Node {
                width: px(1),
                height: px(size),
                margin: UiRect::horizontal(px(3.0)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(capsule).add_child(rule);
    // The tap symbol and the count: how many permanents Pay taps.
    if let Some(tap) = baylee_client_core::manapip::symbol("T") {
        let mark = crate::manaui::spawn_pip(commands, fonts, tap, size - 2.0);
        commands.entity(capsule).add_child(mark);
    }
    let count = commands
        .spawn((
            Text::new(pay.taps.to_string()),
            tf_bold(fonts, controls.size(LABEL_PT)),
            TextColor(palette::DIALOG_INK),
            Node {
                min_width: px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(capsule).add_child(count);
    // The spare slot holds its room whether or not anything is spare, so a
    // tap chosen beyond the cost never moves the row.
    let spare = commands
        .spawn((
            Text::new(if pay.spare > 0 {
                format!("+{}", pay.spare)
            } else {
                String::new()
            }),
            tf_bold(fonts, controls.size(LABEL_PT)),
            TextColor(palette::CANDLE),
            Node {
                width: px(controls.size(18.0)),
                ..default()
            },
        ))
        .id();
    if pay.spare > 0 {
        commands.entity(spare).insert(crate::hud::Hint(
            Phrase::PaySpareHint.fill(lang, &[&pay.spare.to_string()]),
        ));
    } else {
        commands.entity(spare).insert(Pickable::IGNORE);
    }
    commands.entity(capsule).add_child(spare);
    // The reset: always in its place, live only once the draft was touched.
    let reset = spawn_reset(commands, fonts, lang, pay.edited, controls);
    commands.entity(capsule).add_child(reset);
    capsule
}

/// The pay row's reset: restores the suggestion, live only once the
/// player touched the draft (`edited`).
fn spawn_reset(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    edited: bool,
    controls: Controls,
) -> Entity {
    let size = (BUTTON_H - 6.).max(controls.hit);
    let reset = commands
        .spawn((
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(size / 2.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .id();
    let ink = if edited {
        palette::DIALOG_INK
    } else {
        palette::DIALOG_INK.with_alpha(0.3)
    };
    let mark = icon(commands, fonts, glyph::HISTORY, ink, controls);
    commands.entity(reset).add_child(mark);
    if edited {
        commands.entity(reset).insert((
            Feel::new(Color::NONE),
            crate::hud::Hint(Phrase::PayResetHint.text(lang).to_string()),
            super::MenuButton {
                action: super::MenuAction::UnstagePayment,
            },
        ));
    } else {
        commands.entity(reset).insert(Pickable::IGNORE);
    }
    reset
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::mana::{ManaCost, ManaSymbol};

    /// Whether each pip of `cost` is drawn paid, with `open` still owed.
    fn paid(cost: &str, open: &[ManaSymbol]) -> Vec<bool> {
        cost_pips(&ManaCost::parse(cost), open)
            .into_iter()
            .map(|(_, paid)| paid)
            .collect()
    }

    /// A pip is open exactly where the remainder still asks for its symbol,
    /// one for one, and a generic one counts down rather than vanishing.
    #[test]
    fn the_pips_say_what_is_paid_symbol_for_symbol() {
        assert_eq!(paid("{2}{G}{G}", &[]), [true, true, true]);
        assert_eq!(
            paid("{2}{G}{G}", &[ManaSymbol::Green]),
            [true, true, false],
            "one green still owed: one of the two green pips is a ring"
        );
        let pips = cost_pips(
            &ManaCost::parse("{3}{U}"),
            &[ManaSymbol::Generic(1), ManaSymbol::Blue],
        );
        assert_eq!(
            pips,
            [
                (
                    baylee_client_core::manapip::pip(ManaSymbol::Generic(1)),
                    false
                ),
                (baylee_client_core::manapip::pip(ManaSymbol::Blue), false),
            ],
            "{{3}} with two paid shows a ring round {{1}}"
        );
    }

    /// The row over a window owing `{1}` with two Forests: payable at once by
    /// the suggestion, one tap, nothing spare, nothing touched, and Pay is
    /// the window's own confirm; striking the lit Forest keeps it payable
    /// with the other and makes the reset live.
    #[test]
    fn the_row_follows_the_draft() {
        let mut duel = crate::owed_tests::seat_with_two_forests(Some(ManaCost::parse("{1}")));
        let row = PayRow::of(&duel, Lang::En).expect("a window is a payment");
        assert!(row.payable && !row.edited);
        assert_eq!((row.taps, row.spare), (1, 0));
        assert_eq!(row.primary, Says::Answer(PromptAction::Confirm));
        assert_eq!(
            row.out.0,
            Says::Command(super::super::MenuAction::DeclinePayment),
            "declining a window is the way out, in words"
        );
        assert!(row.out.1.is_some());

        let lit = duel.owed_plan.as_ref().expect("a suggestion").steps[0].source;
        assert!(duel.strike(lit));
        let row = PayRow::of(&duel, Lang::En).expect("still a payment");
        assert!(row.payable, "the other Forest pays");
        assert!(row.edited, "and the reset is live");
        assert_eq!(row.taps, 1);
    }

    /// Nothing drafted, nothing drawn: a quiet priority has no pay row.
    #[test]
    fn a_quiet_priority_has_no_pay_row() {
        let duel = crate::owed_tests::seat_with_two_forests(None);
        assert!(PayRow::of(&duel, Lang::En).is_none());
    }
}
