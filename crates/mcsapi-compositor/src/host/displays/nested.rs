//! The displays of a session that runs in a window: one, the size of the
//! window. `MCSAPI_DISPLAYS=1600x900,1280x1024` splits the window into as
//! many instead, to try an arrangement without the monitors.

use mcsapi_shell::{Display, DisplayIdentity, DisplayLayout, DisplayMode};

/// The displays a window stands in for.
pub(super) struct Nested {
    window: (i32, i32),
    /// Those asked for, each with its modes.
    asked: Vec<Display>,
    layout: DisplayLayout,
}

impl Nested {
    pub(super) fn new(window: (i32, i32)) -> Self {
        let asked = std::env::var("MCSAPI_DISPLAYS").unwrap_or_default();
        Self {
            window,
            asked: Self::parse(&asked),
            layout: DisplayLayout::default(),
        }
    }

    pub(super) fn arrange(&mut self, layout: DisplayLayout) {
        self.layout = layout;
    }

    pub(super) fn resize(&mut self, window: (i32, i32)) {
        self.window = window;
    }

    /// The displays as they are arranged.
    pub(super) fn displays(&self, refresh_mhz: u32) -> Vec<Display> {
        if !self.asked.is_empty() {
            return self.layout.arrange(self.asked.clone());
        }
        let window = Display::new(
            "window".to_owned(),
            DisplayIdentity::default(),
            vec![DisplayMode::new(self.window, refresh_mhz)],
        );
        DisplayLayout::default().arrange(vec![window])
    }

    fn parse(asked: &str) -> Vec<Display> {
        let sizes = asked.split(',').filter_map(|size| {
            let (width, height) = size.trim().split_once('x')?;
            Some((width.parse().ok()?, height.parse().ok()?))
        });
        sizes
            .zip(1..)
            .map(|(size, number)| {
                let smaller = [(1920, 1080), (1280, 1024), (1280, 720), (1024, 768)];
                let fits = |at: &(i32, i32)| at.0 <= size.0 && at.1 <= size.1 && *at != size;
                let others = smaller.into_iter().filter(fits);
                let modes = [(size, 60_000), (size, 120_000)]
                    .into_iter()
                    .chain(others.map(|size| (size, 60_000)));
                let name = format!("Virtual {number}");
                Display::new(
                    format!("Virtual-{number}"),
                    DisplayIdentity::new("VRT".to_owned(), name, number.to_string()),
                    modes
                        .map(|(size, rate)| DisplayMode::new(size, rate))
                        .collect(),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
