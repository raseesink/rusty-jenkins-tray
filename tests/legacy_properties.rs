use rusty_jenkins_tray::legacy_import::{ImportError, ImportNotice, decode_properties};
fn fixture() -> Vec<u8> {
    b"\xef\xbb\xbf# Original legacy configuration\r\nservers.count=2\r\nservers[0].url = https://ci.example/jenkins/ \r\nservers[0].displayName=Old label\r\nservers[0].displayName=Production\r\nservers[0].ignoreUntrustedCertificate= YES \r\nservers[0].username= migration-user \r\nservers[0].passwordBase64=c2 Vj\tcmV0IQ==\r\nservers[1].url=http://other.example/\r\nservers[1].ignoreUntrustedCertificate=not-true\r\nprojects.count=2\r\nprojects[0].server=0\r\nprojects[0].name=feature/foo\r\nprojects[0].url=https://ci.example/jenkins/job/folder/job/feature%2Ffoo/\r\nprojects[1].server=+1\r\nprojects[1].name=eq=literal\\branch#1\r\nprojects[1].url=http://other.example/job/eq/\r\ngeneral.RefreshTimeInSeconds=+27\r\ngeneral.UpdateMainWindowIcon=NO\r\nsounds.TreatUnstableAsFailed=0\r\nsounds.Failed=C:\\fixture\\old.wav\r\ngeneral.IntegrateWithClaimPlugin=private-claim-value\r\nfuture.private=hidden-value\r\n".to_vec()
}
#[test]
fn original_indexed_properties_preserve_effective_values_protected_credentials_and_notices() {
    let bytes = fixture();
    let before = bytes.clone();
    let candidate = decode_properties(&bytes).unwrap();
    let servers = candidate.configuration.servers();
    assert_eq!(servers.len(), 2);
    let server = &servers["https://ci.example/jenkins/"];
    assert_eq!(server.display_name, "Production");
    assert_eq!(
        server.selected["job/folder/job/feature%2Ffoo/"],
        ["feature/foo"]
    );
    assert_eq!(
        servers["http://other.example/"].display_name,
        "http://other.example/"
    );
    assert_eq!(
        servers["http://other.example/"].selected["job/eq/"],
        ["eq=literal\\branch#1"]
    );
    assert_eq!(candidate.configuration.refresh_interval_seconds(), 27);
    assert!(candidate.configuration.automatic_update_checks());
    assert!(!candidate.configuration.show_project_display_names());
    assert!(!candidate.configuration.delivery().enabled);
    assert!(!candidate.configuration.delivery().sound);
    assert_eq!(candidate.credentials.len(), 1);
    assert_eq!(
        candidate.credentials["https://ci.example/jenkins/"].username(),
        "migration-user"
    );
    assert_eq!(
        candidate.credentials["https://ci.example/jenkins/"].token(),
        "secret!"
    );
    assert!(candidate.build_options.is_empty());
    assert_eq!(candidate.notices.len(), 3);
    assert!(
        candidate
            .notices
            .contains(&ImportNotice::CertificateValidationRequired(
                "https://ci.example/jenkins/".into()
            ))
    );
    assert_eq!(
        candidate.configuration.custom_sounds()[&rusty_jenkins_tray::alerts::SoundKind::Failed],
        r"C:\fixture\old.wav"
    );
    let diagnostic = format!("{candidate:?}");
    let notices = format!("{:?}", candidate.notices);
    for private in [
        "Production",
        "migration-user",
        "secret!",
        "old.wav",
        "private-claim-value",
        "future.private",
        "hidden-value",
    ] {
        assert!(!diagnostic.contains(private));
        assert!(!notices.contains(private));
    }
    assert_eq!(bytes, before);
}
#[test]
fn empty_properties_and_original_boolean_defaults_are_distinct_from_json_defaults() {
    for bytes in [b"".as_slice(), b"\xef\xbb\xbf\r\n#comment\r\n \t\r"] {
        let candidate = decode_properties(bytes).unwrap();
        assert!(candidate.configuration.servers().is_empty());
        assert_eq!(candidate.configuration.refresh_interval_seconds(), 15);
        assert!(candidate.configuration.automatic_update_checks());
        assert!(!candidate.configuration.show_project_display_names());
        assert!(!candidate.configuration.delivery().enabled);
        assert!(candidate.configuration.status_window_icon());
        assert!(
            candidate
                .configuration
                .notifications()
                .treat_unstable_as_failed
        );
        assert!(candidate.notices.is_empty());
    }
    for (value, expected) in [
        ("true", true),
        ("TRUE", true),
        ("1", true),
        (" yEs ", true),
        ("false", false),
        ("0", false),
        ("no", false),
        ("anything", false),
        ("", false),
    ] {
        let bytes =
            format!("general.UpdateMainWindowIcon={value}\nsounds.TreatUnstableAsFailed={value}");
        let candidate = decode_properties(bytes.as_bytes()).unwrap();
        assert_eq!(candidate.configuration.status_window_icon(), expected);
        assert_eq!(
            candidate
                .configuration
                .notifications()
                .treat_unstable_as_failed,
            expected
        );
    }
}

