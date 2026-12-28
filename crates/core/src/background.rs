//! Command line modes that run without a window: `--auto-update` (started
//! by the system timer), `--startup-check` (a little after the computer
//! starts or the user logs in) and `--self-check`.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::exec::{find_bin, run};
use crate::managers;
use crate::model::ManagerId;
use crate::ops;
use crate::privileged;
use crate::store;

struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Only one automatic update at a time. A lock older than six hours is
/// assumed to be left over from a crash.
fn take_lock() -> Option<Lock> {
    let dir = store::data_dir();
    fs::create_dir_all(&dir).ok()?;
    let path = dir.join("auto-update.lock");
    if let Ok(meta) = fs::metadata(&path) {
        let old = meta
            .modified()
            .ok()
            .and_then(|m| SystemTime::now().duration_since(m).ok())
            .is_some_and(|age| age > Duration::from_secs(6 * 3600));
        if old {
            let _ = fs::remove_file(&path);
        }
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .ok()
        .map(|_| Lock(path))
}

fn pending(managers: &[ManagerId]) -> HashSet<(ManagerId, String)> {
    managers
        .iter()
        .flat_map(|m| managers::updates(*m).unwrap_or_default())
        .filter(|p| p.held.is_empty())
        .filter_map(|p| Some((p.manager?, p.id)))
        .collect()
}

fn texts(lang: &str) -> [&'static str; 4] {
    if lang == "ja" {
        [
            "自動更新が終わりました",
            "件のソフトウェアを更新しました。",
            "一部の更新に失敗しました",
            "Suisha を開いて、更新の記録を確認してください。",
        ]
    } else {
        [
            "Automatic update finished",
            " updates installed.",
            "Some updates failed",
            "Open Suisha to see the update history.",
        ]
    }
}

fn notify(title: &str, body: &str) {
    notify_with(title, body, &[]);
}

fn notify_with(title: &str, body: &str, extra: &[&str]) {
    if cfg!(target_os = "macos") {
        // The texts reach AppleScript as arguments, never as script code.
        if let Some(osascript) = find_bin("osascript") {
            let _ = run(
                &osascript,
                &[
                    "-e",
                    "on run argv",
                    "-e",
                    "display notification (item 2 of argv) with title (item 1 of argv)",
                    "-e",
                    "end run",
                    title,
                    body,
                ],
                Duration::from_secs(20),
            );
        }
        return;
    }
    if let Some(notify_send) = find_bin("notify-send") {
        let mut args = vec!["--app-name=Suisha", "--icon=suisha"];
        args.extend_from_slice(extra);
        args.extend_from_slice(&[title, body]);
        let _ = run(&notify_send, &args, Duration::from_secs(20));
    }
}

/// macOS: the login agent is written by Suisha itself, so people who
/// updated from a version without it get it from the next background run,
/// even if they never open the window.
fn keep_startup_agent(settings: &store::Settings) {
    if cfg!(target_os = "macos") {
        let _ = crate::schedule::apply_startup_check(settings.startup_check);
    }
}

fn password_texts(lang: &str, names: &[String]) -> (String, String) {
    let names = names.join(", ");
    if lang == "ja" {
        (
            "パスワードが必要な更新があります".into(),
            format!(
                "{names} は、管理者のパスワードが必要なため、自動では更新できません。Suisha を開いて更新してください。"
            ),
        )
    } else {
        (
            "Some updates need your password".into(),
            format!(
                "{names} cannot be updated automatically, because an administrator password is needed. Open Suisha to update."
            ),
        )
    }
}

fn password_casks_path() -> PathBuf {
    store::data_dir().join("password-casks.json")
}

/// What was already announced, so that a timer says each thing once.
#[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Announced {
    /// Ids of turned-off apt sources.
    sources: Vec<String>,
    /// "device version" of firmware updates.
    firmware: Vec<String>,
}

