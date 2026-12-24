//! Command line parsing (no external parser: the grammar is tiny).
//!
//! Pattern: Interpreter – reads the tiny command grammar into one `Invocation`.

use std::path::PathBuf;

use fs_module_capture::{FullScreenConsent, ScreenPath};

/// What to capture.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// `--primary`
    Primary,
    /// `--screen <id>`
    Screen(u64),
    /// `--window <id>`
    Window(u64),
    /// `--title <text>`
    Title(String),
}

/// A parsed command.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// `screens`
    Screens,
    /// `windows`
    Windows,
    /// `shot ...`
    Shot(Target),
    /// `list`
    List,
    /// `delete <nr>`
    Delete(u32),
    /// `zip <file.zip>`
    Zip(PathBuf),
    /// `--help`
    Help,
    /// `--version`
    Version,
}

/// Command plus the session folder.
#[derive(Debug, PartialEq, Eq)]
pub struct Invocation {
    /// The command.
    pub command: Command,
    /// Explicit consent for whole-screen captures (`--full-screen`); default denied.
    pub full_screen: FullScreenConsent,
    /// Session folder (`--dir`, default the capture folder of the person).
    pub dir: PathBuf,
    /// Screen path of the picture (`--path "Help > About"`), read by the library at the edge; only for `shot`.
    pub path: Option<ScreenPath>,
}

/// Help text.
pub const HELP: &str = "\
fs-capture-take - screenshots of screens and windows, collected in a folder, bundled as ZIP

USAGE:
  fs-capture-take screens                      list screens
  fs-capture-take windows                      list windows
  fs-capture-take shot --primary --full-screen capture the whole primary screen (needs --full-screen)
  fs-capture-take shot --screen <id> --full-screen   capture one whole screen (needs --full-screen)
  fs-capture-take shot --window <id>           capture one window
  fs-capture-take shot --title <text>          capture the one window whose title contains <text>
  fs-capture-take list                         list the captures in the folder
  fs-capture-take delete <nr>                  delete one capture
  fs-capture-take zip <file.zip>               bundle all captures (an existing file is never overwritten)

OPTIONS:
  --dir <folder>   session folder (default: the capture folder of the person, the one the capture program shows;
                   ./captures where the environment names no data folder)
  --path <steps>   how the screen was reached, e.g. --path 'Help > About' (only for `shot`; steps are
                   divided by `>`; stored with the picture and shown by `list`)
  --full-screen    confirm that a whole screen may be captured; without it `shot --primary` and
                   `shot --screen` are refused (E_FULL_SCREEN_NOT_CONFIRMED). Everything of all programs
                   on that screen can be in the picture. Windows (`--window`, `--title`) need no flag; `--full-screen` with any other command is a usage error.
  -h, --help       show this help
  -V, --version    show the version

Errors are printed as `error[E_CODE]: message` on stderr; exit code 1 (2 = wrong usage).
";

/// Parses the arguments (without the program name). `Err` is a usage message.
pub fn parse(args: &[String]) -> Result<Invocation, String> {
    // The one definition of the capture folder (the library, the same the service reads); `captures` only where the environment names none.
    let default = fs_module_capture::default_folder().unwrap_or_else(|| PathBuf::from("captures"));
    parse_in(args, default)
}

