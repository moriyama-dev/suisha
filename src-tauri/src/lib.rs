//! The window: Tauri commands on top of what `suisha-core` does.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use suisha_core::managers::{self, Action};
use suisha_core::model::{ManagerId, Package, PackageRef};
use suisha_core::ops::{self, OpResult};
use suisha_core::store::{self, HistoryEntry, Settings};
use suisha_core::{
    apt_sources, exec, firmware, privileged, report, schedule, self_update, setup_file, system,
};

/// Only one change (install, remove, update) runs at a time.
static BUSY: AtomicBool = AtomicBool::new(false);

struct BusyGuard;

impl BusyGuard {
    fn take() -> Result<BusyGuard, String> {
        if BUSY.swap(true, Ordering::SeqCst) {
            Err("busy".into())
        } else {
            Ok(BusyGuard)
        }
    }
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
    }
}

/// Development builds only: show sample notices, so that every part of the
/// window can be looked at on a machine that has nothing to report.
fn demo() -> bool {
    cfg!(debug_assertions) && std::env::var_os("SUISHA_DEV_DEMO").is_some()
}

/// Development builds only: `SUISHA_DEV_DEMO=mac` shows the notices a Mac
/// gets, in place of Ubuntu's.
fn demo_mac() -> bool {
    demo() && std::env::var_os("SUISHA_DEV_DEMO").is_some_and(|v| v == "mac")
}

/// The next minor version after this one, as the sample new version.
fn demo_next_version() -> String {
    let minor: u32 = env!("CARGO_PKG_VERSION_MINOR").parse().unwrap_or(0);
    format!("{}.{}.0", env!("CARGO_PKG_VERSION_MAJOR"), minor + 1)
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: String,
    os: String,
    managers: Vec<ManagerId>,
    /// The root helpers from the .deb are installed.
    helpers: bool,
    /// This user may run the automatic update without a password.
    auto_update_allowed: bool,
    /// "Update Suisha automatically" can be turned on (the Suisha package on
    /// Linux, the Homebrew cask on macOS).
    self_update_auto: bool,
    /// The check at startup can run here.
    startup_check: bool,
}

#[tauri::command]
async fn app_info() -> Result<AppInfo, String> {
    blocking(|| {
        Ok(AppInfo {
            version: env!("CARGO_PKG_VERSION").into(),
            os: if demo_mac() {
                "macos".into()
            } else {
                setup_file::current_os().into()
            },
            managers: if demo_mac() {
                vec![ManagerId::BrewCask]
            } else {
                managers::available()
            },
            helpers: demo() || privileged::helpers_installed(),
            auto_update_allowed: demo() || privileged::auto_update_allowed(),
            self_update_auto: demo() || self_update::auto_supported(),
            startup_check: demo() || schedule::startup_supported(),
        })
    })
    .await
}

#[tauri::command]
async fn list_installed(manager: ManagerId) -> Result<Vec<Package>, String> {
    blocking(move || {
        if demo_mac() {
            return Ok(Vec::new());
        }
        managers::installed(manager)
    })
    .await
}

#[tauri::command]
async fn list_updates(manager: ManagerId) -> Result<Vec<Package>, String> {
    blocking(move || {
        if demo_mac() {
            return Ok(demo_mac_updates());
        }
        let mut list = managers::updates(manager)?;
        if demo() && manager == ManagerId::Apt {
            list.splice(0..0, demo_updates());
        }
        Ok(list)
    })
    .await
}

/// Development builds only: sample casks for the screenshots of a Mac.
fn demo_mac_updates() -> Vec<Package> {
    [
        ("firefox", "146.0", "146.0.1", false),
        ("visual-studio-code", "1.107.0", "1.107.1", false),
        ("whatsapp", "2.25.36.11", "2.25.37.4", true),
    ]
    .into_iter()
    .map(|(id, version, new_version, app_store)| {
        let mut p = Package::new(ManagerId::BrewCask, id);
        p.version = version.into();
        p.new_version = new_version.into();
        p.app_store = app_store;
        p
    })
    .collect()
}

