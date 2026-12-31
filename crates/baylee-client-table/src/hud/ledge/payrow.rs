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
//! A Phyrexian symbol of an armed deed is a switch of two halves, its mana
//! and 2 life, the chosen one bright: one press turns it, and the life total
//! stands behind the pips, as it is and as it will be (`crate::phyrexian`).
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

/// One symbol of the cost on the row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::hud) struct PayPip {
    /// The symbol, a generic one counted down to what is still owed.
    pub(in crate::hud) pip: baylee_client_core::manapip::Pip,
    /// Whether the draft pays it.
    pub(in crate::hud) paid: bool,
    /// The switch a Phyrexian symbol is, while it can still be turned.
    pub(in crate::hud) switch: Option<LifeSwitch>,
}

/// A Phyrexian symbol's two ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::hud) struct LifeSwitch {
    /// Which Phyrexian symbol of the cost it is, from 0.
    pub(in crate::hud) symbol: u8,
    /// Whether it is paid with 2 life.
    pub(in crate::hud) by_life: bool,
    /// Whether the life for it is there, beside what the others take.
    pub(in crate::hud) affordable: bool,
}

/// The pips of one cost, and whether the draft pays each. `by_life` are the
/// Phyrexian symbols paid with life, `life` the total they are paid from;
/// `None` where the row has no symbol to switch.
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
    by_life: u32,
    life: Option<i32>,
) -> Vec<PayPip> {
    use baylee_client_core::phyrexian;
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
    let mut nth = 0;
    let switches: Vec<Option<LifeSwitch>> = symbols
        .iter()
        .map(|symbol| {
            let life = life.filter(|_| phyrexian::as_mana(*symbol).is_some())?;
            let symbol = nth;
            nth += 1;
            let bit = phyrexian::bit(symbol);
            Some(LifeSwitch {
                symbol: u8::try_from(symbol).ok()?,
                by_life: by_life & bit != 0,
                affordable: phyrexian::life_of(by_life | bit) <= life,
            })
        })
        .collect();
    // Paid from the left: of two `{G}` with one still owed, the second is
    // the ring, so the row fills the way a cost is read. A Phyrexian symbol
    // is owed as its mana, and before a plain one of the same colour: it is
    // the one the player can still pay another way.
    let mut paid = vec![true; symbols.len()];
    for switched in [true, false] {
        for (at, symbol) in symbols.iter().enumerate().rev() {
            if switches[at].is_some() != switched || switches[at].is_some_and(|s| s.by_life) {
                continue;
            }
            let owed = if switched {
                phyrexian::as_mana(*symbol).unwrap_or(*symbol)
            } else {
                *symbol
            };
            if let Some(open) = left.iter().position(|s| *s == owed) {
                left.remove(open);
                paid[at] = false;
            }
        }
    }
    symbols
        .into_iter()
        .zip(paid)
        .zip(switches)
        .map(|((symbol, paid), switch)| match symbol {
            ManaSymbol::Generic(n) if generic_open > 0 => PayPip {
                pip: baylee_client_core::manapip::pip(ManaSymbol::Generic(generic_open.min(n))),
                paid: false,
                switch,
            },
            // A switch shows the mana its symbol asks for, as the payment
            // window does once the symbol is settled so.
            symbol => PayPip {
                pip: baylee_client_core::manapip::pip(
                    switch
                        .and_then(|_| phyrexian::as_mana(symbol))
                        .unwrap_or(symbol),
                ),
                paid,
                switch,
            },
        })
        .collect()
}

