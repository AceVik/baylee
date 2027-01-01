//! What the game asks of the account, as data.
//!
//! A job of the game's never touches [`Account`]: it holds a [`Clerk`], whose
//! methods are `async` and each hand over one [`Ask`] and give back one
//! [`Said`]. Nothing in either is a closure, a lock or a channel, so the
//! account need not live in the program that asks. On the desktop it does: the
//! account's thread owns the clerk, runs one job at a time to its end, and
//! every question in it is answered before the job goes on.
//!
//! Many answers carry credentials or keys, so neither type can be printed.
#[cfg(feature = "client")]
use crate::{Account, Administration, ListedGateway, SignedToken};
use crate::{
    Admission, ChallengeSeat, CreatedInvite, Error, FriendInvites, GatewayDeckImport, NewInvite,
    Own, Polled, RankedConsent, RankedDeck, RankedHost, RankedHostDocuments, RankedPlay,
    RankedTableDecks, SeatRefusal, Sent, Started, TicketedSocket, TowerHttp, TowerPlay, TowerSeat,
    TowerSocket, Turned, advent, assistant, challenges, chat,
    decks::{DeckDraft, DeckSave, DeckSnapshot, DeckSummary, ImportedDeck},
    ranked::{self, replica},
    social, terms,
};
#[cfg(feature = "client")]
use central_api::{
    admin,
    wire::{GatewayAct, GatewayOrder},
};
use central_api::{awards, games, presence, tower_awards};
use far::Far;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};
use uuid::Uuid;
use wire::Crosses;
use zeroize::Zeroizing;

/// The files of a chat history, by name.
pub type ChatFiles = BTreeMap<String, Vec<u8>>;

pub mod errand;
pub mod far;
pub(crate) mod wire;

