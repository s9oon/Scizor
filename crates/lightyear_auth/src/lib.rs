use std::net::SocketAddr;
use lightyear::netcode::{ConnectToken, InvalidTokenError, CONNECT_TOKEN_BYTES};
use tokio::io::AsyncReadExt;

pub struct AuthBackendServer {
    config: AuthBackendConfig,
}

pub struct AuthBackendClient {
    config: AuthBackendConfig,
}

#[derive(Debug)]
struct AuthBackendConfig {
    address: SocketAddr,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("could not connect to the auth backend at {addr}: {source}")]
    Connect {
        addr: SocketAddr,
        #[source]
        source: std::io::Error,
    },
    #[error("could not read the connect token: {0}")]
    Read(#[source] std::io::Error),
    #[error("the auth backend sent an invalid connect token: {0}")]
    InvalidToken(#[from] InvalidTokenError),
}

impl AuthBackendServer {
    pub fn new(address: SocketAddr) -> Self {
        Self {
            config: AuthBackendConfig { address },
        }
    }
}

impl AuthBackendClient {
    pub fn new(address: SocketAddr) -> Self {
        Self {
            config: AuthBackendConfig { address },
        }
    }

    pub async fn connect_to_server(&self) { // Return idk yet
        todo!()
    }

    async fn get_token(&self) -> Result<ConnectToken, AuthError> {
        let addr = self.config.address;

        let mut stream = tokio::net::TcpStream::connect(addr)
            .await
            .map_err(|source| AuthError::Connect { addr, source })?;

        let mut buffer = [0u8; CONNECT_TOKEN_BYTES];
        stream
            .read_exact(&mut buffer)
            .await
            .map_err(AuthError::Read)?;

        ConnectToken::try_from_bytes(&buffer).map_err(AuthError::InvalidToken)
    }
}
