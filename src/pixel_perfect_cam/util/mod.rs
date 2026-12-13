use super::*;

impl PixelPerfectCameraConfig {
    /// Where `area` is in pixels
    pub fn zoom_required_to_encompass_area(&self, area: Vec2) -> f32 {
        let x = self.game_width / area.x;
        x.min(self.game_height / area.y)
    }
}