impl Announced {
    /// The parts of `self` that `before` does not have.
    fn since(&self, before: &Announced) -> Announced {
        let new = |now: &[String], then: &[String]| {
            now.iter().filter(|n| !then.contains(n)).cloned().collect()
        };
        Announced {
            sources: new(&self.sources, &before.sources),
            firmware: new(&self.firmware, &before.firmware),
        }
    }
}

fn attention_texts(lang: &str, new: &Announced) -> Vec<(String, String)> {
    let mut texts = Vec::new();
    if !new.sources.is_empty() {
        texts.push(if lang == "ja" {
            (
                "更新が止まっているアプリがあるかもしれません".into(),
                "オフになっているソフトウェアの入手元があります。Suisha を開いて確認してください。"
                    .into(),
            )
        } else {
            (
                "Some apps may no longer get updates".into(),
                "Software sources on this computer are turned off. Open Suisha to check them."
                    .to_string(),
            )
        });
    }
    if !new.firmware.is_empty() {
        texts.push(if lang == "ja" {
            (
                "ファームウェアの更新があります".into(),
                "自動では入れません。Suisha を開いて、都合のよいときに入れてください。".into(),
            )
        } else {
            (
                "A firmware update is waiting".into(),
                "It is not installed automatically. Open Suisha to install it when it suits you."
                    .to_string(),
            )
        });
    }
    texts
}

/// Turned-off sources and firmware need a person, so each is announced once,
/// when it is first seen.
fn announce_what_needs_a_person(lang: &str) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let now = Announced {
        sources: crate::system::stopped_sources()
            .into_iter()
            .map(|s| s.id)
            .collect(),
        firmware: crate::firmware::updates()
            .into_iter()
            .map(|u| format!("{} {}", u.id, u.new_version))
            .collect(),
    };
    let path = store::data_dir().join("announced.json");
    let before: Announced = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if now != before
        && let Ok(text) = serde_json::to_string(&now)
    {
        let _ = fs::create_dir_all(store::data_dir()).and_then(|_| fs::write(&path, text));
    }
    for (title, body) in attention_texts(lang, &now.since(&before)) {
        // For the journal, where there is no desktop to notify.
        println!("suisha: {title}");
        notify_with(&title, &body, open_on_click());
    }
}

/// Clicking the notification opens the window, where there is one.
fn open_on_click() -> &'static [&'static str] {
    if std::path::Path::new("/usr/share/applications/Suisha.desktop").is_file() {
        &["--hint=string:desktop-entry:Suisha"]
    } else {
        &[]
    }
}

/// The names in `current` that were not in `known`. Both hold "name version".
fn newly_waiting(known: &[String], current: &[String]) -> Vec<String> {
    current
        .iter()
        .filter(|c| !known.contains(c))
        .filter_map(|c| c.split(' ').next())
        .map(str::to_string)
        .collect()
}

/// Remember which casks wait for a password, and write the new ones to the
/// history. An hourly timer would otherwise repeat the same line and the
/// same notification every hour. Returns the names that are new.
fn note_password_casks(skipped: &[crate::model::Package]) -> Vec<String> {
    let path = password_casks_path();
    let known: Vec<String> = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let current: Vec<String> = skipped
        .iter()
        .map(|p| format!("{} {}", p.id, p.new_version))
        .collect();
    if current != known
        && let Ok(text) = serde_json::to_string(&current)
    {
        let _ = fs::create_dir_all(store::data_dir()).and_then(|_| fs::write(&path, text));
    }
    let new = newly_waiting(&known, &current);
    if !new.is_empty() {
        store::append_history(&[store::HistoryEntry {
            time: store::now(),
            trigger: "scheduled".into(),
            action: "update-all".into(),
            managers: vec![ManagerId::BrewCask],
            packages: new.clone(),
            success: false,
            message: "history.caskNeedsPassword".into(),
            hint: "needs-password".into(),
        }]);
    }
    new
}

