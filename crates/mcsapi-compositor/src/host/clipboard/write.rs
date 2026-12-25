//! Writing a selection the host holds to the client that pastes it.

use std::{
    fs::File,
    io::{self, Write as _},
    os::fd::OwnedFd,
    time::{Duration, Instant},
};

use rustix::event::{PollFd, PollFlags};

use super::transfer::{set_nonblocking, wait_for};

pub(super) fn write_selection(fd: OwnedFd, text: &[u8], timeout: Duration) -> io::Result<()> {
    set_nonblocking(&fd)?;
    let mut pipe = File::from(fd);
    let deadline = Instant::now() + timeout;
    let mut remaining = text;
    while !remaining.is_empty() {
        if Instant::now() >= deadline {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        match pipe.write(remaining) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero)),
            Ok(written) => {
                remaining = &remaining[written..];
                continue;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }

        let remaining_time = deadline.saturating_duration_since(Instant::now());
        if remaining_time.is_zero() {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        let mut descriptors = [PollFd::new(&pipe, PollFlags::OUT)];
        match wait_for(&mut descriptors, remaining_time) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::TimedOut)),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
        let [descriptor] = descriptors;
        if descriptor
            .revents()
            .intersects(PollFlags::ERR | PollFlags::HUP | PollFlags::NVAL)
        {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
    }
    Ok(())
}
