//! Native publisher approval of an owned prepared package. No installation or launch.
use super::{Target, package::PackageSummary, prepare::PreparedPackage};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

mod child;
use child::{CommandSpec, run_command};

#[derive(Clone, Debug)]
pub struct PublisherPolicy(Identity);
#[derive(Clone, Debug)]
enum Identity {
    Mac(String),
    Windows([u8; 32]),
}
impl PublisherPolicy {
    /// Resolve only the current operating system's independent build-time publisher pin.
    pub fn from_build_inputs(os: &str, apple: Option<&str>, windows: Option<&str>) -> Option<Self> {
        match os {
            "macos" => Self::macos(apple?).ok(),
            "windows" => Self::windows(windows?).ok(),
            _ => None,
        }
    }

    pub fn macos(team: &str) -> Result<Self, PublisherError> {
        if team.len() != 10
            || !team
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err(PublisherError::Policy);
        }
        Ok(Self(Identity::Mac(team.into())))
    }
    pub fn windows(certificate_sha256: &str) -> Result<Self, PublisherError> {
        Ok(Self(Identity::Windows(digest(certificate_sha256)?)))
    }
}
fn digest(text: &str) -> Result<[u8; 32], PublisherError> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(PublisherError::Policy);
    }
    let mut result = [0; 32];
    for (out, pair) in result.iter_mut().zip(text.as_bytes().as_chunks::<2>().0) {
        let digit = |b: u8| {
            if b.is_ascii_digit() {
                b - b'0'
            } else {
                b.to_ascii_lowercase() - b'a' + 10
            }
        };
        *out = digit(pair[0]) * 16 + digit(pair[1]);
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublisherError {
    Policy,
    Platform,
    Cancelled,
    Freshness,
    Timeout,
    Output,
    Unavailable,
    Untrusted,
    Io,
}
impl std::fmt::Display for PublisherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Policy => "Native publisher trust is not configured correctly.",
            Self::Platform => "Publisher policy or package does not match this platform.",
            Self::Cancelled => "Publisher verification was cancelled.",
            Self::Freshness => "Release metadata is no longer valid for publisher verification.",
            Self::Timeout => "Native publisher verification exceeded its time limit.",
            Self::Output => "Native publisher verification returned excessive or invalid output.",
            Self::Unavailable => "Native publisher verification is unavailable.",
            Self::Untrusted => "The package does not satisfy native publisher trust.",
            Self::Io => "Native publisher verification could not complete.",
        })
    }
}
impl std::error::Error for PublisherError {}

/// Point-in-time native approval only. Later installation must preserve/recheck its source.
pub struct PublisherVerifiedPackage {
    prepared: PreparedPackage,
}
impl PublisherVerifiedPackage {
    pub fn path(&self) -> &Path {
        self.prepared.path()
    }
    pub fn summary(&self) -> &PackageSummary {
        self.prepared.summary()
    }
    /// Return the inspection summary and dispose of the private package tree.
    pub(super) fn into_summary(self) -> PackageSummary {
        self.prepared.into_summary()
    }
}
impl std::fmt::Debug for PublisherVerifiedPackage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PublisherVerifiedPackage")
            .field("summary", self.summary())
            .finish_non_exhaustive()
    }
}

