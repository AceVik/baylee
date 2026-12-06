//! What Encoder 11 shows at the decision where the evaluated seat cast a
//! named spell: the candidate's wanted side, the legal targets it counts on
//! each side, and the untargetable flags of the other seats' permanents.
//! The view is the one the live seat is asked with.

use std::path::Path;

use baylee_engine::choice::PlayerAction;
use baylee_train::features4::pack_object_id;
use baylee_train::features11::{
    KEYWORD_COLUMNS, OPPONENT_COLUMN, OWN_COLUMN, READ_COLUMN, SIDE_COLUMN, TEAMMATE_COLUMN,
    UNTARGETABLE_COLUMN, encode_candidates11, encode_state11,
};

use crate::game::{Event, Game};
use crate::names::{self, Names};

/// Prints the Encoder 11 reading of every cast of `spell` in `turn`.
pub(super) fn check(run: &Path, game: u64, turn: u32, spell: &str) -> anyhow::Result<()> {
    let record = Game::load(run, game)?;
    let focal = usize::from(record.seat.get());
    let mut found = false;
    record.replay(false, |event| {
        let Event::Decision(decision) = event else {
            return Ok(());
        };
        let PlayerAction::CastSpell { card } = decision.action else {
            return Ok(());
        };
        if decision.views[focal].turn != turn {
            return Ok(());
        }
        let names = Names::of(decision.views);
        if names.name(*card) != spell {
            return Ok(());
        }
        found = true;
        let view = decision.asked.unwrap_or(&decision.views[focal]);
        let state = encode_state11(view, Some(decision.pending), None, &[None, None]);
        let candidates = encode_candidates11(&state, view, decision.pending);
        let wanted = format!("{:?}", decision.action);
        println!("{spell}, turn {turn}, viewer {}", names::seat(view.seat));
        let Some(candidate) = candidates
            .candidates
            .iter()
            .find(|c| c.action.as_ref().map(|a| format!("{a:?}")) == Some(wanted.clone()))
        else {
            println!("  no candidate for {wanted}");
            return Ok(());
        };
        let f = &candidate.feat;
        println!(
            "  read {} side {:+} own {:.3} teammate {:.3} opponent {:.3} (counts x8: {} {} {})",
            f[READ_COLUMN],
            f[SIDE_COLUMN],
            f[OWN_COLUMN],
            f[TEAMMATE_COLUMN],
            f[OPPONENT_COLUMN],
            (f[OWN_COLUMN] * 8.0).round(),
            (f[TEAMMATE_COLUMN] * 8.0).round(),
            (f[OPPONENT_COLUMN] * 8.0).round(),
        );
        println!(
            "  permanents of the other seats (name, controller, keywords, untargetable flag):"
        );
        for object in &view.battlefield {
            if object.controller == view.seat {
                continue;
            }
            let Some(row) = state
                .entity_object_ids
                .iter()
                .position(|id| *id == pack_object_id(object.id))
            else {
                continue;
            };
            let words: Vec<String> = KEYWORD_COLUMNS
                .iter()
                .filter(|k| object.keywords & k.bits() != 0)
                .map(|k| format!("{k:?}"))
                .collect();
            println!(
                "    {} ({}) [{}] untargetable={}",
                object.name,
                names::seat(object.controller),
                words.join(","),
                state.entity_feat[row][UNTARGETABLE_COLUMN]
            );
        }
        println!("  own permanents:");
        for object in view
            .battlefield
            .iter()
            .filter(|o| o.controller == view.seat)
        {
            println!("    {} keywords {:#x}", object.name, object.keywords);
        }
        Ok(())
    })?;
    anyhow::ensure!(found, "no cast of {spell} in turn {turn}");
    Ok(())
}
