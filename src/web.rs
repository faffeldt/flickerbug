//! The editor page, the API behind it and the MCP endpoint.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::{Deserialize, Serialize};

use crate::{
    animation::Animation,
    export,
    mcp::Mcp,
    store::{Error, Store},
};

#[derive(Serialize)]
struct Opened {
    revision: String,
    animation: Animation,
}

#[derive(Deserialize)]
struct Save {
    revision: Option<String>,
    animation: Animation,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let status = match self {
            Error::NotFound => StatusCode::NOT_FOUND,
            Error::Conflict => StatusCode::CONFLICT,
            Error::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
        };
        (status, self.to_string()).into_response()
    }
}

pub fn router(store: Arc<Store>) -> Router {
    let mcp = Mcp::new(store.clone());
    let mcp = StreamableHttpService::new(
        move || Ok(mcp.clone()),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    Router::new()
        .route("/", get(Html(include_str!("editor.html"))))
        .route("/api/animations", get(list))
        .route("/api/animations/{name}", get(open).put(save))
        .route("/api/animations/{name}/frames", get(frames))
        .route("/api/animations/{name}/rust", get(rust))
        .with_state(store)
        .route_service("/mcp", mcp)
        .layer(middleware::from_fn(only_local))
}

/// Keeps other websites from reaching the server through a domain that resolves to this machine.
async fn only_local(headers: HeaderMap, request: Request, next: Next) -> Response {
    let host = headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
        .unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    if matches!(name, "localhost" | "127.0.0.1") {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

async fn list(State(store): State<Arc<Store>>) -> Result<Json<Vec<String>>, Error> {
    store.list().map(Json)
}

async fn open(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Json<Opened>, Error> {
    let stored = store.read(&name)?;
    let animation = stored.animation()?;
    Ok(Json(Opened {
        revision: stored.revision,
        animation,
    }))
}

async fn save(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
    Json(Save {
        revision,
        animation,
    }): Json<Save>,
) -> Result<String, Error> {
    store.write(&name, &animation.to_toml(), revision.as_deref())
}

async fn frames(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Vec<u8>, Error> {
    Ok(store.read(&name)?.player()?.loop_bytes())
}

async fn rust(State(store): State<Arc<Store>>, Path(name): Path<String>) -> Result<String, Error> {
    let animation = store.read(&name)?.animation()?;
    export::to_rust(&name, &animation).map_err(Error::Invalid)
}
