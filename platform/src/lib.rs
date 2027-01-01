//! Operating-system calls behind one trait. Nothing here decides whether an action is allowed.

use bolo_policy::AppRef;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{MacOs as Native, app_icon_png, copy_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppStatus {
    NotRunning,
    Running,
    Frontmost,
}

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("the system would not open this app")]
    OpenFailed,
    #[error("the clipboard would not take the text")]
    CopyFailed,
    #[error("not a valid app identifier")]
    BadIdentifier,
    #[error("could not run a system tool: {0}")]
    Tool(#[from] std::io::Error),
}

/// Calls block; run them off the async threads.
pub trait Platform: Send + Sync + 'static {
    fn installed_apps(&self) -> Vec<AppRef>;
    fn open_app(&self, app: &AppRef) -> Result<(), PlatformError>;
    fn app_status(&self, app: &AppRef) -> Result<AppStatus, PlatformError>;
}
