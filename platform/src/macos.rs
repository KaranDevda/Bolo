use crate::{AppStatus, Platform, PlatformError};
use bolo_policy::AppRef;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const OPEN: &str = "/usr/bin/open";
const APP_INFO: &str = "/usr/bin/lsappinfo";

pub struct MacOs;

impl Platform for MacOs {
    fn installed_apps(&self) -> Vec<AppRef> {
        let mut folders = vec![
            PathBuf::from("/Applications"),
            "/Applications/Utilities".into(),
            "/System/Applications".into(),
            "/System/Applications/Utilities".into(),
            // Safari lives on its own volume on current systems.
            "/System/Cryptexes/App/System/Applications".into(),
        ];
        if let Some(home) = std::env::var_os("HOME") {
            folders.push(Path::new(&home).join("Applications"));
        }
        let mut found = BTreeMap::new();
        let bundles = folders
            .iter()
            .filter_map(|f| std::fs::read_dir(f).ok())
            .flatten()
            .filter_map(|e| Some(e.ok()?.path()))
            .chain([PathBuf::from("/System/Library/CoreServices/Finder.app")]);
        for app in bundles.filter_map(|p| read_bundle(&p)) {
            found.entry(app.bundle_id.clone()).or_insert(app);
        }
        found.into_values().collect()
    }

    fn open_app(&self, app: &AppRef) -> Result<(), PlatformError> {
        check_id(&app.bundle_id)?;
        let status = Command::new(OPEN)
            .args(["-b", &app.bundle_id])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        if status.success() { Ok(()) } else { Err(PlatformError::OpenFailed) }
    }

    fn app_status(&self, app: &AppRef) -> Result<AppStatus, PlatformError> {
        check_id(&app.bundle_id)?;
        let front = ask(&["front"])?;
        let front_id = ask(&["info", "-only", "bundleid", front.trim()])?;
        if quoted_value(&front_id).is_some_and(|id| id.eq_ignore_ascii_case(&app.bundle_id)) {
            return Ok(AppStatus::Frontmost);
        }
        let running = ask(&["find", &format!("bundleid={}", app.bundle_id)])?;
        Ok(if running.contains("ASN:") { AppStatus::Running } else { AppStatus::NotRunning })
    }
}

fn ask(args: &[&str]) -> Result<String, PlatformError> {
    let out = Command::new(APP_INFO).args(args).stdin(Stdio::null()).output()?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Reads `value` out of `"CFBundleIdentifier"="value"`.
fn quoted_value(line: &str) -> Option<&str> {
    line.split_once('=')?.1.trim().strip_prefix('"')?.strip_suffix('"')
}

fn check_id(id: &str) -> Result<(), PlatformError> {
    let ok = !id.is_empty()
        && !id.starts_with('-')
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if ok { Ok(()) } else { Err(PlatformError::BadIdentifier) }
}

fn read_bundle(path: &Path) -> Option<AppRef> {
    if path.extension()? != "app" {
        return None;
    }
    let info = plist::Value::from_file(path.join("Contents/Info.plist")).ok()?;
    let bundle_id = info.as_dictionary()?.get("CFBundleIdentifier")?.as_string()?.to_owned();
    check_id(&bundle_id).ok()?;
    Some(AppRef { bundle_id, name: path.file_stem()?.to_str()?.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_finder_and_safari_on_a_real_mac() {
        let apps = MacOs.installed_apps();
        for id in ["com.apple.finder", "com.apple.Safari"] {
            assert!(apps.iter().any(|a| a.bundle_id == id), "{id} missing");
        }
    }

    #[test]
    fn identifiers_that_could_be_options_or_queries_are_refused() {
        for bad in ["", "-a", "com.x y", "a=b", "a;b", "$(x)", "a/b"] {
            assert!(check_id(bad).is_err(), "{bad}");
        }
        assert!(check_id("com.apple.finder").is_ok());
    }

    #[test]
    fn finder_is_running_and_a_made_up_app_is_not() {
        let app = |id: &str| AppRef { bundle_id: id.into(), name: id.into() };
        assert_ne!(MacOs.app_status(&app("com.apple.finder")).unwrap(), AppStatus::NotRunning);
        assert_eq!(MacOs.app_status(&app("dev.none.such")).unwrap(), AppStatus::NotRunning);
        assert!(matches!(MacOs.open_app(&app("dev.none.such")), Err(PlatformError::OpenFailed)));
    }
}
