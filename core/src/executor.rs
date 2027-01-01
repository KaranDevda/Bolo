//! Carries out one authorized action and checks the result. It accepts nothing but an
//! [`Authorization`], and it never decides what is allowed.

use crate::stop::{Epoch, StopController};
use bolo_platform::{AppStatus, Platform};
use bolo_policy::{Action, Authorization};
use std::sync::Arc;
use std::time::{Duration, Instant};

const VERIFY_FOR: Duration = Duration::from_secs(8);
const VERIFY_EVERY: Duration = Duration::from_millis(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Running and in front.
    Opened,
    /// Running, but another app is in front.
    Behind,
    /// The system accepted the request, but the app was never seen running.
    NotConfirmed,
    Failed,
    /// Stopped. Nothing more was done.
    Stopped,
}

/// `launched` is called once the system has accepted the request, before checking the result.
pub async fn run(
    platform: Arc<dyn Platform>,
    authorization: Authorization,
    stop: StopController,
    epoch: Epoch,
    launched: impl FnOnce(),
) -> Outcome {
    let (p, s) = (platform.clone(), stop.clone());
    let opened = tokio::task::spawn_blocking(move || {
        let Ok(action) = authorization.redeem(Instant::now()) else { return Err(Outcome::Failed) };
        let Action::OpenApp { app } = action else { return Err(Outcome::Failed) };
        // The last thing before acting.
        if !s.is_current(epoch) {
            return Err(Outcome::Stopped);
        }
        p.open_app(&app).map(|()| app).map_err(|_| Outcome::Failed)
    })
    .await
    .unwrap_or(Err(Outcome::Failed));
    let app = match opened {
        Ok(app) => app,
        Err(outcome) => return outcome,
    };
    launched();

    let deadline = tokio::time::Instant::now() + VERIFY_FOR;
    let mut best = Outcome::NotConfirmed;
    loop {
        if !stop.is_current(epoch) {
            return Outcome::Stopped;
        }
        let (p, a) = (platform.clone(), app.clone());
        let status = tokio::task::spawn_blocking(move || p.app_status(&a)).await;
        best = match status {
            Ok(Ok(AppStatus::Frontmost)) => return Outcome::Opened,
            Ok(Ok(AppStatus::Running)) => Outcome::Behind,
            // Reports what was seen last, so an app that started and quit is not called running.
            Ok(Ok(AppStatus::NotRunning)) => Outcome::NotConfirmed,
            _ => best,
        };
        if tokio::time::Instant::now() >= deadline {
            return best;
        }
        tokio::time::sleep(VERIFY_EVERY).await;
    }
}
