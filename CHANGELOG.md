# Changelog

Version = tag.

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
