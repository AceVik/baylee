//! How a question and its answer cross to an account in another program.
//!
//! [`Crosses`] is private and names each type that may cross: an answer that
//! carries a credential gets no public `Serialize` by it, and a type nobody
//! thought about does not compile. What holds a connection crosses as the
//! fields it was made from, and the other side makes the connection again.
use crate::{
    AccountSummary, Admission, ChallengeSeat, CreatedInvite, Error, FriendInvites, NewInvite, Own,
    OwnPicture, Part, Polled, RankedDeck, RankedHostDocument, RankedPlay, RankedSeat,
    RankedTableDecks, SeatRefusal, Sent, SignedIn, Started, TicketedSocket, TowerHttp, TowerPlay,
    TowerSeat, Turned, advent, assistant, challenges, chat,
    decks::{DeckDraft, DeckSave, DeckSnapshot, DeckSummary, ImportedDeck, ImportedVersion},
    ranked::{self, replica},
    social, terms,
};
use central_api::{
    Endpoint, awards,
    email::EmailState,
    games,
    owner::{PlaySession, SessionInfo},
    picture::{Picture, PictureNotice, PictureRefusal, UploadBlock},
    presence, tower_awards,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use uuid::Uuid;
use web_time::Instant;
use zeroize::{Zeroize, Zeroizing};

/// A value that leaves this program and is whole again in another.
pub(crate) trait Crosses: Sized {
    /// What is written.
    type Wire: Serialize + DeserializeOwned;
    fn out(self) -> Self::Wire;
    /// # Errors
    /// The value was not one [`Self::out`] makes.
    fn back(wire: Self::Wire) -> Result<Self, Error>;
}

/// `value` as bytes, wiped when dropped. JSON, because it is what Central's own
/// types are written for: each of them crosses the same way to Central.
pub(crate) fn write(value: &impl Serialize) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut bytes = Zeroizing::new(Vec::new());
    serde_json::to_writer(&mut *bytes, value).map_err(|_| Error::Rejected)?;
    Ok(bytes)
}

pub(crate) fn read<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|_| Error::Rejected)
}

/// Types that are data already.
macro_rules! plain {
    ($($type:ty),+ $(,)?) => {$(
        impl Crosses for $type {
            type Wire = Self;
            fn out(self) -> Self {
                self
            }
            fn back(wire: Self) -> Result<Self, Error> {
                Ok(wire)
            }
        }
    )+};
}

/// A struct, field by field. A field left out does not compile.
macro_rules! record {
    ($type:ident { $($field:ident: $kind:ty),+ $(,)? }) => {
        impl $crate::clerk::wire::Crosses for $type {
            type Wire = ($(<$kind as $crate::clerk::wire::Crosses>::Wire,)+);
            fn out(self) -> Self::Wire {
                let Self { $($field),+ } = self;
                ($($crate::clerk::wire::Crosses::out($field),)+)
            }
            fn back(wire: Self::Wire) -> Result<Self, $crate::Error> {
                let ($($field,)+) = wire;
                Ok(Self { $($field: $crate::clerk::wire::Crosses::back($field)?),+ })
            }
        }
    };
}

/// An enum, variant by variant. A variant left out does not compile.
macro_rules! choice {
    ($type:ident as $wire:ident {
        $($name:ident $(($value:ident: $kind:ty))? $({ $($field:ident: $of:ty),+ })?),+ $(,)?
    }) => {
        #[derive(serde::Serialize, serde::Deserialize)]
        pub(crate) enum $wire {
            $($name $((<$kind as $crate::clerk::wire::Crosses>::Wire))?
                $({ $($field: <$of as $crate::clerk::wire::Crosses>::Wire),+ })?),+
        }
        impl $crate::clerk::wire::Crosses for $type {
            type Wire = $wire;
            fn out(self) -> $wire {
                match self {
                    $(Self::$name $(($value))? $({ $($field),+ })? =>
                        $wire::$name $(($crate::clerk::wire::Crosses::out($value)))?
                            $({ $($field: $crate::clerk::wire::Crosses::out($field)),+ })?),+
                }
            }
            fn back(wire: $wire) -> Result<Self, $crate::Error> {
                Ok(match wire {
                    $($wire::$name $(($value))? $({ $($field),+ })? =>
                        Self::$name $(($crate::clerk::wire::Crosses::back($value)?))?
                            $({ $($field: $crate::clerk::wire::Crosses::back($field)?),+ })?),+
                })
            }
        }
    };
}
pub(crate) use {choice, record};

