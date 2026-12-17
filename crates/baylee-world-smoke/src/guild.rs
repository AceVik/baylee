//! Check the separate guild directory before the two players form a party.
use crate::{local::Guest, player::Player};
use anyhow::{Context, Result, ensure};
use baylee_world_protocol::{
    ChatChannel, Command, Event, Guild, GuildCommand, GuildResult, GuildView,
};
use futures_util::future::try_join_all;
use uuid::Uuid;

async fn update(player: &mut Player, result: Option<GuildResult>) -> Result<GuildView> {
    let view = player
        .wait("guild response", |_, event| match event {
            Event::Guild(view) => Some(view),
            _ => None,
        })
        .await?;
    ensure!(
        view.valid() && view.me == player.view.me.id && view.result == result,
        "unexpected guild response ({:?})",
        view.result
    );
    Ok(view)
}

async fn roster(player: &mut Player, expected: &[(Uuid, bool)]) -> Result<Guild> {
    let guild = update(player, None).await?.guild.context("missing guild")?;
    ensure!(
        guild
            .members
            .iter()
            .map(|m| (m.id, m.online))
            .eq(expected.iter().copied()),
        "incorrect guild order or presence"
    );
    Ok(guild)
}

async fn leave(player: &mut Player, id: Uuid) -> Result<()> {
    player
        .command(Command::Guild(GuildCommand::Leave(id)))
        .await?;
    let view = update(player, Some(GuildResult::Left)).await?;
    ensure!(
        view.guild.is_none() && view.invitation.is_none(),
        "membership survived departure"
    );
    Ok(())
}

async fn speak(keeper: &mut Player, recruit: &mut Player, others: &mut [Player]) -> Result<()> {
    let author = recruit.view.me.id;
    for (channel, line) in [
        (ChatChannel::Guild, "Where do the wardens meet?"),
        (ChatChannel::Zone, "Good morning, Sonnenhain."),
    ] {
        recruit
            .command(Command::Chat {
                channel,
                text: line.into(),
            })
            .await?;
        recruit.expect_chat(author, channel, line).await?;
        keeper.expect_chat(author, channel, line).await?;
        // A leaked guild line would precede the public message in a
        // bystander's queue. The two-member case needs no other guests.
        if channel == ChatChannel::Zone {
            try_join_all(
                others
                    .iter_mut()
                    .map(|p| p.expect_chat(author, channel, line)),
            )
            .await?;
        }
    }
    println!("Guild chat delivered to the keeper and recruit.");
    Ok(())
}

pub(super) async fn check(players: &mut [Player], guest: &Guest<'_>, chat: bool) -> Result<()> {
    let [keeper, recruit, others @ ..] = players else {
        anyhow::bail!("missing guild members")
    };
    let first = keeper.view.me.id;
    let second = recruit.view.me.id;
    let name = format!("Wardens {:010}", Uuid::now_v7().as_u128() % 10_000_000_000);
    keeper
        .command(Command::Guild(GuildCommand::Found(name.clone())))
        .await?;
    let guild = roster(keeper, &[(first, true)]).await?;
    ensure!(guild.name == name, "founding changed the guild name");
    keeper
        .command(Command::Guild(GuildCommand::Invite(second)))
        .await?;
    update(keeper, Some(GuildResult::Sent)).await?;
    let invitation = update(recruit, None)
        .await?
        .invitation
        .context("missing invitation")?;
    ensure!(
        invitation.name == name && invitation.keeper == keeper.view.me.name,
        "wrong invitation"
    );
    recruit
        .command(Command::Guild(GuildCommand::Answer {
            invitation: invitation.id,
            accept: true,
        }))
        .await?;
    let members = [(first, true), (second, true)];
    let joined = roster(recruit, &members).await?;
    ensure!(
        joined.id == guild.id && roster(keeper, &members).await? == joined,
        "different member directories"
    );
    if chat {
        speak(keeper, recruit, others).await?;
    }
    keeper.close().await?;
    roster(recruit, &[(first, false), (second, true)]).await?;
    keeper.reconnect(guest).await?;
    ensure!(
        roster(keeper, &members).await? == joined && roster(recruit, &members).await? == joined,
        "guild changed on reconnect"
    );
    leave(keeper, guild.id).await?;
    let successor = roster(recruit, &[(second, true)]).await?;
    ensure!(successor.id == guild.id, "succession replaced the guild");
    leave(recruit, guild.id).await?;
    println!("Guild invitation, private directory, return, succession and departure verified.");
    Ok(())
}
