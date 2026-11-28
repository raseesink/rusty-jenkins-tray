use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::{SIGNING_PREFIX, Target, service::unix_now, verify_release};
use std::process::Command;

#[allow(dead_code)]
#[path = "support/package_fixture.rs"]
mod package_fixture;

fn invocation(version: &str) -> Command {
    let now = unix_now();
    let mut command = Command::new(env!("CARGO_BIN_EXE_release-manifest"));
    command.args([version, &(now - 1).to_string(), &(now + 3600).to_string()]);
    command
}

#[test]
fn exact_generated_bytes_verify_for_each_archive() {
    let dir = tempfile::tempdir().unwrap();
    let windows = package_fixture::zip(&package_fixture::windows());
    let mac = package_fixture::zip(&package_fixture::mac());
    let windows_path = dir.path().join("Windows portable.zip");
    let mac_path = dir.path().join("Mac development.zip");
    std::fs::write(&windows_path, &windows).unwrap();
    std::fs::write(&mac_path, &mac).unwrap();

    let output = invocation("1.0.0")
        .args([
            "x86_64-pc-windows-msvc",
            "https://release.example/windows.zip",
        ])
        .arg(&windows_path)
        .args(["aarch64-apple-darwin", "https://release.example/mac.zip"])
        .arg(&mac_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let key = SigningKey::from_bytes(&[41; 32]);
    let signature = key
        .sign(&[SIGNING_PREFIX, &output.stdout].concat())
        .to_bytes();
    for (target, archive, url) in [
        (
            Target::WindowsX64,
            windows,
            "https://release.example/windows.zip",
        ),
        (Target::MacArm64, mac, "https://release.example/mac.zip"),
    ] {
        let release = verify_release(
            &output.stdout,
            &signature,
            &key.verifying_key().to_bytes(),
            "0.9.0",
            target,
            unix_now(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(release.url().as_str(), url);
        assert_eq!(release.size(), archive.len() as u64);
        assert_eq!(
            release
                .sha256()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            package_fixture::hex(&archive)
        );
    }
}

#[test]
fn malformed_metadata_or_later_archive_emits_no_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private fixture.zip");
    std::fs::write(&path, package_fixture::zip(&package_fixture::windows())).unwrap();
    let args = [
        "x86_64-pc-windows-msvc",
        "https://release.example/windows.zip",
    ];
    for output in [
        invocation("1.1.0").args(args).arg(&path).output().unwrap(),
        invocation("1.0.0")
            .args(args)
            .arg(&path)
            .args(args)
            .arg(&path)
            .output()
            .unwrap(),
        invocation("1.0.0")
            .args(args)
            .arg(&path)
            .args(["aarch64-apple-darwin", "https://release.example/mac.zip"])
            .arg(&path)
            .output()
            .unwrap(),
        invocation("1.0.0")
            .args([args[0], "http://release.example/windows.zip"])
            .arg(&path)
            .output()
            .unwrap(),
    ] {
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            !error.is_empty()
                && !error.contains("private fixture")
                && !error.contains("release.example")
        );
    }
}

#[test]
fn successful_generation_reports_output_flush_failures() {
    use rusty_jenkins_tray::release::manifest::{Error, cli};
    use std::io::{self, Write};

    struct UnavailableOutput {
        fail_write: bool,
        received: usize,
    }
    impl Write for UnavailableOutput {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.fail_write {
                return Err(io::Error::other("private output write failure"));
            }
            self.received += bytes.len();
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("private output flush failure"))
        }
    }

    let directory = tempfile::tempdir().unwrap();
    let zip = directory.path().join("windows.zip");
    std::fs::write(&zip, package_fixture::zip(&package_fixture::windows())).unwrap();
    let args = [
        "1.0.0",
        "1000",
        "2000",
        "x86_64-pc-windows-msvc",
        "https://release.example/windows.zip",
        zip.to_str().unwrap(),
    ]
    .map(std::ffi::OsString::from);
    for fail_write in [true, false] {
        let mut writer = UnavailableOutput {
            fail_write,
            received: 0,
        };
        let error = cli(&args, &mut writer, &mut || 1500).unwrap_err();
        assert!(matches!(error, Error::Output));
        assert_eq!(error.to_string(), "Could not write the release manifest.");
        assert_eq!(writer.received == 0, fail_write);
    }
}

#[test]
fn invalid_cli_arguments_and_unavailable_archives_fail_cleanly() {
    let args = [
        "1.0.0",
        "1000",
        "2000",
        "x86_64-pc-windows-msvc",
        "https://release.example/windows.zip",
        "missing private archive.zip",
    ];
    let mut bad_time = args;
    bad_time[1] = "yesterday";
    let mut bad_target = args;
    bad_target[3] = "unknown";
    for input in [
        &args[..0],
        &args[..4],
        &bad_time[..],
        &bad_target[..],
        &args[..],
    ] {
        use rusty_jenkins_tray::release::manifest::cli;
        let mut output = Vec::new();
        let result = cli(
            &input
                .iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>(),
            &mut output,
            &mut || 1500,
        );
        assert!(result.is_err() && output.is_empty());
    }
    let output = Command::new(env!("CARGO_BIN_EXE_release-manifest"))
        .output()
        .unwrap();
    assert!(!output.status.success() && output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("Usage:")
    );
}