#[test]
fn repeated_and_unused_fields_follow_original_effective_values_without_exposing_text() {
    let bytes=b"servers.count=1\nservers[0].url=https://ci.example/\nservers[0].displayName=first\nservers[0].displayName=second\nservers[0].displayName=last\nservers[0].passwordBase64=orphan-secret\nfuture.private=first-secret\nfuture.private=last-secret\n=empty-key-secret\ngeneral.IntegrateWithClaimPlugin=private-plugin-state\n";
    let c = decode_properties(bytes).unwrap();
    assert_eq!(
        c.configuration.servers()["https://ci.example/"].display_name,
        "last"
    );
    assert!(c.credentials.is_empty());
    assert!(
        c.notices
            .contains(&ImportNotice::LegacyPropertyOverrides(3))
    );
    assert!(
        c.notices
            .contains(&ImportNotice::IgnoredLegacyProperties(3))
    );
    assert_eq!(c.notices.len(), 2);
    for text in [
        "orphan-secret",
        "future.private",
        "last-secret",
        "empty-key-secret",
        "private-plugin-state",
    ] {
        assert!(!format!("{c:?} {:?}", c.notices).contains(text));
    }
    for bytes in [
        b"servers.count=0\n# comment with = and private text".as_slice(),
        b"servers.count=0\rprojects.count=0\n\r\n",
    ] {
        assert!(
            decode_properties(bytes)
                .unwrap()
                .configuration
                .servers()
                .is_empty()
        );
    }
}
#[test]
fn invalid_syntax_numbers_references_and_shared_domain_data_reject_the_whole_candidate() {
    for bytes in [
        b"missing-equals".as_slice(),
        b"  #not-a-column-zero-comment",
        b"\xff",
        b"servers.count=1",
        b"servers.count=-1",
        b"servers.count=2147483648",
        b"projects.count=-1",
        b"projects.count=bad",
        b"general.RefreshTimeInSeconds=1.5",
    ] {
        assert_eq!(
            decode_properties(bytes).unwrap_err(),
            ImportError::InvalidDocument
        );
    }
    for seconds in ["-1", "0", "1000001"] {
        let bytes = format!("general.RefreshTimeInSeconds={seconds}");
        assert_eq!(
            decode_properties(bytes.as_bytes()).unwrap_err(),
            ImportError::InvalidSettings
        );
    }
    for count in ["129", "2147483647"] {
        assert_eq!(
            decode_properties(format!("servers.count={count}").as_bytes()).unwrap_err(),
            ImportError::TooLarge
        );
    }
    assert_eq!(
        decode_properties(b"projects.count=4097").unwrap_err(),
        ImportError::TooLarge
    );
    let prefix = "servers.count=1\nservers[0].url=https://ci.example/jenkins/\nprojects.count=1\n";
    for (tail, error) in [
        ("", ImportError::InvalidDocument),
        ("projects[0].server=bad", ImportError::InvalidDocument),
        (
            "projects[0].server=2147483648",
            ImportError::InvalidDocument,
        ),
        ("projects[0].server=-1", ImportError::InvalidSettings),
        ("projects[0].server=1", ImportError::InvalidSettings),
        ("projects[0].server=0", ImportError::InvalidDocument),
        (
            "projects[0].server=0\nprojects[0].name=one",
            ImportError::InvalidDocument,
        ),
        (
            "projects[0].server=0\nprojects[0].name=one\nprojects[0].url=https://foreign.example/job/x/",
            ImportError::InvalidSettings,
        ),
        (
            "projects[0].server=0\nprojects[0].name=\nprojects[0].url=https://ci.example/jenkins/job/x/",
            ImportError::InvalidSettings,
        ),
    ] {
        assert_eq!(
            decode_properties(format!("{prefix}{tail}").as_bytes()).unwrap_err(),
            error
        );
    }
    for url in [
        "file:///private",
        "https://user:secret@ci.example/",
        "https://ci.example/../context/",
        "https://ci.example/?secret=value",
    ] {
        assert_eq!(
            decode_properties(format!("servers.count=1\nservers[0].url={url}").as_bytes())
                .unwrap_err(),
            ImportError::InvalidSettings
        );
    }
    let bytes =
        b"servers.count=2\nservers[0].url=https://ci.example/\nservers[1].url=https://CI.example\n";
    assert_eq!(
        decode_properties(bytes).unwrap_err(),
        ImportError::DuplicateIdentity
    );
    let bytes=b"servers.count=1\nservers[0].url=https://ci.example/\nprojects.count=2\nprojects[0].server=0\nprojects[0].name=one\nprojects[0].url=https://ci.example/job/x/\nprojects[1].server=0\nprojects[1].name=two\nprojects[1].url=https://ci.example/job/x\n";
    assert_eq!(
        decode_properties(bytes).unwrap_err(),
        ImportError::DuplicateIdentity
    );
}
#[test]
fn properties_credentials_are_required_validated_and_never_silently_discarded() {
    let prefix = "servers.count=1\nservers[0].url=https://ci.example/\n";
    assert_eq!(
        decode_properties(format!("{prefix}servers[0].username=user").as_bytes()).unwrap_err(),
        ImportError::InvalidDocument
    );
    for (user, password) in [
        ("user", "bad-base64!"),
        ("user", "/w=="),
        ("user", ""),
        ("", "c2VjcmV0"),
        ("bad:user", "c2VjcmV0"),
        ("user", "c2VjcmV0Cg=="),
    ] {
        let bytes =
            format!("{prefix}servers[0].username={user}\nservers[0].passwordBase64={password}");
        assert_eq!(
            decode_properties(bytes.as_bytes()).unwrap_err(),
            ImportError::InvalidCredentials
        );
    }
    let bytes =
        format!("{prefix}servers[0].username= user \nservers[0].passwordBase64= c2Vj cmV0 \t");
    let c = decode_properties(bytes.as_bytes()).unwrap();
    assert_eq!(c.credentials["https://ci.example/"].token(), "secret");
}
#[test]
fn explicit_formats_remain_distinct_and_all_size_count_boundaries_are_enforced() {
    use rusty_jenkins_tray::legacy_import::{
        MAX_BYTES, MAX_PROJECTS, MAX_SERVERS, SourceFormat, decode_with_format,
    };
    assert_eq!(SourceFormat::default(), SourceFormat::Json);
    assert!(decode_with_format(&fixture(), SourceFormat::Properties).is_ok());
    assert_eq!(
        decode_with_format(&fixture(), SourceFormat::Json).unwrap_err(),
        ImportError::InvalidDocument
    );
    assert!(decode_with_format(br#"{"servers":[]}"#, SourceFormat::Json).is_ok());
    assert_eq!(
        decode_with_format(br#"{"servers":[]}"#, SourceFormat::Properties).unwrap_err(),
        ImportError::InvalidDocument
    );
    let mut bytes = b"servers.count=0\n#".to_vec();
    bytes.resize(MAX_BYTES, b'x');
    assert!(decode_properties(&bytes).is_ok());
    bytes.push(b'x');
    assert_eq!(
        decode_properties(&bytes).unwrap_err(),
        ImportError::TooLarge
    );
    let mut source = format!("servers.count={MAX_SERVERS}\n");
    for i in 0..MAX_SERVERS {
        source.push_str(&format!("servers[{i}].url=https://ci{i}.example/\n"));
    }
    assert_eq!(
        decode_properties(source.as_bytes())
            .unwrap()
            .configuration
            .servers()
            .len(),
        MAX_SERVERS
    );
    let mut source = format!(
        "servers.count=1\nservers[0].url=https://ci.example/\nprojects.count={MAX_PROJECTS}\n"
    );
    for i in 0..MAX_PROJECTS {
        source.push_str(&format!("projects[{i}].server=0\nprojects[{i}].name={i}\nprojects[{i}].url=https://ci.example/job/{i}/\n"));
    }
    assert_eq!(
        decode_properties(source.as_bytes())
            .unwrap()
            .configuration
            .servers()["https://ci.example/"]
            .selected
            .len(),
        MAX_PROJECTS
    );
}

#[test]
fn bounded_file_inspection_uses_the_explicit_format_instead_of_the_extension() {
    use rusty_jenkins_tray::{
        legacy_import::{MAX_BYTES, SourceFormat},
        migration::{Error, read_source, read_source_with_format},
    };
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("jenkins.configuration");
    let bytes = fixture();
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(
        read_source(&path).unwrap_err(),
        Error::Decode(ImportError::InvalidDocument)
    );
    assert_eq!(
        read_source_with_format(&path, SourceFormat::Properties)
            .unwrap()
            .configuration
            .servers()
            .len(),
        2
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let oversized = std::fs::File::create(&path).unwrap();
    oversized.set_len((MAX_BYTES + 2048) as u64).unwrap();
    assert_eq!(
        read_source_with_format(&path, SourceFormat::Properties).unwrap_err(),
        Error::Decode(ImportError::TooLarge)
    );
    let json_path = root.path().join("jenkins.properties");
    std::fs::write(&json_path, br#"{"servers":[]}"#).unwrap();
    assert!(
        read_source(&json_path)
            .unwrap()
            .configuration
            .servers()
            .is_empty()
    );
    assert_eq!(
        read_source_with_format(&json_path, SourceFormat::Properties).unwrap_err(),
        Error::Decode(ImportError::InvalidDocument)
    );
}
