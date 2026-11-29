#[path = "support/update_https.rs"]
mod https;
use https::*;
use rusty_jenkins_tray::jenkins::{JenkinsClient, ProxyRouting, ReadError, TransportOptions};
use rusty_jenkins_tray::release::{
    MetadataError, Target, VerifiedRelease,
    artifact::ArtifactError,
    transport::{Feed, NetworkOptions, TransportError as E, UpdateClient},
    verify_release,
};
use std::{
    fs,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

fn feed(key: [u8; 32]) -> Feed {
    Feed::new(
        "https://updates.test/manifest.json",
        "https://updates.test/manifest.sig",
        key,
    )
    .unwrap()
}

#[test]
fn jenkins_additional_trust_requires_a_valid_chain_and_controller_name() {
    let server = Server::start_with_names(
        vec![ok(br#"{"jobs":[]}"#.to_vec()), ok(vec![])],
        &["127.0.0.1"],
    );
    let base = format!("https://{}/jenkins/", server.address);
    let direct = |roots| TransportOptions {
        roots,
        proxy: ProxyRouting::Direct,
    };
    let make_client = |base: &str, options| {
        JenkinsClient::with_transport(
            base,
            Some(("fixture".into(), "synthetic-api-token".into())),
            Duration::from_secs(3),
            options,
        )
        .unwrap()
    };
    let trusted = make_client(&base, direct(server.options().roots));
    assert!(trusted.children(&base).unwrap().is_empty());
    let ordinary = make_client(&base, direct(vec![]));
    assert_eq!(ordinary.children(&base), Err(ReadError::Transport));
    let seen = server.finish();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].starts_with("GET /jenkins/api/json?"));
    assert!(
        seen[0]
            .to_ascii_lowercase()
            .contains("authorization: basic ")
    );

    let mismatched = Server::start_with_names(vec![ok(vec![])], &["other.invalid"]);
    let other_base = format!("https://{}/jenkins/", mismatched.address);
    let client = make_client(&other_base, direct(mismatched.options().roots));
    assert_eq!(client.children(&other_base), Err(ReadError::Transport));
    assert!(mismatched.finish().is_empty());
}

#[test]
fn fixture_tls_root_and_dns_mapping_work_with_verified_reqwest() {
    let server = Server::start(vec![ok(b"fixture".to_vec())]);
    let options = server.options();
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .add_root_certificate(options.roots[0].clone())
        .resolve("updates.test", server.address)
        .build()
        .unwrap();
    let response = client.get("https://updates.test/").send().unwrap();
    assert_eq!(response.bytes().unwrap().as_ref(), b"fixture");
    assert_eq!(server.finish().len(), 1);
}
fn check(client: &UpdateClient, key: [u8; 32]) -> Result<Option<VerifiedRelease>, E> {
    client.check(
        &feed(key),
        "0.1.0",
        Target::WindowsX64,
        &mut || 1500,
        &AtomicBool::new(false),
    )
}
fn verified(bytes: &[u8]) -> VerifiedRelease {
    let (body, sig, key) = signed_metadata(bytes, "https://updates.test/archive.zip");
    verify_release(
        &body,
        sig.as_slice().try_into().unwrap(),
        &key,
        "0.1.0",
        Target::WindowsX64,
        1500,
    )
    .unwrap()
    .unwrap()
}

#[test]
fn signed_https_check_and_approved_cdn_download_never_forward_credentials_or_cookies() {
    let payload = vec![42; 150001];
    let (body, sig, key) = signed_metadata(&payload, "https://updates.test/archive.zip");
    let mut first = ok(body);
    first.headers.splice(
        first.headers.len() - 2..first.headers.len() - 2,
        b"Set-Cookie: private=session\r\n".iter().copied(),
    );
    let server = Server::start(vec![
        first,
        ok(sig),
        response(
            302,
            "Location: https://cdn.test/download?private_token=fixture\r\n",
            vec![],
        ),
        ok(payload.clone()),
    ]);
    let mut options = server.options();
    options.redirect_origins = vec!["https://cdn.test".into()];
    let client = UpdateClient::with_options(options).unwrap();
    let release = check(&client, key).unwrap().unwrap();
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    client
        .download(&release, &output, &mut || 1500, &AtomicBool::new(false))
        .unwrap();
    assert_eq!(fs::read(output).unwrap(), payload);
    let requests = server.finish();
    assert_eq!(requests.len(), 4);
    assert!(requests[3].starts_with("GET /download?private_token=fixture HTTP/1.1"));
    assert!(requests[3].to_lowercase().contains("host: cdn.test"));
    for request in requests {
        let lower = request.to_lowercase();
        for forbidden in [
            "authorization:",
            "proxy-authorization:",
            "cookie:",
            "referer:",
            "range:",
        ] {
            assert!(!lower.contains(forbidden));
        }
        assert!(lower.contains("accept-encoding: identity"));
        assert!(request.contains(concat!("RustyJenkinsTray/", env!("CARGO_PKG_VERSION"))));
    }
}

#[test]
fn relative_redirects_support_each_standard_get_redirect_status() {
    for status in [301, 302, 303, 307, 308] {
        let (body, sig, key) = signed_metadata(b"archive", "https://updates.test/archive.zip");
        let server = Server::start(vec![
            response(status, "Location: /moved.json\r\n", vec![]),
            ok(body),
            ok(sig),
        ]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert!(check(&client, key).unwrap().is_some());
        let requests = server.finish();
        assert_eq!(requests.len(), 3);
        assert!(requests[1].starts_with("GET /moved.json "));
    }
}

#[test]
fn unsafe_ambiguous_and_unapproved_redirects_are_refused_before_next_request() {
    for location in [
        "http://updates.test/a",
        "https://user@updates.test/a",
        "https://@updates.test/a",
        "https://cdn.test/a",
        "https://updates.test:444/a",
        "/a#fragment",
        "/bad\\path",
        "/bad path",
        "https:/updates.test/a",
        "https:///updates.test/a",
        "//updates.test/a#x",
        "https://[invalid/a",
        "",
    ] {
        let server = Server::start(vec![response(
            302,
            &format!("Location: {location}\r\n"),
            vec![],
        )]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert_eq!(
            check(&client, [7; 32]).unwrap_err(),
            E::Redirect,
            "location fixture: {location}"
        );
        assert_eq!(server.finish().len(), 1);
    }
    for headers in [
        "".to_owned(),
        "Location: /a\r\nLocation: /b\r\n".to_owned(),
        format!("Location: /{}\r\n", "a".repeat(4097)),
    ] {
        let server = Server::start(vec![response(302, &headers, vec![])]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Redirect);
        assert_eq!(server.finish().len(), 1);
    }
    let mut reply = response(302, "", vec![]);
    reply.headers =
        b"HTTP/1.1 302 Fixture\r\nConnection: close\r\nLocation: /\xff\r\n\r\n".to_vec();
    let server = Server::start(vec![reply]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Redirect);
    assert_eq!(server.finish().len(), 1);
}

#[test]
fn redirect_budget_accepts_three_hops_and_rejects_four() {
    let (body, sig, key) = signed_metadata(b"archive", "https://updates.test/archive.zip");
    let server = Server::start(vec![
        response(302, "Location: /one\r\n", vec![]),
        response(307, "Location: /two\r\n", vec![]),
        response(308, "Location: /three\r\n", vec![]),
        ok(body),
        ok(sig),
    ]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert!(check(&client, key).unwrap().is_some());
    assert_eq!(server.finish().len(), 5);
    let server = Server::start(
        (0..4)
            .map(|_| response(302, "Location: /loop\r\n", vec![]))
            .collect(),
    );
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert_eq!(check(&client, key).unwrap_err(), E::Redirect);
    assert_eq!(server.finish().len(), 4);
}

#[test]
fn final_status_and_non_identity_encoding_are_explicit_errors_without_retries() {
    for status in [204, 206, 304, 401, 404, 500] {
        let server = Server::start(vec![response(status, "", vec![])]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Http(status));
        assert_eq!(server.finish().len(), 1);
    }
    for headers in [
        "Content-Encoding: gzip\r\n",
        "Content-Encoding: br\r\n",
        "Content-Encoding: identity\r\nContent-Encoding: deflate\r\n",
    ] {
        let server = Server::start(vec![response(200, headers, vec![])]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Encoding);
        assert_eq!(server.finish().len(), 1);
    }
    let (body, sig, key) = signed_metadata(b"archive", "https://updates.test/archive.zip");
    let server = Server::start(vec![
        response(200, "Content-Encoding: IDENTITY\r\n", body),
        ok(sig),
    ]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert!(check(&client, key).unwrap().is_some());
    server.finish();
}

#[test]
fn metadata_and_signature_bodies_are_bounded_and_authenticated_before_no_update() {
    for reply in [
        response(200, "Content-Length: 65537\r\n", vec![]),
        response(200, "", vec![b' '; 65537]),
    ] {
        let server = Server::start(vec![reply]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Size);
        server.finish();
    }
    let (body, _, key) = signed_metadata(b"archive", "https://updates.test/archive.zip");
    for (sig, error) in [
        (vec![0; 63], E::SignatureLength),
        (vec![0; 65], E::Size),
        (vec![0; 64], E::Metadata(MetadataError::Signature)),
    ] {
        let server = Server::start(vec![ok(body.clone()), ok(sig)]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert_eq!(check(&client, key).unwrap_err(), error);
        assert_eq!(server.finish().len(), 2);
    }
    let mut padded = body.clone();
    padded.resize(65536, b' ');
    let (sig, key) = sign(&padded);
    let server = Server::start(vec![ok(padded), ok(sig)]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert!(check(&client, key).unwrap().is_some());
    server.finish();
    let (sig, key) = sign(&body);
    let server = Server::start(vec![ok(body), ok(sig)]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert!(
        client
            .check(
                &feed(key),
                "1.0.0+local",
                Target::WindowsX64,
                &mut || 1500,
                &AtomicBool::new(false)
            )
            .unwrap()
            .is_none()
    );
    server.finish();
    let (sig, key) = sign(b"private invalid JSON");
    let server = Server::start(vec![ok(b"private invalid JSON".to_vec()), ok(sig)]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert_eq!(
        check(&client, key).unwrap_err(),
        E::Metadata(MetadataError::Document)
    );
    server.finish();
}

#[test]
fn truncated_and_stalled_metadata_reads_fail_with_a_shared_network_budget() {
    let server = Server::start(vec![response(
        200,
        "Content-Length: 100\r\n",
        b"short".to_vec(),
    )]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Body);
    server.finish();
    let mut reply = ok(vec![b' '; 20]);
    reply.body_delay = Duration::from_millis(400);
    let server = Server::start(vec![reply]);
    let mut options = server.options();
    options.timeout = Duration::from_millis(150);
    let client = UpdateClient::with_options(options).unwrap();
    assert!(matches!(check(&client, [7; 32]), Err(E::Body | E::Timeout)));
    server.finish();
    let (body, sig, key) = signed_metadata(b"archive", "https://updates.test/archive.zip");
    let mut first = ok(body);
    first.body_delay = Duration::from_millis(200);
    let mut second = ok(sig);
    second.header_delay = Duration::from_millis(400);
    let server = Server::start(vec![first, second]);
    let mut options = server.options();
    options.timeout = Duration::from_millis(500);
    let client = UpdateClient::with_options(options).unwrap();
    assert_eq!(check(&client, key).unwrap_err(), E::Timeout);
    assert_eq!(server.finish().len(), 2);
}

#[test]
fn tls_trust_and_hostname_checks_are_not_disabled_by_network_options() {
    let server = Server::start(vec![ok(vec![])]);
    let mut options = server.options();
    options.roots.clear();
    let client = UpdateClient::with_options(options).unwrap();
    assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Network);
    assert!(server.finish().is_empty());
    let server = Server::start(vec![ok(vec![])]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    let source = Feed::new(
        "https://mismatch.test/m",
        "https://mismatch.test/s",
        [7; 32],
    )
    .unwrap();
    assert_eq!(
        client
            .check(
                &source,
                "0.1.0",
                Target::WindowsX64,
                &mut || 1500,
                &AtomicBool::new(false)
            )
            .unwrap_err(),
        E::Network
    );
    assert!(server.finish().is_empty());
}

#[test]
fn cancellation_and_expired_artifact_metadata_prevent_new_network_requests() {
    let client = UpdateClient::new(Duration::from_secs(1)).unwrap();
    let cancelled = AtomicBool::new(true);
    assert_eq!(
        client
            .check(
                &feed([7; 32]),
                "0.1.0",
                Target::WindowsX64,
                &mut || 1500,
                &cancelled
            )
            .unwrap_err(),
        E::Cancelled
    );
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    let release = verified(b"archive");
    assert_eq!(
        client.download(&release, &output, &mut || 1500, &cancelled),
        Err(E::Cancelled)
    );
    for now in [999, 2000] {
        assert_eq!(
            client.download(&release, &output, &mut || now, &AtomicBool::new(false)),
            Err(E::Artifact(ArtifactError::Freshness))
        );
    }
    let client = UpdateClient::new(Duration::from_nanos(1)).unwrap();
    assert_eq!(check(&client, [7; 32]).unwrap_err(), E::Timeout);
    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = cancelled.clone();
    let mut first = ok(vec![b' '; 16]);
    first.after_headers = Some(Box::new(move || flag.store(true, Ordering::Release)));
    let server = Server::start(vec![first]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert_eq!(
        client
            .check(
                &feed([7; 32]),
                "0.1.0",
                Target::WindowsX64,
                &mut || 1500,
                &cancelled
            )
            .unwrap_err(),
        E::Cancelled
    );
    server.finish();
    assert!(!output.exists());
}

#[test]
fn artifact_failures_never_publish_partial_or_corrupt_bytes() {
    let payload = b"archive";
    let release = verified(payload);
    for (reply, error) in [
        (
            response(200, "Content-Length: 8\r\n", payload.to_vec()),
            ArtifactError::Size,
        ),
        (
            response(200, "", b"archiv!".to_vec()),
            ArtifactError::Digest,
        ),
        (response(200, "", b"short".to_vec()), ArtifactError::Size),
        (
            response(200, "", b"archive extra".to_vec()),
            ArtifactError::Size,
        ),
        (
            response(200, "Content-Length: 7\r\n", b"short".to_vec()),
            ArtifactError::Read,
        ),
    ] {
        let server = Server::start(vec![reply]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            client.download(
                &release,
                &root.path().join("release.zip"),
                &mut || 1500,
                &AtomicBool::new(false)
            ),
            Err(E::Artifact(error))
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
        server.finish();
    }
    let server = Server::start(vec![ok(payload.to_vec())]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    fs::write(&output, b"keep").unwrap();
    assert_eq!(
        client.download(&release, &output, &mut || 1500, &AtomicBool::new(false)),
        Err(E::Artifact(ArtifactError::Exists))
    );
    assert_eq!(fs::read(output).unwrap(), b"keep");
    server.finish();
}

#[test]
fn configuration_and_error_messages_are_explicit_without_private_network_data() {
    for timeout in [Duration::ZERO, Duration::from_secs(301)] {
        assert!(matches!(UpdateClient::new(timeout), Err(E::Configuration)));
    }
    for origin in [
        "http://cdn.test",
        "https://cdn.test/path",
        "https://user@cdn.test",
    ] {
        assert!(matches!(
            UpdateClient::with_options(NetworkOptions {
                redirect_origins: vec![origin.into()],
                ..Default::default()
            }),
            Err(E::Configuration)
        ));
    }
    assert!(matches!(
        UpdateClient::with_options(NetworkOptions {
            roots: vec![reqwest::Certificate::from_der(b"invalid DER").unwrap()],
            ..Default::default()
        }),
        Err(E::Configuration)
    ));
    for (manifest, sig) in [
        ("http://updates.test/m", "https://updates.test/s"),
        ("https://updates.test/m", "https://cdn.test/s"),
        ("https://updates.test/m", "http://updates.test/s"),
        ("https://updates.test/m?q=private", "https://updates.test/s"),
    ] {
        assert!(matches!(
            Feed::new(manifest, sig, [7; 32]),
            Err(E::Configuration)
        ));
    }
    for error in [
        E::Configuration,
        E::Cancelled,
        E::Timeout,
        E::Network,
        E::Body,
        E::Http(403),
        E::Redirect,
        E::Encoding,
        E::Size,
        E::SignatureLength,
        E::Metadata(MetadataError::Signature),
        E::Artifact(ArtifactError::Digest),
    ] {
        let _: &dyn std::error::Error = &error;
        let message = error.to_string();
        assert!(!message.contains("private_token"));
        assert!(!message.contains("https://"));
        assert!(!message.is_empty());
    }
}

#[test]
fn same_origin_query_redirects_do_not_misclassify_nested_urls_as_authority() {
    for location in [
        "?next=https://user@elsewhere.invalid/path",
        "manifest.json?next=https://user@elsewhere.invalid/path",
    ] {
        let (body, sig, key) = signed_metadata(b"archive", "https://updates.test/archive.zip");
        let server = Server::start(vec![
            response(302, &format!("Location: {location}\r\n"), vec![]),
            ok(body),
            ok(sig),
        ]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert!(check(&client, key).unwrap().is_some());
        let requests = server.finish();
        assert_eq!(requests.len(), 3);
        assert!(requests[1].to_lowercase().contains("host: updates.test"));
        assert!(requests[1].contains("?next=https://user@elsewhere.invalid/path"));
    }
}

#[test]
fn streamed_chunked_artifacts_and_body_timeouts_preserve_verification() {
    let payload = b"archive";
    let release = verified(payload);
    let server = Server::start(vec![response(
        200,
        "Transfer-Encoding: chunked\r\n",
        b"3\r\narc\r\n4\r\nhive\r\n0\r\n\r\n".to_vec(),
    )]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    client
        .download(&release, &output, &mut || 1500, &AtomicBool::new(false))
        .unwrap();
    assert_eq!(fs::read(&output).unwrap(), payload);
    server.finish();
    fs::remove_file(&output).unwrap();
    let mut stalled = ok(payload.to_vec());
    stalled.body_delay = Duration::from_millis(400);
    let server = Server::start(vec![stalled]);
    let mut options = server.options();
    options.timeout = Duration::from_millis(150);
    let client = UpdateClient::with_options(options).unwrap();
    assert!(matches!(
        client.download(&release, &output, &mut || 1500, &AtomicBool::new(false)),
        Err(E::Artifact(ArtifactError::Read) | E::Timeout)
    ));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    server.finish();
    for reply in [
        response(404, "", vec![]),
        response(200, "Content-Encoding: gzip\r\n", vec![]),
    ] {
        let server = Server::start(vec![reply]);
        let client = UpdateClient::with_options(server.options()).unwrap();
        assert!(matches!(
            client.download(&release, &output, &mut || 1500, &AtomicBool::new(false)),
            Err(E::Http(404) | E::Encoding)
        ));
        assert!(!output.exists());
        server.finish();
    }
}

#[test]
fn cancellation_after_body_headers_wins_over_body_result() {
    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = cancelled.clone();
    let mut first = ok(vec![b' '; 64]);
    first.body.clear(); // advertised bytes never arrive: cancellation must override the I/O failure
    first.after_headers = Some(Box::new(move || {
        std::thread::sleep(Duration::from_millis(100));
        flag.store(true, Ordering::Release);
    }));
    let server = Server::start(vec![first]);
    let client = UpdateClient::with_options(server.options()).unwrap();
    assert_eq!(
        client
            .check(
                &feed([7; 32]),
                "0.1.0",
                Target::WindowsX64,
                &mut || 1500,
                &cancelled
            )
            .unwrap_err(),
        E::Cancelled
    );
    assert_eq!(server.finish().len(), 1);
}
