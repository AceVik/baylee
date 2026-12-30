//! Resolve the switches once, before placing the room's own permanents.
//! A replay uses the resulting preset even if the pool has since grown.
use super::{basic_lands, print_ref_for, reference_print};
use baylee_core::preset::{DeckEntry, GamePreset, PresetError, TableModes};

pub(super) fn deal(game: &mut GamePreset, modes: &TableModes) -> Result<(), String> {
    let rules = &mut game.house_rules;
    if rules.ranked_duel && !modes.is_none() {
        return Err(PresetError::RankedWithModes.to_string());
    }
    rules.modes.clone_from(modes);
    rules.planar_deck.clear();
    let mut entry = |card| DeckEntry {
        card,
        print: print_ref_for(&mut game.prints, &reference_print(card)),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    };
    if modes.planechase.is_some() {
        // The only set admitted by RoomSetup is First2009.
        rules
            .planar_deck
            .extend(crate::planes().map(|def| entry(def.index)));
        if rules.planar_deck.is_empty() {
            return Err("no playable planes in this set".into());
        }
    }
    if modes.five_lands {
        for land in basic_lands() {
            let basic = entry(land.ok_or("a basic land is missing from this build")?);
            for seat in &mut game.seats {
                seat.starting_battlefield.push(basic);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decks::{DevZone, apply_room_setup, deal_named, from_lines, preset_for};
    use baylee_core::preset::{HouseRules, RoomSeatSetup, RoomSetup};

    fn game() -> GamePreset {
        let deck = from_lines("woods", &["60 Forest".into()], &[], &[]).unwrap();
        preset_for(1, &deck, &deck)
    }

    #[test]
    fn the_modes_deal_every_whole_plane_and_five_extra_lands() {
        let mut preset = game();
        let mut setup = RoomSetup {
            modes: TableModes::supported(),
            ..RoomSetup::default()
        };
        setup.seats.push(RoomSeatSetup::default());
        setup.seats[0].permanents.push("Sol Ring".into());
        apply_room_setup(&mut preset, &setup).unwrap();
        preset.validate().unwrap();
        assert_eq!(preset.house_rules.modes, setup.modes);
        let planes = &preset.house_rules.planar_deck;
        assert!(
            planes
                .iter()
                .map(|entry| entry.card)
                .eq(crate::planes().map(|def| def.index))
        );
        assert!(planes.windows(2).all(|pair| pair[0].card < pair[1].card));
        for entry in planes {
            assert_eq!(
                preset.prints[usize::from(entry.print.get())],
                reference_print(entry.card)
            );
        }
        for (i, seat) in preset.seats.iter().enumerate() {
            assert_eq!(seat.deck.len(), 60);
            assert_eq!(seat.starting_battlefield.len(), if i == 0 { 6 } else { 5 });
            assert!(
                seat.starting_battlefield
                    .iter()
                    .take(5)
                    .map(|e| Some(e.card))
                    .eq(basic_lands())
            );
        }
    }

    #[test]
    fn ranked_refuses_each_switch_before_dealing() {
        let mut preset = game();
        preset.house_rules = HouseRules::ranked();
        let before = preset.clone();
        for lands in [false, true] {
            let mut setup = RoomSetup::default();
            setup.modes.five_lands = lands;
            if !lands {
                setup.modes.planechase = TableModes::supported().planechase;
            }
            assert_eq!(
                apply_room_setup(&mut preset, &setup).unwrap_err(),
                PresetError::RankedWithModes.to_string()
            );
            assert_eq!(preset, before);
        }
    }

    #[test]
    fn a_plane_cannot_be_dealt_to_a_seat() {
        let name = crate::planes().next().unwrap().faces[0].name;
        let row = [format!("1 {name}")];
        assert!(from_lines("bad", &row, &[], &[]).is_err());
        assert!(from_lines("bad", &[], &row, &[]).is_err());
        for zone in [DevZone::Hand, DevZone::Battlefield, DevZone::Command] {
            assert!(deal_named(&mut game(), name, zone).is_err());
        }
    }
}
