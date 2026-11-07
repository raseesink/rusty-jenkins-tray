//! Development macOS bundling. Staging never replaces an existing destination.
use std::{ffi::OsString, fs, io, path::Path, process::Command};
pub const APP_ID: &str = "org.rustyjenkinstray.app";
pub const APP_EXECUTABLE: &str = "rusty-jenkins-tray";
const USAGE: &str = "Usage: bundle-app EXECUTABLE OUTPUT.app";
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BundleError {
    Arguments,
    Input,
    Destination,
    Exists,
    Storage,
    Metadata,
    Signing,
    Version,
}
impl std::fmt::Display for BundleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Arguments => USAGE,
            Self::Input => "Input is not a supported macOS executable.",
            Self::Destination => "Choose an output path ending in .app.",
            Self::Exists => "The output destination already exists.",
            Self::Storage => "Unable to stage or publish the app bundle.",
            Self::Metadata => "App bundle metadata validation failed.",
            Self::Signing => "macOS signing or signature verification failed or is unavailable.",
            Self::Version => "The package version has no supported numeric bundle version.",
        })
    }
}
impl std::error::Error for BundleError {}
pub trait BundleSigner {
    fn sign(&mut self, bundle: &Path) -> Result<(), BundleError>;
}
struct MacSigner;
impl BundleSigner for MacSigner {
    fn sign(&mut self, bundle: &Path) -> Result<(), BundleError> {
        seal(bundle, &mut run_tool)
    }
}
pub fn numeric_version(version: &str) -> Result<String, BundleError> {
    let core = version.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<_> = core.split('.').collect();
    if parts.len() != 3
        || parts.iter().any(|part| {
            part.is_empty()
                || (part.len() > 1 && part.starts_with('0'))
                || part.parse::<u32>().is_err()
        })
    {
        return Err(BundleError::Version);
    }
    Ok(core.into())
}
fn info_plist(version: &str) -> Result<String, BundleError> {
    let version = numeric_version(version)?;
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>{APP_ID}</string>
<key>CFBundleExecutable</key><string>{APP_EXECUTABLE}</string>
<key>CFBundleName</key><string>Rusty Jenkins Tray</string>
<key>CFBundleDisplayName</key><string>Rusty Jenkins Tray</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{version}</string>
<key>CFBundleVersion</key><string>{version}</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
"#
    ))
}
fn validate_input(path: &Path) -> Result<(), BundleError> {
    let metadata = fs::metadata(path).map_err(|_| BundleError::Input)?;
    if !metadata.is_file() {
        return Err(BundleError::Input);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(BundleError::Input);
        }
    }
    let bytes = fs::read(path).map_err(|_| BundleError::Input)?;
    if !executable(&bytes) {
        return Err(BundleError::Input);
    }
    Ok(())
}
fn executable(bytes: &[u8]) -> bool {
    use goblin::mach::{MultiArch, fat, peek};
    if matches!(peek(bytes, 0), Ok(fat::FAT_MAGIC)) {
        // Read container headers only: parsing full MachO symbols/VM entry
        // arithmetic is unnecessary and can panic for malformed input.
        MultiArch::new(bytes)
            .and_then(|fat| fat.arches())
            .is_ok_and(|arches| {
                !arches.is_empty()
                    && arches.iter().all(|arch| {
                        supported_executable(arch.slice(bytes), Some(arch.cputype)) == Some(true)
                    })
            })
    } else {
        supported_executable(bytes, None) == Some(true)
    }
}
pub(crate) fn executable_for(bytes: &[u8], cpu: u32) -> bool {
    use goblin::mach::{MultiArch, fat, header, parse_magic_and_ctx, peek};
    use scroll::Pread;
    if !executable(bytes) {
        return false;
    }
    if matches!(peek(bytes, 0), Ok(fat::FAT_MAGIC)) {
        MultiArch::new(bytes)
            .and_then(|fat| fat.arches())
            .is_ok_and(|arches| arches.iter().any(|arch| arch.cputype == cpu))
    } else {
        parse_magic_and_ctx(bytes, 0)
            .ok()
            .and_then(|(_, ctx)| ctx)
            .and_then(|ctx| bytes.pread_with::<header::Header>(0, ctx).ok())
            .is_some_and(|header| header.cputype == cpu)
    }
}
fn supported_executable(bytes: &[u8], expected_cpu: Option<u32>) -> Option<bool> {
    use goblin::mach::{
        cputype, header,
        load_command::{CommandVariant, LoadCommandHeader},
        parse_magic_and_ctx,
    };
    use scroll::Pread;
    let (_, context) = parse_magic_and_ctx(bytes, 0).ok()?;
    let context = context?;
    let header = bytes.pread_with::<header::Header>(0, context).ok()?;
    if !context.container.is_big()
        || header.filetype != header::MH_EXECUTE
        || expected_cpu.is_some_and(|cpu| cpu != header.cputype)
        || !matches!(
            header.cputype,
            cputype::CPU_TYPE_ARM64 | cputype::CPU_TYPE_X86_64
        )
    {
        return Some(false);
    }
    let commands = bytes.get(32..32 + header.sizeofcmds as usize)?;
    let mut offset = 0;
    let mut segments = Vec::new();
    let mut entry = None;
    for _ in 0..header.ncmds {
        let command = commands
            .pread_with::<LoadCommandHeader>(offset, context.le)
            .ok()?;
        if command.cmdsize < 8 || command.cmdsize % 8 != 0 {
            return Some(false);
        }
        let end = offset + command.cmdsize as usize;
        let command = commands
            .get(offset..end)?
            .pread_with::<CommandVariant>(0, context.le)
            .ok()?;
        match command {
            CommandVariant::Segment64(segment) => {
                if segment.fileoff.checked_add(segment.filesize)? > bytes.len() as u64
                    || segment.filesize > segment.vmsize
                    || segment.vmaddr.checked_add(segment.vmsize).is_none()
                {
                    return Some(false);
                }
                segments.push(segment);
            }
            CommandVariant::Main(command) => {
                entry.get_or_insert(command.entryoff);
            }
            _ => {}
        }
        offset = end;
    }
    let entry = entry?;
    Some(
        offset == commands.len()
            && segments.iter().any(|segment| {
                segment.initprot & 4 != 0
                    && entry >= segment.fileoff
                    && entry - segment.fileoff < segment.filesize
            }),
    )
}
fn absent(path: &Path) -> Result<(), BundleError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(BundleError::Exists),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(BundleError::Storage),
    }
}
pub fn package_with_signer(
    input: &Path,
    output: &Path,
    signer: &mut dyn BundleSigner,
) -> Result<(), BundleError> {
    if output.extension().and_then(|extension| extension.to_str()) != Some("app")
        || output.file_name().is_none()
    {
        return Err(BundleError::Destination);
    }
    validate_input(input)?;
    absent(output)?;
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    stage_and_publish(
        input,
        output,
        parent,
        env!("CARGO_PKG_VERSION"),
        signer,
        &mut NativeFiles,
    )
}
trait BundleFiles {
    fn parent(&mut self, path: &Path) -> io::Result<()>;
    fn staging(&mut self, parent: &Path) -> io::Result<tempfile::TempDir>;
    fn directory(&mut self, path: &Path, recursive: bool) -> io::Result<()>;
    fn copy(&mut self, source: &Path, destination: &Path) -> io::Result<u64>;
    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn publish(&mut self, source: &Path, destination: &Path) -> io::Result<()>;
}
struct NativeFiles;
impl BundleFiles for NativeFiles {
    fn parent(&mut self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path)
    }
    fn staging(&mut self, parent: &Path) -> io::Result<tempfile::TempDir> {
        tempfile::Builder::new()
            .prefix(".rusty-jenkins-tray-")
            .tempdir_in(parent)
    }
    fn directory(&mut self, path: &Path, recursive: bool) -> io::Result<()> {
        if recursive {
            fs::create_dir_all(path)
        } else {
            fs::create_dir(path)
        }
    }
    fn copy(&mut self, source: &Path, destination: &Path) -> io::Result<u64> {
        fs::copy(source, destination)
    }
    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        fs::write(path, bytes)
    }
    fn publish(&mut self, source: &Path, destination: &Path) -> io::Result<()> {
        publish(source, destination)
    }
}
fn stage_and_publish(
    input: &Path,
    output: &Path,
    parent: &Path,
    version: &str,
    signer: &mut dyn BundleSigner,
    files: &mut dyn BundleFiles,
) -> Result<(), BundleError> {
    files.parent(parent).map_err(|_| BundleError::Storage)?;
    let staging = files.staging(parent).map_err(|_| BundleError::Storage)?;
    let app = staging.path().join("Rusty Jenkins Tray.app");
    let contents = app.join("Contents");
    files
        .directory(&contents.join("MacOS"), true)
        .map_err(|_| BundleError::Storage)?;
    files
        .directory(&contents.join("Resources"), false)
        .map_err(|_| BundleError::Storage)?;
    files
        .copy(input, &contents.join("MacOS").join(APP_EXECUTABLE))
        .map_err(|_| BundleError::Storage)?;
    files
        .write(
            &contents.join("Info.plist"),
            info_plist(version)?.as_bytes(),
        )
        .map_err(|_| BundleError::Storage)?;
    signer.sign(&app)?;
    files.publish(&app, output).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            BundleError::Exists
        } else {
            BundleError::Storage
        }
    })
}

