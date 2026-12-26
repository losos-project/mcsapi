//! Moving a selection through pipes: how many at once, and for how long.

use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsRawFd, OwnedFd},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

use mcsapi_nearest::Nearest as _;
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
    let raw_fd = fd.as_raw_fd();
    // SAFETY: fcntl is called with a valid owned file descriptor.
    let flags = unsafe { libc::fcntl(raw_fd, libc::F_GETFL) };
    if flags == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fcntl is called with a valid owned file descriptor and its existing flags.
    if unsafe { libc::fcntl(raw_fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// How long `poll` may wait, in milliseconds: at least one.
pub(super) fn poll_timeout(remaining: Duration) -> i32 {
    remaining.as_millis().max(1).nearest()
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
        let mut descriptors: Vec<libc::pollfd> = open
            .iter()
            .map(|(_, file, _)| libc::pollfd {
                fd: file.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        // SAFETY: descriptors holds initialized pollfds for files that stay open.
        let woken = unsafe {
            libc::poll(
                descriptors.as_mut_ptr(),
                descriptors.len() as libc::nfds_t,
                poll_timeout(remaining),
            )
        };
        if woken == -1 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        // Back to front, so removing one leaves the rest where they were.
        for i in (0..open.len()).rev() {
            if descriptors[i].revents == 0 {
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
