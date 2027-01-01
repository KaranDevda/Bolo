//! Decides what the agent may do. Deterministic, offline, and free of I/O.
//!
//! The only way to obtain an [`Authorization`] is through [`PolicyEngine`], and the executor
//! accepts nothing else.

mod action;
mod approval;

pub use action::{Action, AppRef};
pub use approval::{
    APPROVAL_LIFETIME, ApprovalError, ApprovalRequest, ApprovalSource, Authorization,
};

use std::collections::BTreeSet;
use std::time::Instant;

/// Changing more files than this at once needs approval.
pub const FREE_FILE_CHANGE_LIMIT: usize = 10;

/// Commands that run without asking. The whole argument list must match exactly.
const READ_ONLY_COMMANDS: &[&[&str]] = &[&["pwd"], &["ls"], &["df", "-h"], &["git", "status"]];

/// Password managers and credential stores. Users can add to this list, not remove from it.
const ALWAYS_BLOCKED_APPS: &[&str] = &[
    "com.apple.passwords",
    "com.apple.keychainaccess",
    "com.1password.1password",
    "com.agilebits.onepassword7",
    "com.bitwarden.desktop",
    "com.lastpass.lastpassmacdesktop",
    "com.dashlane.dashlanephonefinal",
    "org.keepassxc.keepassxc",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Free,
    Ask,
    Click,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KillSwitch {
    ActionsEnabled,
    ActionsDisabled,
    /// Not checked yet, or the check failed. Treated as disabled.
    #[default]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockReason {
    ActionsDisabled,
    KillSwitchUnknown,
    BlockedApp(String),
    NotAllowed,
}

#[derive(Debug)]
pub enum Decision {
    Allow(Authorization),
    NeedsApproval(ApprovalRequest),
    Block(BlockReason),
}

#[derive(Debug, Default)]
pub struct PolicyEngine {
    kill_switch: KillSwitch,
    user_blocked_apps: BTreeSet<String>,
    approvals: approval::ApprovalStore,
}

impl PolicyEngine {
    /// Starts with the kill switch unknown, so nothing runs until it has been checked.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_kill_switch(&mut self, state: KillSwitch) {
        self.kill_switch = state;
        if state != KillSwitch::ActionsEnabled {
            self.approvals.clear();
        }
    }

    pub fn block_app(&mut self, bundle_id: &str) {
        self.user_blocked_apps.insert(bundle_id.to_lowercase());
    }

    /// Replaces the user's own list. The built-in list cannot be shortened.
    pub fn set_blocked_apps<'a>(&mut self, bundle_ids: impl IntoIterator<Item = &'a str>) {
        self.user_blocked_apps = bundle_ids.into_iter().map(str::to_lowercase).collect();
    }

    /// Decides on one proposed action. An adapter may pass a stricter `minimum` level; a laxer one
    /// has no effect.
    pub fn decide(&mut self, action: Action, minimum: Level, now: Instant) -> Decision {
        if let Some(reason) = self.blocked(&action) {
            return Decision::Block(reason);
        }
        match level_of(&action).max(minimum) {
            Level::Free => Decision::Allow(Authorization::mint(action, now)),
            level @ (Level::Ask | Level::Click) => {
                Decision::NeedsApproval(self.approvals.request(action, level, now))
            }
            Level::Never => Decision::Block(BlockReason::NotAllowed),
        }
    }

    /// Turns the user's yes into a single authorization for `action`, which must be the action
    /// that was shown.
    pub fn approve(
        &mut self,
        id: &str,
        action: &Action,
        source: ApprovalSource,
        now: Instant,
    ) -> Result<Authorization, ApprovalError> {
        if self.blocked(action).is_some() {
            self.approvals.cancel(id);
            return Err(ApprovalError::NowBlocked);
        }
        self.approvals.approve(id, action, source, now)
    }

    pub fn decline(&mut self, id: &str) {
        self.approvals.cancel(id);
    }

    /// Stop: every outstanding approval is withdrawn.
    pub fn cancel_all(&mut self) {
        self.approvals.clear();
    }

    fn blocked(&self, action: &Action) -> Option<BlockReason> {
        match self.kill_switch {
            KillSwitch::ActionsEnabled => {}
            KillSwitch::ActionsDisabled => return Some(BlockReason::ActionsDisabled),
            KillSwitch::Unknown => return Some(BlockReason::KillSwitchUnknown),
        }
        let app = action.app()?;
        let id = app.bundle_id.to_lowercase();
        (ALWAYS_BLOCKED_APPS.contains(&id.as_str()) || self.user_blocked_apps.contains(&id))
            .then(|| BlockReason::BlockedApp(app.name.clone()))
    }
}

/// The level for an action, from its type and content alone.
pub fn level_of(action: &Action) -> Level {
    match action {
        Action::OpenApp { .. }
        | Action::Scroll { .. }
        | Action::ClickLink { .. }
        | Action::ReadWindow { .. }
        | Action::DraftText { .. }
        | Action::CreateFile { .. } => Level::Free,

        Action::RunCommand { argv, as_admin, downloaded, .. } => {
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            if *as_admin || *downloaded || is_privilege_tool(&argv) {
                Level::Click
            } else if READ_ONLY_COMMANDS.contains(&argv.as_slice()) {
                Level::Free
            } else {
                Level::Ask
            }
        }

        Action::SendMessage { recipients, .. } if recipients.len() != 1 => Level::Never,
        Action::ChangeFiles { changes } if changes.len() <= FREE_FILE_CHANGE_LIMIT => Level::Free,

        Action::SendMessage { .. }
        | Action::SubmitForm { .. }
        | Action::MoveToTrash { .. }
        | Action::Overwrite { .. }
        | Action::ChangeFiles { .. }
        | Action::Share { .. }
        | Action::Install { .. }
        | Action::ChangeSetting { .. }
        | Action::Unknown { .. } => Level::Ask,

        Action::Pay { .. }
        | Action::DeletePermanently { .. }
        | Action::ChangeAccountSecurity { .. } => Level::Click,

        Action::HandleSecret { .. }
        | Action::SolveCaptcha { .. }
        | Action::DisableSecurity { .. }
        | Action::ApproveOwnRequest => Level::Never,
    }
}

/// A caller might forget to set `as_admin`, so the program name is checked too.
fn is_privilege_tool(argv: &[&str]) -> bool {
    let program = argv.first().map(|p| p.rsplit('/').next().unwrap_or(p));
    matches!(program, Some("sudo" | "su" | "doas" | "osascript" | "security" | "csrutil" | "spctl"))
}
