//! The list of captures in a session folder: `index.tsv`.
//!
//! Format: tab-separated text, one line per capture, first line is the header.
//! Inside a field, backslash, tab, line feed and carriage return are written as
//! `\\`, `\t`, `\n`, `\r`. Any spreadsheet or text tool can read it.
//!
//! Pattern: Data Mapper – maps the entries to and from the lines of the list.

use crate::error::{CaptureError, ErrorCode, Result};
use crate::screen_path::ScreenPath;
use fs_core_time::Utc;

/// File name of the list inside the session folder.
pub const INDEX_FILE: &str = "index.tsv";

/// The most bytes of `index.tsv` that are read (a list of tens of thousands of captures is far below it). A larger file is
/// refused as `BadIndex`, so a damaged or hostile list cannot fill the memory of the always-on service.
pub const INDEX_MAX_BYTES: u64 = 16 * 1024 * 1024;

/// Reads the list file of `dir`: `None` when there is none, `BadIndex` when it is larger than `INDEX_MAX_BYTES`.
///
/// # Errors
///
/// `Io` when the file cannot be read (a real I/O error stays `Io`); `BadIndex` when it is a link, a pipe, too large or not text.
pub(crate) fn read_index_text(dir: &std::path::Path) -> Result<Option<String>> {
    use std::io::Read as _;
    // A link or a pipe under the name `index.tsv` is no list: the open does not follow a link and does not block on a pipe,
    // and the OPEN file must be a plain file (the same rule as for the pictures).
    let file = match crate::no_follow::open_no_follow(&dir.join(INDEX_FILE)) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) if is_link_refusal(&e) => {
            return Err(CaptureError::new(
                ErrorCode::BadIndex,
                format!("{INDEX_FILE} is a link, not a plain file"),
            ))
        }
        Err(e) => return Err(e.into()),
    };
    if !file.metadata()?.is_file() {
        return Err(CaptureError::new(
            ErrorCode::BadIndex,
            format!("{INDEX_FILE} is not a plain file"),
        ));
    }
    let mut text = String::new();
    match file.take(INDEX_MAX_BYTES + 1).read_to_string(&mut text) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            return Err(CaptureError::new(
                ErrorCode::BadIndex,
                format!("{INDEX_FILE} is not text: {e}"),
            ))
        }
        Err(e) => return Err(e.into()),
    }
    if text.len() as u64 > INDEX_MAX_BYTES {
        return Err(CaptureError::new(
            ErrorCode::BadIndex,
            format!("{INDEX_FILE} is larger than {INDEX_MAX_BYTES} bytes"),
        ));
    }
    Ok(Some(text))
}

/// Unix: `O_NOFOLLOW` on a link answers `ELOOP`; Windows opens the link itself and the plain-file check refuses it.
fn is_link_refusal(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        e.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error())
    }
    #[cfg(not(unix))]
    {
        let _ = e;
        false
    }
}

/// Header before the screen path existed: still read, never written.
const HEADER_V1: &str = "nr\ttime_utc\tkind\ttitle\tapp\twidth\theight\tfile";
const HEADER: &str = "nr\ttime_utc\tkind\ttitle\tapp\twidth\theight\tfile\tpath";

/// What was captured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A whole screen.
    Screen,
    /// One window.
    Window,
}

impl Kind {
    /// `screen` or `window`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Screen => "screen",
            Kind::Window => "window",
        }
    }
}

/// One line of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Running number, starts at 1.
    pub nr: u32,
    /// Time of the capture (UTC).
    pub time: Utc,
    /// Screen or window.
    pub kind: Kind,
    /// Window title or screen name.
    pub title: String,
    /// Program name (windows only, else empty).
    pub app_name: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// PNG file name inside the session folder.
    pub file: String,
    /// How the screen came to be (for example `Help > About`); optional.
    pub path: Option<ScreenPath>,
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            c => o.push(c),
        }
    }
    o
}

fn unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            Some('t') => o.push('\t'),
            Some('n') => o.push('\n'),
            Some('r') => o.push('\r'),
            Some(other) => o.push(other),
            None => o.push('\\'),
        }
    }
    o
}

/// Writes the whole list as text.
///
/// # Errors
///
/// `BadIndex` when the instant of an entry has no text a list can hold (no calendar year 0-9999): nothing is written, so a list that
/// is on disk stays readable and no capture of the person disappears with one bad entry.
#[allow(clippy::format_push_string)] // moved code, unchanged
pub fn format_index(entries: &[Entry]) -> Result<String> {
    let mut out = String::from(HEADER);
    out.push('\n');
    for e in entries {
        let time = e.time.to_rfc3339().ok_or_else(|| {
            CaptureError::new(
                ErrorCode::BadIndex,
                format!("capture {}: the time has no text a list can hold", e.nr),
            )
        })?;
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            e.nr,
            time,
            e.kind.as_str(),
            escape(&e.title),
            escape(&e.app_name),
            e.width,
            e.height,
            e.file,
            e.path
                .as_ref()
                .map_or_else(String::new, |p| escape(&p.written()))
        ));
    }
    Ok(out)
}

fn bad(line_no: usize, why: &str) -> CaptureError {
    CaptureError::new(ErrorCode::BadIndex, format!("line {line_no}: {why}"))
}

/// The instant of an index line: the canonical text of `Utc` (`2026-11-23T10:15:00.000Z`), or a whole-second text of an index written
/// before (`2026-11-23T10:15:00Z`). Anything else is not an instant.
fn parse_time(s: &str) -> Option<Utc> {
    crate::clock::parse_instant(s)
}

/// Reads the list back. Damaged lines are an error, not silently skipped.
///
/// # Errors
///
/// `BadIndex` when the header or a line is damaged.
pub fn parse_index(text: &str) -> Result<Vec<Entry>> {
    let mut lines = text.lines();
    let fields = match lines.next() {
        Some(HEADER) => 9,
        Some(HEADER_V1) => 8,
        _ => return Err(bad(1, "missing or wrong header")),
    };
    let mut out = Vec::new();
    for (i, line) in lines.enumerate() {
        let n = i + 2;
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != fields {
            return Err(bad(n, "wrong number of fields"));
        }
        let kind = match f[2] {
            "screen" => Kind::Screen,
            "window" => Kind::Window,
            _ => return Err(bad(n, "unknown kind")),
        };
        out.push(Entry {
            nr: f[0].parse().map_err(|_| bad(n, "bad number"))?,
            time: parse_time(f[1]).ok_or_else(|| bad(n, "bad time"))?,
            kind,
            title: unescape(f[3]),
            app_name: unescape(f[4]),
            width: f[5].parse().map_err(|_| bad(n, "bad width"))?,
            height: f[6].parse().map_err(|_| bad(n, "bad height"))?,
            file: f[7].to_string(),
            path: match f.get(8).copied().unwrap_or("") {
                "" => None,
                text => Some(
                    ScreenPath::parse(&unescape(text)).map_err(|_| bad(n, "bad screen path"))?,
                ),
            },
        });
    }
    Ok(out)
}
