#[path = "support/release_artifact_fixture.rs"]
mod fixture;
#[path = "support/release_artifact_storage.rs"]
mod storage;

use fixture::release as verified;
use rusty_jenkins_tray::release::{VerifiedRelease, artifact::ArtifactError as E};
use std::{
    cell::Cell,
    fs,
    io::{self, Read},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

struct Reader<F>(F);
impl<F: FnMut(&mut [u8]) -> io::Result<usize>> Read for Reader<F> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        (self.0)(buffer)
    }
}
fn publish(release: &VerifiedRelease, reader: &mut dyn Read, output: &Path) -> Result<(), E> {
    release.publish_artifact(reader, output, &mut || 1500, &AtomicBool::new(false))
}
fn empty(root: &Path) {
    assert_eq!(
        fs::read_dir(root).unwrap().count(),
        0,
        "partial staging must be discarded"
    );
}

#[test]
fn matching_bytes_stream_through_short_and_interrupted_reads_with_bounded_buffers() {
    for length in [1, 65536, 150001] {
        let bytes: Vec<_> = (0..length).map(|i| (i % 251) as u8).collect();
        let release = verified(&bytes);
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("release.zip");
        let maximum = Cell::new(0);
        let mut source = bytes.as_slice();
        let mut interrupted = true;
        let mut reader = Reader(|buffer: &mut [u8]| {
            maximum.set(maximum.get().max(buffer.len()));
            if interrupted {
                interrupted = false;
                return Err(io::ErrorKind::Interrupted.into());
            }
            let limit = buffer.len().min(997);
            source.read(&mut buffer[..limit])
        });
        publish(&release, &mut reader, &output).unwrap();
        assert_eq!(fs::read(&output).unwrap(), bytes);
        assert!(maximum.get() <= 65536);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&output).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
}

#[test]
fn short_overlong_and_wrong_digest_streams_never_publish() {
    let expected = b"complete archive bytes";
    let release = verified(expected);
    for (bytes, error) in [
        (&expected[..expected.len() - 1], E::Size),
        (b"".as_slice(), E::Size),
        (b"complete archive byte!".as_slice(), E::Digest),
    ] {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            publish(&release, &mut &bytes[..], &root.path().join("release.zip")),
            Err(error)
        );
        empty(root.path());
    }
    for length in [3, 65536, 70000] {
        let root = tempfile::tempdir().unwrap();
        let release = verified(&vec![0; length]);
        let consumed = Cell::new(0);
        let mut reader = Reader(|buffer: &mut [u8]| {
            buffer.fill(0);
            consumed.set(consumed.get() + buffer.len());
            Ok(buffer.len())
        });
        assert_eq!(
            publish(&release, &mut reader, &root.path().join("release.zip")),
            Err(E::Size)
        );
        assert_eq!(consumed.get(), length + 1);
        empty(root.path());
    }
}

#[test]
fn read_failures_before_and_after_exact_bytes_are_redacted_and_cleaned() {
    for prefix in [b"".as_slice(), b"par".as_slice(), b"partial".as_slice()] {
        let root = tempfile::tempdir().unwrap();
        let release = verified(b"partial");
        let mut source = prefix;
        let mut reader = Reader(|buffer: &mut [u8]| {
            if source.is_empty() {
                Err(io::Error::other("private backend response /token/path"))
            } else {
                source.read(buffer)
            }
        });
        assert_eq!(
            publish(&release, &mut reader, &root.path().join("release.zip")),
            Err(E::Read)
        );
        empty(root.path());
    }
}

#[test]
fn initial_controls_prevent_reads_and_transfer_controls_discard_partial_bytes() {
    let release = verified(b"complete");
    for (time, cancel, error) in [
        (999, false, E::Freshness),
        (2000, false, E::Freshness),
        (1500, true, E::Cancelled),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut reader =
            Reader(|_: &mut [u8]| -> io::Result<usize> { panic!("stopped request must not read") });
        assert_eq!(
            release.publish_artifact(
                &mut reader,
                &root.path().join("release.zip"),
                &mut || time,
                &AtomicBool::new(cancel)
            ),
            Err(error)
        );
        empty(root.path());
    }
    for expire in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let cancelled = AtomicBool::new(false);
        let now = Cell::new(1500);
        let reads = Cell::new(0);
        let mut reader = Reader(|buffer: &mut [u8]| {
            reads.set(reads.get() + 1);
            assert_eq!(reads.get(), 1, "control must stop subsequent reads");
            buffer[0] = b'c';
            if expire {
                now.set(2000);
            } else {
                cancelled.store(true, Ordering::Release);
            }
            Ok(1)
        });
        let error = if expire { E::Freshness } else { E::Cancelled };
        assert_eq!(
            release.publish_artifact(
                &mut reader,
                &root.path().join("release.zip"),
                &mut || now.get(),
                &cancelled
            ),
            Err(error)
        );
        empty(root.path());
    }
    let root = tempfile::tempdir().unwrap();
    let cancelled = AtomicBool::new(false);
    let mut reader = Reader(|_: &mut [u8]| {
        cancelled.store(true, Ordering::Release);
        Err(io::ErrorKind::Interrupted.into())
    });
    assert_eq!(
        release.publish_artifact(
            &mut reader,
            &root.path().join("release.zip"),
            &mut || 1500,
            &cancelled
        ),
        Err(E::Cancelled)
    );
    empty(root.path());
}

