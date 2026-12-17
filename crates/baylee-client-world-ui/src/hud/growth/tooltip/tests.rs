use super::*;
use crate::tests::{app, control, press, show, snapshot};
use baylee_world_protocol::{
    Event as UpdateEvent,
    rpg::{Progress, Rune, TalentEdit, Tree, xp_for},
};
use bevy::ecs::system::RunSystemOnce;

#[test]
fn syntax_preserves_localized_text_and_groups_values() {
    let source = "LeP +0,3 · −5 % · 猫1/1。+3.5\u{a0}%!";
    let runs = rich::runs(source).collect::<Vec<_>>();
    assert_eq!(
        runs.iter().map(|(_, part)| *part).collect::<String>(),
        source
    );
    let highlighted: Vec<_> = runs
        .into_iter()
        .filter_map(|(number, part)| number.then_some(part))
        .collect();
    assert_eq!(highlighted, ["+0,3", "−5 %", "1/1", "+3.5\u{a0}%"]);
}

#[test]
fn both_branch_requirements_and_their_shared_root_cost_only_once() {
    let mut me = snapshot().me;
    let card = Details::new(&me, Talent::Archmage, Lang::De);
    assert!(card.blocked);
    assert!(card.status.contains("Orakel") && card.status.contains("Wissen der Ahnen"));
    assert!(card.budget.as_deref().unwrap().contains("Pfadkosten 8"));
    assert!(card.effect.contains("Signaturzauber") && card.effect.contains("−1"));
    assert!(!card.readable().contains("Stufe"));
    me.rpg.xp = xp_for(3);
    assert!(Progress::Talent(TalentEdit::Learn(Talent::Foresight)).apply(&mut me));
    let updated = Details::new(&me, Talent::Archmage, Lang::De);
    assert!(updated.budget.as_deref().unwrap().contains("Pfadkosten 7"));
    let upgrade = Details::new(&me, Talent::Foresight, Lang::De);
    assert!(!upgrade.blocked);
    assert!(upgrade.effect.ends_with("+1"));
    assert!(upgrade.next.as_deref().unwrap().ends_with("+2"));
    assert!(upgrade.action.contains("1 → 2"));
}

#[test]
fn socket_preview_uses_the_installed_rune_for_this_deck() {
    let mut me = snapshot().me;
    me.rpg.xp = xp_for(3);
    for edit in [
        TalentEdit::Learn(Talent::Foresight),
        TalentEdit::Learn(Talent::MysticSocket),
        TalentEdit::Socket(Tree::Mysticism, Some(Rune::Heart)),
    ] {
        assert!(Progress::Talent(edit).apply(&mut me));
    }
    let socket = Details::new(&me, Talent::MysticSocket, Lang::De);
    assert!(socket.effect.contains("Herz"));
    assert!(socket.next.unwrap().contains("Prisma"));
    assert!(socket.action.contains("1/3"));
    me.starter = 1;
    let blank = Details::new(&me, Talent::MysticSocket, Lang::De);
    assert!(!blank.effect.contains("Herz"));
    assert!(blank.action.contains("0/3"));
}

#[test]
fn opened_card_materializes_rich_text_once_and_dies_with_its_node() {
    let mut game = app();
    show(&mut game, UpdateEvent::View(snapshot()));
    press(&mut game, "inventory", 0);
    press(&mut game, "growth", 0);
    press(&mut game, "growth-tree", 0);
    let owner = control(&mut game, "growth-node", Talent::Archmage as u8).unwrap();
    let world = game.world_mut();
    let root = world.get::<controls::Tooltip>(owner).unwrap().0;
    assert!(world.get::<Pending>(root).is_some());
    assert!(world.get::<Children>(root).is_none());
    world.get_mut::<Node>(root).unwrap().display = Display::Flex;
    world.run_system_once(populate).unwrap();
    assert!(world.get::<Pending>(root).is_none());
    let mut spans = world.query::<(&TextSpan, &TextColor)>();
    assert!(
        spans
            .iter(world)
            .any(|(s, color)| s.0 == "−1" && color.0 == tokens::GAIN)
    );
    let count = world.get::<Children>(root).unwrap().len();
    world.run_system_once(populate).unwrap();
    assert_eq!(world.get::<Children>(root).unwrap().len(), count);
    world.despawn(owner);
    world.flush();
    assert!(world.get_entity(root).is_err());
}
