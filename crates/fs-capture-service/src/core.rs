//! The capture module as `ModuleRead` + `ModuleCore` for `fs_rpc::Guarded`: the form `tiles@1.1.0`, the picture bytes and `capture.list`.
//!
//! Pattern: Adapter – binds `FormSource` (`page`, `blob`, `invoke`) to the Repository `Session` of `fs-module-capture`. The
//! folder is read again at every call, so a picture taken meanwhile is there at the next read.
//! Deviation: there is no change feed (`watch` stays silent), `changes` is empty and `revert` is `not-revertible`: this service
//! writes nothing.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::field_reassign_with_default)] // the values of the contract are `#[non_exhaustive]`

use std::path::PathBuf;

use fs_interfaces::forms::parse_key;
use fs_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_interfaces::object::Stamped;
use fs_module::{CommandKind, declaration, read_commands};
use fs_module_capture::{CaptureError, ErrorCode, Session};
use fs_types::Utc;

use crate::rows::{PICTURE_FIELD, tile};

/// Who the service says it is in `hello`; the module name, the contract and the socket name (`capture.sock`).
pub const PROVIDER: &str = "capture";
/// The one form of this module, as `catalog/forms.json` declares it.
pub const FORM_TILES: &str = "tiles@1.1.0";
/// The one scope: every capture of the folder (empty means the same).
pub const SCOPE_ALL: &str = "all";
/// The read command of `catalog/commands.json`.
pub const COMMAND_LIST: &str = "capture.list";
/// The installed declaration of the commands (generated from `commands.toml`).
const COMMANDS: &str = include_str!("../data/commands.json");
/// The most tiles of one page (and the page when the caller names no limit).
pub const PAGE_MAX: u32 = 200;

fn refuse(kind: &str, status: u16, detail: &str) -> Refusal {
    let mut r = Refusal::default();
    kind.clone_into(&mut r.kind);
    r.status = status;
    detail.clone_into(&mut r.detail);
    r
}

/// A failure of the folder as a refusal: the stable code only, never a path or a foreign sentence.
fn refusal_of(e: &CaptureError) -> Refusal {
    if e.code() == ErrorCode::UnknownCapture {
        refuse("unknown-record", 404, e.code().as_str())
    } else {
        refuse("internal", 500, e.code().as_str())
    }
}

/// The capture module over one folder.
pub struct CaptureCore {
    folder: PathBuf,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

impl CaptureCore {
    /// The module over the captures in `folder`; `rules` say who may.
    ///
    /// # Panics
    /// If the built-in `catalog/commands.json` is no complete declaration: the module does not start.
    #[must_use]
    pub fn new(folder: PathBuf, rules: Box<dyn RightsRules>) -> Self {
        let commands = read_commands(COMMANDS, |_| CommandKind::default())
            .expect("catalog/commands.json is readable");
        Self {
            folder,
            rules,
            declared: declaration(&commands).expect("catalog/commands.json declares every command"),
        }
    }

    fn session(&self) -> Result<Session, Refusal> {
        Session::open(&self.folder).map_err(|e| refusal_of(&e))
    }
}

impl ModuleRead for CaptureCore {
    /// 1 = page, blob and invoke.
    fn level(&self) -> u32 {
        1
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let tiles =
            parse_key(&q.form).is_some_and(|(name, v)| (name, v.major, v.minor) == ("tiles", 1, 1));
        if !tiles {
            return Err(refuse("unknown-form", 404, "this module draws tiles@1.1.0"));
        }
        if !(q.scope.is_empty() || q.scope == SCOPE_ALL) {
            return Err(refuse("unknown-scope", 404, "the one scope is \"all\""));
        }
        // the cursor is the running number of the last tile of the page before
        let after: u32 = if q.cursor.is_empty() {
            0
        } else {
            q.cursor
                .parse()
                .map_err(|_| refuse("bad-arguments", 400, "cursor"))?
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        let session = self.session()?;
        let size = if q.limit == 0 {
            PAGE_MAX
        } else {
            q.limit.min(PAGE_MAX)
        } as usize;
        let mut rest: Vec<_> = session.entries().iter().filter(|e| e.nr > after).collect();
        rest.sort_by_key(|e| e.nr);
        let mut page = Page::default();
        page.records = rest.iter().take(size).map(|e| tile(e)).collect();
        page.total = Some(session.entries().len() as u64);
        if rest.len() > size {
            page.next = rest[size - 1].nr.to_string();
        }
        Ok(page)
    }

    async fn blob(&self, cx: &Context, record: &str, field: &str) -> Result<Blob, Refusal> {
        if field != PICTURE_FIELD || self.rules.hidden(cx, record, field).is_some() {
            return Err(refuse("unknown-record", 404, "no such picture"));
        }
        let mut blob = Blob::default();
        "image/png".clone_into(&mut blob.media_type);
        blob.bytes = self
            .session()?
            .picture(record)
            .map_err(|e| refusal_of(&e))?;
        Ok(blob)
    }

    async fn changes(&self, _cx: &Context, _query: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {}
}

impl ModuleCore for CaptureCore {
    /// `capture.list` answers the scope to open and the count; the records come from `page` (as the reads of the module event).
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let command = &sent.command().what;
        if command.command != COMMAND_LIST {
            return Err(refuse("unknown-command", 404, "this service only reads"));
        }
        if !command.args.is_empty() {
            return Err(refuse("bad-arguments", 400, "capture.list takes none"));
        }
        let mut done = Applied::default();
        SCOPE_ALL.clone_into(&mut done.record);
        done.text = format!("capture-list:{}", self.session()?.entries().len());
        Ok(done)
    }

    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse("not-revertible", 422, "this service writes nothing"))
    }

    /// This service records no change, so it can name the command of none.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
