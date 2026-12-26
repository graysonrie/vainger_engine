use super::*;

/// Builds an upright capsule that fills a `width` x `height` box.
/// If `height` is smaller than `width`, the result is a circle `width` wide.
pub const fn capsule_from_size(width: f32, height: f32) -> Capsule2d {
  let radius = width / 2.;
  let length = height - width;
  Capsule2d::new(radius, if length > 0. { length } else { 0. })
}

pub const fn circle_radius_from_size(width: f32, height: f32) -> f32 {
  width.min(height) / 2.
}

pub trait Capsule2dExt {
    fn height(&self) -> f32;
}

impl Capsule2dExt for Capsule2d {
    fn height(&self) -> f32 {
        self.radius + self.half_length
    }
}