plain!(
    (),
    bool,
    u8,
    u16,
    u32,
    u64,
    i64,
    usize,
    String,
    Uuid,
    [u8; 16],
    [u8; 32],
    Duration,
    serde_json::Value,
    advent::Request,
    advent::Response,
    [advent::SeatLooks; 8],
    crate::TablePage,
    assistant::Answer,
    assistant::Ask,
    assistant::Cause,
    assistant::Declined,
    assistant::Language,
    assistant::Offer,
    assistant::Tier,
    awards::Awards,
    awards::PlayerAwards,
    baylee_tower_api::Host,
    central_api::tower_access::Grant,
    challenges::Attempt,
    challenges::Request,
    challenges::Response,
    chat::ChatDevice,
    chat::DeviceKey,
    DeckDraft,
    DeckSave,
    DeckSnapshot,
    DeckSummary,
    games::GameCursor,
    games::GamePage,
    games::PlayerGames,
    crate::book::PlayerSeasons,
    crate::book::PlayerDecks,
    crate::book::DeckCover,
    crate::player_replays::PlayerReplays,
    EmailState,
    crate::funding::Funding,
    Picture,
    PictureNotice,
    PictureRefusal,
    PlaySession,
    presence::Activity,
    presence::Choice,
    presence::Table,
    RankedDeck,
    ranked::Assignment,
    ranked::DeckPreview,
    ranked::Format,
    ranked::PoolEntry,
    ranked::Request,
    ranked::Response,
    replica::Fence,
    replica::HostConsentOffer,
    replica::SeatRequest,
    replica::SeatResponse,
    replica::SeatStatus,
    replica::relay::Secret,
    SessionInfo,
    social::FriendInvitePreview,
    social::FriendInviteSummary,
    social::Person,
    social::SocialBadge,
    social::SocialRequest,
    social::SocialResponse,
    terms::TermsDocument,
    terms::TermsSubject,
    terms::TermsVersion,
    tower_awards::Progress,
    UploadBlock,
);

impl<T: Crosses, E: Crosses> Crosses for Result<T, E> {
    type Wire = Result<T::Wire, E::Wire>;
    fn out(self) -> Self::Wire {
        self.map(T::out).map_err(E::out)
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        Ok(match wire {
            Ok(value) => Ok(T::back(value)?),
            Err(error) => Err(E::back(error)?),
        })
    }
}

/// Written as a result: an option of an option, or of a JSON `null`, would
/// come back as none at all.
impl<T: Crosses> Crosses for Option<T> {
    type Wire = Result<T::Wire, ()>;
    fn out(self) -> Self::Wire {
        self.map(T::out).ok_or(())
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        wire.ok().map(T::back).transpose()
    }
}

impl<T: Crosses> Crosses for Vec<T> {
    type Wire = Vec<T::Wire>;
    fn out(self) -> Self::Wire {
        self.into_iter().map(T::out).collect()
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        wire.into_iter().map(T::back).collect()
    }
}

impl<T: Crosses> Crosses for BTreeMap<String, T> {
    type Wire = BTreeMap<String, T::Wire>;
    fn out(self) -> Self::Wire {
        self.into_iter()
            .map(|(name, of)| (name, of.out()))
            .collect()
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        wire.into_iter()
            .map(|(name, of)| Ok((name, T::back(of)?)))
            .collect()
    }
}

impl<T: Crosses> Crosses for Box<T> {
    type Wire = T::Wire;
    fn out(self) -> T::Wire {
        (*self).out()
    }
    fn back(wire: T::Wire) -> Result<Self, Error> {
        T::back(wire).map(Self::new)
    }
}

