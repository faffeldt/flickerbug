//! The editor page, the API behind it and the MCP endpoint.

use std::{io, sync::Arc};

use axum::{
    Json, Router,
    body::Body,
    extract::{FromRef, Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get},
};
use futures_util::stream;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::{Deserialize, Serialize};

use crate::{
    animation::Animation,
    chip, export,
    exports::{Export, Exports, Overview},
    firmware::{self, Profiled},
    formula::{COSTS, Cost, FUNCTIONS},
    glsl::{self, Shader},
    mcp::Mcp,
    player::Player,
    store::{Error, Store},
    video::Format,
};

#[derive(Clone)]
struct Shared {
    store: Arc<Store>,
    exports: Arc<Exports>,
}

impl FromRef<Shared> for Arc<Store> {
    fn from_ref(shared: &Shared) -> Self {
        shared.store.clone()
    }
}

impl FromRef<Shared> for Arc<Exports> {
    fn from_ref(shared: &Shared) -> Self {
        shared.exports.clone()
    }
}

#[derive(Serialize)]
struct Opened {
    animation: Animation,
    scene: Scene,
}

/// What the browser needs to draw a revision on its own.
#[derive(Serialize)]
struct Scene {
    revision: String,
    shader: String,
    bitmaps: String,
    positions: Option<Vec<[f32; 2]>>,
    leds: usize,
    dot: f32,
}

