//! Runs `deploy/update.sh` with a stand-in for Docker, because a mistake there can leave the Pi without
//! Papfit. Only on Linux, because macOS lacks some of the commands that the Pi has.
#![cfg(target_os = "linux")]

use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

use tempfile::TempDir;

/// Writes down what it is asked to do. Versions in `broken` don't start, and `exec` only works while
/// the file `running` exists. When asked to do what is in `power-cut`, it kills the script.
const DOCKER: &str = r#"#!/usr/bin/env bash
version=$(sed -n 's/^PAPFIT_VERSION=//p' .env)
echo "$version: $*" >>log
if [[ -f power-cut && "$*" == *"$(<power-cut)"* ]]; then
	rm power-cut
	kill -9 $PPID
	exit 1
fi
[[ -f no-docker ]] && exit 1
case "$*" in
	"compose exec"*" --version") [[ -f running ]] && echo "papfit $(<running)"; exit ;;
	"compose exec"*) [[ -f running ]] || exit 1 ;;&
	*" backup") echo "a log line"; echo x >>backups; echo "/data/backups/papfit-$(wc -l <backups).db" ;;
	"compose up"*) ! grep -qx "$version" broken ;;
esac
"#;

struct Pi(TempDir);

impl Pi {
    fn new(broken: &str) -> Self {
        let pi = Self(TempDir::new().unwrap());
        for dir in ["deploy", "bin"] {
            fs::create_dir(pi.path().join(dir)).unwrap();
        }
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("deploy/update.sh");
        // Keeps the permission to run it, because the script also calls itself.
        fs::copy(script, pi.path().join("deploy/update.sh")).unwrap();
        pi.write("bin/docker", DOCKER);
        let executable = fs::Permissions::from_mode(0o755);
        fs::set_permissions(pi.path().join("bin/docker"), executable).unwrap();
        pi.write(".env", "PAPFIT_VERSION=1.0.0\nPAPFIT_UID=1000\n");
        pi.write("broken", broken);
        pi.write("running", "1.0.0");
        pi
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.path().join(file), text).unwrap();
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path().join(file)).unwrap_or_default()
    }

    /// Returns the exit code, or nothing if the script was killed.
    fn update(&self, argument: &str) -> Option<i32> {
        let path = format!("{}/bin:{}", self.path().display(), env!("PATH"));
        let output = Command::new("bash")
            .arg(self.path().join("deploy/update.sh"))
            .arg(argument)
            .env("PATH", path)
            .output()
            .unwrap();
        output.status.code()
    }

    fn assert_finished(&self, version: &str) {
        let env = format!("PAPFIT_VERSION={version}\nPAPFIT_UID=1000\n");
        assert_eq!(self.read(".env"), env);
        assert!(!self.path().join(".update-progress").exists());
        let log = self.read("log");
        let last_start = log.lines().rfind(|l| l.contains("compose up")).unwrap();
        assert!(last_start.starts_with(version), "{log}");
    }

    fn restores(&self) -> usize {
        self.read("log").matches("papfit restore").count()
    }
}

#[test]
fn a_working_version_is_installed() {
    let pi = Pi::new("");
    assert_eq!(pi.update("--resume"), Some(0));
    assert_eq!(pi.read("log"), "", "there is nothing to resume");
    assert_eq!(pi.update("v1.1.0"), Some(0));
    pi.assert_finished("1.1.0");
    assert_eq!(pi.restores(), 0);
}

#[test]
fn a_broken_version_is_undone_and_remembered() {
    let pi = Pi::new("1.1.0");
    assert_eq!(pi.update("1.1.0"), Some(2));
    pi.assert_finished("1.0.0");
    assert_eq!(pi.restores(), 1);
    assert_eq!(pi.read(".failed-version"), "1.1.0\n");
}