macro_rules! together {
    ($($name:ident: $type:ident),+) => {
        impl<$($type: Crosses),+> Crosses for ($($type,)+) {
            type Wire = ($($type::Wire,)+);
            fn out(self) -> Self::Wire {
                let ($($name,)+) = self;
                ($($name.out(),)+)
            }
            fn back(wire: Self::Wire) -> Result<Self, Error> {
                let ($($name,)+) = wire;
                Ok(($($type::back($name)?,)+))
            }
        }
    };
}
together!(a: A, b: B);
together!(a: A, b: B, c: C);

/// A secret on its way, wiped when dropped.
pub(crate) struct Hidden<T: Zeroize>(Zeroizing<T>);

impl<T: Zeroize + Serialize> Serialize for Hidden<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        T::serialize(&self.0, to)
    }
}

impl<'de, T: Zeroize + Deserialize<'de>> Deserialize<'de> for Hidden<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        T::deserialize(from).map(|value| Self(Zeroizing::new(value)))
    }
}

impl<T: Zeroize + Serialize + DeserializeOwned> Crosses for Zeroizing<T> {
    type Wire = Hidden<T>;
    fn out(self) -> Hidden<T> {
        Hidden(self)
    }
    fn back(wire: Hidden<T>) -> Result<Self, Error> {
        Ok(wire.0)
    }
}

/// Two programs' monotonic clocks start at different moments: what crosses is
/// how long it still is until then.
impl Crosses for Instant {
    type Wire = Duration;
    fn out(self) -> Duration {
        self.saturating_duration_since(Self::now())
    }
    fn back(wire: Duration) -> Result<Self, Error> {
        Self::now().checked_add(wire).ok_or(Error::Rejected)
    }
}

/// Whether both are the same Central. What came back from the page knows Central by
/// its origin; where a page reaches one on this machine is the worker's to know.
#[cfg(feature = "client")]
pub(crate) fn same(one: &Endpoint, other: &Endpoint) -> bool {
    one.origin() == other.origin()
}

/// Its origin, and whether it is a deployment's, live or staging, which the origin
/// then tells apart. The bool keeps development what the sender said it is.
impl Crosses for Endpoint {
    type Wire = (String, bool);
    fn out(self) -> (String, bool) {
        (self.origin().to_owned(), self.is_deployed())
    }
    fn back((origin, deployed): (String, bool)) -> Result<Self, Error> {
        if deployed {
            return central_api::Deployment::ALL
                .into_iter()
                .find(|known| known.central() == origin)
                .map(Self::from)
                .ok_or(Error::Rejected);
        }
        let endpoint = Self::development(&origin)?;
        (endpoint.origin() == origin)
            .then_some(endpoint)
            .ok_or(Error::Rejected)
    }
}

choice!(Error as ErrorWire {
    Rejected,
    Unavailable,
    Conflict,
    Busy,
    TermsRequired,
    UpdateRequired,
});
choice!(SeatRefusal as SeatRefusalWire { Deck, Error(error: Error) });
choice!(Sent as SentWire { Stored, Blocked, Refused(why: PictureRefusal) });

record!(Turned { error: Error, said: Vec<u8> });
record!(ChallengeSeat { game_id: String, seat: u32, seat_token: Zeroizing<String> });
record!(RankedSeat { game_id: Uuid, seat: u32, seat_token: Zeroizing<String> });
record!(RankedPlay {
    relay_origin: String,
    fence: replica::Fence,
    assignment: ranked::Assignment,
    seat: RankedSeat,
    renew_at: Instant,
});
record!(TicketedSocket { url: String, ticket: Zeroizing<String> });
record!(RankedHostDocument {
    offer: replica::HostConsentOffer,
    document: Option<terms::TermsDocument>,
});
record!(TowerPlay {
    run: Uuid,
    host: baylee_tower_api::Host,
    admission: Admission,
    seat: TowerSeat
});
record!(ImportedVersion {
    revision: u64,
    draft: DeckDraft,
    saved_at: i64
});
record!(ImportedDeck { versions: Vec<ImportedVersion> });
record!(NewInvite {
    label: Option<String>,
    note: Option<String>,
    email: Option<String>,
    lang: String,
    days: u8,
});
record!(CreatedInvite {
    invite: social::FriendInviteSummary,
    code: Zeroizing<String>,
    mail_sent: bool,
});
record!(FriendInvites {
    invites: Vec<social::FriendInviteSummary>,
    active_limit: u32,
    mail_available: bool,
    recruiter: Option<social::SocialBadge>,
});

