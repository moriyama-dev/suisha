//! Things about the system that are worth a notice in the window: a pending
//! restart, packages that are no longer needed, a Flatpak without Flathub,
//! and on a Mac what Software Update and the App Store have waiting.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;

use crate::apt_sources::{self, StoppedSource};
use crate::exec::{find_bin, run};
use crate::firmware::{self, FirmwareUpdate};
use crate::managers::{self, Step};
use crate::model::ManagerId;
use crate::store;

const REBOOT_FLAG: &str = "/var/run/reboot-required";
const REBOOT_PACKAGES: &str = "/var/run/reboot-required.pkgs";
pub const FLATHUB_URL: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

/// System Settings → General → Software Update.
pub const SOFTWARE_UPDATE_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.Software-Update-Settings.extension";
const SOFTWARE_UPDATE_PREFS: &str = "/Library/Preferences/com.apple.SoftwareUpdate";
const APP_STORE_PREFS: &str = "/Library/Preferences/com.apple.commerce";
const APPLICATIONS: &str = "/Applications";

/// One update that macOS's Software Update has waiting: the system itself,
/// Safari, or the command line tools.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsUpdate {
    pub title: String,
    pub version: String,
    /// Installing it restarts the Mac.
    pub restart: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    /// Ubuntu asks for a restart to finish installing updates.
    pub restart_required: bool,
    /// The packages that asked for it.
    pub restart_packages: Vec<String>,
    /// Packages installed as dependencies that nothing needs any more.
    pub unneeded: Vec<String>,
    /// Flatpak is installed but the Flathub app catalogue is not set up.
    pub flathub_missing: bool,
    /// apt sources that are turned off while apps on this computer have no
    /// source, without the ones the person has hidden.
    pub stopped_sources: Vec<StoppedSource>,
    /// Firmware updates that are waiting. Installed only when asked for.
    pub firmware: Vec<FirmwareUpdate>,
    /// Devices whose new firmware starts with the next restart.
    pub firmware_restart: Vec<String>,
    /// macOS: what Software Update has waiting. Suisha shows these and opens
    /// Software Update; installing them is left to macOS.
    pub os_updates: Vec<OsUpdate>,
    /// macOS: installing system updates automatically is turned off.
    pub os_auto_install_off: bool,
    /// macOS: the App Store's automatic updates are turned off.
    pub app_store_auto_off: bool,
    /// macOS: apps from the App Store that are not listed, because `mas`
    /// (which reads the App Store) is not installed.
    pub app_store_unlisted: Vec<String>,
    /// `mas` can be installed with Homebrew from here.
    pub mas_installable: bool,
}

/// `/var/run/reboot-required.pkgs`: one package per line, with repeats.
pub fn parse_restart_packages(text: &str) -> Vec<String> {
    let mut list: Vec<String> = text
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    list.sort();
    list.dedup();
    list
}

/// `apt-get -s autoremove`: lines like `Remv libfoo1 [1.2-3]`.
pub fn parse_autoremove(simulation: &str) -> Vec<String> {
    simulation
        .lines()
        .filter_map(|l| l.strip_prefix("Remv "))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// `flatpak remotes --columns=name`
pub fn has_flathub(remotes: &str) -> bool {
    remotes.lines().any(|l| l.trim() == "flathub")
}

/// `softwareupdate --list`. Each update is two lines:
///
/// ```text
/// * Label: macOS Sequoia 15.3.1-24D70
///   Title: macOS Sequoia 15.3.1, Version: 15.3.1, Size: 1500000KiB, Recommended: YES, Action: restart,
/// ```
pub fn parse_os_updates(out: &str) -> Vec<OsUpdate> {
    out.lines()
        .filter_map(|l| l.trim().strip_prefix("Title: "))
        .filter_map(|rest| {
            // The title may hold a comma; the fields after it do not.
            let (title, fields) = match rest.split_once(", Version: ") {
                Some((title, fields)) => (title, format!("Version: {fields}")),
                None => (rest.trim_end_matches([',', ' ']), String::new()),
            };
            let field = |name: &str| {
                fields
                    .split(',')
                    .filter_map(|f| f.trim().split_once(": "))
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| value.trim().to_string())
            };
            let title = title.trim();
            (!title.is_empty()).then(|| OsUpdate {
                title: title.to_string(),
                version: field("Version").unwrap_or_default(),
                restart: field("Action").is_some_and(|a| a == "restart"),
            })
        })
        .collect()
}

