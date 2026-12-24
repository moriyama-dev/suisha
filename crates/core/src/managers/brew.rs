//! Homebrew formulae and casks.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::text::lines;
use crate::model::{ManagerId, Package};

/// `brew list --formula --versions` / `brew list --cask --versions`:
/// `name 1.2.3 1.2.4`
pub fn parse_versions(out: &str) -> HashMap<String, String> {
    lines(out)
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            let name = words.next()?.to_string();
            let version = words.last().unwrap_or("").to_string();
            Some((name, version))
        })
        .collect()
}

/// Formulae installed on request (`brew leaves --installed-on-request`),
/// with versions from `brew list --formula --versions`.
pub fn formulae_from(leaves: &str, versions: &str) -> Vec<Package> {
    let versions = parse_versions(versions);
    let mut list: Vec<Package> = lines(leaves)
        .map(|l| l.trim())
        .map(|full| {
            // Tapped formulae are printed as "user/tap/name".
            let short = full.rsplit('/').next().unwrap_or(full);
            let mut p = Package::new(ManagerId::Brew, full);
            p.name = short.to_string();
            p.version = versions.get(short).cloned().unwrap_or_default();
            p
        })
        .collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

pub fn casks_from(versions: &str) -> Vec<Package> {
    let mut list: Vec<Package> = parse_versions(versions)
        .into_iter()
        .map(|(name, version)| {
            let mut p = Package::new(ManagerId::BrewCask, name);
            p.version = version;
            p
        })
        .collect();
    list.sort_by(|a, b| a.id.cmp(&b.id));
    list
}

fn version_text(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str())
            .next_back()
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

/// `brew outdated --json=v2`
pub fn parse_outdated(out: &str) -> Vec<Package> {
    let Ok(json) = serde_json::from_str::<Value>(out) else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for (key, manager) in [
        ("formulae", ManagerId::Brew),
        ("casks", ManagerId::BrewCask),
    ] {
        let Some(items) = json.get(key).and_then(|v| v.as_array()) else {
            continue;
        };
        for item in items {
            let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let mut p = Package::new(manager, name);
            p.version = version_text(item.get("installed_versions"));
            p.new_version = version_text(item.get("current_version"));
            list.push(p);
        }
    }
    list
}

/// `brew search --formula <q>` / `brew search --cask <q>`: one name per line.
/// Installed entries carry a check mark.
pub fn parse_search(out: &str, manager: ManagerId) -> Vec<Package> {
    lines(out)
        .map(|l| l.trim().trim_end_matches('✔').trim())
        .filter(|l| !l.starts_with("==>") && !l.contains(' '))
        .filter(|l| !l.is_empty())
        .map(|name| Package::new(manager, name))
        .collect()
}

/// How a cask puts its app on the Mac, as far as upgrading it is concerned.
#[derive(Debug, Clone, PartialEq)]
pub struct CaskInstall {
    pub token: String,
    /// Where its apps are (`/Applications/Name.app`).
    pub apps: Vec<PathBuf>,
    /// It runs an installer package, which always needs an administrator.
    pub pkg: bool,
}

const APP_DIR: &str = "/Applications";

fn app_path(artifact: &Value) -> Option<PathBuf> {
    let names = artifact.get("app")?.as_array()?;
    // Newer Homebrew gives the full path; older versions give the target
    // name inside the list, or only the name of the app in the download.
    let target = artifact
        .get("target")
        .and_then(Value::as_str)
        .or_else(|| {
            names
                .iter()
                .find_map(|n| n.get("target").and_then(Value::as_str))
        })
        .or_else(|| names.iter().find_map(Value::as_str))?;
    let path = Path::new(target);
    Some(if path.is_absolute() {
        path.to_path_buf()
    } else {
        Path::new(APP_DIR).join(path.file_name()?)
    })
}

/// `brew info --cask --json=v2 <casks>`
pub fn parse_cask_installs(out: &str) -> Vec<CaskInstall> {
    let Ok(json) = serde_json::from_str::<Value>(out) else {
        return Vec::new();
    };
    let Some(casks) = json.get("casks").and_then(Value::as_array) else {
        return Vec::new();
    };
    casks
        .iter()
        .filter_map(|cask| {
            let token = cask.get("token").and_then(Value::as_str)?.to_string();
            let artifacts = cask.get("artifacts").and_then(Value::as_array);
            let artifacts = artifacts.map(Vec::as_slice).unwrap_or_default();
            Some(CaskInstall {
                token,
                apps: artifacts.iter().filter_map(app_path).collect(),
                pkg: artifacts.iter().any(|a| a.get("pkg").is_some()),
            })
        })
        .collect()
}

/// Whether upgrading this cask asks for an administrator password. Homebrew
/// uses `sudo` for installer packages, and for an app in `/Applications`
/// that belongs to another user (often root).
pub fn needs_password(
    cask: &CaskInstall,
    uid: u32,
    owner_of: &dyn Fn(&Path) -> Option<u32>,
) -> bool {
    cask.pkg
        || cask
            .apps
            .iter()
            .any(|app| owner_of(app).is_some_and(|owner| owner != uid))
}

/// Whether this cask's app is the App Store's copy: it belongs to root and
/// carries an App Store receipt. Homebrew still lists the cask as outdated,
/// and upgrading it replaces that copy with Homebrew's. macOS allows that
/// only with an administrator password and the App Management permission,
/// so the window says so before the upgrade is tried.
pub fn app_store_copy(
    cask: &CaskInstall,
    uid: u32,
    owner_of: &dyn Fn(&Path) -> Option<u32>,
    has_receipt: &dyn Fn(&Path) -> bool,
) -> bool {
    cask.apps
        .iter()
        .any(|app| owner_of(app).is_some_and(|owner| owner != uid) && has_receipt(app))
}

/// Where the App Store leaves its receipt inside an app.
pub fn receipt_path(app: &Path) -> PathBuf {
    app.join("Contents/_MASReceipt/receipt")
}

/// A known reason in the output of a failed `brew` command, as a short word
/// the window and the history can explain.
pub fn failure_hint(output: &str) -> &'static str {
    if output.contains("does not have App Management permissions") {
        // macOS did not let Suisha change another app.
        "app-management"
    } else if output.contains("sudo: a terminal is required to read the password")
        || output.contains("sudo: a password is required")
    {
        // Nobody was there to type the administrator password.
        "needs-password"
    } else if output.contains("Could not resolve host") || output.contains("Resolving timed out") {
        // No network, as on a laptop that woke up only to run the timer.
        "offline"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cask_installs() {
        // From Homebrew 7.0: the app's full path is in "target".
        let out = r#"{"formulae":[],"casks":[
          {"token":"whatsapp","artifacts":[{"app":["WhatsApp.app"],"target":"/Applications/WhatsApp.app"},{"zap":[{"trash":["~/Library/Caches/WhatsApp"]}]}]},
          {"token":"zoom","artifacts":[{"pkg":["zoomusInstallerFull.pkg"]},{"postflight_steps":[{"steps":[]}]}]},
          {"token":"older","artifacts":[{"app":["Download Name.app",{"target":"Older.app"}]},{"app":["Plain.app"]}]}]}"#;
        let list = parse_cask_installs(out);
        assert_eq!(list.len(), 3);
        assert_eq!(
            list[0].apps,
            vec![PathBuf::from("/Applications/WhatsApp.app")]
        );
        assert!(!list[0].pkg);
        assert!(list[1].pkg && list[1].apps.is_empty());
        assert_eq!(
            list[2].apps,
            vec![
                PathBuf::from("/Applications/Older.app"),
                PathBuf::from("/Applications/Plain.app")
            ]
        );
        assert!(parse_cask_installs("not json").is_empty());
    }

    #[test]
    fn password_is_needed_for_packages_and_other_owners() {
        let owner = |p: &Path| match p.to_str() {
            Some("/Applications/Root.app") => Some(0),
            Some("/Applications/Mine.app") => Some(501),
            _ => None,
        };
        let cask = |app: &str, pkg: bool| CaskInstall {
            token: "x".into(),
            apps: vec![PathBuf::from(app)],
            pkg,
        };
        assert!(needs_password(
            &cask("/Applications/Root.app", false),
            501,
            &owner
        ));
        assert!(!needs_password(
            &cask("/Applications/Mine.app", false),
            501,
            &owner
        ));
        // Not installed there (or a link): Homebrew just moves the new app in.
        assert!(!needs_password(
            &cask("/Applications/Gone.app", false),
            501,
            &owner
        ));
        assert!(needs_password(
            &cask("/Applications/Mine.app", true),
            501,
            &owner
        ));
    }

    #[test]
    fn app_store_copies_are_told_apart() {
        let cask = |app: &str| CaskInstall {
            token: "x".into(),
            apps: vec![PathBuf::from(app)],
            pkg: false,
        };
        let owner = |p: &Path| {
            if p.ends_with("Missing.app") {
                None
            } else if p.ends_with("Mine.app") {
                Some(501)
            } else {
                Some(0)
            }
        };
        let receipt = |p: &Path| !p.ends_with("RootOnly.app");
        // Root's, with a receipt: the App Store's copy.
        assert!(app_store_copy(
            &cask("/Applications/WhatsApp.app"),
            501,
            &owner,
            &receipt
        ));
        // Root's without a receipt (an installer put it there): Homebrew's.
        assert!(!app_store_copy(
            &cask("/Applications/RootOnly.app"),
            501,
            &owner,
            &receipt
        ));
        // The user's own copy can be upgraded as usual, receipt or not.
        assert!(!app_store_copy(
            &cask("/Applications/Mine.app"),
            501,
            &owner,
            &receipt
        ));
        assert!(!app_store_copy(
            &cask("/Applications/Missing.app"),
            501,
            &owner,
            &receipt
        ));
        assert_eq!(
            receipt_path(Path::new("/Applications/WhatsApp.app")),
            PathBuf::from("/Applications/WhatsApp.app/Contents/_MASReceipt/receipt")
        );
    }

    #[test]
    fn failure_hints() {
        let denied = "Error: whatsapp: Cannot upgrade '/Applications/WhatsApp.app' because your terminal does not have App Management permissions.\nmacOS prevents modifying apps without these permissions, even when using `sudo`.";
        assert_eq!(failure_hint(denied), "app-management");
        let no_terminal = "Error: whatsapp: Failure while executing; `/usr/bin/sudo -E -- touch /Applications/WhatsApp.app/.homebrew-write-test` exited with 1. Here's the output:\nsudo: a terminal is required to read the password; either use the -S option to read from standard input or configure an askpass helper\nsudo: a password is required";
        assert_eq!(failure_hint(no_terminal), "needs-password");
        let offline = "fatal: unable to access 'https://github.com/Homebrew/brew/': Could not resolve host: github.com\nError: Fetching /opt/homebrew failed!";
        assert_eq!(failure_hint(offline), "offline");
        let slow = "fatal: unable to access 'https://github.com/Homebrew/brew/': Resolving timed out after 578593 milliseconds\nError: Fetching /opt/homebrew failed!";
        assert_eq!(failure_hint(slow), "offline");
        assert_eq!(failure_hint("curl: (56) Recv failure"), "");
    }

    #[test]
    fn formulae_and_casks() {
        let leaves = "gh\nnode@20\nhomebrew/core/wget\n";
        let versions = "gh 2.62.0\nnode@20 20.18.1\nwget 1.24.5\nopenssl@3 3.4.0\n";
        let list = formulae_from(leaves, versions);
        let names: Vec<_> = list.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["gh", "node@20", "wget"]);
        assert_eq!(list[2].id, "homebrew/core/wget");
        assert_eq!(list[2].version, "1.24.5");

        let casks = casks_from("firefox 133.0\nvisual-studio-code 1.95.3\n");
        assert_eq!(casks[1].id, "visual-studio-code");
        assert_eq!(casks[1].manager, Some(ManagerId::BrewCask));
    }

    #[test]
    fn outdated() {
        let out = r#"{"formulae":[{"name":"gh","installed_versions":["2.61.0"],"current_version":"2.62.0","pinned":false}],
                      "casks":[{"name":"firefox","installed_versions":["132.0"],"current_version":"133.0"},
                               {"name":"old","installed_versions":"1.0","current_version":"2.0"}]}"#;
        let list = parse_outdated(out);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].manager, Some(ManagerId::Brew));
        assert_eq!(list[0].version, "2.61.0");
        assert_eq!(list[1].new_version, "133.0");
        assert_eq!(list[2].version, "1.0");
        assert!(parse_outdated("not json").is_empty());
    }

    #[test]
    fn search() {
        let out = "==> Formulae\nwget ✔\nwget2\n\n";
        let list = parse_search(out, ManagerId::Brew);
        let names: Vec<_> = list.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(names, vec!["wget", "wget2"]);
        assert!(parse_search("No formulae or casks found for \"zz\".", ManagerId::Brew).is_empty());
    }
}
