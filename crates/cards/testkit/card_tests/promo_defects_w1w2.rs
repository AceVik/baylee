//! Behavioral tests for Wave 1 & Wave 2 pre-audit defects.
#[allow(clippy::wildcard_imports)]
use super::*;
pub use super::{
    counter_resources::{choose, prepared},
    partials_w1b_kit as kit1, partials_w2c_kit as kit2,
};
pub use baylee_cards_dsl::CounterKind;
pub use baylee_core::generated::{index, subtypes};
pub use baylee_engine::event::{Cause, DamageTarget, GameEvent};
pub use baylee_engine::zone::ZonePosition;

pub const P0: PlayerId = PlayerId::new(0);
pub const P1: PlayerId = PlayerId::new(1);

mod cleansing_meditation;
mod common_cause;
mod death_match;
mod eye_of_yawgmoth;
mod gaea_s_balance;
mod garruk_relentless;
mod gravegouger;
mod ichorid;
mod ill_gotten_gains;
mod koth_of_the_hammer;
mod merieke_ri_berit;
mod mogg_infestation;
mod monkey_cage;
mod nullmage_advocate;
mod order;
mod panoptic_mirror;
mod phyrexian_processor;
mod piper_s_melody;
mod proteus_staff;
mod pulsemage_advocate;
mod reborn_hero;
mod sarkhan_vol;
mod shimmering_citadel;
mod spurnmage_advocate;
mod trade_secrets;