/// `defaults read <domain> <key>` for an on/off setting. Nothing when the
/// key was never written, which leaves macOS's own default in place.
pub fn parse_switch(out: &str) -> Option<bool> {
    match out.trim() {
        "1" | "true" | "YES" => Some(true),
        "0" | "false" | "NO" => Some(false),
        _ => None,
    }
}

/// The names of the apps in a folder that came from the App Store: they
/// carry its receipt.
pub fn app_store_apps(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "app"))
        .filter(|path| managers::brew::receipt_path(path).is_file())
        .filter_map(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

fn read_switch(defaults: &Path, domain: &str, key: &str) -> Option<bool> {
    let out = run(defaults, &["read", domain, key], Duration::from_secs(20));
    out.success.then(|| parse_switch(&out.stdout)).flatten()
}

/// macOS: what Software Update has waiting (`softwareupdate --list`, which
/// asks Apple and takes a few seconds). Empty anywhere else.
pub fn os_updates() -> Vec<OsUpdate> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let Some(softwareupdate) = find_bin("softwareupdate") else {
        return Vec::new();
    };
    let out = run(&softwareupdate, &["--list"], Duration::from_secs(180));
    if out.success {
        parse_os_updates(&out.stdout)
    } else {
        Vec::new()
    }
}

/// What Software Update and the App Store have to say. Reading these needs
/// no password, and nothing is changed.
fn mac_status(s: &mut SystemStatus) {
    s.os_updates = os_updates();
    if let Some(defaults) = find_bin("defaults") {
        s.os_auto_install_off = read_switch(
            &defaults,
            SOFTWARE_UPDATE_PREFS,
            "AutomaticallyInstallMacOSUpdates",
        ) == Some(false);
        s.app_store_auto_off = read_switch(&defaults, APP_STORE_PREFS, "AutoUpdate") == Some(false);
    }
    if managers::binary(ManagerId::Mas).is_none() {
        s.app_store_unlisted = app_store_apps(Path::new(APPLICATIONS));
        s.mas_installable = managers::binary(ManagerId::Brew).is_some();
    }
}

/// Whether a desktop is there to show a window or a browser.
pub fn has_display() -> bool {
    cfg!(target_os = "macos")
        || ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|v| std::env::var_os(v).is_some_and(|d| !d.is_empty()))
}

/// The turned-off apt sources the person has not hidden.
pub fn stopped_sources() -> Vec<StoppedSource> {
    let hidden = store::load_settings().hidden_sources;
    let mut list = apt_sources::stopped();
    list.retain(|s| !hidden.contains(&s.id));
    list
}

/// Say nothing more about the sources that are turned off now. One that is
/// turned off later is mentioned again.
pub fn hide_stopped_sources() -> Result<store::Settings, String> {
    let mut settings = store::load_settings();
    for source in stopped_sources() {
        settings.hidden_sources.push(source.id);
    }
    store::save_settings(&settings)?;
    Ok(settings)
}

pub fn status() -> SystemStatus {
    let mut s = SystemStatus {
        restart_required: fs::metadata(REBOOT_FLAG).is_ok(),
        ..Default::default()
    };
    if s.restart_required {
        s.restart_packages =
            parse_restart_packages(&fs::read_to_string(REBOOT_PACKAGES).unwrap_or_default());
    }
    if let Some(apt_get) = find_bin("apt-get") {
        let out = run(
            &apt_get,
            &["-s", "-o", "Debug::NoLocking=1", "autoremove"],
            Duration::from_secs(120),
        );
        if out.success {
            s.unneeded = parse_autoremove(&out.stdout);
        }
    }
    if let Some(flatpak) = find_bin("flatpak") {
        let out = run(
            &flatpak,
            &["remotes", "--columns=name"],
            Duration::from_secs(30),
        );
        s.flathub_missing = out.success && !has_flathub(&out.stdout);
    }
    if cfg!(target_os = "macos") {
        mac_status(&mut s);
    }
    s.stopped_sources = stopped_sources();
    s.firmware = firmware::updates();
    s.firmware_restart = firmware::waiting_for_restart();
    s
}

/// Open System Settings at Software Update, where macOS installs what it
/// has waiting.
pub fn open_software_update() -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("Only on macOS".into());
    }
    let open = find_bin("open").ok_or("open was not found")?;
    let out = run(&open, &[SOFTWARE_UPDATE_SETTINGS], Duration::from_secs(20));
    if out.success { Ok(()) } else { Err(out.tail()) }
}

