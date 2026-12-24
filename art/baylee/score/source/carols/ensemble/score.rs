//! The arrangement as it is written: sections, parts, notes, slurs, dynamics, guitar shapes.
//!
//! `<name>.arr`, line by line (`#` starts a comment, a line that starts with a blank goes on):
//!
//!   shape G 3 2 0 0 0 3            guitar frets, low string to high, `x` not played
//!   pat rock = b:2 3 2 {1 2}:2 3   a picking pattern: b lowest string of the shape, a the next,
//!                                  1..6 strings, {..} together, v and ^ strums down and up
//!   part violin violin gain=0 pan=-0.3 depth=0.3
//!   section verse1 upm=264 pickup=0 lead=violin slow=132-144:1.5
//!   chords: G:24 D7:12             what sounds; the checker holds the notes against it
//!   violin: !mp ( d5:3 e5:1 d5:2 ) b4:6 | ...
//!
//! A note keeps the last length when it names none; `|` must fall on a bar; `( )` is a slur;
//! `!mp` a dynamic, `!<` a swell to the next dynamic; `.` short, `>` accent, `'` a breath after,
//! `~` in front of a chord rolls it; `g/d5` a grace note; `x3[ .. ]` repeats; `x` a stroke of
//! percussion, `X` a strong one; `-` ties the last note on; `!-20` a dynamic in dB; `@G` takes a guitar shape, `%rock` plays a pattern.
use std::collections::BTreeMap;

pub struct Part {
    pub name: String,
    pub instrument: String,
    pub opts: BTreeMap<String, f64>,
}

impl Part {
    pub fn opt(&self, key: &str, or: f64) -> f64 {
        self.opts.get(key).copied().unwrap_or(or)
    }
}

#[derive(Clone, Debug)]
pub struct Note {
    /// Units from the start of the piece.
    pub at: f64,
    pub len: f64,
    /// MIDI pitch, or the stroke of percussion (0 plain, 1 strong).
    pub pitch: i32,
    /// Guitar string 1..6, else 0.
    pub string: u8,
    pub slur_in: bool,
    pub slur_out: bool,
    pub short: bool,
    pub breath: bool,
    pub grace: bool,
    /// dB on top of the dynamic.
    pub accent: f64,
    /// Seconds after the beat: a roll or a strum.
    pub late: f64,
}

#[derive(Default)]
pub struct Line {
    pub notes: Vec<Note>,
    /// (unit, dB, swell on to the next mark)
    pub dynamics: Vec<(f64, f64, bool)>,
    /// Guitar: (unit, shape's pitches by string 1..6).
    pub shapes: Vec<(f64, [Option<i32>; 6])>,
}

impl Line {
    pub fn level(&self, at: f64) -> f64 {
        let Some(i) = self.dynamics.iter().rposition(|d| d.0 <= at + 1e-6) else { return self.dynamics.first().map_or(-6.0, |d| d.1) };
        let (u, v, swell) = self.dynamics[i];
        match self.dynamics.get(i + 1) {
            Some(next) if swell && next.0 > u => v + (next.1 - v) * (at - u) / (next.0 - u),
            _ => v,
        }
    }
}

pub struct Section {
    pub name: String,
    pub at: f64,
    pub len: f64,
    pub pickup: f64,
    pub upm: f64,
    pub lead: String,
    /// Where in the tune the section begins, units.
    pub from: f64,
    /// (from, to, how much slower at `to`), units from the section's start.
    pub slow: Vec<(f64, f64, f64)>,
    pub chords: Vec<(f64, f64, String)>,
}

pub struct Score {
    pub title: String,
    pub bar: f64,
    pub beat: f64,
    pub tune: String,
    pub parts: Vec<Part>,
    pub lines: BTreeMap<String, Line>,
    pub sections: Vec<Section>,
}

pub fn dynamic(name: &str) -> Option<f64> {
    Some(match name {
        "pp" => -13.0,
        "p" => -9.0,
        "mp" => -6.0,
        "mf" => -3.0,
        "f" => 0.0,
        "ff" => 2.5,
        _ => return None,
    })
}

