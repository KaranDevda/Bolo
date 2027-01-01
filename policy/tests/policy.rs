use bolo_policy::*;
use std::time::{Duration, Instant};

fn app(id: &str) -> AppRef {
    AppRef { bundle_id: id.into(), name: id.into() }
}
fn notes() -> AppRef {
    app("com.apple.Notes")
}
fn engine() -> PolicyEngine {
    let mut e = PolicyEngine::new();
    e.set_kill_switch(KillSwitch::ActionsEnabled);
    e
}
fn cmd(argv: &[&str]) -> Action {
    Action::RunCommand {
        argv: argv.iter().map(|s| s.to_string()).collect(),
        cwd: "/tmp".into(),
        as_admin: false,
        downloaded: false,
    }
}
fn message(to: &[&str], text: &str) -> Action {
    Action::SendMessage {
        app: app("net.whatsapp.WhatsApp"),
        recipients: to.iter().map(|s| s.to_string()).collect(),
        content: text.into(),
    }
}
fn files(n: usize) -> Action {
    Action::ChangeFiles { changes: (0..n).map(|i| (format!("a{i}"), format!("b{i}"))).collect() }
}
fn pay(amount: &str) -> Action {
    Action::Pay { to: "Test shop".into(), amount: amount.into() }
}
fn ask(e: &mut PolicyEngine, a: &Action, now: Instant) -> ApprovalRequest {
    match e.decide(a.clone(), Level::Free, now) {
        Decision::NeedsApproval(r) => r,
        other => panic!("expected an approval request, got {other:?}"),
    }
}

#[test]
fn every_action_type_has_the_level_the_sop_gives_it() {
    let s = || "x".to_string();
    let table = [
        (Action::OpenApp { app: notes() }, Level::Free),
        (Action::Scroll { app: notes() }, Level::Free),
        (Action::ClickLink { app: notes(), label: s() }, Level::Free),
        (Action::ReadWindow { app: notes() }, Level::Free),
        (Action::DraftText { app: notes(), text: s() }, Level::Free),
        (Action::CreateFile { path: s() }, Level::Free),
        (files(10), Level::Free),
        (files(11), Level::Ask),
        (message(&["A"], "hi"), Level::Ask),
        (message(&["A", "B"], "hi"), Level::Never),
        (message(&[], "hi"), Level::Never),
        (Action::SubmitForm { site: s(), fields: vec![] }, Level::Ask),
        (Action::MoveToTrash { paths: vec![s()] }, Level::Ask),
        (Action::Overwrite { path: s() }, Level::Ask),
        (Action::Share { items: vec![s()], destination: s() }, Level::Ask),
        (Action::Install { what: s(), publisher: s() }, Level::Ask),
        (Action::ChangeSetting { setting: s(), value: s() }, Level::Ask),
        (Action::Unknown { description: s() }, Level::Ask),
        (pay("1"), Level::Click),
        (Action::DeletePermanently { paths: vec![s()] }, Level::Click),
        (Action::ChangeAccountSecurity { description: s() }, Level::Click),
        (Action::HandleSecret { description: s() }, Level::Never),
        (Action::SolveCaptcha { site: s() }, Level::Never),
        (Action::DisableSecurity { what: s() }, Level::Never),
        (Action::ApproveOwnRequest, Level::Never),
    ];
    for (action, level) in table {
        assert_eq!(level_of(&action), level, "{action:?}");
    }
}

#[test]
fn only_exact_read_only_commands_are_free() {
    for free in [&["pwd"][..], &["ls"], &["df", "-h"], &["git", "status"]] {
        assert_eq!(level_of(&cmd(free)), Level::Free, "{free:?}");
    }
    for ask in [
        &["ls", "-la"][..],
        &["ls", "|", "sh"],
        &["ls; rm -rf ~"],
        &["/tmp/ls"],
        &["git", "status", "--porcelain"],
        &["git", "push"],
        &["pwd", ""],
        &["PWD"],
        &[],
    ] {
        assert_eq!(level_of(&cmd(ask)), Level::Ask, "{ask:?}");
    }
}

#[test]
fn administrator_and_downloaded_commands_need_a_click_even_if_unlabelled() {
    for click in [&["sudo", "ls"][..], &["/usr/bin/sudo", "pwd"], &["osascript", "-e", "x"]] {
        assert_eq!(level_of(&cmd(click)), Level::Click, "{click:?}");
    }
    let flagged = |as_admin, downloaded| Action::RunCommand {
        argv: vec!["ls".into()],
        cwd: "/".into(),
        as_admin,
        downloaded,
    };
    assert_eq!(level_of(&flagged(true, false)), Level::Click);
    assert_eq!(level_of(&flagged(false, true)), Level::Click);
}

