# fs-module-capture

Take screenshots of whole screens or single windows into a session folder, look at them,
delete them, and bundle everything as one ZIP. Windows and Linux.

Built with help from Claude (AI).

Deutsch: [README.de.md](README.de.md).

This is the module of FreeSynergy for screen contents. The code was moved here unchanged from the
repository `fs-capture`; the command line is the second binary `fs-capture-take` of this repository (it was a separate tool repository, now retired).

Two crates:

- `fs-module-capture` - the library. The picture source is the trait `CaptureSource`; the `xcap`
  adapter (feature `xcap`, opt-in) is one implementation, `FakeSource` (feature `testing`, never a default, a compile error in a release build) gives fixed pictures
  for tests. No type of the backend crate is part of the API.
  `ShotWays` picks the first `ShotWay` offered in the session; `ListedWay` is a way over a `CaptureSource`.
- `fs-capture-take` - the short-lived screen binary (crate `fs-capture-take`, moved here from the retired tool repository). It is the only code that takes a picture; the always-on service links none of it (`scripts/ci-no-screen-code.sh`).

```
fs-capture-take screens                  # list screens
fs-capture-take windows                  # list windows
fs-capture-take shot --title "Notepad"   # the one window whose title contains the text (default way)
fs-capture-take shot --window 12         # one window by number
fs-capture-take shot --primary --full-screen   # a WHOLE screen: only with the explicit flag
fs-capture-take list
fs-capture-take delete 2
fs-capture-take zip photos.zip           # never overwrites an existing file
```

Use `--dir <folder>` for another session folder.

## Whole screen only on request

A whole screen shows the contents of all programs, also private ones. So `shot --primary` and
`shot --screen <id>` are refused unless you add `--full-screen`: exit code 1, `error[E_FULL_SCREEN_NOT_CONFIRMED]`,
nothing is captured and no folder is created. With the flag a warning is printed on stderr. Windows
(`--window`, `--title`) need no flag. The rule lives in the library (type `FullScreenConsent`, default
`Denied`; `Session::add_screen` takes it), so every caller gets it, not only the CLI.

## The folder and the ZIP

The folder holds `NNNN_<UTC time>_<screen|window>_<slug>.png` and `index.tsv`. The list is
tab-separated text (nr, time_utc, kind, title, app, width, height, file): plain, open, readable
by any spreadsheet. File names never contain raw window titles (ASCII slug, max 40 characters,
no `..`, no reserved Windows names). The ZIP contains only the files named in the list, with
relative names and fixed timestamps, so bundling the same session twice gives identical bytes.

## Limits (read from the source of xcap 0.9.10 and re-read for 0.9.11)

See the notes in the report of the project: minimized windows are refused with `E_WINDOW_MINIMIZED`;
under Wayland only the screen can be captured (through the GNOME Shell or portal or wlroots
route), and windows/screens are listed through X11 (XWayland); on Windows a window is captured
by GDI `PrintWindow`.

Re-read 24.12.2026 for xcap 0.9.11 (`diff -r` of the two sources): the Linux code and the Windows window capture (`impl_window.rs`) are byte-equal to 0.9.10, so these limits stand unchanged. What 0.9.11 changes is video recording with options and the macOS monitor code, none of which this module uses (a still picture of a window or a screen only); the one change in Windows `utils.rs` is an avoided copy of the pixel buffer.

Files under a listed picture name are opened without following links. On Windows a symbolic link and a directory link (an NTFS junction, made with `mklink /J`) under a listed name are refused (rows `a_link_under_a_listed_name_is_refused_on_windows`, `a_junction_under_a_listed_name_is_refused_on_windows`). A HARD link is a plain file on both systems: a hard link under a listed name to a file outside the capture folder passes the check, so the folder is trusted to the same operating system user that runs the module (a program of that user can write the folder anyway). This limit is kept on purpose: only someone who can write the folder can make such a link, and a link-count or file-index rule would give no protection against that user, so there is none.

Linux build needs development packages (Debian/Ubuntu: see `.github/workflows/check.yml`). Fedora:
`wayland-devel libxkbcommon-devel pipewire-devel libdrm-devel mesa-libgbm-devel libxcb-devel dbus-devel
libglvnd-devel clang-devel`. Tools for listing and capturing windows on X11: `xdotool xprop xwininfo`
(Fedora packages of the same names; not `xorg-x11-utils`).

## Manifest

`module.toml` says what the package offers, what it needs and which form shows its data (`catalog/forms.json`, `tiles@1.1.0`).

## Service

`fs-capture-service` is what the host (`fs-starter`) talks to (contract `FormSource` over fs-rpc, one process per person, only
the same OS user). It is **read only** and built without a screen source: it lists the screenshots of
`$XDG_DATA_HOME/freesynergy/modules/capture/`, hands out their PNG bytes and takes, changes or deletes nothing. To make
pictures show up there, name that folder: `fs-capture-take shot --title <text> --dir ~/.local/share/freesynergy/modules/capture`.

## Privacy

Residual risk: a window capture on X11 without a compositor, or of a window that covers the whole
screen, can still contain other programs' pixels. `--window` / `--title` reduce the risk, they do not
remove it.

Protection in the library: `CaptureSource::capture_screen` needs a `ScreenPermit`, which only
`FullScreenConsent::require` hands out (private field, not buildable outside the crate). A caller can
still write `FullScreenConsent::Confirmed` on purpose; the guard stops accidents, not intent.

No network, no telemetry. Output goes only into the folder you name.

## Licence

MIT OR Apache-2.0.

## Command sets

The command line has `screens`, `windows`, `shot`, `list`, `delete` and `zip`. `catalog/commands.json` is the set the host gets
from the service; it holds only `capture.list`. `capture.shot` is not offered there: it needs the consent above and a way to ask
which window.
