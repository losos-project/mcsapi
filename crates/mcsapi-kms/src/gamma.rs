//! The displays' gamma ramps.

use std::io;

use smithay::{
    backend::drm::DrmDevice,
    reexports::drm::control::{Device as _, crtc},
};
use tracing::warn;

use super::{Kms, displays::Display};

impl Kms {
    /// Entries per channel in the output's gamma ramp; none where its CRTC
    /// has no ramp.
    #[must_use]
    pub fn gamma_size(&self) -> Option<u32> {
        self.displays
            .first()
            .and_then(|d| crtc_gamma_size(&self.drm, d.crtc()))
    }

    /// Sets every display's gamma ramp: `gamma_size` entries of red, then
    /// green, then blue, resampled to each display's own ramp. `None` puts
    /// back the ramps the first one replaced.
    /// # Errors
    /// When the output has no ramp, or `ramp` has another length or is refused.
    pub fn set_gamma(&mut self, ramp: Option<&[u16]>) -> io::Result<()> {
        let Some(n) = self.gamma_size().map(|n| n as usize) else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        if ramp.is_some_and(|ramp| ramp.len() != 3 * n) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        for (i, display) in self.displays.iter_mut().enumerate() {
            let result = set_crtc_gamma(&self.drm, display, ramp);
            match result {
                Err(e) if i == 0 => return Err(e),
                Err(e) => {
                    let connector = display.connector();
                    warn!(?connector, error = %e, "cannot set the gamma ramp");
                }
                Ok(()) => {}
            }
        }
        Ok(())
    }
}

fn crtc_gamma_size(drm: &DrmDevice, crtc: crtc::Handle) -> Option<u32> {
    drm.get_crtc(crtc)
        .ok()
        .map(|c| c.gamma_length())
        .filter(|&n| n > 0)
}

/// Sets `display`'s gamma ramp from `ramp`, resampled to its own length,
/// or puts back the one it replaced.
fn set_crtc_gamma(drm: &DrmDevice, display: &mut Display, ramp: Option<&[u16]>) -> io::Result<()> {
    let Some(n) = crtc_gamma_size(drm, display.crtc()).map(|n| n as usize) else {
        return Err(io::ErrorKind::Unsupported.into());
    };
    let ramp = match ramp {
        Some(ramp) => {
            if display.replaced_gamma.is_none() {
                let mut old = vec![0; 3 * n];
                let (red, rest) = old.split_at_mut(n);
                let (green, blue) = rest.split_at_mut(n);
                drm.get_gamma(display.crtc(), red, green, blue)?;
                display.replaced_gamma = Some(old);
            }
            resample(ramp, n)
        }
        None => match display.replaced_gamma.take() {
            Some(old) => old,
            None => return Ok(()),
        },
    };
    let (red, rest) = ramp.split_at(n);
    let (green, blue) = rest.split_at(n);
    drm.set_gamma(display.crtc(), red, green, blue)
}

/// A ramp of three channels, each `ramp.len() / 3` entries, as three of `n`
/// entries each, by the nearest entry.
fn resample(ramp: &[u16], n: usize) -> Vec<u16> {
    let from = ramp.len() / 3;
    if from == n || from == 0 {
        return ramp.to_vec();
    }
    (0..3)
        .flat_map(|channel| {
            let channel = &ramp[channel * from..(channel + 1) * from];
            (0..n).map(move |i| channel[(i * (from - 1) + (n - 1) / 2) / (n - 1).max(1)])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gamma_ramp_is_resampled_to_each_display() {
        let ramp: Vec<u16> = [0, 100, 200, 300].repeat(3);
        assert_eq!(resample(&ramp, 4), ramp);
        assert_eq!(resample(&ramp, 2), [0, 300].repeat(3));
        let up = resample(&ramp, 7);
        assert_eq!(up.len(), 21);
        assert_eq!((up[0], up[6]), (0, 300));
    }
}
