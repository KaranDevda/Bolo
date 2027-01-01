use crate::{Action, Level};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const APPROVAL_LIFETIME: Duration = Duration::from_secs(60);

/// Where a yes came from. There is deliberately no variant for the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalSource {
    Voice,
    Click,
}

/// What the approval card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    pub id: String,
    pub action: Action,
    pub level: Level,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ApprovalError {
    #[error("no such approval, or it was already used")]
    NotFound,
    #[error("the approval expired")]
    Expired,
    #[error("the action changed after it was shown")]
    ActionChanged,
    #[error("this action needs a click")]
    ClickRequired,
    #[error("the action is now blocked")]
    NowBlocked,
}

/// Permission to perform one action once. It cannot be copied or built outside this crate, and
/// running it consumes it.
#[derive(Debug)]
pub struct Authorization {
    action: Action,
    expires_at: Instant,
}

impl Authorization {
    pub(crate) fn mint(action: Action, now: Instant) -> Self {
        Self { action, expires_at: now + APPROVAL_LIFETIME }
    }

    /// Spends the authorization, returning the action if it is still in time.
    pub fn redeem(self, now: Instant) -> Result<Action, ApprovalError> {
        if now < self.expires_at { Ok(self.action) } else { Err(ApprovalError::Expired) }
    }
}

struct Pending {
    fingerprint: [u8; 32],
    level: Level,
    expires_at: Instant,
}

#[derive(Default)]
pub(crate) struct ApprovalStore {
    pending: HashMap<String, Pending>,
}

impl std::fmt::Debug for ApprovalStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ApprovalStore({} pending)", self.pending.len())
    }
}

impl ApprovalStore {
    pub(crate) fn request(
        &mut self,
        action: Action,
        level: Level,
        now: Instant,
    ) -> ApprovalRequest {
        self.pending.retain(|_, p| now < p.expires_at);
        let id = uuid::Uuid::new_v4().to_string();
        let expires_at = now + APPROVAL_LIFETIME;
        self.pending
            .insert(id.clone(), Pending { fingerprint: action.fingerprint(), level, expires_at });
        ApprovalRequest { id, action, level, expires_at }
    }

    pub(crate) fn approve(
        &mut self,
        id: &str,
        action: &Action,
        source: ApprovalSource,
        now: Instant,
    ) -> Result<Authorization, ApprovalError> {
        let pending = self.pending.get(id).ok_or(ApprovalError::NotFound)?;
        // A spoken yes to a click-only action leaves the card open so the user can still click.
        if pending.level == Level::Click && source != ApprovalSource::Click {
            return Err(ApprovalError::ClickRequired);
        }
        let pending = self.pending.remove(id).expect("looked up above");
        if now >= pending.expires_at {
            return Err(ApprovalError::Expired);
        }
        if pending.fingerprint != action.fingerprint() {
            return Err(ApprovalError::ActionChanged);
        }
        Ok(Authorization::mint(action.clone(), now))
    }

    pub(crate) fn cancel(&mut self, id: &str) {
        self.pending.remove(id);
    }

    pub(crate) fn clear(&mut self) {
        self.pending.clear();
    }
}
