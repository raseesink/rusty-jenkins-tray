//! Windows development ZIPs; structural validation is not Windows runtime proof.
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs,
    io::{self, Seek, Write},
    path::Path,
};
use tempfile::NamedTempFile;
use zip::{ZipWriter, write::SimpleFileOptions};

const USAGE: &str = "Usage: package-windows EXECUTABLE OUTPUT.zip";
pub const ROOT: &str = "RustyJenkinsTray/";
pub const EXECUTABLE: &str = "rusty-jenkins-tray.exe";
const INSTRUCTIONS: &str = concat!(
    "Rusty Jenkins Tray - unsigned Windows x64 development package\r\n\r\n",
    "Extract this entire ZIP to a folder, then run rusty-jenkins-tray.exe.\r\n",
    "Requires Windows 10 or later and a graphics adapter supported by Wgpu.\r\n",
    "Local release builds use a static C runtime.\r\n",
    "Settings use the standard per-user RustyJenkinsTray/settings.json location.\r\n",
    "Credentials remain in Windows Credential Manager.\r\n",
    "Closing the window hides it to the tray. Use the tray menu to reopen or quit.\r\n",
    "Delete this folder to remove the executable. Settings and credentials remain.\r\n",
    "The manifest records the executable's SHA-256 for an integrity check.\r\n",
);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageError {
    Arguments,
    Input,
    Destination,
    Exists,
    Storage,
}
impl std::fmt::Display for PackageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Arguments => USAGE,
            Self::Input => "Input is not a supported Windows x64 executable.",
            Self::Destination => "Choose an output path ending in .zip.",
            Self::Exists => "The output destination already exists.",
            Self::Storage => "Unable to stage or publish the Windows package.",
        })
    }
}
impl std::error::Error for PackageError {}
impl From<io::Error> for PackageError {
    fn from(_: io::Error) -> Self {
        Self::Storage
    }
}
impl From<zip::result::ZipError> for PackageError {
    fn from(_: zip::result::ZipError) -> Self {
        Self::Storage
    }
}

pub(crate) fn executable(bytes: &[u8]) -> Option<()> {
    use goblin::pe::{header::Header, section_table::IMAGE_SCN_MEM_EXECUTE};
    let h = Header::parse(bytes).ok()?;
    let c = &h.coff_header;
    let o = h.optional_header?;
    let entry = u64::from(o.standard_fields.address_of_entry_point);
    if h.signature != 0x4550
        || c.machine != 0x8664
        || c.characteristics & 0x2002 != 2
        || o.standard_fields.magic != 0x20b
        || !matches!(o.windows_fields.subsystem, 2 | 3)
        || !(1..=96).contains(&c.number_of_sections)
        || c.size_of_optional_header < 240
        || entry == 0
        || entry >= o.windows_fields.size_of_image as u64
    {
        return None;
    }
    let mut offset =
        (h.dos_header.pe_pointer as usize).saturating_add(24 + c.size_of_optional_header as usize);
    let end = offset.saturating_add(c.number_of_sections as usize * 40);
    if end > bytes.len()
        || end > o.windows_fields.size_of_headers as usize
        || o.windows_fields.size_of_headers as usize > bytes.len()
    {
        return None;
    }
    let sections = c.sections(bytes, &mut offset).ok()?;
    let mut backed_entry = false;
    for s in sections {
        let raw_start = s.pointer_to_raw_data as u64;
        let raw_end = raw_start + s.size_of_raw_data as u64;
        let virtual_end = s.virtual_address as u64 + s.virtual_size.max(s.size_of_raw_data) as u64;
        if raw_end > bytes.len() as u64
            || virtual_end > o.windows_fields.size_of_image as u64
            || (s.size_of_raw_data != 0 && raw_start < o.windows_fields.size_of_headers as u64)
        {
            return None;
        }
        if s.characteristics & IMAGE_SCN_MEM_EXECUTE != 0
            && entry >= s.virtual_address as u64
            && entry - (s.virtual_address as u64) < s.size_of_raw_data.min(s.virtual_size) as u64
        {
            backed_entry = true;
        }
    }
    backed_entry.then_some(())
}

