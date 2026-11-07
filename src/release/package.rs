//! Offline product ZIP inspection, without extraction, installation or OS publisher approval.
use super::{
    Target, VerifiedRelease,
    artifact::{ArtifactError, control},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    sync::atomic::AtomicBool,
};
use zip::{
    CompressionMethod, ZipArchive,
    read::{ArchiveOffset, Config},
};

const MAX_ENTRIES: usize = 4096;
const MAX_EXPANDED: u64 = 1024 * 1024 * 1024;
const MAX_EXECUTABLE: u64 = 256 * 1024 * 1024;
const MAX_IDENTITY: u64 = 65536;
const MAC_ROOT: &str = "Rusty Jenkins Tray.app";
const MAC_EXE: &str = "Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray";
const MAC_INFO: &str = "Rusty Jenkins Tray.app/Contents/Info.plist";
const WINDOWS_EXE: &str = "RustyJenkinsTray/rusty-jenkins-tray.exe";
const WINDOWS_INFO: &str = "RustyJenkinsTray/manifest.json";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectionError {
    Artifact(ArtifactError),
    Io,
    Archive,
    Limit,
    Layout,
    Identity,
    Executable,
}
impl std::fmt::Display for InspectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Artifact(error) => write!(f, "Package bytes: {error}"),
            Self::Io => {
                f.write_str("Unable to read package data or use private inspection storage.")
            }
            Self::Archive => {
                f.write_str("Package ZIP structure or contents are invalid or unsupported.")
            }
            Self::Limit => f.write_str("Package inspection resource limit exceeded."),
            Self::Layout => {
                f.write_str("Package paths, entry types or layout are unsafe or unsupported.")
            }
            Self::Identity => {
                f.write_str("Package identity or version does not match the authenticated release.")
            }
            Self::Executable => {
                f.write_str("Package executable does not match the required platform architecture.")
            }
        }
    }
}
impl std::error::Error for InspectionError {}
impl From<io::Error> for InspectionError {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}
impl From<zip::result::ZipError> for InspectionError {
    fn from(_: zip::result::ZipError) -> Self {
        Self::Archive
    }
}
impl From<ArtifactError> for InspectionError {
    fn from(error: ArtifactError) -> Self {
        Self::Artifact(error)
    }
}

/// Point-in-time structural evidence only. Reinspect private input before later preparation.
#[derive(Debug, Eq, PartialEq)]
pub struct PackageSummary {
    pub version: semver::Version,
    pub target: Target,
    pub entries: usize,
    pub expanded_bytes: u64,
}
impl VerifiedRelease {
    /// Blocking offline operation; call on an owned worker. Never reopens the caller's source.
    pub fn inspect_package(
        &self,
        input: &mut dyn Read,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
    ) -> Result<PackageSummary, InspectionError> {
        self.inspect_package_with_storage(input, now, cancelled, &mut NativeInspectionStorage)
    }
    /// Trusted host storage only. Metadata must never choose this adapter.
    pub fn inspect_package_with_storage(
        &self,
        input: &mut dyn Read,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
        storage: &mut dyn InspectionStorage,
    ) -> Result<PackageSummary, InspectionError> {
        let mut snapshot = private_snapshot(self, input, now, cancelled, storage)?;
        inspect_archive(
            self,
            snapshot.reader.as_mut(),
            now,
            cancelled,
            &mut InspectionOnly,
        )
    }
}

pub(super) struct Snapshot {
    pub(super) reader: Box<dyn PackageReader>,
    pub(super) private: tempfile::TempDir,
}
pub(super) fn private_snapshot(
    release: &VerifiedRelease,
    input: &mut dyn Read,
    now: &mut dyn FnMut() -> u64,
    cancelled: &AtomicBool,
    storage: &mut dyn InspectionStorage,
) -> Result<Snapshot, InspectionError> {
    control(release, now, cancelled)?;
    let private = storage.directory()?;
    let path = private.path().join("archive.zip");
    release.publish_artifact(input, &path, now, cancelled)?;
    let reader = storage.open(&path)?;
    Ok(Snapshot { reader, private })
}

pub(super) trait EntrySink {
    fn start(&mut self, name: &str, directory: bool, mode: u32) -> Result<(), InspectionError>;
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), InspectionError>;
    fn finish(&mut self) -> Result<(), InspectionError>;
}
struct InspectionOnly;
impl EntrySink for InspectionOnly {
    fn start(&mut self, _: &str, _: bool, _: u32) -> Result<(), InspectionError> {
        Ok(())
    }
    fn bytes(&mut self, _: &[u8]) -> Result<(), InspectionError> {
        Ok(())
    }
    fn finish(&mut self) -> Result<(), InspectionError> {
        Ok(())
    }
}