pub fn pitch(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    let pc = match b.first()? {
        b'c' => 0,
        b'd' => 2,
        b'e' => 4,
        b'f' => 5,
        b'g' => 7,
        b'a' => 9,
        b'b' => 11,
        _ => return None,
    };
    let (acc, rest) = match b.get(1)? {
        b'#' => (1, &s[2..]),
        b'b' => (-1, &s[2..]),
        _ => (0, &s[1..]),
    };
    Some(pc + acc + 12 * (rest.parse::<i32>().ok()? + 1))
}

/// Pitch classes of a chord name: root, third, fifth, and what is added.
pub fn chord(name: &str) -> Vec<i32> {
    let name = name.split('/').next().unwrap();
    let cut = if name.len() > 1 && matches!(name.as_bytes()[1], b'#' | b'b') { 2 } else { 1 };
    let root = pitch(&format!("{}4", name[..cut].to_lowercase())).unwrap_or_else(|| panic!("chord {name}")) % 12;
    let tones: &[i32] = match &name[cut..] {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "dim" => &[0, 3, 6],
        "dim7" => &[0, 3, 6, 9],
        "m7b5" => &[0, 3, 6, 10],
        "sus4" => &[0, 5, 7],
        "7sus4" => &[0, 5, 7, 10],
        "sus2" => &[0, 2, 7],
        "add9" => &[0, 2, 4, 7],
        "madd9" => &[0, 2, 3, 7],
        "9" => &[0, 2, 4, 7, 10],
        "5" => &[0, 7],
        "aug" => &[0, 4, 8],
        other => panic!("chord ending {other} in {name}"),
    };
    tones.iter().map(|t| (root + t) % 12).collect()
}

const OPEN: [i32; 6] = [40, 45, 50, 55, 59, 64];

struct Reader<'a> {
    line: &'a mut Line,
    shapes: &'a BTreeMap<String, [Option<i32>; 6]>,
    pats: &'a BTreeMap<String, String>,
    base: f64,
    pickup: f64,
    bar: f64,
    /// The section's length: its last bar may be an unfinished one.
    end: f64,
    at: f64,
    len: f64,
    shape: Option<[Option<i32>; 6]>,
    slur: bool,
    grace: Vec<i32>,
    place: String,
}

