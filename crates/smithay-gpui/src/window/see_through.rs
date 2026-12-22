//! Real transparency from a renderer that only draws opaque pictures.

use gpui::{
    BorderStyle, Bounds, ContentMask, Corners, DevicePixels, Edges, Hsla, Quad, ScaledPixels,
    Scene, Size, point, size, white,
};

use super::surface::Surface;
use crate::Frame;

impl Surface {
    /// Draws a window that lets what is behind it show.
    ///
    /// GPUI's headless renderer draws no alpha, only the scene over black.
    /// Drawing it over white too tells how much of the backdrop shows in
    /// each pixel, which is its transparency.
    pub(crate) fn draw_see_through(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
        scale: f32,
    ) -> anyhow::Result<Frame> {
        let mut frame = self.draw(scene, size, scale)?;
        if frame.rgba.starts_with(&[0, 0, 0]) {
            let over_white = Self::over_white(scene, size);
            frame.uncover(&self.draw(&over_white, size, scale)?);
        }
        // The app painted its corner, so that colour is its backdrop.
        if frame.rgba.get(3) == Some(&u8::MAX) {
            frame.see_through();
        }
        Ok(frame)
    }

    fn over_white(scene: &Scene, area: Size<DevicePixels>) -> Scene {
        // A pixel larger on every side, so no edge of it is smoothed.
        let side = |length: DevicePixels| ScaledPixels::from(length + DevicePixels(2));
        let bounds = Bounds::new(
            point(ScaledPixels::from(-1.), ScaledPixels::from(-1.)),
            size(side(area.width), side(area.height)),
        );
        let mut backdrop = Scene::default();
        backdrop.insert_primitive(Quad {
            order: 0,
            border_style: BorderStyle::default(),
            bounds,
            content_mask: ContentMask { bounds },
            background: white().into(),
            border_color: Hsla::default(),
            corner_radii: Corners::default(),
            border_widths: Edges::default(),
        });
        backdrop.replay(0..scene.len(), scene);
        backdrop.finish();
        backdrop
    }
}

impl Frame {
    /// Gives this picture, drawn over black, its transparency from the same
    /// one drawn over white. What it drew over black is premultiplied
    /// already.
    fn uncover(&mut self, over_white: &Self) {
        let (black, _) = self.rgba.as_chunks_mut::<4>();
        let (white, _) = over_white.rgba.as_chunks::<4>();
        for (pixel, white) in black.iter_mut().zip(white) {
            let shows = (0..3)
                .map(|channel| white[channel].saturating_sub(pixel[channel]))
                .min()
                .unwrap_or_default();
            pixel[3] = u8::MAX - shows;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Frame;

    fn frame(rgba: &[u8]) -> Frame {
        Frame {
            width: u32::try_from(rgba.len() / 4).expect("a short row"),
            height: 1,
            scale: 1.0,
            rgba: rgba.to_vec(),
        }
    }

    #[test]
    fn the_backdrop_becomes_transparent_and_the_rest_stays() {
        let mut keyed = frame(&[30, 40, 50, 255, 200, 210, 220, 255, 30, 40, 50, 255]);
        keyed.see_through();
        assert_eq!(
            keyed.rgba,
            [0, 0, 0, 0, 200, 210, 220, 255, 0, 0, 0, 0],
            "the corner's colour goes, anything else is kept"
        );
    }

    #[test]
    fn what_shows_of_the_backdrop_is_the_transparency() {
        let mut picture = frame(&[0, 0, 0, 255, 100, 0, 0, 255, 9, 8, 7, 255]);
        picture.uncover(&frame(&[
            255, 255, 255, 255, 255, 155, 155, 255, 9, 8, 7, 255,
        ]));
        assert_eq!(picture.rgba, [0, 0, 0, 0, 100, 0, 0, 100, 9, 8, 7, 255]);
    }
}
