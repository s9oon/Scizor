# Connection pipeline

> **Status:** planned. The flow below is the target; the crates under this directory are the pieces being built for it.

Joining a match has two halves: an **HTTPS request** that reserves a server and issues a token, then a **UDP connection** that uses that token to play.

## Flow

```
Client
  │  1. POST /join  (HTTPS, player identity)
  ▼
Backend ──► 2. AllocateGameServer ──► Agones Allocator
  │        ◄── 3. GameServer { address, port }
  │  4. mint ConnectToken(server = address, client = player)
  │
  │  5. 200 { server_addr, token }
  ▼
Client
  │  6. UDP + token
  ▼
Game server (lightyear)
```

1. **Join** — the client asks the backend for a match, presenting its player identity.
2. **Allocate** — the backend reserves a `GameServer` through the Agones Allocator.
3. **Discover** — the allocator returns the reserved server's address and ports.
4. **Mint** — the backend creates a `ConnectToken` for *that* address, with `client_id` set to the player's id.
5. **Respond** — the backend returns `{ server_addr, token }`.
6. **Connect** — the client opens a UDP netcode connection to `server_addr`, authorising with the token.

The order matters: the token embeds the server address, so it can only be minted **after** allocation.

## Crates

| Crate | Role |
|---|---|
| `lightyear_auth/` | Connection layer. Client side: obtain a token and open the netcode connection. Server side: run the netcode endpoint and validate tokens. |
| `backend/` | HTTPS service. Authenticates the player, allocates a `GameServer` via the Agones Rust SDK, mints the `ConnectToken`, returns `{ server_addr, token }`. |

## Design notes

- **One connection per match.** A match is one `GameServer` with one address; the address is fixed for its lifetime and different for the next match. The client starts a new connection (and a new token) per match.
- **The client never talks to Agones.** It only ever sees `{ server_addr, token }` from the backend.
- **`client_id` is the player id.** The server's `RemoteId` then maps directly to a player record.
- **The private key lives only on trusted servers.** The backend holds it to mint tokens, and each game server holds it to validate them. Clients never hold it.
- **Local development** replaces the allocator and token issuer with stubs: a fixed address and a dev token, same client code path.