/// Development builds only: sample apt updates for the screenshots.
fn demo_updates() -> Vec<Package> {
    [
        ("alsa-ucm-conf", "1.2.10-1ubuntu5.15", "1.2.10-1ubuntu5.16"),
        ("distro-info-data", "0.60ubuntu0.4", "0.60ubuntu0.5"),
        ("gh", "2.83.1", "2.83.2"),
        ("tailscale", "1.90.6", "1.90.8"),
        ("tzdata", "2025b-0ubuntu0.24.04", "2025c-0ubuntu0.24.04"),
    ]
    .into_iter()
    .map(|(id, version, new_version)| {
        let mut p = Package::new(ManagerId::Apt, id);
        p.version = version.into();
        p.new_version = new_version.into();
        p
    })
    .collect()
}

#[tauri::command]
async fn search(manager: ManagerId, query: String) -> Result<Vec<Package>, String> {
    blocking(move || managers::search(manager, &query)).await
}

fn run_steps(app: &AppHandle, steps: &[managers::Step], action: &str) -> OpResult {
    let app = app.clone();
    ops::execute(steps, "manual", action, &mut |line| {
        let _ = app.emit("op-log", line.to_string());
    })
}

#[tauri::command]
async fn run_action(
    app: AppHandle,
    action: Action,
    packages: Vec<PackageRef>,
) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        let steps = managers::plan(action, &packages)?;
        let name = match action {
            Action::Install => "install",
            Action::Remove => "remove",
            Action::Update => "update",
        };
        Ok(run_steps(&app, &steps, name))
    })
    .await
}

/// Development builds only: an update that fails the way a cask does when
/// macOS has not allowed Suisha to change other apps, to look at how the
/// window explains a failure and offers to report it.
fn demo_failure(app: &AppHandle) -> OpResult {
    let output = "$ brew upgrade --cask\n==> Upgrading whatsapp\n  26.46.17 -> 26.48.23\nWarning: Temporary files retained at:\n/private/tmp/cask-whatsapp-20261205-72366-818klh\nError: whatsapp: Cannot upgrade '/Applications/WhatsApp.app' because your terminal does not have App Management permissions.\nmacOS prevents modifying apps without these permissions, even when using `sudo`.\n==> Purging files for version 26.48.23 of Cask whatsapp";
    for line in output.lines() {
        let _ = app.emit("op-log", line.to_string());
    }
    OpResult {
        success: false,
        cancelled: false,
        steps: vec![ops::StepOutcome {
            managers: vec![ManagerId::BrewCask],
            packages: vec!["whatsapp".into()],
            success: false,
            cancelled: false,
            message: output.lines().skip(5).collect::<Vec<_>>().join("\n"),
            hint: managers::brew::failure_hint(output).into(),
        }],
    }
}

#[tauri::command]
async fn update_all(app: AppHandle, managers: Vec<ManagerId>) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        if demo() {
            return Ok(demo_failure(&app));
        }
        let steps = managers::plan_update_all(&managers, true, true)?;
        Ok(run_steps(&app, &steps, "update-all"))
    })
    .await
}

/// Fetch fresh package information (`brew update`).
#[tauri::command]
async fn refresh(app: AppHandle) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        Ok(run_steps(&app, &managers::refresh_steps(), "refresh"))
    })
    .await
}

#[tauri::command]
async fn export_setup(path: PathBuf) -> Result<usize, String> {
    blocking(move || {
        let mut all = Vec::new();
        for m in managers::available() {
            all.extend(managers::installed(m)?);
        }
        let file = setup_file::build(&all);
        setup_file::write(&path, &file)?;
        Ok(file.packages.len())
    })
    .await
}

#[tauri::command]
async fn read_setup(path: PathBuf) -> Result<setup_file::Preview, String> {
    blocking(move || {
        let file = setup_file::read(&path)?;
        Ok(setup_file::preview(&file))
    })
    .await
}

