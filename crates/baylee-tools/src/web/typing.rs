//! Typing into a page by finger, on a phone lying on its side.
//!
//! What a phone's keyboard and an input method do is made here over the
//! debugging protocol: touches, composed text, a word put in the place of
//! another. The game draws its fields itself, so what it understood is read where
//! it says so: from the page's own field when it is tapped again (the game writes
//! it anew), and from the report that is sent.
//!
//! Chromium raises no keyboard here. The page is told that one covers half of it,
//! and whether a real one would come is judged by the browsers' own rule: the
//! focus has to be given while the finger's event is handled ([`PHONE`]).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail, ensure};
use serde_json::json;

use super::drive::Drive;
use super::page::Server;
use super::visit::{PATIENCE, Visits, lies_on};

/// A phone on its side, in the page's pixels, and how many of the screen's each
/// of them is.
const SIZE: (u32, u32) = (844, 390);
const RATIO: f64 = 2.0;

/// What the keyboard leaves of the page's height: less than most do, so that a
/// field in the upper half has to move, too.
const LEFT: f64 = 150.0;

/// Notes which event was being handled when a field of the page's was given the
/// focus, and says that a keyboard is up as long as one has it.
const PHONE: &str = "(() => {
  const fields = ['baylee-text-input', 'baylee-text-area'];
  const typing = () => fields.includes(document.activeElement?.id);
  const focus = HTMLElement.prototype.focus;
  window.__raised = [];
  HTMLElement.prototype.focus = function (...how) {
    if (fields.includes(this.id)) window.__raised.push(window.event?.type ?? 'nothing');
    return focus.apply(this, how);
  };
  Object.defineProperty(window, 'visualViewport', { value: {
    offsetTop: 0, offsetLeft: 0, scale: 1,
    get width() { return innerWidth; },
    get height() { return typing() ? LEFT : innerHeight; },
    addEventListener() {}, removeEventListener() {},
  }});
})()";

/// Puts `words` in the place of the last `letters` characters, as a correction.
const CORRECT: &str = "(() => {
  const field = document.activeElement, end = field.value.length;
  field.setSelectionRange(end - letters, end);
  return document.execCommand('insertText', false, words);
})()";

/// Gives the field a paste of `words`, as the menu of a phone does.
const PASTE: &str = "(() => {
  const held = new DataTransfer();
  held.setData('text/plain', words);
  document.activeElement.dispatchEvent(new ClipboardEvent('paste',
    { clipboardData: held, bubbles: true, cancelable: true }));
  return true;
})()";

/// Types into the build. `limit` is for all of it.
pub(super) fn typing(
    root: &Path,
    dist: &Path,
    program: &Path,
    limit: Duration,
    shots: PathBuf,
) -> Result<()> {
    let began = Instant::now();
    let server = Server::start(root, dist)?;
    let drive = Drive::before(server, program, SIZE, RATIO, shots)?;
    let mut visits = Visits {
        drive,
        began,
        limit,
    };
    if let Err(error) = visits.a_phone_types() {
        let drive = &mut visits.drive;
        let picture = drive.order("shot failed").unwrap_or_default();
        bail!(
            "{error:#}\n  field: {:?}\n  complaints: {}\n  picture: {picture}",
            Field::of(drive),
            drive.order("complaints").unwrap_or_default(),
        );
    }
    println!("web type: ok after {:.0} s", began.elapsed().as_secs_f64());
    Ok(())
}

/// What the page says of its own fields.
#[derive(Debug, PartialEq, Eq)]
struct Field {
    /// The one with the focus: `input` for one line, `area` for many.
    id: Option<String>,
    text: String,
    /// The selection, in UTF-16.
    at: (u64, u64),
}

impl Field {
    fn of(drive: &mut Drive) -> Result<Self> {
        let said = drive.evaluate(
            "(() => { const it = document.activeElement;
              return [it?.id ?? '', it?.value ?? '', it?.selectionStart ?? 0, it?.selectionEnd ?? 0];
            })()",
        )?;
        let id = said[0].as_str().unwrap_or_default();
        Ok(Self {
            id: id.strip_prefix("baylee-text-").map(str::to_owned),
            text: said[1].as_str().unwrap_or_default().to_owned(),
            at: (
                said[2].as_u64().unwrap_or_default(),
                said[3].as_u64().unwrap_or_default(),
            ),
        })
    }
}

