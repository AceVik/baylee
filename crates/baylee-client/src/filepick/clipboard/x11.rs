//! X11 owns a selection until the next copy. Serve only the explicit PNG export.
use x11rb::{
    CURRENT_TIME, NONE,
    connection::Connection,
    protocol::{
        Event,
        xproto::{
            Atom, AtomEnum, ConnectionExt, CreateWindowAux, EventMask, PropMode,
            SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, Window, WindowClass,
        },
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

struct Selection {
    x: RustConnection,
    window: Window,
    clipboard: Atom,
    png: Atom,
    targets: Atom,
}

fn open() -> Option<Selection> {
    let (x, index) = x11rb::connect(None).ok()?;
    let root = x.setup().roots.get(index)?.root;
    let window = x.generate_id().ok()?;
    x.create_window(
        0,
        window,
        root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::default(),
    )
    .ok()?
    .check()
    .ok()?;
    let atom = |name: &[u8]| Some(x.intern_atom(false, name).ok()?.reply().ok()?.atom);
    Some(Selection {
        clipboard: atom(b"CLIPBOARD")?,
        png: atom(b"image/png")?,
        targets: atom(b"TARGETS")?,
        x,
        window,
    })
}

pub(super) fn read() -> Option<Vec<u8>> {
    let Selection {
        x,
        window,
        clipboard,
        png,
        ..
    } = open()?;
    x.convert_selection(window, clipboard, png, png, CURRENT_TIME)
        .ok()?;
    x.flush().ok()?;
    for _ in 0..200 {
        if let Some(Event::SelectionNotify(e)) = x.poll_for_event().ok()? {
            if e.property != png {
                return None;
            }
            let data = x
                .get_property(true, window, png, png, 0, 10_000_000)
                .ok()?
                .reply()
                .ok()?;
            return (data.type_ == png && data.bytes_after == 0).then_some(data.value);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    None
}

pub(super) fn write(bytes: Vec<u8>) -> Option<()> {
    let Selection {
        x,
        window,
        clipboard,
        png,
        targets,
    } = open()?;
    x.set_selection_owner(window, clipboard, CURRENT_TIME)
        .ok()?
        .check()
        .ok()?;
    std::thread::Builder::new()
        .name("copied picture".into())
        .spawn(move || {
            while let Ok(event) = x.wait_for_event() {
                let Event::SelectionRequest(e) = event else {
                    break;
                };
                let ok = if e.target == targets {
                    x.change_property32(
                        PropMode::REPLACE,
                        e.requestor,
                        e.property,
                        AtomEnum::ATOM,
                        &[png, targets],
                    )
                    .is_ok()
                } else {
                    e.target == png
                        && x.change_property8(
                            PropMode::REPLACE,
                            e.requestor,
                            e.property,
                            png,
                            &bytes,
                        )
                        .is_ok()
                };
                let reply = SelectionNotifyEvent {
                    response_type: SELECTION_NOTIFY_EVENT,
                    sequence: 0,
                    time: e.time,
                    requestor: e.requestor,
                    selection: clipboard,
                    target: e.target,
                    property: if ok { e.property } else { NONE },
                };
                if x.send_event(false, e.requestor, EventMask::NO_EVENT, reply)
                    .is_err()
                    || x.flush().is_err()
                {
                    break;
                }
            }
        })
        .ok()?;
    Some(())
}
