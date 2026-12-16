/// The result goes to 1.0 and `part` gets closer to `whole`
///
/// The value is clamped to be between 0 and 1
pub fn linear_falloff(part: f32, whole: f32) -> f32 {
    (1. - part / whole).clamp(0., 1.)
}
