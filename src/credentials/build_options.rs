use super::*;
pub const BUILD_OPTIONS_SERVICE: &str = "RustyJenkinsTray.build-options.v1";

#[derive(Clone)]
pub struct BuildOptions {
    token: Zeroizing<String>,
    cause: Zeroizing<String>,
}
impl fmt::Debug for BuildOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BuildOptions([REDACTED])")
    }
}
impl BuildOptions {
    pub fn new(token: &str, cause: &str) -> Result<Self, CredentialError> {
        if token.len().saturating_add(cause.len()) > 1024
            || (token.is_empty() && cause.is_empty())
            || [token, cause]
                .iter()
                .any(|s| (!s.is_empty() && s.trim().is_empty()) || s.chars().any(char::is_control))
        {
            return Err(CredentialError::InvalidCredentials);
        }
        Ok(Self {
            token: Zeroizing::new(token.into()),
            cause: Zeroizing::new(cause.into()),
        })
    }
    pub fn token(&self) -> &str {
        &self.token
    }
    pub fn cause(&self) -> &str {
        &self.cause
    }
}
pub fn build_options_identity(controller: &str, relative: &str) -> Result<String, CredentialError> {
    let base = directory_url(controller).map_err(|_| CredentialError::InvalidUrl)?;
    if !crate::jenkins::valid_job_reference(relative) {
        return Err(CredentialError::InvalidUrl);
    }
    let relative = if relative.ends_with('/') {
        relative.to_owned()
    } else {
        format!("{relative}/")
    };
    Ok(
        serde_json::to_string(&(base.as_str(), relative))
            .expect("string pair is JSON serializable"),
    )
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    version: u32,
    token: Zeroizing<String>,
    cause: Zeroizing<String>,
}
impl CredentialVault {
    fn build_options_entry(&self, identity: &str) -> Result<Entry, CredentialError> {
        let (controller, relative): (String, String) =
            serde_json::from_str(identity).map_err(|_| CredentialError::InvalidUrl)?;
        let canonical = build_options_identity(&controller, &relative)?;
        self.scoped_entry(BUILD_OPTIONS_SERVICE, "job:", &canonical)
    }
    pub fn save_build_options(
        &self,
        identity: &str,
        options: &BuildOptions,
    ) -> Result<(), CredentialError> {
        let entry = self.build_options_entry(identity)?;
        let payload = Payload {
            version: 1,
            token: options.token.clone(),
            cause: options.cause.clone(),
        };
        let bytes = Zeroizing::new(
            serde_json::to_vec(&payload).expect("build options schema is JSON serializable"),
        );
        self.write_secret(entry, &bytes, false).map(|_| ())
    }
    pub fn save_build_options_if_absent(
        &self,
        identity: &str,
        options: &BuildOptions,
    ) -> Result<bool, CredentialError> {
        let payload = Payload {
            version: 1,
            token: options.token.clone(),
            cause: options.cause.clone(),
        };
        let bytes = Zeroizing::new(
            serde_json::to_vec(&payload).expect("build options schema is JSON serializable"),
        );
        self.write_secret(self.build_options_entry(identity)?, &bytes, true)
    }
    pub fn load_build_options(
        &self,
        identity: &str,
    ) -> Result<Option<BuildOptions>, CredentialError> {
        let _guard = super::mutation::process_guard();
        let entry = self.build_options_entry(identity)?;
        let bytes = match entry.get_secret() {
            Ok(bytes) => Zeroizing::new(bytes),
            Err(Error::NoEntry) => return Ok(None),
            Err(_) => return Err(CredentialError::Unavailable),
        };
        let payload: Payload =
            serde_json::from_slice(&bytes).map_err(|_| CredentialError::Corrupt)?;
        if payload.version != 1 {
            return Err(CredentialError::Corrupt);
        }
        BuildOptions::new(&payload.token, &payload.cause)
            .map(Some)
            .map_err(|_| CredentialError::Corrupt)
    }
    pub fn delete_build_options(&self, identity: &str) -> Result<(), CredentialError> {
        let _guard = self.mutation_guard()?;
        match self.build_options_entry(identity)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(CredentialError::Unavailable),
        }
    }
}
