//! A session: one folder with PNG files and the list `index.tsv`.
//!
//! Pattern: Repository – one folder as the store of the captures.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::consent::FullScreenConsent;
use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;
use crate::index::{format_index, parse_index, Entry, Kind, INDEX_FILE};
use crate::naming::{capture_file_name, compact_stamp, is_session_file_name};
use crate::no_follow::open_no_follow;
use crate::png_io::encode_png;
use crate::screen_path::ScreenPath;
use crate::source::{CaptureSource, ScreenId, WindowId};
use crate::zipper::bundle_zip;
use fs_kernel_types::{Clock, SystemClock};

/// The largest picture [`Session::picture`] hands out.
pub const MAX_PICTURE_BYTES: u64 = 64 * 1024 * 1024;

/// A capture session bound to one folder. All output goes only into this folder.
pub struct Session {
    dir: PathBuf,
    entries: Vec<Entry>,
    clock: Box<dyn Clock>,
}

impl Session {
    /// Opens the folder (created if missing) and reads its list.
    ///
    /// # Errors
    ///
    /// `Io` when the folder or a file cannot be read or written; `BadIndex` when the list is damaged.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self> {
        Session::open_with_clock(dir, Box::new(SystemClock))
    }

    /// Opens the folder for READING only: nothing is created. A folder that does not exist is an empty list. Use it where a
    /// read must not leave anything behind (the always-on service). Adding a capture to a session opened this way fails with
    /// `Io` when the folder is missing; take pictures through `open`.
    ///
    /// # Errors
    ///
    /// `Io` when the list cannot be read; `BadIndex` when the list is damaged.
    pub fn open_read(dir: impl Into<PathBuf>) -> Result<Self> {
        let dir = dir.into();
        let entries = match fs::read_to_string(dir.join(INDEX_FILE)) {
            Ok(text) => parse_index(&text)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Session {
            dir,
            entries,
            clock: Box::new(SystemClock),
        })
    }

    /// Like `open`, with your own clock (tests).
    ///
    /// # Errors
    ///
    /// `Io` when the folder or a file cannot be read or written; `BadIndex` when the list is damaged.
    pub fn open_with_clock(dir: impl Into<PathBuf>, clock: Box<dyn Clock>) -> Result<Self> {
        let dir = dir.into();
        crate::private::create_private_dir_all(&dir)
            .map_err(|e| CaptureError::new(ErrorCode::Io, format!("{}: {e}", dir.display())))?;
        let index_path = dir.join(INDEX_FILE);
        let entries = match fs::read_to_string(&index_path) {
            Ok(text) => parse_index(&text)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Session {
            dir,
            entries,
            clock,
        })
    }

    /// The session folder.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The captures, in order of their numbers.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Captures a whole screen and adds it. Refused with `E_FULL_SCREEN_NOT_CONFIRMED` unless
    /// `consent` is `Confirmed`; the source is then not asked for a picture.
    ///
    /// # Errors
    ///
    /// `E_FULL_SCREEN_NOT_CONFIRMED` without consent, an unknown screen, or an error of the source, the encoder or the folder.
    pub fn add_screen(
        &mut self,
        source: &dyn CaptureSource,
        id: ScreenId,
        consent: FullScreenConsent,
    ) -> Result<Entry> {
        let permit = consent.require()?;
        let info = source.screen_by_id(id)?;
        let image = source.capture_screen(id, &permit)?;
        self.add_image(Kind::Screen, &info.name, "", &image)
    }

    /// Captures a window and adds it. Minimized windows are refused.
    ///
    /// # Errors
    ///
    /// An unknown or minimized window, or an error of the source, the encoder or the folder.
    pub fn add_window(&mut self, source: &dyn CaptureSource, id: WindowId) -> Result<Entry> {
        let info = source.window_by_id(id)?;
        info.require_visible()?;
        let image = source.capture_window(id)?;
        self.add_image(Kind::Window, &info.title, &info.app_name, &image)
    }

    /// Adds a ready image (writes the PNG, then the list).
    ///
    /// # Errors
    ///
    /// `Io` when the folder or a file cannot be read or written; `Png` when the encoder fails.
    pub fn add_image(
        &mut self,
        kind: Kind,
        title: &str,
        app_name: &str,
        image: &Image,
    ) -> Result<Entry> {
        let nr = self.entries.iter().map(|e| e.nr).max().unwrap_or(0) + 1;
        let time = self.clock.now();
        let stamp = compact_stamp(&time).ok_or_else(|| {
            CaptureError::new(
                ErrorCode::Io,
                "the clock gave no instant a file name can show",
            )
        })?;
        let file = capture_file_name(nr, &stamp, kind.as_str(), title);
        let png = encode_png(image)?;
        let mut f = crate::private::create_private_file(&self.dir.join(&file))?;
        f.write_all(&png)?;
        f.sync_all()?;
        let entry = Entry {
            nr,
            time,
            kind,
            title: title.to_string(),
            app_name: app_name.to_string(),
            width: image.width(),
            height: image.height(),
            file,
            path: None,
        };
        self.entries.push(entry.clone());
        if let Err(e) = self.write_index() {
            // Keep list and folder consistent: take the new capture back.
            self.entries.pop();
            let _ = fs::remove_file(self.dir.join(&entry.file));
            return Err(e);
        }
        Ok(entry)
    }

    /// Tells how capture number `nr` came to be on the screen (`None` takes the path away).
    /// The list is written again; when that fails, the old path stays.
    ///
    /// # Errors
    ///
    /// `UnknownCapture` when no capture has this number; `Io` when the list cannot be written.
    pub fn set_path(&mut self, nr: u32, path: Option<ScreenPath>) -> Result<Entry> {
        let at = self
            .entries
            .iter()
            .position(|e| e.nr == nr)
            .ok_or_else(|| {
                CaptureError::new(ErrorCode::UnknownCapture, format!("no capture number {nr}"))
            })?;
        let before = std::mem::replace(&mut self.entries[at].path, path);
        if let Err(e) = self.write_index() {
            self.entries[at].path = before;
            return Err(e);
        }
        Ok(self.entries[at].clone())
    }

    /// Deletes capture number `nr` (file and list line).
    ///
    /// # Errors
    ///
    /// `UnknownCapture` when no capture has this number; `Io` when the folder or a file cannot be read or written.
    pub fn remove(&mut self, nr: u32) -> Result<Entry> {
        let pos = self
            .entries
            .iter()
            .position(|e| e.nr == nr)
            .ok_or_else(|| CaptureError::new(ErrorCode::UnknownCapture, format!("capture {nr}")))?;
        let entry = self.entries.remove(pos);
        if let Err(e) = self.write_index() {
            self.entries.insert(pos, entry);
            return Err(e);
        }
        if is_session_file_name(&entry.file) {
            match fs::remove_file(self.dir.join(&entry.file)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(entry)
    }

    /// The PNG bytes of one listed capture. Only a file the list names, with a name this session
    /// writes (no folder part), that is a plain file (no link) of at most [`MAX_PICTURE_BYTES`].
    /// The file is opened once, without following a link; type and size are asked of the open file.
    ///
    /// # Errors
    ///
    /// `UnknownCapture` when the list does not name such a file, it cannot be opened or it is not
    /// a plain file of that size; `Io` when the open file cannot be read.
    pub fn picture(&self, file: &str) -> Result<Vec<u8>> {
        let unknown = || CaptureError::new(ErrorCode::UnknownCapture, "no such picture");
        if !is_session_file_name(file) || !self.entries.iter().any(|e| e.file == file) {
            return Err(unknown());
        }
        let open = open_no_follow(&self.dir.join(file)).map_err(|_| unknown())?;
        let meta = open.metadata()?;
        if !meta.is_file() || meta.len() > MAX_PICTURE_BYTES {
            return Err(unknown());
        }
        // one byte more than allowed: a file that grew since the check is refused, not cut
        let mut bytes = Vec::new();
        open.take(MAX_PICTURE_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_PICTURE_BYTES {
            return Err(unknown());
        }
        Ok(bytes)
    }

    /// Bundles all captures and the list into a ZIP at `target`.
    /// An existing `target` is never overwritten.
    ///
    /// # Errors
    ///
    /// `Io` when the folder or a file cannot be read or written (also when `target` exists); `Zip` when bundling fails.
    pub fn bundle(&self, target: &Path) -> Result<()> {
        let bytes = bundle_zip(&self.dir, &self.entries)?;
        let mut f = crate::private::create_private_file(target)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        Ok(())
    }

    fn write_index(&self) -> Result<()> {
        let tmp = self.dir.join(format!("{INDEX_FILE}.tmp"));
        // Never write through something that already sits under the temporary name (a symlink in a
        // prepared folder): remove it (a link is removed, not its target), then create exclusively.
        match fs::remove_file(&tmp) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        // the text first: an entry that cannot be written leaves the list on disk as it is
        let text = format_index(&self.entries)?;
        let mut f = crate::private::create_private_file(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, self.dir.join(INDEX_FILE))?;
        Ok(())
    }
}
