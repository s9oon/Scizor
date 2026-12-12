//use avian3d::prelude::*; <- Todo
use bevy::prelude::*;
use hello_network::protocol::{FloorMarker, PlayerAction, PlayerMarker};
use hello_network::shared::{FloorBody, PlayerBody};
use lightyear::prelude::server::*;
use lightyear::prelude::*;

#[derive(Clone)]
pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(handle_connected);
        app.add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        FloorBody::new(),
        FloorMarker,
        Replicate::to_clients(NetworkTarget::All),
    ));
}

fn handle_player_actions(
    mut query: Query<(&ActionState<PlayerAction>, &mut LinearVelocity), With<PlayerMarker>>,
) {
    for (action, mut velocity) in &mut query {
        apply_player_action(action, &mut velocity, PLAYER_SPEED);
    }
}

fn handle_connected(
    trigger: On<Add<Connected>>,
    query: Query<&RemoteId, With<ClientOf>>,
    mut commands: Commands,
    character_query: Query<Entity, With<PlayerMarker>>,
) {
    // Return if the entity that received "Connected" doesn't have ClientOf and RemoteId.
    let Ok(client_id) = query.get(trigger.entity) else {
        return;
    };
    let client_id = client_id.0;
    info!("Client connected with client-id {client_id:?}. Spawning character entity.");

    // Place each player on a ring so they don't spawn inside each other.
    let index = character_query.iter().count();
    let angle = index as f32 * std::f32::consts::TAU / 8.0;
    let spawn_point = Vec3::new(2.0 * angle.cos(), 2.0, 2.0 * angle.sin());

    // Spawns a Player when a new client connect
    let character = commands
        .spawn((
            Name::new("Player"),
            // Physics body: rigid body, collider, velocity and spawn position.
            PlayerBody::new(spawn_point),
            ActionState::<PlayerAction>::default(),
            //Position(Vec3::new(x, 3.0, z)), <- Todo
            Replicate::to_clients(NetworkTarget::All),
            // Other clients are interpolation, the alternative would be client prediction.
            // Meaning the sever forwards inputs, and each client proccesses off that.
            InterpolationTarget::to_clients(NetworkTarget::All),
            // The connected client controls the spawned player
            ControlledBy {
                owner: trigger.entity,
                lifetime: Default::default(),
            },
            // Declare the player as; well a player...
            PlayerMarker,
        ))
        .id();

    info!("Created entity {character:?} for client {client_id:?}");
}

fn main() {}
