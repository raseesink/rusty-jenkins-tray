//! The original line/index format, deliberately not Java-properties syntax.
use super::*;
use zeroize::Zeroizing;

struct Properties<'a> {
    values: BTreeMap<&'a str, &'a str>,
    overrides: usize,
}
impl<'a> Properties<'a> {
    fn parse(text: &'a str) -> Result<Self, ImportError> {
        let mut properties = Self {
            values: BTreeMap::new(),
            overrides: 0,
        };
        for line in text.split(['\r', '\n']) {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or(ImportError::InvalidDocument)?;
            if properties.values.insert(key.trim(), value.trim()).is_some() {
                properties.overrides += 1;
            }
        }
        Ok(properties)
    }
    fn take(&mut self, key: &str) -> Option<&'a str> {
        self.values.remove(key)
    }
    fn required(&mut self, key: &str) -> Result<&'a str, ImportError> {
        self.take(key).ok_or(ImportError::InvalidDocument)
    }
    fn integer(&mut self, key: &str, default: i32) -> Result<i32, ImportError> {
        self.take(key)
            .map(|value| {
                value
                    .parse::<i32>()
                    .map_err(|_| ImportError::InvalidDocument)
            })
            .unwrap_or(Ok(default))
    }
    fn count(&mut self, key: &str, max: usize) -> Result<usize, ImportError> {
        let count =
            usize::try_from(self.integer(key, 0)?).map_err(|_| ImportError::InvalidDocument)?;
        if count > max {
            return Err(ImportError::TooLarge);
        }
        Ok(count)
    }
    fn boolean(&mut self, key: &str, default: bool) -> bool {
        self.take(key)
            .map(|value| {
                ["true", "1", "yes"]
                    .iter()
                    .any(|word| value.eq_ignore_ascii_case(word))
            })
            .unwrap_or(default)
    }
}

pub fn decode(bytes: &[u8]) -> Result<ImportCandidate, ImportError> {
    let text =
        std::str::from_utf8(bounded_input(bytes)?).map_err(|_| ImportError::InvalidDocument)?;
    let mut properties = Properties::parse(text)?;
    let server_count = properties.count("servers.count", MAX_SERVERS)?;
    let project_count = properties.count("projects.count", MAX_PROJECTS)?;
    let interval = properties.integer("general.RefreshTimeInSeconds", 15)?;
    let mut document = Document {
        servers: Vec::with_capacity(server_count),
        general: General {
            refresh_interval_in_seconds: u64::try_from(interval)
                .map_err(|_| ImportError::InvalidSettings)?,
            update_main_window_icon: properties.boolean("general.UpdateMainWindowIcon", true),
            ..General::default()
        },
        notifications: Notifications {
            treat_unstable_as_failed: properties.boolean("sounds.TreatUnstableAsFailed", true),
            failed_sound_path: properties.take("sounds.Failed").map(str::to_owned),
            fixed_sound_path: properties.take("sounds.Fixed").map(str::to_owned),
            still_failing_sound_path: properties.take("sounds.StillFailing").map(str::to_owned),
            succeeded_sound_path: properties.take("sounds.Succeeded").map(str::to_owned),
            ..Notifications::default()
        },
    };
    // Excluded plugin state is recognized only so it is not presented as an unknown key.
    properties.take("general.IntegrateWithClaimPlugin");
    for index in 0..server_count {
        let prefix = format!("servers[{index}]");
        let url = properties.required(&format!("{prefix}.url"))?.to_owned();
        let display_name = properties
            .take(&format!("{prefix}.displayName"))
            .map(str::to_owned);
        let ignore_untrusted_certificate =
            properties.boolean(&format!("{prefix}.ignoreUntrustedCertificate"), false);
        let credentials = if let Some(username) = properties.take(&format!("{prefix}.username")) {
            let encoded = properties.required(&format!("{prefix}.passwordBase64"))?;
            // .NET Convert.FromBase64String accepts interior ASCII spaces/tabs.
            let encoded = Zeroizing::new(
                encoded
                    .chars()
                    .filter(|ch| !matches!(ch, ' ' | '\t'))
                    .collect(),
            );
            Some([Zeroizing::new(username.to_owned()), encoded])
        } else {
            None
        };
        document.servers.push(Server {
            url,
            display_name,
            ignore_untrusted_certificate,
            credentials,
            projects: Vec::new(),
        });
    }
    for index in 0..project_count {
        let prefix = format!("projects[{index}]");
        let server = properties
            .required(&format!("{prefix}.server"))?
            .parse::<i32>()
            .map_err(|_| ImportError::InvalidDocument)?;
        let server = usize::try_from(server).map_err(|_| ImportError::InvalidSettings)?;
        let server = document
            .servers
            .get_mut(server)
            .ok_or(ImportError::InvalidSettings)?;
        server.projects.push(Project {
            name: properties.required(&format!("{prefix}.name"))?.to_owned(),
            url: properties.required(&format!("{prefix}.url"))?.to_owned(),
            _display_name: None,
            acknowledged: false,
            token: None,
            cause: None,
        });
    }
    let mut candidate = convert(document)?;
    if properties.overrides > 0 {
        candidate
            .notices
            .insert(ImportNotice::LegacyPropertyOverrides(properties.overrides));
    }
    if !properties.values.is_empty() {
        candidate
            .notices
            .insert(ImportNotice::IgnoredLegacyProperties(
                properties.values.len(),
            ));
    }
    Ok(candidate)
}