pub fn auto_update() -> i32 {
    let settings = store::load_settings();
    keep_startup_agent(&settings);
    let a = &settings.auto_update;
    if !a.enabled {
        return 0;
    }
    let Some(_lock) = take_lock() else {
        eprintln!("suisha: another automatic update is running");
        return 0;
    };

    let available = managers::available();
    let chosen: Vec<ManagerId> = available
        .iter()
        .copied()
        .filter(|m| a.managers.is_empty() || a.managers.contains(m))
        // The App Store updates its apps by itself (its own setting); Suisha
        // can only open its updates page, which makes no sense on a timer.
        .filter(|m| *m != ManagerId::Mas)
        .collect();

    // apt and snap only when the user allowed password-less updates (root
    // needs no permission); a timer has nobody to type a password.
    let include_admin = privileged::helpers_installed() && privileged::auto_update_allowed();

    let skipped_admin: Vec<ManagerId> = if include_admin {
        Vec::new()
    } else {
        chosen.iter().copied().filter(|m| m.needs_admin()).collect()
    };
    if !skipped_admin.is_empty() {
        // Leave a note in the history so the user can see why apt and snap
        // were not updated.
        store::append_history(&[store::HistoryEntry {
            time: store::now(),
            trigger: "scheduled".into(),
            action: "update-all".into(),
            managers: skipped_admin.clone(),
            packages: vec![],
            success: false,
            message: if privileged::helpers_installed() {
                "history.adminSkipped".into()
            } else {
                "auto.noHelpers".into()
            },
            hint: String::new(),
        }]);
    }

    let before = pending(&chosen);
    let steps = match managers::plan_update_all(&chosen, include_admin, false) {
        Ok(s) => s,
        Err(e) => {
            store::append_history(&[store::HistoryEntry {
                time: store::now(),
                trigger: "scheduled".into(),
                action: "update-all".into(),
                managers: chosen.clone(),
                packages: vec![],
                success: false,
                message: e,
                hint: String::new(),
            }]);
            return 1;
        }
    };
    let mut result = ops::execute(&steps, "scheduled", "update-all", &mut |line| {
        println!("{line}");
    });
    // Casks come last: which of them can be upgraded without a password is
    // only known once `brew update` has run.
    let mut need_password = Vec::new();
    if chosen.contains(&ManagerId::BrewCask) {
        match managers::plan_unattended_casks() {
            Ok(casks) => {
                if let Some(step) = casks.step {
                    let upgraded = ops::execute(&[step], "scheduled", "update-all", &mut |line| {
                        println!("{line}");
                    });
                    result.success &= upgraded.success;
                    result.steps.extend(upgraded.steps);
                }
                need_password = note_password_casks(&casks.skipped);
            }
            Err(e) => {
                store::append_history(&[store::HistoryEntry {
                    time: store::now(),
                    trigger: "scheduled".into(),
                    action: "update-all".into(),
                    managers: vec![ManagerId::BrewCask],
                    packages: vec![],
                    success: false,
                    message: e,
                    hint: String::new(),
                }]);
                result.success = false;
            }
        }
    }
    let after = pending(&chosen);
    let installed = before.difference(&after).count();
    // For the journal (`journalctl --user -u suisha-auto-update`).
    if result.success {
        println!("suisha: {installed} updates installed");
    } else {
        eprintln!("suisha: some updates failed; see `suisha history`");
    }

    if a.notify {
        let t = texts(&settings.language);
        // A laptop that wakes up only to run the timer often has no network
        // yet. The history says so; a notification every time would only be
        // noise, and the next run tries again.
        let failed = !result.success && !result.only_offline();
        if failed || !skipped_admin.is_empty() {
            notify(t[2], t[3]);
        } else if !need_password.is_empty() {
            let (title, body) = password_texts(&settings.language, &need_password);
            notify(&title, &body);
        } else if installed > 0 {
            notify(t[0], &format!("{installed}{}", t[1]));
        }
        announce_what_needs_a_person(&settings.language);
    }
    if result.success { 0 } else { 1 }
}

