//! Use the same focus and secondary-pointer paths as the native HUD.
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Command as Intent, DuelInvitation, Event, Friend, Guild, GuildCommand, GuildView, Member,
    Position, Zone,
};
use bevy::{
    camera::{ManualTextureViewHandle, NormalizedRenderTarget},
    picking::{
        backend::HitData,
        events::{Pointer, PointerClick},
        pointer::{Location, PointerButton, PointerId},
    },
    prelude::*,
};
use uuid::Uuid;

use crate::{
    input::{Draft, Panel},
    tests::{
        app, control,
        layout::{bounds, layout, one_line},
        press, show, snapshot,
    },
};

#[test]
fn localized_actions_fit_the_player_sheet_at_the_desktop_floor() {
    let mut game = layout(UVec2::new(1280, 720));
    let view = snapshot();
    let id = view.actors[0].id;
    show(&mut game, Event::View(view));
    press(&mut game, "party", 0);
    game.update();
    let profile = control(&mut game, "nearby-player", 0).unwrap();
    assert!(bounds(game.world(), profile).height() >= 35.);
    press(&mut game, "nearby-player", 0);
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Player(id));
    game.update();
    for label in [
        "Rae",
        "Als Freund hinzufügen",
        "Zum Duell herausfordern",
        "In die Gruppe einladen",
        "In die Gilde einladen",
        "Flüstern",
        "Folgen",
    ] {
        one_line(&mut game, label);
    }
}

fn inspect(game: &mut App, id: Uuid) {
    game.world_mut().resource_mut::<WorldClient>().social = Some(id);
    game.update();
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Player(id));
    assert!(game.world().resource::<WorldClient>().social.is_none());
}

fn secondary(game: &mut App, stop: &'static str) {
    let entity = control(game, stop, 0).unwrap();
    game.world_mut().trigger(PointerClick {
        entity,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                position: Vec2::new(4., 4.),
            },
        ),
        button: PointerButton::Secondary,
        hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
        duration: default(),
        count: 1,
    });
    game.update();
}

#[test]
fn roster_context_and_scene_selection_share_follow_and_private_chat() {
    let mut game = app();
    let view = snapshot();
    let id = view.actors[0].id;
    let me = view.me.id;
    show(&mut game, Event::View(view));
    press(&mut game, "party", 0);
    secondary(&mut game, "nearby-player");
    assert_eq!(game.world().resource::<Draft>().panel, Panel::Player(id));
    press(&mut game, "player-follow", 0);
    assert_eq!(game.world().resource::<Draft>().panel, Panel::None);
    assert_eq!(game.world().resource::<WorldClient>().following, Some(id));
    inspect(&mut game, id);
    press(&mut game, "player-follow", 0);
    assert_eq!(game.world().resource::<WorldClient>().following, None);
    game.world_mut().resource_mut::<WorldClient>().social = Some(me);
    game.update();
    assert_eq!(game.world().resource::<Draft>().panel, Panel::None);
    inspect(&mut game, id);
    press(&mut game, "player-whisper", 0);
    assert_eq!(game.world().resource::<Draft>().panel, Panel::None);
    let client = game.world().resource::<WorldClient>();
    assert!(client.outbox.is_empty());
    assert_eq!(client.whisper, Some((id, "Rae".into())));
}

