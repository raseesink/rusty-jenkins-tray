use super::{Error, MAX_ENTRY};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    Mac,
    Windows,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    platform: Platform,
    executable: String,
    configuration: String,
}
const PREFIX: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict><key>Label</key><string>org.rustyjenkinstray.login</string><key>ProgramArguments</key><array><string>";
const MIDDLE: &str = "</string><string>--background</string><string>--require-bundle</string><string>--config</string><string>";
const SUFFIX: &str = "</string></array><key>RunAtLoad</key><true/><key>LimitLoadToSessionType</key><string>Aqua</string></dict></plist>\n";
impl Target {
    pub fn new(platform: Platform, executable: &str, configuration: &str) -> Result<Self, Error> {
        let executable = normalize(platform, executable)?;
        let configuration = normalize(platform, configuration)?;
        if configuration
            .to_ascii_lowercase()
            .ends_with(".instance.lock")
        {
            return Err(Error::Unsupported);
        }
        let target = Self {
            platform,
            executable,
            configuration,
        };
        let payload = target.payload();
        if payload.len() as u64 > MAX_ENTRY
            || (platform == Platform::Windows && payload.encode_utf16().count() > 260)
        {
            return Err(Error::Unsupported);
        }
        Ok(target)
    }
    pub fn platform(&self) -> Platform {
        self.platform
    }
    pub fn executable(&self) -> &str {
        &self.executable
    }
    pub fn configuration(&self) -> &str {
        &self.configuration
    }
    pub fn payload(&self) -> String {
        match self.platform {
            Platform::Mac => format!(
                "{PREFIX}{}{MIDDLE}{}{SUFFIX}",
                xml(&self.executable),
                xml(&self.configuration)
            ),
            Platform::Windows => format!(
                "\"{}\" --background --config \"{}\"",
                self.executable, self.configuration
            ),
        }
    }
    pub fn recognize(platform: Platform, payload: &str) -> Option<Self> {
        let (executable, configuration) = match platform {
            Platform::Mac => {
                let (e, c) = payload
                    .strip_prefix(PREFIX)?
                    .strip_suffix(SUFFIX)?
                    .split_once(MIDDLE)?;
                (unxml(e)?, unxml(c)?)
            }
            Platform::Windows => {
                let (e, c) = payload
                    .strip_prefix('"')?
                    .strip_suffix('"')?
                    .split_once("\" --background --config \"")?;
                (e.into(), c.into())
            }
        };
        let target = Self::new(platform, &executable, &configuration).ok()?;
        (target.payload() == payload).then_some(target)
    }
}
fn normalize(platform: Platform, value: &str) -> Result<String, Error> {
    if value.is_empty() || value.chars().any(char::is_control) {
        return Err(Error::Unsupported);
    }
    let value = match platform {
        Platform::Mac => {
            if !value.starts_with('/')
                || value.ends_with('/')
                || value.split('/').any(|p| p == "." || p == "..")
                || value.chars().any(|c| matches!(c, '\u{fffe}' | '\u{ffff}'))
            {
                return Err(Error::Unsupported);
            }
            value.into()
        }
        Platform::Windows => {
            let value = if let Some(v) = value.strip_prefix(r"\\?\UNC\") {
                format!(r"\\{v}")
            } else {
                value.strip_prefix(r"\\?\").unwrap_or(value).into()
            };
            let bytes = value.as_bytes();
            let drive = bytes.len() > 3
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && bytes[2] == b'\\';
            let unc = value
                .strip_prefix(r"\\")
                .is_some_and(|v| v.split('\\').count() >= 3);
            let rest = if drive {
                &value[3..]
            } else if unc {
                &value[2..]
            } else {
                return Err(Error::Unsupported);
            };
            if value.ends_with('\\')
                || rest.split('\\').any(ambiguous_windows_component)
                || rest.chars().any(|c| "\"%<>:|?*/".contains(c))
            {
                return Err(Error::Unsupported);
            }
            value
        }
    };
    Ok(value)
}
fn ambiguous_windows_component(value: &str) -> bool {
    let stem = value
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    value.is_empty()
        || value.starts_with(' ')
        || value.ends_with(['.', ' '])
        || [
            "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", "COM1", "COM2", "COM3", "COM4",
            "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6",
            "LPT7", "LPT8", "LPT9", "COM¹", "COM²", "COM³", "LPT¹", "LPT²", "LPT³",
        ]
        .contains(&stem.as_str())
}
fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn unxml(value: &str) -> Option<String> {
    let mut result = String::new();
    let mut remaining = value;
    while let Some(index) = remaining.find('&') {
        result.push_str(&remaining[..index]);
        remaining = &remaining[index..];
        let (entity, replacement) = [
            ("&amp;", '&'),
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&quot;", '"'),
            ("&apos;", '\''),
        ]
        .into_iter()
        .find(|(e, _)| remaining.starts_with(e))?;
        result.push(replacement);
        remaining = &remaining[entity.len()..];
    }
    result.push_str(remaining);
    Some(result)
}