/// Its strings are wiped when it is dropped, so they are taken out of it.
impl Crosses for Admission {
    type Wire = (Hidden<String>, Option<String>, Option<bool>, Option<u64>);
    fn out(mut self) -> Self::Wire {
        (
            Hidden(Zeroizing::new(std::mem::take(&mut self.token))),
            self.username.take(),
            self.terms_stale,
            self.renew_in,
        )
    }
    fn back((mut token, username, terms_stale, renew_in): Self::Wire) -> Result<Self, Error> {
        Ok(Self {
            token: std::mem::take(&mut *token.0),
            username,
            terms_stale,
            renew_in,
        })
    }
}

choice!(Started as StartedWire {
    Job { job: [u8; 16], within_secs: u16 },
    Declined(why: assistant::Declined),
    Unlisted(cards: Vec<u8>),
});
choice!(Polled as PolledWire {
    Pending { secs: u16 },
    Done { answer: assistant::Answer, left: u16 },
    Failed(why: assistant::Cause),
    Gone,
});

#[derive(Serialize, Deserialize)]
pub(crate) enum PartWire<T> {
    Told(T),
    Website,
    Failed(ErrorWire),
}

impl<T: Crosses> Crosses for Part<T> {
    type Wire = PartWire<T::Wire>;
    fn out(self) -> Self::Wire {
        match self {
            Self::Told(value) => PartWire::Told(value.out()),
            Self::Website => PartWire::Website,
            Self::Failed(error) => PartWire::Failed(error.out()),
        }
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        Ok(match wire {
            PartWire::Told(value) => Self::Told(T::back(value)?),
            PartWire::Website => Self::Website,
            PartWire::Failed(error) => Self::Failed(Error::back(error)?),
        })
    }
}

record!(AccountSummary {
    username: String,
    display_name: Option<String>,
    tag: Option<u32>,
    recovery: bool,
    signed_in_at: i64,
});
record!(OwnPicture {
    picture: Option<Picture>,
    notice: Option<PictureNotice>,
    block: Option<UploadBlock>,
});
record!(SignedIn { sessions: Vec<SessionInfo>, plays: Vec<PlaySession> });
record!(Own {
    email: Part<EmailState>,
    summary: Part<AccountSummary>,
    picture: Part<OwnPicture>,
    public_page: Part<bool>,
    signed_in: Part<SignedIn>,
});

impl Crosses for RankedTableDecks {
    type Wire = (ranked::Format, [replica::TableDeck; 2], bool);
    fn out(self) -> Self::Wire {
        let Self {
            format,
            decks,
            title_settled,
        } = self;
        (format, decks, title_settled)
    }
    fn back((format, decks, title_settled): Self::Wire) -> Result<Self, Error> {
        Ok(Self {
            format,
            decks,
            title_settled,
        })
    }
}

/// Shared by the game's pages; what crosses is a copy.
impl Crosses for Arc<crate::RankedHostDocuments> {
    type Wire = <crate::RankedHostDocuments as Crosses>::Wire;
    fn out(self) -> Self::Wire {
        Self::unwrap_or_clone(self).out()
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        crate::RankedHostDocuments::back(wire).map(Self::new)
    }
}

/// The same for the Tower's access.
impl Crosses for Arc<TowerHttp> {
    type Wire = <TowerHttp as Crosses>::Wire;
    fn out(self) -> Self::Wire {
        self.fields()
    }
    fn back(wire: Self::Wire) -> Result<Self, Error> {
        TowerHttp::back(wire).map(Self::new)
    }
}
