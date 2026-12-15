# Connection pipeline

> TODO: a pipeline that does this.

```
Client ──TLS──► Backend
                  │
                  │ uses the Agones Rust SDK to create a new server,
                  │ then mints a new token
                  ▼
                Token sent back to Client
                  │
                  ▼
Client uses the token to authorize a UDP connection
to the newly created server
```

1. Client → TLS → Backend
2. Backend uses the Agones Rust SDK to create a new server, then mints a new token
3. Token gets sent back to Client
4. Client uses the token to authorize a UDP connection to the newly created server

## Crates

### `lightyear_auth/`

Meant to handle creating new tokens and doing the client–server connection.

### `backend/`

A HTTPS server that uses the gRPC to issue new game servers and mint
the connection token, and exchange it to the client.

To talk to agones, refer to https://github.com/aws-solutions-library-samples/guidance-for-game-server-hosting-using-agones-and-open-match-on-amazon-eks
