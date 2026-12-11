use hello_network::protocol::PlayerMarker;
use lightyear::connection::client::Connected;

pub(crate) fn handle_connected(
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

    // Spawns a Player when a new client connect
    let character = commands
        .spawn((
            Name::new("Player"),
            ActionState::<PlayerAction>::default(),
            Position(Vec3::new(x, 3.0, z)),
            Replicate::to_clients(NetworkTarget::All),
            // Other clients are interpolation, the alternative would be client prediction.
            // Meaning the sever forwards inputs, and each client proccesses off that.
            Interpolate::to_clients(NetworkTarget::All),
            // The connected client controls the spawned player
            ControlledBy {
                owner: trigger.entity,
                lifetime: Default::default(),
            },
            // Declare the player as; well a player...
            PlayerMarker,
        ))
        .id();

    todo!()
}

fn main() {}
