//! Wrapping changes the view, never a line number or a search offset.

use super::{Language, Source, Token, highlight};
use std::ops::Range;

/// One strip of a line, in the same units as the available width.
#[derive(Clone, Debug)]
pub struct Row {
    /// Source line, counted from zero.
    pub line: usize,
    /// Position along a long line.
    pub column: usize,
    bytes: Range<usize>,
}

/// A coloured run cut at a row or a search boundary.
pub struct Piece<'a> {
    /// Exactly as received.
    pub text: &'a str,
    /// Syntax.
    pub ink: Token,
    /// Whether this belongs to a hit, and if so whether it is the current one.
    pub hit: Option<bool>,
}

/// A bounded copy and its display index. No scan of the document on scroll.
pub struct Book {
    text: String,
    source: Source,
    strips: Vec<Row>,
    rows: Vec<usize>,
    wrapped: bool,
    across: usize,
    columns: usize,
    hits: Vec<usize>,
    length: usize,
    current: usize,
    cut: bool,
}

impl Book {
    /// Measure once. A change of width builds another book.
    pub fn new(
        lang: Language,
        text: &str,
        wrap: bool,
        width: f32,
        advance: impl Fn(char) -> f32,
    ) -> Self {
        let source = highlight(lang, text);
        let mut strips = Vec::new();
        for (line, entry) in source.lines.iter().enumerate() {
            let (mut from, mut used, mut column) = (entry.start, 0.0, 0);
            for (offset, ch) in text[entry.start..entry.end].char_indices() {
                let at = entry.start + offset;
                let size = advance(ch);
                if used + size > width && at > from {
                    strips.push(Row {
                        line,
                        column,
                        bytes: from..at,
                    });
                    column += 1;
                    from = at;
                    used = 0.0;
                }
                used += size;
            }
            strips.push(Row {
                line,
                column,
                bytes: from..entry.end,
            });
        }
        let mut book = Self {
            cut: source.end < text.len(),
            text: text[..source.end].to_owned(),
            source,
            columns: strips.iter().map(|r| r.column).max().unwrap_or(0),
            strips,
            rows: Vec::new(),
            wrapped: wrap,
            across: 0,
            hits: Vec::new(),
            length: 0,
            current: 0,
        };
        book.index();
        book
    }

    fn index(&mut self) {
        self.rows.clear();
        let mut hide_until = 0;
        for (i, row) in self.strips.iter().enumerate() {
            if row.line < hide_until || (!self.wrapped && row.column > 0) {
                continue;
            }
            self.rows.push(i);
            let line = &self.source.lines[row.line];
            if line.closed {
                hide_until = line.fold.unwrap_or(row.line) + 1;
            }
        }
    }

    /// The complete displayed source, including line endings.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the source went past a limit.
    pub fn cut(&self) -> bool {
        self.cut
    }

    /// One original line, without the line ending.
    pub fn line(&self, n: usize) -> Option<&str> {
        let line = self.source.lines.get(n)?;
        self.text.get(line.start..line.end)
    }

    /// Number of displayed rows after wrapping and folding.
    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Rows intersecting the window, including partially visible ones.
    pub fn visible(&self, offset: f32, pitch: f32, height: f32) -> Range<usize> {
        let start = (offset / pitch).floor() as usize;
        let end = ((offset + height) / pitch).ceil() as usize;
        start.min(self.height())..end.min(self.height())
    }

    /// One visible strip. Shorter lines stay in place as one reads across.
    pub fn row(&self, n: usize) -> Option<&Row> {
        let first = *self.rows.get(n)?;
        let strip = self.strips.get(first)?;
        self.strips
            .get(first.saturating_add(self.across))
            .filter(|s| s.line == strip.line)
            .or(Some(strip))
    }

    /// Whether the line can fold, and if so whether it is folded.
    pub fn folded(&self, n: usize) -> Option<bool> {
        let line = self.source.lines.get(n)?;
        line.fold.map(|_| line.closed)
    }

