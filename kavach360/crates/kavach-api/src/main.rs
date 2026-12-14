use axum::{extract::State, http::StatusCode, routing::{get, post}, Json, Router};
use kavach_core::{evaluate_event, EventIngestRequest};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, net::SocketAddr};
use tower_http::trace::TraceLayer;
use tracing::{error, info};
use uuid::Uuid;

#[derive(Clone)]
struct AppState { db: PgPool }

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(
        env::var("RUST_LOG").unwrap_or_else(|_| "kavach_api=info,tower_http=info".into())
    ).init();
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL is required; use Supabase PostgreSQL connection string");
    let db = PgPoolOptions::new().max_connections(5).connect(&database_url).await?;
    let state = AppState { db };
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/events", post(ingest_events))
        .route("/v1/devices/:device_id/heartbeat", post(heartbeat))
        .with_state(state)
        .layer(TraceLayer::new_for_http());
    let addr: SocketAddr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into()).parse()?;
    info!(%addr, "KAVACH 360 API starting");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<Value> { Json(json!({"status":"ok", "service":"kavach360-api"})) }

async fn ingest_events(State(state): State<AppState>, Json(payload): Json<EventIngestRequest>)
    -> Result<(StatusCode, Json<Value>), (StatusCode, String)> {
    if payload.events.is_empty() || payload.events.len() > 500 {
        return Err((StatusCode::BAD_REQUEST, "events must contain 1..=500 items".into()));
    }
    let mut inserted = 0usize;
    let mut detections = Vec::new();
    for event in payload.events {
        let matches = evaluate_event(&event);
        let result = sqlx::query(
            "INSERT INTO security_events (event_id, device_id, event_type, observed_at, severity, summary, attributes) VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT (event_id) DO NOTHING"
        ).bind(event.event_id).bind(event.device_id).bind(&event.event_type)
         .bind(event.observed_at).bind(format!("{:?}", event.severity).to_lowercase())
         .bind(&event.summary).bind(&event.attributes).execute(&state.db).await;
        match result {
            Ok(r) => inserted += r.rows_affected() as usize,
            Err(e) => { error!(error=%e, "event insert failed"); return Err((StatusCode::INTERNAL_SERVER_ERROR, "event persistence failed".into())); }
        }
        for d in matches { detections.push(json!({"event_id":event.event_id,"rule_id":d.rule_id,"severity":format!("{:?}",d.severity).to_lowercase(),"title":d.title,"rationale":d.rationale})); }
    }
    Ok((StatusCode::ACCEPTED, Json(json!({"inserted":inserted,"detections":detections}))))
}

async fn heartbeat(State(state): State<AppState>, axum::extract::Path(device_id): axum::extract::Path<Uuid>)
    -> Result<Json<Value>, (StatusCode, String)> {
    let result = sqlx::query("UPDATE devices SET last_seen_at = now(), updated_at = now() WHERE id = $1")
        .bind(device_id).execute(&state.db).await
        .map_err(|e| { error!(error=%e, "heartbeat update failed"); (StatusCode::INTERNAL_SERVER_ERROR, "heartbeat failed".into()) })?;
    if result.rows_affected() == 0 { return Err((StatusCode::NOT_FOUND, "device not found".into())); }
    Ok(Json(json!({"accepted":true,"device_id":device_id})))
}
