//! A clerk's questions, put to a real account at a stand-in Central: once in
//! this program and once in another, which here is another thread.
mod browser;
mod central;
mod door;
mod errands;
mod job;

use super::{
    Ask, Asked, Clerk,
    far::{CHECK_EVERY, Far, Keeper as _, Kept, Knock, Message, Opened, RENEW_EVERY},
    wire::{self, Crosses},
};
use crate::{Admission, Endpoint, Error, GatewayDeckImport, TowerHttp};
use central::Central;
use central_api::{Token, presence::Choice, tower_access::Grant};
use door::{Memory, Program, at_once, program, serving};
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
fn elsewhere(served: impl FnOnce() -> Program + Send + 'static) -> (Far, Receiver<Message>) {
    let (to_account, asked) = mpsc::channel::<Message>();
    let (say, said) = mpsc::channel();
    std::thread::spawn(move || {
        let mut served = served();
        while served.lives() {
            let answer = match asked.recv_timeout(Duration::from_millis(5)) {
                Ok(message) => at_once(served.hear(&message)),
                Err(RecvTimeoutError::Timeout) => at_once(served.tick(Instant::now())),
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
    let mut served = serving(central);
    // The renewal a sign-in is due at once, before anybody asks. Left to the
    // other thread it would come whenever a job pauses for a moment.
    assert!(at_once(served.tick(Instant::now())).is_none());
    central.forget_what_was_asked();
    elsewhere(move || served)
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
    let mut served = serving(&central);
    central.revoke();
    let gone = at_once(served.tick(Instant::now() + CHECK_EVERY)).unwrap();
    assert!(!served.lives());
    assert!(at_once(served.tick(Instant::now() + RENEW_EVERY)).is_none());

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

/// The page says why its player is signed out: nobody used it for as long as a
/// session lives, or the session was ended elsewhere.
#[test]
fn a_session_that_ran_out_unused_is_told_from_one_ended_elsewhere() {
    // Long ago, so the clock has reached it.
    let over = 1;
    for (until, was_used, unused) in [
        (over, false, true),
        (over, true, false),
        (4_000_000_000, false, false),
    ] {
        let central = Central::new();
        central.renew_until(until);
        let mut served = serving(&central);
        let now = Instant::now();
        assert!(at_once(served.tick(now + RENEW_EVERY / 2)).is_none());
        if was_used {
            used(&mut served);
        }
        central.revoke();
        let gone = at_once(served.tick(now + RENEW_EVERY / 2 + CHECK_EVERY)).unwrap();
        let far = Far::new(|_| ());
        assert!(!far.went_unused());
        far.hear(&gone);
        assert!(!far.lives());
        assert_eq!(far.went_unused(), unused, "{until} {was_used}");
    }
}

#[test]
fn a_page_signs_in_on_the_website_and_is_there_after_a_reload() {
    let central = Central::new();
    let (endpoint, memory) = (central.endpoint(), Memory::default());
    let visit = |fragment: &str| {
        let mut served = program(&endpoint, &memory);
        at_once(served.arrive(fragment));
        elsewhere(move || served)
    };
    let mut code = String::new();
    let (far, said) = visit("");
    assert!(run(&far, &said, async {
        assert!(matches!(far.knock(Knock::Who).await, Opened::Nobody));
        let Opened::Website(address) = far.knock(Knock::Begin).await else {
            panic!("where to go");
        };
        code = central.consent(&address);
    }));
    assert!(memory.has(Kept::SignIn) && !memory.has(Kept::Session));

    // The browser leaves for the website and comes back; then the player loads
    // the page again.
    for fragment in [code.as_str(), ""] {
        let (far, said) = visit(fragment);
        let mut clerk = far.clerk();
        assert!(run(&far, &said, async {
            for _ in 0..2 {
                let Opened::Signed(who) = far.knock(Knock::Who).await else {
                    panic!("the account");
                };
                assert_eq!(who.public_id, central::OWN);
                assert_eq!(who.handle.as_deref(), Some("Ada#1234"));
                assert!(!who.terms_open);
            }
            // One account at a time.
            assert!(matches!(
                far.knock(Knock::Begin).await,
                Opened::Refused(Error::Rejected)
            ));
            assert_eq!(clerk.public_id().await, central::OWN);
        }));
        assert!(!memory.has(Kept::SignIn) && memory.has(Kept::Session));
    }

    let (far, said) = visit("");
    far.sign_out();
    far.hear(&said.recv_timeout(Duration::from_secs(10)).unwrap());
    assert!(!far.lives() && !memory.has(Kept::Session));
    assert_eq!(central.asked().last().unwrap()["operation"], "logout");
}

/// The answer to a knock, from the program itself.
fn knock(served: &mut Program, knock: Knock) -> Opened {
    let (send, sent) = mpsc::channel::<Message>();
    let far = Far::new(move |message| send.send(message).unwrap());
    let mut context = Context::from_waker(std::task::Waker::noop());
    let mut step = pin!(far.knock(knock));
    assert!(step.as_mut().poll(&mut context).is_pending());
    far.hear(&at_once(served.hear(&sent.recv().unwrap())).unwrap());
    match step.poll(&mut context) {
        Poll::Ready(opened) => opened,
        Poll::Pending => panic!("no answer"),
    }
}

/// Begins a sign-in and leaves for the website: the address the browser goes to.
fn leave(central: &Central, memory: &Memory) -> String {
    let mut served = program(&central.endpoint(), memory);
    match knock(&mut served, Knock::Begin) {
        Opened::Website(address) => address,
        _ => panic!("where to go"),
    }
}

/// What the page finds when the browser comes back with `fragment`.
fn come_back(central: &Central, memory: &Memory, fragment: &str) -> Program {
    let mut served = program(&central.endpoint(), memory);
    at_once(served.arrive(fragment));
    served
}

/// Somebody approved a sign-in of their own and sends the player its answer.
#[test]
fn an_answer_to_a_sign_in_begun_elsewhere_is_spent_and_said_so() {
    let central = Central::new();
    for asked in [false, true] {
        let (memory, elsewhere) = (Memory::default(), Memory::default());
        let theirs = central.consent(&leave(&central, &elsewhere));
        let own = asked.then(|| leave(&central, &memory));
        let mut served = come_back(&central, &memory, &theirs);
        assert!(matches!(knock(&mut served, Knock::Who), Opened::NotYours));
        // Said once.
        assert!(matches!(knock(&mut served, Knock::Who), Opened::Nobody));
        // It signs in nobody else either, not even whoever began it.
        let mut back = come_back(&central, &elsewhere, &theirs);
        assert!(matches!(
            knock(&mut back, Knock::Who),
            Opened::Refused(Error::Rejected)
        ));
        // The player's own question waits for its own answer, which counts once.
        assert_eq!(memory.has(Kept::SignIn), asked);
        if let Some(own) = own {
            let answer = central.consent(&own);
            let mut late = come_back(&central, &memory, &answer);
            assert!(matches!(knock(&mut late, Knock::Who), Opened::Signed(_)));
            assert!(!memory.has(Kept::SignIn));
        }
    }
}

#[test]
fn a_foreign_answer_leaves_whoever_is_signed_in_where_they_are() {
    let central = Central::new();
    let (memory, elsewhere) = (Memory::default(), Memory::default());
    come_back(
        &central,
        &memory,
        &central.consent(&leave(&central, &memory)),
    );
    let theirs = central.consent(&leave(&central, &elsewhere));
    let mut served = come_back(&central, &memory, &theirs);
    assert!(matches!(knock(&mut served, Knock::Who), Opened::NotYours));
    assert!(matches!(knock(&mut served, Knock::Who), Opened::Signed(_)));
}

#[test]
fn a_fragment_without_a_code_answers_nothing_and_spends_nothing() {
    let central = Central::new();
    let memory = Memory::default();
    let own = leave(&central, &memory);
    for fragment in [
        "#",
        "#top",
        "#error=denied",
        "#state=00&secret=11",
        "#decode=1",
    ] {
        let mut served = come_back(&central, &memory, fragment);
        assert!(
            matches!(knock(&mut served, Knock::Who), Opened::Nobody),
            "{fragment}"
        );
        assert!(memory.has(Kept::SignIn), "{fragment}");
    }
    assert!(central.asked().is_empty(), "nothing of it reached Central");
    let mut served = come_back(&central, &memory, &central.consent(&own));
    assert!(matches!(knock(&mut served, Knock::Who), Opened::Signed(_)));
}

#[test]
fn the_website_is_waited_for_ten_minutes_and_a_code_works_once() {
    let central = Central::new();
    let memory = Memory::default();
    // The time a sign-in began stands in front of it, in seconds.
    let earlier = |by: i64| {
        move |away: &mut Vec<u8>| {
            let (begun, _) = away.split_first_chunk_mut::<8>().unwrap();
            *begun = i64::from_be_bytes(*begun).saturating_sub(by).to_be_bytes();
        }
    };
    for (by, arrives) in [(590, true), (605, false), (-60, false)] {
        let answer = central.consent(&leave(&central, &memory));
        memory.change(Kept::SignIn, earlier(by));
        let mut served = come_back(&central, &memory, &answer);
        let signed = matches!(knock(&mut served, Knock::Who), Opened::Signed(_));
        assert_eq!(signed, arrives, "{by} seconds");
        if arrives {
            at_once(memory.forget(Kept::Session));
        }
    }

    let answer = central.consent(&leave(&central, &memory));
    let begun = memory.clone_of(Kept::SignIn);
    let mut served = come_back(&central, &memory, &answer);
    assert!(matches!(knock(&mut served, Knock::Who), Opened::Signed(_)));
    let again = Memory::default();
    at_once(again.keep(Kept::SignIn, &begun)).unwrap();
    let mut served = come_back(&central, &again, &answer);
    assert!(matches!(
        knock(&mut served, Knock::Who),
        Opened::Refused(Error::Rejected)
    ));
}

#[test]
fn a_session_that_ended_meanwhile_is_forgotten_and_an_unreachable_central_is_asked_again() {
    let central = Central::new();
    let memory = Memory::default();
    let answer = central.consent(&leave(&central, &memory));
    come_back(&central, &memory, &answer);
    assert!(memory.has(Kept::Session));

    let mut again = program(&central.endpoint(), &memory);
    central.be_down(true);
    at_once(again.arrive(""));
    assert!(matches!(
        knock(&mut again, Knock::Who),
        Opened::Refused(Error::Unavailable)
    ));
    assert!(memory.has(Kept::Session), "it may still stand");
    central.be_down(false);
    assert!(matches!(knock(&mut again, Knock::Who), Opened::Signed(_)));

    let mut last = program(&central.endpoint(), &memory);
    central.revoke();
    at_once(last.arrive(""));
    assert!(matches!(knock(&mut last, Knock::Who), Opened::Nobody));
    assert!(!memory.has(Kept::Session));
}

#[test]
fn a_question_to_nobody_ends_the_program() {
    let central = Central::new();
    let mut served = program(&central.endpoint(), &Memory::default());
    let (send, sent) = mpsc::channel::<Message>();
    let far = Far::new(move |message| send.send(message).unwrap());
    let mut clerk = far.clerk();
    let mut context = Context::from_waker(std::task::Waker::noop());
    let mut question = pin!(clerk.public_id());
    assert!(question.as_mut().poll(&mut context).is_pending());
    far.hear(&at_once(served.hear(&sent.recv().unwrap())).unwrap());
    assert!(question.poll(&mut context).is_pending());
    assert!(!far.lives() && !served.lives());
    assert!(central.asked().is_empty());
}

/// Somebody uses the page.
fn used(served: &mut Program) {
    let (send, sent) = mpsc::channel::<Message>();
    Far::new(move |message| send.send(message).unwrap()).used();
    assert!(at_once(served.hear(&sent.recv().unwrap())).is_none());
}

/// A page nobody uses ends by itself, half an hour after its last renewal.
#[test]
fn the_session_is_renewed_when_it_is_due_and_the_page_was_used() {
    let central = Central::new();
    let mut served = serving(&central);
    let operations = || -> Vec<_> {
        let asked = central.asked();
        asked
            .iter()
            .map(|asked| asked["operation"].clone())
            .collect()
    };
    let start = Instant::now();
    let mut at = |after: Duration, was_used: bool| {
        central.forget_what_was_asked();
        if was_used {
            used(&mut served);
        }
        assert!(at_once(served.tick(start + after)).is_none());
        operations()
    };
    let second = Duration::from_secs(1);
    // Whoever opened the page is there, and Central says until when it lives.
    assert_eq!(at(second, false), ["renew_session"]);
    assert_eq!(at(RENEW_EVERY / 2, true), ["session_status"]);
    let due = RENEW_EVERY + second;
    assert_eq!(at(due, false), ["session_status", "renew_session"]);
    // Nobody was there since.
    for later in 2..6 {
        assert_eq!(at(RENEW_EVERY * later, false), ["session_status"]);
    }
    let back = RENEW_EVERY * 6;
    assert_eq!(at(back, true), ["session_status", "renew_session"]);
}

/// What is kept goes as soon as the session's end is known: at a renewal that is
/// refused, and by the clock without a question.
#[test]
fn a_session_known_to_be_over_is_kept_no_longer() {
    let central = Central::new();
    let memory = Memory::default();
    let answer = central.consent(&leave(&central, &memory));
    let mut served = come_back(&central, &memory, &answer);
    central.revoke();
    let now = Instant::now();
    assert!(at_once(served.tick(now)).is_none());
    assert!(at_once(served.tick(now)).is_some() && !served.lives());
    assert!(!memory.has(Kept::Session));

    let central = Central::new();
    come_back(
        &central,
        &memory,
        &central.consent(&leave(&central, &memory)),
    );
    memory.change(Kept::Session, |kept| {
        kept[..8].copy_from_slice(&1_i64.to_be_bytes());
    });
    central.forget_what_was_asked();
    let mut late = come_back(&central, &memory, "");
    assert!(matches!(knock(&mut late, Knock::Who), Opened::Nobody));
    assert!(!memory.has(Kept::Session) && central.asked().is_empty());
}

/// What the browser keeps opens the account only with the half that Central gives
/// the living session: asked for first, and without it nothing is kept.
#[test]
fn what_is_kept_opens_with_centrals_half_only() {
    let central = Central::new();
    let memory = Memory::default();
    let answer = central.consent(&leave(&central, &memory));
    come_back(&central, &memory, &answer);
    central.forget_what_was_asked();
    let mut again = come_back(&central, &memory, "");
    assert!(matches!(knock(&mut again, Knock::Who), Opened::Signed(_)));
    assert_eq!(central.asked()[0]["operation"], "page_half");

    central.lose_the_half();
    central.forget_what_was_asked();
    let mut copied = come_back(&central, &memory, "");
    assert!(matches!(knock(&mut copied, Knock::Who), Opened::Nobody));
    assert_eq!(central.asked().len(), 1, "nothing else was asked");
    assert!(!memory.has(Kept::Session));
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
    let mut served = serving(&central);
    assert!(at_once(served.hear(b"[1")).is_some());
    assert!(!served.lives());
    assert_eq!(central.asked().last().unwrap()["operation"], "logout");
    // Whoever still asks is told so again, and does not wait for ever.
    let far = Far::new(|_| ());
    far.hear(&at_once(served.hear(b"[1")).unwrap());
    assert!(!far.lives());
}

#[test]
fn the_answer_to_a_dropped_job_is_not_the_next_jobs() {
    let central = Central::new();
    let mut served = serving(&central);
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
    let mut answers = sent
        .try_iter()
        .map(|asked| at_once(served.hear(&asked)).unwrap());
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
    // As the worker of a page on this machine knows it, which the page does not.
    let central = Endpoint::development("http://127.0.0.1:4000")
        .and_then(|at| at.with_page("http://127.0.0.1:4002", "http://127.0.0.1:4003"))
        .unwrap();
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
    assert_eq!(back.websocket().shown, tower.websocket().shown);
    assert!(back.belongs_to(&central, central::OWN));

    // An address the account would not take is not taken from a message either.
    assert!(Endpoint::back(("http://example.org:80".into(), false)).is_err());
    assert!(Endpoint::back(("https://example.org".into(), true)).is_err());
    assert!(Endpoint::back(("http://127.0.0.1:4000".into(), true)).is_err());
    // Each deployment comes back as itself.
    for deployment in central_api::Deployment::ALL {
        let there = Endpoint::from(deployment);
        assert_eq!(cross(there.clone()).unwrap(), there);
        assert!(Endpoint::back((deployment.central().into(), false)).is_err());
    }

    let cursor = cross(Box::<GatewayDeckImport>::default()).unwrap();
    assert_eq!((cursor.scanned_decks(), cursor.imported_decks()), (0, 0));
}
