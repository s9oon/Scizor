// shared.rs
use avian3d::prelude::*;
use bevy::prelude::*;

/// Half-extents, not full size — avian's cuboid takes half of each axis.
pub const FLOOR_HALF_EXTENTS: Vec3 = Vec3::new(50.0, 0.5, 50.0);
/// Centre, chosen so the top surface sits at y = 0.
pub const FLOOR_CENTER: Vec3 = Vec3::new(0.0, -0.5, 0.0);

#[derive(Bundle)]
pub struct FloorBody {
    pub rigid_body: RigidBody,
    pub collider: Collider,
    pub position: Position,
}

impl FloorBody {
    pub fn new() -> Self {
        let h = FLOOR_HALF_EXTENTS;
        Self {
            rigid_body: RigidBody::Static,
            collider: Collider::cuboid(h.x, h.y, h.z),
            position: Position::new(FLOOR_CENTER),
        }
    }
}
