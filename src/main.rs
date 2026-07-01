use actix_web::{web, App, HttpServer};
use lumen_agents::agent::manager::AgentManager;
use lumen_agents::api;
use std::sync::Arc;
use tracing_subscriber;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let manager = Arc::new(AgentManager::default());

    let server = HttpServer::new(move || {
        App::new()
            .app_data(web::Data::from(manager.clone()))
            .configure(api::init_routes)
    })
    .bind(("127.0.0.1", 8080))?;

    println!("Lumen Agents server running at http://127.0.0.1:8080");

    server.run().await
}