#[test]
fn invalid_or_existing_destinations_are_preserved_without_reading() {
    let release = verified(b"archive");
    let root = tempfile::tempdir().unwrap();
    let mut reader =
        Reader(|_: &mut [u8]| -> io::Result<usize> { panic!("invalid destination must not read") });
    for path in [root.path().join("bad.txt"), root.path().to_owned()] {
        assert_eq!(publish(&release, &mut reader, &path), Err(E::Destination));
    }
    let output = root.path().join("release.zip");
    fs::write(&output, b"previous data").unwrap();
    assert_eq!(publish(&release, &mut reader, &output), Err(E::Exists));
    assert_eq!(fs::read(&output).unwrap(), b"previous data");
    fs::remove_file(&output).unwrap();
    fs::create_dir(&output).unwrap();
    assert_eq!(publish(&release, &mut reader, &output), Err(E::Exists));
    fs::remove_dir(&output).unwrap();
    assert_eq!(
        publish(
            &release,
            &mut reader,
            &root.path().join("absent/release.zip")
        ),
        Err(E::Storage)
    );
    let parent = root.path().join("parent-file");
    fs::write(&parent, b"keep").unwrap();
    assert_eq!(
        publish(&release, &mut reader, &parent.join("release.zip")),
        Err(E::Storage)
    );
    assert_eq!(fs::read(&parent).unwrap(), b"keep");
}

#[cfg(unix)]
#[test]
fn symlink_destinations_including_dangling_links_are_never_replaced() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("target");
    let output = root.path().join("release.zip");
    std::os::unix::fs::symlink(&target, &output).unwrap();
    let release = verified(b"archive");
    assert_eq!(
        publish(&release, &mut b"archive".as_slice(), &output),
        Err(E::Exists)
    );
    assert_eq!(fs::read_link(&output).unwrap(), target);
    fs::write(&target, b"private retained bytes").unwrap();
    assert_eq!(
        publish(&release, &mut b"archive".as_slice(), &output),
        Err(E::Exists)
    );
    assert_eq!(fs::read(&target).unwrap(), b"private retained bytes");
}

#[test]
fn destination_created_by_the_reader_survives_final_publication() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    let mut source = b"archive".as_slice();
    let mut reader = Reader(|buffer: &mut [u8]| {
        if !output.exists() {
            fs::write(&output, b"competing data").unwrap();
        }
        source.read(buffer)
    });
    assert_eq!(
        publish(&verified(b"archive"), &mut reader, &output),
        Err(E::Exists)
    );
    assert_eq!(fs::read(&output).unwrap(), b"competing data");
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn errors_expose_fixed_categories_only() {
    for error in [
        E::Destination,
        E::Exists,
        E::Read,
        E::Size,
        E::Digest,
        E::Storage,
        E::Cancelled,
        E::Freshness,
    ] {
        let _: &dyn std::error::Error = &error;
        assert!(!error.to_string().contains("private"));
        assert!(!error.to_string().contains("/token/path"));
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn relative_destination_child() {
    if std::env::var_os("RUSTY_ARTIFACT_RELATIVE_FIXTURE").is_none() {
        return;
    }
    publish(
        &verified(b"archive"),
        &mut b"archive".as_slice(),
        Path::new("release.zip"),
    )
    .unwrap();
    assert_eq!(fs::read("release.zip").unwrap(), b"archive");
}

#[test]
fn relative_destination_uses_the_callers_existing_directory() {
    let root = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "relative_destination_child", "--nocapture"])
        .env("RUSTY_ARTIFACT_RELATIVE_FIXTURE", "1")
        .current_dir(root.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "relative artifact child failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn publication_time_bounds_are_inclusive_then_exclusive() {
    for now in [1000, 1999] {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("release.zip");
        verified(b"archive")
            .publish_artifact(
                &mut b"archive".as_slice(),
                &output,
                &mut || now,
                &AtomicBool::new(false),
            )
            .unwrap();
        assert_eq!(fs::read(output).unwrap(), b"archive");
    }
}

#[test]
fn late_directory_or_symlink_destinations_are_preserved() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    let mut source = b"archive".as_slice();
    let mut created = false;
    let mut reader = Reader(|buffer: &mut [u8]| {
        if !created {
            fs::create_dir(&output).unwrap();
            created = true;
        }
        source.read(buffer)
    });
    assert!(publish(&verified(b"archive"), &mut reader, &output).is_err());
    assert!(output.is_dir());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);

    #[cfg(unix)]
    {
        fs::remove_dir(&output).unwrap();
        let target = root.path().join("absent-target");
        let mut source = b"archive".as_slice();
        let mut created = false;
        let mut reader = Reader(|buffer: &mut [u8]| {
            if !created {
                std::os::unix::fs::symlink(&target, &output).unwrap();
                created = true;
            }
            source.read(buffer)
        });
        assert!(publish(&verified(b"archive"), &mut reader, &output).is_err());
        assert_eq!(fs::read_link(&output).unwrap(), target);
        assert!(!target.exists());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
