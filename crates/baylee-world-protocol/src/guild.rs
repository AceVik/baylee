//! Character-bound guilds. Sessions and account identifiers stay in the realm.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Bounds the directory, invitations and the gateway's chat audience.
pub const GUILD_LIMIT: usize = 24;

/// Milestones shared by Sonnenhain's citizens (quests) and wardens (wins).
pub const RENOWN: [u32; 3] = [2, 5, 10];

/// Reputation is a projection of settled progress. Neither rank nor price
/// can be supplied by a client or lost when a hero changes guild.
#[must_use]
pub fn reputation(hero: &crate::Character) -> [u32; 2] {
    [
        u32::try_from(hero.completed.len()).unwrap_or(u32::MAX),
        hero.victories,
    ]
}

/// Three percent per earned tier, up to 18% across both factions.
#[must_use]
pub fn discount(hero: &crate::Character) -> u16 {
    reputation(hero)
        .into_iter()
        .map(|points| {
            RENOWN
                .into_iter()
                .map(|threshold| 3 * u16::from(points >= threshold))
                .sum::<u16>()
        })
        .sum()
}

/// NPC merchant price, rounded to the closest whole gold.
#[must_use]
pub fn trader_price(hero: &crate::Character, base: u16) -> u16 {
    let reduction = (u32::from(base) * u32::from(discount(hero)) + 50) / 100;
    base.saturating_sub(u16::try_from(reduction).unwrap_or_default())
        .max(1)
}

/// Guilds share character naming rules with a minimum of three characters.
#[must_use]
pub fn valid_guild_name(name: &str) -> bool {
    crate::valid_name(name) && name.chars().count() >= 3
}

/// A request from the current character. Only the server can choose the sender.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum GuildCommand {
    /// Register a named guild and join it as its first keeper.
    Found(String),
    /// Ask a character in this region to join the keeper's guild.
    Invite(Uuid),
    /// Consume the exact invitation, even on refusal.
    Answer {
        /// One-use random invitation identity.
        invitation: Uuid,
        /// Whether to join.
        accept: bool,
    },
    /// Leave this exact guild, handing the seal to the longest-serving member.
    Leave(Uuid),
}

/// Public character information available to guildmates across regions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildMember {
    /// Character identity, distinct from a login.
    pub id: Uuid,
    /// Name of this hero.
    pub name: String,
    /// Connected to the realm on this character.
    pub online: bool,
}

/// Persistent company. Its first member holds the seal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guild {
    /// Stable guild identity.
    pub id: Uuid,
    /// Unique display name.
    pub name: String,
    /// Membership ordered by admission.
    pub members: Vec<GuildMember>,
}

/// An invitation reveals the keeper and guild name, never the directory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildInvitation {
    /// Each request has a new identifier.
    pub id: Uuid,
    /// Guild display name.
    pub name: String,
    /// Inviting character's display name.
    pub keeper: String,
}

/// Private acknowledgement rendered in the guild sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuildResult {
    /// The requested guild name is malformed.
    InvalidName,
    /// This name already belongs to a guild.
    Taken,
    /// The invitation was sent.
    Sent,
    /// The guild is at capacity.
    Full,
    /// A target or invitation is no longer available.
    Unavailable,
    /// This character left voluntarily.
    Left,
}

/// Snapshot addressed only to one authenticated character.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildView {
    /// Recipient character. Discard if the local selection has changed.
    pub me: Uuid,
    /// Only members see this list.
    pub guild: Option<Guild>,
    /// Pending request. Mutually exclusive with membership.
    pub invitation: Option<GuildInvitation>,
    /// Last response if relevant.
    pub result: Option<GuildResult>,
}

fn valid_id(id: Uuid) -> bool {
    id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122
}

impl Guild {
    /// Whether this character belongs to the guild.
    #[must_use]
    pub fn contains(&self, id: Uuid) -> bool {
        self.members.iter().any(|member| member.id == id)
    }

    /// Check the entire directory before publishing or displaying it.
    #[must_use]
    pub fn valid(&self) -> bool {
        valid_id(self.id)
            && valid_guild_name(&self.name)
            && (1..=GUILD_LIMIT).contains(&self.members.len())
            && self.members.iter().enumerate().all(|(index, member)| {
                valid_id(member.id)
                    && crate::valid_name(&member.name)
                    && self.members[..index]
                        .iter()
                        .all(|prior| prior.id != member.id)
            })
    }
}

impl GuildView {
    /// A pending request and a current membership cannot appear together.
    #[must_use]
    pub fn valid(&self) -> bool {
        valid_id(self.me)
            && self.guild.as_ref().is_none_or(|guild| {
                self.invitation.is_none() && guild.valid() && guild.contains(self.me)
            })
            && self.invitation.as_ref().is_none_or(|invite| {
                valid_id(invite.id)
                    && valid_guild_name(&invite.name)
                    && crate::valid_name(&invite.keeper)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_member_can_receive_a_bounded_directory() {
        for name in ["ab", " Lord", "Two  words", "Q\u{202e}Q", "<Test>"] {
            assert!(!valid_guild_name(name));
        }
        let me = Uuid::now_v7();
        let member = GuildMember {
            id: me,
            name: "Rin".into(),
            online: true,
        };
        let mut view = GuildView {
            me,
            guild: Some(Guild {
                id: Uuid::now_v7(),
                name: "Hüter des Tals".into(),
                members: vec![member.clone()],
            }),
            ..Default::default()
        };
        assert!(view.valid());
        view.me = Uuid::now_v7();
        assert!(!view.valid());
        view.me = me;
        view.guild.as_mut().unwrap().members.push(member);
        assert!(!view.valid());
    }
}
