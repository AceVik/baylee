//! What a permanent tapped for mana produces where something is produced
//! instead (CR 106.12b): the whole production of the ability, once all of it
//! is known, and by every effect once in the order the player who makes the
//! mana chooses (CR 616.1).

use super::{AwaitingOp, Resolution, mana};
use crate::choice::Pending;
use crate::mana_rules::{self, Settled};
use crate::state::GameState;
use baylee_cards_dsl::ManaRestriction;
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;

/// Mana an ability makes, not yet produced.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct HeldMana {
    pub(super) player: PlayerId,
    pub(super) color: ManaColor,
    pub(super) amount: u16,
    pub(super) restriction: Option<ManaRestriction>,
}

/// Whether this resolution taps a permanent for mana that produces something
/// else.
pub(super) fn something_instead(state: &GameState, res: &Resolution) -> bool {
    state.effects.may_replace_mana()
        && tapped(state, res).is_some_and(|object| mana_rules::applies(state, object))
}

fn tapped<'a>(state: &'a GameState, res: &Resolution) -> Option<&'a crate::object::GameObject> {
    let identity = res.subject.mana_tap_source()?;
    state.damage_source(identity.object, Some(identity.version))
}

/// Whether the choice among `options` is about nothing, because the same mana
/// comes of all of them.
pub(super) fn all_make_the_same(
    state: &GameState,
    res: &Resolution,
    options: &[ManaColor],
    amount: u16,
) -> bool {
    if options.len() < 2 || state.rules_revision < 6 || !something_instead(state, res) {
        return false;
    }
    let Some(object) = tapped(state, res) else {
        return false;
    };
    let mut made = options.iter().map(|color| {
        let mut mana = [0; 6];
        mana[color.index()] = u32::from(amount);
        mana_rules::produced(state, object, mana)
    });
    let first = made.next();
    made.all(|other| Some(&other) == first.as_ref())
}

/// Produces what the ability made, at its end. A question where the order of
/// the effects decides which mana that is.
pub(super) fn settle(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let held = res.subject.take_held_mana();
    let first = held.first()?;
    let (player, restriction) = (first.player, first.restriction);
    let (mine, others): (Vec<_>, Vec<_>) = held.into_iter().partition(|m| m.player == player);
    for mana in others {
        res.subject.hold_mana(mana);
    }
    let mut made = [0_u32; 6];
    for mana in &mine {
        let of_type = &mut made[mana.color.index()];
        *of_type = of_type.saturating_add(u32::from(mana.amount));
    }
    let settled = match tapped(state, res) {
        Some(object) => mana_rules::produced(state, object, made),
        None => Settled::Mana(made),
    };
    match settled {
        Settled::Mana(mana) if mana == made => {
            for mana in mine {
                mana::deposit(
                    state,
                    res,
                    player,
                    mana.color,
                    mana.amount,
                    mana.restriction,
                );
            }
        }
        Settled::Mana(mana) => {
            for color in ManaColor::ALL {
                add(state, res, player, color, mana[color.index()], restriction);
            }
        }
        Settled::Choice(options) => {
            let colors = options.iter().map(|(color, _)| *color).collect();
            res.awaiting = Some(AwaitingOp::TappedMana {
                player,
                options,
                restriction,
            });
            return Some(Pending::ChooseColor {
                player,
                options: colors,
            });
        }
    }
    settle(state, res)
}

/// The mana `player` chose.
pub(super) fn chosen(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerId,
    options: &[(ManaColor, u32)],
    color: ManaColor,
    restriction: Option<ManaRestriction>,
) {
    if let Some((color, amount)) = options.iter().find(|(option, _)| *option == color) {
        add(state, res, player, *color, *amount, restriction);
    }
}

fn add(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerId,
    color: ManaColor,
    amount: u32,
    restriction: Option<ManaRestriction>,
) {
    match u16::try_from(amount) {
        Ok(0) => {}
        Ok(amount) => mana::deposit(state, res, player, color, amount, restriction),
        Err(_) => state.numeric_failure = Some("one mana production exceeds u16 units"),
    }
}
