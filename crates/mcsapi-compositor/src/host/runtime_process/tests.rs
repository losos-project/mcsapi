//! Programs started with a connection, and what they find.
//!
//! They answer with how they exit: dash cannot write to a descriptor of two
//! digits, which the connection may be.

use std::{
    io::{self, Read as _},
    os::{fd::AsRawFd as _, unix::net::UnixStream},
    time::Duration,
};

use rustix::process::Signal;

use super::{Environment, RuntimeProcess};

/// Runs `script` in a shell, and returns our end of its connection.
fn shell(script: &str) -> (RuntimeProcess, UnixStream) {
    let (ours, theirs) = UnixStream::pair().unwrap();
    ours.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let socket = std::fs::read_link(format!("/proc/self/fd/{}", theirs.as_raw_fd())).unwrap();
    let environment = Environment::inherited()
        .with("CONNECTION", &socket)
        .with("TAKEN", "x")
        .without("TAKEN");
    let arguments = ["-c".to_owned(), script.to_owned()];
    let process = RuntimeProcess::start("sh", &arguments, environment, &theirs).unwrap();
    (process, ours)
}

/// Whether `script` succeeds. It hangs up as it exits.
fn succeeds(script: &str) -> bool {
    let (mut process, mut connection) = shell(script);
    connection.read_to_end(&mut Vec::new()).unwrap();
    std::iter::repeat_with(|| {
        std::thread::sleep(Duration::from_millis(5));
        process.succeeded()
    })
    .take(1000)
    .flatten()
    .next()
    .unwrap()
}

#[test]
fn it_has_its_connection_and_environment() {
    let open = "[ \"$(readlink /proc/self/fd/$WAYLAND_SOCKET)\" = \"$CONNECTION\" ]";
    assert!(succeeds(&format!("{open} && [ -z \"${{TAKEN+set}}\" ]")));
}

/// What this process ignores, as a bit for each signal.
fn ignored() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let ignored = status.lines().find_map(|line| line.strip_prefix("SigIgn:"));
    u64::from_str_radix(ignored.unwrap().trim(), 16).unwrap()
}

#[test]
fn it_ignores_and_blocks_no_signal() {
    // A Rust program ignores SIGPIPE, which is not passed on. Whatever
    // started the tests may have others ignored, as CI's runner does.
    let sigpipe = 1 << (Signal::PIPE.as_raw() - 1);
    assert_ne!(ignored() & sigpipe, 0);
    // Some versions of glibc leave 32 and 33, which it uses itself, ignored
    // in what `posix_spawn` starts.
    let glibc = 0b11 << 31;
    let without = ignored() & !sigpipe & !glibc;
    let with = without | glibc;
    assert!(succeeds(&format!(
        "grep -qxE 'SigIgn:.({without:016x}|{with:016x})' /proc/self/status &&
            grep -qx 'SigBlk:.0*' /proc/self/status"
    )));
}

#[test]
fn how_it_exited_is_known_once_it_did() {
    assert!(succeeds("exit 0"));
    assert!(!succeeds("exit 3"));
    assert!(!succeeds("kill -9 $$"));
}

#[test]
fn ending_it_closes_its_connection() {
    let (mut process, mut connection) = shell("exec sleep 60");
    assert_eq!(process.succeeded(), None);
    process.end();
    assert_eq!(process.succeeded(), Some(false));
    assert_eq!(connection.read(&mut [0]).unwrap(), 0);
}

#[test]
fn a_missing_program_is_an_error() {
    let (_ours, theirs) = UnixStream::pair().unwrap();
    let started = RuntimeProcess::start("no-such-program", &[], Environment::inherited(), &theirs);
    assert_eq!(started.err().unwrap().kind(), io::ErrorKind::NotFound);
}
