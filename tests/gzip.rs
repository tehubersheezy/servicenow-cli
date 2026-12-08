//! Response compression end to end.
//!
//! JSON requests ask for gzip and decode it; a download asks for the bytes as
//! stored. Each mock answers only when the `Accept-Encoding` it expects
//! arrives, so a passing test proves what went on the wire, not only that a
//! body was readable.

mod common;

use common::{ProfileSpec, sn_cmd, write_profiles};
use flate2::{Compression, write::GzEncoder};
use serde_json::{Value, json};
use std::io::Write;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn profile_dir(server: &MockServer) -> tempfile::TempDir {
    write_profiles(
        "test",
        &[ProfileSpec {
            name: "test",
            instance: &server.uri(),
            username: "u",
            password: "p",
        }],
    )
}

fn gzipped(body: &Value) -> ResponseTemplate {
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(body.to_string().as_bytes()).unwrap();
    ResponseTemplate::new(200)
        .insert_header("Content-Encoding", "gzip")
        .set_body_raw(enc.finish().unwrap(), "application/json")
}

fn stdout_json(out: &assert_cmd::assert::Assert) -> Value {
    serde_json::from_slice(&out.get_output().stdout).expect("stdout is JSON")
}

#[tokio::test(flavor = "current_thread")]
async fn a_table_read_asks_for_gzip_and_decodes_it() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/now/table/incident"))
        .and(header("accept-encoding", "gzip"))
        .respond_with(gzipped(&json!({"result": [{"number": "INC0000001"}]})))
        .mount(&server)
        .await;
    let tmp = profile_dir(&server);

    tokio::task::spawn_blocking(move || {
        let out = sn_cmd(tmp.path())
            .args(["table", "list", "incident"])
            .assert()
            .success();
        assert_eq!(stdout_json(&out), json!([{"number": "INC0000001"}]));
    })
    .await
    .unwrap();
}

/// A caller who sets the header by hand used to get a parse failure, because
/// nothing decoded the body they had asked for.
#[tokio::test(flavor = "current_thread")]
async fn raw_with_a_hand_set_accept_encoding_still_decodes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/now/table/incident"))
        .and(header("accept-encoding", "gzip"))
        .respond_with(gzipped(&json!({"result": [{"number": "INC0000002"}]})))
        .mount(&server)
        .await;
    let tmp = profile_dir(&server);

    tokio::task::spawn_blocking(move || {
        let out = sn_cmd(tmp.path())
            .args([
                "raw",
                "GET",
                "/api/now/table/incident",
                "-H",
                "Accept-Encoding: gzip",
            ])
            .assert()
            .success();
        // `raw` keeps the envelope.
        assert_eq!(
            stdout_json(&out),
            json!({"result": [{"number": "INC0000002"}]})
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn a_download_asks_for_the_bytes_as_stored() {
    let body: Vec<u8> = (0..200_000).map(|i| (i % 251) as u8).collect();
    let expected = body.clone();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/now/attachment/a1b2c3/file"))
        .and(header("accept-encoding", "identity"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(body)
                .insert_header("Content-Type", "application/octet-stream"),
        )
        .mount(&server)
        .await;
    let tmp = profile_dir(&server);

    tokio::task::spawn_blocking(move || {
        let dest_dir = tempfile::tempdir().unwrap();
        let dest = dest_dir.path().join("a.bin");
        sn_cmd(tmp.path())
            .args([
                "attachment",
                "download",
                "a1b2c3",
                "--out",
                dest.to_str().unwrap(),
            ])
            .assert()
            .success();
        assert_eq!(std::fs::read(&dest).unwrap(), expected);
    })
    .await
    .unwrap();
}