impl Scene {
    fn new(revision: String, player: Player) -> Self {
        let Shader { source, bitmaps } = glsl::shader(&player);
        Self {
            revision,
            shader: source,
            bitmaps,
            leds: player.layout.leds,
            dot: player.layout.dot,
            positions: player.layout.positions,
        }
    }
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
        .route(
            "/view.js",
            get((
                [(header::CONTENT_TYPE, "text/javascript")],
                include_str!("view.js"),
            )),
        )
        .route(
            "/highlight.js",
            get((
                [(header::CONTENT_TYPE, "text/javascript")],
                include_str!("highlight.js"),
            )),
        )
        .route("/chip/{file}", get(chip_file))
        .route(
            "/favicon.svg",
            get((
                [(header::CONTENT_TYPE, "image/svg+xml")],
                include_str!("favicon.svg"),
            )),
        )
        .route("/api/costs", get(costs))
        .route("/api/animations", get(list))
        .route("/api/animations/{name}", get(open).put(save))
        .route("/api/animations/{name}/video/{format}", get(video))
        .route("/api/exports", get(list_exports).post(start_export))
        .route("/api/exports/{id}", delete(remove_export))
        .route("/api/exports/{id}/file", get(export_file))
        .route("/api/animations/{name}/rust", get(rust))
        .route("/api/animations/{name}/firmware", get(firmware))
        .route(
            "/api/animations/{name}/profiled-firmware",
            get(profiled_firmware),
        )
        .with_state(Shared {
            store,
            exports: Arc::new(Exports::new()),
        })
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

/// The emulator, which runs in the browser.
async fn chip_file(Path(file): Path<String>) -> Response {
    let Some((_, source)) = chip::FILES.iter().find(|(name, _)| *name == file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    ([(header::CONTENT_TYPE, "text/javascript")], *source).into_response()
}

/// What the author can use in code, with the price of each.
async fn costs() -> Json<Vec<Cost>> {
    let functions = FUNCTIONS.iter().map(|function| Cost {
        title: function.name,
        cycles: function.cycles,
    });
    Json(COSTS.iter().copied().chain(functions).collect())
}

async fn list(State(store): State<Arc<Store>>) -> Result<Json<Vec<String>>, Error> {
    store.list().map(Json)
}

/// Answers 304 without a body if the browser already has the current revision, because it asks often.
async fn open(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    let stored = store.read(&name)?;
    if headers
        .get(header::IF_NONE_MATCH)
        .is_some_and(|known| known == stored.revision.as_str())
    {
        return Ok(StatusCode::NOT_MODIFIED.into_response());
    }
    let (animation, player) = stored.parse()?;
    let scene = Scene::new(stored.revision, player);
    Ok(Json(Opened { animation, scene }).into_response())
}

async fn save(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
    Json(Save {
        revision,
        animation,
    }): Json<Save>,
) -> Result<Json<Scene>, Error> {
    let player = Player::new(&animation).map_err(Error::Invalid)?;
    let revision = store.write(&name, &animation.to_toml(), revision.as_deref())?;
    Ok(Json(Scene::new(revision, player)))
}

#[derive(Deserialize)]
struct NewExport {
    name: String,
    format: Format,
}

async fn start_export(
    State(store): State<Arc<Store>>,
    State(exports): State<Arc<Exports>>,
    Json(NewExport { name, format }): Json<NewExport>,
) -> Result<Json<u64>, Error> {
    let player = store.read(&name)?.player()?;
    Ok(Json(exports.start(name, format, player).id))
}

async fn list_exports(State(exports): State<Arc<Exports>>) -> Json<Vec<Overview>> {
    Json(exports.list())
}

async fn remove_export(State(exports): State<Arc<Exports>>, Path(id): Path<u64>) {
    exports.remove(id);
}

async fn export_file(
    State(exports): State<Arc<Exports>>,
    Path(id): Path<u64>,
) -> Result<Response, Error> {
    let export = exports.find(id).ok_or(Error::NotFound)?;
    download(&export).await
}

/// Exports and downloads in one request. The export stops if the client goes away.
async fn video(
    State(store): State<Arc<Store>>,
    State(exports): State<Arc<Exports>>,
    Path((name, format)): Path<(String, Format)>,
) -> Result<Response, Error> {
    struct Remove(Arc<Exports>, u64);
    impl Drop for Remove {
        fn drop(&mut self) {
            self.0.remove(self.1);
        }
    }
    let player = store.read(&name)?.player()?;
    let export = exports.start(name, format, player);
    let _remove = Remove(exports, export.id);
    download(&export).await
}

/// Waits until the export is finished.
async fn download(export: &Export) -> Result<Response, Error> {
    const CHUNK: usize = 1 << 20;
    let video = export.video().await.map_err(Error::Invalid)?;
    let name = format!("{}.{}", export.name, export.format.extension());
    let headers = [
        (
            header::CONTENT_TYPE,
            export.format.content_type().to_string(),
        ),
        (header::CONTENT_LENGTH, video.bytes.to_string()),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        ),
    ];
    let chunks = stream::try_unfold(0, move |at| {
        let video = video.clone();
        async move {
            let chunk = tokio::task::spawn_blocking(move || video.read(at, CHUNK)).await??;
            let next = at + chunk.len() as u64;
            io::Result::Ok((!chunk.is_empty()).then_some((chunk, next)))
        }
    });
    Ok((headers, Body::from_stream(chunks)).into_response())
}

async fn firmware(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Vec<u8>, Error> {
    let animation = store.read(&name)?.animation()?;
    let image = tokio::task::spawn_blocking(move || firmware::build(&name, &animation))
        .await
        .map_err(|error| Error::Invalid(error.to_string()))?
        .map_err(Error::Invalid)?;
    Ok(image)
}

async fn profiled_firmware(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Json<Profiled>, Error> {
    let animation = store.read(&name)?.animation()?;
    let profiled = tokio::task::spawn_blocking(move || firmware::profiled(&name, &animation))
        .await
        .map_err(|error| Error::Invalid(error.to_string()))?
        .map_err(Error::Invalid)?;
    Ok(Json(profiled))
}

async fn rust(State(store): State<Arc<Store>>, Path(name): Path<String>) -> Result<String, Error> {
    let animation = store.read(&name)?.animation()?;
    export::to_rust(&name, &animation).map_err(Error::Invalid)
}
