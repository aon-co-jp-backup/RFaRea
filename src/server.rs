//! One loopback SSR connection. No REST routes or client-selected templates.
use crate::{Component, Text};
use http_body_util::Full;
use hyper::{body::Bytes, server::conn::http1, service::service_fn, Method, Request, Response};
use hyper_util::rt::TokioIo;
use std::{convert::Infallible, time::Duration};
use tokio::net::TcpStream;

pub async fn serve_page(
    stream: TcpStream,
    title: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut spec = crate::adaptive::Page::new(&title);
    spec.dynamic = true;
    serve_adaptive(
        stream,
        spec,
        |_| true,
        move || format!("<h1>{}</h1>", Text(&title).render()),
    )
    .await
}

/// Loopback SSR. Serve any registered local bundles through the fronting web host.
pub async fn serve_adaptive(
    stream: TcpStream,
    spec: crate::adaptive::Page,
    guard: impl Fn(&Request<hyper::body::Incoming>) -> bool + Send + Sync + 'static,
    render: impl Fn() -> String + Send + Sync + 'static,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if !stream.peer_addr()?.ip().is_loopback() {
        return Err("local preview only".into());
    }
    let service = service_fn(move |req: Request<hyper::body::Incoming>| {
        if req.method() == Method::GET && req.uri().path() == "/_adaptive/boot.mjs" {
            let result = Response::builder()
                .header("Content-Type", "text/javascript; charset=utf-8")
                .body(Full::new(Bytes::from_static(
                    crate::adaptive::LOADER.as_bytes(),
                )))
                .unwrap();
            return std::future::ready(Ok::<_, Infallible>(result));
        }
        if req.method() == Method::GET && req.uri().path() == "/_adaptive/tauri.mjs" {
            let result = Response::builder()
                .header("Content-Type", "text/javascript; charset=utf-8")
                .body(Full::new(Bytes::from_static(
                    crate::adaptive::TAURI_BRIDGE.as_bytes(),
                )))
                .unwrap();
            return std::future::ready(Ok::<_, Infallible>(result));
        }
        let allowed = req.method() == Method::GET
            && req.uri().path_and_query().map(|p| p.as_str()) == Some("/");
        let (status, page) = if !allowed {
            (404, Bytes::new())
        } else if !guard(&req) {
            (403, Bytes::new())
        } else {
            match spec.render(true, &render) {
                Ok(out) => (200, Bytes::from(out.html)),
                Err(_) => (500, Bytes::new()),
            }
        };
        let result = Response::builder()
            .status(status)
            .header("Content-Type", "text/html; charset=utf-8")
            .header(
                "Content-Security-Policy",
                "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; frame-ancestors 'none'",
            )
            .header("X-Content-Type-Options", "nosniff")
            .header("Cache-Control", "no-store")
            .body(Full::new(if allowed { page.clone() } else { Bytes::new() }))
            .unwrap();
        std::future::ready(Ok::<_, Infallible>(result))
    });
    tokio::time::timeout(
        Duration::from_secs(5),
        http1::Builder::new()
            .keep_alive(false)
            .max_buf_size(16384)
            .serve_connection(TokioIo::new(stream), service),
    )
    .await??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    #[tokio::test(flavor = "current_thread")]
    async fn loopback() {
        for (path, status) in [
            ("/", "200 OK"),
            ("/unknown", "404 Not Found"),
            ("/_adaptive/boot.mjs", "200 OK"),
            ("/_adaptive/tauri.mjs", "200 OK"),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let mut client = TcpStream::connect(listener.local_addr().unwrap())
                .await
                .unwrap();
            let (stream, _) = listener.accept().await.unwrap();
            let task = tokio::spawn(serve_page(stream, "<test>".into()));
            client
                .write_all(format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
                .await
                .unwrap();
            let mut response = String::new();
            client.read_to_string(&mut response).await.unwrap();
            task.await.unwrap().unwrap();
            assert!(response.contains(status));
            assert_eq!(response.contains("&lt;test&gt;"), path == "/");
            if path == "/_adaptive/boot.mjs" {
                assert!(response.contains("WebAssembly.validate"));
            }
            if path == "/_adaptive/tauri.mjs" {
                assert!(response.contains("createTauriV2Compat"));
                assert!(response.contains("createReaxtConnectTransport"));
            }
        }
    }
}
