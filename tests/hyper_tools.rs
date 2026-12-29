#![cfg(feature = "hyper-tools")]

use eva_common::{
    hyper_response,
    hyper_tools::{HContent, HResultX, streamed_response},
};
use http_body_util::BodyExt;
use hyper::{HeaderMap, StatusCode, header};
use std::path::Path;

#[tokio::test]
async fn response_macro_needs_no_body_import() {
    let resp = hyper_response!(StatusCode::OK, "hello").unwrap();
    assert_eq!(
        resp.into_body().collect().await.unwrap().to_bytes(),
        "hello"
    );
    let empty = hyper_response!(StatusCode::NO_CONTENT).unwrap();
    assert_eq!(empty.status(), StatusCode::NO_CONTENT);
    assert!(
        empty
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .is_empty()
    );
}

#[tokio::test]
async fn static_response_keeps_headers_and_streams_frames() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let file = hyper_static::serve::static_file(&path, Some("text/plain"), &HeaderMap::new(), 128)
        .await
        .unwrap();
    let result = Ok(HContent::HyperResult(file.map(streamed_response)));
    let resp = result.into_hyper_response().unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers()[header::CONTENT_TYPE], "text/plain");
    assert!(resp.headers().contains_key(header::ETAG));
    let mut body = resp.into_body();
    let mut bytes = Vec::new();
    let mut frames = 0;
    while let Some(frame) = body.frame().await {
        bytes.extend_from_slice(&frame.unwrap().into_data().unwrap());
        frames += 1;
    }
    assert!(frames > 1);
    assert_eq!(bytes, std::fs::read(path).unwrap());
}
