//! Native alert delivery is independent of in-app activity recording preferences.
use crate::notifications::Notification;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliverySettings {
    pub enabled: bool,
    pub sound: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AlertMessage {
    pub title: String,
    pub body: String,
    pub sound: bool,
}
impl AlertMessage {
    pub(crate) fn regression_summary(
        previews: [(&Notification, &str); 2],
        remaining: usize,
        sound: bool,
    ) -> Self {
        let [first, second] = previews.map(|(event, controller)| {
            let path = event.path.join(" / ");
            let job = match path.char_indices().rev().nth(39) {
                Some((start, first)) if start > 0 => {
                    format!("…{}", plain(&path[start + first.len_utf8()..], 39))
                }
                _ => plain(&path, 40),
            };
            format!(
                "{} · #{} · {job}",
                plain(controller, 30),
                event.build_number,
            )
        });
        let mut body = format!("{first} | {second}");
        if remaining > 0 {
            body.push_str(&format!(" · +{remaining} more"));
        }
        Self {
            title: format!("{} builds regressed", remaining + previews.len()),
            body,
            sound,
        }
    }

    pub fn from_event(event: &Notification, controller_label: &str, sound: bool) -> Self {
        Self {
            title: event.kind.label().into(),
            body: plain(
                &format!(
                    "{controller_label} · #{} · {}",
                    event.build_number,
                    event.path.join(" / ")
                ),
                240,
            ),
            sound,
        }
    }
    pub fn test(sound: bool) -> Self {
        Self {
            title: "Rusty Jenkins Tray".into(),
            body: "This is a test desktop alert.".into(),
            sound,
        }
    }
}
fn plain(text: &str, limit: usize) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '\u{fffe}' | '\u{ffff}') {
                ' '
            } else {
                ch
            }
        })
        .take(limit)
        .collect()
}
pub fn escape_xml(text: &str) -> String {
    plain(text, usize::MAX)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

mod activation;
mod sound;
pub(crate) use sound::portable_wav_path;
pub use sound::{SoundError, SoundKind};
mod worker;
pub use activation::{ActivationHandle, ActivationTicket};
pub use worker::{AlertService, QUEUE_CAPACITY};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Permission {
    Unknown,
    NotDetermined,
    Denied,
    Granted,
}
impl Permission {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Notification permission: unknown",
            Self::NotDetermined => "Notification permission: not requested",
            Self::Denied => "Notification permission: denied",
            Self::Granted => "Notification permission: granted",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AlertError {
    Native,
    Timeout,
    Permission,
    QueueFull,
    Busy,
    Closed,
    Worker,
}
impl std::fmt::Display for AlertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
        Self::Native=>"Desktop alerts are unavailable. Check system notification settings; on macOS run the signed .app bundle.",
        Self::Timeout=>"Notification operation timed out. An OS permission prompt may still be open; check permission again.",
        Self::Permission=>"Desktop alerts need OS permission. Use Allow notifications in Settings and check system notification settings.",
        Self::QueueFull=>"Some desktop alerts or status updates were skipped. Check recent activity.",
        Self::Busy=>"A notification permission operation is already in progress.",
        Self::Closed | Self::Worker=>"Desktop alert delivery stopped. Restart the application to reconnect.",
    })
    }
}
impl std::error::Error for AlertError {}
pub trait AlertBackend: Send {
    fn bind_activation(&mut self, _: ActivationHandle) {}
    fn shutdown(&mut self) -> Result<(), AlertError> {
        Ok(())
    }
    fn permission(&mut self, request: bool) -> Result<Permission, AlertError>;
    fn send(&mut self, message: &AlertMessage) -> Result<(), AlertError>;
    fn play_sound(&mut self, path: &std::path::Path) -> Result<(), SoundError> {
        sound::preview(path)
    }
}

pub mod native;
pub fn toast_xml(message: &AlertMessage) -> String {
    let audio = if message.sound {
        "<audio src=\"ms-winsoundevent:Notification.Default\"/>"
    } else {
        "<audio silent=\"true\"/>"
    };
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual>{audio}</toast>",
        escape_xml(&message.title),
        escape_xml(&message.body)
    )
}
