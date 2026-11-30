// SPDX-License-Identifier: AGPL-3.0-or-later

//! Finding freemapper-print and checking its version. The map folder and the project folder are never
//! searched: a program found there would run because of a file somebody handed over.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::PrintError;

/// A version of freemapper-print.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The first version of freemapper-print that reads a `.ppen` and prints it.
pub const MIN_VERSION: Version = Version {
    major: 0,
    minor: 15,
    patch: 0,
};

/// The program name without the extension of the system.
const PROGRAM: &str = "freemapper-print";

/// A freemapper-print that can be run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintProgram {
    pub path: PathBuf,
    pub version: Version,
}

/// Where to look, in the order of the fields. Everything comes from the caller so tests need no
/// environment.
#[derive(Debug, Default, Clone)]
pub struct LocateInput {
    /// `--print-bin`.
    pub option: Option<PathBuf>,
    /// `FREEMAPPER_PRINT`.
    pub env: Option<OsString>,
    /// The folder of `settings.toml`; its `[print] path` is read.
    pub settings_dir: Option<PathBuf>,
    /// The folder of the running courseplan executable.
    pub exe_dir: Option<PathBuf>,
    /// The value of `PATH`.
    pub path_var: Option<OsString>,
}

/// The version in the answer of `freemapper-print --version`, `freemapper-print X.Y.Z`.
pub fn parse_version(stdout: &str) -> Option<Version> {
    let mut words = stdout.lines().next()?.split_whitespace();
    if words.next()? != PROGRAM {
        return None;
    }
    let mut parts = words.next()?.split('.');
    let mut number = || parts.next()?.parse::<u32>().ok();
    let version = Version {
        major: number()?,
        minor: number()?,
        patch: number()?,
    };
    parts.next().is_none().then_some(version)
}

/// The file `name` in `dir`, with the extension the system needs.
fn program_in(dir: &Path) -> PathBuf {
    dir.join(if cfg!(windows) {
        format!("{PROGRAM}.exe")
    } else {
        PROGRAM.to_string()
    })
}

/// `print_path` in `settings.toml`, the key `path` in the table `[print]`.
fn settings_path(dir: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(dir.join("settings.toml")).ok()?;
    let table: toml::Table = text.parse().ok()?;
    let path = table.get("print")?.get("path")?.as_str()?;
    Some(PathBuf::from(path))
}

#[cfg(unix)]
fn can_run(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn can_run(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ["exe", "cmd", "bat"].contains(&e.to_ascii_lowercase().as_str()))
}

/// Finds freemapper-print and reads its version with `probe`, which runs `--version` and returns what the
/// program wrote to stdout.
///
/// The first place that holds an existing file decides: a file that cannot be run is skipped and
/// counts only when no later place has a working one; a program that gives no version or an old one is
/// an error at once, so a second, older copy further down the list never hides it. A path named by the
/// person (`--print-bin`, `FREEMAPPER_PRINT`) must be absolute and exist.
pub fn locate(
    input: &LocateInput,
    probe: &dyn Fn(&Path) -> io::Result<String>,
) -> Result<PrintProgram, PrintError> {
    let mut not_executable = None;
    let mut candidates: Vec<PathBuf> = Vec::new();
    let named = input.option.clone().or_else(|| {
        input
            .env
            .as_ref()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    });
    if let Some(path) = named {
        if !path.is_absolute() {
            return Err(PrintError::RelativePath(path));
        }
        if !path.exists() {
            return Err(PrintError::Missing(path));
        }
        candidates.push(path);
    }
    if let Some(path) = input.settings_dir.as_deref().and_then(settings_path)
        && path.is_absolute()
    {
        candidates.push(path);
    }
    if let Some(dir) = &input.exe_dir {
        candidates.push(program_in(dir));
    }
    if let Some(var) = &input.path_var {
        candidates.extend(
            std::env::split_paths(var)
                .filter(|dir| dir.is_absolute())
                .map(|dir| program_in(&dir)),
        );
    }
    for path in candidates {
        if !path.is_file() {
            continue;
        }
        if !can_run(&path) {
            not_executable.get_or_insert(path);
            continue;
        }
        let version = probe(&path)
            .ok()
            .and_then(|out| parse_version(&out))
            .ok_or_else(|| PrintError::VersionUnreadable(path.clone()))?;
        if version < MIN_VERSION {
            return Err(PrintError::TooOld {
                found: version,
                needed: MIN_VERSION,
            });
        }
        return Ok(PrintProgram { path, version });
    }
    Err(not_executable.map_or(PrintError::NotFound, PrintError::NotExecutable))
}