pub trait PackageReader: Read + Seek {}
impl<T: Read + Seek> PackageReader for T {}

/// Must create private owned storage and read only the exact published snapshot path.
/// Implementations are trusted application code, like ArtifactStorage, never package input.
pub trait InspectionStorage {
    fn directory(&mut self) -> io::Result<tempfile::TempDir>;
    fn open(&mut self, path: &std::path::Path) -> io::Result<Box<dyn PackageReader>>;
}
pub struct NativeInspectionStorage;
impl InspectionStorage for NativeInspectionStorage {
    fn directory(&mut self) -> io::Result<tempfile::TempDir> {
        tempfile::tempdir()
    }
    fn open(&mut self, path: &std::path::Path) -> io::Result<Box<dyn PackageReader>> {
        File::open(path).map(|file| Box::new(file) as Box<dyn PackageReader>)
    }
}

fn preflight(reader: &mut dyn PackageReader) -> Result<(), InspectionError> {
    let length = reader.seek(SeekFrom::End(0))?;
    let tail_len = length.min(65557) as usize;
    reader.seek(SeekFrom::End(-(tail_len as i64)))?;
    let mut tail = vec![0; tail_len];
    reader.read_exact(&mut tail)?;
    let position = (0..tail_len.saturating_sub(21))
        .rev()
        .find(|&p| {
            tail[p..p + 4] == *b"PK\x05\x06"
                && p + 22 + u16::from_le_bytes([tail[p + 20], tail[p + 21]]) as usize == tail_len
        })
        .ok_or(InspectionError::Archive)?;
    let end = &tail[position..];
    let word = |offset| u16::from_le_bytes([end[offset], end[offset + 1]]);
    let dword = |offset| {
        u32::from_le_bytes(
            end[offset..offset + 4]
                .try_into()
                .expect("complete end record"),
        )
    };
    if word(4) != 0
        || word(6) != 0
        || word(8) != word(10)
        || word(10) == u16::MAX
        || u64::from(dword(16)) + u64::from(dword(12)) != length - tail_len as u64 + position as u64
    {
        return Err(InspectionError::Archive);
    }
    if word(10) as usize > MAX_ENTRIES || dword(12) > 4 * 1024 * 1024 {
        return Err(InspectionError::Limit);
    }
    Ok(())
}

fn path_name(raw: &[u8], directory: bool) -> Result<String, InspectionError> {
    let text = std::str::from_utf8(raw).map_err(|_| InspectionError::Layout)?;
    let text = if directory {
        text.strip_suffix('/').ok_or(InspectionError::Layout)?
    } else {
        text
    };
    if text.is_empty() || text.len() > 1024 || !text.is_ascii() {
        return Err(InspectionError::Layout);
    }
    for part in text.split('/') {
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && matches!(stem.as_bytes()[3], b'1'..=b'9'));
        if part.is_empty()
            || matches!(part, "." | "..")
            || part.ends_with([' ', '.'])
            || device
            || part
                .bytes()
                .any(|b| b.is_ascii_control() || matches!(b, b'\\' | b':'))
        {
            return Err(InspectionError::Layout);
        }
    }
    Ok(text.into())
}

