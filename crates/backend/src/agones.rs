use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};

use reqwest::Certificate;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Name declared on the Fleet's game port. Agones returns the allocation's
/// ports under the same names.
const GAME_PORT_NAME: &str = "game";

#[derive(Debug, Error)]
pub enum AllocationError {
    #[error("invalid client certificate/key: {0}")]
    InvalidIdentity(String),
    #[error("allocation request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("allocator returned no port named '{GAME_PORT_NAME}'")]
    NoGamePort,
    #[error("allocator returned an unparseable address: {0}")]
    BadAddress(String),
}

#[derive(Serialize)]
struct AllocationRequest {
    namespace: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    selectors: Vec<Selector>,
}

#[derive(Serialize)]
struct Selector {
    #[serde(rename = "matchLabels")]
    match_labels: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AllocationResponse {
    game_server_name: String,
    address: String,
    ports: Vec<AllocatedPort>,
}

#[derive(Deserialize)]
struct AllocatedPort {
    name: String,
    port: u16,
}

pub struct Allocator {
    client: reqwest::Client,
    base_url: String,
}

impl Allocator {
    /// `base_url` is the allocator's origin, e.g.
    /// `https://agones-allocator.agones-system.svc.cluster.local`.
    pub fn new(
        base_url: impl Into<String>,
        client_cert_pem: &[u8],
        client_key_pem: &[u8],
        ca_pem: &[u8],
    ) -> Result<Self, AllocationError> {
        // reqwest wants the cert and key in one PEM buffer for rustls.
        let identity = reqwest::Identity::from_pem(&[client_cert_pem, client_key_pem].concat())
            .map_err(|e| AllocationError::InvalidIdentity(e.to_string()))?;
        let ca = Certificate::from_pem(ca_pem)
            .map_err(|e| AllocationError::InvalidIdentity(e.to_string()))?;

        let client = reqwest::Client::builder()
            .identity(identity)
            .add_root_certificate(ca)
            .timeout(std::time::Duration::from_secs(5))
            .build()?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_owned(),
        })
    }

    /// Reserves a Ready GameServer. Returns its address and its name.
    pub async fn allocate(
        &self,
        namespace: &str,
        fleet: Option<&str>,
    ) -> Result<(SocketAddr, String), AllocationError> {
        let selectors = fleet
            .map(|fleet| {
                vec![Selector {
                    match_labels: BTreeMap::from([(
                        "agones.dev/fleet".to_owned(),
                        fleet.to_owned(),
                    )]),
                }]
            })
            .unwrap_or_default();

        let response = self
            .client
            .post(format!("{}/gameserverallocation", self.base_url))
            .json(&AllocationRequest {
                namespace: namespace.to_owned(),
                selectors,
            })
            .send()
            .await?
            .error_for_status()? // no ready server / rejected cert -> error
            .json::<AllocationResponse>()
            .await?;

        let port = response
            .ports
            .iter()
            .find(|p| p.name == GAME_PORT_NAME)
            .ok_or(AllocationError::NoGamePort)?;

        let ip: IpAddr = response
            .address
            .parse()
            .map_err(|_| AllocationError::BadAddress(response.address.clone()))?;

        Ok((SocketAddr::new(ip, port.port), response.game_server_name))
    }
}
