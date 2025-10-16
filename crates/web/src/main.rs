use axum::Extension;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{
    Router,
    routing::{get, post},
};
use db::{add_user as db_add_user, init_db};
use http::Method;
use http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, ORIGIN};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tower_http::add_extension::AddExtensionLayer;
use tower_http::cors::CorsLayer;
use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;
use utils::{create_nonce, verify_signature};

#[tokio::main]
async fn main() {
    init_db().await.unwrap();
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let cors = CorsLayer::new()
        .allow_origin(["http://localhost:5173".parse().unwrap()])
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::DELETE,
            Method::PUT,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE, ORIGIN])
        .max_age(Duration::from_secs(60 * 60));

    let nonce_store: NonceStore = Arc::new(Mutex::new(HashMap::new()));

    let app = Router::new()
        .route("/auth/get_nonce", post(get_nonce))
        .route("/auth/verify", post(verify))
        .layer(AddExtensionLayer::new(nonce_store))
        .layer(cors);

    let listener = TcpListener::bind("localhost:42069").await.unwrap();
    info!(r#"Serving at: http://localhost:42069"#);
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

async fn get_nonce(
    nonce_store: Extension<NonceStore>,
    Json(payload): Json<AddUserRequest>,
) -> impl IntoResponse {
    info!(pubkey = %payload.pubkey, "Received public key");
    let nonce = create_nonce();

    let mut store = nonce_store.lock().unwrap();
    store.insert(payload.pubkey.clone(), nonce.clone());

    (
        StatusCode::OK,
        Json(serde_json::json!({ "status": "ok", "nonce": nonce })),
    )
}

async fn verify(
    nonce_store: Extension<NonceStore>,
    payload: Result<Json<VerifyNonceUserData>, JsonRejection>,
) -> impl IntoResponse {
    match payload {
        Ok(Json(payload)) => {
            let (pubkey, nonce, signature) = (payload.pubkey, payload.nonce, payload.signature);
            let pubkey_to_send = pubkey.clone();
            let mut store = nonce_store.lock().unwrap();
            match store.get(&pubkey) {
                Some(stored_nonce) if stored_nonce == &nonce => {
                    store.remove(&pubkey);

                    match verify_signature(pubkey, nonce, signature) {
                        Ok(v) if v == true => (
                            StatusCode::OK,
                            Json(
                                serde_json::json!({ "status": "verified", "pubkey": pubkey_to_send }),
                            ),
                        ),
                        Ok(_) => (
                            StatusCode::UNAUTHORIZED,
                            Json(
                                serde_json::json!({ "status": "unauthorized", "pubkey": pubkey_to_send }),
                            ),
                        ),
                        Err(_) => (
                            StatusCode::UNAUTHORIZED,
                            Json(
                                serde_json::json!({ "status": "unauthorized", "pubkey": pubkey_to_send }),
                            ),
                        ),
                    }
                }
                _ => (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "status": "bad_request"})),
                ),
            }
        }
        Err(err) => {
            tracing::error!("Failed to parse JSON: {:?}", err);
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({ "status": "invalid_json" })),
            )
        }
    }
}

#[derive(Deserialize)]
struct AddUserRequest {
    pubkey: String,
}

#[derive(Deserialize)]
struct VerifyNonceUserData {
    pubkey: String,
    nonce: String,
    signature: String,
}

type NonceStore = Arc<Mutex<HashMap<String, String>>>;