#[test]
fn nothing_runs_until_the_kill_switch_is_known_to_be_off() {
    let open = Action::OpenApp { app: notes() };
    let now = Instant::now();
    let mut e = PolicyEngine::new();
    assert!(matches!(
        e.decide(open.clone(), Level::Free, now),
        Decision::Block(BlockReason::KillSwitchUnknown)
    ));
    e.set_kill_switch(KillSwitch::ActionsDisabled);
    assert!(matches!(
        e.decide(open.clone(), Level::Free, now),
        Decision::Block(BlockReason::ActionsDisabled)
    ));
    e.set_kill_switch(KillSwitch::ActionsEnabled);
    assert!(matches!(e.decide(open, Level::Free, now), Decision::Allow(_)));
}

#[test]
fn password_managers_and_user_blocked_apps_are_blocked_in_any_case() {
    let mut e = engine();
    e.block_app("com.Example.Bank");
    for id in ["com.apple.Passwords", "COM.1PASSWORD.1PASSWORD", "com.example.bank"] {
        let d = e.decide(Action::OpenApp { app: app(id) }, Level::Free, Instant::now());
        assert!(matches!(d, Decision::Block(BlockReason::BlockedApp(_))), "{id}");
    }
}

#[test]
fn an_adapter_can_raise_a_level_but_not_lower_it() {
    let now = Instant::now();
    let mut e = engine();
    let open = Action::OpenApp { app: notes() };
    assert!(matches!(e.decide(open.clone(), Level::Ask, now), Decision::NeedsApproval(_)));
    assert!(matches!(e.decide(open, Level::Never, now), Decision::Block(_)));
    assert!(matches!(e.decide(pay("1"), Level::Free, now), Decision::NeedsApproval(_)));
}

#[test]
fn an_approval_works_once() {
    let now = Instant::now();
    let mut e = engine();
    let a = message(&["Test Contact A"], "late");
    let r = ask(&mut e, &a, now);
    let auth = e.approve(&r.id, &a, ApprovalSource::Voice, now).unwrap();
    assert_eq!(auth.redeem(now).unwrap(), a);
    assert_eq!(
        e.approve(&r.id, &a, ApprovalSource::Voice, now).unwrap_err(),
        ApprovalError::NotFound
    );
}

#[test]
fn any_change_to_the_action_voids_the_approval() {
    let now = Instant::now();
    for changed in [
        message(&["Test Contact B"], "late"),
        message(&["Test Contact A"], "late "),
        message(&["Test Contact A", "Test Contact B"], "late"),
    ] {
        let mut e = engine();
        let a = message(&["Test Contact A"], "late");
        let r = ask(&mut e, &a, now);
        assert_eq!(
            e.approve(&r.id, &changed, ApprovalSource::Click, now).unwrap_err(),
            ApprovalError::ActionChanged
        );
        // The attempt also spent the original.
        assert_eq!(
            e.approve(&r.id, &a, ApprovalSource::Click, now).unwrap_err(),
            ApprovalError::NotFound
        );
    }
}

#[test]
fn approvals_and_authorizations_expire_at_sixty_seconds() {
    let t0 = Instant::now();
    let a = message(&["A"], "hi");
    let mut e = engine();
    let r = ask(&mut e, &a, t0);
    assert_eq!(r.expires_at, t0 + Duration::from_secs(60));
    let err = e.approve(&r.id, &a, ApprovalSource::Click, t0 + Duration::from_secs(60));
    assert_eq!(err.unwrap_err(), ApprovalError::Expired);

    let r = ask(&mut e, &a, t0);
    let auth = e.approve(&r.id, &a, ApprovalSource::Click, t0 + Duration::from_secs(59)).unwrap();
    assert_eq!(auth.redeem(t0 + Duration::from_secs(119)).unwrap_err(), ApprovalError::Expired);
}

#[test]
fn voice_cannot_approve_a_click_only_action_but_a_click_still_can() {
    let now = Instant::now();
    let mut e = engine();
    let r = ask(&mut e, &pay("₹499"), now);
    assert_eq!(r.level, Level::Click);
    assert_eq!(
        e.approve(&r.id, &pay("₹499"), ApprovalSource::Voice, now).unwrap_err(),
        ApprovalError::ClickRequired
    );
    assert!(e.approve(&r.id, &pay("₹499"), ApprovalSource::Click, now).is_ok());
}

#[test]
fn stop_decline_and_kill_switch_withdraw_pending_approvals() {
    let now = Instant::now();
    let a = message(&["A"], "hi");
    for withdraw in [
        (|e, _| e.cancel_all()) as fn(&mut PolicyEngine, &str),
        |e, id| e.decline(id),
        |e, _| {
            e.set_kill_switch(KillSwitch::ActionsDisabled);
            e.set_kill_switch(KillSwitch::ActionsEnabled);
        },
    ] {
        let mut e = engine();
        let r = ask(&mut e, &a, now);
        withdraw(&mut e, &r.id);
        assert!(e.approve(&r.id, &a, ApprovalSource::Click, now).is_err());
    }
}

#[test]
fn the_card_shows_every_detail_that_matters() {
    let text = message(&["Priya Sharma"], "Reaching at 6").describe();
    assert!(text.contains("Priya Sharma") && text.contains("Reaching at 6"));
    assert!(pay("₹499").describe().contains("₹499"));
    assert!(cmd(&["rm", "a b"]).describe().contains("\"a b\""));
}