/// What the row says, read off the duel once per rebuild.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::hud) struct PayRow {
    /// The cost's pips, and whether each is paid.
    pub(in crate::hud) pips: Vec<PayPip>,
    /// The life total now and after paying, while a symbol can be paid with
    /// life.
    pub(in crate::hud) life: Option<baylee_client_core::phyrexian::Readout>,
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
        let life = duel.life_readout();
        let pips = cost_pips(
            &cost,
            &open,
            duel.pay_staged.by_life(),
            life.map(|life| life.before),
        );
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
            life,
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

    /// Whether what is still open can be paid with life: every open symbol
    /// is a switch that is not turned yet. The shelf's sentence says so.
    pub(in crate::hud) fn asks_for_life(&self) -> bool {
        !self.payable
            && self
                .pips
                .iter()
                .filter(|pip| !pip.paid)
                .all(|pip| pip.switch.is_some_and(|switch| switch.affordable))
    }

    /// Whether paying as drafted takes the last life. The shelf's sentence
    /// says so: a hint alone never reaches a finger.
    pub(in crate::hud) fn takes_the_last_life(&self) -> bool {
        self.life
            .is_some_and(|life| life.tone() == baylee_client_core::phyrexian::Tone::Last)
    }

    /// The widest thing the life readout may say for this cost, which is the
    /// room it always takes: turning a switch never moves the row.
    fn life_width(&self, size: f32) -> f32 {
        let Some(life) = self.life else {
            return 0.0;
        };
        let least = life.after.min(
            life.before
                - baylee_client_core::phyrexian::LIFE
                    * i32::try_from(self.pips.iter().filter(|pip| pip.switch.is_some()).count())
                        .unwrap_or(0),
        );
        let widest = [life.before, least]
            .map(|total| super::text_width(&total.to_string(), size, true))
            .into_iter()
            .fold(0.0, f32::max);
        // The heart, the total, the arrow, the new total and their gaps.
        size + 2.0 * widest + super::text_width(TO, size, true) + 8.0
    }

    /// How wide the row stands, for the shelf's arrangement
    /// (`baylee_client_core::ledge::arrange`), before it is laid out: its
    /// key caps left out, which the arrangement reckons on its own, as it
    /// does for every answer.
    pub(in crate::hud) fn width(&self, narrow: bool, lang: Lang) -> f32 {
        let pip = if narrow { PIP_NARROW } else { PIP };
        let pips: f32 = self
            .pips
            .iter()
            .map(|p| {
                4.0 + if p.switch.is_some() {
                    switch_width(pip)
                } else {
                    pip
                }
            })
            .sum::<f32>()
            + self.life.map_or(0.0, |_| self.life_width(LABEL_PT) + 4.0);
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

/// Between the life total before and after.
const TO: &str = " → ";

/// How wide a Phyrexian symbol's switch stands with pips of `pip`: its two
/// halves with their padding, the disc in one, the heart and its 2 in the
/// other.
fn switch_width(pip: f32) -> f32 {
    2.0 * (pip + 2.0 * HALF_PAD) + pip * 0.55 + 2.0
}

/// How tall a switch stands, all of it pressable: as much of the capsule's
/// inside as leaves its edge clear. A finger's is [`Controls::hit`].
const SWITCH_H: f32 = BUTTON_H - 4.0;

/// How bright the plate under what pays a switch's symbol is.
const CHOSEN: f32 = 0.2;

/// The padding of each half of a switch ([`switch_width`]).
const HALF_PAD: f32 = 4.0;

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
    (row, back): (Entity, Entity),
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
    };

    // The way out: an icon, and its words only where the icon would hide
    // a loss.
    let out = controls.answer(
        commands,
        fonts,
        pay.out.1.as_deref().filter(|_| !narrow).unwrap_or(""),
        // Alone at a phone's left thumb it is a button of its own, not the
        // quiet end of a row.
        if controls.phone {
            Weight::Secondary
        } else {
            Weight::Ghost
        },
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
    commands.entity(back).add_child(out);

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
            crate::shellkit::glass::pane_of(
                &crate::shellkit::look::DUSK,
                crate::shellkit::glass::Density::Reading,
            ),
            crate::hud::Hint(Phrase::PayCostHint.text(lang).to_string()),
        ))
        .id();
    let size = controls.size(if narrow { PIP_NARROW } else { PIP });
    for pip in &pay.pips {
        let mark = match pip.switch {
            Some(switch) => spawn_switch(commands, fonts, lang, pip, switch, size, controls),
            None if pip.paid => crate::manaui::spawn_pip(commands, fonts, pip.pip, size),
            None => crate::manaui::spawn_pip_open(commands, fonts, pip.pip, size),
        };
        commands.entity(capsule).add_child(mark);
    }
    if let Some(life) = pay.life {
        let width = controls.size(pay.life_width(LABEL_PT));
        let readout = spawn_life(commands, fonts, lang, life, width, controls);
        commands.entity(capsule).add_child(readout);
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

// The hand below the row owns touches that fall past the switch.
// Give the switch itself the full hit area in that direction.
fn switch_height(controls: Controls) -> f32 {
    if controls.phone {
        crate::shellkit::phone::units(40.)
    } else {
        SWITCH_H.max(controls.hit)
    }
}

/// A Phyrexian symbol as the switch it is. On its mana it shows the disc on
/// a plate and, faint, the 2 life it could take instead; on life it shows
/// the heart and what goes, and no mana symbol at all, so which of two
/// symbols takes life is read without comparing their colours. One press
/// anywhere on it turns it.
fn spawn_switch(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    pip: &PayPip,
    switch: LifeSwitch,
    size: f32,
    controls: Controls,
) -> Entity {
    let height = switch_height(controls);
    let mut control = commands.spawn((
        Node {
            width: px(switch_width(size).max(controls.hit)),
            height: px(height),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(SWITCH_H / 2.0)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(palette::DIALOG_SOFT.with_alpha(0.55)),
        super::MenuButton {
            action: super::MenuAction::PayLife(switch.symbol),
        },
        crate::hud::Hint(
            if switch.by_life {
                Phrase::PhyrexianToMana
            } else if switch.affordable {
                Phrase::PhyrexianToLife
            } else {
                Phrase::PhyrexianNoLife
            }
            .text(lang)
            .to_string(),
        ),
    ));
    control.insert(Feel {
        hot: Some(palette::DIALOG_LIT),
        ..Feel::new(Color::NONE)
    });
    let control = control.id();
    // The capsule's own corner, so that a finger's tall switch is a rounded
    // field and not an ellipse.
    let corner = BorderRadius::all(px(SWITCH_H / 2.0));
    let half = |commands: &mut Commands, lit: bool, grow: f32| {
        commands
            .spawn((
                Node {
                    height: percent(100),
                    flex_grow: grow,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(1.0),
                    border_radius: corner,
                    ..default()
                },
                // A plate of plain light: a warm one read as red mana under
                // the disc.
                BackgroundColor(if lit {
                    palette::DIALOG_INK.with_alpha(CHOSEN)
                } else {
                    Color::NONE
                }),
                Pickable::IGNORE,
            ))
            .id()
    };
    if !switch.by_life {
        let mana = half(commands, true, 1.0);
        let disc = if pip.paid {
            crate::manaui::spawn_pip(commands, fonts, pip.pip, size)
        } else {
            crate::manaui::spawn_pip_open(commands, fonts, pip.pip, size)
        };
        commands.entity(mana).add_child(disc);
        commands.entity(control).add_child(mana);
    }
    let life = half(commands, switch.by_life, 1.55);
    let ink = if switch.by_life {
        palette::DANGER
    } else if switch.affordable {
        palette::DIALOG_SOFT
    } else {
        palette::DIALOG_SOFT.with_alpha(0.35)
    };
    let heart = commands
        .spawn((
            Text::new(glyph::HEART.to_string()),
            super::icon_tf(fonts, size * 0.7),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let two = commands
        .spawn((
            Text::new(if switch.by_life {
                format!("\u{2212}{}", baylee_client_core::phyrexian::LIFE)
            } else {
                baylee_client_core::phyrexian::LIFE.to_string()
            }),
            tf_bold(fonts, size * 0.8),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(life).add_children(&[heart, two]);
    commands.entity(control).add_child(life);
    control
}

/// The life total beside the pips: as it is, and as Pay leaves it once a
/// symbol is switched to life, in the warning ink where that is little. Its
/// room is always the same ([`PayRow::life_width`]).
fn spawn_life(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    life: baylee_client_core::phyrexian::Readout,
    width: f32,
    controls: Controls,
) -> Entity {
    use baylee_client_core::phyrexian::Tone;
    let after =
        || Phrase::PayLifeAfter.fill(lang, &[&life.before.to_string(), &life.after.to_string()]);
    let (ink, hint) = match life.tone() {
        Tone::Calm if !life.pays() => (
            palette::DIALOG_SOFT,
            Phrase::PayLifeNow.fill(lang, &[&life.before.to_string()]),
        ),
        Tone::Calm => (palette::DIALOG_INK, after()),
        Tone::Low => (palette::DANGER, after()),
        Tone::Last => (palette::DANGER, Phrase::PayLifeLast.text(lang).to_string()),
    };
    let readout = commands
        .spawn((
            Node {
                width: px(width),
                height: percent(100),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(4.0),
                ..default()
            },
            crate::hud::Hint(hint),
        ))
        .id();
    let heart = commands
        .spawn((
            Text::new(glyph::HEART.to_string()),
            super::icon_tf(fonts, controls.size(LABEL_PT - 2.0)),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let total = commands
        .spawn((
            Text::new(if life.pays() {
                format!("{}{TO}{}", life.before, life.after)
            } else {
                life.before.to_string()
            }),
            tf_bold(fonts, controls.size(LABEL_PT)),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(readout).add_children(&[heart, total]);
    readout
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
        cost_pips(&ManaCost::parse(cost), open, 0, None)
            .into_iter()
            .map(|pip| pip.paid)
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
            0,
            None,
        );
        let open = |symbol| PayPip {
            pip: baylee_client_core::manapip::pip(symbol),
            paid: false,
            switch: None,
        };
        assert_eq!(
            pips,
            [open(ManaSymbol::Generic(1)), open(ManaSymbol::Blue)],
            "{{3}} with two paid shows a ring round {{1}}"
        );
    }

    /// Each Phyrexian symbol is a switch of its own: open where neither its
    /// mana nor life pays it, paid by whichever does, and the open one is
    /// the one the player can still turn, before a plain symbol of the same
    /// colour.
    #[test]
    fn a_phyrexian_symbol_is_a_switch() {
        let read = |cost: &str, open: &[ManaSymbol], by_life: u32, life: i32| {
            cost_pips(&ManaCost::parse(cost), open, by_life, Some(life))
                .into_iter()
                .map(|pip| {
                    (
                        pip.paid,
                        pip.switch.map(|s| (s.symbol, s.by_life, s.affordable)),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            read("{1}{B/P}{B/P}", &[ManaSymbol::Black], 0, 20),
            [
                (true, None),
                (true, Some((0, false, true))),
                (false, Some((1, false, true))),
            ]
        );
        assert_eq!(
            read("{1}{B/P}{B/P}", &[], 0b01, 3),
            [
                (true, None),
                (true, Some((0, true, true))),
                (true, Some((1, false, false))),
            ],
            "with 3 life the second 2 are not there"
        );
        assert_eq!(
            cost_pips(&ManaCost::parse("{R/P}"), &[], 0, Some(20))[0].pip,
            baylee_client_core::manapip::pip(ManaSymbol::Red),
            "the switch says which mana it is"
        );
        let mixed = read("{B}{B/P}", &[ManaSymbol::Black], 0, 20);
        assert!(
            mixed.iter().all(|(paid, switch)| *paid == switch.is_none()),
            "the open one is the switch: {mixed:?}"
        );
    }

    /// `{1}{B/P}{B/P}` with neither black symbol paid: the longest row that
    /// asks for life.
    fn dismember_unpaid() -> PayRow {
        PayRow {
            pips: cost_pips(
                &ManaCost::parse("{1}{B/P}{B/P}"),
                &[ManaSymbol::Black, ManaSymbol::Black],
                0,
                Some(40),
            ),
            life: Some(baylee_client_core::phyrexian::Readout::of(40, 0, 0)),
            taps: 1,
            spare: 0,
            edited: true,
            payable: false,
            primary: Says::Command(super::super::MenuAction::SendArmed),
            out: (Says::Command(super::super::MenuAction::CancelArmed), None),
            out_hint: String::new(),
            granted: false,
        }
    }

    /// What the shelf says about an open Phyrexian symbol stands beside the
    /// longest such cost on a 1280 window in every language, key caps given
    /// up first: a longer sentence runs over the hand's tools.
    #[test]
    fn the_words_about_life_fit_a_1280_shelf_in_every_language() {
        let row = dismember_unpaid();
        assert!(row.asks_for_life());
        assert!(!row.takes_the_last_life());
        let last = PayRow {
            life: Some(baylee_client_core::phyrexian::Readout::of(5, 0b11, 1)),
            ..row.clone()
        };
        assert!(last.takes_the_last_life());
        let (left, right) = super::super::tests::both_ends(1280, Controls::default(), true);
        let room = 1280.0 - left - right - 2.0 * baylee_client_core::ledge::COLUMN_GAP;
        for lang in Lang::ALL {
            for words in [
                Phrase::PhyrexianOpen,
                Phrase::PhyrexianShort,
                Phrase::PhyrexianNoLife,
                Phrase::PayLifeLast,
            ] {
                let words = words.text(lang);
                let wide =
                    super::super::mid_width(Some(words), super::super::Clock::None, &[], &[])
                        + row.width(false, lang);
                assert!(wide <= room, "{lang:?}: {words:?} makes {wide} > {room}");
            }
        }
    }

    /// The layout app with the face a sentence is written in. It leaves that
    /// one to a wider stand-in, which wraps where the client does not.
    fn layout_app_with_the_italic() -> (App, UiFonts) {
        let (mut app, mut fonts) = crate::shellkit::header::testing::layout_app();
        let face = include_bytes!("../../../../baylee-client/assets/fonts/AlegreyaSans-Italic.ttf");
        fonts.italic = app
            .world_mut()
            .resource_mut::<Assets<Font>>()
            .add(Font::from_bytes(face.to_vec()));
        (app, fonts)
    }

    /// A finger's tray in the shelf of a window this wide.
    fn finger_tray(
        commands: &mut Commands,
        window_w: i32,
        controls: Controls,
        room: super::super::controls::Room,
    ) -> Entity {
        let wide = f32::from(u16::try_from(window_w).unwrap());
        let side = super::super::Side::Mid(wide / 2.0, window_w);
        let column = commands.spawn(super::super::column_node(side)).id();
        let shelf = Node {
            width: px(wide),
            height: px(super::super::hand::LEDGE_H),
            ..default()
        };
        commands.spawn(shelf).add_child(column);
        controls.middle(commands, column, room, false)
    }

    /// The same words under a finger, on a phone and on a 1280 window: in the
    /// tray, beside the row, and written out within the height it has. The
    /// sentence once stood as wide as its longest word and ran down over the
    /// hand.
    #[test]
    fn the_words_about_life_stand_in_a_fingers_tray() {
        use crate::shellkit::Platform;
        use crate::shellkit::header::testing::bounds;

        let mut wrong = Vec::new();
        for size in [UVec2::new(844, 390), UVec2::new(1280, 720)] {
            let platform = if size.x < 1000 {
                Platform::Mobile
            } else {
                Platform::Desktop
            };
            let scale = crate::hud::scale::fit_scale(size.as_vec2(), platform);
            let controls = Controls::touch(scale);
            #[allow(clippy::cast_possible_truncation)] // logical window width
            let window_w = (size.as_vec2().x / scale) as i32;
            let (mut app, fonts) = layout_app_with_the_italic();
            app.insert_resource(UiScale(scale));
            app.world_mut().spawn(Window {
                resolution: bevy::window::WindowResolution::new(size.x, size.y)
                    .with_scale_factor_override(1.),
                ..default()
            });
            let mut trays = Vec::new();
            let mut commands = app.world_mut().commands();
            let rooms = super::super::tests::finger_rooms(window_w, controls);
            for (lang, room) in Lang::ALL
                .into_iter()
                .flat_map(|l| rooms.map(|room| (l, room)))
            {
                for words in [
                    Phrase::PhyrexianOpen,
                    Phrase::PhyrexianShort,
                    Phrase::PayLifeLast,
                ] {
                    let words = words.text(lang);
                    let tray = finger_tray(&mut commands, window_w, controls, room);
                    let line = super::super::sentence(
                        &mut commands,
                        &fonts,
                        words,
                        controls.size(super::super::SENTENCE_PT),
                        palette::DANGER,
                    );
                    controls.hold_sentence(&mut commands, line, words);
                    let row = commands
                        .spawn(Node {
                            column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                            ..default()
                        })
                        .id();
                    commands.entity(tray).add_children(&[line, row]);
                    spawn_pay_row(
                        &mut commands,
                        &fonts,
                        lang,
                        (row, row),
                        &dismember_unpaid(),
                        [None, None],
                        false,
                        controls,
                        None,
                    );
                    trays.push((lang, words, tray, line, row));
                }
            }
            app.world_mut().flush();
            for _ in 0..3 {
                app.update();
            }
            let world = app.world();
            for (lang, words, tray, line, row) in trays {
                let written = world
                    .get::<bevy::text::TextLayoutInfo>(line)
                    .expect("a text")
                    .size;
                let [tray, line, row] = [tray, line, row].map(|at| bounds(world, at));
                let beside = line.min.x >= tray.min.x - 0.5
                    && line.max.x <= row.min.x + 0.5
                    && row.max.x <= tray.max.x + 0.5;
                let whole = written.x > 0.0
                    && written.y <= line.height() + 0.5
                    && line.height() <= tray.height();
                if !(beside && whole) {
                    wrong.push(format!(
                        "{size} {lang:?} {words:?}: {written} in {line:?} beside {row:?} in {tray:?}"
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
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