#[tauri::command]
fn get_settings() -> Settings {
    store::load_settings()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveResult {
    settings: Settings,
    /// A message key for something the window should explain.
    warning: Option<String>,
}

#[tauri::command]
async fn save_settings(settings: Settings) -> Result<SaveResult, String> {
    blocking(move || {
        let (settings, warning) = schedule::save_auto_update(settings)?;
        Ok(SaveResult { settings, warning })
    })
    .await
}

/// Let this user's automatic updates update apt and snap without a
/// password. Shows the system password dialog. Returns whether it is allowed now.
#[tauri::command]
async fn grant_auto_update_access() -> Result<bool, String> {
    blocking(|| {
        if !privileged::helpers_installed() {
            return Err("auto.noHelpers".into());
        }
        privileged::set_auto_update_access(true)?;
        Ok(privileged::auto_update_allowed())
    })
    .await
}

#[tauri::command]
async fn check_self_update() -> Result<self_update::SelfUpdate, String> {
    blocking(|| {
        if demo() {
            return Ok(self_update::SelfUpdate {
                current: env!("CARGO_PKG_VERSION").into(),
                latest: demo_next_version(),
                available: true,
                channel: if cfg!(target_os = "macos") {
                    "brew"
                } else {
                    "apt"
                }
                .into(),
                releases_url: self_update::RELEASES_URL.into(),
                auto_allowed: false,
            });
        }
        self_update::check()
    })
    .await
}

/// Update Suisha itself now.
#[tauri::command]
async fn update_self(app: AppHandle) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        let steps = self_update::update_steps(true)?;
        Ok(run_steps(&app, &steps, "update"))
    })
    .await
}

/// Turn the daily update of Suisha itself on or off. Turning it on asks for
/// the password once, unless that was done before.
#[tauri::command]
async fn set_self_update_auto(enabled: bool) -> Result<Settings, String> {
    blocking(move || schedule::save_self_update(enabled)).await
}

/// Turn the check for updates after starting up on or off.
#[tauri::command]
async fn set_startup_check(enabled: bool) -> Result<Settings, String> {
    blocking(move || schedule::save_startup_check(enabled)).await
}

/// Turn on or off removing unneeded apt packages after every update.
#[tauri::command]
async fn set_apt_autoremove(enabled: bool) -> Result<Settings, String> {
    blocking(move || schedule::save_apt_autoremove(enabled)).await
}

/// The person has read the note about the check at startup.
#[tauri::command]
fn dismiss_startup_notice() -> Result<Settings, String> {
    let mut settings = store::load_settings();
    settings.startup_check_noticed = true;
    store::save_settings(&settings)?;
    Ok(settings)
}

/// Homebrew casks: also upgrade the apps that update themselves.
#[tauri::command]
async fn set_cask_greedy(enabled: bool) -> Result<Settings, String> {
    blocking(move || schedule::save_cask_greedy(enabled)).await
}

/// macOS: open System Settings at Software Update.
#[tauri::command]
async fn open_software_update() -> Result<(), String> {
    blocking(system::open_software_update).await
}

/// macOS: open the App Store, whose settings hold Automatic Updates.
#[tauri::command]
async fn open_app_store() -> Result<(), String> {
    blocking(system::open_app_store).await
}

