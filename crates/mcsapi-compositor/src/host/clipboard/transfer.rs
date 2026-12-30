//! Moving a selection through pipes: how many at once, and for how long.

use std::{
    fs::File,
    io::{self, Read},
    os::fd::OwnedFd,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{OFlags, fcntl_getfl, fcntl_setfl},
};
use tracing::warn;

pub(super) const MAX_SELECTION_TRANSFERS: usize = 4;

static ACTIVE_SELECTION_TRANSFERS: AtomicUsize = AtomicUsize::new(0);

pub(super) struct SelectionTransferGuard;

impl SelectionTransferGuard {
    pub(super) fn acquire() -> Option<Self> {
        let mut active = ACTIVE_SELECTION_TRANSFERS.load(Ordering::Relaxed);
        loop {
            if active >= MAX_SELECTION_TRANSFERS {
                return None;
            }
            match ACTIVE_SELECTION_TRANSFERS.compare_exchange_weak(
                active,
                active + 1,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(Self),
                Err(current) => active = current,
            }
        }
    }
}

impl Drop for SelectionTransferGuard {
    fn drop(&mut self) {
        ACTIVE_SELECTION_TRANSFERS.fetch_sub(1, Ordering::Release);
    }
}

/// A pipe for a transfer, its read end first.
pub(super) fn pipe() -> Option<(OwnedFd, OwnedFd)> {
    match io::pipe() {
        Ok((read, write)) => Some((read.into(), write.into())),
        Err(error) => {
            warn!(%error, "cannot open a pipe for the clipboard");
            None
        }
    }
}

pub(super) fn set_nonblocking(fd: &OwnedFd) -> io::Result<()> {
    fcntl_setfl(fd, fcntl_getfl(fd)? | OFlags::NONBLOCK)?;
    Ok(())
}

/// Waits until one of `descriptors` is ready, for `remaining` but at least a
/// millisecond. Returns how many are.
pub(super) fn wait_for(descriptors: &mut [PollFd<'_>], remaining: Duration) -> io::Result<usize> {
    let timeout = Timespec::try_from(remaining.max(Duration::from_millis(1)))
        .map_err(|_| io::ErrorKind::InvalidInput)?;
    Ok(poll(descriptors, Some(&timeout))?)
}

/// Reads every pipe to its end, all at once, since a client may write them
/// in any order and a full pipe would hold up the others. A type that is
/// not finished by the deadline is left out, and nothing is returned once
/// the total passes `limit`.
pub(super) fn read_all(
    reads: Vec<(String, OwnedFd)>,
    timeout: Duration,
    limit: usize,
) -> Vec<(String, Vec<u8>)> {
    let deadline = Instant::now() + timeout;
    let order: Vec<String> = reads.iter().map(|(mime, _)| mime.clone()).collect();
    let mut open: Vec<(String, File, Vec<u8>)> = reads
        .into_iter()
        .filter(|(_, fd)| set_nonblocking(fd).is_ok())
        .map(|(mime, fd)| (mime, File::from(fd), Vec::new()))
        .collect();
    let mut finished = Vec::new();
    let mut total = 0;
    let mut chunk = vec![0; 64 << 10];
    while !open.is_empty() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let mut descriptors: Vec<PollFd<'_>> = open
            .iter()
            .map(|(_, file, _)| PollFd::new(file, PollFlags::IN))
            .collect();
        match wait_for(&mut descriptors, remaining) {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
        let woken: Vec<bool> = descriptors
            .iter()
            .map(|descriptor| !descriptor.revents().is_empty())
            .collect();
        // Back to front, so removing one leaves the rest where they were.
        for i in (0..open.len()).rev() {
            if !woken[i] {
                continue;
            }
            let (_, file, bytes) = &mut open[i];
            let ended = loop {
                match file.read(&mut chunk) {
                    Ok(0) => break true,
                    Ok(n) => {
                        total += n;
                        bytes.extend_from_slice(&chunk[..n]);
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break false,
                    Err(_) => break true,
                }
                if total > limit {
                    return Vec::new();
                }
            };
            if ended {
                let (mime, _, bytes) = open.remove(i);
                finished.push((mime, bytes));
            }
        }
    }
    // In the order they were asked for, which is the order of preference.
    finished.sort_by_key(|(mime, _)| order.iter().position(|m| m == mime));
    finished
}