impl Reader<'_> {
    fn push(&mut self, pitch: i32, string: u8, at: f64, len: f64, marks: &str, late: f64, extra: f64) {
        self.line.notes.push(Note {
            at: self.base + at,
            len,
            pitch,
            string,
            slur_in: false,
            slur_out: false,
            short: marks.contains('.'),
            breath: marks.contains('\''),
            grace: false,
            accent: if marks.contains('>') { 3.0 } else { 0.0 } + extra,
            late,
        });
    }

    fn string_pitch(&self, s: u8) -> Option<i32> {
        self.shape.unwrap_or_else(|| panic!("{}: no guitar shape", self.place))[6 - s as usize]
    }

    fn read(&mut self, text: &str) {
        let toks = split(text);
        let mut i = 0;
        while i < toks.len() {
            let tok = toks[i].as_str();
            i += 1;
            if let Some(n) = tok.strip_prefix('x').and_then(|t| t.strip_suffix('[')).and_then(|n| n.parse::<usize>().ok()) {
                let (mut depth, start) = (1, i);
                while depth > 0 {
                    match toks.get(i).unwrap_or_else(|| panic!("{}: `[` never closed", self.place)).as_str() {
                        "]" => depth -= 1,
                        t if t.ends_with('[') => depth += 1,
                        _ => {}
                    }
                    i += 1;
                }
                let inner = toks[start..i - 1].join(" ");
                for _ in 0..n {
                    self.read(&inner);
                }
                continue;
            }
            self.token(tok);
        }
    }

    fn token(&mut self, tok: &str) {
        match tok {
            "|" => {
                let r = (self.at - self.pickup).rem_euclid(self.bar);
                assert!(r < 1e-6 || self.bar - r < 1e-6 || (self.at - self.end).abs() < 1e-6, "{}: bar line at unit {} (off by {r})", self.place, self.at);
                return;
            }
            "(" => {
                self.slur = true;
                if let Some(n) = self.line.notes.last_mut() {
                    n.slur_out = false;
                }
                self.line.notes.push(Note { at: -1.0, len: 0.0, pitch: 0, string: 0, slur_in: false, slur_out: false, short: false, breath: false, grace: false, accent: 0.0, late: 0.0 });
                return;
            }
            ")" => {
                self.slur = false;
                if let Some(n) = self.line.notes.last_mut() {
                    n.slur_out = false;
                }
                return;
            }
            _ => {}
        }
        if let Some(d) = tok.strip_prefix('!') {
            let at = self.base + self.at;
            if d == "<" || d == ">" {
                let v = self.line.level(at);
                self.line.dynamics.push((at, v, true));
            } else {
                let v = dynamic(d).or_else(|| d.parse().ok()).unwrap_or_else(|| panic!("{}: dynamic {d}", self.place));
                self.line.dynamics.push((at, v, false));
            }
            return;
        }
        if let Some(name) = tok.strip_prefix('@') {
            let s = *self.shapes.get(name).unwrap_or_else(|| panic!("{}: no shape {name}", self.place));
            self.shape = Some(s);
            self.line.shapes.push((self.base + self.at, s));
            return;
        }
        if let Some(name) = tok.strip_prefix('%') {
            let p = self.pats.get(name).unwrap_or_else(|| panic!("{}: no pattern {name}", self.place)).clone();
            self.read(&p);
            return;
        }
        if let Some(g) = tok.strip_prefix("g/") {
            self.grace.push(pitch(g).unwrap_or_else(|| panic!("{}: grace {g}", self.place)));
            return;
        }
        let (mut head, tail) = tok.split_once(':').unwrap_or((tok, ""));
        let mut marks = String::new();
        let num: String = tail.chars().filter(|c| c.is_ascii_digit()).collect();
        // A length may be a half: `3/2`.
        if let Some((a, b)) = tail.split_once('/') {
            let b: String = b.chars().filter(|c| c.is_ascii_digit()).collect();
            self.len = a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap();
        } else if !num.is_empty() {
            self.len = num.parse().unwrap();
        }
        marks.extend(tail.chars().filter(|c| ".>'".contains(*c)));
        while let Some(c) = head.chars().last().filter(|c| ".>'".contains(*c)) {
            marks.push(c);
            head = &head[..head.len() - 1];
        }
        let (at, len) = (self.at, self.len);
        self.at += len;
        let rolled = head.starts_with('~');
        let head = head.trim_start_matches('~');
        match head {
            "r" => return,
            // A tie: the part's last note goes on, over a bar line or into the next section.
            "-" => {
                let now = self.base + at;
                let n = self.line.notes.iter_mut().rev().find(|n| n.at >= 0.0).unwrap_or_else(|| panic!("{}: nothing to tie", self.place));
                assert!((n.at + n.len - now).abs() < 1e-6, "{}: a tie after a rest", self.place);
                n.len += len;
                return;
            }
            "x" => return self.push(0, 0, at, len, &marks, 0.0, 0.0),
            "X" => return self.push(1, 0, at, len, &marks, 0.0, 0.0),
            "v" | "^" => {
                let shape = self.shape.unwrap_or_else(|| panic!("{}: no guitar shape", self.place));
                let mut strings: Vec<u8> = (1..=6u8).rev().filter(|s| shape[6 - *s as usize].is_some()).collect();
                if head == "^" {
                    strings.reverse();
                    strings.truncate(4);
                }
                let gap = if head == "v" { 0.017 } else { 0.011 };
                for (k, s) in strings.iter().enumerate() {
                    let p = shape[6 - *s as usize].unwrap();
                    self.push(p, *s, at, len, &marks, k as f64 * gap, if head == "^" { -2.5 } else { 0.0 } - 0.5 * k as f64);
                }
                return;
            }
            _ => {}
        }
        let words: Vec<String> = head.trim_matches(['<', '>', '{', '}']).split_whitespace().map(String::from).collect();
        let count = words.len();
        for (k, w) in words.iter().enumerate() {
            let late = if rolled { k as f64 * 0.045 } else { k as f64 * 0.004 };
            let many = if count > 1 { -10.0 * (count as f64).log10() * 0.6 } else { 0.0 };
            if let Some(p) = pitch(w) {
                let here = self.base + at;
                let mut join = false;
                if self.slur && count == 1 {
                    if let Some(n) = self.line.notes.last_mut() {
                        join = n.at >= 0.0 && (n.at + n.len - here).abs() < 1e-6;
                        n.slur_out |= join;
                    }
                }
                for (gi, g) in std::mem::take(&mut self.grace).into_iter().rev().enumerate() {
                    self.push(g, 0, at, 0.0, "", -0.085 * (gi as f64 + 1.0), -3.0);
                    self.line.notes.last_mut().unwrap().grace = true;
                }
                self.push(p, 0, at, len, &marks, late, many);
                self.line.notes.last_mut().unwrap().slur_in = join;
            } else {
                let shape = self.shape.unwrap_or_else(|| panic!("{}: `{w}` is no note and there is no guitar shape", self.place));
                let mut low = (1..=6u8).rev().filter(|s| shape[6 - *s as usize].is_some());
                let s: u8 = match w.as_str() {
                    "b" => low.next().unwrap(),
                    "a" => low.nth(1).unwrap(),
                    n => n.parse().unwrap_or_else(|_| panic!("{}: `{w}`", self.place)),
                };
                if let Some(p) = self.string_pitch(s) {
                    self.push(p, s, at, len, &marks, late, many + if matches!(w.as_str(), "b" | "a") { 1.5 } else { 0.0 });
                }
            }
        }
    }
}