fn waiting_texts(lang: &str, n: usize) -> (String, String) {
    if lang == "ja" {
        (
            "更新があります".into(),
            format!("{n} 件の更新を入れられます。Suisha を開いて更新してください。"),
        )
    } else if n == 1 {
        (
            "An update is waiting".into(),
            "1 update can be installed. Open Suisha to install it.".into(),
        )
    } else {
        (
            "Updates are waiting".into(),
            format!("{n} updates can be installed. Open Suisha to install them."),
        )
    }
}

/// Started a little after the computer starts or the user logs in (a
/// systemd user timer on Linux, a launchd agent on macOS). With automatic
/// updates on, it runs one now; otherwise it counts the waiting updates and
/// says so in a notification. Suisha does not stay running either way.
pub fn startup_check() -> i32 {
    let settings = store::load_settings();
    if !settings.startup_check {
        return 0;
    }
    if cfg!(target_os = "macos") {
        // launchd also starts the agent when Suisha loads it, which is not a
        // login. Suisha marks that moment just before loading it.
        let marker = crate::schedule::startup_marker();
        let just_loaded = fs::metadata(&marker)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|m| SystemTime::now().duration_since(m).ok())
            .is_some_and(|age| age < Duration::from_secs(90));
        if just_loaded {
            return 0;
        }
        // Give the network a moment after logging in. (On Linux the timer
        // waits instead.)
        std::thread::sleep(Duration::from_secs(60));
    }

    if settings.auto_update.enabled {
        let code = auto_update();
        store::save_startup_check(&store::StartupCheck {
            time: store::now(),
            updates: pending(&managers::available()).len(),
            updated: true,
        });
        return code;
    }

    let waiting = pending(&managers::available()).len();
    store::save_startup_check(&store::StartupCheck {
        time: store::now(),
        updates: waiting,
        updated: false,
    });
    // For the journal (`journalctl --user -u suisha-startup-check`).
    println!("suisha: {waiting} updates waiting");
    if waiting > 0 {
        let (title, body) = waiting_texts(&settings.language, waiting);
        notify_with(&title, &body, open_on_click());
    }
    announce_what_needs_a_person(&settings.language);
    0
}

fn count(r: &Result<Vec<crate::model::Package>, String>) -> serde_json::Value {
    match r {
        Ok(list) => list.len().into(),
        Err(e) => serde_json::json!({ "error": e }),
    }
}

/// Update Suisha itself. Started once a day by a timer when the user turned
/// "update Suisha automatically" on.
pub fn self_update() -> i32 {
    let settings = store::load_settings();
    keep_startup_agent(&settings);
    if !settings.self_update_auto {
        return 0;
    }
    if cfg!(target_os = "macos") {
        if crate::self_update::channel() != "brew" {
            eprintln!("suisha: this copy was not installed with Homebrew");
            return 0;
        }
    } else if !privileged::allowed(privileged::Helper::SelfUpdate) {
        // A timer has nobody to type a password.
        eprintln!("suisha: updating itself without a password is not allowed");
        return 0;
    }
    let steps = match crate::self_update::update_steps(false) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("suisha: {e}");
            return 1;
        }
    };
    let before = crate::self_update::installed_version();
    let mut output = Vec::new();
    for step in &steps {
        let out = crate::exec::run_streaming(&step.program, &step.args, &mut |line| {
            println!("{line}");
        });
        output.push(out);
    }
    let success = output.iter().all(|o| o.success);
    let after = crate::self_update::installed_version();
    // Days without a new version are not worth a line in the history.
    if after != before || !success {
        store::append_history(&[store::HistoryEntry {
            time: store::now(),
            trigger: "scheduled".into(),
            action: "update".into(),
            managers: vec![crate::self_update::manager()],
            packages: vec!["suisha".into()],
            success,
            message: output
                .iter()
                .find(|o| !o.success)
                .map(|o| o.tail())
                .unwrap_or_default(),
            hint: String::new(),
        }]);
    }
    if after != before && success {
        let (title, body) = if settings.language == "ja" {
            (
                "Suisha を更新しました".to_string(),
                format!("{after} になりました。次に開いたときから新しい版です。"),
            )
        } else {
            (
                "Suisha was updated".to_string(),
                format!("Version {after} is installed. It starts the next time you open Suisha."),
            )
        };
        notify(&title, &body);
    }
    if success { 0 } else { 1 }
}