#[tauri::command]
async fn system_status() -> Result<system::SystemStatus, String> {
    blocking(|| {
        if demo_mac() {
            return Ok(system::SystemStatus {
                os_updates: vec![
                    system::OsUpdate {
                        title: "macOS Tahoe 26.2".into(),
                        version: "26.2".into(),
                        restart: true,
                    },
                    system::OsUpdate {
                        title: "Command Line Tools for Xcode 26.2".into(),
                        version: "26.2".into(),
                        restart: false,
                    },
                ],
                os_auto_install_off: true,
                app_store_auto_off: true,
                app_store_unlisted: vec!["Keynote".into(), "Numbers".into(), "Xcode".into()],
                mas_installable: true,
                ..Default::default()
            });
        }
        if demo() {
            return Ok(system::SystemStatus {
                restart_required: true,
                restart_packages: vec!["linux-base".into(), "linux-image-6.8.0-151-generic".into()],
                unneeded: vec![
                    "linux-headers-6.8.0-149".into(),
                    "linux-headers-6.8.0-149-generic".into(),
                    "linux-tools-6.8.0-149".into(),
                ],
                flathub_missing: true,
                stopped_sources: demo_sources()
                    .into_iter()
                    .map(|s| apt_sources::StoppedSource {
                        id: s.id,
                        name: s.name,
                    })
                    .collect(),
                firmware: vec![
                    firmware::FirmwareUpdate {
                        id: "a41715edae830e26b4c4a9246ffa62cddf8f7338".into(),
                        name: "System Firmware".into(),
                        version: "1.10".into(),
                        new_version: "1.12".into(),
                        summary: "Firmware for the laptop's own BIOS".into(),
                        restart: true,
                        ..Default::default()
                    },
                    firmware::FirmwareUpdate {
                        id: "08d460be0f1f9f128413f816022a6439e0078018".into(),
                        name: "Integrated Webcam".into(),
                        version: "1.2.2".into(),
                        new_version: "1.2.4".into(),
                        vendor: "ACME Corp.".into(),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            });
        }
        Ok(system::status())
    })
    .await
}

/// Development builds only: sample turned-off sources, one of each kind.
fn demo_sources() -> Vec<apt_sources::Checked> {
    use apt_sources::{Checked, Offer, State};
    let offer = |id: &str, version: &str, new_version: &str| Offer {
        id: id.into(),
        version: version.into(),
        new_version: new_version.into(),
    };
    [
        (
            "download.docker.com/linux/ubuntu",
            State::Updates,
            vec![
                offer(
                    "docker-ce",
                    "5:29.8.2-1~ubuntu.24.04~noble",
                    "5:29.10.2-1~ubuntu.26.04~resolute",
                ),
                offer(
                    "docker-ce-cli",
                    "5:29.8.2-1~ubuntu.24.04~noble",
                    "5:29.10.2-1~ubuntu.26.04~resolute",
                ),
            ],
        ),
        (
            "cli.github.com/packages",
            State::Updates,
            vec![offer("gh", "2.100.0", "2.108.0")],
        ),
        ("ppa:obsproject/obs-studio", State::NotReady, vec![]),
        (
            "packages.microsoft.com/repos/ms-teams",
            State::Unused,
            vec![],
        ),
    ]
    .into_iter()
    .map(|(name, state, packages)| Checked {
        id: name.into(),
        name: name.into(),
        state,
        packages,
        message: String::new(),
    })
    .collect()
}

/// Ask the apt sources that are turned off what they have for this
/// computer. Runs only when the person presses the button, because it
/// connects to them.
#[tauri::command]
async fn check_sources() -> Result<apt_sources::Report, String> {
    blocking(|| {
        if demo() {
            return Ok(apt_sources::Report {
                sources: demo_sources(),
                without_source: vec!["zoom".into()],
            });
        }
        Ok(apt_sources::report())
    })
    .await
}

/// Turn apt sources on again.
#[tauri::command]
async fn enable_sources(app: AppHandle, ids: Vec<String>) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        let steps = vec![privileged::enable_sources_step(&ids)?];
        Ok(run_steps(&app, &steps, "enable-sources"))
    })
    .await
}

/// Do not mention the sources that are turned off now any more.
#[tauri::command]
async fn hide_stopped_sources() -> Result<Settings, String> {
    blocking(system::hide_stopped_sources).await
}

/// Install the firmware update of one device.
#[tauri::command]
async fn update_firmware(app: AppHandle, id: String) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        let chosen: Vec<_> = firmware::updates()
            .into_iter()
            .filter(|u| u.id == id)
            .collect();
        Ok(run_steps(
            &app,
            &firmware::update_steps(&chosen)?,
            "update-firmware",
        ))
    })
    .await
}

/// Remove packages that are no longer needed (`apt autoremove`).
#[tauri::command]
async fn clean_up(app: AppHandle) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        let steps = vec![privileged::autoremove_step()?];
        Ok(run_steps(&app, &steps, "clean-up"))
    })
    .await
}

/// Set up Flathub, the app catalogue most Flatpak apps come from.
#[tauri::command]
async fn add_flathub(app: AppHandle) -> Result<OpResult, String> {
    blocking(move || {
        let _guard = BusyGuard::take()?;
        let steps = vec![system::add_flathub_step()?];
        Ok(run_steps(&app, &steps, "add-flathub"))
    })
    .await
}

/// Start the newly installed version.
#[tauri::command]
fn restart_app(app: AppHandle) {
    app.restart();
}

#[tauri::command]
fn set_language(language: String) -> Result<(), String> {
    let mut s = store::load_settings();
    let language = if language == "ja" { "ja" } else { "en" }.to_string();
    prepare_askpass(&language);
    if s.language != language {
        s.language = language;
        store::save_settings(&s)?;
    }
    Ok(())
}

