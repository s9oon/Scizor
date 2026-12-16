use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    //handle the below later lowkey
    /*
    // build our application with a single route
    let app = Router::new()
        //todo: make this mint new token
        .route("/", get(|| async { "Hello, World!" }));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    */

    let allocator = Allocator::new(
        std::env::var("AGONES_ALLOCATOR_URL")
            .unwrap_or_else(|_| "https://agones-allocator.agones-system.svc.cluster.local".into()),
        &std::fs::read(std::env::var("AGONES_ALLOCATOR_CLIENT_CERT")?)?,
        &std::fs::read(std::env::var("AGONES_ALLOCATOR_CLIENT_KEY")?)?,
        &std::fs::read(std::env::var("AGONES_ALLOCATOR_CA")?)?,
    )?;

    let (server_addr, _name) = allocator.allocate("default", Some("scizor-fleet")).await?;
    // -> mint the ConnectToken with `server_addr`, return it to the client
}
