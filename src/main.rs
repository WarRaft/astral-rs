//! The game run here, for trying: the API and `public/`, at
//! http://127.0.0.1:3010 (`PORT` for another; the site's own is 3000).

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::{Bytes, Incoming};
use hyper::{Request, Response, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::path::{Component, Path};
use std::sync::Arc;
use two_lighthouses::rooms::{self, Rooms};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3010);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("http://127.0.0.1:{port}");
    let rooms = Arc::new(Rooms::default());
    loop {
        let (stream, _) = listener.accept().await?;
        let rooms = rooms.clone();
        tokio::spawn(async move {
            let service = service_fn(move |r| answer(r, rooms.clone()));
            // A browser gone mid-answer is no matter.
            let _ = http1::Builder::new().serve_connection(TokioIo::new(stream), service).await;
        });
    }
}

async fn answer(r: Request<Incoming>, rooms: Arc<Rooms>) -> Result<Response<Full<Bytes>>, Infallible> {
    let (head, body) = r.into_parts();
    let path = head.uri.path();
    let (status, kind, bytes) = if path.starts_with("/api/") {
        let body = Limited::new(body, 64 * 1024).collect().await.map(|b| b.to_bytes()).unwrap_or_default();
        let (status, value) = rooms
            .handle(&rooms::Request {
                method: head.method.as_str(),
                path,
                query: head.uri.query().unwrap_or(""),
                token: head.headers.get("x-duel").and_then(|v| v.to_str().ok()),
                body: &body,
            })
            .unwrap_or((404, serde_json::json!({ "error": "Нет такого адреса" })));
        (status, "application/json", value.to_string().into_bytes())
    } else {
        file(path)
    };
    let response = Response::builder()
        .status(status)
        .header("content-type", kind)
        .header("cache-control", "no-store")
        .body(Full::new(bytes.into()))
        .expect("a plain response");
    Ok(response)
}

fn file(path: &str) -> (u16, &'static str, Vec<u8>) {
    let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
    let rel = Path::new(name);
    let kind = match rel.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("mjs") => "text/javascript; charset=utf-8",
        _ => "application/octet-stream",
    };
    let inside = rel.components().all(|c| matches!(c, Component::Normal(_)));
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("public");
    match inside.then(|| std::fs::read(public.join(rel))) {
        Some(Ok(bytes)) => (200, kind, bytes),
        _ => (404, "text/plain; charset=utf-8", "Нет такого файла".into()),
    }
}