    /// Toggle an object or array and keep its nested folds.
    pub fn fold(&mut self, n: usize) {
        if self.folded(n).is_some() {
            self.source.lines[n].closed ^= true;
            self.index();
        }
    }

    /// Whether long lines continue underneath.
    pub fn wraps(&self) -> bool {
        self.wrapped
    }

    /// Toggle wrapping and return the new location of the top row.
    pub fn wrap(&mut self, top: usize) -> usize {
        let byte = self.row(top).map_or(0, |row| row.bytes.start);
        self.wrapped ^= true;
        self.across = 0;
        self.index();
        self.locate(byte)
    }

    /// How far one can read across, in strips.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// There is more of this line to the right.
    pub fn continues(&self, strip: &Row) -> bool {
        !self.wrapped
            && self
                .source
                .lines
                .get(strip.line)
                .is_some_and(|line| strip.bytes.end < line.end)
    }

    /// Move one width along unwrapped lines.
    pub fn pan(&mut self, right: bool) {
        if !self.wrapped {
            self.across = if right {
                (self.across + 1).min(self.columns())
            } else {
                self.across.saturating_sub(1)
            };
        }
    }

    /// Search the original lines, including folded text.
    pub fn search(&mut self, needle: &str) -> Option<usize> {
        self.hits.clear();
        self.current = 0;
        self.length = needle.len();
        if !needle.is_empty() {
            self.hits
                .extend(self.text.match_indices(needle).map(|(i, _)| i));
        }
        self.reveal()
    }

    /// Current hit (from one) and total.
    pub fn count(&self) -> (usize, usize) {
        ((self.current + 1).min(self.hits.len()), self.hits.len())
    }

    /// Step with wraparound and return the row to bring into view.
    pub fn step(&mut self, back: bool) -> Option<usize> {
        let n = self.hits.len();
        if n == 0 {
            return None;
        }
        self.current = (self.current + if back { n - 1 } else { 1 }) % n;
        self.reveal()
    }

    fn locate(&mut self, byte: usize) -> usize {
        if !self.wrapped {
            let i = self.strips.partition_point(|s| s.bytes.start <= byte);
            self.across = self.strips.get(i.saturating_sub(1)).map_or(0, |s| s.column);
        }
        self.rows
            .partition_point(|&i| self.strips[i].bytes.start <= byte)
            .saturating_sub(1)
    }

    fn reveal(&mut self) -> Option<usize> {
        let byte = *self.hits.get(self.current)?;
        let mut changed = false;
        for i in 0..self.source.lines.len() {
            let line = &self.source.lines[i];
            if line.start > byte {
                break;
            }
            if line.closed
                && line
                    .fold
                    .is_some_and(|end| byte <= self.source.lines[end].end)
            {
                self.source.lines[i].closed = false;
                changed = true;
            }
        }
        if changed {
            self.index();
        }
        Some(self.locate(byte))
    }

    /// Split just the visible strip at token boundaries and hits.
    pub fn pieces(&self, row: &Row) -> Vec<Piece<'_>> {
        let mut result = Vec::new();
        let mut at = row.bytes.start;
        let mut span = self.source.spans.partition_point(|s| s.end <= at);
        let mut hit = self.hits.partition_point(|&i| i + self.length <= at);
        while at < row.bytes.end {
            let Some(run) = self.source.spans.get(span) else {
                break;
            };
            let mut end = row.bytes.end.min(run.end);
            let mut marked = None;
            if let Some(&start) = self.hits.get(hit) {
                if at < start {
                    end = end.min(start);
                } else {
                    marked = Some(hit == self.current);
                    end = end.min(start + self.length);
                    if end == start + self.length {
                        hit += 1;
                    }
                }
            }
            let Some(text) = self.text.get(at..end) else {
                break;
            };
            result.push(Piece {
                text,
                ink: run.token,
                hit: marked,
            });
            at = end;
            if end == run.end {
                span += 1;
            }
        }
        result
    }
}
