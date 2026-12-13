use std::time::Duration;

use bevy::math::VectorSpace;

use crate::prelude::*;
pub mod glide;
pub mod to_point;

#[derive(Clone, Debug, Copy, Default)]
pub enum HorizontalDirection {
    Left,
    #[default]
    Right,
}
pub fn horizontal_direction_as_value(direction: &HorizontalDirection) -> i32 {
    match direction {
        HorizontalDirection::Left => -1,
        HorizontalDirection::Right => 1,
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MovementSet;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(glide::MovementGlidePlugin)
            .add_plugins(to_point::MovementToPointPlugin);
    }
}

#[derive(Clone, Debug)]
pub struct EasingPoints<T> {
    elapsed: f32,
    duration: f32,
    from: T,
    to: T,
    ease: EaseFunction,
}
pub struct EasingPointOutput<T> {
    pub current: T,
    pub is_finished: bool,
}
impl<T: VectorSpace<Scalar = f32>> EasingPoints<T> {
    pub fn new(duration: Duration, from: T, to: T, ease: EaseFunction) -> Self {
        Self {
            elapsed: 0.,
            duration: duration.as_secs_f32(),
            from,
            to,
            ease,
        }
    }
    #[must_use]
    pub fn step(&mut self, time: &Time) -> EasingPointOutput<T> {
        self.elapsed += time.delta_secs();
        let t = if self.duration > 0. {
            (self.elapsed / self.duration).clamp(0., 1.)
        } else {
            1.
        };
        let pos = self.from.lerp(self.to, self.ease.sample_clamped(t));
        EasingPointOutput {
            current: pos,
            is_finished: self.elapsed >= self.duration,
        }
    }
}
