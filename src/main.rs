use std::net::SocketAddr;

mod handlers;
mod routes;

#[tokio::main]
async fn main() {
    let router = routes::router();

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Atlas running on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, router).await.unwrap();
}
