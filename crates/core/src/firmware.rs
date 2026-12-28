//! Firmware updates (Linux), through fwupd: the computer's own firmware,
//! drives, docks, keyboards and so on.
//!
//! Suisha shows them and installs one when the person asks for it. They are
//! never part of "Update all" or of automatic updates: they often need a
//! restart, and one that is interrupted can leave a device unusable.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::exec::{find_bin, run_with_env};
use crate::managers::Step;
use crate::privileged;

const TIMEOUT: Duration = Duration::from_secs(60);

/// Read only what fwupd already knows, and ask nothing.
const QUIET: [&str; 3] = [
    "--no-metadata-check",
    "--no-remote-check",
    "--no-unreported-check",
];

/// fwupd's number for "installed, and waiting for a restart".
const NEEDS_REBOOT: u64 = 4;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareUpdate {
    /// fwupd's id for the device.
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub version: String,
    pub new_version: String,
    pub summary: String,
    /// "low", "medium", "high", "critical", or empty.
    pub urgency: String,
    /// Installing it takes a restart.
    pub restart: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[derive(Default)]
struct Device {
    device_id: String,
    name: String,
    vendor: String,
    version: String,
    flags: Vec<String>,
    update_state: serde_json::Value,
    releases: Vec<Release>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Release {
    version: String,
    summary: String,
    urgency: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Devices {
    devices: Vec<Device>,
}

/// fwupd's ids are SHA-1 sums.
fn valid_id(id: &str) -> bool {
    id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `fwupdmgr get-updates --json`. The newest release of a device is first.
fn parse_updates(json: &str) -> Vec<FirmwareUpdate> {
    let devices: Devices = serde_json::from_str(json).unwrap_or_default();
    devices
        .devices
        .into_iter()
        .filter(|d| valid_id(&d.device_id))
        .filter_map(|d| {
            let release = d.releases.into_iter().next()?;
            Some(FirmwareUpdate {
                restart: d
                    .flags
                    .iter()
                    .any(|f| f == "needs-reboot" || f == "needs-shutdown"),
                id: d.device_id,
                name: d.name,
                vendor: d.vendor,
                version: d.version,
                new_version: release.version,
                summary: release.summary,
                urgency: if release.urgency == "unknown" {
                    String::new()
                } else {
                    release.urgency
                },
            })
        })
        .collect()
}

/// `fwupdmgr get-devices --json`: devices whose new firmware starts with
/// the next restart.
fn parse_waiting_for_restart(json: &str) -> Vec<String> {
    let devices: Devices = serde_json::from_str(json).unwrap_or_default();
    devices
        .devices
        .into_iter()
        .filter(|d| {
            d.update_state.as_u64() == Some(NEEDS_REBOOT)
                || d.update_state.as_str() == Some("needs-reboot")
        })
        .map(|d| d.name)
        .collect()
}

/// Whether fwupd can answer at all. Its service does not start inside a
/// container, and asking anyway takes 25 seconds to fail.
fn available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        let says_yes = |name: &str, args: &[&str], word: &str| {
            find_bin(name)
                .map(|bin| run_with_env(&bin, args, &[], Duration::from_secs(5)))
                .is_some_and(|out| out.success && out.stdout.trim().ends_with(word))
        };
        let in_container = says_yes("systemd-detect-virt", &["--container"], "");
        let running = || {
            says_yes(
                "busctl",
                &[
                    "--system",
                    "call",
                    "org.freedesktop.DBus",
                    "/org/freedesktop/DBus",
                    "org.freedesktop.DBus",
                    "NameHasOwner",
                    "s",
                    "org.freedesktop.fwupd",
                ],
                "true",
            )
        };
        !in_container || running()
    })
}

fn read(command: &str) -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let fwupdmgr = find_bin("fwupdmgr")?;
    if !available() {
        return None;
    }
    let mut args = vec![command, "--json"];
    args.extend(QUIET);
    // Device names hold signs such as ™, which the C locale loses.
    let utf8 = [
        ("LANG", "C.UTF-8".to_string()),
        ("LC_ALL", "C.UTF-8".to_string()),
    ];
    let out = run_with_env(&fwupdmgr, &args, &utf8, TIMEOUT);
    // fwupd ends with an error when there is nothing to say.
    out.success.then_some(out.stdout)
}

