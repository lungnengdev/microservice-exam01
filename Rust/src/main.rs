//! # Exam1 — Event Driven **Web Application** (Rust)
//!
//! **โจทย์ข้อ 2:** Web Application แบบ Event Driven + โครงสร้าง JSON + มี log
//!
//! **โครงสร้างข้อ 1**
//! - **a.** Source Code — `src/main.rs`
//! - **b.** Package Manager — Cargo
//! - **c.** Dependency File — `Cargo.toml`
//! - **d.** App Runtime — **Tokio** | Binary — `target/release/exam1-app` (รัน HTTP server)
//!
//! **Event Driven:** คำขอ HTTP ไม่บล็อก worker — ส่ง event เข้า `mpsc` แล้ว worker ประมวลผลแบบ async คนละ task

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

/// `RUST_LOG` = ระดับ; `LOG_FORMAT=json` = log แบบ JSON (ข้อ 2 — โครงสร้าง log เป็น JSON)
fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let json = std::env::var("LOG_FORMAT")
        .map(|v| v.eq_ignore_ascii_case("json"))
        .unwrap_or(false);

    if json {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .with_target(true)
            .with_file(true)
            .with_line_number(true)
            .with_current_span(false)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(true)
            .init();
    }
}

/// ร่าง body ของ POST `/api/events` — `event_type` + `payload` (JSON อิสระ)
#[derive(Debug, Clone, Deserialize, Serialize)]
struct EventPayload {
    event_type: String,
    payload: serde_json::Value,
}

/// ตอบ error เป็น JSON — status + message (400/503)
#[derive(Debug, Serialize)]
struct ApiErrorBody {
    status: String,
    message: String,
}

/// แชร์ระหว่าง handler กับ worker — ส่ง event เข้า channel เท่านั้น (ไม่เก็บ state อื่น)
struct AppState {
    event_tx: mpsc::Sender<EventPayload>,
}

/// รูปแบบเดียวกับ `events.json` — event_type + payload (structured log)
fn standard_log_event(message: &str, labels: serde_json::Value) -> serde_json::Value {
    let now = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    serde_json::json!({
        "event_type": "application.log",
        "payload": {
            "@timestamp": now,
            "level": "INFO",
            "service": {
                "name": "exam1-app",
                "version": env!("CARGO_PKG_VERSION")
            },
            "message": message,
            "trace_id": "4bf92f3577b34da6a3ce929d0e0e4736",
            "span_id": "00f067aa0ba902b7",
            "log": { "logger": "exam1_app" },
            "labels": labels
        }
    })
}

/// Response หลังคิว event — โครงสร้างสอดคล้อง `events.json` (structured log)
fn structured_accepted_response(body: &EventPayload) -> serde_json::Value {
    let now = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let trace_id = body
        .payload
        .get("trace_id")
        .and_then(|v| v.as_str())
        .unwrap_or("4bf92f3577b34da6a3ce929d0e0e4736");
    let span_id = body
        .payload
        .get("span_id")
        .and_then(|v| v.as_str())
        .unwrap_or("00f067aa0ba902b7");

    serde_json::json!({
        "status": "accepted",
        "message": "Event queued for async processing",
        "event_type": body.event_type,
        "payload": {
            "@timestamp": now,
            "level": "INFO",
            "service": {
                "name": "exam1-app",
                "version": env!("CARGO_PKG_VERSION")
            },
            "message": "Audit: business event accepted for async processing",
            "trace_id": trace_id,
            "span_id": span_id,
            "log": { "logger": "exam1_app" },
            "labels": {
                "environment": "development",
                "queue_status": "accepted"
            }
        }
    })
}

/// ใช้ร่วมกับ `standard_log_event` — labels จาก events.json + ข้อมูล health
fn health_log_labels() -> serde_json::Value {
    serde_json::json!({
        "environment": "development",
        "endpoint": "/",
        "kind": "web_application",
        "runtime": "tokio"
    })
}

#[tokio::main]
async fn main() {
    init_logging();

    info!(
        service_name = "exam1-app",
        service_version = env!("CARGO_PKG_VERSION"),
        "Starting Event Driven Web Application..."
    );

    // --- Channel: คิว event สูงสุด 256 รายการ; handler ไม่บล็อกถ้ายังส่งเข้าได้ ---
    let (event_tx, mut event_rx) = mpsc::channel::<EventPayload>(256);

    // Worker แยก task — รับ event จาก channel (Event Driven)
    tokio::spawn(async move {
        while let Some(ev) = event_rx.recv().await {
            info!(
                event_type = %ev.event_type,
                payload = %serde_json::to_string(&ev.payload).unwrap_or_default(),
                "Event worker: processing domain event"
            );
        }
        info!("Event worker: channel closed");
    });

    let state = Arc::new(AppState {
        event_tx: event_tx.clone(),
    });

    // --- Axum: TraceLayer บันทึก HTTP request/response (ข้อ 2b logging) ---
    let app = Router::new()
        .route("/", get(health))
        .route("/api/events", post(post_event))
        .route("/api/status", get(status_json))
        .with_state(state)
        .layer(tower_http::trace::TraceLayer::new_for_http());

    // PORT จาก env (Docker กำหนด 3000 ภายใน container)
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("bind {addr}: {e}"));

    info!(%addr, "HTTP server listening (Event Driven + JSON + logs)");

    axum::serve(listener, app).await.expect("server");
}

/// Health — ตอบ JSON รูปแบบเดียวกับ `events.json` (application.log + payload มาตรฐาน)
async fn health() -> impl IntoResponse {
    info!("GET / — health check");
    Json(standard_log_event(
        "Health: HTTP service up (GET /)",
        health_log_labels(),
    ))
}

/// โครงสร้างโปรเจกต์ในรูปแบบ JSON (ข้อ 2a)
async fn status_json() -> impl IntoResponse {
    info!("GET /api/status");
    Json(serde_json::json!({
        "application": {
            "name": "exam1-app",
            "version": env!("CARGO_PKG_VERSION"),
            "architecture": "event_driven_web",
            "assignment": {
                "item_2a": "โครงสร้าง JSON (request/response และ status นี้)",
                "item_2b": "logging — tracing + TraceLayer HTTP"
            },
            "components": {
                "source_code": "src/",
                "package_manager": "cargo",
                "dependency_file": "Cargo.toml",
                "app_runtime": "tokio",
                "executable": "exam1-app"
            }
        }
    }))
}

/// รับ event เป็น JSON — ส่งเข้า channel แล้วตอบทันที (ไม่บล็อก worker หลัก)
async fn post_event(State(state): State<Arc<AppState>>, Json(body): Json<EventPayload>) -> Response {
    info!(event_type = %body.event_type, "POST /api/events — received");

    if body.event_type.trim().is_empty() {
        warn!("Rejected: empty event_type");
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiErrorBody {
                status: "error".to_string(),
                message: "event_type is required".to_string(),
            }),
        )
            .into_response();
    }

    match state.event_tx.send(body.clone()).await {
        Ok(()) => {
            info!(event_type = %body.event_type, "Event queued to channel");
            (
                StatusCode::ACCEPTED,
                Json(structured_accepted_response(&body)),
            )
                .into_response()
        }
        Err(e) => {
            warn!(error = %e, "Failed to send event to channel");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ApiErrorBody {
                    status: "error".to_string(),
                    message: format!("Channel error: {e}"),
                }),
            )
                .into_response()
        }
    }
}