/// [`parse`] with the folder to use when `--dir` is not given (tests).
pub fn parse_in(args: &[String], default: PathBuf) -> Result<Invocation, String> {
    let mut dir = default;
    let mut rest: Vec<&str> = Vec::new();
    let mut full_screen = FullScreenConsent::Denied;
    let mut path = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dir" => {
                dir = PathBuf::from(it.next().ok_or("--dir needs a folder")?);
            }
            "--path" => {
                let text = it
                    .next()
                    .ok_or("--path needs the steps, e.g. \"Help > About\"")?;
                // Parse at the edge: the library owns the rules.
                path = Some(
                    ScreenPath::parse(text)
                        .map_err(|e| format!("error[{}]: {}", e.code().as_str(), e.message()))?,
                );
            }
            "--full-screen" => full_screen = FullScreenConsent::Confirmed,
            "-h" | "--help" => rest.insert(0, "--help"),
            "-V" | "--version" => rest.insert(0, "--version"),
            other => rest.push(other),
        }
    }
    let command = match rest.as_slice() {
        ["--version", ..] => Command::Version,
        ["--help", ..] | [] => Command::Help,
        ["screens"] => Command::Screens,
        ["windows"] => Command::Windows,
        ["list"] => Command::List,
        ["shot", "--primary"] => Command::Shot(Target::Primary),
        ["shot", "--screen", id] => Command::Shot(Target::Screen(num(id)?)),
        ["shot", "--window", id] => Command::Shot(Target::Window(num(id)?)),
        ["shot", "--title", text] => Command::Shot(Target::Title((*text).to_string())),
        ["delete", nr] => Command::Delete(nr.parse().map_err(|_| format!("bad number {nr:?}"))?),
        ["zip", file] => Command::Zip(PathBuf::from(file)),
        _ => return Err(format!("unknown or incomplete command: {}", rest.join(" "))),
    };
    let whole_screen = matches!(command, Command::Shot(Target::Primary | Target::Screen(_)));
    if full_screen == FullScreenConsent::Confirmed && !whole_screen {
        return Err(
            "--full-screen only belongs to `shot --primary` and `shot --screen <id>`".into(),
        );
    }
    if path.is_some() && !matches!(command, Command::Shot(_)) {
        return Err("--path only belongs to `shot`".into());
    }
    Ok(Invocation {
        command,
        full_screen,
        dir,
        path,
    })
}

fn num(s: &str) -> Result<u64, String> {
    s.parse().map_err(|_| format!("bad id {s:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(a: &[&str]) -> Result<Invocation, String> {
        parse(&a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn parses_commands_and_dir() {
        let i = p(&["shot", "--screen", "3", "--dir", "x"]).unwrap();
        assert_eq!(i.command, Command::Shot(Target::Screen(3)));
        assert_eq!(i.dir, PathBuf::from("x"));
        assert_eq!(p(&[]).unwrap().command, Command::Help);
        assert_eq!(p(&["delete", "2"]).unwrap().command, Command::Delete(2));
        assert_eq!(p(&["--dir", "d", "list"]).unwrap().dir, PathBuf::from("d"));
    }

    #[test]
    fn the_default_folder_is_used_unless_dir_is_given() {
        let a = |w: &[&str]| w.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let fallback = PathBuf::from("/data/capture");
        assert_eq!(
            parse_in(&a(&["list"]), fallback.clone()).unwrap().dir,
            fallback
        );
        let own = parse_in(&a(&["--dir", "mine", "list"]), fallback).unwrap();
        assert_eq!(own.dir, PathBuf::from("mine"));
    }

    #[test]
    fn full_screen_flag_is_off_by_default() {
        let i = p(&["shot", "--primary"]).unwrap();
        assert_eq!(i.full_screen, FullScreenConsent::Denied);
        let i = p(&["shot", "--full-screen", "--primary"]).unwrap();
        assert_eq!(i.command, Command::Shot(Target::Primary));
        assert_eq!(i.full_screen, FullScreenConsent::Confirmed);
    }

    #[test]
    fn path_is_read_into_the_library_object() {
        let i = p(&["shot", "--title", "x", "--path", "Help > About"]).unwrap();
        assert_eq!(i.path, Some(ScreenPath::parse("Help>About").unwrap()));
        assert_eq!(p(&["shot", "--title", "x"]).unwrap().path, None);
        assert!(p(&["list", "--path", "Help"]).is_err());
        assert!(p(&["shot", "--title", "x", "--path"]).is_err());
        let e = p(&["shot", "--title", "x", "--path", "Help >"]).unwrap_err();
        assert!(e.contains("E_BAD_SCREEN_PATH"), "{e}");
    }

    #[test]
    fn rejects_bad_input() {
        assert!(p(&["list", "--full-screen"]).is_err());
        assert!(p(&["shot", "--title", "x", "--full-screen"]).is_err());
        assert!(p(&["shot"]).is_err());
        assert!(p(&["shot", "--screen", "x"]).is_err());
        assert!(p(&["delete", "-1"]).is_err());
        assert!(p(&["list", "--dir"]).is_err());
        assert!(p(&["frobnicate"]).is_err());
    }
}