/// Firmware updates that are waiting. Empty where fwupd is not installed.
/// fwupd refreshes its own list once a day; Suisha downloads nothing.
pub fn updates() -> Vec<FirmwareUpdate> {
    read("get-updates")
        .map(|json| parse_updates(&json))
        .unwrap_or_default()
}

/// Devices whose new firmware is in place after the next restart.
pub fn waiting_for_restart() -> Vec<String> {
    read("get-devices")
        .map(|json| parse_waiting_for_restart(&json))
        .unwrap_or_default()
}

/// The command that updates one device. fwupd is told not to restart the
/// computer, and not to offer to send a report about the update.
fn update_command(fwupdmgr: &Path, id: &str) -> Vec<String> {
    let mut command = vec![
        fwupdmgr.to_string_lossy().into_owned(),
        "update".into(),
        id.into(),
        "--assume-yes".into(),
        "--no-reboot-check".into(),
        "--no-device-prompt".into(),
    ];
    command.extend(QUIET.iter().map(|a| a.to_string()));
    command
}

/// One step per device, so that the history names each of them.
pub fn update_steps(chosen: &[FirmwareUpdate]) -> Result<Vec<Step>, String> {
    let fwupdmgr = find_bin("fwupdmgr").ok_or("fwupdmgr was not found")?;
    chosen
        .iter()
        .map(|u| {
            if !valid_id(&u.id) {
                return Err(format!("Invalid device: {}", u.id));
            }
            let (program, args) =
                privileged::firmware_elevation()?.wrap(update_command(&fwupdmgr, &u.id));
            Ok(Step {
                managers: vec![],
                program,
                args,
                packages: vec![format!("{} {}", u.name, u.new_version)],
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // From fwupd 2.1.6 with its test device, shortened.
    const UPDATES: &str = r#"{
      "Devices": [
        {
          "Name": "Integrated Webcam™",
          "DeviceId": "08d460be0f1f9f128413f816022a6439e0078018",
          "Flags": ["updatable", "supported", "unsigned-payload"],
          "Vendor": "ACME Corp.",
          "Version": "1.2.2",
          "Releases": [
            { "Version": "1.2.4", "Summary": "Firmware for the ACME Corp Integrated Webcam", "Urgency": "medium" },
            { "Version": "1.2.3", "Summary": "Firmware for the ACME Corp Integrated Webcam", "Urgency": "medium" }
          ]
        },
        {
          "Name": "System Firmware",
          "DeviceId": "a41715edae830e26b4c4a9246ffa62cddf8f7338",
          "Flags": ["internal", "updatable", "require-ac", "needs-reboot"],
          "Version": "1.10",
          "Releases": [{ "Version": "1.12" }]
        },
        { "Name": "Odd", "DeviceId": "--version", "Releases": [{ "Version": "1" }] },
        { "Name": "Nothing new", "DeviceId": "5f7dee69f5c6dc34f6af5a8ecff65b51ce478670" }
      ]
    }"#;

    #[test]
    fn reads_updates() {
        let list = parse_updates(UPDATES);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Integrated Webcam™");
        assert_eq!(list[0].version, "1.2.2");
        assert_eq!(list[0].new_version, "1.2.4");
        assert_eq!(list[0].urgency, "medium");
        assert!(!list[0].restart);
        assert_eq!(list[1].new_version, "1.12");
        assert!(list[1].restart);
        assert_eq!(list[1].vendor, "");
        assert!(parse_updates("{\n  \"Devices\": [\n  ]\n}\n").is_empty());
        assert!(parse_updates("not JSON").is_empty());
    }

    #[test]
    fn reads_what_waits_for_a_restart() {
        // fwupd writes the state as a number; 2 is "installed".
        let json = r#"{ "Devices": [
            { "Name": "System Firmware", "UpdateState": 4 },
            { "Name": "UEFI dbx", "UpdateState": 2 },
            { "Name": "SSD" }
        ] }"#;
        assert_eq!(parse_waiting_for_restart(json), vec!["System Firmware"]);
    }

    #[test]
    fn never_restarts_and_never_reports() {
        let command = update_command(
            Path::new("/usr/bin/fwupdmgr"),
            "08d460be0f1f9f128413f816022a6439e0078018",
        );
        for flag in ["--no-reboot-check", "--no-unreported-check"] {
            assert!(command.iter().any(|a| a == flag), "{flag}");
        }
    }
}
