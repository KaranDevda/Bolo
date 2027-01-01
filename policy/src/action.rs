use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// An application, identified by what the OS calls it rather than by its display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRef {
    pub bundle_id: String,
    pub name: String,
}

/// Everything the agent can ever propose. Anything else arrives as `Unknown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    OpenApp { app: AppRef },
    Scroll { app: AppRef },
    ClickLink { app: AppRef, label: String },
    ReadWindow { app: AppRef },
    DraftText { app: AppRef, text: String },
    CreateFile { path: String },
    RunCommand { argv: Vec<String>, cwd: String, as_admin: bool, downloaded: bool },

    SendMessage { app: AppRef, recipients: Vec<String>, content: String },
    SubmitForm { site: String, fields: Vec<(String, String)> },
    MoveToTrash { paths: Vec<String> },
    Overwrite { path: String },
    ChangeFiles { changes: Vec<(String, String)> },
    Share { items: Vec<String>, destination: String },
    Install { what: String, publisher: String },
    ChangeSetting { setting: String, value: String },

    Pay { to: String, amount: String },
    DeletePermanently { paths: Vec<String> },
    ChangeAccountSecurity { description: String },

    HandleSecret { description: String },
    SolveCaptcha { site: String },
    DisableSecurity { what: String },
    ApproveOwnRequest,

    Unknown { description: String },
}

impl Action {
    /// Covers every field, so changing any detail produces a different action.
    pub fn fingerprint(&self) -> [u8; 32] {
        let canonical = serde_json::to_vec(self).expect("actions contain only serialisable data");
        Sha256::digest(&canonical).into()
    }

    pub fn app(&self) -> Option<&AppRef> {
        match self {
            Action::OpenApp { app }
            | Action::Scroll { app }
            | Action::ClickLink { app, .. }
            | Action::ReadWindow { app }
            | Action::DraftText { app, .. }
            | Action::SendMessage { app, .. } => Some(app),
            _ => None,
        }
    }

    /// The exact action in words, for approval cards and logs the user reads.
    pub fn describe(&self) -> String {
        match self {
            Action::OpenApp { app } => format!("Open {}", app.name),
            Action::Scroll { app } => format!("Scroll in {}", app.name),
            Action::ClickLink { app, label } => format!("Click \"{label}\" in {}", app.name),
            Action::ReadWindow { app } => format!("Read the {} window", app.name),
            Action::DraftText { app, text } => format!("Draft in {}: \"{text}\"", app.name),
            Action::CreateFile { path } => format!("Create {path}"),
            Action::RunCommand { argv, cwd, as_admin, .. } => {
                let admin = if *as_admin { " as administrator" } else { "" };
                // Debug-quote each argument so that spaces and control characters stay visible.
                let command = argv.iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(" ");
                format!("Run{admin} in {cwd}: {command}")
            }
            Action::SendMessage { app, recipients, content } => {
                format!("Send to {} in {}: \"{content}\"", recipients.join(", "), app.name)
            }
            Action::SubmitForm { site, fields } => {
                let fields =
                    fields.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("; ");
                format!("Submit to {site}: {fields}")
            }
            Action::MoveToTrash { paths } => format!("Move to Trash: {}", paths.join(", ")),
            Action::Overwrite { path } => format!("Replace {path}"),
            Action::ChangeFiles { changes } => {
                let list = changes
                    .iter()
                    .map(|(from, to)| format!("{from} → {to}"))
                    .collect::<Vec<_>>()
                    .join("; ");
                format!("Change {} files: {list}", changes.len())
            }
            Action::Share { items, destination } => {
                format!("Share {} with {destination}", items.join(", "))
            }
            Action::Install { what, publisher } => format!("Install {what} by {publisher}"),
            Action::ChangeSetting { setting, value } => format!("Set {setting} to {value}"),
            Action::Pay { to, amount } => format!("Pay {amount} to {to}"),
            Action::DeletePermanently { paths } => {
                format!("Delete forever: {}", paths.join(", "))
            }
            Action::ChangeAccountSecurity { description } => {
                format!("Change account security: {description}")
            }
            Action::HandleSecret { description } => format!("Handle a secret: {description}"),
            Action::SolveCaptcha { site } => format!("Solve a CAPTCHA on {site}"),
            Action::DisableSecurity { what } => format!("Turn off {what}"),
            Action::ApproveOwnRequest => "Approve its own request".into(),
            Action::Unknown { description } => format!("Unrecognised action: {description}"),
        }
    }
}
