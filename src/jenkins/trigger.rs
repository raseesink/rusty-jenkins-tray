//! Explicit Jenkins write actions; never replay a possibly accepted POST.
use super::{JenkinsClient, ReadError};
use reqwest::header::{HeaderName, HeaderValue};
use serde::Deserialize;
use std::io::Read;
use zeroize::Zeroizing;

const MAX_CRUMB: u64 = 64 * 1024;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TriggerError {
    Preparation(ReadError),
    InvalidCrumb,
    InvalidQueueId,
    Http(u16),
    Uncertain,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Crumb {
    crumb_request_field: String,
    crumb: Zeroizing<String>,
}
impl JenkinsClient {
    /// Cancel exactly this controller queue ID; acknowledgement does not update a snapshot.
    pub fn cancel_queue_item(&self, id: u64) -> Result<(), TriggerError> {
        if id == 0 || id > i64::MAX as u64 {
            return Err(TriggerError::InvalidQueueId);
        }
        let mut url = self.base.clone();
        url.set_path(&format!("{}queue/cancelItem", url.path()));
        url.set_query(Some(&format!("id={id}")));
        let response = self.send_action(self.http.post(url))?;
        match response.status().as_u16() {
            204 => Ok(()),
            code => Err(TriggerError::Http(code)),
        }
    }
    pub fn trigger_build(&self, resource: &str) -> Result<(), TriggerError> {
        self.trigger_build_with_options(resource, None)
    }
    pub fn trigger_build_with_options(
        &self,
        resource: &str,
        options: Option<&crate::credentials::BuildOptions>,
    ) -> Result<(), TriggerError> {
        let mut url = self.action_job_url(resource)?;
        url.set_path(&format!("{}build", url.path()));
        url.set_query(Some("delay=0sec"));
        let mut request = self.http.post(url);
        if let Some(options) = options {
            let fields: Vec<_> = [("token", options.token()), ("cause", options.cause())]
                .into_iter()
                .filter(|(_, value)| !value.is_empty())
                .collect();
            request = request.form(&fields);
        }
        let response = self.send_action(request)?;
        match response.status().as_u16() {
            201 | 202 => Ok(()),
            code => Err(TriggerError::Http(code)),
        }
    }
    pub fn abort_build(&self, resource: &str, number: u64) -> Result<(), TriggerError> {
        if number == 0 {
            return Err(TriggerError::Preparation(ReadError::InvalidUrl));
        }
        let job = self.action_job_url(resource)?;
        let mut build = job.clone();
        build.set_path(&format!("{}{number}/", job.path()));
        let mut stop = build.clone();
        stop.set_path(&format!("{}stop", build.path()));
        let response = self.send_action(self.http.post(stop.clone()))?;
        match response.status().as_u16() {
            200 | 202 | 204 => Ok(()),
            code @ (302 | 303) => {
                let mut locations = response.headers().get_all(reqwest::header::LOCATION).iter();
                let location = locations.next();
                if locations.next().is_some() {
                    return Err(TriggerError::Http(code));
                }
                let destination = location
                    .and_then(|value| value.to_str().ok())
                    .and_then(|value| stop.join(value).ok());
                if destination
                    .as_ref()
                    .is_some_and(|url| url == &job || url == &build)
                {
                    Ok(())
                } else {
                    Err(TriggerError::Http(code))
                }
            }
            code => Err(TriggerError::Http(code)),
        }
    }
    fn action_job_url(&self, resource: &str) -> Result<reqwest::Url, TriggerError> {
        let url = self
            .resource_url(resource)
            .map_err(TriggerError::Preparation)?;
        if !super::valid_job_reference(&url.path()[self.base.path().len()..]) {
            return Err(TriggerError::Preparation(ReadError::InvalidUrl));
        }
        Ok(url)
    }
    fn send_action(
        &self,
        mut request: reqwest::blocking::RequestBuilder,
    ) -> Result<reqwest::blocking::Response, TriggerError> {
        if let Some((username, token)) = &self.credentials {
            // Saved credentials are API tokens, which Jenkins exempts from CSRF.
            request = request.basic_auth(username.as_str(), Some(token.as_str()));
        } else if let Some((name, value)) = self.crumb()? {
            request = request.header(name, value);
        }
        request.send().map_err(|_| TriggerError::Uncertain)
    }
    fn crumb(&self) -> Result<Option<(HeaderName, HeaderValue)>, TriggerError> {
        let mut url = self.base.clone();
        url.set_path(&format!("{}crumbIssuer/api/json", url.path()));
        let response = self
            .http
            .get(url)
            .header("Accept", "application/json")
            .send()
            .map_err(|_| TriggerError::Preparation(ReadError::Transport))?;
        if response.status().as_u16() == 404 {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(TriggerError::Preparation(ReadError::Http(
                response.status().as_u16(),
            )));
        }
        let mut body = Zeroizing::new(Vec::new());
        response
            .take(MAX_CRUMB + 1)
            .read_to_end(&mut body)
            .map_err(|_| TriggerError::Preparation(ReadError::Transport))?;
        if body.len() as u64 > MAX_CRUMB {
            return Err(TriggerError::Preparation(ReadError::BodyTooLarge));
        }
        let crumb: Crumb = serde_json::from_slice(&body)
            .map_err(|_| TriggerError::Preparation(ReadError::InvalidPayload))?;
        let name = HeaderName::from_bytes(crumb.crumb_request_field.as_bytes())
            .map_err(|_| TriggerError::InvalidCrumb)?;
        if matches!(
            name.as_str(),
            "authorization"
                | "proxy-authorization"
                | "host"
                | "cookie"
                | "content-length"
                | "transfer-encoding"
                | "connection"
                | "upgrade"
                | "te"
                | "trailer"
                | "forwarded"
                | "proxy-connection"
                | "x-original-url"
                | "x-rewrite-url"
        ) || name.as_str().starts_with("x-forwarded-")
            || crumb.crumb.trim().is_empty()
        {
            return Err(TriggerError::InvalidCrumb);
        }
        let mut value =
            HeaderValue::from_str(&crumb.crumb).map_err(|_| TriggerError::InvalidCrumb)?;
        value.set_sensitive(true);
        Ok(Some((name, value)))
    }
}
