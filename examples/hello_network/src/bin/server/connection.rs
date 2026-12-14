//! Server networking: the two listeners this server runs.
//!
//! - the **game server** on `SERVER_ADDR` — UDP + netcode, where players play
//! - the **token issuer** on `AUTH_ADDR` — tiny TCP service that hands out
//!   `ConnectToken`s, so the private key never leaves this process
//!
//! Everything transport-related lives here. Nothing else needs to know about it.

use async_compat::Compat;
use bevy::prelude::*;
use bevy::tasks::IoTaskPool;
use hello_network::shared::{AUTH_ADDR, PROTOCOL_ID, SERVER_ADDR};
use lightyear::netcode::ConnectToken;
use lightyear::netcode::server_plugin::{NetcodeConfig, NetcodeServer};
use lightyear::netcode::PRIVATE_KEY_BYTES;
use lightyear::prelude::*;
use lightyear::prelude::server::*;
use tokio::io::AsyncWriteExt;

/// Netcode private key: signs every `ConnectToken`.
///
/// Server-only — it must never be linked into a client build, which is why it
/// lives here and not in `shared.rs`. DEV VALUE; replace with a secret read
/// from the environment before deploying anywhere real.
const PRIVATE_KEY: [u8; PRIVATE_KEY_BYTES] = [0; PRIVATE_KEY_BYTES];

pub struct ConnectionPlugin;

impl Plugin for ConnectionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_server, start_auth_service));
    }
}

/// Spawns the netcode server endpoint and starts listening.
fn spawn_server(mut commands: Commands) {
    let server = commands
        .spawn((
            NetcodeServer::new(NetcodeConfig {
                protocol_id: PROTOCOL_ID,
                private_key: PRIVATE_KEY,
                ..default()
            }),
            LocalAddr(SERVER_ADDR),
            ServerUdpIo,
        ))
        .id();

    commands.trigger(Start { entity: server });
}

/// Starts the detached task that answers token requests.
fn start_auth_service() {
    IoTaskPool::get()
        .spawn(Compat::new(async move {
            info!("Serving ConnectTokens on {AUTH_ADDR}");

            let listener = match tokio::net::TcpListener::bind(AUTH_ADDR).await {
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
                let token =
                    match ConnectToken::build(SERVER_ADDR, PROTOCOL_ID, client_id, PRIVATE_KEY)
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

                debug!(
                    "Issued token for client {client_id} ({} bytes)",
                    bytes.len()
                );

                if let Err(error) = stream.write_all(&bytes).await {
                    warn!("Failed to send a token: {error}");
                }
            }
        }))
        .detach();
}
