use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SessionState {
    Idle,
    Listening,
    Transcribing,
    Thinking,
    Speaking,
    Acting,
    NeedsApproval,
    Paused,
    Problem,
}

impl SessionState {
    pub const ALL: [Self; 9] = [
        Self::Idle,
        Self::Listening,
        Self::Transcribing,
        Self::Thinking,
        Self::Speaking,
        Self::Acting,
        Self::NeedsApproval,
        Self::Paused,
        Self::Problem,
    ];

    /// The table in docs/SYSTEM_ARCHITECTURE.md.
    pub fn can_become(self, next: Self) -> bool {
        use SessionState::*;
        match next {
            // Stop and failure are reachable from anywhere. Talking always starts a new turn.
            Idle | Problem | Listening => true,
            Transcribing => self == Listening,
            // From Idle when the request was typed, so there was nothing to transcribe.
            Thinking => matches!(self, Transcribing | Idle),
            Acting => matches!(self, Thinking | NeedsApproval | Paused),
            NeedsApproval => self == Thinking,
            Paused => self == Acting,
            Speaking => matches!(self, Thinking | Acting | NeedsApproval),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SessionState::{self, *};

    #[test]
    fn acting_is_only_reachable_through_a_decision() {
        for from in SessionState::ALL {
            let expected = matches!(from, Thinking | NeedsApproval | Paused);
            assert_eq!(from.can_become(Acting), expected, "{from:?}");
        }
    }

    #[test]
    fn stop_failure_and_talking_work_from_every_state() {
        for from in SessionState::ALL {
            assert!([Idle, Problem, Listening].iter().all(|&to| from.can_become(to)), "{from:?}");
        }
    }

    #[test]
    fn speech_follows_a_result_never_a_half_heard_turn() {
        assert!(!Listening.can_become(Speaking));
        assert!(!Transcribing.can_become(Speaking));
        assert!(!Idle.can_become(Speaking));
    }
}
