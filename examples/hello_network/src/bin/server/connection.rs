//! Server networking boilerplate.
//!
//! Owns the transport: which connection layer is used, which address is bound,
//! and when the server starts listening. Nothing else in the server needs to
//! know these details.

use bevy::prelude::*;
use hello_network::shared::SERVER_ADDR;
use lightyear::prelude::server::*;
use lightyear::prelude::*;

/// Spawns the server endpoint and asks lightyear to start listening.
pub(crate) fn start_server(mut commands: Commands) {
    let server = commands
        .spawn((
            // Raw connection layer: a peer is identified by its IP address.
            // Replace with `NetcodeServer` when you need authentication.
            RawServer,
            // Address the UDP socket binds to.
            LocalAddr(SERVER_ADDR),
            // UDP transport.
            ServerUdpIo,
        ))
        .id();

    commands.trigger(Start { entity: server });
}
