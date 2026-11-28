//! Offline production and verification of update manifests for local release ZIPs.
use super::{
    Artifact, Document, MAX_ARCHIVE_BYTES, MAX_MANIFEST_BYTES, MetadataError, Target,
    VerifiedRelease,
    artifact::ArtifactError,
    authenticate, digest,
    download::open_saved_archive,
    download_url,
    package::{InspectionError, PackageReader},
    stable_version, validate_artifacts, validate_validity,
};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    ffi::{OsStr, OsString},
    fmt,
    io::{self, Read, Write},
    path::Path,
    sync::atomic::AtomicBool,
};

#[derive(Debug)]
pub enum Error {
    Arguments,
    Archive,
    SignedInput,
    ReleaseSet,
    Metadata(MetadataError),
    Output,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arguments => f.write_str(concat!(
                "Usage: release-manifest VERSION PUBLISHED EXPIRES TARGET URL ZIP [TARGET URL ZIP ...]\n",
                "       release-manifest --verify VERSION MANIFEST SIGNATURE PUBLIC_KEY TARGET ZIP [TARGET ZIP ...]",
            )),
            Self::Archive => f.write_str("A local archive could not be read or does not match the declared release."),
            Self::SignedInput => f.write_str("A signed metadata file could not be read."),
            Self::ReleaseSet => f.write_str("The signed release does not match the expected version and target set."),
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
    if let Some((mode, inputs)) = args.split_first()
        && mode == "--verify"
    {
        return verify(inputs, now);
    }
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
        let target = parse_target(target)?;
        if !seen.insert(target) {
            return Err(Error::Metadata(MetadataError::Artifacts));
        }
        let raw_url = url.to_str().ok_or(Error::Arguments)?;
        let url = download_url(raw_url).map_err(Error::Metadata)?;
        sources.push((target, raw_url, url, Path::new(path)));
    }

    let mut artifacts = Vec::new();
    for (target, raw_url, url, path) in sources {
        let (mut input, length) = open_saved_archive(path).map_err(archive_io)?;
        let (size, sha256) = measure_archive(&mut input, length, MAX_ARCHIVE_BYTES)?;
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
    output
        .write_all(&bytes)
        .and_then(|()| output.flush())
        .map_err(|_| Error::Output)
}

fn verify(args: &[OsString], now: &mut dyn FnMut() -> u64) -> Result<(), Error> {
    let [version, manifest, signature, public_key, archives @ ..] = args else {
        return Err(Error::Arguments);
    };
    let (archives, extra) = archives.as_chunks::<2>();
    if archives.is_empty() || archives.len() > 3 || !extra.is_empty() {
        return Err(Error::Arguments);
    }
    let expected =
        stable_version(version.to_str().ok_or(Error::Arguments)?).map_err(Error::Metadata)?;
    let trusted_key = digest(public_key.to_str().ok_or(Error::Arguments)?)
        .map_err(|_| Error::Metadata(MetadataError::Signature))?;
    let mut paths = HashMap::new();
    for [target, path] in archives {
        if paths
            .insert(parse_target(target)?, Path::new(path))
            .is_some()
        {
            return Err(Error::ReleaseSet);
        }
    }
    let bytes = read_signed_input(manifest, MAX_MANIFEST_BYTES, MetadataError::Size)?;
    let signature: [u8; 64] = read_signed_input(signature, 64, MetadataError::Signature)?
        .try_into()
        .map_err(|_| Error::Metadata(MetadataError::Signature))?;
    let (document, version) =
        authenticate(&bytes, &signature, &trusted_key, now()).map_err(Error::Metadata)?;
    let (published, expires) = (
        document.published_unix_seconds,
        document.expires_unix_seconds,
    );
    let releases = validate_artifacts(document, &version).map_err(Error::Metadata)?;
    if version != expected
        || releases.len() != paths.len()
        || releases
            .iter()
            .any(|release| !paths.contains_key(&release.target))
    {
        return Err(Error::ReleaseSet);
    }
    let cancelled = AtomicBool::new(false);
    for release in releases {
        let (mut input, _) = open_saved_archive(paths[&release.target]).map_err(archive_io)?;
        release
            .inspect_package(&mut input, now, &cancelled)
            .map_err(|error| match error {
                InspectionError::Artifact(ArtifactError::Freshness) => {
                    Error::Metadata(MetadataError::Freshness)
                }
                _ => Error::Archive,
            })?;
    }
    validate_validity(published, expires, now()).map_err(Error::Metadata)
}

fn read_signed_input(path: &OsStr, max: usize, too_large: MetadataError) -> Result<Vec<u8>, Error> {
    let (mut input, size) = open_saved_archive(Path::new(path)).map_err(|_| Error::SignedInput)?;
    read_signed_bytes(&mut input, size, max, too_large)
}

/// Read a signed input using both an observed length and an independent stream bound.
/// The largest accepted bound is the release manifest limit.
pub fn read_signed_bytes(
    input: &mut dyn Read,
    size: u64,
    max: usize,
    too_large: MetadataError,
) -> Result<Vec<u8>, Error> {
    let max = max.min(MAX_MANIFEST_BYTES);
    let mut bytes = Vec::new();
    if size <= max as u64 {
        input
            .take(max as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::SignedInput)?;
        if bytes.len() <= max {
            return Ok(bytes);
        }
    }
    Err(Error::Metadata(too_large))
}

fn parse_target(value: &OsStr) -> Result<Target, Error> {
    serde_json::from_value(value.to_str().ok_or(Error::Arguments)?.into())
        .map_err(|_| Error::Arguments)
}

fn timestamp(value: &OsStr) -> Result<u64, Error> {
    value
        .to_str()
        .and_then(|value| value.parse().ok())
        .ok_or(Error::Arguments)
}

fn archive_io(_: io::Error) -> Error {
    Error::Archive
}

/// Hash a seekable archive from its current start position and rewind it for inspection.
/// The length is the measured handle's size at open. The stream is still bounded independently.
pub fn measure_archive(
    input: &mut dyn PackageReader,
    length: u64,
    limit: u64,
) -> Result<(u64, [u8; 32]), Error> {
    let limit = limit.min(MAX_ARCHIVE_BYTES);
    if length > limit {
        return Err(Error::Archive);
    }
    let measured = measure(input, limit)?;
    input.rewind().map_err(archive_io)?;
    Ok(measured)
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