fn publish(source: &Path, destination: &Path) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        rustix::fs::renameat_with(
            rustix::fs::CWD,
            source,
            rustix::fs::CWD,
            destination,
            rustix::fs::RenameFlags::NOREPLACE,
        )
        .map_err(io::Error::from)
    }
    #[cfg(not(target_os = "macos"))]
    {
        fs::rename(source, destination)
    }
}
pub fn package(input: &Path, output: &Path) -> Result<(), BundleError> {
    package_with_signer(input, output, &mut MacSigner)
}
pub fn cli(arguments: Vec<OsString>) -> Result<String, BundleError> {
    command(arguments, &mut MacSigner)
}
pub fn command(
    arguments: Vec<OsString>,
    signer: &mut dyn BundleSigner,
) -> Result<String, BundleError> {
    if arguments == [OsString::from("--help")] {
        return Ok(USAGE.into());
    }
    if arguments.len() != 2 {
        return Err(BundleError::Arguments);
    }
    let input = Path::new(&arguments[0]);
    let output = Path::new(&arguments[1]);
    package_with_signer(input, output, signer)?;
    Ok(format!("Created {}", output.display()))
}
fn run_tool(command: &mut Command, error: BundleError) -> Result<(), BundleError> {
    let output = command.output().map_err(|_| error)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(error)
    }
}
fn seal(
    bundle: &Path,
    runner: &mut dyn FnMut(&mut Command, BundleError) -> Result<(), BundleError>,
) -> Result<(), BundleError> {
    runner(
        Command::new("/usr/bin/plutil")
            .arg("-lint")
            .arg(bundle.join("Contents/Info.plist")),
        BundleError::Metadata,
    )?;
    runner(
        Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-", "--identifier", APP_ID])
            .arg(bundle),
        BundleError::Signing,
    )?;
    runner(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(bundle),
        BundleError::Signing,
    )
}
#[cfg(test)]
#[path = "../tests/support/bundle.rs"]
mod tests;

pub fn application_identifier() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        objc2_foundation::NSBundle::mainBundle()
            .bundleIdentifier()
            .map(|identifier| identifier.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}
