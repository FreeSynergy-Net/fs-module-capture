# Changelog

Version = tag.

## Unreleased

- Changed (breaking for users of `FakeSource`; AI-assisted by Claude Sonnet 5.5): the fake source is only behind the new cargo feature `testing` (not in `default`): `FakeSource`, its module and `ConsentKind::Fake` do not exist without it, and `#[cfg(all(feature = "testing", not(debug_assertions)))] compile_error!` in lib.rs makes a RELEASE build with the feature a compile error. The crate's own tests get it through the self dev-dependency, `fs-capture-take` through a dev-dependency with `features = ["testing"]`; no CI caller changed (the check job builds in the debug profile). Rows in tests/fake_guard.rs read the guard from lib.rs. A `cargo test --release` of the workspace does not compile any more, on purpose.
- Added (AI-assisted by Claude Sonnet 5.5): pixels only. The port of a take (`CaptureSource::capture_screen` and `capture_window`, the way methods `take_window` and `take_screen`) returns an owned `Image` and never a path; no stream or iterator of frames. The adapters already did so (the portal adapter reads the system's own file once inside itself and returns the bytes); the doc of the port now says it, and tests/pixels_only.rs proves with the fake source that a take creates no file in the working directory or the temp directory (the signatures are checked at compile time). Writing stays in `Session`. No public function changed.
- Added (breaking for implementers of `CaptureSource` and `ShotWay`; AI-assisted by Claude Sonnet 5.5): the consent kind as data. `ConsentKind` (`OsDialog`, `None`, `Fake`) is reported by every way (`ShotWay::consent_kind`) and every source (`CaptureSource::consent_kind`, no default): the portal way is `OsDialog`, the xcap source is `None` (no dialog of the operating system stands in front of it, on X11 or elsewhere), the fixed-picture source is `Fake`. `ShotChoice::take` now takes `TakeRules` and returns `Taken { image, consent_kind }`; the old per-row body is `take_image`. New setting `module.capture.refuse-takes-without-os-consent` (catalog/settings.toml, default off): with it on, a take whose kind is `None` is refused before any pixel is read, with the new code `E_NO_OS_CONSENT`. New texts `capture.consent.x11-none` and the label and help of the setting (en + de). Rows in tests/consent_kind.rs.
- Fixed (AI-assisted by Claude Sonnet 5.5): `index.tsv` is opened without following a link and without blocking on a pipe (`open_no_follow`), the OPEN file must be a plain file, otherwise `BadIndex`; a real I/O error stays `Io`, only invalid text is `BadIndex`. A pipe named `index.tsv` can no longer hang the service. Row in tests/session_read.rs.
- Fixed (AI-assisted by Claude Sonnet 5.5): `index.tsv` is read with a bound (`INDEX_MAX_BYTES`, 16 MiB) in `Session::open` and `Session::open_read`; a larger or non-text file is refused as `BadIndex`, so a damaged or hostile list cannot fill the memory of the always-on service.
- Fixed (AI-assisted by Claude Sonnet 5.5): the service no longer creates the capture folder when it reads: new `Session::open_read` (nothing is created; a missing folder is an empty list) is used by the service; `Session::open` still creates the folder for taking pictures. The module description no longer names the old CLI flag and the release comment now says Linux and Windows x86_64. Three CHECKLIST cards ticked (folder read, release metadata, commands.json in the crate).
- Moved (AI-assisted by Claude Sonnet 5.5): the tool `fs-tool-capture` 0.0.7 (562 lines: args, run, private, main, one test file) moves in byte-equal as the crate `fs-capture-take` (commit 1), builds against this lib (commit 2: the entry time is an Option) and is renamed to the binary `fs-capture-take` (commit 4, name only). The service stays without screen code (`scripts/ci-no-screen-code.sh` green). The tool repository `fs-tool-capture` is retired when this ships; texts and READMEs no longer name it. The package does not carry the new binary yet: that waits for the rule `extra_binaries` of the package layout (C15, paper PAPER-extra-binaries); no tag until then.
- Added (AI-assisted by Claude Sonnet 5.5): the text `capture.empty` (en and de) for an empty tile list: the capture folder and the command that takes the first picture, with the Wayland variant (`--primary --full-screen`). Nothing shows it yet: the window host must read `<module>.empty` (card in CHECKLIST.md). CHECKLIST: the portal way for Wayland got its full card (second ShotWay behind `CaptureSource`, interactive consent each time); the folder card is ticked (the tool uses the service's folder since fs-tool-capture 0.0.5).
- Added (AI-assisted by Claude Sonnet 5.5): the Windows row `a_junction_under_a_listed_name_is_refused_on_windows` (an NTFS junction made with `mklink /J`, which needs no special right; the Windows CI job is the proof, a local Linux run does not compile it). README, Limits: a hard link under a listed name to a file outside the folder is a plain file and passes; the folder is trusted to the same operating system user, because only someone who can write the folder can make the link; a link-count or file-index rule would give no protection against that user, so there is none (kept on purpose).
## 0.0.11

- Changed: the help text of `capture.list` is the text key `capture.help.list` (texts/en.mf2, de.mf2), no inline text any more (the 0.9 catalog reader refuses it: `catalog-old-inline-help`); `catalog/commands.json` is made by `fs-blueprint commands` again (`--check` green).
- Changed (breaking, pre-V1 working version, only lightly tested, may change; AI-assisted by Claude Sonnet 5.5): PORT of the capture service to the 0.17 family: fs-rpc 0.17.0, fs-kernel-interfaces 0.9, fs-kernel-module 0.9, plus fs-kernel-way 0.15.1 (the measured `Caller`) and fs-kernel-service-shell 0.16.0 (`edge_way()`). The server options take the way and the provider name (`ServerOptions::parse(edge_way(), &ProviderName, ..)`), the data folder is a `PrivateDataDir` (0700, checked), the catalog is read with `ModuleCatalog::parse(..).declared_commands(..)` and `catalog/commands.json` carries `catalog_version` 1.0.0. Tests take a caller from the `fake` feature of the way crate (dev-dependency only) and a `Reach` for the socket. Behaviour of the rights is unchanged.
- Added (additive; AI-assisted by Claude Sonnet 5.5): the portal way for Wayland: `PortalWay` over the seam `PortalAsk` (offered only in a Wayland session, always interactive: `PortalRequest::interactive()` is the only constructor; one row "ask the system" in the window list, no whole-screen row, no permit needed because the system's dialog is the person's act) and, in the feature `portal` on unix, `AshpdPortal` (the XDG desktop portal over local D-Bus, ashpd 0.14.3 with the same async-io runtime as xcap; the picture file is the system's, read once, never deleted). Card CAP-2.
- Changed (breaking, pre-V1 working version, only lightly tested, may change): the declared minimum Rust is 1.95 (`rust-version`), the value the 0.8.6 kernel crates require (it said 1.89 before).

## 0.0.10

- Changed (breaking, pre-V1 working version, only lightly tested, may change): move 8, ONE clock and ONE instant: the module's own `Clock`, `SystemClock`, `FixedClock` and `UtcTime` are gone (module `time` deleted); `Session::open_with_clock` takes a `fs_kernel_types::Clock`, `Entry::time` is a `fs_kernel_types::Utc`. New `compact_stamp(&Utc)` for the file name (`20261123T101500Z`, whole seconds as before). Changed (behaviour): the capture list (`index.tsv`) writes the instant as the canonical text of `Utc` with milliseconds (`2026-11-23T10:15:00.000Z`); a list written before (whole seconds) is still read. `format_index` now returns a `Result`: an entry whose instant has no text a list can hold (no calendar year 0-9999) is refused with `BadIndex` before anything is written, so the list on disk stays readable.

- Changed (breaking, pre-V1 working version, only lightly tested, may change): PORT (not a pin round) of the capture service to the 0.8 contract family: fs-kernel-interfaces 0.8.6, fs-kernel-types 0.2.5, fs-rpc 0.14.4, fs-kernel-module 0.8.6 (the retired names fs-interfaces, fs-types and fs-module are gone; paths fs_kernel_*). `CaptureCore` now implements `ModuleRead` (the reads and the declaration of `catalog/commands.json`, embedded as `data/commands.json`) and `ModuleCore` (`apply` over the stamped command, `revert` and `command_of`); `CaptureRules` decides through `Decide<Ask>` (`Ruling::Yes(Allowed)` / `No(Denied)`) and keeps `hidden`. The service crate is `publish = false` (it ships as a package) and reads `catalog/commands.json` directly: no second copy. Changed (behaviour, stricter): the person check is `Context::in_person`, which also refuses a person's connection that carries a run or is the seat of a module (before: the actor alone); new rows prove both. Otherwise the rights are the same: only the owner of the device, on a living connection, and only to read; every other command key is refused (fail closed).

## 0.0.9

- Added: `default_folder()` (and `folder_from`) is the ONE definition of the capture folder of a person (`$XDG_DATA_HOME/freesynergy/modules/capture`, `%LOCALAPPDATA%\FreeSynergy\modules\capture` on Windows). The service now takes its default folder from it, and the command-line tool will use it, so a picture the tool takes shows in the grid. A test (dev-dependency `fs-rpc`) keeps the rule equal to `fs_rpc::default_data_dir`. No other change. Working version, only lightly tested.

## 0.0.8

- Fix: the installed module was refused by the starter ("module too old: no contract_version"). `catalog/commands.json` is now generated by `fs-blueprint commands` from the new `commands.toml` and carries `contract_version` and the package version. No code change. Working version, only lightly tested; the module serves the list of screenshots only.

## 0.0.7

- Release only: the release caller pin moves to the one that carries the signing purpose (the packages module refuses 0.0.6). No code change. Working version, not tried; the module may serve no data yet.

## 0.0.6

- BREAKING (0.x): a new variant on an exhaustive public enum is a break. This version adds `ErrorCode::UnknownRedaction` and `ErrorCode::BadRedactionData`, and `ErrorCode` is now `#[non_exhaustive]` so future codes are no break; that attribute is itself a break for a caller that matches every `ErrorCode` without a wildcard arm. Both are covered by this version.
- Content of the photo session card PS-3 as listed below.

- Photo session card PS-3 (feature `session`, off by default): `Redaction` registry (`PasswordRole` floor, `DenyNames`, `ContentRoles`, `PersonalSubmenus`), `RedactionCatalog`, `Redactor` (places with a margin, paints before encoding), fail-closed `WholeWindow` (picture dropped, reason from data). Shipped data in `data/redaction.toml`. New error codes `E_UNKNOWN_REDACTION`, `E_BAD_REDACTION_DATA` (breaking for a caller that matches every `ErrorCode`). Needs `fs-lib-a11y` with `Rect` (only on the unreviewed branch; the work state patches it locally, never on main). Walk: `Redactor::redact(image, tree)` takes a `RedactionTree` (implemented for the `fs-lib-a11y` `Snapshot`; an incomplete snapshot - limits hit, a child unread - drops the picture with the same reason from data) and judges every node and covers every descendant of a blackened node at its own place (none known: picture dropped). C2 `Placement` seam (identity default, `ScaledAndShifted`), C3 `select_with` (shipped margin is a floor), C5 drop reason is a text name (`capture.session.dropped` in texts/*.mf2). `fs-lib-a11y` 0.0.1 from the registry; rust-version 1.89.

## 0.0.5

- Same library as 0.0.4 (which never entered the registry: its index run was red because the semver gate of the index runner builds the opt-in `xcap` feature, and the runner has no Wayland libraries). New: the job `semver-all-features` in `check.yml` runs cargo-semver-checks over ALL features against the newest registry version, with the build libraries installed; the registry index asks for this job to be green on the tagged commit (allow file entry `semver-skip-features`, `checked-in=FreeSynergy-Net/fs-module-capture/check/semver-all-features`). Tag v0.0.4 is a dead tag.

## 0.0.4

- Optional screen path of a picture (user wish 10.12.2026): `ScreenPath` ("Help > About": the clicks that led to the screen), a new optional column `path` in `index.tsv` (lists without the column are still read), `Entry::path`, and `Session::set_path(nr, Option<ScreenPath>)` to tell it after the capture. New error code `E_BAD_SCREEN_PATH`. Breaking for a caller that builds `Entry` by hand or matches every `ErrorCode`.
- A reader of version 0.0.3 or older refuses a list with the new column (`E_BAD_INDEX`, wrong header); update the readers together. The no-screen-code proof of the service runs in the job `no-screen-code` of `check.yml` and of `release.yml`; the new code holds no `xcap`.
- A step of a path may not contain `>` (it is the separator), so the written form always reads back as the same path.
- No change to ways: `xcap` is still not offered in a Wayland session by `ListedWay`; the Wayland question is a separate card.

## 0.0.3

- `xcap` is opt-in (the registry index runner has no Wayland libraries); the own tests keep it through a self dev-dependency.

## 0.0.2

- Windows is on for the release (MSI of the service, `windows-targets: x86_64`); `scripts/ci-no-screen-code.sh` proves the Windows build of the service has no xcap either (user rule: Windows always on).
- A new session folder is created private to its owner on unix (folder 0700; pictures, index and ZIP 0600), one test (security review K1 of the capture command: with the usual umask other local accounts could read the screenshots). Windows: the folder of the person is the protection.
- The command line `fs-capture` (crate `fs-module-capture-cli`) is no longer part of this repository: it moved to the new repository `fs-tool-capture` (binary `fs-tool-capture`, package kind cli). Reason: the module package is proven free of screen code (`scripts/ci-no-screen-code.sh`); the tool is the only package with screen code. The library is published to the freesynergy registry (`publish = ["freesynergy"]`).
- Library: ways to take a picture (`ShotWay`, `ShotWays`, `ListedWay` over `CaptureSource`, `ShotChoice` rows with key and
  facts). New error code `E_NO_SHOT_WAY` (breaking for a caller that matches every `ErrorCode`). `xcap` is not offered on
  Wayland; the portal way is not built yet, so the library has no way there. The command line is unchanged.

## 0.0.1

Working version, read only: no taking of pictures through the service. `fs-capture-service` only shows the pictures that are already in the capture folder (`capture.list`, `tiles@1.1.0`). Pictures are taken with the command line `fs-capture`, which is not part of the module package. The host needs `fs-interfaces` 0.5.4 or newer (capability keys `capture` and `capture.list`); a host built with an older version refuses the command set.
- Auf Deutsch: Arbeitsfassung, nur lesend: über den Dienst werden keine Bilder aufgenommen. `fs-capture-service` zeigt nur die Bilder, die schon im Aufnahme-Ordner liegen. Aufgenommen wird mit der Kommandozeile `fs-capture`, die nicht im module package steckt. Der Host braucht `fs-interfaces` 0.5.4 oder neuer (Schlüssel `capture` und `capture.list`); ein mit einer älteren Version gebauter Host weist den Befehlssatz ab.

- `fs-capture`: a whole screen without `--full-screen` is refused for consent also in a build without the feature `xcap`
  (it answered "no capture backend" first). The consent rule is unchanged.
- Review R1-R3: CI and the release are red when `xcap` is in the service build (`scripts/ci-no-screen-code.sh`);
  `Session::picture` opens without following a link and asks the open file for type and size; tests for the three refusals.
- New crate `fs-capture-service` (version 0.0.1): the read-only form source for the host (`tiles@1.1.0` with picture bytes,
  `capture.list`), built without `xcap`. New `Session::picture` and `MAX_PICTURE_BYTES`. `catalog/forms.json`,
  `catalog/settings.toml`, `texts/`, `metainfo.xml`, `release.yml`.
- `catalog/commands.json` is now the set of the host (version `0.0.1`, only `capture.list`); the command line keeps all commands.
- xcap 0.9.10 -> 0.9.11.
- Moved from the repository `fs-capture` (main 94edaadc) into `fs-module-capture`; crates `fs-capture` -> `fs-module-capture`,
  `fs-capture-cli` -> `fs-module-capture-cli`. The command stays `fs-capture`. Entries below are the history of the source.
- CI: shared gates of `fs-tool-release` (Linux and Windows callers); the real-binary run lives in `evidence.yml`.
- Privacy: a whole screen (`shot --primary`, `shot --screen <id>`) is captured only with the explicit flag `--full-screen`.
  Without it: exit code 1, error `E_FULL_SCREEN_NOT_CONFIRMED` (why, and how: `shot --window` / `--title`), nothing captured.
  With it: warning on stderr. Library: new type `FullScreenConsent` (default `Denied`); `Session::add_screen` takes it
  (breaking for library callers). `CaptureSource::capture_screen` now takes a `&ScreenPermit` (only `FullScreenConsent::require` makes one), so
  a raw whole-screen capture is not reachable without the check; `--full-screen` with any other command is a usage error. Tests with a spy source prove the source is not called when refused.
- `deny.toml` and a `cargo deny check licenses bans sources` step in CI (allowlist: the permissive licences of the reviewed tree).
- CI on Linux starts openbox and one xterm under xvfb, so the window list and a window capture are proven there; the error of
  the window list now says "no window manager / pure Wayland" when `_NET_CLIENT_LIST*` is missing.
- `module.toml`: module manifest (offers, needs, command set `capture@0.1`, form `tiles@1`, data package).

### Open (not decided in this repository)
- Name of the screenshot program (`captures`?) - user question 1, ENTSCHEID-form.md.
- Frontend binding (frontend only selects forms the module offers) - user question 2.
