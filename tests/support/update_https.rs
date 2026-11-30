use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::transport::NetworkOptions;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

pub struct Reply {
    pub headers: Vec<u8>,
    pub body: Vec<u8>,
    pub header_delay: Duration,
    pub body_delay: Duration,
    pub after_headers: Option<Box<dyn FnOnce() + Send>>,
}
pub fn response(status: u16, headers: &str, body: impl Into<Vec<u8>>) -> Reply {
    Reply {
        headers: format!("HTTP/1.1 {status} Fixture\r\nConnection: close\r\n{headers}\r\n")
            .into_bytes(),
        body: body.into(),
        header_delay: Duration::ZERO,
        body_delay: Duration::ZERO,
        after_headers: None,
    }
}
pub fn ok(body: impl Into<Vec<u8>>) -> Reply {
    let body = body.into();
    response(200, &format!("Content-Length: {}\r\n", body.len()), body)
}
pub struct Server {
    pub address: SocketAddr,
    root: reqwest::Certificate,
    #[allow(dead_code)] // Used by the Jenkins settings fixture.
    pub root_pem: String,
    task: thread::JoinHandle<Vec<String>>,
}
impl Server {
    pub fn start(replies: Vec<Reply>) -> Self {
        Self::start_with_names(replies, &["updates.test", "cdn.test"])
    }

    pub fn start_with_names(replies: Vec<Reply>, names: &[&str]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let now = time::OffsetDateTime::now_utc();
        let mut ca = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        ca.distinguished_name
            .push(rcgen::DnType::CommonName, "TEST ONLY ephemeral root");
        ca.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        ca.key_usages = vec![
            rcgen::KeyUsagePurpose::KeyCertSign,
            rcgen::KeyUsagePurpose::CrlSign,
        ];
        ca.not_before = now - time::Duration::days(1);
        ca.not_after = now + time::Duration::days(30);
        let ca_key = rcgen::KeyPair::generate().unwrap();
        let ca_cert = ca.self_signed(&ca_key).unwrap();
        let root = reqwest::Certificate::from_der(ca_cert.der()).unwrap();
        let issuer = rcgen::Issuer::from_params(&ca, &ca_key);
        let mut leaf = rcgen::CertificateParams::new(
            names
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>(),
        )
        .unwrap();
        leaf.distinguished_name
            .push(rcgen::DnType::CommonName, "updates.test");
        leaf.not_before = now - time::Duration::days(1);
        leaf.not_after = now + time::Duration::days(30);
        leaf.key_usages = vec![rcgen::KeyUsagePurpose::DigitalSignature];
        leaf.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
        let leaf_key = rcgen::KeyPair::generate().unwrap();
        let leaf_cert = leaf.signed_by(&leaf_key, &issuer).unwrap();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![leaf_cert.der().clone()],
                rustls::pki_types::PrivateKeyDer::Pkcs8(
                    rustls::pki_types::PrivatePkcs8KeyDer::from(leaf_key.serialize_der()),
                ),
            )
            .unwrap();
        let config = Arc::new(config);
        let task = thread::spawn(move || {
            let mut seen = Vec::new();
            for mut reply in replies {
                let deadline = Instant::now() + Duration::from_secs(8);
                let (socket, _) = loop {
                    match listener.accept() {
                        Ok(value) => break value,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            assert!(Instant::now() < deadline, "fixture request did not arrive");
                            thread::sleep(Duration::from_millis(1));
                        }
                        Err(error) => panic!("fixture accept: {error}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                socket
                    .set_write_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let connection = rustls::ServerConnection::new(config.clone()).unwrap();
                let mut stream = rustls::StreamOwned::new(connection, socket);
                let mut request = Vec::new();
                let mut byte = [0];
                while !request.ends_with(b"\r\n\r\n") && request.len() < 16384 {
                    if stream.read_exact(&mut byte).is_err() {
                        break;
                    }
                    request.push(byte[0]);
                }
                if !request.ends_with(b"\r\n\r\n") {
                    continue;
                }
                seen.push(String::from_utf8(request).unwrap());
                thread::sleep(reply.header_delay);
                if stream.write_all(&reply.headers).is_err() {
                    continue;
                }
                if stream.flush().is_err() {
                    continue;
                }
                if let Some(callback) = reply.after_headers.take() {
                    callback();
                }
                thread::sleep(reply.body_delay);
                let _ = stream.write_all(&reply.body);
                let _ = stream.flush();
                stream.conn.send_close_notify();
                let _ = stream.flush();
            }
            seen
        });
        Self {
            address,
            root,
            root_pem: ca_cert.pem(),
            task,
        }
    }
    pub fn options(&self) -> NetworkOptions {
        NetworkOptions {
            roots: vec![self.root.clone()],
            dns_overrides: vec![
                ("updates.test".into(), self.address),
                ("cdn.test".into(), self.address),
                ("mismatch.test".into(), self.address),
            ],
            ..Default::default()
        }
    }
    pub fn finish(self) -> Vec<String> {
        self.task.join().unwrap()
    }
}
pub fn signed_metadata(payload: &[u8], url: &str) -> (Vec<u8>, Vec<u8>, [u8; 32]) {
    let hash: String = Sha256::digest(payload)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let bytes=serde_json::to_vec(&serde_json::json!({"schema":1,"application_id":"org.rustyjenkinstray.app","channel":"stable","version":"1.0.0","published_unix_seconds":1000,"expires_unix_seconds":2000,"artifacts":[{"target":"x86_64-pc-windows-msvc","format":"windows-portable-zip","url":url,"size":payload.len(),"sha256":hash}]})).unwrap();
    let (signature, key) = sign(&bytes);
    (bytes, signature, key)
}
pub fn sign(bytes: &[u8]) -> (Vec<u8>, [u8; 32]) {
    let key = SigningKey::from_bytes(&[7; 32]);
    (
        key.sign(&[b"RustyJenkinsTray release manifest v1\n".as_slice(), bytes].concat())
            .to_bytes()
            .to_vec(),
        key.verifying_key().to_bytes(),
    )
}
