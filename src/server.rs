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
    if !stream.peer_addr()?.ip().is_loopback() {
        return Err("local preview only".into());
    }
    let page = Bytes::from(format!(
        "<!doctype html><meta charset=utf-8><h1>{}</h1>",
        Text(&title).render()
    ));
    let service = service_fn(move |req: Request<hyper::body::Incoming>| {
        let allowed = req.method() == Method::GET
            && req.uri().path_and_query().map(|p| p.as_str()) == Some("/");
        let result = Response::builder()
            .status(if allowed { 200 } else { 404 })
            .header("Content-Type", "text/html; charset=utf-8")
            .header(
                "Content-Security-Policy",
                "default-src 'none'; frame-ancestors 'none'",
            )
            .header("X-Content-Type-Options", "nosniff")
            .header("Cache-Control", "no-store")
            .body(Full::new(if allowed { page.clone() } else { Bytes::new() }))
            .unwrap();
        async move { Ok::<_, Infallible>(result) }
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
        for (path, status) in [("/", "200 OK"), ("/unknown", "404 Not Found")] {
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
        }
    }
}