pub(super) fn inspect_archive(
    release: &VerifiedRelease,
    reader: &mut dyn PackageReader,
    now: &mut dyn FnMut() -> u64,
    cancelled: &AtomicBool,
    sink: &mut dyn EntrySink,
) -> Result<PackageSummary, InspectionError> {
    preflight(reader)?;
    let mut zip = ZipArchive::with_config(
        Config {
            archive_offset: ArchiveOffset::Known(0),
        },
        reader,
    )?;
    zip.validate_header_consistency()?;
    let mut paths = BTreeMap::new();
    let mut expanded = 0u64;
    let mut executable = None;
    let mut identity = None;
    let mut readme = false;
    let mut first_header = u64::MAX;
    for index in 0..zip.len() {
        control(release, now, cancelled)?;
        let entry = zip.by_index_raw(index)?;
        first_header = first_header.min(entry.header_start());
        let directory = entry.is_dir();
        let name = path_name(entry.name_raw(), directory)?;
        let mode = entry.unix_mode().unwrap_or(0);
        let kind = mode & 0o170000;
        if entry.encrypted()
            || !matches!(
                entry.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            )
            || !matches!(kind, 0 | 0o100000 | 0o040000)
            || (kind == 0o040000) != directory && kind != 0
            || directory && entry.size() != 0
        {
            return Err(InspectionError::Layout);
        }
        if paths.insert(name.to_ascii_lowercase(), directory).is_some() {
            return Err(InspectionError::Layout);
        }
        let (exe, info) = match release.target {
            Target::WindowsX64 => (WINDOWS_EXE, WINDOWS_INFO),
            _ => (MAC_EXE, MAC_INFO),
        };
        let is_exe = name == exe;
        let is_info = name == info;
        match release.target {
            Target::WindowsX64 => {
                if directory {
                    if name != "RustyJenkinsTray" {
                        return Err(InspectionError::Layout);
                    }
                } else if name == "RustyJenkinsTray/README.txt" {
                    readme = true;
                } else if !is_exe && !is_info {
                    return Err(InspectionError::Layout);
                }
            }
            _ => {
                let app = name == MAC_ROOT
                    || name.starts_with(&format!("{MAC_ROOT}/Contents/"))
                    || name == format!("{MAC_ROOT}/Contents");
                let apple_root = format!("__MACOSX/{MAC_ROOT}");
                let apple = name == "__MACOSX"
                    || name == apple_root
                    || name == format!("__MACOSX/._{MAC_ROOT}")
                    || name.starts_with(&format!("{apple_root}/"));
                if !app && !apple {
                    return Err(InspectionError::Layout);
                }
                if !directory && apple && !name.rsplit('/').next().unwrap_or("").starts_with("._") {
                    return Err(InspectionError::Layout);
                }
                if is_exe && mode & 0o111 == 0 {
                    return Err(InspectionError::Executable);
                }
            }
        }
        let declared = entry.size();
        let maximum = if is_exe {
            MAX_EXECUTABLE
        } else if is_info {
            MAX_IDENTITY
        } else {
            MAX_EXPANDED
        };
        if declared > maximum {
            return Err(InspectionError::Limit);
        }
        // Each admitted size and the preceding total are at most 1 GiB.
        expanded += declared;
        if expanded > MAX_EXPANDED {
            return Err(InspectionError::Limit);
        }
        drop(entry);
        sink.start(&name, directory, mode)?;
        let bytes = consume(
            &mut zip.by_index(index)?,
            declared,
            is_exe || is_info,
            release,
            now,
            cancelled,
            sink,
        )?;
        sink.finish()?;
        if is_exe {
            if directory {
                return Err(InspectionError::Layout);
            }
            executable = Some(bytes);
        } else if is_info {
            if directory {
                return Err(InspectionError::Layout);
            }
            identity = Some(bytes);
        }
    }
    if first_header != 0 {
        return Err(InspectionError::Archive);
    }
    for name in paths.keys() {
        for (offset, _) in name.match_indices('/') {
            if paths.get(&name[..offset]) == Some(&false) {
                return Err(InspectionError::Layout);
            }
        }
    }
    let executable = executable.ok_or(InspectionError::Layout)?;
    let identity = identity.ok_or(InspectionError::Layout)?;
    match release.target {
        Target::WindowsX64 => {
            if !readme {
                return Err(InspectionError::Layout);
            }
            windows_identity(release, &identity, &executable)?;
        }
        _ => mac_identity(release, &identity, &executable)?,
    }
    control(release, now, cancelled)?;
    Ok(PackageSummary {
        version: release.version.clone(),
        target: release.target,
        entries: zip.len(),
        expanded_bytes: expanded,
    })
}
fn consume(
    input: &mut zip::read::ZipFile<'_, &mut dyn PackageReader>,
    size: u64,
    retain: bool,
    release: &VerifiedRelease,
    now: &mut dyn FnMut() -> u64,
    cancelled: &AtomicBool,
    sink: &mut dyn EntrySink,
) -> Result<Vec<u8>, InspectionError> {
    let mut bytes = Vec::new();
    let mut count = 0u64;
    let mut scratch = [0; 65536];
    loop {
        control(release, now, cancelled)?;
        let capacity = (size - count + 1).min(scratch.len() as u64) as usize;
        let read = match input.read(&mut scratch[..capacity]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        count += read as u64;
        // ZipFile's CRC reader rejects output beyond its declared uncompressed size.
        sink.bytes(&scratch[..read])?;
        if retain {
            bytes.extend_from_slice(&scratch[..read]);
        }
    }
    if count != size {
        return Err(InspectionError::Archive);
    }
    Ok(bytes)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    application_id: String,
    product: String,
    version: String,
    architecture: String,
    executable: String,
    sha256: String,
}
fn windows_identity(
    release: &VerifiedRelease,
    identity: &[u8],
    executable: &[u8],
) -> Result<(), InspectionError> {
    let m: Manifest = serde_json::from_slice(identity).map_err(|_| InspectionError::Identity)?;
    let hash: String = Sha256::digest(executable)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if m.application_id != crate::bundle::APP_ID
        || m.product != "Rusty Jenkins Tray"
        || m.version != release.version.to_string()
        || m.architecture != "x86_64"
        || m.executable != crate::windows_package::EXECUTABLE
        || m.sha256 != hash
    {
        return Err(InspectionError::Identity);
    }
    crate::windows_package::executable(executable).ok_or(InspectionError::Executable)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plist {
    #[serde(rename = "@version")]
    version: String,
    dict: Dictionary,
}
#[derive(Deserialize)]
struct Dictionary {
    #[serde(rename = "$value")]
    items: Vec<Scalar>,
}
#[derive(Deserialize)]
enum Scalar {
    #[serde(rename = "key")]
    Key(String),
    #[serde(rename = "string")]
    Text(String),
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}
fn validate_plist_document(identity: &[u8]) -> Result<(), InspectionError> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_reader(identity);
    let mut depth = 0usize;
    let mut started = false;
    loop {
        match reader.read_event().map_err(|_| InspectionError::Identity)? {
            Event::Start(tag) => {
                if depth == 0 {
                    if started || tag.name().as_ref() != b"plist" {
                        return Err(InspectionError::Identity);
                    }
                    started = true;
                }
                depth += 1;
                if depth > 3 {
                    return Err(InspectionError::Identity);
                }
            }
            Event::End(_) => {
                // Reader rejects unmatched/mismatched ends before yielding an End event.
                depth -= 1;
            }
            Event::Empty(_) | Event::CData(_) | Event::GeneralRef(_) if depth == 0 => {
                return Err(InspectionError::Identity);
            }
            Event::Text(text) if depth == 0 && !text.iter().all(u8::is_ascii_whitespace) => {
                return Err(InspectionError::Identity);
            }
            Event::Decl(_) | Event::DocType(_) if started => {
                return Err(InspectionError::Identity);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !started || depth != 0 {
        return Err(InspectionError::Identity);
    }
    Ok(())
}
fn mac_identity(
    release: &VerifiedRelease,
    identity: &[u8],
    executable: &[u8],
) -> Result<(), InspectionError> {
    validate_plist_document(identity)?;
    let plist: Plist =
        quick_xml::de::from_reader(identity).map_err(|_| InspectionError::Identity)?;
    if plist.version != "1.0" {
        return Err(InspectionError::Identity);
    }
    let mut values = BTreeMap::new();
    let mut pending = None;
    for item in plist.dict.items {
        match item {
            Scalar::Key(key) => {
                if pending.replace(key).is_some() {
                    return Err(InspectionError::Identity);
                }
            }
            value => {
                let key = pending.take().ok_or(InspectionError::Identity)?;
                let value = match value {
                    Scalar::Text(value) => Some(value),
                    _ => None,
                };
                if values.insert(key, value).is_some() {
                    return Err(InspectionError::Identity);
                }
            }
        }
    }
    if pending.is_some() {
        return Err(InspectionError::Identity);
    }
    for (key, expected) in [
        ("CFBundleIdentifier", crate::bundle::APP_ID),
        ("CFBundleExecutable", crate::bundle::APP_EXECUTABLE),
        ("CFBundlePackageType", "APPL"),
        (
            "CFBundleShortVersionString",
            release.version.to_string().as_str(),
        ),
        ("CFBundleVersion", release.version.to_string().as_str()),
    ] {
        if values.get(key).and_then(|v| v.as_deref()) != Some(expected) {
            return Err(InspectionError::Identity);
        }
    }
    let cpu = match release.target {
        Target::MacArm64 => goblin::mach::cputype::CPU_TYPE_ARM64,
        _ => goblin::mach::cputype::CPU_TYPE_X86_64,
    };
    if !crate::bundle::executable_for(executable, cpu) {
        return Err(InspectionError::Executable);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/support/package_inspector.rs"]
mod tests;