#[test]
fn draft_size_and_final_validity_are_checked_before_stdout() {
    use rusty_jenkins_tray::release::{
        MAX_MANIFEST_BYTES, MetadataError,
        manifest::{Error, cli},
    };
    let directory = tempfile::tempdir().unwrap();
    let zip = directory.path().join("windows.zip");
    std::fs::write(&zip, package_fixture::zip(&package_fixture::windows())).unwrap();
    let mut args = [
        "1.0.0",
        "1000",
        "2000",
        "x86_64-pc-windows-msvc",
        "https://release.example/windows.zip",
        zip.to_str().unwrap(),
    ]
    .map(std::ffi::OsString::from);
    let mut output = Vec::new();
    let mut calls = 0;
    cli(&args, &mut output, &mut || {
        calls += 1;
        1500
    })
    .unwrap();
    output.clear();
    let mut seen = 0;
    assert!(matches!(
        cli(&args, &mut output, &mut || {
            seen += 1;
            if seen == calls { 2000 } else { 1500 }
        }),
        Err(Error::Metadata(MetadataError::Freshness))
    ));
    assert!(output.is_empty());

    args[4] = format!("https://release.example/{}", "a".repeat(MAX_MANIFEST_BYTES)).into();
    assert!(matches!(
        cli(&args, &mut output, &mut || 1500),
        Err(Error::Metadata(MetadataError::Size))
    ));
    assert!(output.is_empty());
}

#[test]
fn rejects_each_bad_metadata_field_and_empty_zip_before_publication() {
    use rusty_jenkins_tray::release::manifest::{Error, cli};
    use std::ffi::OsString;
    let directory = tempfile::tempdir().unwrap();
    let empty = directory.path().join("empty.zip");
    std::fs::File::create(&empty).unwrap();
    let args = [
        "1.0.0",
        "1000",
        "2000",
        "x86_64-pc-windows-msvc",
        "https://release.example/windows.zip",
        empty.to_str().unwrap(),
    ]
    .map(OsString::from);
    #[cfg(target_os = "macos")]
    let invalid_text = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(vec![255])
    };
    #[cfg(target_os = "windows")]
    let invalid_text = {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[0xd800])
    };
    let mut output = Vec::new();
    for index in [0, 3, 4] {
        let mut with_invalid_text = args.clone();
        with_invalid_text[index] = invalid_text.clone();
        assert!(matches!(
            cli(&with_invalid_text, &mut output, &mut || 1500),
            Err(Error::Arguments)
        ));
    }
    for (index, value) in [(0, "1.0.0-rc.1"), (2, "tomorrow"), (2, "1400")] {
        let mut invalid = args.clone();
        invalid[index] = value.into();
        assert!(cli(&invalid, &mut output, &mut || 1500).is_err());
    }
    assert!(matches!(
        cli(&args, &mut output, &mut || 1500),
        Err(Error::Archive)
    ));
    assert!(output.is_empty());
}

#[test]
fn measurement_handles_bounded_reads_and_rewinds() {
    use rusty_jenkins_tray::release::manifest::{Error, measure_archive};
    use std::io::{self, Cursor, Read, Seek, SeekFrom};

    struct Source {
        bytes: Cursor<&'static [u8]>,
        read_error: Option<io::ErrorKind>,
        fail_seek: bool,
    }
    impl Read for Source {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if let Some(error) = self.read_error.take() {
                return Err(error.into());
            }
            self.bytes.read(buffer)
        }
    }
    impl Seek for Source {
        fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
            if self.fail_seek {
                return Err(io::Error::other("private seek error"));
            }
            self.bytes.seek(position)
        }
    }
    for (bytes, read_error, fail_seek, succeeds) in [
        (&b"zip"[..], Some(io::ErrorKind::Interrupted), false, true),
        (
            &b"zip"[..],
            Some(io::ErrorKind::PermissionDenied),
            false,
            false,
        ),
        (&b"zip"[..], None, true, false),
        (&b"four"[..], None, false, false),
        (&b""[..], None, false, false),
    ] {
        let mut source = Source {
            bytes: Cursor::new(bytes),
            read_error,
            fail_seek,
        };
        let result = measure_archive(&mut source, 0, 3);
        if succeeds {
            assert_eq!(result.unwrap().0, 3);
            assert_eq!(source.bytes.position(), 0);
        } else {
            assert!(matches!(result, Err(Error::Archive)));
        }
    }
    let mut oversized = Cursor::new(b"four");
    assert!(matches!(
        measure_archive(&mut oversized, 4, 3),
        Err(Error::Archive)
    ));
    assert_eq!(oversized.position(), 0);
}
