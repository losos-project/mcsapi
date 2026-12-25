//! Transfers, with a client at the other end that is slow or silent.

use std::{
    fs::File,
    io::{self, Write},
    time::Duration,
};

use super::{
    MAX_KEPT_BYTES,
    transfer::{MAX_SELECTION_TRANSFERS, SelectionTransferGuard, pipe, read_all},
    write::write_selection,
};

#[test]
fn clipboard_transfers_are_bounded() {
    let guards: Vec<_> = (0..MAX_SELECTION_TRANSFERS)
        .map(|_| SelectionTransferGuard::acquire().unwrap())
        .collect();
    assert!(SelectionTransferGuard::acquire().is_none());
    drop(guards);
    assert!(SelectionTransferGuard::acquire().is_some());
}

#[test]
fn stalled_clipboard_write_times_out() {
    let (_read, write) = pipe().unwrap();
    let error =
        write_selection(write, &vec![0; 1024 * 1024], Duration::from_millis(20)).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
}

#[test]
fn reads_every_type_whatever_order_they_come_in() {
    let (read_a, write_a) = pipe().unwrap();
    let (read_b, write_b) = pipe().unwrap();
    // The second type is written first, and more than a pipe holds, so
    // reading the first to its end before starting the second would
    // never finish.
    let writer = std::thread::spawn(move || {
        File::from(write_b)
            .write_all(&vec![b'b'; 256 << 10])
            .unwrap();
        File::from(write_a).write_all(b"a").unwrap();
    });
    let read = read_all(
        vec![("a".into(), read_a), ("b".into(), read_b)],
        Duration::from_secs(5),
        MAX_KEPT_BYTES,
    );
    writer.join().unwrap();
    let mut names: Vec<_> = read.iter().map(|(m, b)| (m.as_str(), b.len())).collect();
    names.sort_unstable();
    assert_eq!(names, [("a", 1), ("b", 256 << 10)]);
}

#[test]
fn a_silent_client_is_left_out_by_the_deadline() {
    let (read_a, write_a) = pipe().unwrap();
    let (read_b, _write_b) = pipe().unwrap();
    File::from(write_a).write_all(b"text").unwrap();
    let read = read_all(
        vec![("a".into(), read_a), ("b".into(), read_b)],
        Duration::from_millis(50),
        MAX_KEPT_BYTES,
    );
    assert_eq!(read, [("a".to_owned(), b"text".to_vec())]);
}

#[test]
fn a_selection_over_the_limit_is_not_kept() {
    let (read, write) = pipe().unwrap();
    let writer = std::thread::spawn(move || {
        let _ = File::from(write).write_all(&vec![0; 1 << 20]);
    });
    let read = read_all(vec![("a".into(), read)], Duration::from_secs(5), 1000);
    assert_eq!(read.len(), 0);
    writer.join().unwrap();
}
