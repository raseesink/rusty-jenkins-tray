//! Explicit per-user login registration. Construction and polling never register an application.
pub mod native;
mod service;
mod store;
mod target;

pub use service::{Command, Service, Status};
pub use store::{Backend, FileStore, Store};
pub use target::{Platform, Target};
pub const MAX_ENTRY: u64 = 16 * 1024;
pub const LABEL: &str = "org.rustyjenkinstray.login";
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Unsupported,
    Unavailable,
    Storage,
    Conflict,
    Busy,
    Stopped,
    Worker,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
   Self::Unsupported=>"This application or settings path cannot be used for login launch.",
   Self::Unavailable=>"Login launch is unavailable. On macOS, run the installed Rusty Jenkins Tray.app bundle.",
   Self::Storage=>"Unable to read or change login launch. Check system settings and inspect again.",
   Self::Conflict=>"Login launch changed or contains unrecognized content. Check again before changing it.",
   Self::Busy=>"A login launch operation is already in progress.",
   Self::Stopped=>"Login launch management has stopped.",
   Self::Worker=>"Login launch outcome is unknown. Check again before trying to change it.",
  })
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self::Storage
    }
}
