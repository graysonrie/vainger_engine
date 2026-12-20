use super::*;

/// Builds an upright capsule that fills a `width` x `height` box.
/// If `height` is smaller than `width`, the result is a circle `width` wide.
pub const fn capsule_from_size(width: f32, height: f32) -> Capsule2d {
  let radius = width / 2.;
  let length = height - width;
  Capsule2d::new(radius, if length > 0. { length } else { 0. })
}