#[test]
fn friendship_waits_for_the_realm_and_an_offline_friend_can_still_be_removed() {
    let mut game = app();
    let mut view = snapshot();
    let me = view.me.id;
    let player = view.actors[0].id;
    show(&mut game, Event::View(view.clone()));
    inspect(&mut game, player);
    press(&mut game, "player-friend", 0);
    let client = game.world().resource::<WorldClient>();
    assert!(client.friends.is_empty());
    assert_eq!(client.outbox, [Intent::Friend { player, add: true }]);
    show(
        &mut game,
        Event::Friends {
            me,
            entries: vec![Friend {
                id: player,
                name: "Rae".into(),
                online: false,
            }],
        },
    );
    view.actors.clear();
    show(&mut game, Event::View(view));
    press(&mut game, "close", 0);
    press(&mut game, "party", 0);
    press(&mut game, "friends", 0);
    secondary(&mut game, "friend-player");
    press(&mut game, "player-follow", 0);
    press(&mut game, "player-whisper", 0);
    press(&mut game, "player-friend", 0);
    let client = game.world().resource::<WorldClient>();
    assert!(client.whisper.is_none() && client.following.is_none());
    assert_eq!(
        client.outbox,
        [
            Intent::Friend { player, add: true },
            Intent::Friend { player, add: false }
        ]
    );
}

#[test]
fn party_and_guild_invitations_use_the_selected_character_and_current_authority() {
    let mut game = app();
    let view = snapshot();
    let id = view.actors[0].id;
    let me = view.me.id;
    show(&mut game, Event::View(view));
    inspect(&mut game, id);
    press(&mut game, "player-guild", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    press(&mut game, "player-invite", 0);
    show(
        &mut game,
        Event::Guild(GuildView {
            me,
            guild: Some(Guild {
                id: Uuid::now_v7(),
                name: "Willows".into(),
                members: vec![Friend {
                    id: me,
                    name: "Oak".into(),
                    online: true,
                }],
            }),
            ..default()
        }),
    );
    inspect(&mut game, id);
    press(&mut game, "player-guild", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::Invite(id), Intent::Guild(GuildCommand::Invite(id))]
    );
}

#[test]
fn only_a_nearby_opponent_can_be_challenged_and_each_response_is_explicit() {
    let mut game = app();
    let view = snapshot();
    let id = view.actors[0].id;
    let at = view.me.at;
    show(&mut game, Event::View(view));
    inspect(&mut game, id);
    press(&mut game, "player-duel", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    show(
        &mut game,
        Event::Motion {
            zone: Zone::Town,
            actors: vec![Position { id, at }],
            npcs: vec![],
        },
    );
    press(&mut game, "player-duel", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::ChallengePlayer(id)]
    );
    for (stop, accept) in [("duel-decline", false), ("duel-accept", true)] {
        let invitation = Uuid::now_v7();
        game.world_mut()
            .resource_mut::<WorldClient>()
            .outbox
            .clear();
        show(
            &mut game,
            Event::DuelInvitation(Some(DuelInvitation {
                id: invitation,
                challenger: Member {
                    id,
                    name: "Rae".into(),
                    zone: Zone::Town,
                    ready: false,
                },
            })),
        );
        assert!(game.world().resource::<WorldClient>().outbox.is_empty());
        press(&mut game, stop, 0);
        assert_eq!(
            game.world().resource::<WorldClient>().outbox,
            [Intent::AnswerDuel {
                challenger: id,
                invitation,
                accept
            }]
        );
        show(&mut game, Event::DuelInvitation(None));
        assert!(control(&mut game, stop, 0).is_none());
    }
}

#[test]
fn a_delayed_click_cannot_accept_a_new_challenge_from_the_same_player() {
    let mut game = app();
    let view = snapshot();
    let challenger = view.actors[0].id;
    show(&mut game, Event::View(view));
    let invite = |id| {
        Event::DuelInvitation(Some(DuelInvitation {
            id,
            challenger: Member {
                id: challenger,
                name: "Rae".into(),
                zone: Zone::Town,
                ready: false,
            },
        }))
    };
    show(&mut game, invite(Uuid::now_v7()));
    let invitation = Uuid::now_v7();
    // The replacement has arrived, but the button still carries the old ID.
    game.world_mut()
        .resource_mut::<WorldClient>()
        .apply(invite(invitation));
    press(&mut game, "duel-accept", 0);
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    press(&mut game, "duel-accept", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().outbox,
        [Intent::AnswerDuel {
            challenger,
            invitation,
            accept: true
        }]
    );
}