impl Visits {
    fn a_phone_types(&mut self) -> Result<()> {
        // A page that loads nothing, to say where reports go.
        let sink = self.drive.server().url("/sink");
        let settings = json!({ "report_url": sink, "lang": "en" }).to_string();
        self.obey(&["go keep"])?;
        self.drive.evaluate(&format!(
            "localStorage.setItem('baylee:client-settings', {})",
            json!(settings)
        ))?;
        let phone = json!({"source": PHONE.replace("LEFT", &LEFT.to_string())});
        self.obey(&[
            &format!("cdp Page.addScriptToEvaluateOnNewDocument {phone}"),
            &format!("phone {} {}", SIZE.0, SIZE.1),
            "go",
            // A phone is asked before it loads so much, and told once what to
            // expect.
            "sleep 1",
            "tap 236 232",
        ])?;
        let stage = self.drive.drawn(PATIENCE)?;
        ensure!(stage.starts_with("drawn"), "the page says {stage}");
        self.touch("421 248")?;
        self.touch("540 172")?;

        self.a_report_takes_it_all()?;
        self.a_search_takes_whole_texts()?;
        self.a_deck_is_searched_and_named()?;
        self.is_well()
    }

    /// The report form reads keys, and has lines.
    fn a_report_takes_it_all(&mut self) -> Result<()> {
        self.until("reach the lobby", |drive| lies_on(drive, "221 22"))?;
        self.obey(&["key F8", "sleep 1"])?;
        ensure!(self.field()?.id.is_none(), "a keyboard nobody asked for");
        self.tap_field("400 160", "area")?;
        self.tell("a tap raises the keyboard, and the field stands above it");

        // Kana, then the word an input method makes of them; an accent and an
        // emoji of five characters; a word the keyboard corrects.
        self.obey(&["compose にほ", "sleep 0.2", "compose にほん", "sleep 0.2"])?;
        self.obey(&["type 日本", "type é👩‍👩‍👧:teh"])?;
        let correction = (CORRECT.replace("letters", "3")).replace("words", "'the'");
        self.drive.evaluate(&correction)?;
        self.obey(&["key Enter", "type two"])?;
        self.drive
            .evaluate(&PASTE.replace("words", "'three\\nfour'"))?;
        let all = "日本é👩‍👩‍👧:the\ntwothree\nfour";
        self.holds(all, None)?;

        // The caret goes by the keys, takes a letter along, and is written over.
        self.obey(&["key Left", "sleep 0.2", "key Left shift", "sleep 0.2"])?;
        let end = u64::try_from(all.encode_utf16().count())?;
        self.holds(all, Some((end - 2, end - 1)))?;
        self.obey(&["type U"])?;
        let all = &all.replace("four", "foUr");
        self.holds(all, None)?;
        self.tell("composed, corrected and pasted words arrive, and Enter breaks a line");

        // Beside the field the keyboard goes; the words are the game's, and it
        // writes them into the page's field again.
        self.obey(&["tap 700 5", "sleep 0.5"])?;
        ensure!(self.field()?.id.is_none(), "the keyboard stays up");
        self.drive
            .evaluate("document.getElementById('baylee-text-area').value = ''")?;
        self.obey(&["key x"])?;
        let all = &all.replace("foUr", "foUxr");
        self.tap_field("400 160", "area")?;
        self.holds(all, None)?;
        self.tell("a tap beside puts the keyboard away, and the words stay");

        self.obey(&["key Enter ctrl", "sleep 1"])?;
        ensure!(
            self.field()?.id.is_none(),
            "the question keeps the keyboard"
        );
        self.obey(&["key Enter"])?;
        let report = self.until_some("send a report", |drive| {
            Ok(drive.server().reports().into_iter().next())
        })?;
        let sent = report["text"].as_str().context("a report without words")?;
        ensure!(sent == all, "sent was {sent:?}, typed {all:?}");
        self.obey(&["sleep 1", "key Escape", "sleep 1"])?;
        self.tell("the report says what was typed");
        Ok(())
    }