impl PreparedPackage {
    /// Blocking native checks; run on an owned worker. OS trust checks may use networking.
    /// Consumes and cleans this package on failure, including absent policy.
    pub fn verify_publisher(
        self,
        policy: Option<&PublisherPolicy>,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
    ) -> Result<PublisherVerifiedPackage, PublisherError> {
        let host = Host {
            windows: cfg!(target_os = "windows"),
            supported: cfg!(any(target_os = "macos", target_os = "windows")),
        };
        verify_with(
            self,
            policy,
            now,
            cancelled,
            host,
            &mut |policy, path, gate| {
                verify_native(
                    policy,
                    path,
                    gate,
                    std::env::var_os("SystemRoot"),
                    &mut run_command,
                )
            },
        )
    }
}
#[derive(Clone, Copy)]
struct Host {
    windows: bool,
    supported: bool,
}
struct Gate<'a> {
    published: u64,
    expires: u64,
    deadline: Instant,
    now: &'a mut dyn FnMut() -> u64,
    cancelled: &'a AtomicBool,
}
impl Gate<'_> {
    fn check(&mut self) -> Result<(), PublisherError> {
        if self.cancelled.load(Ordering::Acquire) {
            return Err(PublisherError::Cancelled);
        }
        let now = (self.now)();
        if now < self.published || now >= self.expires {
            return Err(PublisherError::Freshness);
        }
        if Instant::now() >= self.deadline {
            return Err(PublisherError::Timeout);
        }
        Ok(())
    }
}
type Verify<'a> =
    dyn FnMut(&PublisherPolicy, &Path, &mut Gate<'_>) -> Result<(), PublisherError> + 'a;
fn verify_with(
    prepared: PreparedPackage,
    policy: Option<&PublisherPolicy>,
    now: &mut dyn FnMut() -> u64,
    cancelled: &AtomicBool,
    host: Host,
    verify: &mut Verify<'_>,
) -> Result<PublisherVerifiedPackage, PublisherError> {
    let policy = policy.ok_or(PublisherError::Policy)?;
    let mut gate = Gate {
        published: prepared.published_at,
        expires: prepared.expires_at,
        deadline: Instant::now() + Duration::from_secs(30),
        now,
        cancelled,
    };
    gate.check()?;
    let compatible = match (&policy.0, prepared.summary().target) {
        (Identity::Mac(_), Target::MacArm64 | Target::MacX64) => !host.windows,
        (Identity::Windows(_), Target::WindowsX64) => host.windows,
        _ => false,
    };
    if !host.supported || !compatible {
        return Err(PublisherError::Platform);
    }
    verify(policy, prepared.path(), &mut gate)?;
    gate.check()?;
    Ok(PublisherVerifiedPackage { prepared })
}

type Run<'a> = dyn FnMut(&CommandSpec, &mut Gate<'_>) -> Result<Vec<u8>, PublisherError> + 'a;
fn verify_native(
    policy: &PublisherPolicy,
    path: &Path,
    gate: &mut Gate<'_>,
    system_root: Option<OsString>,
    run: &mut Run<'_>,
) -> Result<(), PublisherError> {
    match &policy.0 {
        Identity::Mac(team) => {
            let requirement = format!(
                "anchor apple generic and identifier \"{}\" and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = \"{team}\"",
                crate::bundle::APP_ID
            );
            run(
                &CommandSpec {
                    program: "/usr/bin/codesign".into(),
                    args: vec![
                        "--verify".into(),
                        "--deep".into(),
                        "--strict".into(),
                        "--all-architectures".into(),
                        format!("-R={requirement}").into(),
                        path.into(),
                    ],
                    env: vec![],
                },
                gate,
            )?;
            gate.check()?;
            run(
                &CommandSpec {
                    program: "/usr/sbin/spctl".into(),
                    args: vec![
                        "--assess".into(),
                        "--type".into(),
                        "execute".into(),
                        "--ignore-cache".into(),
                        "--no-cache".into(),
                        path.into(),
                    ],
                    env: vec![],
                },
                gate,
            )?;
        }
        Identity::Windows(expected) => {
            use base64::Engine;
            let script: Vec<_> = WINDOWS_CHECK
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect();
            let encoded = base64::engine::general_purpose::STANDARD.encode(script);
            let system = PathBuf::from(system_root.ok_or(PublisherError::Unavailable)?);
            if !system.is_absolute() {
                return Err(PublisherError::Unavailable);
            }
            let home = system
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0");
            let output = run(
                &CommandSpec {
                    program: home.join("powershell.exe").into(),
                    args: vec![
                        "-NoLogo".into(),
                        "-NoProfile".into(),
                        "-NonInteractive".into(),
                        "-EncodedCommand".into(),
                        encoded.into(),
                    ],
                    env: vec![
                        (
                            "RJT_PUBLISHER_FILE".into(),
                            path.join(crate::windows_package::EXECUTABLE).into(),
                        ),
                        ("PSModulePath".into(), home.join("Modules").into()),
                    ],
                },
                gate,
            )?;
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct ResultDocument {
                schema: u8,
                sha256: String,
            }
            let result: ResultDocument =
                serde_json::from_slice(&output).map_err(|_| PublisherError::Output)?;
            if result.schema != 1 {
                return Err(PublisherError::Output);
            }
            let actual = digest(&result.sha256).map_err(|_| PublisherError::Output)?;
            if &actual != expected {
                return Err(PublisherError::Untrusted);
            }
        }
    }
    Ok(())
}
const WINDOWS_CHECK: &str = r#"$ErrorActionPreference = 'Stop'
try {
    $s = Microsoft.PowerShell.Security\Get-AuthenticodeSignature -LiteralPath $env:RJT_PUBLISHER_FILE
    if ($null -eq $s -or [string]$s.Status -cne 'Valid' -or [string]$s.SignatureType -cne 'Authenticode' -or $null -eq $s.SignerCertificate) { exit 3 }
    $h = [System.Security.Cryptography.SHA256]::Create()
    try { $d = [System.BitConverter]::ToString($h.ComputeHash($s.SignerCertificate.RawData)).Replace('-', '') } finally { $h.Dispose() }
    [Console]::Out.Write('{"schema":1,"sha256":"' + $d + '"}')
    exit 0
} catch { exit 3 }
"#;

#[cfg(test)]
#[path = "../../tests/support/publisher.rs"]
mod tests;
