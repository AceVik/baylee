//! Local Adventure editor. The browser never selects a server-side file or
//! model endpoint. A valid content package is the only persistence boundary.

#![forbid(unsafe_code)]

mod assets;
mod draft;
mod figure;
mod pack;

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use clap::Parser;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[derive(Parser)]
#[command(about = "Lokaler Karteneditor für Baylee Adventure")]
struct Options {
    /// Read and save this JSON pack. A missing file starts with the shipped pack.
    #[arg(long, default_value = "target/world-editor/sonnenhain.json")]
    file: PathBuf,
    /// Check an existing file without starting the editor.
    #[arg(long)]
    check: bool,
    /// Local HTTP port (0 selects a free port).
    #[arg(long, default_value_t = 28796)]
    port: u16,
    /// Optional installed Ollama name, lmstudio:ALIAS, deepseek:deepseek-flash
    /// or deepseek:deepseek-v4-pro. External requests require local credentials
    /// and explicit confirmation in the editor for each draft.
    #[arg(long)]
    model: Option<String>,
}

struct Editor {
    file: PathBuf,
    writer: Option<draft::Writer>,
    host: String,
    writing: Arc<Mutex<()>>,
    drafting: Arc<Mutex<()>>,
    previews: Arc<tokio::sync::Semaphore>,
}

type Failure = (StatusCode, String);
type Data = State<Arc<Editor>>;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Options::parse();
    if args.check {
        let world = baylee_world_engine::World::load(&args.file)?;
        println!("{}", world.digest());
        return Ok(());
    }
    pack::read(&args.file).map_err(|(_, message)| anyhow::anyhow!(message))?;
    let writer = args
        .model
        .map(draft::Writer::configured)
        .transpose()
        .map_err(anyhow::Error::msg)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, args.port)).await?;
    let host = listener.local_addr()?.to_string();
    println!("Baylee · Welteditor   http://{host}/");
    println!("Paket   {}", args.file.display());
    let editor = Arc::new(Editor {
        file: args.file,
        writer,
        host,
        writing: Arc::default(),
        drafting: Arc::default(),
        previews: Arc::new(tokio::sync::Semaphore::new(2)),
    });
    let app = Router::new()
        .route("/", get(assets::index))
        .route("/{name}", get(assets::file))
        .route("/api/pack", get(open).post(save))
        .route("/api/check", post(validate))
        .route(
            "/api/figure",
            post(figure::preview).layer(DefaultBodyLimit::max(2048)),
        )
        .route("/api/draft", post(draft::request))
        .layer(DefaultBodyLimit::max(pack::LIMIT))
        .layer(middleware::from_fn_with_state(editor.clone(), local))
        .with_state(editor);
    axum::serve(listener, app).await?;
    Ok(())
}

fn allowed(host: &str, method: &Method, headers: &HeaderMap) -> bool {
    let field = |key| headers.get(key).and_then(|v| v.to_str().ok());
    // Pin Host as well as Origin to exclude DNS rebinding. A browser cannot
    // submit the custom header cross-origin without a successful preflight.
    field("host") == Some(host)
        && (!headers.contains_key("origin") || field("origin") == Some(&format!("http://{host}")))
        && (method == Method::GET
            || method == Method::HEAD
            || (method == Method::POST
                && headers.contains_key("origin")
                && field("x-baylee-editor") == Some("1")
                && field("content-type") == Some("application/json")))
}

async fn local(State(editor): Data, request: Request, next: Next) -> Response {
    if !allowed(&editor.host, request.method(), request.headers()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        "cross-origin-resource-policy",
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'"),
    );
    response
}

async fn work<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(task).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Verarbeitung fehlgeschlagen.".into(),
        )
    })?
}

async fn open(State(editor): Data) -> Result<Json<Value>, Failure> {
    work(move || {
        let (source, revision) = pack::read(&editor.file)?;
        let name = editor
            .file
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("welt.json");
        let writer = editor.writer.as_ref();
        Ok(Json(json!({
            "source":source, "revision":revision, "name":name,
            "model":writer.map(draft::Writer::name),
            "remote":writer.is_some_and(draft::Writer::is_remote)
        })))
    })
    .await
}

async fn validate(body: Bytes) -> Result<String, Failure> {
    work(move || pack::validate(&body)).await
}

async fn save(State(editor): Data, headers: HeaderMap, body: Bytes) -> Result<String, Failure> {
    let revision = headers
        .get(header::IF_MATCH)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
        .ok_or_else(|| {
            (
                StatusCode::PRECONDITION_REQUIRED,
                "Dateistand fehlt.".to_string(),
            )
        })?;
    let guard = editor.writing.clone().lock_owned().await;
    work(move || {
        let _guard = guard;
        pack::save(&editor.file, &body, &revision)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutating_requests_are_local_only() {
        let host = "127.0.0.1:28796";
        let mut headers = HeaderMap::new();
        headers.insert("host", host.parse().unwrap());
        headers.insert("content-type", HeaderValue::from_static("application/json"));
        headers.insert("origin", HeaderValue::from_static("http://127.0.0.1:28796"));
        assert!(!allowed(host, &Method::POST, &headers));
        headers.insert("x-baylee-editor", HeaderValue::from_static("1"));
        assert!(allowed(host, &Method::POST, &headers));
        assert!(!allowed("some.host.test", &Method::GET, &headers));
        headers.insert("origin", HeaderValue::from_static("https://elsewhere.test"));
        assert!(!allowed(host, &Method::POST, &headers));
        headers.remove("origin");
        assert!(!allowed(host, &Method::POST, &headers));
        assert!(allowed(host, &Method::GET, &headers));
    }
}
