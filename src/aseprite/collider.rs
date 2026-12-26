use avian2d::collision::collider::Collider;

use crate::util::shape::{capsule_from_size, circle_radius_from_size};

use super::*;

pub(crate) struct AsepriteColliderPlugin;

impl Plugin for AsepriteColliderPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(AsepriteCollider::handle_add);
    }
}

#[derive(Clone, Debug, Copy, PartialEq)]
pub enum AsepriteColliderType {
    Rectangle,
    Circle,
    Capsule,
}

/// Adds an `avian2d` `Collider` to the entity. By default, looks for a
/// "collider" tag in the Aseprite file
#[derive(Component)]
pub struct AsepriteCollider {
    /// The tag name to look for that contains the collider. Default: "collider"
    tag_name: &'static str,
    aseprite: Handle<Aseprite>,
    collider_type: AsepriteColliderType,
}

impl AsepriteCollider {
    pub fn new(aseprite: Handle<Aseprite>, collider_type: AsepriteColliderType) -> Self {
        Self {
            tag_name: "collider",
            aseprite,
            collider_type,
        }
    }

    /// Uses the frame with `tag_name` as the hitbox, as opposed to the default "collider" tag
    pub fn new_with_tag_name(
        aseprite: Handle<Aseprite>,
        tag_name: &'static str,
        collider_type: AsepriteColliderType,
    ) -> Self {
        Self {
            tag_name,
            aseprite,
            collider_type,
        }
    }

    fn handle_add(event: On<Add<Self>>, q: Query<&Self>, ase: AseInfo, mut commands: Commands) {
        let Ok(this) = q.get(event.entity) else {
            return;
        };
        let Some(frame) = ase.hitbox_from_tag(&this.aseprite, this.tag_name, true) else {
            warn!(
                "Encountered aseprite hitbox with no opaque pixels! Tag name: {}",
                this.tag_name
            );
            return;
        };
        let (width, height) = (frame.hitbox.width_f32(), frame.hitbox.height_f32());
        let collider = match this.collider_type {
            AsepriteColliderType::Rectangle => Collider::rectangle(width, height),
            AsepriteColliderType::Circle => {
                Collider::circle(circle_radius_from_size(width, height))
            }
            AsepriteColliderType::Capsule => {
                let capsule = capsule_from_size(width, height);
                Collider::capsule(capsule.radius, capsule.half_length * 2.)
            }
        };
        commands
            .entity(event.entity)
            .insert(collider.clone())
            .trigger(|e| AsepriteColliderAdded {
                entity: e,
                collider,
            });
    }
}

#[derive(EntityEvent)]
pub struct AsepriteColliderAdded {
    pub entity: Entity,
    pub collider: Collider,
}