/// Open the App Store. Its own settings hold Automatic Updates; there is no
/// link that leads straight to them.
pub fn open_app_store() -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("Only on macOS".into());
    }
    let open = find_bin("open").ok_or("open was not found")?;
    let out = run(&open, &["-a", "App Store"], Duration::from_secs(20));
    if out.success { Ok(()) } else { Err(out.tail()) }
}

/// Add Flathub for this user. Needs no password.
pub fn add_flathub_step() -> Result<Step, String> {
    let flatpak = find_bin("flatpak").ok_or("flatpak was not found")?;
    Ok(Step {
        managers: vec![ManagerId::Flatpak],
        program: flatpak,
        args: [
            "remote-add",
            "--user",
            "--if-not-exists",
            "flathub",
            FLATHUB_URL,
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        packages: vec!["flathub".into()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_packages() {
        let list =
            parse_restart_packages("linux-image-6.8.0-151-generic\nlinux-base\nlinux-base\n\n");
        assert_eq!(list, vec!["linux-base", "linux-image-6.8.0-151-generic"]);
    }

    #[test]
    fn autoremove() {
        let sim = "NOTE: This is only a simulation!\n\
            Reading package lists...\n\
            The following packages will be REMOVED:\n\
            \x20 linux-headers-7.0.0-42 linux-tools-7.0.0-42\n\
            0 upgraded, 0 newly installed, 2 to remove and 7 not upgraded.\n\
            Remv linux-headers-7.0.0-42 [7.0.0-42.42]\n\
            Remv linux-tools-7.0.0-42 [7.0.0-42.42]\n";
        assert_eq!(
            parse_autoremove(sim),
            vec!["linux-headers-7.0.0-42", "linux-tools-7.0.0-42"]
        );
        assert!(parse_autoremove("0 upgraded, 0 newly installed, 0 to remove.\n").is_empty());
    }

    #[test]
    fn os_updates() {
        let out = "Software Update Tool\n\nFinding available software\n\
            Software Update found the following new or updated software:\n\
            * Label: Command Line Tools for Xcode 27.3-27.3\n\
            \tTitle: Command Line Tools for Xcode 27.3, Version: 27.3, Size: 525423KiB, Recommended: YES, \n\
            * Label: macOS Sequoia 15.3.1-24D70\n\
            \tTitle: macOS Sequoia 15.3.1, Version: 15.3.1, Size: 1500000KiB, Recommended: YES, Action: restart, \n\
            * Label: Odd, Name-1.0\n\
            \tTitle: Odd, Name, Version: 1.0, Size: 10KiB, Recommended: NO, \n";
        assert_eq!(
            parse_os_updates(out),
            vec![
                OsUpdate {
                    title: "Command Line Tools for Xcode 27.3".into(),
                    version: "27.3".into(),
                    restart: false,
                },
                OsUpdate {
                    title: "macOS Sequoia 15.3.1".into(),
                    version: "15.3.1".into(),
                    restart: true,
                },
                OsUpdate {
                    title: "Odd, Name".into(),
                    version: "1.0".into(),
                    restart: false,
                },
            ]
        );
        assert!(
            parse_os_updates("Software Update Tool\n\nFinding available software\n").is_empty()
        );
    }

    #[test]
    fn switches() {
        assert_eq!(parse_switch("1\n"), Some(true));
        assert_eq!(parse_switch("0\n"), Some(false));
        assert_eq!(parse_switch(""), None);
        assert_eq!(parse_switch("2026-12-24 03:36:21 +0000\n"), None);
    }

    #[test]
    fn app_store_apps_carry_a_receipt() {
        let dir = std::env::temp_dir().join(format!("suisha-apps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let receipt = |app: &str| dir.join(app).join("Contents/_MASReceipt");
        fs::create_dir_all(receipt("Xcode.app")).unwrap();
        fs::write(receipt("Xcode.app").join("receipt"), b"x").unwrap();
        fs::create_dir_all(receipt("bitwarden.app")).unwrap();
        fs::write(receipt("bitwarden.app").join("receipt"), b"x").unwrap();
        fs::create_dir_all(dir.join("Firefox.app/Contents")).unwrap();
        fs::create_dir_all(dir.join("Utilities")).unwrap();
        assert_eq!(app_store_apps(&dir), vec!["bitwarden", "Xcode"]);
        assert!(app_store_apps(&dir.join("missing")).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn flathub() {
        assert!(has_flathub("fedora\nflathub\n"));
        assert!(!has_flathub("fedora\n"));
        assert!(!has_flathub(""));
    }
}
