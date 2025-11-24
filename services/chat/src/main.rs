use axum::extract::ws::{Message, WebSocket};
use axum::http::Method;
use axum::{
    extract::{State, WebSocketUpgrade},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::broadcast;
use tonic::transport::Channel;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{fmt, EnvFilter};
use uuid::Uuid;

pub mod pb {
    tonic::include_proto!("moderation"); // 必須確保 Phase 1 編譯產生的 proto 已存在
}
use pb::moderation_client::ModerationClient;
use pb::CheckRequest;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    tx: broadcast::Sender<String>,
    moderation: Arc<tokio::sync::Mutex<ModerationClient<Channel>>>,
}

#[derive(Deserialize)]
struct IncomingMsg {
    username: String,
    body: String,
}

#[derive(Serialize)]
struct OutgoingMsg {
    id: Uuid,
    username: String,
    body: String,
    approved: bool,
    reasons: Vec<String>,
}

#[derive(Serialize)]
struct SendResult {
    approved: bool,
    reasons: Vec<String>,
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    fmt().with_env_filter(EnvFilter::from_default_env()).init();

    let db = PgPool::connect(&std::env::var("DATABASE_URL")?).await?;
    let (tx, _rx) = broadcast::channel::<String>(100);
    let moderation_url = std::env::var("MODERATION_GRPC")?;
    let moderation_client = ModerationClient::connect(moderation_url).await?;

    let state = Arc::new(AppState {
        db,
        tx,
        moderation: Arc::new(tokio::sync::Mutex::new(moderation_client)),
    });

    // ✅ 新增 CORS 層
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    let app = Router::new()
        .route("/send", post(send_msg))
        .route("/ws", get(ws_handler))
        .layer(cors)
        .with_state(state.clone());

    let addr = "0.0.0.0:8080";
    println!("Chat Service listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn send_msg(
    State(state): State<Arc<AppState>>,
    Json(input): Json<IncomingMsg>,
) -> impl IntoResponse {
    let mut client = state.moderation.lock().await;
    // 呼叫 gRPC
    let resp = client
        .check(CheckRequest {
            text: input.body.clone(),
            ip: "".into(),
        })
        .await;

    let (approved, reasons): (bool, Vec<String>) = match resp {
        Ok(r) => {
            let r = r.into_inner();
            let reasons = r
                .reasons
                .into_iter()
                .map(|rr| {
                    // 例：把 rule + detail 合成簡明字串
                    if rr.detail.is_empty() {
                        rr.rule
                    } else {
                        format!("{}: {}", rr.rule, rr.detail)
                    }
                })
                .collect::<Vec<_>>();
            (r.approved, reasons)
        }
        Err(e) => {
            eprintln!("Moderation error: {}", e);
            (false, vec!["moderation_error".into()])
        }
    };

    // 寫入 DB
    let _ = sqlx::query(
        "INSERT INTO messages (username, body, approved, moderation) VALUES ($1, $2, $3, $4)",
    )
    .bind(&input.username)
    .bind(&input.body)
    .bind(approved)
    .bind(serde_json::json!({ "reasons": reasons })) // ⬅️ 存一下理由，方便之後查
    .execute(&state.db)
    .await;

    // 廣播給所有 WebSocket 連線
    let msg = serde_json::to_string(&OutgoingMsg {
        id: Uuid::new_v4(),
        username: input.username,
        body: input.body,
        approved,
        reasons: reasons.clone(),
    })
    .unwrap();
    let _ = state.tx.send(msg);

    // 回傳給呼叫方（前端 axios）
    Json(SendResult { approved, reasons })
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(|socket| async move {
        handle_socket(socket, state).await;
    })
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.tx.subscribe();
    while let Ok(msg) = rx.recv().await {
        if socket.send(Message::Text(msg.clone())).await.is_err() {
            break;
        }
    }
}