/// Print what Suisha can see, as JSON. Used by the release checks.
pub fn self_check() -> i32 {
    let mut report = serde_json::Map::new();
    report.insert("version".into(), crate::VERSION.into());
    report.insert("os".into(), crate::setup_file::current_os().into());
    let mut ok = true;
    for m in managers::available() {
        let installed = managers::installed(m);
        let updates = managers::updates(m);
        ok &= installed.is_ok() && updates.is_ok();
        // Searching needs the network, so it is reported but does not fail the check.
        let search = managers::search(m, "git");
        report.insert(
            m.as_str().into(),
            serde_json::json!({
                "installed": count(&installed),
                "updates": count(&updates),
                "searchGit": count(&search),
            }),
        );
    }
    let system = crate::system::status();
    report.insert(
        "system".into(),
        serde_json::json!({
            "restartRequired": system.restart_required,
            "unneeded": system.unneeded.len(),
            "flathubMissing": system.flathub_missing,
            "stoppedSources": system.stopped_sources.len(),
            "firmware": system.firmware.len(),
        }),
    );
    // How this copy would update itself; needs no network.
    report.insert(
        "selfUpdateChannel".into(),
        crate::self_update::channel().into(),
    );
    // Needs the network too, so it is reported without failing the check.
    report.insert(
        "selfUpdate".into(),
        match crate::self_update::check() {
            Ok(u) => serde_json::json!({ "latest": u.latest, "available": u.available, "channel": u.channel }),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap_or_default()
    );
    if ok { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_casks_are_announced_once_per_version() {
        let known = vec!["whatsapp 26.48.23".to_string()];
        let same = vec!["whatsapp 26.48.23".to_string()];
        assert!(newly_waiting(&known, &same).is_empty());
        let newer = vec!["whatsapp 26.49.1".to_string(), "zoom 7.1".to_string()];
        assert_eq!(newly_waiting(&known, &newer), vec!["whatsapp", "zoom"]);
        assert!(
            password_texts("en", &["whatsapp".into()])
                .1
                .starts_with("whatsapp cannot")
        );
        assert!(
            password_texts("ja", &["whatsapp".into()])
                .1
                .starts_with("whatsapp は")
        );
    }

    #[test]
    fn announces_each_thing_once() {
        let seen = |sources: &[&str], firmware: &[&str]| Announced {
            sources: sources.iter().map(|s| s.to_string()).collect(),
            firmware: firmware.iter().map(|s| s.to_string()).collect(),
        };
        let first = seen(&["docker.list.disabled"], &["abc 1.2"]);
        assert_eq!(first.since(&Announced::default()), first);
        assert_eq!(attention_texts("ja", &first).len(), 2);
        assert!(attention_texts("en", &first.since(&first)).is_empty());
        // A newer version of the same firmware is news again.
        let later = seen(&["docker.list.disabled"], &["abc 1.3"]);
        assert_eq!(later.since(&first), seen(&[], &["abc 1.3"]));
        assert_eq!(attention_texts("en", &later.since(&first)).len(), 1);
    }

    #[test]
    fn says_how_many_updates_wait() {
        assert_eq!(
            waiting_texts("en", 1).1,
            "1 update can be installed. Open Suisha to install it."
        );
        assert!(
            waiting_texts("en", 3)
                .1
                .starts_with("3 updates can be installed.")
        );
        assert!(waiting_texts("ja", 3).1.starts_with("3 件の更新"));
    }
}
