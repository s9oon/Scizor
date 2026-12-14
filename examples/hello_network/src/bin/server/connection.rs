//! Server networking: the two listeners this server runs.
//!
//! - the **game server** on `game_server_addr` — UDP + netcode, where players play
//! - the **token issuer** on `auth_backend_addr` — tiny TCP service that hands out
//!   `ConnectToken`s, so the private key never leaves this process
//!
//! Everything transport-related lives here. Nothing else needs to know about it.

use std::net::SocketAddr;

use async_compat::Compat;
use bevy::prelude::*;
use bevy::tasks::IoTaskPool;
use hello_network::shared::{PRIVATE_KEY, PROTOCOL_ID};
use lightyear::netcode::{ConnectToken, NetcodeConfig, NetcodeServer};
use lightyear::prelude::*;
use lightyear::prelude::server::*;
use tokio::io::AsyncWriteExt;

pub struct ConnectionPlugin {
    pub game_server_addr: SocketAddr,
    pub auth_backend_addr: SocketAddr,
}

impl Plugin for ConnectionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ConnectionConfig {
            game_server_addr: self.game_server_addr,
            auth_backend_addr: self.auth_backend_addr,
        });
        app.add_systems(Startup, (spawn_server, start_auth_service));
    }
}

#[derive(Resource, Clone, Copy)]
struct ConnectionConfig {
    game_server_addr: SocketAddr,
    auth_backend_addr: SocketAddr,
}

/// Spawns the netcode server endpoint and starts listening.
fn spawn_server(mut commands: Commands, config: Res<ConnectionConfig>) {
    let server = commands
        .spawn((
            NetcodeServer::new(NetcodeConfig {
                protocol_id: PROTOCOL_ID,
                private_key: PRIVATE_KEY,
                ..default()
            }),
            LocalAddr(config.game_server_addr),
            ServerUdpIo,
        ))
        .id();

    commands.trigger(Start { entity: server });
}

/// Starts the detached task that answers token requests.
fn start_auth_service(config: Res<ConnectionConfig>) {
    let game_server_addr = config.game_server_addr;
    let auth_backend_addr = config.auth_backend_addr;

    IoTaskPool::get()
        .spawn(Compat::new(async move {
            info!("Serving ConnectTokens on {auth_backend_addr}");

            let listener = match tokio::net::TcpListener::bind(auth_backend_addr).await {
                Ok(listener) => listener,
                Err(error) => {
                    error!("Failed to bind the token issuer: {error}");
                    return;
                }
            };

            loop {
                // A failed handshake drops that one client, not the service.
                let Ok((mut stream, _)) = listener.accept().await else {
                    continue;
                };

                let client_id: u64 = rand::random();
                let token = match ConnectToken::build(
                    game_server_addr,
                    PROTOCOL_ID,
                    client_id,
                    PRIVATE_KEY,
                )
                .generate()
                {
                    Ok(token) => token,
                    Err(error) => {
                        error!("Failed to generate a token: {error}");
                        continue;
                    }
                };

                let Ok(bytes) = token.try_into_bytes() else {
                    error!("Failed to serialize a token");
                    continue;
                };

                debug!("Issued token for client {client_id} ({} bytes)", bytes.len());

                if let Err(error) = stream.write_all(&bytes).await {
                    warn!("Failed to send a token: {error}");
                }
            }
        }))
        .detach();
}
