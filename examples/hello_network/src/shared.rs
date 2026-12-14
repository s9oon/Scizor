// shared.rs
use crate::protocol::PlayerAction;
use avian3d::prelude::*;
use bevy::prelude::*;
use core::net::{IpAddr, Ipv4Addr, SocketAddr};
use leafwing_input_manager::prelude::ActionState;
use lightyear::netcode::PRIVATE_KEY_BYTES;

/// Half-extents, not full size — avian's cuboid takes half of each axis.
pub const FLOOR_HALF_EXTENTS: Vec3 = Vec3::new(50.0, 0.5, 50.0);
/// Centre, chosen so the top surface sits at y = 0.
pub const FLOOR_CENTER: Vec3 = Vec3::new(0.0, -0.5, 0.0);

/// Server tick rate — must match on both peers or prediction drifts.
pub const FIXED_TIMESTEP_HZ: f64 = 60.0;

/// Top speed while holding a movement direction, in m/s.
pub const PLAYER_SPEED: f32 = 6.0;

/// Port the server binds to, and the port clients dial.
pub const SERVER_PORT: u16 = 5000;
/// Address the server binds to and clients connect to.
pub const SERVER_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), SERVER_PORT);

/// Port a client binds its own socket to. Must differ per client on one machine.
pub const CLIENT_PORT: u16 = 4000;
/// Address a client binds its own socket to.
pub const CLIENT_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), CLIENT_PORT);

/// Port the token issuer (auth backend) listens on.
pub const AUTH_PORT: u16 = 5001;
/// Address clients request a `ConnectToken` from.
pub const AUTH_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), AUTH_PORT);

/// Netcode protocol id — must match on both peers.
pub const PROTOCOL_ID: u64 = 0;
/// Netcode private key — DEV ONLY. Shipping it in a client build lets anyone
/// mint a token for any client id. Both peers must use the same value.
pub const PRIVATE_KEY: [u8; PRIVATE_KEY_BYTES] = [0; PRIVATE_KEY_BYTES];

#[derive(Bundle)]
pub struct FloorBody {
    pub rigid_body: RigidBody,
    pub collider: Collider,
    pub position: Position,
}

#[derive(Bundle)]
pub struct PlayerBody {
    pub rigid_body: RigidBody,
    pub collider: Collider,
    pub velocity: LinearVelocity,
    pub position: Position,
}

impl PlayerBody {
    pub fn new(position: Vec3) -> Self {
        Self {
            rigid_body: RigidBody::Dynamic,
            collider: Collider::sphere(0.5),
            velocity: LinearVelocity::default(),
            position: Position::new(position),
        }
    }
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

/// Converts player input into horizontal velocity.
pub fn apply_player_action(
    action: &ActionState<PlayerAction>,
    velocity: &mut LinearVelocity,
    speed: f32,
) {
    // AI: The function was written by ai because I don't know vector math T_T

    // Get directional input (left/right, forward/back).
    let input = action.axis_pair(&PlayerAction::Move);

    // Prevent diagonal movement from being faster.
    let direction = input.clamp_length_max(1.0);

    // Bevy forward is -Z.
    velocity.0.x = direction.x * speed;
    velocity.0.z = -direction.y * speed;
}
