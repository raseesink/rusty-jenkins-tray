//! Offline production of unsigned update manifests from local release ZIPs.
use super::{
    Artifact, Document, MAX_ARCHIVE_BYTES, MAX_MANIFEST_BYTES, MetadataError, Target,
    VerifiedRelease, download::open_saved_archive, download_url, stable_version, validate_validity,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    ffi::OsString,
    fmt,
    io::{self, Read, Seek, Write},
    path::Path,
    sync::atomic::AtomicBool,
};

#[derive(Debug)]
pub enum Error {
    Arguments,
    Archive,
    Metadata(MetadataError),
    Output,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arguments => f.write_str("Usage: release-manifest VERSION PUBLISHED EXPIRES TARGET URL ZIP [TARGET URL ZIP ...]"),
            Self::Archive => f.write_str("A local archive could not be read or does not match the declared release."),
            Self::Metadata(error) => error.fmt(f),
            Self::Output => f.write_str("Could not write the release manifest."),
        }
    }
}

pub fn cli(
    args: &[OsString],
    output: &mut dyn Write,
    now: &mut dyn FnMut() -> u64,
) -> Result<(), Error> {
    let [version, published, expires, artifacts @ ..] = args else {
        return Err(Error::Arguments);
    };
    let (artifacts, extra) = artifacts.as_chunks::<3>();
    if artifacts.is_empty() || artifacts.len() > 3 || !extra.is_empty() {
        return Err(Error::Arguments);
    }
    let published = timestamp(published)?;
    let expires = timestamp(expires)?;
    validate_validity(published, expires, now()).map_err(Error::Metadata)?;
    let version =
        stable_version(version.to_str().ok_or(Error::Arguments)?).map_err(Error::Metadata)?;
    let mut seen = HashSet::new();
    let mut sources = Vec::new();
    for [target, url, path] in artifacts {
        let target =
            serde_json::from_value::<Target>(target.to_str().ok_or(Error::Arguments)?.into())
                .map_err(|_| Error::Arguments)?;
        if !seen.insert(target) {
            return Err(Error::Metadata(MetadataError::Artifacts));
        }
        let raw_url = url.to_str().ok_or(Error::Arguments)?;
        let url = download_url(raw_url).map_err(Error::Metadata)?;
        sources.push((target, raw_url, url, Path::new(path)));
    }

    let mut artifacts = Vec::new();
    for (target, raw_url, url, path) in sources {
        let mut input = open_saved_archive(path).map_err(|_| Error::Archive)?;
        if input.metadata().map_err(|_| Error::Archive)?.len() > MAX_ARCHIVE_BYTES {
            return Err(Error::Archive);
        }
        let (size, sha256) = measure(&mut input, MAX_ARCHIVE_BYTES)?;
        input.rewind().map_err(|_| Error::Archive)?;
        let release = VerifiedRelease {
            version: version.clone(),
            target,
            url,
            size,
            sha256,
            published_at: published,
            expires_at: expires,
        };
        release
            .inspect_package(&mut input, now, &AtomicBool::new(false))
            .map_err(|_| Error::Archive)?;
        artifacts.push(Artifact {
            target,
            format: target.format(),
            url: raw_url.to_owned(),
            size,
            sha256: sha256.iter().map(|b| format!("{b:02x}")).collect(),
        });
    }
    validate_validity(published, expires, now()).map_err(Error::Metadata)?;
    let document = Document {
        schema: 1,
        application_id: crate::bundle::APP_ID.into(),
        channel: "stable".into(),
        version: version.to_string(),
        published_unix_seconds: published,
        expires_unix_seconds: expires,
        artifacts,
    };
    let bytes =
        serde_json::to_vec_pretty(&document).expect("release document contains plain JSON fields");
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(Error::Metadata(MetadataError::Size));
    }
    output.write_all(&bytes).map_err(|_| Error::Output)
}

fn timestamp(value: &OsString) -> Result<u64, Error> {
    value
        .to_str()
        .and_then(|value| value.parse().ok())
        .ok_or(Error::Arguments)
}

fn measure(reader: &mut dyn Read, limit: u64) -> Result<(u64, [u8; 32]), Error> {
    let mut digest = Sha256::new();
    let mut input = reader.take(limit + 1);
    let mut buffer = [0; 65536];
    loop {
        match input.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => digest.update(&buffer[..count]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(Error::Archive),
        }
    }
    let size = limit + 1 - input.limit();
    if size == 0 || size > limit {
        return Err(Error::Archive);
    }
    Ok((size, digest.finalize().into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_stream_errors_and_detects_an_extra_byte() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("private fixture error"))
            }
        }

        for mut source in [
            &mut Broken as &mut dyn Read,
            &mut &b""[..],
            &mut &b"four"[..],
        ] {
            assert!(matches!(measure(&mut source, 3), Err(Error::Archive)));
        }
    }
}
