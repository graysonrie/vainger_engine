use std::time::Duration;

use super::*;

pub(crate) struct MovementToPointPlugin;

impl Plugin for MovementToPointPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, go_to_point.in_set(MovementSet));
    }
}

/// The camera will move to the point within the specified time
///
/// Removes itself after completing
#[derive(Component, Deref, DerefMut)]
pub struct GoToPoint(EasingPoints<Vec2>);

impl GoToPoint {
    pub fn new(duration: Duration, from: Vec2, to: Vec2, ease: EaseFunction) -> Self {
        Self(EasingPoints::new(duration, from, to, ease))
    }
}

fn go_to_point(
    mut q: Query<(&mut GoToPoint, &mut Transform, Entity)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (mut point, mut transform, entity) in &mut q {
        let out = point.step(&time);

        transform.translation.set_xy_from_vec2(out.current);

        if out.is_finished {
            commands.entity(entity).remove::<GoToPoint>();
            commands.entity(entity).trigger(GoToPointCompleted);
        }
    }
}

#[derive(EntityEvent)]
pub struct GoToPointCompleted(pub Entity);