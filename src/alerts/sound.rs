//! Explicit, bounded playback of a local WAV on the alert worker.
use std::{fmt, io, path::Path, time::Duration};
use subprocess::{Exec, ExitStatus, Job, Redirection};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SoundError {
    Path,
    Playback,
    Timeout,
}

impl fmt::Display for SoundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Path => "Choose an absolute path to a WAV file.",
            Self::Playback => "Unable to play the WAV file. Check the file and try again.",
            Self::Timeout => "WAV preview timed out. Try a shorter sound.",
        })
    }
}

pub(super) fn preview(path: &Path) -> Result<(), SoundError> {
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("wav"))
    {
        return Err(SoundError::Path);
    }
    run(player(path)?, Duration::from_secs(5))
}

#[cfg(target_os = "macos")]
fn player(path: &Path) -> Result<Exec, SoundError> {
    Ok(Exec::cmd("/usr/bin/afplay").arg(path))
}

#[cfg(target_os = "windows")]
fn player(path: &Path) -> Result<Exec, SoundError> {
    use base64::Engine;
    use std::path::{Component, PathBuf, Prefix};
    use subprocess::windows::{CREATE_NO_WINDOW, ExecExt};

    if !matches!(path.components().next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_)))
    {
        return Err(SoundError::Path);
    }
    let root = PathBuf::from(std::env::var_os("SystemRoot").ok_or(SoundError::Playback)?);
    if !root.is_absolute() {
        return Err(SoundError::Playback);
    }
    let script = r#"
$ErrorActionPreference = 'Stop'
$stream = [IO.File]::OpenRead($env:RJT_PREVIEW_WAV)
try {
    $player = New-Object System.Media.SoundPlayer
    try {
        $player.Stream = $stream
        $player.PlaySync()
    } finally { $player.Dispose() }
} finally { $stream.Dispose() }
"#;
    let encoded = base64::engine::general_purpose::STANDARD.encode(
        script
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    Ok(
        Exec::cmd(root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
            ])
            .arg(encoded)
            .env("RJT_PREVIEW_WAV", path)
            .creation_flags(CREATE_NO_WINDOW),
    )
}

struct OwnedPlayer(Job);
impl Drop for OwnedPlayer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn run(command: Exec, timeout: Duration) -> Result<(), SoundError> {
    let child = OwnedPlayer(
        command
            .stdin(Redirection::Null)
            .stdout(Redirection::Null)
            .stderr(Redirection::Null)
            .start()
            .map_err(|_| SoundError::Playback)?,
    );
    playback_result(child.0.wait_timeout(timeout))
}

fn playback_result(status: io::Result<Option<ExitStatus>>) -> Result<(), SoundError> {
    match status {
        Ok(Some(status)) if status.success() => Ok(()),
        Ok(None) => Err(SoundError::Timeout),
        _ => Err(SoundError::Playback),
    }
}

#[cfg(test)]
#[path = "../../tests/support/sound_preview.rs"]
mod tests;
