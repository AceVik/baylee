//! A guest before they are in.

use super::{Desk, Left, inside, versions};
use crate::page::{Answered, NoAnswer, NotIn, Page, Standing};
use crate::{Code, Press};
use baylee_party_guest::{Inside, Outside, look, prove, typed};
use baylee_party_trust::JoinCode;
use baylee_party_wire::door::{self, Hello, Turned};
use baylee_protocol::names;
use std::net::SocketAddr;
use std::time::Duration;

const SECOND: Duration = Duration::from_secs(1);

pub(super) async fn knock(mut desk: Desk, address: String) -> Result<(), Left> {
    let Some(address) = typed(&address) else {
        desk.show(Page::NoAnswer(NoAnswer::Address));
        return desk.until(|_| false).await;
    };
    loop {
        desk.show(Page::Knocking);
        match desk.during(look(address)).await? {
            Ok(hello) => match at_the_door(&mut desk, address, &hello).await? {
                Ok(inside) => return inside::stay(desk, address, inside, None).await,
                Err(why) => desk.show(Page::NoAnswer(why)),
            },
            Err(why) => desk.show(Page::NoAnswer(no_answer(&why))),
        }
        desk.until(|press| *press == Press::Again).await?;
    }
}

fn no_answer(why: &Outside) -> NoAnswer {
    match why {
        Outside::Unreachable => NoAnswer::Nobody,
        _ => NoAnswer::NoParty,
    }
}

/// From the first answer until they are in, or nobody answers any more.
async fn at_the_door(
    desk: &mut Desk,
    address: SocketAddr,
    hello: &Hello,
) -> Result<Result<Inside, NoAnswer>, Left> {
    let mut page = answered(hello);
    loop {
        desk.show(Page::Answered(page.clone()));
        let waits = matches!(page.standing, Standing::Wait(_));
        let press = tokio::select! {
            press = desk.press() => Some(press?),
            () = tokio::time::sleep(SECOND), if waits => None,
        };
        let ask = match (press, page.standing) {
            (None, Standing::Wait(seconds @ 2..)) => {
                page.standing = Standing::Wait(seconds - 1);
                false
            }
            (None | Some(Press::Again), _) => true,
            (Some(Press::ComeIn { name, code }), Standing::Open) => {
                match come_in(desk, address, &mut page, &name, &code).await? {
                    Ok(inside) => return Ok(Ok(inside)),
                    Err(NotYet::Refused(why)) => page.refused = Some(why),
                    Err(NotYet::Now(standing)) => page.standing = standing,
                    Err(NotYet::Ask) => {}
                }
                page.standing == Standing::Open && page.refused.is_none()
            }
            (Some(_), _) => false,
        };
        if ask {
            match desk.during(look(address)).await? {
                Ok(hello) => page = answered(&hello),
                Err(why) => return Ok(Err(no_answer(&why))),
            }
        }
    }
}

enum NotYet {
    Refused(NotIn),
    /// The party changed meanwhile, to this.
    Now(Standing),
    /// It changed meanwhile, and did not say to what.
    Ask,
}

impl From<Outside> for NotYet {
    fn from(why: Outside) -> Self {
        match why {
            Outside::Closed(now) => Self::Now(closed(now)),
            Outside::Version(_) => Self::Now(Standing::Version),
            Outside::Turned(Turned::Closed) => Self::Ask,
            Outside::Code | Outside::Turned(Turned::Code) => Self::Refused(NotIn::Code),
            Outside::Turned(Turned::Name) => Self::Refused(NotIn::Name),
            Outside::Unreachable | Outside::NoParty | Outside::Unknown | Outside::NoSeat => {
                Self::Refused(NotIn::Lost)
            }
        }
    }
}

/// One try, with the page saying that it runs.
async fn come_in(
    desk: &mut Desk,
    address: SocketAddr,
    page: &mut Answered,
    name: &str,
    code: &Code,
) -> Result<Result<Inside, NotYet>, Left> {
    let Ok(name) = names::username(name.trim()) else {
        return Ok(Err(NotYet::Refused(NotIn::Name)));
    };
    let Some(code) = JoinCode::typed(&code.0) else {
        return Ok(Err(NotYet::Refused(NotIn::Digits)));
    };
    page.refused = None;
    page.checking = true;
    desk.show(Page::Answered(page.clone()));
    let ours = versions();
    let came = desk.during(prove(address, code, &name.shown, &ours));
    let came = came.await?;
    page.checking = false;
    Ok(came.map_err(NotYet::from))
}

fn answered(hello: &Hello) -> Answered {
    Answered {
        party: hello.name.clone(),
        host: hello.host.clone(),
        standing: standing(hello),
        checking: false,
        refused: None,
    }
}

fn standing(hello: &Hello) -> Standing {
    if hello.versions.same(&versions()) {
        closed(hello.standing)
    } else {
        Standing::Version
    }
}

const fn closed(standing: door::Standing) -> Standing {
    match standing {
        door::Standing::Open => Standing::Open,
        door::Standing::Locked => Standing::Locked,
        door::Standing::Full => Standing::Full,
        door::Standing::Wait(seconds) => Standing::Wait(seconds),
    }
}
