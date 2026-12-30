//! Errands: several at once, whoever is signed in, and an answer for each.
use super::{
    door::{Memory, at_once, program},
    {Central, Far, Message},
};
use crate::{Error, ranked};
use std::{
    pin::pin,
    sync::mpsc,
    task::{Context, Poll, Waker},
};

#[test]
fn errands_run_beside_each_other_with_nobody_signed_in() {
    let central = Central::new();
    let mut served = program(&central.endpoint(), &Memory::default());
    let (send, sent) = mpsc::channel::<Message>();
    let far = Far::new(move |message| send.send(message).unwrap());
    let errands = far.errands();
    let mut context = Context::from_waker(Waker::noop());
    let seasons = ranked::Request::Seasons { before: None };
    let mut first = pin!(errands.ranked_read(seasons));
    let mut second = pin!(errands.funding_read());
    assert!(first.as_mut().poll(&mut context).is_pending());
    assert!(second.as_mut().poll(&mut context).is_pending());
    {
        // Given up before it was answered: its answer is nobody's.
        let mut third = pin!(errands.funding_read());
        assert!(third.as_mut().poll(&mut context).is_pending());
    }
    let answers: Vec<_> = sent
        .try_iter()
        .map(|asked| at_once(served.hear(&asked)).unwrap())
        .collect();
    assert_eq!(answers.len(), 3);
    for answer in answers.iter().rev() {
        far.hear(answer);
    }
    // The stand-in knows neither question, and says so to each.
    assert!(matches!(
        first.poll(&mut context),
        Poll::Ready(Err(Error::Rejected))
    ));
    assert!(matches!(
        second.poll(&mut context),
        Poll::Ready(Err(Error::Rejected))
    ));
    assert!(served.lives() && far.lives());
    let asked = central.asked();
    assert_eq!(asked.len(), 3, "{asked:?}");

    let mut last = pin!(errands.funding_read());
    assert!(last.as_mut().poll(&mut context).is_pending());
    far.lose();
    assert!(matches!(
        last.poll(&mut context),
        Poll::Ready(Err(Error::Unavailable))
    ));
}