    /// The search among the decks reads whole texts from the page's field.
    fn a_search_takes_whole_texts(&mut self) -> Result<()> {
        self.touch("221 22")?;
        self.obey(&["sleep 2"])?;
        self.tap_field("260 165", "input")?;
        self.obey(&["compose ゔ", "sleep 0.2", "type Vic", "type t"])?;
        self.holds("Vict", None)?;
        self.obey(&["key Escape", "sleep 0.5"])?;
        ensure!(self.field()?.id.is_none(), "Escape keeps the keyboard");
        self.tap_field("260 165", "input")?;
        self.holds("Vict", None)?;
        // A finger that rests on a field wants what was copied elsewhere.
        let may = json!({"permissions": ["clipboardReadWrite", "clipboardSanitizedWrite"]});
        self.obey(&[&format!("cdp Browser.grantPermissions {may}")])?;
        self.drive
            .evaluate("navigator.clipboard.writeText('ory').then(() => true)")?;
        self.obey(&["tap 200 165 0.8"])?;
        self.holds("Victory", Some((7, 7)))?;
        // Another screen has a search of its own with the caret in it.
        self.obey(&["tap 654 138", "sleep 4"])?;
        ensure!(
            self.field()?.id.is_none(),
            "the keyboard goes along to another screen"
        );
        self.tell("a search takes them too, and leaving closes the keyboard");
        Ok(())
    }

    /// The builder has a search under a sheet, and a name that is written where
    /// it stands.
    fn a_deck_is_searched_and_named(&mut self) -> Result<()> {
        self.tap_field("150 84", "input")?;
        self.obey(&["type tarm"])?;
        self.holds("tarm", None)?;
        self.obey(&["tap 534 84", "sleep 1.5"])?;
        ensure!(
            self.field()?.id.is_none(),
            "the keyboard covers the sheet over its field"
        );
        self.obey(&["tap 421 358", "sleep 1", "tap 134 22", "sleep 1"])?;
        ensure!(self.field()?.id.is_none(), "the pen raises a keyboard");
        self.tap_field("180 22", "input")?;
        self.obey(&["type é2"])?;
        self.holds("Victoryé2", None)?;
        self.obey(&["key Enter", "sleep 1"])?;
        ensure!(self.field()?.id.is_none(), "Enter keeps the keyboard");
        self.tell("a sheet over a field closes it, and a deck takes a name");
        Ok(())
    }

    fn field(&mut self) -> Result<Field> {
        Field::of(&mut self.drive)
    }

    /// Taps a control once it stands at `place`.
    fn touch(&mut self, place: &str) -> Result<()> {
        self.until(&format!("find a control at {place}"), |drive| {
            lies_on(drive, place)
        })?;
        self.obey(&["sleep 1", &format!("tap {place}")])
    }

    /// Taps the field at `place`, which the page's own `id` types for. The
    /// focus has to come from the finger's event, and what was tapped has to
    /// stand in what the keyboard leaves.
    fn tap_field(&mut self, place: &str, id: &str) -> Result<()> {
        self.until(&format!("find a field at {place}"), |drive| {
            lies_on(drive, place)
        })?;
        self.drive.evaluate("window.__raised.length = 0")?;
        self.obey(&[&format!("tap {place}")])?;
        self.until("have the keyboard up", |drive| {
            Ok(Field::of(drive)?.id.as_deref() == Some(id))
        })?;
        let raised = self.drive.evaluate("window.__raised[0]")?;
        ensure!(raised == "touchend", "the focus came with {raised}");
        let y: f64 = place.split_once(' ').context("a place")?.1.parse()?;
        self.until("lift the field above the keyboard", |drive| {
            let up = drive.evaluate(
                "new DOMMatrix(getComputedStyle(document.querySelector('canvas')).transform).m42",
            )?;
            let y = y + up.as_f64().unwrap_or_default();
            Ok((0.0..LEFT).contains(&y))
        })
    }

    /// Waits until the page's field and the game agree on `text`: the game
    /// writes back what it made of the keys once nothing more comes.
    fn holds(&mut self, text: &str, at: Option<(u64, u64)>) -> Result<()> {
        self.obey(&["sleep 0.5"])?;
        self.until(&format!("hold {text:?}"), |drive| {
            let field = Field::of(drive)?;
            Ok(field.text == text && at.is_none_or(|at| field.at == at))
        })
    }
}