#[test]
fn a_version_that_keeps_crashing_can_be_updated() {
    let pi = Pi::new("1.0.0");
    fs::remove_file(pi.path().join("running")).unwrap();
    assert_eq!(pi.update("1.1.0"), Some(0));
    pi.assert_finished("1.1.0");
}

#[test]
fn when_no_version_starts_the_next_release_can_still_be_installed() {
    let pi = Pi::new("1.0.0\n1.1.0");
    assert_eq!(pi.update("1.1.0"), Some(1));
    pi.assert_finished("1.0.0");
    assert_eq!(pi.update("1.2.0"), Some(0));
    pi.assert_finished("1.2.0");
}

#[test]
fn an_interrupted_update_is_finished() {
    for (broken, power_cut, version, restores) in [
        ("", "compose up", "1.1.0", 0),
        ("1.1.0", "compose up", "1.0.0", 1),
        ("1.1.0", "compose down", "1.0.0", 1),
        // Its answer never came, so it is restored again.
        ("1.1.0", "papfit restore", "1.0.0", 2),
    ] {
        let pi = Pi::new(broken);
        pi.write("power-cut", power_cut);
        assert_eq!(pi.update("1.1.0"), None, "{power_cut}");
        pi.update("--resume");
        pi.assert_finished(version);
        assert_eq!(pi.restores(), restores, "{power_cut}");
    }
}

#[test]
fn entries_made_after_a_power_cut_are_kept() {
    let pi = Pi::new("1.1.0");
    pi.write("power-cut", "compose up");
    pi.update("1.1.0");
    // Docker has started the old version again, so the first backup is out of date.
    pi.update("--resume");
    pi.assert_finished("1.0.0");
    assert!(pi.read("log").contains("restore /data/backups/papfit-2.db"));

    let pi = Pi::new("1.1.0");
    pi.write("power-cut", "compose down");
    pi.update("1.1.0");
    pi.update("--resume");
    assert!(pi.read("log").contains("restore /data/backups/papfit-1.db"));
}

#[test]
fn a_version_is_not_blamed_when_docker_fails() {
    let pi = Pi::new("");
    pi.write("power-cut", "compose up");
    pi.update("1.1.0");
    pi.write("no-docker", "");
    assert_eq!(pi.update("--resume"), Some(1));
    assert_eq!(pi.update("1.2.0"), Some(1));
    assert_eq!(pi.read(".failed-version"), "");
    fs::remove_file(pi.path().join("no-docker")).unwrap();
    assert_eq!(pi.update("--resume"), Some(0));
    pi.assert_finished("1.1.0");
}

#[test]
fn an_explicit_version_is_installed_after_an_interrupted_one() {
    let pi = Pi::new("");
    pi.write("power-cut", "compose up");
    pi.update("1.1.0");
    pi.write(".failed-version", "1.3.0\n");
    assert_eq!(pi.update("1.2.0"), Some(0));
    pi.assert_finished("1.2.0");
    assert_eq!(pi.read(".failed-version"), "1.3.0\n", "still broken");
}

#[test]
fn a_power_cut_before_the_update_changes_nothing() {
    let pi = Pi::new("");
    pi.write("power-cut", "compose pull");
    pi.update("1.1.0");
    assert_eq!(pi.read(".env"), "PAPFIT_VERSION=1.0.0\nPAPFIT_UID=1000\n");
    assert_eq!(pi.update("--resume"), Some(0));
    assert_eq!(pi.update("1.1.0"), Some(0));
    pi.assert_finished("1.1.0");
}

#[test]
fn nothing_changes_without_a_backup() {
    let pi = Pi::new("");
    pi.write("bin/docker", &DOCKER.replace("/data/backups/", ""));
    assert_eq!(pi.update("1.1.0"), Some(1));
    assert_eq!(pi.read(".env"), "PAPFIT_VERSION=1.0.0\nPAPFIT_UID=1000\n");
    assert!(!pi.read("log").contains("compose up"));
}
