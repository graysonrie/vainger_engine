use super::*;

pub(super) struct SnapToGroundPlugin;

impl Plugin for SnapToGroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            handle
                .after(Collision2DSet::Move)
                .before(Collision2DSet::Collide),
        );
    }
}

/// The entity will try to snap to the ground as soon as they can
#[derive(Component)]
#[require(Hitbox, Transform)]
pub struct SnapToGround {
    pub max_attempts: u32,
}
impl Default for SnapToGround {
    fn default() -> Self {
        Self { max_attempts: 512 }
    }
}

fn handle(
    mut q: Query<
        (Entity, &mut Transform, &Hitbox, &SnapToGround),
        (With<CollisionActor>, Without<CustomCollisionProbe>),
    >,
    solid: Res<SolidWorld>,
    mut commands: Commands,
) {
    if !solid.is_loaded() {
        return;
    }
    for (entity, mut transform, hitbox, snap) in &mut q {
        snap_to_ground(
            transform.get_2d_pos(),
            hitbox,
            snap.max_attempts,
            |pos, hitbox| solid.is_colliding(pos, hitbox),
        )
        .warn_if_err_or_else(|out| transform.translation.set_xy_from_vec2(out.new_pos));
        commands.entity(entity).remove::<SnapToGround>();
    }
}

#[derive(Error, Debug)]
pub enum SnapToGroundError {
    #[error("Could not ascend above ground in time")]
    Ascension,
    #[error("Could not descend onto ground in time")]
    Descension,
}

pub struct SnapToGroundOutput {
    pub new_pos: Vec2,
}

/// Implementation of the snap to ground algorithm
pub fn snap_to_ground(
    pos: Vec2,
    hitbox: &Hitbox,
    max_attempts: u32,
    collision_check_fn: impl Fn(Vec2, &Hitbox) -> bool,
) -> Result<SnapToGroundOutput, SnapToGroundError> {
    let mut attempts = 0;
    let mut out_pos = pos;

    while collision_check_fn(out_pos, hitbox) {
        out_pos.y += 1.;
        if attempts > max_attempts {
            return Err(SnapToGroundError::Ascension);
        }
        attempts += 1;
    }
    attempts = 0;
    while !collision_check_fn(out_pos, hitbox) {
        out_pos.y -= 1.;
        if attempts > max_attempts {
            return Err(SnapToGroundError::Descension);
        }
        attempts += 1;
    }
    out_pos.y += 1.;
    Ok(SnapToGroundOutput { new_pos: out_pos })
}