/// Words, with what stands in `<>` or `{}` kept together with its length.
fn split(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let (mut cur, mut deep) = (String::new(), false);
    for c in text.chars() {
        // `>` closes only an open bracket; else it is an accent.
        match c {
            '<' | '{' if !cur.starts_with('!') => deep = true,
            '>' | '}' if deep => deep = false,
            _ => {}
        }
        if c.is_whitespace() && !deep {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn read(path: &std::path::Path) -> Score {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let mut whole: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = if raw.trim_start().starts_with('#') { "" } else { raw.split(" # ").next().unwrap() }.trim_end();
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(' ') {
            let last = whole.last_mut().expect("nothing to go on with");
            last.push(' ');
            last.push_str(line.trim());
        } else {
            whole.push(line.to_string());
        }
    }
    let mut score = Score { title: String::new(), bar: 4.0, beat: 1.0, tune: String::new(), parts: vec![], lines: BTreeMap::new(), sections: vec![] };
    let mut shapes = BTreeMap::new();
    let mut pats = BTreeMap::new();
    let mut end = 0.0;
    for line in &whole {
        let mut words = line.split_whitespace();
        match words.next().unwrap() {
            "shape" => {
                let name = words.next().unwrap().to_string();
                let frets: Vec<Option<i32>> = words.map(|f| f.parse().ok()).collect();
                assert_eq!(frets.len(), 6, "shape {name}");
                let held: Vec<i32> = frets.iter().flatten().copied().filter(|f| *f > 0).collect();
                if let (Some(a), Some(b)) = (held.iter().min(), held.iter().max()) {
                    assert!(b - a <= 3, "shape {name}: {} frets apart, no hand holds that", b - a);
                }
                let mut s = [None; 6];
                for k in 0..6 {
                    s[k] = frets[k].map(|f| OPEN[k] + f);
                }
                shapes.insert(name, s);
            }
            "pat" => {
                let (name, body) = line[4..].split_once('=').expect("pat name = ...");
                pats.insert(name.trim().to_string(), body.trim().to_string());
            }
            "part" => {
                let name = words.next().unwrap().to_string();
                let instrument = words.next().unwrap().to_string();
                let opts = words.map(|w| w.split_once('=').unwrap()).map(|(k, v)| (k.to_string(), v.parse().unwrap())).collect();
                score.lines.insert(name.clone(), Line::default());
                score.parts.push(Part { name, instrument, opts });
            }
            "section" => {
                let mut s = Section { name: words.next().unwrap().to_string(), at: end, len: 0.0, pickup: 0.0, upm: 0.0, lead: String::new(), from: 0.0, slow: vec![], chords: vec![] };
                for w in words {
                    let (k, v) = w.split_once('=').unwrap();
                    match k {
                        "upm" => s.upm = v.parse().unwrap(),
                        "pickup" => s.pickup = v.parse().unwrap(),
                        "from" => s.from = v.parse().unwrap(),
                        "lead" => s.lead = v.to_string(),
                        "slow" => {
                            for one in v.split(',') {
                                let (span, by) = one.split_once(':').unwrap();
                                let (a, b) = span.split_once('-').unwrap();
                                s.slow.push((a.parse().unwrap(), b.parse().unwrap(), by.parse().unwrap()));
                            }
                        }
                        _ => panic!("section {k}"),
                    }
                }
                score.sections.push(s);
            }
            _ => {
                let (key, body) = line.split_once(':').unwrap_or_else(|| panic!("line: {line}"));
                let body = body.trim();
                match key {
                    "title" => score.title = body.to_string(),
                    "tune" => score.tune = body.to_string(),
                    "bar" => score.bar = body.parse().unwrap(),
                    "beat" => score.beat = body.parse().unwrap(),
                    "chords" => {
                        let s = score.sections.last_mut().unwrap();
                        let mut at = s.at;
                        for tok in body.split_whitespace().filter(|t| *t != "|") {
                            let (name, len) = tok.split_once(':').unwrap_or_else(|| panic!("chord {tok}"));
                            let len: f64 = len.parse().unwrap();
                            chord(name);
                            s.chords.push((at, len, name.to_string()));
                            at += len;
                        }
                        s.len = at - s.at;
                        end = at;
                    }
                    part => {
                        let s = score.sections.last().expect("a part outside a section");
                        assert!(s.len > 0.0, "{}: chords come first", s.name);
                        let place = format!("{} / {part}", s.name);
                        let line = score.lines.get_mut(part).unwrap_or_else(|| panic!("{place}: no such part"));
                        let mut r = Reader { line, shapes: &shapes, pats: &pats, base: s.at, pickup: s.pickup, bar: score.bar, end: s.len, at: 0.0, len: 1.0, shape: None, slur: false, grace: vec![], place };
                        r.read(body);
                        let (got, place) = (r.at, r.place.clone());
                        assert!((got - s.len).abs() < 1e-6, "{place}: {got} units, the section has {}", s.len);
                    }
                }
            }
        }
    }
    for line in score.lines.values_mut() {
        line.notes.retain(|n| n.at >= 0.0);
    }
    score
}

/// Seconds at every unit: tempo of the section, a breath of give and take over each phrase, and
/// what `slow` asks for.
pub struct Clock {
    at: Vec<f64>,
}

impl Clock {
    pub fn new(score: &Score) -> Self {
        let mut at = vec![0.0f64];
        for s in &score.sections {
            let phrase = score.bar * 4.0;
            for u in 0..(s.len * 4.0).round() as usize {
                let x = (u as f64 + 0.5) / 4.0;
                let mut d = 60.0 / s.upm / 4.0;
                let p = ((x - s.pickup).rem_euclid(phrase)) / phrase;
                d *= 1.012 - 0.03 * (p * std::f64::consts::PI).sin();
                for (a, b, by) in &s.slow {
                    if x > *a && x < *b {
                        d *= 1.0 + (by - 1.0) * ((x - a) / (b - a)).powf(1.4);
                    }
                }
                at.push(at.last().unwrap() + d);
            }
        }
        Clock { at }
    }
    pub fn time(&self, unit: f64) -> f64 {
        let q = (unit * 4.0).max(0.0);
        let i = q.floor() as usize;
        let last = self.at.len() - 1;
        if i >= last {
            return self.at[last] + (q - last as f64) * (self.at[last] - self.at[last - 1]);
        }
        self.at[i] + (q - i as f64) * (self.at[i + 1] - self.at[i])
    }
    pub fn unit(&self, time: f64) -> f64 {
        let i = self.at.partition_point(|t| *t <= time).clamp(1, self.at.len() - 1);
        (i as f64 - 1.0 + ((time - self.at[i - 1]) / (self.at[i] - self.at[i - 1])).clamp(0.0, 1.0)) / 4.0
    }
    pub fn end(&self) -> f64 {
        *self.at.last().unwrap()
    }
}
