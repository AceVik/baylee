//! A clerk's questions, put to a real account at a stand-in Central: once in
//! this program and once in another, which here is another thread.
mod browser;
mod central;
mod job;

use super::{
    Ask, Asked, Clerk,
    far::{CHECK_EVERY, Far, Knock, Message, Opened, RENEW_EVERY, Served},
    wire::{self, Crosses},
};
use crate::{Admission, Endpoint, Error, GatewayDeckImport, TowerHttp};
use central::Central;
use central_api::{Token, presence::Choice, tower_access::Grant};
use job::job;
use std::{
    pin::pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    task::{Context, Poll, Wake},
    time::{Duration, Instant},
};
use uuid::Uuid;
use zeroize::Zeroizing;

/// A job is looked at again only when it was woken, as a page does it.
#[derive(Default)]
struct Bell(AtomicBool);

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

/// The account's program: another thread, with nothing but bytes between.
fn elsewhere(served: impl FnOnce() -> Served + Send + 'static) -> (Far, Receiver<Message>) {
    let (to_account, asked) = mpsc::channel::<Message>();
    let (say, said) = mpsc::channel();
    std::thread::spawn(move || {
        let mut served = served();
        while served.lives() {
            let answer = match asked.recv_timeout(Duration::from_millis(5)) {
                Ok(message) => served.hear(&message),
                Err(RecvTimeoutError::Timeout) => served.tick(Instant::now()),
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if answer.is_some_and(|answer| say.send(answer).is_err()) {
                return;
            }
        }
    });
    let far = Far::new(move |message| {
        let _ = to_account.send(message);
    });
    (far, said)
}

fn signed_in(central: &Central) -> (Far, Receiver<Message>) {
    let account = central.account();
    elsewhere(move || Served::new(account))
}

/// What a page does with a job: it hears what comes and looks when woken.
fn run(far: &Far, said: &Receiver<Message>, job: impl Future<Output = ()>) -> bool {
    let bell = Arc::new(Bell::default());
    let waker = Arc::clone(&bell).into();
    let mut work = pin!(far.work(job));
    loop {
        if let Poll::Ready(finished) = work.as_mut().poll(&mut Context::from_waker(&waker)) {
            return finished;
        }
        while !bell.0.swap(false, Ordering::AcqRel) {
            let message = said
                .recv_timeout(Duration::from_secs(10))
                .expect("a job that waits is woken");
            far.hear(&message);
        }
    }
}

#[test]
fn an_account_elsewhere_answers_as_one_in_this_program() {
    let central = Central::new();
    let mut here = Vec::new();
    let mut clerk = Clerk::new(central.account());
    let waker = std::task::Waker::noop();
    // In this program every question is answered at once, so a job never waits.
    assert!(
        pin!(job(&mut clerk, &mut here))
            .poll(&mut Context::from_waker(waker))
            .is_ready()
    );
    let asked_here = central.asked();
    assert!(
        here.iter().any(|answer| answer == "Ok(Offline)"),
        "{here:?}"
    );
    assert!(
        here.iter().any(|answer| answer == "Err(Rejected)"),
        "{here:?}"
    );

    let (far, said) = signed_in(&central);
    let mut there = Vec::new();
    assert!(run(&far, &said, job(&mut far.clerk(), &mut there)));
    assert_eq!(here, there);
    assert_eq!(asked_here, central.asked());
    assert!(asked_here.len() >= 6, "{asked_here:?}");
}

#[test]
fn a_question_that_stays_in_the_accounts_program_is_refused_elsewhere() {
    let central = Central::new();
    let (far, said) = signed_in(&central);
    let mut clerk = far.clerk();
    let gateway = || String::from("https://gate.example");
    assert!(run(&far, &said, async {
        assert_eq!(clerk.administers(gateway()).await, None);
        assert_eq!(
            clerk.administer(gateway()).await.err().map(|e| e.error),
            Some(Error::Rejected)
        );
        assert_eq!(
            clerk.administrator_token(gateway()).await.err(),
            Some(Error::Rejected)
        );
        assert_eq!(clerk.finish_migration().await, Err(Error::Rejected));
        // And the account is still there for the others.
        assert_eq!(clerk.public_id().await, central::OWN);
    }));
    assert!(central.asked().is_empty(), "nothing of it reached Central");
}

#[test]
fn an_account_that_is_gone_drops_the_job_and_every_later_one() {
    let central = Central::new();
    let mut served = Served::new(central.account());
    central.revoke();
    let gone = served.tick(Instant::now() + CHECK_EVERY).unwrap();
    assert!(!served.lives());
    assert!(served.tick(Instant::now() + RENEW_EVERY).is_none());

    let far = Far::new(|_| ());
    let (say, said) = mpsc::channel();
    say.send(gone).unwrap();
    let mut clerk = far.clerk();
    let mut went_on = false;
    assert!(!run(&far, &said, async {
        clerk.public_id().await;
        went_on = true;
    }));
    assert!(!went_on);
    assert!(!far.lives());
    assert!(!run(&far, &said, async { went_on = true }));
    assert!(!went_on);
}

#[test]
fn a_page_signs_in_by_a_pairing_and_only_step_by_step() {
    let central = Central::new();
    let endpoint = central.endpoint();
    let (far, said) = elsewhere(move || Served::at_the_door(endpoint));
    let link = || {
        let (handle, secret) = central::LINK;
        Knock::Claim((Zeroizing::new(handle), Zeroizing::new(secret)))
    };
    let mut clerk = far.clerk();
    assert!(run(&far, &said, async {
        for early in [
            Knock::Approved,
            Knock::Redeem,
            Knock::Accept,
            Knock::Decline,
        ] {
            let refused = far.knock(early).await;
            assert!(matches!(refused, Opened::Refused(Error::Rejected)));
        }
        let Opened::Claimed(code) = far.knock(link()).await else {
            panic!("the claim");
        };
        assert_eq!(code.len(), 7, "{code}");
        assert!(matches!(far.knock(Knock::Accept).await, Opened::Refused(_)));
        assert!(matches!(
            far.knock(Knock::Approved).await,
            Opened::Approved(true)
        ));
        let Opened::Redeemed(who) = far.knock(Knock::Redeem).await else {
            panic!("the session");
        };
        assert_eq!(who, "Ada#1234 (ada)");
        let Opened::Signed(handle) = far.knock(Knock::Accept).await else {
            panic!("the account");
        };
        assert_eq!(handle, "Ada#1234");
        assert!(matches!(far.knock(link()).await, Opened::Refused(_)));
        assert_eq!(clerk.public_id().await, central::OWN);
    }));
}

#[test]
fn a_player_who_says_no_leaves_no_session() {
    let central = Central::new();
    let mut served = Served::at_the_door(central.endpoint());
    let (send, sent) = mpsc::channel::<Message>();
    let far = Far::new(move |message| send.send(message).unwrap());
    let mut context = Context::from_waker(std::task::Waker::noop());
    let (handle, secret) = central::LINK;
    let link = (Zeroizing::new(handle), Zeroizing::new(secret));
    for knock in [Knock::Claim(link), Knock::Redeem, Knock::Decline] {
        let mut step = pin!(far.knock(knock));
        assert!(step.as_mut().poll(&mut context).is_pending());
        far.hear(&served.hear(&sent.recv().unwrap()).unwrap());
        assert!(!matches!(
            step.poll(&mut context),
            Poll::Pending | Poll::Ready(Opened::Refused(_))
        ));
    }
    assert_eq!(central.asked().last().unwrap()["operation"], "logout");
    // And the next link may be claimed.
    let (handle, secret) = central::LINK;
    let link = (Zeroizing::new(handle), Zeroizing::new(secret));
    let mut again = pin!(far.knock(Knock::Claim(link)));
    assert!(again.as_mut().poll(&mut context).is_pending());
    far.hear(&served.hear(&sent.recv().unwrap()).unwrap());
    assert!(matches!(
        again.poll(&mut context),
        Poll::Ready(Opened::Claimed(_))
    ));
}

#[test]
fn a_session_that_ends_before_the_yes_is_refused_and_leads_back() {
    let central = Central::new();
    let endpoint = central.endpoint();
    let (far, said) = elsewhere(move || Served::at_the_door(endpoint));
    let link = || {
        let (handle, secret) = central::LINK;
        Knock::Claim((Zeroizing::new(handle), Zeroizing::new(secret)))
    };
    assert!(run(&far, &said, async {
        far.knock(link()).await;
        assert!(matches!(
            far.knock(Knock::Redeem).await,
            Opened::Redeemed(_)
        ));
        central.revoke();
        assert!(matches!(
            far.knock(Knock::Accept).await,
            Opened::Refused(Error::Rejected)
        ));
        assert!(matches!(far.knock(link()).await, Opened::Claimed(_)));
    }));
}

#[test]
fn a_question_to_nobody_ends_the_program() {
    let central = Central::new();
    let mut served = Served::at_the_door(central.endpoint());
    let (send, sent) = mpsc::channel::<Message>();
    let far = Far::new(move |message| send.send(message).unwrap());
    let mut clerk = far.clerk();
    let mut context = Context::from_waker(std::task::Waker::noop());
    let mut question = pin!(clerk.public_id());
    assert!(question.as_mut().poll(&mut context).is_pending());
    far.hear(&served.hear(&sent.recv().unwrap()).unwrap());
    assert!(question.poll(&mut context).is_pending());
    assert!(!far.lives() && !served.lives());
    assert!(central.asked().is_empty());
}

#[test]
fn the_session_is_renewed_when_it_is_due() {
    let central = Central::new();
    let mut served = Served::new(central.account());
    let operations = || -> Vec<_> {
        let asked = central.asked();
        asked
            .iter()
            .map(|asked| asked["operation"].clone())
            .collect()
    };
    assert!(served.tick(Instant::now()).is_none());
    assert!(operations().is_empty());
    assert!(served.tick(Instant::now() + RENEW_EVERY).is_none());
    assert_eq!(operations(), ["session_status", "renew_session"]);
}

#[test]
fn signing_out_ends_the_session_at_central() {
    let central = Central::new();
    let (far, said) = signed_in(&central);
    far.sign_out();
    far.hear(&said.recv_timeout(Duration::from_secs(10)).unwrap());
    assert!(!far.lives());
    assert_eq!(central.asked()[0]["operation"], "logout");
}

#[test]
fn a_message_that_does_not_read_is_no_answer_and_no_panic() {
    let far = Far::new(|_| ());
    far.hear(b"{}");
    assert!(!far.lives());
    let central = Central::new();
    let mut served = Served::new(central.account());
    assert!(served.hear(b"[1").is_some());
    assert!(!served.lives());
    assert_eq!(central.asked().last().unwrap()["operation"], "logout");
    // Whoever still asks is told so again, and does not wait for ever.
    let far = Far::new(|_| ());
    far.hear(&served.hear(b"[1").unwrap());
    assert!(!far.lives());
}

#[test]
fn the_answer_to_a_dropped_job_is_not_the_next_jobs() {
    let central = Central::new();
    let mut served = Served::new(central.account());
    let (send, sent) = mpsc::channel::<Message>();
    let far = Far::new(move |message| send.send(message).unwrap());
    let waker = std::task::Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut clerk = far.clerk();
    assert!(
        pin!(clerk.endpoint_origin())
            .poll(&mut context)
            .is_pending()
    );
    let mut next = pin!(clerk.presence_choice());
    assert!(next.as_mut().poll(&mut context).is_pending());
    let mut answers = sent.try_iter().map(|asked| served.hear(&asked).unwrap());
    far.hear(&answers.next().unwrap());
    assert!(next.as_mut().poll(&mut context).is_pending());
    far.hear(&answers.next().unwrap());
    assert_eq!(next.poll(&mut context), Poll::Ready(Ok(Choice::Online)));
    assert!(far.lives());
}

/// Over and back, as bytes.
fn cross<T: Crosses>(value: T) -> Result<T, Error> {
    T::back(wire::read(&wire::write(&value.out())?)?)
}

#[test]
fn what_crosses_comes_back_whole() {
    let id = Uuid::from_u128(1);
    let Ok(asked) = Ask::RevertDeck(id, 1, 2).out() else {
        panic!("it crosses");
    };
    let asked: Asked = wire::read(&wire::write(&asked).unwrap()).unwrap();
    assert!(matches!(asked.back(), Ok(Ask::RevertDeck(of, 1, 2)) if of == id));

    // Three things that a plain option would make one.
    let null = Some(serde_json::Value::Null);
    assert_eq!(cross(null.clone()).unwrap(), null);
    assert_eq!(cross(Some(None::<u8>)).unwrap(), Some(None));
    assert_eq!(cross(None::<Option<u8>>).unwrap(), None);

    let admission = cross(Admission {
        token: "a-token".into(),
        username: Some("ada".into()),
        terms_stale: Some(false),
        renew_in: Some(9),
    })
    .unwrap();
    assert_eq!(admission.token, "a-token");
    assert_eq!(admission.username.as_deref(), Some("ada"));
    assert_eq!(
        (admission.terms_stale, admission.renew_in),
        (Some(false), Some(9))
    );

    let soon = Instant::now() + Duration::from_secs(60);
    let back = cross(soon).unwrap();
    assert!(back.max(soon) - back.min(soon) < Duration::from_secs(5));
    let past = cross(Instant::now()).unwrap();
    assert!(past <= Instant::now());
}

#[test]
fn what_holds_a_connection_crosses_without_it_and_stays_bound() {
    let central = Endpoint::development("http://127.0.0.1:4000").unwrap();
    let access = |origin: &str| {
        let grant = Grant {
            origin: origin.into(),
            token: Token::from_secret_bytes(Zeroizing::new([6; 32])),
            expires_at: 77,
        };
        TowerHttp::new(&central, central::OWN, grant)
    };
    let tower = Arc::new(access("http://127.0.0.1:4001").unwrap());
    let back = cross(Arc::clone(&tower)).unwrap();
    assert_eq!(back.origin(), tower.origin());
    assert_eq!(back.expires_at(), 77);
    assert_eq!(
        back.websocket().authorization,
        tower.websocket().authorization
    );
    assert!(back.belongs_to(&central, central::OWN));

    // An address the account would not take is not taken from a message either.
    assert!(Endpoint::back(("http://example.org:80".into(), false)).is_err());
    assert!(Endpoint::back(("https://example.org".into(), true)).is_err());
    assert_eq!(cross(Endpoint::live()).unwrap(), Endpoint::live());

    let cursor = cross(Box::<GatewayDeckImport>::default()).unwrap();
    assert_eq!((cursor.scanned_decks(), cursor.imported_decks()), (0, 0));
}
