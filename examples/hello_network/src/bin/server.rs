use hello_network::protocol::PlayerMarker;
use lightyear::connection::client::Connected;

pub(crate) fn handle_connected(
    trigger: On<Add<Connected>>,
    query: Query<&RemoteId, With<ClientOf>>,
    mut commands: Commands,
    character_query: Query<Entity, With<PlayerMarker>>,
) {
    let Ok(client_id) = query.get(trigger.entity) else {
        return;
    };
    let client_id = client_id.0;
    info!("Client connected with client-id {client_id:?}. Spawning character entity.");

    todo!()
}

fn main() {}
