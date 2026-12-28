//! The editor page, the API behind it and the MCP endpoint.

use std::{io, sync::Arc};

use axum::{
    Json, Router,
    body::Body,
    extract::{FromRef, Path, Query, Request, State, WebSocketUpgrade},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get},
};
use base64::{Engine, prelude::BASE64_STANDARD};
use futures_util::stream;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::{Deserialize, Serialize};

use crate::{
    chip,
    exports::{Export, Exports, Overview},
    firmware::{self, Profiled},
    language,
    mcp::Mcp,
    player::{self, Player},
    project::{self, Problem, Project},
    reference::{COSTS, ENTRIES, Entry},
    store::{Error, Store, Stored},
    video::Format,
};

const MAX_VIDEO_SECONDS: f32 = 600.0;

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
    revision: String,
    code: String,
}

/// What the browser needs to run a revision on its own.
#[derive(Serialize)]
struct Compiled {
    revision: String,
    problems: Vec<Problem>,
    /// WebAssembly in Base64, missing if there are errors.
    program: Option<String>,
}

#[derive(Deserialize)]
struct Save {
    revision: Option<String>,
    code: String,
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
            "/code.js",
            get((
                [(header::CONTENT_TYPE, "text/javascript")],
                include_str!("code.js"),
            )),
        )
        .route(
            "/codemirror.js",
            get((
                [(header::CONTENT_TYPE, "text/javascript")],
                include_str!("../vendor/codemirror/codemirror.js"),
            )),
        )
        .route("/chip/{file}", get(|file| script(chip::FILES, file)))
        .route("/player/{file}", get(|file| script(player::FILES, file)))
        .route(
            "/favicon.svg",
            get((
                [(header::CONTENT_TYPE, "image/svg+xml")],
                include_str!("favicon.svg"),
            )),
        )
        .route("/api/reference", get(reference))
        .route("/api/language", get(language_place))
        .route("/api/language/server", get(language_server))
        .route("/api/animations", get(list))
        .route("/api/animations/{name}", get(open).put(save))
        .route("/api/animations/{name}/video/{format}", get(video))
        .route("/api/exports", get(list_exports).post(start_export))
        .route("/api/exports/{id}", delete(remove_export))
        .route("/api/exports/{id}/file", get(export_file))
        .route("/api/animations/{name}/program", get(program))
        .route("/api/animations/{name}/project", get(archive))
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

/// Keeps other websites from reaching the server, through a domain that resolves to this machine or directly.
/// They could otherwise change animations and talk to rust-analyzer, which can start programs.
async fn only_local(headers: HeaderMap, request: Request, next: Next) -> Response {
    let host = headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
        .unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let is_own_page = headers.get(header::ORIGIN).is_none_or(|origin| {
        origin
            .to_str()
            .is_ok_and(|origin| origin == format!("http://{host}"))
    });
    if matches!(name, "localhost" | "127.0.0.1") && is_own_page {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

/// Code that runs in the browser and in Node.
async fn script(files: &[(&str, &'static str)], Path(file): Path<String>) -> Response {
    let Some((_, source)) = files.iter().find(|(name, _)| *name == file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    ([(header::CONTENT_TYPE, "text/javascript")], *source).into_response()
}

#[derive(Serialize)]
struct Reference {
    entries: &'static [Entry],
    costs: &'static [(&'static str, u32)],
}

async fn reference() -> Json<Reference> {
    Json(Reference {
        entries: &ENTRIES,
        costs: COSTS,
    })
}

/// Where rust-analyzer finds the project and the file that stands for the open animation.
#[derive(Serialize)]
struct LanguagePlace {
    root: String,
    file: String,
}

async fn language_place() -> Result<Json<LanguagePlace>, Error> {
    let place = || {
        let file = project::animation_file()?;
        if !file.exists() {
            Project::open("")?;
        }
        let uri = |path: &std::path::Path| format!("file://{}", path.display());
        Ok(LanguagePlace {
            root: uri(&project::dir()?),
            file: uri(&file),
        })
    };
    blocking(place).await.map(Json)
}

async fn language_server(upgrade: WebSocketUpgrade) -> Response {
    upgrade.on_upgrade(language::connect)
}

/// For work that takes long or waits for other programs.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, Error> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| Error::Invalid(error.to_string()))?
        .map_err(Error::Invalid)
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
    Ok(Json(Opened {
        revision: stored.revision,
        code: stored.code,
    })
    .into_response())
}

/// Returns the new revision.
async fn save(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
    Json(Save { revision, code }): Json<Save>,
) -> Result<Json<String>, Error> {
    store.write(&name, &code, revision.as_deref()).map(Json)
}

async fn program(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Json<Compiled>, Error> {
    let Stored { revision, code } = store.read(&name)?;
    let build = blocking(move || project::build(&code)).await?;
    Ok(Json(Compiled {
        revision,
        problems: build.problems.clone(),
        program: build
            .program
            .as_ref()
            .map(|program| BASE64_STANDARD.encode(program)),
    }))
}

#[derive(Deserialize)]
struct NewExport {
    name: String,
    format: Format,
    seconds: f32,
}

/// Runs the animation once, so the author hears about errors now and not when it is the turn of the export.
async fn player(store: &Store, name: &str, seconds: f32) -> Result<Player, Error> {
    if !(seconds > 0.0 && seconds <= MAX_VIDEO_SECONDS) {
        return Err(Error::Invalid(format!(
            "a video can have up to {MAX_VIDEO_SECONDS} seconds"
        )));
    }
    let code = store.read(name)?.code;
    blocking(move || Player::new(&code)).await
}

async fn start_export(
    State(store): State<Arc<Store>>,
    State(exports): State<Arc<Exports>>,
    Json(NewExport {
        name,
        format,
        seconds,
    }): Json<NewExport>,
) -> Result<Json<u64>, Error> {
    let player = player(&store, &name, seconds).await?;
    Ok(Json(exports.start(name, format, player, seconds).id))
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

#[derive(Deserialize)]
struct Length {
    seconds: f32,
}

/// Exports and downloads in one request. The export stops if the client goes away.
async fn video(
    State(store): State<Arc<Store>>,
    State(exports): State<Arc<Exports>>,
    Path((name, format)): Path<(String, Format)>,
    Query(Length { seconds }): Query<Length>,
) -> Result<Response, Error> {
    struct Remove(Arc<Exports>, u64);
    impl Drop for Remove {
        fn drop(&mut self) {
            self.0.remove(self.1);
        }
    }
    let player = player(&store, &name, seconds).await?;
    let export = exports.start(name, format, player, seconds);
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
    let code = store.read(&name)?.code;
    blocking(move || firmware::build(&code)).await
}

async fn profiled_firmware(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Json<Profiled>, Error> {
    let code = store.read(&name)?.code;
    blocking(move || firmware::profiled(&code)).await.map(Json)
}

/// The Cargo project of an animation.
async fn archive(
    State(store): State<Arc<Store>>,
    Path(name): Path<String>,
) -> Result<Response, Error> {
    let archive = project::archive(&name, &store.read(&name)?.code)?;
    let headers = [
        (header::CONTENT_TYPE, "application/x-tar".to_string()),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}.tar\""),
        ),
    ];
    Ok((headers, archive).into_response())
}
