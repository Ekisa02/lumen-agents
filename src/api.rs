use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use std::sync::Arc;
use crate::agent::manager::AgentManager;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/api/v1").service(
        web::resource("/agents")
            .route(web::post().to(create_agent))
    )
    .service(
        web::resource("/agents/{id}/run").route(web::post().to(run_agent))
    )
    .service(
        web::resource("/agents/{id}/memory").route(web::get().to(get_memory))
    );
}

#[derive(Deserialize)]
struct CreateAgentRequest {
    id: String,
}

async fn create_agent(
    manager: web::Data<Arc<AgentManager>>,
    req: web::Json<CreateAgentRequest>,
) -> impl Responder {
    match manager.create_agent(req.id.clone()).await {
        Ok(_) => HttpResponse::Created().json(serde_json::json!({"id": req.id})),
        Err(e) => HttpResponse::InternalServerError().body(format!("failed to create agent: {}", e)),
    }
}

#[derive(Deserialize)]
struct RunRequest {
    input: String,
}

async fn run_agent(
    manager: web::Data<Arc<AgentManager>>,
    path: web::Path<String>,
    req: web::Json<RunRequest>,
) -> impl Responder {
    let id = path.into_inner();
    match manager.get_agent(&id).await {
        Some(agent) => match agent.run(&req.input).await {
            Ok(output) => HttpResponse::Ok().json(serde_json::json!({"output": output})),
            Err(e) => HttpResponse::InternalServerError().body(format!("run failed: {}", e)),
        },
        None => HttpResponse::NotFound().body("agent not found"),
    }
}

async fn get_memory(
    manager: web::Data<Arc<AgentManager>>,
    path: web::Path<String>,
) -> impl Responder {
    let id = path.into_inner();
    match manager.get_agent(&id).await {
        Some(agent) => match agent.memory_snapshot().await {
            Ok(mem) => HttpResponse::Ok().json(mem),
            Err(e) => HttpResponse::InternalServerError().body(format!("failed to read memory: {}", e)),
        },
        None => HttpResponse::NotFound().body("agent not found"),
    }
}
