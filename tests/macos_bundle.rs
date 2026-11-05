use rusty_jenkins_tray::bundle::{self, APP_EXECUTABLE, APP_ID, BundleError, BundleSigner};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[path = "support/macho.rs"]
mod macho;
fn binary(directory: &Path) -> PathBuf {
    let source = directory.join("app-binary");
    fs::write(&source, macho::thin()).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&source, fs::Permissions::from_mode(0o755)).unwrap();
    }
    source
}
struct Signer {
    output: PathBuf,
    mode: u8,
}
impl BundleSigner for Signer {
    fn sign(&mut self, stage: &Path) -> Result<(), BundleError> {
        assert!(stage.join("Contents/MacOS").join(APP_EXECUTABLE).is_file());
        assert!(stage.join("Contents/Resources").is_dir());
        let plist = fs::read_to_string(stage.join("Contents/Info.plist")).unwrap();
        assert!(plist.contains(APP_ID));
        assert!(plist.contains("Rusty Jenkins Tray"));
        match self.mode {
            1 => Err(BundleError::Signing),
            2 => {
                fs::create_dir(&self.output).unwrap();
                fs::write(self.output.join("existing-data"), b"preserve me").unwrap();
                Ok(())
            }
            3 => {
                fs::remove_dir_all(stage).unwrap();
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
#[test]
fn private_staging_publishes_complete_layout_and_preserves_source() {
    let directory = tempfile::tempdir().unwrap();
    let source = binary(directory.path());
    let output = directory.path().join("Rusty Jenkins Tray.app");
    let bytes = fs::read(&source).unwrap();
    bundle::package_with_signer(
        &source,
        &output,
        &mut Signer {
            output: output.clone(),
            mode: 0,
        },
    )
    .unwrap();
    assert_eq!(
        fs::read(output.join("Contents/MacOS").join(APP_EXECUTABLE)).unwrap(),
        bytes
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    assert_eq!(
        bundle::package_with_signer(
            &source,
            &output,
            &mut Signer {
                output: output.clone(),
                mode: 0
            }
        ),
        Err(BundleError::Exists)
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(output.join("Contents/MacOS").join(APP_EXECUTABLE))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o755
        );
    }
}
#[test]
fn failed_signing_and_racing_or_missing_destinations_clean_staging() {
    for mode in [1, 2, 3] {
        let directory = tempfile::tempdir().unwrap();
        let source = binary(directory.path());
        let output = directory.path().join("Output.app");
        assert!(
            bundle::package_with_signer(
                &source,
                &output,
                &mut Signer {
                    output: output.clone(),
                    mode
                }
            )
            .is_err()
        );
        assert_eq!(output.is_dir(), mode == 2);
        if mode == 2 {
            assert_eq!(
                fs::read(output.join("existing-data")).unwrap(),
                b"preserve me"
            );
        }
        assert_eq!(
            fs::read_dir(directory.path()).unwrap().count(),
            if mode == 2 { 2 } else { 1 }
        );
    }
}
#[test]
fn existing_file_and_dangling_link_destinations_are_preserved() {
    let directory = tempfile::tempdir().unwrap();
    let input = binary(directory.path());
    let output = directory.path().join("Output.app");
    fs::write(&output, b"existing destination").unwrap();
    assert_eq!(bundle::package(&input, &output), Err(BundleError::Exists));
    assert_eq!(fs::read(&output).unwrap(), b"existing destination");
    #[cfg(unix)]
    {
        fs::remove_file(&output).unwrap();
        let missing = directory.path().join("missing-target");
        std::os::unix::fs::symlink(&missing, &output).unwrap();
        assert_eq!(bundle::package(&input, &output), Err(BundleError::Exists));
        assert_eq!(fs::read_link(&output).unwrap(), missing);
    }
}
#[test]
fn invalid_inputs_and_numeric_version_rules_are_explicit() {
    let directory = tempfile::tempdir().unwrap();
    let source = binary(directory.path());
    for output in [
        directory.path().join("not-a-bundle"),
        PathBuf::from(""),
        PathBuf::from("/"),
    ] {
        assert_eq!(
            bundle::package_with_signer(
                &source,
                &output,
                &mut Signer {
                    output: output.clone(),
                    mode: 0
                }
            ),
            Err(BundleError::Destination)
        );
    }
    let output = directory.path().join("Output.app");
    for source in [
        directory.path().join("missing"),
        directory.path().to_owned(),
    ] {
        assert_eq!(
            bundle::package_with_signer(
                &source,
                &output,
                &mut Signer {
                    output: output.clone(),
                    mode: 0
                }
            ),
            Err(BundleError::Input)
        );
    }
    let bad = directory.path().join("bad");
    fs::write(&bad, b"bad").unwrap();
    assert_eq!(
        bundle::package_with_signer(
            &bad,
            &output,
            &mut Signer {
                output: output.clone(),
                mode: 0
            }
        ),
        Err(BundleError::Input)
    );
    let parent = directory.path().join("file");
    fs::write(&parent, b"not a directory").unwrap();
    let destination = parent.join("Output.app");
    assert_eq!(
        bundle::package_with_signer(
            &source,
            &destination,
            &mut Signer {
                output: destination.clone(),
                mode: 0
            }
        ),
        Err(BundleError::Storage)
    );
    for (version, expected) in [
        ("0.1.0", "0.1.0"),
        ("1.2.3-alpha.1+local", "1.2.3"),
        ("2.0.1+build", "2.0.1"),
    ] {
        assert_eq!(bundle::numeric_version(version).unwrap(), expected);
    }
    for version in [
        "",
        "1.2",
        "1.2.3.4",
        "01.2.3",
        "1..3",
        "1.two.3",
        "4294967296.1.1",
    ] {
        assert_eq!(bundle::numeric_version(version), Err(BundleError::Version));
    }
    for error in [
        BundleError::Arguments,
        BundleError::Input,
        BundleError::Destination,
        BundleError::Exists,
        BundleError::Storage,
        BundleError::Metadata,
        BundleError::Signing,
        BundleError::Version,
    ] {
        assert!(!error.to_string().contains("private backend"));
    }
}
#[test]
fn packager_help_and_bad_arguments_return_clear_exit_status() {
    let executable = env!("CARGO_BIN_EXE_bundle-app");
    let help = std::process::Command::new(executable)
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout).unwrap().contains("Usage:"));
    let bad = std::process::Command::new(executable).output().unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8(bad.stderr).unwrap().contains("Usage:"));
}

#[test]
fn header_validation_and_native_signing_reject_invalid_artifacts() {
    let directory = tempfile::tempdir().unwrap();
    let input = binary(directory.path());
    let output = directory.path().join("Output.app");
    for bytes in [vec![1, 2, 3], vec![1, 2, 3, 4]] {
        fs::write(&input, bytes).unwrap();
        assert_eq!(
            bundle::package_with_signer(
                &input,
                &output,
                &mut Signer {
                    output: output.clone(),
                    mode: 0
                }
            ),
            Err(BundleError::Input)
        );
    }
    for magic in [
        [0xcf, 0xfa, 0xed, 0xfe],
        [0xfe, 0xed, 0xfa, 0xcf],
        [0xca, 0xfe, 0xba, 0xbe],
        [0xbe, 0xba, 0xfe, 0xca],
        [0xca, 0xfe, 0xba, 0xbf],
        [0xbf, 0xba, 0xfe, 0xca],
    ] {
        fs::write(&input, magic).unwrap();
        assert_eq!(
            bundle::package_with_signer(
                &input,
                &output,
                &mut Signer {
                    output: output.clone(),
                    mode: 0,
                },
            ),
            Err(BundleError::Input)
        );
    }
    assert!(bundle::package(&input, &output).is_err());
    assert!(!output.exists());
    fs::write(&input, macho::fat(&macho::thin())).unwrap();
    bundle::package_with_signer(
        &input,
        &output,
        &mut Signer {
            output: output.clone(),
            mode: 0,
        },
    )
    .unwrap();
    fs::remove_dir_all(&output).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&input, fs::Permissions::from_mode(0o111)).unwrap();
        assert_eq!(bundle::package(&input, &output), Err(BundleError::Input));
        fs::set_permissions(&input, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            bundle::package_with_signer(
                &input,
                &output,
                &mut Signer {
                    output: output.clone(),
                    mode: 0
                }
            ),
            Err(BundleError::Input)
        );
    }
    assert_eq!(bundle::numeric_version("12.34.56").unwrap(), "12.34.56");
}
#[test]
fn injected_signing_supports_cli_success_and_failure_without_platform_tools() {
    let directory = tempfile::tempdir().unwrap();
    let input = binary(directory.path());
    let output = directory.path().join("Output.app");
    let mut signer = Signer {
        output: output.clone(),
        mode: 0,
    };
    assert!(bundle::command(vec![], &mut signer).is_err());
    assert!(
        bundle::command(vec!["--help".into()], &mut signer)
            .unwrap()
            .contains("Usage:")
    );
    assert!(
        bundle::command(
            vec!["missing".into(), output.clone().into_os_string()],
            &mut signer
        )
        .is_err()
    );
    assert!(
        bundle::command(
            vec![input.into_os_string(), output.into_os_string()],
            &mut signer
        )
        .unwrap()
        .contains("Created")
    );
}
