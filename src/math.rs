use crate::prelude::*;

/// The result goes to 1.0 and `part` gets closer to `whole`
///
/// The value is clamped to be between 0 and 1
pub fn linear_falloff(part: f32, whole: f32) -> f32 {
    (1. - part / whole).clamp(0., 1.)
}

#[derive(Clone, Debug, Copy, Deref, DerefMut, Default)]
pub struct Percent(pub f32);

impl Percent {
    /// Sets to 0
    pub fn reset(&mut self) {
        self.0 = 0.;
    }

    /// Value should be a decimal amount. Will clamp to be between 0 and 1
    pub fn add_clamped(&mut self, value: f32) {
        self.0 = (self.0 + value).clamp(0., 1.)
    }

    pub fn sub_clamped(&mut self, value: f32) {
        self.0 = (self.0 - value).clamp(0., 1.)
    }

    /// True if the value is 1.0
    pub fn is_at_max(&self) -> bool {
        self.0 >= 1.
    }
}
