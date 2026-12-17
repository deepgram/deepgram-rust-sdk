//! CI-runnable tests for Flux STT versioned model names and the `model_info`
//! array of the `Connected` message, using a localhost WebSocket server so no
//! network access or API key is required.

#![cfg(feature = "listen")]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use deepgram::{
    common::{
        flux_response::FluxResponse,
        options::{Model, Options},
    },
    Deepgram,
};
use futures::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;

const REQUEST_ID: &str = "0193b1c8-6d3f-7a4e-b8f0-1234567890ab";
const MODEL_UUID: &str = "7f9c2f5e-3c1a-4c38-9a1e-2b7d1f0c6a11";

/// Bind a localhost listener that accepts one upgrade, records the request
/// URI, sends `frames` as text messages, then closes normally.
async fn spawn_mock_server(frames: Vec<String>) -> (u16, Arc<Mutex<Option<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port = listener.local_addr().expect("local addr").port();
    let uri = Arc::new(Mutex::new(None));
    let seen_uri = uri.clone();

    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accept");
        // The callback signature (and its large `ErrorResponse` Err variant)
        // is fixed by tungstenite's accept_hdr API.
        #[allow(clippy::result_large_err)]
        let callback = |request: &Request, mut response: Response| {
            *seen_uri.lock().unwrap() = Some(request.uri().to_string());
            response
                .headers_mut()
                .insert("dg-request-id", REQUEST_ID.parse().unwrap());
            Ok(response)
        };
        let mut ws = tokio_tungstenite::accept_hdr_async(stream, callback)
            .await
            .expect("upgrade");
        for frame in frames {
            ws.send(Message::Text(frame.into()))
                .await
                .expect("server send");
        }
        ws.close(Some(CloseFrame {
            code: CloseCode::Normal,
            reason: "".into(),
        }))
        .await
        .expect("server close");
        while let Some(Ok(_)) = ws.next().await {}
    });

    (port, uri)
}

fn client(port: u16) -> Deepgram {
    Deepgram::with_base_url_and_api_key(format!("http://127.0.0.1:{port}").as_str(), "fake-key")
        .expect("client")
}

fn connected_with_model_info(name: &str) -> String {
    format!(
        r#"{{"type":"Connected","request_id":"{REQUEST_ID}","sequence_id":0,"model_info":[{{"uuid":"{MODEL_UUID}","name":"{name}"}}]}}"#
    )
}

fn connected_without_model_info() -> String {
    format!(r#"{{"type":"Connected","request_id":"{REQUEST_ID}","sequence_id":0}}"#)
}

fn turn_info_update(sequence_id: usize) -> String {
    format!(
        r#"{{"type":"TurnInfo","request_id":"{REQUEST_ID}","sequence_id":{sequence_id},"event":"Update","turn_index":0,"audio_window_start":0.0,"audio_window_end":1.0,"transcript":"hello","words":[],"end_of_turn_confidence":0.5}}"#
    )
}

#[tokio::test]
async fn handle_reports_model_info_and_sends_exact_query() {
    let (port, uri) = spawn_mock_server(vec![
        connected_with_model_info("flux-general-multi-v1.5"),
        turn_info_update(1),
    ])
    .await;

    let dg = client(port);
    let options = Options::builder()
        .model(Model::FluxGeneralMultiV1_5)
        .keyterms(["Deepgram", "customer service"])
        .language_hint(["en", "es"])
        .build();
    let mut handle = dg
        .transcription()
        .flux_request_with_options(options)
        .handle()
        .await
        .expect("connect");

    assert_eq!(
        uri.lock().unwrap().as_deref(),
        Some(
            "/v2/listen?model=flux-general-multi-v1.5&keyterm=Deepgram&keyterm=customer+service&language_hint=en&language_hint=es"
        )
    );

    let first = tokio::time::timeout(Duration::from_secs(5), handle.receive())
        .await
        .expect("Connected must arrive")
        .expect("stream open")
        .expect("no error");
    assert!(matches!(
        first,
        FluxResponse::Connected { sequence_id: 0, .. }
    ));

    let info = handle
        .model_info()
        .expect("model_info is set before Connected is delivered");
    assert_eq!(info.len(), 1);
    assert_eq!(info[0].uuid, MODEL_UUID);
    assert_eq!(info[0].name, "flux-general-multi-v1.5");

    let second = tokio::time::timeout(Duration::from_secs(5), handle.receive())
        .await
        .expect("TurnInfo must arrive")
        .expect("stream open")
        .expect("no error");
    assert!(matches!(
        second,
        FluxResponse::TurnInfo { sequence_id: 1, .. }
    ));
    assert_eq!(
        handle.model_info().map(|info| info[0].name.clone()),
        Some("flux-general-multi-v1.5".to_string()),
        "later messages must not clear model_info"
    );
}

#[tokio::test]
async fn handle_without_model_info_reports_none() {
    let (port, _uri) =
        spawn_mock_server(vec![connected_without_model_info(), turn_info_update(1)]).await;

    let dg = client(port);
    let mut handle = dg
        .transcription()
        .flux_request()
        .handle()
        .await
        .expect("connect");

    let first = tokio::time::timeout(Duration::from_secs(5), handle.receive())
        .await
        .expect("Connected must arrive")
        .expect("stream open")
        .expect("a Connected message without model_info must still parse");
    assert!(matches!(first, FluxResponse::Connected { .. }));
    assert_eq!(handle.model_info(), None);

    let second = tokio::time::timeout(Duration::from_secs(5), handle.receive())
        .await
        .expect("TurnInfo must arrive")
        .expect("stream open")
        .expect("no error");
    assert!(matches!(second, FluxResponse::TurnInfo { .. }));
}

#[tokio::test]
async fn stream_reports_model_info() {
    let (port, _uri) =
        spawn_mock_server(vec![connected_with_model_info("flux-general-en-v1.5")]).await;

    let dg = client(port);
    let audio = futures::stream::iter([Ok::<_, std::io::Error>(bytes::Bytes::from_static(
        &[0u8; 320],
    ))]);
    let mut stream = dg
        .transcription()
        .flux_request_with_options(Options::builder().model(Model::FluxGeneralEn).build())
        .stream(audio)
        .await
        .expect("connect");

    let first = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .expect("Connected must arrive")
        .expect("stream open")
        .expect("no error");
    assert!(matches!(first, FluxResponse::Connected { .. }));

    let info = stream.model_info().expect("model_info after Connected");
    assert_eq!(info[0].name, "flux-general-en-v1.5");
}
