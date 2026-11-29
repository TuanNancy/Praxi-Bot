//! Health item for the daemon's *effective* PATH and working directory.
//!
//! `bot doctor` run in a terminal sees that terminal's PATH. A daemon started
//! from the old systemd unit can have a different one, so a bot's `shell_run`
//! cannot find CLIs installed under `~/.local/bin`. This check reports the
//! daemon process's own view, without printing the whole PATH into a support
//! report.

use std::path::{Path, PathBuf};

use super::Check;

/// Facts about the running process, injected so the check is pure in tests.
pub struct Facts<'a> {
    /// Directories from the process's `PATH`, in order.
    pub path_dirs: &'a [PathBuf],
    /// The process's working directory, when the OS reports one.
    pub cwd: Option<&'a Path>,
    /// Directories the installed service expects on `PATH`.
    pub expected: &'a [PathBuf],
    /// Whether this daemon was installed as a service.
    pub service: bool,
}

fn on_path(path_dirs: &[PathBuf], dir: &Path) -> bool {
    let canon = std::fs::canonicalize(dir).ok();
    path_dirs.iter().any(|entry| {
        entry == dir
            || canon
                .as_ref()
                .zip(std::fs::canonicalize(entry).ok())
                .is_some_and(|(a, b)| a == &b)
    })
}

/// Check the daemon's own PATH and working directory.
#[must_use]
pub fn check(facts: &Facts<'_>) -> Check {
    const ID: &str = "daemon_path";
    const NAME: &str = "daemon path";

    if !facts.service {
        return Check::skipped(
            ID,
            NAME,
            "only checked for the installed service (a terminal daemon uses the terminal's PATH)",
        );
    }

    let cwd = facts
        .cwd
        .map_or_else(|| "unavailable".to_owned(), |p| p.display().to_string());
    let detail = format!(
        "{} PATH entries; working directory {cwd}",
        facts.path_dirs.len()
    );

    // Only report directories that actually exist. A missing optional runtime
    // is covered by the `node / npm` row, not by this one.
    let missing: Vec<&PathBuf> = facts
        .expected
        .iter()
        .filter(|dir| dir.is_dir() && !on_path(facts.path_dirs, dir))
        .collect();
    if missing.is_empty() {
        return Check::ok(ID, NAME, format!("{detail}; expected folders present"));
    }

    let names = missing
        .iter()
        .map(|dir| dir.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Check::warn(
        ID,
        NAME,
        format!("{detail}; service PATH is missing {names}"),
        "re-run the Praxi installer with --update to restore the unit PATH, or add a systemd drop-in that extends PATH (a drop-in must not replace the whole PATH)",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs(path: &[&str]) -> Vec<PathBuf> {
        path.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn terminal_daemon_is_skipped() {
        let check = check(&Facts {
            path_dirs: &dirs(&["/usr/bin"]),
            cwd: None,
            expected: &dirs(&["/missing"]),
            service: false,
        });
        assert_eq!(check.status, super::super::Status::Skipped);
        assert!(check.hint.is_none());
    }

    #[test]
    fn existing_expected_dir_on_path_is_ok() {
        let dir = tempfile::tempdir().unwrap();
        let expected = vec![dir.path().to_path_buf()];
        let check = check(&Facts {
            path_dirs: &expected,
            cwd: Some(dir.path()),
            expected: &expected,
            service: true,
        });
        assert_eq!(check.status, super::super::Status::Ok, "{}", check.detail);
        assert!(check.detail.contains("working directory"));
    }

    #[test]
    fn missing_existing_dir_is_a_warning_with_a_fix() {
        let dir = tempfile::tempdir().unwrap();
        let expected = vec![dir.path().to_path_buf()];
        let check = check(&Facts {
            path_dirs: &dirs(&["/usr/bin"]),
            cwd: Some(dir.path()),
            expected: &expected,
            service: true,
        });
        assert_eq!(check.status, super::super::Status::Warn);
        assert!(check.detail.contains("missing"));
        assert!(
            check
                .hint
                .as_deref()
                .is_some_and(|h| h.contains("--update"))
        );
    }

    #[test]
    fn nonexistent_optional_dir_does_not_warn() {
        let absent = dirs(&["/definitely/not/a/real/praxi/dir"]);
        let check = check(&Facts {
            path_dirs: &dirs(&["/usr/bin"]),
            cwd: None,
            expected: &absent,
            service: true,
        });
        assert_eq!(check.status, super::super::Status::Ok, "{}", check.detail);
    }
}