// ZIP finalization may report a failed writer on Drop; strip OS payloads before
// passing errors to the library, as well as redacting our returned error.
struct RedactedWriter<W>(W);
impl<W: Write> Write for RedactedWriter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes).map_err(|error| error.kind().into())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush().map_err(|error| error.kind().into())
    }
}
impl<W: Seek> Seek for RedactedWriter<W> {
    fn seek(&mut self, position: io::SeekFrom) -> io::Result<u64> {
        self.0.seek(position).map_err(|error| error.kind().into())
    }
}

fn archive<W: Write + Seek>(writer: W, bytes: &[u8]) -> Result<(), PackageError> {
    let digest: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let manifest = serde_json::json!({"application_id": crate::bundle::APP_ID, "product": "Rusty Jenkins Tray", "version": env!("CARGO_PKG_VERSION"), "architecture": "x86_64", "executable": EXECUTABLE, "sha256": digest}).to_string();
    let mut zip = ZipWriter::new(RedactedWriter(writer));
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default())
        .unix_permissions(0o644);
    for (name, data) in [
        (EXECUTABLE, bytes),
        ("manifest.json", manifest.as_bytes()),
        ("README.txt", INSTRUCTIONS.as_bytes()),
    ] {
        zip.start_file(format!("{ROOT}{name}"), options)?;
        zip.write_all(data)?;
    }
    zip.finish()?;
    Ok(())
}

trait Files {
    fn stage(&mut self, parent: &Path) -> io::Result<NamedTempFile>;
    fn write(&mut self, file: &mut NamedTempFile, bytes: &[u8]) -> Result<(), PackageError>;
    fn sync(&mut self, file: &NamedTempFile) -> io::Result<()>;
    fn publish(&mut self, file: NamedTempFile, output: &Path) -> Result<(), PackageError>;
}
struct NativeFiles;
impl Files for NativeFiles {
    fn stage(&mut self, parent: &Path) -> io::Result<NamedTempFile> {
        fs::create_dir_all(parent)?;
        tempfile::Builder::new()
            .prefix(".rusty-windows-")
            .tempfile_in(parent)
    }
    fn write(&mut self, file: &mut NamedTempFile, bytes: &[u8]) -> Result<(), PackageError> {
        archive(file, bytes)
    }
    fn sync(&mut self, file: &NamedTempFile) -> io::Result<()> {
        file.as_file().sync_all()
    }
    fn publish(&mut self, file: NamedTempFile, output: &Path) -> Result<(), PackageError> {
        file.persist_noclobber(output).map(|_| ()).map_err(|error| {
            if error.error.kind() == io::ErrorKind::AlreadyExists {
                PackageError::Exists
            } else {
                PackageError::Storage
            }
        })
    }
}
fn package_with(input: &Path, output: &Path, files: &mut dyn Files) -> Result<(), PackageError> {
    if output.extension().and_then(|x| x.to_str()) != Some("zip") || output.file_name().is_none() {
        return Err(PackageError::Destination);
    }
    match fs::symlink_metadata(output) {
        Ok(_) => return Err(PackageError::Exists),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err(PackageError::Storage),
    }
    if !fs::metadata(input).is_ok_and(|m| m.is_file()) {
        return Err(PackageError::Input);
    }
    let bytes = fs::read(input).map_err(|_| PackageError::Input)?;
    executable(&bytes).ok_or(PackageError::Input)?;
    let parent = output
        .parent()
        .filter(|x| !x.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = files.stage(parent)?;
    files.write(&mut file, &bytes)?;
    files.sync(&file)?;
    files.publish(file, output)
}
pub fn package(input: &Path, output: &Path) -> Result<(), PackageError> {
    package_with(input, output, &mut NativeFiles)
}
pub fn cli(args: Vec<OsString>) -> Result<String, PackageError> {
    if args.len() == 1 && args[0] == "--help" {
        return Ok(USAGE.into());
    }
    if args.len() != 2 {
        return Err(PackageError::Arguments);
    }
    package(Path::new(&args[0]), Path::new(&args[1]))?;
    Ok("Created Windows development package.".into())
}

#[cfg(test)]
#[path = "../tests/support/windows_package.rs"]
mod tests;