/// Finds freemapper-print in the real environment: `option` (`--print-bin`), `FREEMAPPER_PRINT`,
/// `settings.toml`, the folder of this program and `PATH`.
pub fn find_program(option: Option<&Path>) -> Result<PrintProgram, PrintError> {
    let input = LocateInput {
        option: option.map(Path::to_path_buf),
        env: std::env::var_os("FREEMAPPER_PRINT"),
        settings_dir: crate::update::settings_dir(),
        exe_dir: std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf)),
        path_var: std::env::var_os("PATH"),
    };
    locate(&input, &probe_version)
}

/// Runs `path --version` with a limit of 10 seconds and returns its stdout.
pub fn probe_version(path: &Path) -> io::Result<String> {
    let mut child = Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let limit = Instant::now() + Duration::from_secs(10);
    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        if Instant::now() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "--version took longer than 10 seconds",
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        stdout.read_to_string(&mut out)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(major: u32, minor: u32, patch: u32) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// A file that counts as a program on every system.
    fn fake(dir: &Path, name: &str) -> PathBuf {
        // On Windows a program needs an extension to count as one.
        let name = if cfg!(windows) && Path::new(name).extension().is_none() {
            format!("{name}.exe")
        } else {
            name.to_owned()
        };
        let path = dir.join(name);
        std::fs::write(&path, "x").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }

    fn ok_probe(_: &Path) -> io::Result<String> {
        Ok("freemapper-print 0.15.0\n".into())
    }

    #[test]
    fn parse_version_reads_the_answer() {
        assert_eq!(
            parse_version("freemapper-print 0.15.0\n"),
            Some(v(0, 15, 0))
        );
        assert_eq!(parse_version("freemapper-courseplan 0.18.1"), None);
        assert_eq!(parse_version(""), None);
        assert_eq!(parse_version("freemapper-print 0.15"), None);
        assert_eq!(parse_version("freemapper-print 0.15.0.1"), None);
    }

    #[test]
    fn locate_prefers_option_over_env_over_settings_over_exe_dir_over_path() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for d in ["opt", "env", "set", "exe", "path"] {
            std::fs::create_dir(root.join(d)).unwrap();
        }
        let opt = fake(&root.join("opt"), "p");
        let env = fake(&root.join("env"), "p");
        let set = fake(&root.join("set"), "p");
        let exe = fake(
            &root.join("exe"),
            &program_in(Path::new("")).to_string_lossy(),
        );
        let on_path = fake(
            &root.join("path"),
            &program_in(Path::new("")).to_string_lossy(),
        );
        std::fs::write(
            root.join("set").join("settings.toml"),
            format!("[print]\npath = {:?}\n", set.display().to_string()),
        )
        .unwrap();
        let mut input = LocateInput {
            option: Some(opt.clone()),
            env: Some(env.clone().into()),
            settings_dir: Some(root.join("set")),
            exe_dir: Some(root.join("exe")),
            path_var: Some(std::env::join_paths([root.join("path")]).unwrap()),
        };
        let found = |i: &LocateInput| locate(i, &ok_probe).unwrap().path;
        assert_eq!(found(&input), opt);
        input.option = None;
        assert_eq!(found(&input), env);
        input.env = None;
        assert_eq!(found(&input), set);
        input.settings_dir = None;
        assert_eq!(found(&input), exe);
        input.exe_dir = None;
        assert_eq!(found(&input), on_path);
        input.path_var = None;
        assert_eq!(locate(&input, &ok_probe), Err(PrintError::NotFound));
    }

    #[test]
    fn settings_file_with_other_tables_still_gives_the_print_path() {
        let tmp = tempfile::tempdir().unwrap();
        let program = fake(tmp.path(), "p");
        std::fs::write(
            tmp.path().join("settings.toml"),
            format!(
                "mode = \"notify\"\n[print]\npath = {:?}\n",
                program.display().to_string()
            ),
        )
        .unwrap();
        let input = LocateInput {
            settings_dir: Some(tmp.path().to_path_buf()),
            ..LocateInput::default()
        };
        assert_eq!(locate(&input, &ok_probe).unwrap().path, program);
    }

    #[test]
    fn relative_env_value_is_refused() {
        let input = LocateInput {
            env: Some("bin/freemapper-print".into()),
            ..LocateInput::default()
        };
        assert_eq!(
            locate(&input, &ok_probe),
            Err(PrintError::RelativePath("bin/freemapper-print".into()))
        );
    }

    #[test]
    fn a_named_path_that_does_not_exist_is_an_error_not_a_fall_through() {
        let tmp = tempfile::tempdir().unwrap();
        let gone = tmp.path().join("gone");
        let input = LocateInput {
            option: Some(gone.clone()),
            exe_dir: Some(tmp.path().to_path_buf()),
            ..LocateInput::default()
        };
        assert_eq!(locate(&input, &ok_probe), Err(PrintError::Missing(gone)));
    }

    #[cfg(unix)]
    #[test]
    fn non_executable_file_is_skipped_with_not_executable_error_when_it_is_the_only_one() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let bad = fake(tmp.path(), "p");
        std::fs::set_permissions(&bad, std::fs::Permissions::from_mode(0o644)).unwrap();
        let input = LocateInput {
            option: Some(bad.clone()),
            ..LocateInput::default()
        };
        assert_eq!(
            locate(&input, &ok_probe),
            Err(PrintError::NotExecutable(bad.clone()))
        );
        // A working copy further down wins.
        let good_dir = tmp.path().join("good");
        std::fs::create_dir(&good_dir).unwrap();
        let good = fake(&good_dir, &program_in(Path::new("")).to_string_lossy());
        let input = LocateInput {
            option: Some(bad),
            exe_dir: Some(good_dir),
            ..LocateInput::default()
        };
        assert_eq!(locate(&input, &ok_probe).unwrap().path, good);
    }

    #[test]
    fn too_old_names_both_versions() {
        let tmp = tempfile::tempdir().unwrap();
        let old = fake(tmp.path(), "p");
        let input = LocateInput {
            option: Some(old),
            ..LocateInput::default()
        };
        let probe = |_: &Path| Ok("freemapper-print 0.14.0\n".to_string());
        assert_eq!(
            locate(&input, &probe),
            Err(PrintError::TooOld {
                found: v(0, 14, 0),
                needed: v(0, 15, 0)
            })
        );
    }

    #[test]
    fn unreadable_version() {
        let tmp = tempfile::tempdir().unwrap();
        let odd = fake(tmp.path(), "p");
        let input = LocateInput {
            option: Some(odd.clone()),
            ..LocateInput::default()
        };
        let probe = |_: &Path| Ok("hello".to_string());
        assert_eq!(
            locate(&input, &probe),
            Err(PrintError::VersionUnreadable(odd.clone()))
        );
        let failing = |_: &Path| Err(io::Error::other("no"));
        assert_eq!(
            locate(&input, &failing),
            Err(PrintError::VersionUnreadable(odd))
        );
    }

    #[test]
    fn map_or_project_folder_is_never_searched() {
        // The input has no field for the map or project folder; a relative PATH entry such as `.` is
        // ignored, so a program in the current folder is not found.
        let tmp = tempfile::tempdir().unwrap();
        fake(tmp.path(), &program_in(Path::new("")).to_string_lossy());
        let input = LocateInput {
            path_var: Some(".".into()),
            ..LocateInput::default()
        };
        let here = std::env::current_dir().unwrap();
        assert!(!program_in(&here).exists());
        assert_eq!(locate(&input, &ok_probe), Err(PrintError::NotFound));
    }

    #[cfg(unix)]
    #[test]
    fn probe_version_reads_stdout_and_stops_a_missing_program() {
        let tmp = tempfile::tempdir().unwrap();
        let script = tmp.path().join("p");
        std::fs::write(&script, "#!/bin/sh\necho \"freemapper-print 0.15.0\"\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            parse_version(&probe_version(&script).unwrap()),
            Some(v(0, 15, 0))
        );
        assert!(probe_version(&tmp.path().join("missing")).is_err());
    }
}