#[tauri::command]
fn get_history() -> Vec<HistoryEntry> {
    store::prune_history(store::load_settings().history_keep_days);
    store::read_history()
}

/// How long history entries are kept: a number of days, 0 for no history,
/// or nothing to keep them forever. Older entries are deleted right away.
#[tauri::command]
fn set_history_keep_days(days: Option<u32>) -> Result<Settings, String> {
    if days.is_some_and(|d| d > store::HISTORY_KEEP_DAYS_MAX) {
        return Err("Invalid period".into());
    }
    let mut settings = store::load_settings();
    settings.history_keep_days = days;
    store::save_settings(&settings)?;
    store::prune_history(days);
    Ok(settings)
}

/// macOS: open System Settings at Privacy & Security → App Management,
/// where the person lets Suisha update apps that belong to another user.
#[tauri::command]
async fn open_app_management() -> Result<(), String> {
    blocking(|| {
        if !cfg!(target_os = "macos") {
            return Err("Only on macOS".into());
        }
        let open = exec::find_bin("open").ok_or("open was not found")?;
        let out = exec::run(
            &open,
            &["x-apple.systempreferences:com.apple.preference.security?Privacy_AppBundles"],
            std::time::Duration::from_secs(20),
        );
        if out.success { Ok(()) } else { Err(out.tail()) }
    })
    .await
}

/// The text of a problem report as it would be sent: the home folder and
/// the user name are taken out.
#[tauri::command]
fn redact_report(text: String) -> String {
    report::redact(&text)
}

/// Send a problem report the person has read and agreed to send. Returns
/// the number it was filed under.
#[tauri::command]
async fn send_report(report: report::Report) -> Result<String, String> {
    blocking(move || report::send(&report)).await
}

/// macOS: the password dialog Homebrew uses (through `sudo -A`) for apps
/// whose installer needs administrator rights. Written next to the settings,
/// readable only by this user.
fn prepare_askpass(language: &str) {
    if !cfg!(target_os = "macos") {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let prompt = if language == "ja" {
        "Homebrew がアプリをインストール・更新するために、管理者のパスワードが必要です。Mac にログインするときのパスワードを入力してください。"
    } else {
        "Homebrew needs an administrator password to install or update this app. Enter the password you use to log in to this Mac."
    };
    let dir = store::data_dir();
    let path = dir.join("askpass.sh");
    let written = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(&path, exec::askpass_script(prompt)))
        .and_then(|_| std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)));
    if written.is_ok() {
        exec::set_askpass(path);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Keep the timer pointing at this copy of the app (it may have moved).
    let settings = store::load_settings();
    prepare_askpass(&settings.language);
    if settings.auto_update.enabled {
        let _ = schedule::apply(&settings.auto_update);
    }
    if settings.self_update_auto {
        let _ = schedule::apply_self_update(true);
    }
    // macOS: the login agent (Linux: installed by the package).
    let _ = schedule::apply_startup_check(settings.startup_check);

    tauri::Builder::default()
        .setup(|_app| {
            // Development builds only: run a script in the window, for
            // screenshots and interaction tests on machines without a desktop.
            #[cfg(debug_assertions)]
            if let Ok(script) = std::env::var("SUISHA_DEV_EVAL") {
                use tauri::Manager;
                if let Some(w) = _app.get_webview_window("main") {
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(4));
                        let _ = w.eval(&script);
                    });
                }
            }
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_installed,
            list_updates,
            search,
            run_action,
            update_all,
            refresh,
            export_setup,
            read_setup,
            get_settings,
            save_settings,
            set_language,
            grant_auto_update_access,
            check_self_update,
            update_self,
            set_self_update_auto,
            set_startup_check,
            set_apt_autoremove,
            set_cask_greedy,
            open_software_update,
            open_app_store,
            dismiss_startup_notice,
            set_history_keep_days,
            system_status,
            clean_up,
            add_flathub,
            check_sources,
            enable_sources,
            hide_stopped_sources,
            update_firmware,
            restart_app,
            get_history,
            open_app_management,
            redact_report,
            send_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
