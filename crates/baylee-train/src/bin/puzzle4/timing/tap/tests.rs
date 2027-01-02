use super::{
    Contrast, EncodedCandidates4, Pending, PlayerAction, PlayerView, SEAT, TEAMS, commands,
    encode_candidates7, encode_candidates11, encode_state7, encode_state11, indices,
    submitted_tail,
};
use anyhow::{Context as _, Result, bail};
use baylee_core::ids::ObjectId;
use baylee_core::preset::ScenarioStartStep;

// Inspect just a synthetic initial question. No player, model or actions.
fn opening() -> Result<(Pending, PlayerView, EncodedCandidates4)> {
    let (_, preset) = crate::authored::opening(
        br#"{"name":"tap menu","life":[20,20],"hand":[],"board":[["Plains"],[]],
            "library":["Island","Forest"],"max_turns":1,"start_step":"first_main"}"#,
        ScenarioStartStep::FirstMain,
    )?;
    let game = baylee_gamehost::Session::new(&preset).context("initial question")?;
    let (pending, view) = game.view_for_with_context(SEAT).context("priority")?;
    let state = encode_state11(&view, Some(&pending), None, &TEAMS);
    let menu = encode_candidates11(&state, &view, &pending);
    Ok((pending, view, menu))
}

#[test]
fn require_all_three_raw_commands_with_no_group_or_extra_choice() -> Result<()> {
    let (mut pending, view, mut menu) = opening()?;
    let actions = commands(&pending)?;
    let alias = indices(&menu, &view, &pending, &actions)?;
    let [pass, direct, indexed] = alias;
    let state = encode_state7(&view, Some(&pending), None, &TEAMS);
    let raw = encode_candidates7(&state, &view, &pending)?;
    assert_eq!(indices(&raw, &view, &pending, &actions)?, alias);
    menu.candidates.swap(pass, indexed);
    assert_eq!(
        indices(&menu, &view, &pending, &actions)?,
        [indexed, direct, pass]
    );
    menu.candidates.swap(pass, indexed);
    let other = ObjectId::new(73, 0);
    for i in alias {
        menu.candidates[i].group_object_ids.push(other);
        assert!(indices(&menu, &view, &pending, &actions).is_err());
        menu.candidates[i].group_object_ids.clear();
    }
    menu.candidates[indexed].ability_idx += 1;
    assert!(indices(&menu, &view, &pending, &actions).is_err());
    menu.candidates[indexed].ability_idx -= 1;
    menu.candidates[direct].action = Some(PlayerAction::ActivateManaAbility { source: other });
    assert!(indices(&menu, &view, &pending, &actions).is_err());
    let Pending::Priority { legal, .. } = &mut pending else {
        bail!("priority");
    };
    legal.payable.push(other);
    let raw = encode_candidates7(&state, &view, &pending)?;
    assert!(indices(&raw, &view, &pending, &actions).is_err());
    if let Pending::Priority { legal, .. } = &mut pending {
        legal.mana_abilities[0] = other;
    }
    assert!(commands(&pending).is_err());
    Ok(())
}

#[test]
fn replay_only_the_submitted_activation_suffix_in_either_direction() -> Result<()> {
    let (pending, view, menu) = opening()?;
    let actions = commands(&pending)?;
    let alias = indices(&menu, &view, &pending, &actions)?;
    let [pass, direct, indexed] = alias;
    for i in [1, 2] {
        let line = [actions[i].clone(), PlayerAction::PassPriority];
        let mut comparison = Contrast {
            prefix: &[],
            preferred_line: &actions[..1],
            rejected_line: &line,
            verify_mana: false,
        };
        let tail = |c: &Contrast<'_>, pair| {
            submitted_tail(c, pair, &actions, alias).map(<[PlayerAction]>::to_vec)
        };
        assert_eq!(tail(&comparison, (pass, alias[i]))?, line[1..]);
        assert!(tail(&comparison, (pass, alias[3 - i])).is_err());
        assert!(tail(&comparison, (direct, indexed)).is_err());
        comparison.preferred_line = &line;
        comparison.rejected_line = &actions[..1];
        assert_eq!(tail(&comparison, (alias[i], pass))?, line[1..]);
        comparison.preferred_line = &line[..1];
        assert!(tail(&comparison, (alias[i], pass)).is_err());
    }
    Ok(())
}