/// One line per question: the variant of [`Ask`] and [`Said`], the clerk's
/// method, and what the account does for it. A question under `crossing` may be
/// put from another program too; one under `here` is refused there.
macro_rules! questions {
    (
        crossing {$(
            $(#[doc = $doc:literal])+
            $variant:ident: $method:ident($($field:ident: $kind:ty),*) -> $answer:ty
                = |$account:ident| $work:expr;
        )+}
        here {$(
            $(#[doc = $here_doc:literal])+
            $here:ident: $here_method:ident($($here_field:ident: $here_kind:ty),*)
                -> $here_answer:ty = |$here_account:ident| $here_work:expr;
        )+}
    ) => {
        /// One question to the account.
        #[allow(clippy::large_enum_variant)] // one at a time, never stored in number
        pub enum Ask {
            $($(#[doc = $doc])+ $variant($($kind),*),)+
            $(
                $(#[doc = $here_doc])+
                #[cfg(feature = "client")]
                $here($($here_kind),*),
            )+
        }

        /// The answer to the [`Ask`] of the same name.
        #[allow(clippy::large_enum_variant)] // as above
        pub enum Said {
            $(
                #[doc = concat!("Answers [`Ask::", stringify!($variant), "`].")]
                $variant($answer),
            )+
            $(
                #[doc = concat!("Answers [`Ask::", stringify!($here), "`].")]
                #[cfg(feature = "client")]
                $here($here_answer),
            )+
        }

        /// An [`Ask`] on its way to another program.
        #[derive(Serialize, Deserialize)]
        #[allow(clippy::large_enum_variant)] // as above
        pub(crate) enum Asked {
            $($variant($(<$kind as Crosses>::Wire),*),)+
        }

        /// A [`Said`] on its way back.
        #[derive(Serialize, Deserialize)]
        #[allow(clippy::large_enum_variant)] // as above
        pub(crate) enum Answered {
            $($variant(<$answer as Crosses>::Wire),)+
        }

        impl Ask {
            /// What crosses, or the refusal of a question that does not.
            #[allow(clippy::result_large_err)] // as above
            fn out(self) -> Result<Asked, Said> {
                match self {
                    $(Self::$variant($($field),*) => Ok(Asked::$variant($($field.out()),*)),)+
                    $(
                        #[cfg(feature = "client")]
                        Self::$here(..) => Err(Said::$here(Refused::refused())),
                    )+
                }
            }
        }

        #[cfg(feature = "client")]
        impl Asked {
            fn back(self) -> Result<Ask, Error> {
                Ok(match self {
                    $(Self::$variant($($field),*) => Ask::$variant($(Crosses::back($field)?),*),)+
                })
            }
        }

        #[cfg(feature = "client")]
        impl Said {
            fn out(self) -> Result<Answered, Error> {
                match self {
                    $(Self::$variant(answer) => Ok(Answered::$variant(answer.out())),)+
                    $(
                        #[cfg(feature = "client")]
                        Self::$here(_) => Err(Error::Rejected),
                    )+
                }
            }
        }

        impl Answered {
            fn back(self) -> Result<Said, Error> {
                Ok(match self {
                    $(Self::$variant(answer) => Said::$variant(Crosses::back(answer)?),)+
                })
            }
        }

        #[cfg(feature = "client")]
        impl Account {
            /// Answers one question.
            #[allow(clippy::too_many_lines)] // one arm per question
            pub fn answer(&mut self, ask: Ask) -> Said {
                match ask {
                    $(Ask::$variant($($field),*) => {
                        let $account = self;
                        Said::$variant($work)
                    })+
                    $(Ask::$here($($here_field),*) => {
                        let $here_account = self;
                        Said::$here($here_work)
                    })+
                }
            }
        }

        impl Clerk {
            $(
                $(#[doc = $doc])+
                #[allow(clippy::missing_errors_doc)] // said at the account's method
                pub async fn $method(&mut self, $($field: $kind),*) -> $answer {
                    match self.put(Ask::$variant($($field),*)).await {
                        Said::$variant(answer) => answer,
                        _ => self.misheard().await,
                    }
                }
            )+
            $(
                $(#[doc = $here_doc])+
                #[cfg(feature = "client")]
                #[allow(clippy::missing_errors_doc)] // as above
                pub async fn $here_method(
                    &mut self,
                    $($here_field: $here_kind),*
                ) -> $here_answer {
                    match self.put(Ask::$here($($here_field),*)).await {
                        Said::$here(answer) => answer,
                        _ => self.misheard().await,
                    }
                }
            )+
        }
    };
}

/// Puts a job's questions to the account and brings back the answers.
pub struct Clerk {
    home: Home,
}

/// Where the account lives.
enum Home {
    #[cfg(feature = "client")]
    Here(Box<Account>),
    Far(Far),
}

/// What a question that stays in the account's own program gets elsewhere.
#[cfg(feature = "client")]
trait Refused {
    fn refused() -> Self;
}

#[cfg(feature = "client")]
impl<T> Refused for Option<T> {
    fn refused() -> Self {
        None
    }
}

#[cfg(feature = "client")]
impl<T, E: From<Error>> Refused for Result<T, E> {
    fn refused() -> Self {
        Err(Error::Rejected.into())
    }
}

impl Clerk {
    /// The clerk of an account that lives in this program.
    #[cfg(feature = "client")]
    #[must_use]
    pub fn new(account: Account) -> Self {
        Self {
            home: Home::Here(Box::new(account)),
        }
    }

    const fn far(far: Far) -> Self {
        Self {
            home: Home::Far(far),
        }
    }

    /// The account behind it, for the thread that keeps its session alive;
    /// none when it lives in another program.
    #[cfg(feature = "client")]
    #[must_use]
    pub fn account(&self) -> Option<&Account> {
        match &self.home {
            Home::Here(account) => Some(account),
            Home::Far(_) => None,
        }
    }

    /// Borrow the local account for a job that must replace its session.
    /// As with [`Self::account`], a remote clerk cannot lend the account.
    #[cfg(feature = "client")]
    pub fn account_mut(&mut self) -> Option<&mut Account> {
        match &mut self.home {
            Home::Here(account) => Some(account),
            Home::Far(_) => None,
        }
    }

    /// The account, once no job asks any more.
    #[cfg(feature = "client")]
    #[must_use]
    pub fn into_account(self) -> Option<Account> {
        match self.home {
            Home::Here(account) => Some(*account),
            Home::Far(_) => None,
        }
    }

    /// The one place a question leaves a job. An account in this program has
    /// answered before it returns.
    async fn put(&mut self, ask: Ask) -> Said {
        match &mut self.home {
            #[cfg(feature = "client")]
            Home::Here(account) => account.answer(ask),
            Home::Far(far) => match ask.out() {
                Ok(asked) => far.put(asked).await,
                Err(refusal) => refusal,
            },
        }
    }

    /// The answer to another question came. In this program that cannot be; an
    /// account elsewhere that does it is lost, and the job with it.
    async fn misheard<T>(&self) -> T {
        match &self.home {
            #[cfg(feature = "client")]
            Home::Here(_) => unreachable!("an answer bears its question's name"),
            Home::Far(far) => far.lose(),
        }
        std::future::pending().await
    }
}

questions! {
    crossing {
        // The session.

        /// The account's public number.
        PublicId: public_id() -> ranked::Id = |account| account.public_id();
        /// Central's origin.
        EndpointOrigin: endpoint_origin() -> String = |account| account.endpoint_origin().to_owned();
        /// [`Account::profile_handle`].
        ProfileHandle: profile_handle() -> Option<String> = |account| account.profile_handle();
        /// [`Account::clock_offset`].
        ClockOffset: clock_offset() -> Option<i64> = |account| account.clock_offset();
        /// [`Account::check_active`].
        CheckActive: check_active() -> Result<(), Error> = |account| account.check_active();
        /// [`Account::push_socket`].
        PushSocket: push_socket() -> Result<TicketedSocket, Error> = |account| account.push_socket();
        /// [`Account::local_vault_key`].
        LocalVaultKey: local_vault_key(scope: [u8; 32]) -> Result<Zeroizing<[u8; 32]>, Error>
            = |account| account.local_vault_key(&scope);
        /// [`Account::save`].
        Save: save(preferences: Option<serde_json::Value>, gateways: Option<Vec<String>>)
            -> Result<(), Error> = |account| account.save(preferences, gateways);
        /// [`Account::central_terms`].
        CentralTerms: central_terms() -> Result<Option<terms::TermsDocument>, Error>
            = |account| account.central_terms();
        /// [`Account::accept_terms`].
        AcceptTerms: accept_terms(subject: terms::TermsSubject, version: terms::TermsVersion)
            -> Result<(), Error> = |account| account.accept_terms(subject, &version);

        // The gateways.

        /// [`Account::admit_saying`].
        Admit: admit_saying(gateway: String) -> Result<Admission, Turned>
            = |account| account.admit_saying(&gateway);
        /// [`Account::refresh_gateway`].
        RefreshGateway: refresh_gateway(gateway: String) -> Result<Admission, Error>
            = |account| account.refresh_gateway(&gateway);

        // The account's own page.

        /// [`Account::own`].
        Own: own() -> Result<Own, Error> = |account| account.own();
        /// [`Account::named`].
        Named: named() -> Result<bool, Error> = |account| account.named();
        /// [`Account::set_display_name`].
        SetDisplayName: set_display_name(name: String) -> Result<(), Error>
            = |account| account.set_display_name(&name);
        /// [`Account::show_public_page`].
        ShowPublicPage: show_public_page(shown: bool) -> Result<(), Error>
            = |account| account.show_public_page(shown);
        /// [`Account::send_picture`].
        SendPicture: send_picture(png: Vec<u8>) -> Result<Sent, Error>
            = |account| account.send_picture(&png);
        /// [`Account::remove_picture`].
        RemovePicture: remove_picture() -> Result<(), Error> = |account| account.remove_picture();
        /// [`Account::end_browser_session`].
        EndBrowserSession: end_browser_session() -> Result<(), Error>
            = |account| account.end_browser_session();
        /// [`Account::end_play_session`].
        EndPlaySession: end_play_session(id: [u8; 16]) -> Result<(), Error>
            = |account| account.end_play_session(id);
        /// [`Account::end_others`].
        EndOthers: end_others() -> Result<(), Error> = |account| account.end_others();
        /// [`Account::export_file`].
        ExportFile: export_file() -> Result<Zeroizing<String>, Error> = |account| account.export_file();
        /// [`Account::own_awards`].
        OwnAwards: own_awards() -> Result<awards::Awards, Error> = |account| account.own_awards();
        /// [`Account::own_games`].
        OwnGames: own_games(after: Option<games::GameCursor>) -> Result<games::GamePage, Error>
            = |account| account.own_games(after);

        // Decks.

        /// [`Account::reserve_deck_id`].
        ReserveDeckId: reserve_deck_id() -> Result<Uuid, Error> = |account| account.reserve_deck_id();
        /// [`Account::list_decks`].
        ListDecks: list_decks() -> Result<Vec<DeckSummary>, Error> = |account| account.list_decks();
        /// Central's last accepted cover list, across all devices.
        CoverRevision: cover_revision() -> Result<Option<u64>, Error> = |account| account.cover_revision();
        /// Read the revisions selected in the latest account preferences.
        CoverHeads: cover_heads() -> Result<Option<Vec<(Uuid,u64)>>, Error> = |account| account.cover_heads();
        /// Publish only covers still selected at those revisions.
        Publish: publish_covers(heads: Vec<(Uuid,u64)>, covers: Vec<crate::book::DeckCover>)
            -> Result<Option<u64>, Error> = |account| account.publish_covers(&heads, &covers);
        /// [`Account::load_deck`].
        LoadDeck: load_deck(id: Uuid) -> Result<DeckSnapshot, Error> = |account| account.load_deck(id);
        /// [`Account::deck_version`].
        DeckVersion: deck_version(id: Uuid, revision: u64) -> Result<DeckSnapshot, Error>
            = |account| account.deck_version(id, revision);
        /// [`Account::deck_history_page`].
        DeckHistoryPage: deck_history_page(id: Uuid) -> Result<(DeckSummary, Vec<DeckSave>), Error>
            = |account| account.deck_history_page(id);
        /// [`Account::save_deck`].
        SaveDeck: save_deck(id: Option<Uuid>, expected: Option<u64>, draft: DeckDraft)
            -> Result<DeckSummary, Error> = |account| account.save_deck(id, expected, draft);
        /// [`Account::save_deck_visit`].
        SaveDeckVisit: save_deck_visit(
            id: Option<Uuid>, expected: Option<u64>, draft: DeckDraft, archive: bool
        ) -> Result<DeckSummary, Error>
            = |account| account.save_deck_visit(id, expected, draft, archive);
        /// [`Account::copy_deck`].
        CopyDeck: copy_deck(source: DeckSnapshot, name: String) -> Result<DeckSummary, Error>
            = |account| account.copy_deck(source, name);
        /// [`Account::revert_deck`].
        RevertDeck: revert_deck(id: Uuid, expected: u64, revision: u64) -> Result<DeckSummary, Error>
            = |account| account.revert_deck(id, expected, revision);
        /// [`Account::delete_deck`].
        DeleteDeck: delete_deck(id: Uuid, expected: u64) -> Result<(), Error>
            = |account| account.delete_deck(id, expected);
        /// [`Account::import_decks_count`].
        ImportDecks: import_decks_count(source_key: [u8; 32], decks: Vec<ImportedDeck>)
            -> Result<usize, Error> = |account| account.import_decks_count(source_key, decks);
        /// [`Account::gateway_deck_import_step`]. The progress goes in and comes
        /// back as far as the step brought it, refused or not.
        ImportGatewayDecks: gateway_deck_import_step(
            gateway: String, bearer: Zeroizing<String>, epoch: u64, progress: Box<GatewayDeckImport>
        ) -> (Box<GatewayDeckImport>, Result<bool, Error>) = |account| {
            let mut progress = progress;
            let step = account.gateway_deck_import_step(&gateway, &bearer, epoch, &mut progress);
            (progress, step)
        };

        // Friends and chat.

        /// [`Account::social`].
        Social: social(request: social::SocialRequest) -> Result<social::SocialResponse, Error>
            = |account| account.social(request);
        /// [`Account::set_presence`].
        SetPresence: set_presence(choice: presence::Choice) -> Result<presence::Choice, Error>
            = |account| account.set_presence(choice);
        /// [`Account::presence_choice`].
        PresenceChoice: presence_choice() -> Result<presence::Choice, Error>
            = |account| account.presence_choice();
        /// [`Account::report_presence`].
        ReportPresence: report_presence(
            activity: Option<presence::Activity>, idle: bool, table: Option<presence::Table>
        ) -> Result<(), Error> = |account| account.report_presence(activity, idle, table);
        /// [`Account::friend_invite_preview`].
        InvitePreview: friend_invite_preview(code: Zeroizing<String>)
            -> Result<social::FriendInvitePreview, Error>
            = |account| account.friend_invite_preview(&code);
        /// [`Account::redeem_friend_invite`].
        RedeemInvite: redeem_friend_invite(code: Zeroizing<String>, lang: String)
            -> Result<social::Person, Error> = |account| account.redeem_friend_invite(&code, &lang);
        /// [`Account::friend_invites`].
        Invites: friend_invites() -> Result<FriendInvites, Error> = |account| account.friend_invites();
        /// [`Account::create_friend_invite`].
        CreateInvite: create_friend_invite(ask: NewInvite) -> Result<CreatedInvite, Error>
            = |account| account.create_friend_invite(&ask);
        /// [`Account::revoke_friend_invite`].
        RevokeInvite: revoke_friend_invite(invite: [u8; 16]) -> Result<(), Error>
            = |account| account.revoke_friend_invite(invite);
        /// [`Account::chat_identity`].
        ChatIdentity: chat_identity() -> Result<chat::DeviceKey, Error>
            = |account| account.chat_identity();
        /// [`Account::chat_devices`] of `gateway`, and those the same document
        /// lists under `alias`, the address the gateway had before.
        ChatDevices: chat_devices(gateway: String, alias: Option<String>, tag: String)
            -> Result<Vec<chat::ChatDevice>, Error> = |account| {
            account.chat_devices(&gateway, &tag).map(|mut records| {
                records.extend(
                    account
                        .data()
                        .chat
                        .devices
                        .iter()
                        .filter(|entry| Some(&entry.gateway) == alias.as_ref() && entry.tag == tag)
                        .cloned(),
                );
                records
            })
        };
        /// [`Account::read_chat_history`].
        ReadChatHistory: read_chat_history(device: chat::ChatDevice) -> Result<ChatFiles, Error>
            = |account| account.read_chat_history(&device);
        /// [`Account::upload_chat_history`].
        UploadChatHistory: upload_chat_history(device: chat::ChatDevice, files: ChatFiles)
            -> Result<(), Error> = |account| account.upload_chat_history(&device, &files);
        /// [`Account::archive_chat_device`].
        ArchiveChatDevice: archive_chat_device(device: chat::ChatDevice) -> Result<(), Error>
            = |account| account.archive_chat_device(&device);
        /// [`Account::retire_chat_device`].
        RetireChatDevice: retire_chat_device(device: chat::ChatDevice) -> Result<(), Error>
            = |account| account.retire_chat_device(&device);
        /// [`Account::remember_chat_installation`].
        RememberChatInstallation: remember_chat_installation(
            device: chat::ChatDevice, installation: String
        ) -> Result<(), Error> = |account| account.remember_chat_installation(&device, installation);

        // Ranked.

        /// [`Account::ranked`].
        Ranked: ranked(request: ranked::Request) -> Result<ranked::Response, Error>
            = |account| account.ranked(request);
        /// [`Account::replica`].
        Replica: replica(request: replica::SeatRequest) -> Result<replica::SeatResponse, Error>
            = |account| account.replica(request);
        /// [`Account::preview_ranked_deck`].
        PreviewRankedDeck: preview_ranked_deck(format: ranked::Format, pool: Vec<ranked::PoolEntry>)
            -> Result<ranked::DeckPreview, Error> = |account| account.preview_ranked_deck(format, pool);
        /// [`Account::ranked_table_decks`].
        RankedTableDecks: ranked_table_decks(match_id: ranked::Id, title: Option<String>)
            -> Result<RankedTableDecks, Error> = |account| account.ranked_table_decks(match_id, title);
        /// The official gateway's word on a deck
        /// ([`Account::official_gateway`], [`Account::check_ranked_deck`]): `None`
        /// where Central names no such gateway.
        CheckRankedDeck: check_ranked_deck(deck: RankedDeck)
            -> Option<Result<serde_json::Value, Error>> = |account| account
                .official_gateway()
                .map(|origin| account.check_ranked_deck(&origin, &deck));
        /// [`RankedConsent::accept`].
        AcceptConsent: accept_consent(consent: RankedConsent) -> Result<(), Error>
            = |account| consent.accept(account);
        /// [`Account::ranked_host_documents`].
        HostDocuments: ranked_host_documents(match_id: ranked::Id)
            -> Result<RankedHostDocuments, Error> = |account| account.ranked_host_documents(match_id);
        /// [`RankedHostDocuments::accept`], or [`RankedHostDocuments::decline`].
        AnswerHosts: answer_hosts(documents: Arc<RankedHostDocuments>, approve: bool)
            -> Result<(), Error> = |account| if approve {
                documents.accept(account)
            } else {
                documents.decline(account)
            };
        /// [`Account::renew_ranked_replica`].
        RenewReplica: renew_ranked_replica(
            key: ranked::Id, game: ranked::Assignment, fence: replica::Fence
        ) -> Result<web_time::Instant, Error>
            = |account| account.renew_ranked_replica(key, &game, fence);
        /// [`Account::play_ranked_replica`]. The host still being set up goes in
        /// and comes back as the call left it, refused or not.
        PlayReplica: play_ranked_replica(
            key: ranked::Id,
            expected: replica::SeatStatus,
            deck: Option<([u8; 32], RankedDeck)>,
            pending: Option<RankedHost>
        ) -> (Option<RankedHost>, Result<Option<RankedPlay>, SeatRefusal>) = |account| {
            let mut pending = pending;
            let snapshot = deck.as_ref().map(|(digest, deck)| (*digest, deck));
            let play = account.play_ranked_replica(key, &expected, snapshot, &mut pending);
            (pending, play)
        };

        // The Tower, the challenges, the Advent calendar, the assistant.

        /// [`Account::tower`].
        Tower: tower() -> Result<TowerHttp, Error> = |account| account.tower();
        /// [`Account::play_tower`].
        PlayTower: play_tower(tower: Arc<TowerHttp>, run: Uuid) -> Result<TowerPlay, Error>
            = |account| account.play_tower(&tower, run);
        /// [`Account::tower_socket`].
        TowerSocket: tower_socket() -> Result<TowerSocket, Error> = |account| account.tower_socket();
        /// [`Account::tower_seat`].
        TowerSeat: tower_seat(origin: String, run: Uuid) -> Result<(Admission, TowerSeat), Error>
            = |account| account.tower_seat(&origin, run);
        /// [`Account::tower_award_progress`].
        TowerAwards: tower_award_progress() -> Result<tower_awards::Progress, Error>
            = |account| account.tower_award_progress();
        /// [`Account::challenges`].
        Challenges: challenges(request: challenges::Request) -> Result<challenges::Response, Error>
            = |account| account.challenges(request);
        /// [`Account::play_challenge`].
        PlayChallenge: play_challenge(id: [u8; 16])
            -> Result<(challenges::Attempt, Admission, ChallengeSeat), Error>
            = |account| account.play_challenge(id);
        /// [`Account::advent`].
        Advent: advent(request: advent::Request) -> Result<advent::Response, Error>
            = |account| account.watch_or_play(&request);
        /// [`Account::assistant_offer`].
        AssistantOffer: assistant_offer() -> Result<assistant::Offer, Error>
            = |account| account.assistant_offer();
        /// [`Account::assistant_ask`].
        AssistantAsk: assistant_ask(
            tier: assistant::Tier, language: assistant::Language, ask: assistant::Ask
        ) -> Result<Started, Error> = |account| account.assistant_ask(tier, language, ask);
        /// [`Account::assistant_poll`].
        AssistantPoll: assistant_poll(job: [u8; 16], ask: assistant::Ask) -> Result<Polled, Error>
            = |account| account.assistant_poll(job, &ask);
        /// [`Account::assistant_cancel`].
        AssistantCancel: assistant_cancel(job: [u8; 16]) -> Result<bool, Error>
            = |account| account.assistant_cancel(job);
        /// Origins in Central's public directory. This asks only Central.
        WatchGateways: watch_gateways() -> Result<Vec<String>, Error>
            = |account| account.listed_gateways().map(|list| list.into_iter().map(|g| g.origin).collect());
    }
    here {
        /// Read the list of sign-in devices.
        Devices: devices() -> Result<Vec<crate::device::DeviceInfo>, Error>
            = |account| account.session.devices(&account.http);
        /// Register a gateway.
        Register: register_gateway(origin: String, metadata: crate::gateway::GatewayMetadata)
            -> Result<central_client::GatewayRegistration, Error>
            = |account| account.register_gateway(&origin, &metadata);
        /// Name the gateway administrators.
        Admins: set_gateway_admins(gateway: [u8;16], revision: u64, accounts: Vec<[u8;16]>)
            -> Result<u64, Error> = |account| account.set_gateway_admins(gateway, revision, &accounts);
        /// Change or read the e-mail address.
        Email: email(request: crate::email::EmailRequest) -> Result<crate::email::EmailState, Error>
            = |account| account.email(request);
        /// Change the password.
        Password: change_password(new: Zeroizing<String>) -> Result<(), Error>
            = |account| account.change_password(new);
        /// Begin deletion with the password.
        BeginDeletion: start_deletion() -> Result<central_client::Deletion, Error>
            = |account| account.start_deletion();
        /// Finish an explicitly confirmed deletion.
        Delete: delete_account(deletion: central_client::Deletion) -> Result<(), Error>
            = |account| account.delete_account(deletion);
        // The administration page, which no gateway opens to a browser.

        /// [`Account::finish_migration`]: only a sign-in with a password leaves one.
        FinishMigration: finish_migration() -> Result<(), Error> = |account| account.finish_migration();
        /// [`Account::listed_gateways`].
        ListedGateways: listed_gateways() -> Result<Vec<ListedGateway>, Error>
            = |account| account.listed_gateways();
        /// [`Account::administers`].
        Administers: administers(gateway: String) -> Option<bool>
            = |account| account.administers(&gateway);
        /// [`Account::administer`].
        Administer: administer(gateway: String) -> Result<Administration, Turned>
            = |account| account.open_admin(&gateway);
        /// [`Account::administrator_token`].
        AdministratorToken: administrator_token(gateway: String) -> Result<SignedToken, Error>
            = |account| account.admin_token(&gateway);
        /// [`Account::act_token`].
        ActToken: act_token(gateway: String, act: GatewayAct, game: String)
            -> Result<SignedToken, Error> = |account| account.act_as_admin(&gateway, act, &game);
        /// [`Account::order_token`].
        OrderToken: order_token(gateway: String, order: GatewayOrder)
            -> Result<Option<SignedToken>, Error>
            = |account| account.order_as_admin(&gateway, &order);
        /// [`Account::administration`].
        AskCentral: administration(ask: admin::client::Ask) -> Result<serde_json::Value, Error>
            = |account| account.read_as_admin(&ask);
        /// [`Account::change_at_central`].
        ChangeAtCentral: change_at_central(change: admin::client::Change) -> Result<bool, Error>
            = |account| account.change_as_admin(&change);
    }
}

#[cfg(all(test, feature = "client"))]
mod tests;
